//! The outbound side of a connection: an unbounded channel bounded by bytes (SEC-17) and the
//! writer task that frames, compresses, encrypts and writes with one syscall per batch.
//!
//! A connection starts out writing whatever is queued as soon as it can. Once its owner calls
//! [`Outbound::flush`] (a world at the end of each tick), the writer waits for the flushes
//! instead: one wake-up and one write per tick, not one per packet.

use crate::compression::{self, AutoLevel};
use crate::oversized::{self, Oversized};
use crate::sent_log::SentLog;
use crate::urgent::Urgent;
use soulshale_multiversion::ClientboundHalf;
use soulshale_protocol::compress::Codec;
use soulshale_protocol::frame::{
    FrameEncoder, encode_body, encode_frame, for_each_body, for_each_id,
};
use soulshale_protocol::tap::{Around, BatchMark, PacketTap, Peer, Stage, Verdict};
use soulshale_protocol::{Direction, Packet, SharedPacket, State};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::sync::{Notify, mpsc};

/// A message to a connection's writer.
#[derive(Debug)]
pub(crate) enum Out {
    /// An encoded packet body owned by this connection.
    Body(Vec<u8>),
    /// A shared packet.
    Shared(Arc<SharedPacket>),
    /// Frames built with [`encode_frame`] for a compression threshold, and what their
    /// encoder knows about their packet types (for the packet tap).
    Batch(Vec<u8>, Option<usize>, BatchMark),
    /// An encoded packet body the listeners of the packet tap do not see.
    Untapped(Vec<u8>),
    /// Compression on from here (sent after `login_compression`).
    Compression(i32),
    /// Encryption on from here (after the key exchange).
    Encryption([u8; 16]),
    /// Translate every packet from here for a client of an older version.
    Adapter(Box<ClientboundHalf>),
    /// The protocol state of the packets from here (for the packet tap).
    State(State),
    /// The player this connection belongs to and its address, the forwarded one behind a
    /// proxy (for the packet tap).
    Player(u128, std::net::SocketAddr),
    /// Wakes the writer for [`Urgent`] bodies.
    Wake,
    /// Flush and close the connection.
    Close,
    /// Continue the encryption of a connection another process wrote to
    /// ([`soulshale_protocol::cipher::Cfb8::state`]).
    Resume(Box<[u8; 32]>),
    /// Write what is queued, then give the socket and the cipher state back instead of
    /// closing (a handover to a new server process).
    Detach(tokio::sync::oneshot::Sender<Detached>),
}

/// A TCP writer's socket and cipher state after [`Out::Detach`].
#[derive(Debug)]
pub(crate) struct Detached {
    pub(crate) socket: tokio::net::tcp::OwnedWriteHalf,
    pub(crate) cipher: Option<[u8; 32]>,
}

/// What a queued message costs besides its payload: the message in the channel's block, the
/// link to the next slot of the block and the allocator's rounding of its buffer. Counting only
/// the payload let a client that stopped reading queue messages of a byte or less up to the
/// byte limit while holding many times that in memory (SEC-17).
const ENTRY_COST: usize = size_of::<Out>() + 8 + 32;

impl Out {
    /// What this message counts against the connection's outbound limit: its payload and what
    /// it costs to hold it.
    fn queued(&self) -> usize {
        let payload = match self {
            Out::Body(body) | Out::Untapped(body) => charge(body.len()),
            Out::Shared(packet) => charge(packet.len()),
            Out::Batch(frames, ..) => frames.len(),
            _ => 0,
        };
        payload.saturating_add(ENTRY_COST)
    }
}

/// Sends packets to one connection. Cheap to clone; usable from any thread.
#[derive(Debug, Clone)]
pub struct Outbound {
    tx: mpsc::UnboundedSender<Out>,
    queued: Arc<AtomicUsize>,
    max_bytes: usize,
    closed: Arc<AtomicBool>,
    /// The last compression threshold queued ([`NO_COMPRESSION`] = off).
    threshold: Arc<AtomicUsize>,
    /// The last packets the writer wrote.
    sent: Arc<SentLog>,
    /// The connection's number for the packet tap.
    connection: u64,
    /// Writes wait for [`Outbound::flush`].
    flushes: Arc<Flushes>,
    /// [`Outbound::is_congested`].
    congested: Arc<AtomicBool>,
    /// [`Outbound::close_cause`].
    cause: Arc<OnceLock<String>>,
    /// What plugins send while a received packet passes their listeners.
    urgent: Arc<Urgent>,
}

/// The writer's side of [`Outbound::flush`].
#[derive(Debug, Default)]
pub(crate) struct Flushes {
    /// Set by the first flush: from then on the writer waits for flushes.
    deferred: AtomicBool,
    notify: Notify,
}

/// Most bytes one packet counts against the outbound limit: a single large packet (a big
/// inventory) is not a client that reads too slowly; many of them still are.
const MAX_CHARGE: usize = 2 << 20;

/// The bytes a packet of `len` bytes counts against the outbound limit.
fn charge(len: usize) -> usize {
    len.min(MAX_CHARGE)
}

/// [`Outbound::threshold`] value for compression off.
const NO_COMPRESSION: usize = usize::MAX;
/// Queued bytes that start a write without waiting for the flush (the chunks of a join).
const FLUSH_BYTES: usize = 128 * 1024;
/// The longest a deferred write waits for a flush (a player between worlds, a stalled tick).
const FLUSH_FALLBACK: Duration = Duration::from_millis(250);
/// Share of the outbound limit queued from which [`Outbound::is_congested`] holds chunks back,
/// so a burst of chunks on a slow writer waits instead of reaching the limit (#601).
const CONGESTED_SHARE: usize = 4;

impl Outbound {
    pub(crate) fn new(max_bytes: usize, connection: u64) -> (Self, OutReceiver, Arc<AtomicUsize>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let queued = Arc::new(AtomicUsize::new(0));
        let closed = Arc::new(AtomicBool::new(false));
        let flushes = Arc::new(Flushes::default());
        let congested = Arc::new(AtomicBool::new(false));
        let cause = Arc::new(OnceLock::new());
        let urgent = Arc::new(Urgent::default());
        let rx = OutReceiver {
            rx,
            closed: Arc::clone(&closed),
            flushes: Arc::clone(&flushes),
            congested: Arc::clone(&congested),
            cause: Arc::clone(&cause),
            urgent: Arc::clone(&urgent),
        };
        (
            Self {
                tx,
                queued: Arc::clone(&queued),
                max_bytes,
                closed,
                threshold: Arc::new(AtomicUsize::new(NO_COMPRESSION)),
                sent: Arc::new(SentLog::new()),
                connection,
                flushes,
                congested,
                cause,
                urgent,
            },
            rx,
            queued,
        )
    }

    /// Queues `msg`; `more` is what it queues besides itself (the bodies of [`Urgent`]).
    fn push(&self, msg: Out, more: usize) -> bool {
        if self.closed.load(Ordering::Relaxed) {
            return false;
        }
        let bytes = msg.queued().saturating_add(more);
        let total = self
            .queued
            .fetch_add(bytes, Ordering::Relaxed)
            .saturating_add(bytes);
        if total > self.max_bytes {
            // The client does not read fast enough: drop it instead of buffering (SEC-17).
            let _ = self.cause.set(format!(
                "the client did not read fast enough ({total} bytes queued for it, the limit \
                 is {})",
                self.max_bytes
            ));
            self.close();
            return false;
        }
        let sent = self.tx.send(msg).is_ok();
        if total >= FLUSH_BYTES && self.flushes.deferred.load(Ordering::Relaxed) {
            self.flushes.notify.notify_one();
        }
        sent
    }

    /// Writes what is queued; from the first call on, the connection writes only on these
    /// calls (and when much is queued, or after [`FLUSH_FALLBACK`]). Its owner calls this once
    /// per tick, after the tick's packets.
    pub fn flush(&self) {
        self.flushes.deferred.store(true, Ordering::Relaxed);
        if self.queued.load(Ordering::Relaxed) > 0 {
            self.flushes.notify.notify_one();
        }
    }

    /// Queues a typed packet. Returns false if the connection is closed or overloaded.
    pub fn send<P: Packet>(&self, packet: &P) -> bool {
        self.push(Out::Body(encode_body(packet)), 0)
    }

    /// Queues an encoded body.
    pub fn send_body(&self, body: Vec<u8>) -> bool {
        self.push(Out::Body(body), 0)
    }

    /// Queues an encoded body that the listeners of the packet tap do not see (a packet a
    /// plugin sends past them). Sent while a received packet of this connection passes the
    /// listeners, it goes out ahead of the packets they have not seen yet ([`Urgent`]).
    pub fn send_untapped(&self, body: Vec<u8>) -> bool {
        let n = body.len();
        if !Urgent::current(self.connection) {
            return self.push(Out::Untapped(body), 0);
        }
        if self.closed.load(Ordering::Relaxed) {
            return false;
        }
        self.urgent.push(body);
        let sent = self.push(Out::Wake, n);
        if self.flushes.deferred.load(Ordering::Relaxed) {
            self.flushes.notify.notify_one();
        }
        sent
    }

    /// Shows the listeners of `tap` a received packet of this connection with `f`, in the
    /// connection's turn ([`Urgent`]); without serverbound listeners just runs `f`.
    #[inline]
    pub(crate) fn inbound<R>(&self, tap: &PacketTap, f: impl FnOnce() -> R) -> R {
        if tap.active(Direction::Serverbound) {
            self.urgent.inbound(self.connection, f)
        } else {
            f()
        }
    }

    /// The connection's number for the packet tap.
    pub(crate) fn connection(&self) -> u64 {
        self.connection
    }

    /// Queues many packets as one entry: frames built with [`encode_frame`] for `threshold`
    /// (best this connection's, [`Outbound::threshold`]). The packets of a batch pass the
    /// receiver stage of the packet tap only: whoever encodes them for many receivers runs
    /// the broadcast stage there ([`PacketTap::shared`]). `mark` lets the writer skip looking
    /// into the batch ([`PacketTap::batch_mark`]); [`BatchMark::UNKNOWN`] is always right.
    pub fn send_batch(&self, frames: Vec<u8>, threshold: Option<usize>, mark: BatchMark) -> bool {
        self.push(Out::Batch(frames, threshold, mark), 0)
    }

    /// The compression threshold the connection's writer uses once everything queued so far
    /// is written.
    pub fn threshold(&self) -> Option<usize> {
        let t = self.threshold.load(Ordering::Relaxed);
        (t != NO_COMPRESSION).then_some(t)
    }

    /// Whether the connection should get no more bulk data (chunks) now: the writer waits for
    /// the socket (the link is slower than what was sent), or a large part of the outbound
    /// limit is queued (the writer is slower than the senders, e.g. on a busy CPU).
    pub fn is_congested(&self) -> bool {
        self.congested.load(Ordering::Relaxed)
            || self.queued.load(Ordering::Relaxed) >= self.max_bytes / CONGESTED_SHARE
    }

    /// Queues a shared packet.
    pub fn send_shared(&self, packet: &Arc<SharedPacket>) -> bool {
        self.push(Out::Shared(Arc::clone(packet)), 0)
    }

    pub(crate) fn control(&self, msg: Out) -> bool {
        if let Out::Compression(t) = msg {
            let t = usize::try_from(t).unwrap_or(NO_COMPRESSION);
            self.threshold.store(t, Ordering::Relaxed);
        }
        self.push(msg, 0)
    }

    /// Asks the writer to write what is queued, then give its socket and cipher state back
    /// ([`Out::Detach`]); `None` once the connection is closed.
    pub(crate) fn detach(&self) -> Option<tokio::sync::oneshot::Receiver<Detached>> {
        let (to, from) = tokio::sync::oneshot::channel();
        let queued = self.push(Out::Detach(to), 0);
        self.flushes.notify.notify_one();
        queued.then_some(from)
    }

    /// Flushes what is queued and closes the connection.
    pub fn close(&self) {
        if !self.closed.swap(true, Ordering::Relaxed) {
            // Counted like every other message, so that the writer's subtraction of it leaves
            // the connection's count at zero.
            self.queued.fetch_add(ENTRY_COST, Ordering::Relaxed);
            let _ = self.tx.send(Out::Close);
            self.flushes.notify.notify_one();
        }
    }

    /// The record of the last packets written, shared with the writer.
    pub(crate) fn sent_log(&self) -> Arc<SentLog> {
        Arc::clone(&self.sent)
    }

    /// Whether the connection was closed (by [`Outbound::close`] or its writer ending).
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Relaxed)
    }

    /// Why the connection itself closed: the outbound limit was reached, or writing to the
    /// socket failed. `None` while open and after a plain [`Outbound::close`].
    pub(crate) fn close_cause(&self) -> Option<&str> {
        self.cause.get().map(String::as_str)
    }
}

/// The writer's end of an [`Outbound`]. Dropping it (the writer ended) closes the connection
/// for the senders, so [`Outbound::is_closed`] reads one flag instead of the channel state
/// the writer changes with every message.
#[derive(Debug)]
pub(crate) struct OutReceiver {
    rx: mpsc::UnboundedReceiver<Out>,
    closed: Arc<AtomicBool>,
    flushes: Arc<Flushes>,
    congested: Arc<AtomicBool>,
    cause: Arc<OnceLock<String>>,
    urgent: Arc<Urgent>,
}

impl OutReceiver {
    pub(crate) async fn recv(&mut self) -> Option<Out> {
        self.rx.recv().await
    }

    /// The next message to write: at once until the first [`Outbound::flush`], then after
    /// a flush (or [`FLUSH_FALLBACK`]). `None`: every sender is gone. With `idle`, returns
    /// [`Next::Idle`] once nothing came for [`IDLE_RELEASE`] (the writer then releases its
    /// buffers).
    async fn next_write(&mut self, idle: bool) -> Next {
        let mut waited = Duration::ZERO;
        loop {
            if !self.flushes.deferred.load(Ordering::Relaxed) {
                return self.rx.recv().await.map_or(Next::Gone, Next::Msg);
            }
            let _ = tokio::time::timeout(FLUSH_FALLBACK, self.flushes.notify.notified()).await;
            match self.rx.try_recv() {
                Ok(msg) => return Next::Msg(msg),
                Err(mpsc::error::TryRecvError::Empty) => {}
                Err(mpsc::error::TryRecvError::Disconnected) => return Next::Gone,
            }
            waited = waited.saturating_add(FLUSH_FALLBACK);
            if idle && waited >= IDLE_RELEASE {
                return Next::Idle;
            }
        }
    }

    pub(crate) fn try_recv(&mut self) -> Result<Out, mpsc::error::TryRecvError> {
        self.rx.try_recv()
    }

    /// Records why the writer ends ([`Outbound::close_cause`]); the first cause stays.
    fn fail(&self, why: String) {
        let _ = self.cause.set(why);
    }
}

impl Drop for OutReceiver {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::Relaxed);
    }
}

/// Capacity of a writer's buffers kept after a write; larger ones are released.
const IDLE_BUFFER_MAX: usize = 64 * 1024;
/// A writer that wrote nothing for this long releases its buffers entirely.
const IDLE_RELEASE: Duration = Duration::from_secs(1);

/// What [`OutReceiver::next_write`] got.
enum Next {
    Msg(Out),
    /// Every sender is gone.
    Gone,
    /// Nothing to write for [`IDLE_RELEASE`].
    Idle,
}

/// A writer's side of the packet tap: listeners see a connection's packets in the order they
/// are written, before any translation for other client versions.
struct OutTap {
    tap: Arc<PacketTap>,
    peer: Peer,
    state: State,
}

impl OutTap {
    fn new(tap: Arc<PacketTap>, peer: Peer) -> Self {
        Self {
            tap,
            peer,
            state: State::Handshake,
        }
    }

    /// Runs the listeners on a message unless no clientbound packet type has one (one load
    /// and branch). Returns what is left to write.
    #[inline]
    fn filter(&mut self, msg: Out, codec: &mut Codec) -> Option<Out> {
        match msg {
            Out::State(state) => {
                self.state = state;
                None
            }
            Out::Player(player, address) => {
                self.peer.player = player;
                self.peer.address = Some(address);
                None
            }
            msg if self.tap.active(Direction::Clientbound) => self.apply(msg, codec),
            msg => Some(msg),
        }
    }

    #[cold]
    fn apply(&self, msg: Out, codec: &mut Codec) -> Option<Out> {
        let mut around = Around::default();
        match msg {
            Out::Body(body) => {
                let verdict =
                    self.tap
                        .clientbound_around(self.peer, self.state, &body, true, &mut around);
                let kept = match verdict {
                    Verdict::Pass => Some(body),
                    Verdict::Drop => None,
                    Verdict::Replace(body) => Some(body),
                };
                if around.is_empty() {
                    return kept.map(Out::Body);
                }
                framed(&around, kept.as_deref(), codec)
            }
            Out::Shared(packet) => {
                let packet = match self.tap.shared(self.state, &packet) {
                    Verdict::Pass => packet,
                    Verdict::Drop => return None,
                    Verdict::Replace(replaced) => replaced,
                };
                let verdict = self.tap.clientbound_around(
                    self.peer,
                    self.state,
                    packet.body(),
                    false,
                    &mut around,
                );
                if !around.is_empty() {
                    return match verdict {
                        Verdict::Pass => framed(&around, Some(packet.body()), codec),
                        Verdict::Drop => framed(&around, None, codec),
                        Verdict::Replace(body) => framed(&around, Some(&body), codec),
                    };
                }
                match verdict {
                    // Still the buffer every receiver shares.
                    Verdict::Pass => Some(Out::Shared(packet)),
                    Verdict::Drop => None,
                    Verdict::Replace(body) => Some(Out::Body(body)),
                }
            }
            Out::Batch(frames, threshold, mark) => self.batch(frames, threshold, mark, codec),
            other => Some(other),
        }
    }

    /// A batch stays as it is unless it holds a packet type with a listener per receiver;
    /// then it is framed anew with the listeners' changes. (The broadcast stage ran where
    /// the batch was encoded.) A batch whose encoder found no such type is not looked into.
    fn batch(
        &self,
        frames: Vec<u8>,
        threshold: Option<usize>,
        mark: BatchMark,
        codec: &mut Codec,
    ) -> Option<Out> {
        if !self.tap.listens(Stage::Receiver) || self.tap.skips(mark) {
            return Some(Out::Batch(frames, threshold, mark));
        }
        let mut wanted = false;
        let walked = for_each_id(&frames, threshold, |id| {
            // A compressed frame hides its id: look inside.
            wanted = id.is_none_or(|id| self.tap.wants_at(Stage::Receiver, self.state, id));
            !wanted
        });
        if walked.is_err() || !wanted {
            return Some(Out::Batch(frames, threshold, mark));
        }
        let mut out = Vec::with_capacity(frames.len());
        let rebuilt = for_each_body(&frames, threshold, |body| {
            let mut around = Around::default();
            let verdict =
                self.tap
                    .clientbound_around(self.peer, self.state, body, false, &mut around);
            for before in &around.before {
                encode_frame(before, threshold, codec, &mut out)?;
            }
            match verdict {
                Verdict::Pass => encode_frame(body, threshold, codec, &mut out)?,
                Verdict::Drop => {}
                Verdict::Replace(body) => encode_frame(&body, threshold, codec, &mut out)?,
            }
            for after in &around.after {
                encode_frame(after, threshold, codec, &mut out)?;
            }
            Ok(true)
        });
        match rebuilt {
            Ok(()) if out.is_empty() => None,
            Ok(()) => Some(Out::Batch(out, threshold, BatchMark::UNKNOWN)),
            Err(_) => Some(Out::Batch(frames, threshold, mark)),
        }
    }
}

/// Runs the listeners on `msg` in the connection's turn and takes the [`Urgent`] bodies sent
/// before: they go out first, ahead of `msg` and what the listeners sent around it.
fn ordered(
    tap: &mut OutTap,
    urgent: &Urgent,
    msg: Out,
    codec: &mut Codec,
) -> (std::collections::VecDeque<Vec<u8>>, Option<Out>) {
    let _turn = tap
        .tap
        .active(Direction::Clientbound)
        .then(|| urgent.turn());
    let msg = tap.filter(msg, codec);
    (urgent.take(), msg)
}

/// A packet (`None`: cancelled) with the packets listeners sent around it, as one batch of
/// uncompressed frames that passes no listener again.
fn framed(around: &Around, body: Option<&[u8]>, codec: &mut Codec) -> Option<Out> {
    let mut out = Vec::new();
    let bodies = around
        .before
        .iter()
        .map(Vec::as_slice)
        .chain(body)
        .chain(around.after.iter().map(Vec::as_slice));
    for body in bodies {
        let start = out.len();
        if encode_frame(body, None, codec, &mut out).is_err() {
            out.truncate(start);
        }
    }
    (!out.is_empty()).then_some(Out::Batch(out, None, BatchMark::UNKNOWN))
}

/// The wire side of a TCP writer: framing, compression, encryption and the translation for
/// clients of an older version.
struct Wire {
    encoder: FrameEncoder,
    codec: Codec,
    /// `network.compression-level = "auto"`, `None` with a fixed level.
    auto: Option<AutoLevel>,
    buf: Vec<u8>,
    adapter: Option<Box<ClientboundHalf>>,
    /// The connection is in the play state.
    play: bool,
    /// [`crate::NetConfig::degrade_oversized_packets`].
    degrade: bool,
}

/// Writes `body`, or handles it as [`oversized`] when it cannot be framed. Returns false when
/// the connection is to close.
fn write_body(
    encoder: &mut FrameEncoder,
    buf: &mut Vec<u8>,
    body: &[u8],
    play: bool,
    degrade: bool,
) -> bool {
    if encoder.body(body, buf).is_ok() {
        return true;
    }
    match oversized::decide(body, play, degrade) {
        Oversized::Skip => true,
        Oversized::Close => false,
        Oversized::Split(parts) => {
            for part in &parts {
                if encoder.body(part, buf).is_err() {
                    log::warn!("Left out a slot of {} bytes: too large to send", part.len());
                }
            }
            true
        }
    }
}

/// Whether the connection stays open after a translated packet of `body` could not be framed.
fn translated_oversized(body: &[u8], play: bool, degrade: bool) -> bool {
    !matches!(oversized::decide(body, play, degrade), Oversized::Close)
}

/// Logs a packet the multi-version layer could not translate for the client (it is dropped).
fn untranslatable(
    version: soulshale_multiversion::Version,
    body: &[u8],
    e: &soulshale_protocol::Error,
) {
    let id = soulshale_protocol::codec::Reader::new(body)
        .varint()
        .unwrap_or(-1);
    log::debug!(
        "multiversion: dropped untranslatable packet {id:#04x} for {}: {e}",
        version.id
    );
}

impl Wire {
    /// Appends a message to the write buffer. Returns false when the connection is to close.
    fn write(&mut self, msg: Out) -> bool {
        let Self {
            encoder,
            codec,
            auto,
            buf,
            adapter,
            play,
            degrade,
        } = self;
        let (play, degrade) = (*play, *degrade);
        match msg {
            Out::Body(body) | Out::Untapped(body) => match adapter.as_mut() {
                Some(a) => {
                    let mut open = match a.translate(&body) {
                        Ok(Some(t)) => {
                            encoder.body(t, buf).is_ok()
                                || translated_oversized(&body, play, degrade)
                        }
                        Ok(None) => true,
                        Err(e) => {
                            untranslatable(a.version(), &body, &e);
                            true
                        }
                    };
                    while let Some(t) = a.pending() {
                        open &= encoder.body(t, buf).is_ok() || degrade;
                    }
                    open
                }
                None => write_body(encoder, buf, &body, play, degrade),
            },
            Out::Shared(p) => match adapter.as_mut() {
                Some(a) => {
                    let mut open = match a.translate_shared(&p) {
                        Some(t) => {
                            encoder.body(t, buf).is_ok()
                                || translated_oversized(p.body(), play, degrade)
                        }
                        None => true,
                    };
                    while let Some(t) = a.pending() {
                        open &= encoder.body(t, buf).is_ok() || degrade;
                    }
                    open
                }
                None => {
                    let threshold = encoder.threshold();
                    // A recompressed copy is small already.
                    let large = p.len() >= compression::MIN_BYTES && !p.is_recompressed();
                    let auto = auto.as_mut().filter(|_| large);
                    // An unencodable body yields an empty frame that is skipped below.
                    let cached = match auto {
                        // A smaller copy built for a slow connection serves every one.
                        _ if p.small_frame_built(threshold).is_some() => {
                            p.small_frame_built(threshold)
                        }
                        Some(auto) => {
                            if let Some(level) = auto.level() {
                                p.small_frame(threshold, |body| {
                                    timed_frame(
                                        body,
                                        threshold,
                                        &mut Codec::new(level),
                                        auto,
                                        level,
                                    )
                                })
                            } else {
                                let base = auto.base();
                                p.frame(threshold, |body| {
                                    timed_frame(body, threshold, codec, auto, base)
                                })
                            }
                        }
                        None => p.frame(threshold, |body| {
                            let mut f = Vec::new();
                            let _ = encode_frame(body, threshold, codec, &mut f);
                            f
                        }),
                    };
                    match cached {
                        Some(frame) if !frame.is_empty() => {
                            encoder.frame(frame, buf);
                            true
                        }
                        _ => write_body(encoder, buf, p.body(), play, degrade),
                    }
                }
            },
            Out::Batch(frames, threshold, _) => match adapter.as_mut() {
                Some(a) => for_each_body(&frames, threshold, |body| {
                    match a.translate(body) {
                        Ok(Some(t)) => encoder.body(t, buf)?,
                        Ok(None) => {}
                        Err(e) => untranslatable(a.version(), body, &e),
                    }
                    while let Some(t) = a.pending() {
                        encoder.body(t, buf)?;
                    }
                    Ok(true)
                })
                .is_ok(),
                None => encoder.batch_owned(frames, threshold, buf).is_ok(),
            },
            Out::Compression(t) => {
                encoder.set_compression(t);
                true
            }
            Out::Encryption(secret) => {
                encoder.enable_encryption(&secret);
                true
            }
            Out::Resume(state) => {
                encoder.resume_encryption(&state);
                true
            }
            Out::Adapter(a) => {
                *adapter = Some(a);
                true
            }
            Out::State(_) | Out::Player(..) | Out::Wake => true,
            Out::Close | Out::Detach(_) => false,
        }
    }
}

/// A large shared packet's frame at `level`, its compression measured for `auto`.
fn timed_frame(
    body: &[u8],
    threshold: Option<usize>,
    codec: &mut Codec,
    auto: &mut AutoLevel,
    level: i32,
) -> Vec<u8> {
    let started = std::time::Instant::now();
    let mut f = Vec::new();
    let _ = encode_frame(body, threshold, codec, &mut f);
    auto.compressed(level, body.len(), f.len(), started.elapsed());
    f
}

/// What a TCP writer holds on to while it runs.
pub(crate) struct Hold {
    /// The connection's slot of the connection limit, released when the socket is closed.
    #[allow(dead_code, reason = "held for its drop, which frees the slot")]
    pub(crate) slot: Arc<crate::limits::Slot>,
    /// [`crate::NetConfig::write_timeout`].
    pub(crate) write_timeout: Duration,
    /// [`crate::NetConfig::degrade_oversized_packets`].
    pub(crate) degrade: bool,
}

/// How long the read side of a player's connection the server ended stays open, and how many
/// bytes it drops meanwhile, so the client reads the queued packets up to the end instead of
/// a reset ([`drain`]).
const DRAIN_TIME: Duration = Duration::from_secs(10);
const DRAIN_BYTES: usize = 1 << 20;

/// Reads and drops what a client still sends after the server ended its connection, until the
/// client closes it (after the disconnect packet and the end of the stream) or the drain gives
/// up. Closing a socket with unread data sends a reset, and a client that gets it may lose the
/// packets it has not handled yet, the disconnect reason among them ("connection reset", #601).
pub(crate) async fn drain(mut read: tokio::net::tcp::OwnedReadHalf) {
    let mut buf = [0u8; 4096];
    let mut left = DRAIN_BYTES;
    let _ = tokio::time::timeout(DRAIN_TIME, async {
        while left > 0 {
            match tokio::io::AsyncReadExt::read(&mut read, &mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => left = left.saturating_sub(n),
            }
        }
    })
    .await;
}

/// Once the connection is closed, its writer gets this long to write what is still queued
/// (the disconnect packet last); then it drops the socket. A client that reads at a trickle
/// cannot keep a closed connection's writer, socket and slot.
const CLOSE_GRACE: Duration = Duration::from_secs(5);
/// Bytes a client has to take per write timeout while the writer waits on it: reading a byte
/// now and then does not keep a connection open.
const MIN_WINDOW_BYTES: usize = 16 * 1024;

/// When a writer has to be done once its connection is closed ([`CLOSE_GRACE`]).
struct Closing {
    closed: Arc<AtomicBool>,
    deadline: Option<std::time::Instant>,
}

impl Closing {
    /// The time left before the writer gives up: `None` while the connection is open.
    fn left(&mut self) -> Option<Duration> {
        if self.deadline.is_none() && self.closed.load(Ordering::Relaxed) {
            self.deadline = std::time::Instant::now().checked_add(CLOSE_GRACE);
        }
        self.deadline
            .map(|d| d.saturating_duration_since(std::time::Instant::now()))
    }
}

/// Writes all of `data`, giving up once the socket takes no byte for `timeout`, less than
/// [`MIN_WINDOW_BYTES`] in a `timeout`, or the connection was closed [`CLOSE_GRACE`] ago: a
/// client that stops reading cannot keep its socket and queue open.
async fn write_bounded<W: tokio::io::AsyncWrite + Unpin>(
    socket: &mut W,
    mut data: &[u8],
    timeout: Duration,
    closing: &mut Closing,
) -> std::io::Result<()> {
    let mut window = std::time::Instant::now();
    let mut window_bytes = 0usize;
    while !data.is_empty() {
        let wait = match closing.left() {
            Some(left) if left.is_zero() => return Err(std::io::ErrorKind::TimedOut.into()),
            Some(left) => left.min(timeout),
            None => timeout,
        };
        let n = tokio::time::timeout(wait, socket.write(data))
            .await
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::TimedOut))??;
        if n == 0 {
            return Err(std::io::ErrorKind::WriteZero.into());
        }
        data = data.get(n..).unwrap_or_default();
        window_bytes = window_bytes.saturating_add(n);
        if window.elapsed() >= timeout {
            if window_bytes < MIN_WINDOW_BYTES {
                return Err(std::io::ErrorKind::TimedOut.into());
            }
            window = std::time::Instant::now();
            window_bytes = 0;
        }
    }
    Ok(())
}

/// Writes to a TCP socket.
#[allow(
    clippy::too_many_arguments,
    reason = "the parts of one connection's writer"
)]
pub(crate) async fn tcp_writer(
    mut socket: tokio::net::tcp::OwnedWriteHalf,
    mut rx: OutReceiver,
    queued: Arc<AtomicUsize>,
    levels: compression::Levels,
    sent: Arc<SentLog>,
    tap: Arc<PacketTap>,
    peer: Peer,
    hold: Hold,
) {
    let mut wire = Wire {
        encoder: FrameEncoder::new(),
        codec: Codec::new(levels.base),
        auto: levels.auto.then(|| AutoLevel::new(levels.base)),
        buf: Vec::with_capacity(8192),
        adapter: None,
        play: false,
        degrade: hold.degrade,
    };
    let congested = Arc::clone(&rx.congested);
    let mut closing = Closing {
        closed: Arc::clone(&rx.closed),
        deadline: None,
    };
    let mut tap = OutTap::new(tap, peer);
    let mut open = true;
    // A full buffer was written with messages left in the queue.
    let mut more = false;
    let mut detach = None;
    // The buffers hold memory from a write since the last release.
    let mut holds = true;
    while open {
        let first = if more {
            rx.try_recv().ok()
        } else {
            match rx.next_write(holds).await {
                Next::Msg(msg) => Some(msg),
                Next::Gone => None,
                Next::Idle => {
                    wire.buf = Vec::new();
                    wire.encoder.trim(0);
                    holds = false;
                    continue;
                }
            }
        };
        holds = true;
        let Some(first) = first else {
            if more {
                more = false;
                continue;
            }
            break;
        };
        let ms = sent.now_ms();
        let mut next = Some(first);
        more = false;
        while let Some(msg) = next.take() {
            let consumed = msg.queued();
            let (early, msg) = ordered(&mut tap, &rx.urgent, msg, &mut wire.codec);
            let consumed = early
                .iter()
                // The bodies ride along with the `Wake` entry that was queued for them, so
                // they carry no `ENTRY_COST` of their own.
                .map(|body| charge(body.len()))
                .fold(consumed, usize::saturating_add);
            for msg in early.into_iter().map(Out::Untapped).chain(msg) {
                record(&sent, ms, &msg);
                if let Out::Detach(to) = msg {
                    detach = Some(to);
                    open = false;
                    break;
                }
                let closing = matches!(msg, Out::Close);
                // The packet tap takes the state messages and keeps the state.
                wire.play = tap.state == State::Play;
                open = wire.write(msg);
                if !open {
                    if !closing {
                        rx.fail("a packet could not be framed (too large)".to_owned());
                    }
                    break;
                }
            }
            queued.fetch_sub(consumed, Ordering::Relaxed);
            if !open {
                break;
            }
            if wire.buf.len() < 256 * 1024 {
                next = rx.try_recv().ok();
            } else {
                more = true;
            }
        }
        if !wire.buf.is_empty() {
            let done = match socket.try_write(&wire.buf) {
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => 0,
                Err(e) => {
                    rx.fail(format!("writing to the socket failed: {e}"));
                    break;
                }
            };
            if done < wire.buf.len() {
                // The link is slower than what was sent: the senders hold back meanwhile.
                congested.store(true, Ordering::Relaxed);
                let started = std::time::Instant::now();
                let written = write_bounded(
                    &mut socket,
                    wire.buf.get(done..).unwrap_or_default(),
                    hold.write_timeout,
                    &mut closing,
                )
                .await;
                congested.store(false, Ordering::Relaxed);
                if let Err(e) = written {
                    rx.fail(if e.kind() == std::io::ErrorKind::TimedOut {
                        format!(
                            "the client took too little data for {} s (write timeout)",
                            hold.write_timeout.as_secs()
                        )
                    } else {
                        format!("writing to the socket failed: {e}")
                    });
                    break;
                }
                if let Some(auto) = &mut wire.auto {
                    auto.waited(wire.buf.len().saturating_sub(done), started.elapsed());
                }
            }
            wire.buf.clear();
        }
        // Bursts (the chunks of a join) grow the buffers; give that memory back.
        if wire.buf.capacity() > IDLE_BUFFER_MAX {
            wire.buf = Vec::with_capacity(8192);
        }
        wire.encoder.trim(IDLE_BUFFER_MAX);
    }
    // A failed write leaves the stream in an unknown state: it ends instead.
    if let Some(to) = detach.filter(|_| rx.cause.get().is_none()) {
        let cipher = wire.encoder.cipher_state();
        let _ = to.send(Detached { socket, cipher });
        return;
    }
    let shutdown = closing
        .left()
        .map_or(hold.write_timeout, |left| left.min(hold.write_timeout));
    let _ = tokio::time::timeout(shutdown, socket.shutdown()).await;
    // The socket closes here; then the connection's slot is free.
    drop(socket);
    drop(hold);
}

/// Forwards to a virtual connection: plain packet bodies, no framing, compression or cipher.
pub(crate) async fn virtual_writer(
    tx: mpsc::Sender<Vec<u8>>,
    mut rx: OutReceiver,
    queued: Arc<AtomicUsize>,
    sent: Arc<SentLog>,
    tap: Arc<PacketTap>,
    peer: Peer,
) {
    let mut adapter: Option<Box<ClientboundHalf>> = None;
    let mut tap = OutTap::new(tap, peer);
    let mut codec = Codec::default();
    'messages: while let Some(msg) = rx.recv().await {
        queued.fetch_sub(msg.queued(), Ordering::Relaxed);
        let (early, msg) = ordered(&mut tap, &rx.urgent, msg, &mut codec);
        let early = early.into_iter().map(|body| {
            // As in the TCP writer: the bodies ride along with the `Wake` entry.
            queued.fetch_sub(charge(body.len()), Ordering::Relaxed);
            Out::Untapped(body)
        });
        for msg in early.chain(msg) {
            record(&sent, sent.now_ms(), &msg);
            let mut more = Vec::new();
            let body = match msg {
                Out::Batch(frames, threshold, _) => {
                    let mut bodies = Vec::new();
                    if for_each_body(&frames, threshold, |body| {
                        match adapter.as_mut() {
                            Some(a) => {
                                match a.translate(body) {
                                    Ok(Some(t)) => bodies.push(t.to_vec()),
                                    Ok(None) => {}
                                    Err(e) => untranslatable(a.version(), body, &e),
                                }
                                while let Some(t) = a.pending() {
                                    bodies.push(t.to_vec());
                                }
                            }
                            None => bodies.push(body.to_vec()),
                        }
                        Ok(true)
                    })
                    .is_err()
                    {
                        break 'messages;
                    }
                    for body in bodies {
                        if tx.send(body).await.is_err() {
                            return;
                        }
                    }
                    continue;
                }
                Out::Body(b) | Out::Untapped(b) => match adapter.as_mut() {
                    Some(a) => {
                        let version = a.version();
                        let t = a
                            .translate(&b)
                            .unwrap_or_else(|e| {
                                untranslatable(version, &b, &e);
                                None
                            })
                            .map(<[u8]>::to_vec);
                        while let Some(t) = a.pending() {
                            more.push(t.to_vec());
                        }
                        t
                    }
                    None => Some(b),
                },
                Out::Shared(p) => match adapter.as_mut() {
                    Some(a) => {
                        let t = a.translate_shared(&p).map(<[u8]>::to_vec);
                        while let Some(t) = a.pending() {
                            more.push(t.to_vec());
                        }
                        t
                    }
                    None => Some(p.body().to_vec()),
                },
                Out::Adapter(a) => {
                    adapter = Some(a);
                    continue;
                }
                Out::Compression(_)
                | Out::Encryption(_)
                | Out::Resume(_)
                | Out::State(_)
                | Out::Player(..)
                | Out::Wake => continue,
                Out::Close | Out::Detach(_) => break 'messages,
            };
            if let Some(body) = body
                && tx.send(body).await.is_err()
            {
                break 'messages;
            }
            for body in more {
                if tx.send(body).await.is_err() {
                    return;
                }
            }
        }
    }
}

/// Notes a packet message in the connection's [`SentLog`] (before any version translation,
/// so the names are this version's).
fn record(sent: &SentLog, ms: u64, msg: &Out) {
    match msg {
        Out::Body(body) | Out::Untapped(body) => sent.body(ms, body),
        Out::Shared(p) => sent.shared(ms, p.id(), p.len()),
        Out::Batch(frames, threshold, _) => sent.frames(ms, frames, threshold.is_some()),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soulshale_protocol::tap::{Interceptor, Mask};

    /// A peer that stops reading makes the write fail after the timeout instead of hanging;
    /// one that reads gets everything.
    #[test]
    fn writes_give_up_without_progress() {
        let Ok(rt) = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
        else {
            panic!("runtime");
        };
        rt.block_on(async {
            let timeout = Duration::from_millis(50);
            let (mut stalled, _peer) = tokio::io::duplex(64);
            let mut open_conn = Closing {
                closed: Arc::new(AtomicBool::new(false)),
                deadline: None,
            };
            let r = write_bounded(&mut stalled, &[0; 4096], timeout, &mut open_conn).await;
            assert_eq!(r.map_err(|e| e.kind()), Err(std::io::ErrorKind::TimedOut));
            // A closed connection past its grace gives up even though the peer reads.
            let (mut reading, mut drain) = tokio::io::duplex(64);
            tokio::spawn(async move {
                let _ = tokio::io::copy(&mut drain, &mut tokio::io::sink()).await;
            });
            let mut closed = Closing {
                closed: Arc::new(AtomicBool::new(true)),
                deadline: Some(std::time::Instant::now()),
            };
            let r = write_bounded(&mut reading, &[0; 4096], timeout, &mut closed).await;
            assert_eq!(r.map_err(|e| e.kind()), Err(std::io::ErrorKind::TimedOut));
            let (mut open, mut reader) = tokio::io::duplex(64);
            let read = tokio::spawn(async move {
                let mut all = Vec::new();
                let _ = tokio::io::AsyncReadExt::read_to_end(&mut reader, &mut all).await;
                all.len()
            });
            assert!(
                write_bounded(
                    &mut open,
                    &[0; 4096],
                    Duration::from_secs(5),
                    &mut open_conn
                )
                .await
                .is_ok()
            );
            drop(open);
            assert_eq!(read.await.ok(), Some(4096));
        });
    }

    /// Listeners on packet ids 7 (rewritten per receiver), 8 (cancelled per receiver) and 9
    /// (rewritten per broadcast).
    struct Listeners;

    impl Interceptor for Listeners {
        fn broadcast(&self, _: State, id: i32, body: &[u8]) -> Verdict<Vec<u8>> {
            if id == 9 {
                Verdict::Replace([body, &[0xbb]].concat())
            } else {
                Verdict::Pass
            }
        }
        fn clientbound(&self, peer: Peer, state: State, id: i32, body: &[u8]) -> Verdict<Vec<u8>> {
            assert_eq!(state, State::Play);
            match id {
                7 => Verdict::Replace([body, &[u8::try_from(peer.player).unwrap_or(0)]].concat()),
                8 => Verdict::Drop,
                _ => Verdict::Pass,
            }
        }
        fn clientbound_around(
            &self,
            peer: Peer,
            state: State,
            id: i32,
            body: &[u8],
            around: &mut Around,
        ) -> Verdict<Vec<u8>> {
            if id == 4 {
                around.before.push(vec![1, 0xaa]);
                around.after.push(vec![2, 0xbb]);
            }
            self.clientbound(peer, state, id, body)
        }
        fn serverbound(&self, _: Peer, _: State, _: i32, _: &[u8]) -> Verdict<Vec<u8>> {
            Verdict::Pass
        }
    }

    fn tap(listen: bool) -> OutTap {
        let tap = Arc::new(PacketTap::new());
        tap.install(Arc::new(Listeners));
        if listen {
            let mut mask = Mask::default();
            mask.set(Stage::Receiver, State::Play, 4);
            mask.set(Stage::Receiver, State::Play, 7);
            mask.set(Stage::Receiver, State::Play, 8);
            mask.set(Stage::Broadcast, State::Play, 9);
            tap.store(&mask);
        }
        let mut out = OutTap::new(
            tap,
            Peer {
                connection: 1,
                ..Peer::default()
            },
        );
        let mut codec = Codec::default();
        assert!(out.filter(Out::State(State::Play), &mut codec).is_none());
        assert!(
            out.filter(Out::Player(3, ([127, 0, 0, 1], 1).into()), &mut codec)
                .is_none()
        );
        out
    }

    fn bodies(msg: Option<Out>) -> Vec<Vec<u8>> {
        let mut bodies = Vec::new();
        match msg {
            Some(Out::Body(body)) => bodies.push(body),
            Some(Out::Shared(packet)) => bodies.push(packet.body().to_vec()),
            Some(Out::Batch(frames, threshold, _)) => {
                let walked = for_each_body(&frames, threshold, |body| {
                    bodies.push(body.to_vec());
                    Ok(true)
                });
                assert!(walked.is_ok(), "{walked:?}");
            }
            Some(other) => panic!("unexpected {other:?}"),
            None => {}
        }
        bodies
    }

    fn batch(packets: &[Vec<u8>], threshold: Option<usize>) -> Vec<u8> {
        let mut codec = Codec::default();
        let mut frames = Vec::new();
        for body in packets {
            let framed = encode_frame(body, threshold, &mut codec, &mut frames);
            assert!(framed.is_ok(), "{framed:?}");
        }
        frames
    }

    #[test]
    fn listeners_send_packets_around_a_packet() {
        let mut tap = tap(true);
        let mut codec = Codec::default();
        let around = [vec![1, 0xaa], vec![4, 1], vec![2, 0xbb]];
        assert_eq!(
            bodies(tap.filter(Out::Body(vec![4, 1]), &mut codec)),
            around
        );
        let shared = Arc::new(SharedPacket::new(vec![4, 1]));
        assert_eq!(bodies(tap.filter(Out::Shared(shared), &mut codec)), around);
        let frames = batch(&[vec![5, 1], vec![4, 1], vec![8, 1]], Some(256));
        assert_eq!(
            bodies(tap.filter(
                Out::Batch(frames, Some(256), BatchMark::UNKNOWN),
                &mut codec
            )),
            [vec![5, 1], vec![1, 0xaa], vec![4, 1], vec![2, 0xbb]]
        );
    }

    #[test]
    fn without_listeners_messages_pass_untouched() {
        let mut tap = tap(false);
        let mut codec = Codec::default();
        let frames = batch(&[vec![7, 1], vec![8, 2]], Some(256));
        let Some(Out::Batch(same, Some(256), _)) = tap.filter(
            Out::Batch(frames.clone(), Some(256), BatchMark::UNKNOWN),
            &mut codec,
        ) else {
            panic!("the batch passes");
        };
        assert_eq!(same, frames);
        let shared = Arc::new(SharedPacket::new(vec![9, 1]));
        let Some(Out::Shared(same)) = tap.filter(Out::Shared(Arc::clone(&shared)), &mut codec)
        else {
            panic!("the shared packet passes");
        };
        assert!(Arc::ptr_eq(&same, &shared));
    }

    #[test]
    fn listeners_rewrite_and_cancel_single_and_shared_packets() {
        let mut tap = tap(true);
        let mut codec = Codec::default();
        assert_eq!(
            bodies(tap.filter(Out::Body(vec![7, 1]), &mut codec)),
            [[7, 1, 3]]
        );
        assert!(tap.filter(Out::Body(vec![8, 1]), &mut codec).is_none());
        assert_eq!(
            bodies(tap.filter(Out::Body(vec![5, 1]), &mut codec)),
            [[5, 1]]
        );
        // A body of its own passes the broadcast stage here.
        assert_eq!(
            bodies(tap.filter(Out::Body(vec![9, 1]), &mut codec)),
            [[9, 1, 0xbb]]
        );
        // Packets a plugin sends past the listeners.
        assert!(matches!(
            tap.filter(Out::Untapped(vec![8, 1]), &mut codec),
            Some(Out::Untapped(_))
        ));

        // A broadcast: every receiver gets the one replacement.
        let shared = Arc::new(SharedPacket::new(vec![9, 1]));
        let Some(Out::Shared(first)) = tap.filter(Out::Shared(Arc::clone(&shared)), &mut codec)
        else {
            panic!("still a shared packet");
        };
        let Some(Out::Shared(second)) = tap.filter(Out::Shared(Arc::clone(&shared)), &mut codec)
        else {
            panic!("still a shared packet");
        };
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(first.body(), [9, 1, 0xbb]);
        // Rewritten for this receiver: a copy of its own.
        let shared = Arc::new(SharedPacket::new(vec![7, 1]));
        assert!(matches!(
            tap.filter(Out::Shared(shared), &mut codec),
            Some(Out::Body(body)) if body == [7, 1, 3]
        ));
        let shared = Arc::new(SharedPacket::new(vec![8, 1]));
        assert!(tap.filter(Out::Shared(shared), &mut codec).is_none());
    }

    #[test]
    fn batches_are_framed_anew_only_around_listened_packets() {
        let mut tap = tap(true);
        let mut codec = Codec::default();
        let big = [vec![5], vec![0x55; 600]].concat();
        for threshold in [None, Some(256)] {
            // No packet with a listener: the very same frames, also with a compressed one
            // (inflated to look inside, but not framed anew).
            let plain = batch(&[vec![5, 1], vec![6, 2]], threshold);
            let Some(Out::Batch(same, ..)) = tap.filter(
                Out::Batch(plain.clone(), threshold, BatchMark::UNKNOWN),
                &mut codec,
            ) else {
                panic!("the batch passes");
            };
            assert_eq!(same, plain);

            let mixed = batch(
                &[vec![5, 1], vec![7, 2], big.clone(), vec![8, 3], vec![6, 4]],
                threshold,
            );
            assert_eq!(
                bodies(tap.filter(Out::Batch(mixed, threshold, BatchMark::UNKNOWN), &mut codec)),
                [vec![5, 1], vec![7, 2, 3], big.clone(), vec![6, 4]]
            );
            // Everything cancelled: nothing is written.
            let cancelled = batch(&[vec![8, 1], vec![8, 2]], threshold);
            assert!(
                tap.filter(
                    Out::Batch(cancelled, threshold, BatchMark::UNKNOWN),
                    &mut codec
                )
                .is_none()
            );
        }
    }

    /// What a message counts against the limit is its payload and what it costs to hold it.
    #[test]
    fn a_message_counts_for_what_it_costs_to_hold() {
        // The message itself and the link to the next slot of the channel's block.
        assert!(ENTRY_COST >= size_of::<Out>() + 8);
        assert_eq!(Out::Wake.queued(), ENTRY_COST);
        assert_eq!(Out::State(State::Play).queued(), ENTRY_COST);
        assert_eq!(Out::Body(vec![0; 10]).queued(), 10 + ENTRY_COST);
        assert_eq!(Out::Untapped(vec![0; 3]).queued(), 3 + ENTRY_COST);
    }

    /// A client that stops reading must not be able to queue messages far beyond the limit by
    /// making each of them tiny: what it holds is counted, not just the payload.
    #[test]
    fn tiny_messages_are_limited_by_what_they_cost() {
        let limit = 64 * 1024;
        let (out, _rx, queued) = Outbound::new(limit, 1);
        let mut accepted = 0usize;
        for _ in 0..limit {
            if !out.send_body(Vec::new()) {
                break;
            }
            accepted += 1;
        }
        assert!(
            out.is_closed(),
            "{accepted} empty messages were queued without reaching the limit of {limit}"
        );
        assert!(
            accepted <= limit / ENTRY_COST,
            "{accepted} messages were queued for a limit of {limit}"
        );
        // The message that went over the limit and the closing one.
        assert!(queued.load(Ordering::Relaxed) <= limit + 2 * ENTRY_COST);
    }

    /// What the senders add to the connection's count is what the writer takes off it: the
    /// count is zero once everything is written, or the limit and `is_congested` would drift.
    #[test]
    fn the_count_is_zero_once_the_writer_took_everything() {
        let Ok(rt) = tokio::runtime::Builder::new_current_thread().build() else {
            panic!("runtime");
        };
        rt.block_on(async {
            let (out, rx, queued) = Outbound::new(1 << 20, 7);
            let (tx, mut sink) = mpsc::channel::<Vec<u8>>(64);
            let writer = tokio::spawn(virtual_writer(
                tx,
                rx,
                Arc::clone(&queued),
                out.sent_log(),
                Arc::new(PacketTap::new()),
                Peer::default(),
            ));
            let shared = Arc::new(SharedPacket::new(vec![9, 1, 2]));
            let frames = batch(&[vec![5, 1], vec![6, 2]], None);
            assert!(out.send_body(vec![1, 2, 3]));
            assert!(out.send_shared(&shared));
            assert!(out.send_batch(frames, None, BatchMark::UNKNOWN));
            assert!(out.send_untapped(vec![4, 5]));
            assert!(out.control(Out::State(State::Play)));
            assert!(out.control(Out::Wake));
            assert!(queued.load(Ordering::Relaxed) > 0);
            out.close();
            assert!(writer.await.is_ok());
            let mut written = 0;
            while let Ok(body) = sink.try_recv() {
                written += body.len();
            }
            assert!(written > 0, "the bodies went out");
            assert_eq!(queued.load(Ordering::Relaxed), 0);
        });
    }
}
