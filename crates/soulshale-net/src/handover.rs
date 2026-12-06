//! Restarting without disconnecting anyone (`restart.keep-players`, Linux only).
//!
//! The stopping server detaches every Java player's TCP connection between two packets: the
//! reader stops, the writer writes what is queued and gives its socket back, and both cipher
//! states, the compression threshold, the bytes read but not handled yet and the player's
//! identity go into a [`Package`]. The process then saves and replaces itself with the server
//! program ([`Package::exec`]): the same process (PID, console, container), so a process
//! manager sees no exit. The listening socket and the connections stay open across the exec;
//! the package travels in a memory-only file (`memfd`) that only this process can open, so the
//! keys never touch the disk or another process. The new program takes it at its start
//! ([`Package::inherited`]), accepts on the same socket and sends each player through the
//! configuration phase again (`start_configuration`), as a proxy does on a server switch: the
//! client reloads the world and the player joins from the saved player data.

use crate::velocity::Standing;
#[cfg(target_os = "linux")]
use soulshale_protocol::codec::{Decode, DecodeLimited, Encode, Reader, write_len, write_str};
use soulshale_protocol::packets::common::ClientInfo;
#[cfg(target_os = "linux")]
use soulshale_protocol::packets::configuration::serverbound::ClientInformation;
#[cfg(target_os = "linux")]
use soulshale_protocol::sets::ServerboundConfiguration;
use soulshale_protocol::types::GameProfile;
use std::net::SocketAddr;

/// Environment variable with the descriptor of the package's memory file.
pub const ENV: &str = "SOULSHALE_HANDOVER";
/// Start of a package; the last byte is the format version.
#[cfg(target_os = "linux")]
const MAGIC: &[u8; 5] = b"SSHO\x01";
/// Connections read from one package at most.
#[cfg(target_os = "linux")]
const MAX_CONNECTIONS: usize = 1 << 20;
/// Bytes of a connection's unhandled input at most (the frame limit).
#[cfg(target_os = "linux")]
const MAX_PENDING: usize = 8 << 20;

/// Whether this platform can hand connections over.
pub const SUPPORTED: bool = cfg!(target_os = "linux");

/// One player's connection between two server processes.
#[derive(Debug)]
pub(crate) struct Handed {
    pub(crate) stream: std::net::TcpStream,
    pub(crate) profile: GameProfile,
    /// The client's address (forwarded by a proxy, if any).
    pub(crate) address: SocketAddr,
    pub(crate) protocol: i32,
    pub(crate) info: ClientInfo,
    pub(crate) brand: Option<String>,
    pub(crate) standing: Option<Standing>,
    /// Compression threshold (negative: off).
    pub(crate) threshold: i32,
    /// Cipher states ([`soulshale_protocol::cipher::Cfb8::state`]) of reading and writing.
    pub(crate) read_cipher: Option<[u8; 32]>,
    pub(crate) write_cipher: Option<[u8; 32]>,
    /// Bytes read (decrypted) that were no complete packet yet.
    pub(crate) pending: Vec<u8>,
}

/// The listening socket and the players' connections a server hands to its successor.
#[derive(Debug, Default)]
pub struct Package {
    pub(crate) listener: Option<std::net::TcpListener>,
    pub(crate) connections: Vec<Handed>,
}

impl Package {
    /// Takes the listening socket out (for [`crate::Network::start_inherited`]).
    pub fn take_listener(&mut self) -> Option<std::net::TcpListener> {
        self.listener.take()
    }

    /// The players in the package.
    pub fn players(&self) -> usize {
        self.connections.len()
    }

    /// Replaces this process with `program` (with `args`), which takes the package over. Every
    /// other descriptor is closed by the exec (a plugin's server socket, files), so the new
    /// process starts clean. Returns only if the exec failed; the package is lost then.
    #[cfg(target_os = "linux")]
    pub fn exec(self, program: &std::path::Path, args: &[std::ffi::OsString]) -> std::io::Error {
        use std::os::fd::AsRawFd;
        use std::os::unix::process::CommandExt;
        let mut keep: Vec<i32> = Vec::with_capacity(self.connections.len().saturating_add(2));
        keep.extend(self.listener.as_ref().map(AsRawFd::as_raw_fd));
        keep.extend(self.connections.iter().map(|c| c.stream.as_raw_fd()));
        let memfd = match memory_file(&self.encode()) {
            Ok(fd) => fd,
            Err(e) => return e,
        };
        keep.push(memfd.as_raw_fd());
        if let Err(e) = close_on_exec_except(&keep) {
            return e;
        }
        let err = std::process::Command::new(program)
            .args(args)
            .env(ENV, memfd.as_raw_fd().to_string())
            .exec();
        // Still here: the descriptors stay with this process, which ends.
        drop(memfd);
        err
    }

    #[cfg(not(target_os = "linux"))]
    pub fn exec(self, _program: &std::path::Path, _args: &[std::ffi::OsString]) -> std::io::Error {
        std::io::ErrorKind::Unsupported.into()
    }

    /// The package the previous process left in [`ENV`], if it replaced itself with this one.
    /// `Err` when there was one that cannot be read (its connections are closed).
    ///
    /// # Safety
    ///
    /// Removes [`ENV`] from the environment: call it before the process starts threads.
    #[cfg(target_os = "linux")]
    pub unsafe fn inherited() -> Option<Result<Self, String>> {
        use std::io::Read;
        use std::os::fd::FromRawFd;
        let value = std::env::var(ENV).ok()?;
        // SAFETY: the caller guarantees that no other thread runs yet.
        unsafe { std::env::remove_var(ENV) };
        let fd = match value.parse::<i32>() {
            Ok(fd) if fd > 2 => fd,
            _ => return Some(Err(format!("invalid {ENV}"))),
        };
        // SAFETY: the previous process passed this descriptor (its memory file) to this one
        // for this purpose only; nothing else here owns it.
        let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
        let mut data = Vec::new();
        if let Err(e) = file.read_to_end(&mut data) {
            return Some(Err(format!("cannot read the handover: {e}")));
        }
        drop(file);
        Some(Self::decode(&data, fd))
    }

    #[cfg(not(target_os = "linux"))]
    pub unsafe fn inherited() -> Option<Result<Self, String>> {
        None
    }

    #[cfg(target_os = "linux")]
    fn encode(&self) -> Vec<u8> {
        use std::os::fd::AsRawFd;
        let mut out = MAGIC.to_vec();
        let listener = self.listener.as_ref().map_or(-1, AsRawFd::as_raw_fd);
        out.extend_from_slice(&listener.to_be_bytes());
        write_len(&mut out, self.connections.len());
        for c in &self.connections {
            out.extend_from_slice(&c.stream.as_raw_fd().to_be_bytes());
            c.profile.encode(&mut out);
            write_str(&mut out, &c.address.to_string());
            out.extend_from_slice(&c.protocol.to_be_bytes());
            let info = soulshale_protocol::frame::encode_body(&ClientInformation(c.info.clone()));
            write_len(&mut out, info.len());
            out.extend_from_slice(&info);
            write_str(&mut out, c.brand.as_deref().unwrap_or_default());
            out.push(c.standing.map_or(0xFF, Standing::bits));
            out.extend_from_slice(&c.threshold.to_be_bytes());
            for cipher in [&c.read_cipher, &c.write_cipher] {
                out.push(u8::from(cipher.is_some()));
                out.extend_from_slice(cipher.as_ref().unwrap_or(&[0; 32]));
            }
            write_len(&mut out, c.pending.len());
            out.extend_from_slice(&c.pending);
        }
        out
    }

    /// Reads a package; takes every descriptor it names (but `memfd`) even if a later part is
    /// invalid, so none stays open unowned.
    #[cfg(target_os = "linux")]
    fn decode(data: &[u8], memfd: i32) -> Result<Self, String> {
        let mut taken = Vec::new();
        let mut take = |fd: i32| -> Option<std::os::fd::OwnedFd> {
            use std::os::fd::FromRawFd;
            if fd <= 2 || fd == memfd || taken.contains(&fd) {
                return None;
            }
            taken.push(fd);
            // SAFETY: the previous process named this descriptor once in the package for this
            // process (checked above); nothing else here owns it.
            let owned = unsafe { std::os::fd::OwnedFd::from_raw_fd(fd) };
            // Inherited without close-on-exec: set it again for the programs this one starts.
            // SAFETY: fcntl on a descriptor this process owns (above).
            unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) };
            Some(owned)
        };
        let mut r = Reader::new(data);
        let bad = |e: soulshale_protocol::Error| format!("invalid handover: {e}");
        if r.take(MAGIC.len()).map_err(bad)? != MAGIC {
            return Err("the handover is of another format version".to_owned());
        }
        let mut package = Self {
            listener: take(r.i32().map_err(bad)?).map(Into::into),
            connections: Vec::new(),
        };
        let count = r.varint().map_err(bad)?;
        for _ in 0..usize::try_from(count).unwrap_or(0).min(MAX_CONNECTIONS) {
            let Some(stream) = take(r.i32().map_err(bad)?) else {
                return Err("invalid handover: a connection's descriptor".to_owned());
            };
            package
                .connections
                .push(read_connection(&mut r, stream.into()).map_err(bad)?);
        }
        Ok(package)
    }
}

/// One connection of a package after its descriptor.
#[cfg(target_os = "linux")]
fn read_connection(
    r: &mut Reader<'_>,
    stream: std::net::TcpStream,
) -> soulshale_protocol::Result<Handed> {
    use soulshale_protocol::Error;
    let profile = GameProfile::decode(r)?;
    let address = r
        .string(64)?
        .parse()
        .map_err(|_| Error::Invalid("address"))?;
    let protocol = r.i32()?;
    let info_len = usize::try_from(r.varint()?).map_err(|_| Error::Invalid("length"))?;
    let info = match ServerboundConfiguration::decode(r.take(info_len)?)? {
        ServerboundConfiguration::ClientInformation(info) => info.0,
        _ => return Err(Error::Invalid("client information")),
    };
    let brand = String::decode_limited(r, 128)?;
    let standing = r.u8()?;
    let threshold = r.i32()?;
    let mut ciphers = [None, None];
    for cipher in &mut ciphers {
        let on = r.u8()? != 0;
        let state = r.array::<32>()?;
        *cipher = on.then_some(state);
    }
    let pending_len = usize::try_from(r.varint()?).map_err(|_| Error::Invalid("length"))?;
    if pending_len > MAX_PENDING {
        return Err(Error::Invalid("pending bytes"));
    }
    let [read_cipher, write_cipher] = ciphers;
    Ok(Handed {
        stream,
        profile,
        address,
        protocol,
        info,
        brand: (!brand.is_empty()).then_some(brand),
        standing: (standing != 0xFF).then(|| Standing::from_bits(standing)),
        threshold,
        read_cipher,
        write_cipher,
        pending: r.take(pending_len)?.to_vec(),
    })
}

/// A memory-only file (`memfd`) with `data`, read from the start.
#[cfg(target_os = "linux")]
fn memory_file(data: &[u8]) -> std::io::Result<std::os::fd::OwnedFd> {
    use std::io::{Seek, Write};
    use std::os::fd::FromRawFd;
    // SAFETY: a constant C string; the call creates a new descriptor.
    let fd = unsafe { libc::memfd_create(c"soulshale-handover".as_ptr(), 0) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: memfd_create returned this new descriptor, owned by nobody else.
    let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
    file.write_all(data)?;
    file.rewind()?;
    Ok(file.into())
}

/// Marks every open descriptor above standard error close-on-exec except `keep`, which lose
/// the mark.
#[cfg(target_os = "linux")]
fn close_on_exec_except(keep: &[i32]) -> std::io::Result<()> {
    let open: Vec<i32> = std::fs::read_dir("/proc/self/fd")?
        .filter_map(|e| e.ok()?.file_name().to_str()?.parse().ok())
        .collect();
    for fd in open.into_iter().filter(|fd| *fd > 2) {
        let flag = if keep.contains(&fd) {
            0
        } else {
            libc::FD_CLOEXEC
        };
        // SAFETY: fcntl only changes the descriptor flag; a descriptor closed meanwhile (the
        // directory listing's own) makes it fail harmlessly.
        unsafe { libc::fcntl(fd, libc::F_SETFD, flag) };
    }
    Ok(())
}
