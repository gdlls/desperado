//! The block log's files (#668): who changed which block when, per world and region, so that
//! operators can look changes up and roll them back.
//!
//! A world keeps its log in `<dimension folder>/blocklog/r.<x>.<z>.sbl`, one file per region
//! of 512 × 512 blocks. A file is a sequence of frames, only ever appended. Each frame holds
//! the entries one flush wrote for the region, zstd-compressed, behind a small uncompressed
//! summary (time range, block box, count, checksum): a lookup picks the files by position and
//! skips every frame whose summary does not match without decompressing it. Block states and
//! items are stored as text (`minecraft:oak_stairs[facing=east,...]`), so the log stays
//! readable across Minecraft versions.
//!
//! Crash safety: a frame is written with one `write_all`. A frame cut off by a crash is cut
//! from the file before the next append; a frame whose checksum fails is skipped by readers.
//! Old frames go with [`Log::prune`] (age and size), which rewrites a file atomically.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use self::strings::Strings;

/// What an entry records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// A block was removed (the new block is air or a fluid).
    Break,
    /// A block was placed where air or a fluid was.
    Place,
    /// A block changed its state or became another block (a door opened, a block replaced).
    Change,
    /// Items were put into (`amount` > 0) or taken from (`amount` < 0) a container.
    Container,
    /// The text of a sign changed.
    Sign,
}

impl Action {
    /// All actions, in filter order.
    pub const ALL: [Action; 5] = [
        Action::Break,
        Action::Place,
        Action::Change,
        Action::Container,
        Action::Sign,
    ];

    /// The name in filters and lookups.
    pub fn name(self) -> &'static str {
        match self {
            Action::Break => "break",
            Action::Place => "place",
            Action::Change => "change",
            Action::Container => "container",
            Action::Sign => "sign",
        }
    }

    /// The action of a name ([`Self::name`]).
    pub fn parse(name: &str) -> Option<Action> {
        Action::ALL
            .into_iter()
            .find(|a| a.name().eq_ignore_ascii_case(name))
    }

    /// The bit of the action in [`Filter::actions`].
    pub fn bit(self) -> u8 {
        1 << self.id()
    }

    fn id(self) -> u8 {
        match self {
            Action::Break => 0,
            Action::Place => 1,
            Action::Change => 2,
            Action::Container => 3,
            Action::Sign => 4,
        }
    }

    fn from_id(id: u8) -> Option<Action> {
        Action::ALL.into_iter().find(|a| a.id() == id)
    }
}

/// Who or what made a change.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Actor {
    /// A player, with the name it had then.
    Player {
        /// The player's UUID.
        uuid: u128,
        /// The player's name.
        name: String,
    },
    /// A cause without a player, as `#name` shows it: `fire`, `water`, `lava`, `piston`,
    /// `explosion`, or an entity type without namespace (`creeper`, `enderman`).
    Cause(String),
}

impl Actor {
    /// The name shown and matched: the player's name, else `#cause`.
    pub fn label(&self) -> String {
        match self {
            Actor::Player { name, .. } => name.clone(),
            Actor::Cause(cause) => format!("#{cause}"),
        }
    }
}

/// One change of the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// When, in milliseconds since the Unix epoch.
    pub time_ms: i64,
    /// The block.
    pub pos: [i32; 3],
    /// What happened.
    pub action: Action,
    /// Who or what did it.
    pub actor: Actor,
    /// The block state before (for [`Action::Container`] the item id).
    pub old: String,
    /// The block state after (for [`Action::Container`] the item id).
    pub new: String,
    /// The block entity before, as binary NBT (a chest's items, a sign's text); for
    /// [`Action::Container`] the item stack.
    pub old_nbt: Option<Vec<u8>>,
    /// The block entity after (a sign's new text).
    pub new_nbt: Option<Vec<u8>>,
    /// Items put in (> 0) or taken out (< 0) for [`Action::Container`]; 0 otherwise.
    pub amount: i32,
}

/// A match of an actor in a [`Filter`]: a player by UUID or by name, a cause by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorMatch {
    /// The player's UUID, when known.
    pub uuid: Option<u128>,
    /// The name (a player's, or a cause without `#`), matched without case.
    pub name: String,
}

impl ActorMatch {
    fn matches(&self, actor: &Actor) -> bool {
        match actor {
            Actor::Player { uuid, name } => match self.uuid {
                Some(u) => u == *uuid,
                None => name.eq_ignore_ascii_case(&self.name),
            },
            Actor::Cause(cause) => {
                self.uuid.is_none()
                    && self
                        .name
                        .strip_prefix('#')
                        .unwrap_or(&self.name)
                        .eq_ignore_ascii_case(cause)
            }
        }
    }
}

/// Which entries a lookup wants. Empty lists and masks match everything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// Entries at or after this time (ms since the epoch).
    pub since_ms: Option<i64>,
    /// Entries at or before this time.
    pub until_ms: Option<i64>,
    /// The blocks: inclusive minimum and maximum corner.
    pub area: Option<([i32; 3], [i32; 3])>,
    /// Who: any of these.
    pub actors: Vec<ActorMatch>,
    /// Who not: none of these.
    pub excluded: Vec<ActorMatch>,
    /// The bits of the wanted [`Action`]s; 0 for all.
    pub actions: u8,
    /// Block or item ids (`minecraft:tnt`) of which the old or the new one must be one.
    pub blocks: Vec<String>,
}

impl Filter {
    fn wants_frame(&self, s: &Summary) -> bool {
        if self.since_ms.is_some_and(|t| s.max_time < t)
            || self.until_ms.is_some_and(|t| s.min_time > t)
        {
            return false;
        }
        match self.area {
            Some((min, max)) => (0..3).all(|i| s.min[i] <= max[i] && s.max[i] >= min[i]),
            None => true,
        }
    }

    /// Whether `e` passes the filter.
    pub fn matches(&self, e: &Entry) -> bool {
        if self.since_ms.is_some_and(|t| e.time_ms < t)
            || self.until_ms.is_some_and(|t| e.time_ms > t)
            || (self.actions != 0 && self.actions & e.action.bit() == 0)
        {
            return false;
        }
        if let Some((min, max)) = self.area
            && !(0..3).all(|i| (min[i]..=max[i]).contains(&e.pos[i]))
        {
            return false;
        }
        if !self.actors.is_empty() && !self.actors.iter().any(|a| a.matches(&e.actor)) {
            return false;
        }
        if self.excluded.iter().any(|a| a.matches(&e.actor)) {
            return false;
        }
        self.blocks.is_empty()
            || self
                .blocks
                .iter()
                .any(|b| block_id(&e.old) == b || block_id(&e.new) == b)
    }
}

/// The id of a block state text: `minecraft:oak_stairs[...]` → `minecraft:oak_stairs`.
pub fn block_id(state: &str) -> &str {
    state.split_once('[').map_or(state, |(id, _)| id)
}

/// The side of a region in blocks.
const REGION_BLOCKS: i32 = 512;
/// The start of every frame.
const MAGIC: [u8; 4] = *b"SBL1";
/// Bytes of a frame header: magic, payload length, checksum and [`Summary`].
const HEADER: usize = 4 + 4 + 8 + SUMMARY;
const SUMMARY: usize = 8 + 8 + 6 * 4 + 4;
/// The zstd level of the frames.
const LEVEL: i32 = 3;
/// The most entries of one frame; a larger flush writes several.
const MAX_FRAME_ENTRIES: usize = 16_384;

/// What a frame holds, readable without decompressing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Summary {
    min_time: i64,
    max_time: i64,
    min: [i32; 3],
    max: [i32; 3],
    count: u32,
}

impl Summary {
    fn of(entries: &[Entry]) -> Summary {
        let mut s = Summary {
            min_time: i64::MAX,
            max_time: i64::MIN,
            min: [i32::MAX; 3],
            max: [i32::MIN; 3],
            count: u32::try_from(entries.len()).unwrap_or(u32::MAX),
        };
        for e in entries {
            s.min_time = s.min_time.min(e.time_ms);
            s.max_time = s.max_time.max(e.time_ms);
            for i in 0..3 {
                s.min[i] = s.min[i].min(e.pos[i]);
                s.max[i] = s.max[i].max(e.pos[i]);
            }
        }
        s
    }

    fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.min_time.to_le_bytes());
        out.extend_from_slice(&self.max_time.to_le_bytes());
        for v in self.min.iter().chain(&self.max) {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.count.to_le_bytes());
    }

    fn read(b: &[u8; SUMMARY]) -> Summary {
        let i64_at = |at: usize| i64::from_le_bytes(array(&b[at..at + 8]));
        let i32_at = |at: usize| i32::from_le_bytes(array(&b[at..at + 4]));
        Summary {
            min_time: i64_at(0),
            max_time: i64_at(8),
            min: [i32_at(16), i32_at(20), i32_at(24)],
            max: [i32_at(28), i32_at(32), i32_at(36)],
            count: u32::from_le_bytes(array(&b[40..44])),
        }
    }
}

fn array<const N: usize>(b: &[u8]) -> [u8; N] {
    let mut out = [0; N];
    out.copy_from_slice(&b[..N]);
    out
}

/// The file of the region holding `pos`.
fn region_file(dir: &Path, x: i32, z: i32) -> PathBuf {
    dir.join(format!(
        "r.{}.{}.sbl",
        x.div_euclid(REGION_BLOCKS),
        z.div_euclid(REGION_BLOCKS)
    ))
}

/// The region of a file name (`r.<x>.<z>.sbl`).
fn region_of(name: &str) -> Option<(i32, i32)> {
    let rest = name.strip_prefix("r.")?.strip_suffix(".sbl")?;
    let (x, z) = rest.split_once('.')?;
    Some((x.parse().ok()?, z.parse().ok()?))
}

/// The log of one world.
#[derive(Debug)]
pub struct Log {
    dir: PathBuf,
    /// The files whose end was checked since the start (a frame cut off by a crash is cut).
    checked: std::collections::HashSet<PathBuf>,
}

/// What [`Log::prune`] removed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pruned {
    /// Entries removed.
    pub entries: u64,
    /// Bytes the files shrank by.
    pub bytes: u64,
}

impl Log {
    /// The log in `dir` (created with the first entry).
    pub fn new(dir: PathBuf) -> Log {
        Log {
            dir,
            checked: std::collections::HashSet::new(),
        }
    }

    /// The folder of the log.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Appends `entries` (any order), one frame per region they touch.
    ///
    /// # Errors
    /// When a file cannot be written; the entries of other regions are still written.
    pub fn append(&mut self, entries: &[Entry]) -> io::Result<()> {
        if entries.is_empty() {
            return Ok(());
        }
        let mut by_region: std::collections::BTreeMap<(i32, i32), Vec<&Entry>> =
            std::collections::BTreeMap::new();
        for e in entries {
            let key = (
                e.pos[0].div_euclid(REGION_BLOCKS),
                e.pos[2].div_euclid(REGION_BLOCKS),
            );
            by_region.entry(key).or_default().push(e);
        }
        fs::create_dir_all(&self.dir)?;
        let mut result = Ok(());
        for ((rx, rz), list) in by_region {
            let path = region_file(&self.dir, rx * REGION_BLOCKS, rz * REGION_BLOCKS);
            if let Err(e) = self.append_region(&path, &list) {
                log::warn!("Cannot write the block log {}: {e}", path.display());
                result = Err(e);
            }
        }
        result
    }

    fn append_region(&mut self, path: &Path, list: &[&Entry]) -> io::Result<()> {
        let mut bytes = Vec::new();
        for chunk in list.chunks(MAX_FRAME_ENTRIES) {
            let owned: Vec<Entry> = chunk.iter().map(|e| (*e).clone()).collect();
            encode_frame(&owned, &mut bytes)?;
        }
        if !self.checked.contains(path) {
            cut_torn_tail(path)?;
            self.checked.insert(path.to_owned());
        }
        let mut file = OpenOptions::new().create(true).append(true).open(path)?;
        file.write_all(&bytes)
    }

    /// Calls `f` with every entry that passes `filter`, file by file in the order each file
    /// was written (oldest first within a file). Unreadable frames are skipped.
    ///
    /// # Errors
    /// When the folder cannot be listed.
    pub fn for_each(&self, filter: &Filter, mut f: impl FnMut(Entry)) -> io::Result<()> {
        for path in self.files_for(filter)? {
            if let Err(e) = for_each_in(&path, filter, &mut f) {
                log::warn!("Cannot read the block log {}: {e}", path.display());
            }
        }
        Ok(())
    }

    /// The files that may hold entries of `filter`'s area.
    fn files_for(&self, filter: &Filter) -> io::Result<Vec<PathBuf>> {
        let list = match fs::read_dir(&self.dir) {
            Ok(list) => list,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut out = Vec::new();
        for entry in list {
            let entry = entry?;
            let name = entry.file_name();
            let Some((rx, rz)) = name.to_str().and_then(region_of) else {
                continue;
            };
            if let Some((min, max)) = filter.area {
                let (x0, z0) = (rx * REGION_BLOCKS, rz * REGION_BLOCKS);
                let (x1, z1) = (x0 + REGION_BLOCKS - 1, z0 + REGION_BLOCKS - 1);
                if x1 < min[0] || x0 > max[0] || z1 < min[2] || z0 > max[2] {
                    continue;
                }
            }
            out.push(entry.path());
        }
        out.sort();
        Ok(out)
    }

    /// The bytes the log takes on disk.
    pub fn size(&self) -> u64 {
        self.files_for(&Filter::default())
            .unwrap_or_default()
            .iter()
            .filter_map(|p| fs::metadata(p).ok())
            .map(|m| m.len())
            .sum()
    }

    /// Removes the frames whose newest entry is older than `cutoff_ms`, then, while the log
    /// takes more than `max_bytes` (0: no limit), the oldest frames. A changed file is
    /// rewritten atomically; an empty one is deleted.
    ///
    /// # Errors
    /// When a file cannot be read or rewritten.
    pub fn prune(&mut self, cutoff_ms: Option<i64>, max_bytes: u64) -> io::Result<Pruned> {
        let mut frames = Vec::new();
        for path in self.files_for(&Filter::default())? {
            for (offset, len, summary) in frame_list(&path)? {
                frames.push((path.clone(), offset, len, summary));
            }
        }
        let mut drop: std::collections::HashSet<(PathBuf, u64)> = std::collections::HashSet::new();
        let mut total: u64 = frames.iter().map(|f| f.2).sum();
        frames.sort_by_key(|f| f.3.max_time);
        for (path, offset, len, summary) in &frames {
            let old = cutoff_ms.is_some_and(|c| summary.max_time < c);
            if old || (max_bytes > 0 && total > max_bytes) {
                drop.insert((path.clone(), *offset));
                total -= len;
            } else if !old {
                break;
            }
        }
        let mut pruned = Pruned::default();
        let mut files: Vec<&PathBuf> = drop.iter().map(|(p, _)| p).collect();
        files.sort();
        files.dedup();
        for path in files {
            let bytes = fs::read(path)?;
            let mut kept = Vec::with_capacity(bytes.len());
            for (offset, len, summary) in frame_list(path)? {
                let (start, end) = (to_usize(offset), to_usize(offset + len));
                if drop.contains(&(path.clone(), offset)) {
                    pruned.entries += u64::from(summary.count);
                    pruned.bytes += len;
                } else if let Some(frame) = bytes.get(start..end) {
                    kept.extend_from_slice(frame);
                }
            }
            if kept.is_empty() {
                fs::remove_file(path)?;
            } else {
                crate::files::write_atomic(path, &kept, false)?;
            }
            self.checked.remove(path);
        }
        Ok(pruned)
    }
}

fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// The frames of a file: offset, length and summary; stops at the first header that is not
/// one or reaches past the end.
fn frame_list(path: &Path) -> io::Result<Vec<(u64, u64, Summary)>> {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let size = file.metadata()?.len();
    let mut out = Vec::new();
    let mut offset = 0;
    while let Some((len, _, summary)) = read_header(&mut file, offset, size)? {
        out.push((offset, len, summary));
        offset += len;
    }
    Ok(out)
}

/// The header at `offset`: the frame's whole length, its checksum and summary; `None` at the
/// end or at a broken or cut-off frame.
fn read_header(file: &mut File, offset: u64, size: u64) -> io::Result<Option<(u64, u64, Summary)>> {
    if offset + HEADER as u64 > size {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(offset))?;
    let mut header = [0; HEADER];
    file.read_exact(&mut header)?;
    if header[..4] != MAGIC {
        return Ok(None);
    }
    let payload = u64::from(u32::from_le_bytes(array(&header[4..8])));
    let checksum = u64::from_le_bytes(array(&header[8..16]));
    let summary = Summary::read(&array(&header[16..]));
    let len = HEADER as u64 + payload;
    if offset + len > size {
        return Ok(None);
    }
    Ok(Some((len, checksum, summary)))
}

/// Cuts a frame a crash left incomplete at the end of `path`.
fn cut_torn_tail(path: &Path) -> io::Result<()> {
    let Some(size) = fs::metadata(path).ok().map(|m| m.len()) else {
        return Ok(());
    };
    let end = frame_list(path)?.last().map_or(0, |(o, l, _)| o + l);
    if end < size {
        log::warn!(
            "Cutting {} bytes of an incomplete frame from the block log {}",
            size - end,
            path.display()
        );
        OpenOptions::new().write(true).open(path)?.set_len(end)?;
    }
    Ok(())
}

fn for_each_in(path: &Path, filter: &Filter, f: &mut impl FnMut(Entry)) -> io::Result<()> {
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    let mut offset = 0;
    while let Some((len, checksum, summary)) = read_header(&mut file, offset, size)? {
        offset += len;
        if !filter.wants_frame(&summary) {
            continue;
        }
        let mut payload = vec![0; to_usize(len - HEADER as u64)];
        file.read_exact(&mut payload)?;
        if twox_hash::XxHash3_64::oneshot(&payload) != checksum {
            log::warn!(
                "Skipping a damaged frame of the block log {}",
                path.display()
            );
            continue;
        }
        match decode_frame(&payload) {
            Ok(entries) => entries
                .into_iter()
                .filter(|e| filter.matches(e))
                .for_each(&mut *f),
            Err(e) => log::warn!("Skipping an unreadable frame of {}: {e}", path.display()),
        }
    }
    Ok(())
}

// --- Frame encoding --------------------------------------------------------------------------

/// The strings of a frame, each stored once.
mod strings {
    use std::collections::HashMap;

    #[derive(Default)]
    pub(super) struct Strings<'a> {
        pub(super) list: Vec<&'a str>,
        index: HashMap<&'a str, u32>,
    }

    impl<'a> Strings<'a> {
        pub(super) fn id(&mut self, s: &'a str) -> u32 {
            if let Some(&i) = self.index.get(s) {
                return i;
            }
            let i = u32::try_from(self.list.len()).unwrap_or(u32::MAX);
            self.list.push(s);
            self.index.insert(s, i);
            i
        }
    }
}

fn put_var(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(low7(v) | 0x80);
        v >>= 7;
    }
    out.push(low7(v));
}

fn low7(v: u64) -> u8 {
    u8::try_from(v & 0x7f).unwrap_or_default()
}

fn put_signed(out: &mut Vec<u8>, v: i64) {
    put_var(out, ((v << 1) ^ (v >> 63)).cast_unsigned());
}

fn put_bytes(out: &mut Vec<u8>, b: &[u8]) {
    put_var(out, b.len() as u64);
    out.extend_from_slice(b);
}

/// Writes one frame of `entries` (at most [`MAX_FRAME_ENTRIES`]) to `out`.
fn encode_frame(entries: &[Entry], out: &mut Vec<u8>) -> io::Result<()> {
    let mut strings = Strings::default();
    let mut actors: Vec<&Actor> = Vec::new();
    let mut body = Vec::new();
    let base = entries.iter().map(|e| e.time_ms).min().unwrap_or(0);
    for e in entries {
        let actor = actors
            .iter()
            .position(|a| *a == &e.actor)
            .unwrap_or_else(|| {
                actors.push(&e.actor);
                actors.len() - 1
            });
        put_var(&mut body, u64::try_from(e.time_ms - base).unwrap_or(0));
        body.push(e.action.id());
        put_var(&mut body, actor as u64);
        for v in e.pos {
            put_signed(&mut body, i64::from(v));
        }
        put_var(&mut body, u64::from(strings.id(&e.old)));
        put_var(&mut body, u64::from(strings.id(&e.new)));
        let flags = u8::from(e.old_nbt.is_some())
            | u8::from(e.new_nbt.is_some()) << 1
            | u8::from(e.amount != 0) << 2;
        body.push(flags);
        for nbt in [&e.old_nbt, &e.new_nbt].into_iter().flatten() {
            put_bytes(&mut body, nbt);
        }
        if e.amount != 0 {
            put_signed(&mut body, i64::from(e.amount));
        }
    }
    let mut raw = Vec::with_capacity(body.len() + 64);
    put_signed(&mut raw, base);
    put_var(&mut raw, actors.len() as u64);
    for a in &actors {
        match a {
            Actor::Player { uuid, name } => {
                raw.push(0);
                raw.extend_from_slice(&uuid.to_le_bytes());
                put_var(&mut raw, u64::from(strings.id(name)));
            }
            Actor::Cause(cause) => {
                raw.push(1);
                put_var(&mut raw, u64::from(strings.id(cause)));
            }
        }
    }
    put_var(&mut raw, strings.list.len() as u64);
    for s in &strings.list {
        put_bytes(&mut raw, s.as_bytes());
    }
    put_var(&mut raw, entries.len() as u64);
    raw.extend_from_slice(&body);
    let payload = crate::compression::zstd_compress(&raw, LEVEL)?;
    let len = u32::try_from(payload.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "block log frame too large"))?;
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&twox_hash::XxHash3_64::oneshot(&payload).to_le_bytes());
    Summary::of(entries).write(out);
    out.extend_from_slice(&payload);
    Ok(())
}

/// Reads what [`encode_frame`] wrote.
struct Reader<'a>(&'a [u8]);

fn bad(what: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("block log frame: {what}"),
    )
}

impl Reader<'_> {
    fn byte(&mut self) -> io::Result<u8> {
        let (&b, rest) = self.0.split_first().ok_or_else(|| bad("cut off"))?;
        self.0 = rest;
        Ok(b)
    }

    fn var(&mut self) -> io::Result<u64> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            v |= u64::from(b & 0x7f) << shift;
            if b < 0x80 {
                return Ok(v);
            }
        }
        Err(bad("varint too long"))
    }

    fn signed(&mut self) -> io::Result<i64> {
        let v = self.var()?;
        Ok((v >> 1).cast_signed() ^ (v & 1).cast_signed().wrapping_neg())
    }

    fn i32(&mut self) -> io::Result<i32> {
        i32::try_from(self.signed()?).map_err(|_| bad("number out of range"))
    }

    fn len(&mut self) -> io::Result<usize> {
        let n = usize::try_from(self.var()?).map_err(|_| bad("length"))?;
        if n > self.0.len() {
            return Err(bad("length past the end"));
        }
        Ok(n)
    }

    fn bytes(&mut self) -> io::Result<Vec<u8>> {
        let n = self.len()?;
        let (b, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(b.to_vec())
    }

    fn index<'s>(&mut self, list: &'s [String]) -> io::Result<&'s String> {
        let i = usize::try_from(self.var()?).map_err(|_| bad("index"))?;
        list.get(i).ok_or_else(|| bad("index out of range"))
    }
}

fn decode_frame(payload: &[u8]) -> io::Result<Vec<Entry>> {
    let raw = crate::compression::zstd_decompress(payload)?;
    let mut r = Reader(&raw);
    let base = r.signed()?;
    let actor_count = r.len()?;
    let mut raw_actors = Vec::with_capacity(actor_count);
    for _ in 0..actor_count {
        match r.byte()? {
            0 => {
                let mut uuid = [0; 16];
                for b in &mut uuid {
                    *b = r.byte()?;
                }
                raw_actors.push((Some(u128::from_le_bytes(uuid)), r.var()?));
            }
            1 => raw_actors.push((None, r.var()?)),
            _ => return Err(bad("actor kind")),
        }
    }
    let string_count = r.len()?;
    let mut strings = Vec::with_capacity(string_count);
    for _ in 0..string_count {
        strings.push(String::from_utf8(r.bytes()?).map_err(|_| bad("text"))?);
    }
    let mut actors = Vec::with_capacity(raw_actors.len());
    for (uuid, name) in raw_actors {
        let name = strings
            .get(usize::try_from(name).unwrap_or(usize::MAX))
            .ok_or_else(|| bad("actor name"))?
            .clone();
        actors.push(match uuid {
            Some(uuid) => Actor::Player { uuid, name },
            None => Actor::Cause(name),
        });
    }
    let count = r.len()?;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let time_ms = base.saturating_add(i64::try_from(r.var()?).map_err(|_| bad("time"))?);
        let action = Action::from_id(r.byte()?).ok_or_else(|| bad("action"))?;
        let actor = actors
            .get(usize::try_from(r.var()?).unwrap_or(usize::MAX))
            .ok_or_else(|| bad("actor"))?
            .clone();
        let pos = [r.i32()?, r.i32()?, r.i32()?];
        let old = r.index(&strings)?.clone();
        let new = r.index(&strings)?.clone();
        let flags = r.byte()?;
        let old_nbt = if flags & 1 != 0 {
            Some(r.bytes()?)
        } else {
            None
        };
        let new_nbt = if flags & 2 != 0 {
            Some(r.bytes()?)
        } else {
            None
        };
        let amount = if flags & 4 != 0 { r.i32()? } else { 0 };
        out.push(Entry {
            time_ms,
            pos,
            action,
            actor,
            old,
            new,
            old_nbt,
            new_nbt,
            amount,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
