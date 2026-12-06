//! `soulshale.chunks`: the host side of [`soulshale_abi::v2::chunks`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "the generated code names the types of the definition"
)]
use soulshale_abi::v2::chunks::*;
#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "the generated code names the definition's types"
)]
use soulshale_abi::v2::{
    Aabb, BlockBox, BlockPos, BlockState, Bool, Bytes, Ctx, DataValue, Each, In, InOut, ItemStack,
    Items, ItemsMut, Key, Location, Opt, Owner, PluginId, Ptr, Str, Text, Uuid, Value, Vec3,
    WorldHandle,
};

soulshale_abi::soulshale_chunks!(crate::v2::generate::host_interface {
    global ChunksGlobal, read ChunksRead, write ChunksWrite, host ChunksHost;
});

impl ChunksHost for crate::v2::HostCall<'_> {
    fn read_queued(&self, world: WorldHandle, data: &mut ChunkData) -> crate::v2::Result<()> {
        queued(self, world, data, |w, world, data| {
            crate::v2::ChunksWrite::read(w, world, data)
        })
    }

    fn write_queued(&self, world: WorldHandle, data: &mut ChunkData) -> crate::v2::Result<()> {
        queued(self, world, data, |w, world, data| {
            crate::v2::ChunksWrite::write(w, world, data)
        })
    }

    fn request(
        &self,
        world: WorldHandle,
        x: i32,
        z: i32,
        flags: u32,
        spec: &ChunkRequestSpec,
    ) -> crate::v2::Result<u64> {
        if (spec.size as usize) < size_of::<ChunkRequestSpec>() {
            return Err(crate::v2::Error::invalid(
                "the chunk request spec is too small",
            ));
        }
        if flags & !chunk_request_flag::GENERATE != 0 {
            return Err(crate::v2::Error::invalid("unknown chunk request flags"));
        }
        let generate = flags & chunk_request_flag::GENERATE != 0;
        self.inner
            .tasks
            .request_chunk(self.inner, self.plugin, world, (x, z), generate, spec)
            .map_err(crate::v2::Error::from)
    }

    fn capture_queued(
        &self,
        world: WorldHandle,
        chunks: &[i64],
        out: &mut [u64],
    ) -> crate::v2::Result<()> {
        use crate::v2::Error;
        if chunks.len() > chunk_limits::MAX_CAPTURE_BATCH as usize {
            return Err(Error::new(
                soulshale_abi::v2::status::LIMIT,
                "too many chunks for one capture batch",
            ));
        }
        if out.len() != chunks.len() {
            return Err(Error::invalid("a capture batch needs one handle per chunk"));
        }
        if chunks.is_empty() {
            return Ok(());
        }
        let positions = chunks.to_vec();
        let handles = crate::v1::batch::run_on_owner(
            self.plugin.abi_id,
            std::ptr::null_mut(),
            world.index,
            move |w| {
                if !w.owns(&crate::v2::Subject::World(world)) {
                    return Err(Error::not_found("the world handle is stale"));
                }
                let mut handles = Vec::with_capacity(positions.len());
                for &packed in &positions {
                    let (x, z) = unpack(packed);
                    match crate::v2::ChunksRead::capture(&*w, world, x, z) {
                        Ok(handle) => handles.push(handle),
                        Err(e) => {
                            for handle in handles {
                                drop(take_capture(handle));
                            }
                            return Err(e);
                        }
                    }
                }
                Ok(handles)
            },
        )?;
        out.copy_from_slice(&handles);
        Ok(())
    }

    fn release_capture(&self, capture: u64) -> crate::v2::Result<()> {
        drop(take_capture(capture));
        Ok(())
    }
}

/// A chunk position packed as Vanilla's `ChunkPos.toLong`: x in the low 32 bits, z in the
/// high ones.
#[allow(
    clippy::cast_possible_truncation,
    reason = "each half of the packed value is one coordinate"
)]
const fn unpack(packed: i64) -> (i32, i32) {
    (packed as i32, (packed >> 32) as i32)
}

/// Runs a batch call on the world's owner from a plugin thread, waiting for it.
fn queued(
    call: &crate::v2::HostCall<'_>,
    world: WorldHandle,
    data: &mut ChunkData,
    f: fn(&mut dyn crate::v2::World, WorldHandle, &mut ChunkData) -> crate::v2::Result<()>,
) -> crate::v2::Result<()> {
    let data = crate::SendPtr(std::ptr::from_mut(data).cast());
    crate::v1::batch::run_on_owner(
        call.plugin.abi_id,
        std::ptr::null_mut(),
        world.index,
        move |w| {
            let data = data;
            if !w.owns(&crate::v2::Subject::World(world)) {
                return Err(crate::v2::Error::not_found("the world handle is stale"));
            }
            // SAFETY: the plugin's record is valid for its call, whose thread waits until this
            // returns.
            f(w, world, unsafe { &mut *data.0.cast::<ChunkData>() })
        },
    )
}

/// Block states and indices of a section; biomes of a section.
const VOLUME: usize = 4096;
const BIOMES: usize = 64;
/// The most sections a batch covers.
const MAX_SECTIONS: usize = 254;
/// The most block entity bytes a batch write takes.
const MAX_BLOCK_ENTITY_BYTES: usize = 1 << 26;
const BLOCK_ENTITIES: &str = "block_entities";

/// The sections of a batch record, checked.
///
/// # Safety
/// `data` comes from a plugin call: its pointers are valid for the call.
unsafe fn sections<'a>(data: &ChunkData) -> crate::v2::Result<&'a mut [ChunkSection]> {
    use crate::v2::Error;
    let known = batch_flag::LOAD | batch_flag::UPDATE;
    if (data.size as usize) < size_of::<ChunkData>()
        || data.flags & !known != 0
        || data.sections.len > MAX_SECTIONS
    {
        return Err(Error::invalid("invalid chunk batch record"));
    }
    // SAFETY: guaranteed by the caller.
    let sections = unsafe { crate::v2::generate::items_mut_arg(data.sections) };
    if sections
        .iter()
        .any(|s| (s.size as usize) < size_of::<ChunkSection>())
    {
        return Err(Error::invalid("invalid chunk section record"));
    }
    Ok(sections)
}

/// A slice of `len` entries a plugin passes, `None` when it passes none; refused when it has
/// another length.
///
/// # Safety
/// As [`sections`].
unsafe fn exact<'a, T>(
    items: ItemsMut<T>,
    len: usize,
    what: &'static str,
) -> crate::v2::Result<Option<&'a mut [T]>> {
    // SAFETY: guaranteed by the caller.
    let slice = unsafe { crate::v2::generate::items_mut_arg(items) };
    match slice.len() {
        0 => Ok(None),
        n if n == len => Ok(Some(slice)),
        _ => Err(crate::v2::Error::invalid(what)),
    }
}

/// `chunks.read`: turns a plugin's record into a [`ChunkRead`], lets `read` fill it and
/// writes back the palette lengths and the block entities.
///
/// # Safety
/// `data` comes from a plugin call: its pointers are valid for the call.
pub unsafe fn read_batch(
    data: &mut ChunkData,
    read: impl FnOnce(&mut ChunkRead<'_>) -> crate::v2::Result<()>,
) -> crate::v2::Result<()> {
    use crate::v2::Error;
    // SAFETY: guaranteed by the caller.
    let sections = unsafe { sections(data) }?;
    let mut batch = ChunkRead {
        x: data.x,
        z: data.z,
        load: data.flags & batch_flag::LOAD != 0,
        sections: Vec::with_capacity(sections.len()),
        block_entities: (!data.block_entities_out.is_null()).then(Vec::new),
    };
    let mut lens = Vec::with_capacity(sections.len());
    for section in sections.iter() {
        // SAFETY: guaranteed by the caller; every section's arrays are its own.
        let palette = unsafe { crate::v2::generate::items_mut_arg(section.palette) };
        // SAFETY: as above.
        let (indices, biomes) = unsafe {
            (
                exact(section.indices, VOLUME, "a section needs 4096 indices")?,
                exact(section.biomes, BIOMES, "a section has 64 biomes")?,
            )
        };
        let (Some(indices), true) = (indices, palette.len() >= VOLUME) else {
            return Err(Error::invalid(
                "a read needs room for 4096 palette entries and 4096 indices",
            ));
        };
        batch.sections.push(SectionRead {
            y: section.y,
            palette,
            palette_len: 0,
            indices,
            biomes,
        });
    }
    read(&mut batch)?;
    lens.extend(batch.sections.iter().map(|s| s.palette_len));
    for (section, len) in sections.iter_mut().zip(lens) {
        section.palette_len = len;
    }
    let Some(list) = batch.block_entities else {
        return Ok(());
    };
    let mut root = soulshale_nbt::Compound::new();
    root.insert(
        BLOCK_ENTITIES,
        soulshale_nbt::Tag::List(soulshale_nbt::List(
            list.into_iter().map(soulshale_nbt::Tag::Compound).collect(),
        )),
    );
    let mut out = Vec::new();
    soulshale_nbt::write::write_named("", &root, &mut out).map_err(|_| {
        Error::new(
            soulshale_abi::v2::status::ERROR,
            "cannot write block entity NBT",
        )
    })?;
    crate::v2::generate::Deliver::deliver(out, data.block_entities_out)
}

/// `chunks.write`: turns a plugin's record into a [`ChunkWrite`], lets `write` apply it
/// and writes back the number of changed blocks.
///
/// # Safety
/// As [`read_batch`].
pub unsafe fn write_batch(
    data: &mut ChunkData,
    write: impl FnOnce(&ChunkWrite<'_>) -> crate::v2::Result<u32>,
) -> crate::v2::Result<()> {
    use crate::v2::Error;
    // SAFETY: guaranteed by the caller.
    let sections = unsafe { sections(data) }?;
    let mut batch = ChunkWrite {
        x: data.x,
        z: data.z,
        load: data.flags & batch_flag::LOAD != 0,
        update: data.flags & batch_flag::UPDATE != 0,
        sections: Vec::with_capacity(sections.len()),
        block_entities: Vec::new(),
    };
    for section in sections.iter() {
        // SAFETY: guaranteed by the caller.
        let palette: &[u32] = unsafe { crate::v2::generate::items_mut_arg(section.palette) };
        // SAFETY: as above.
        let (indices, biomes) = unsafe {
            (
                exact(section.indices, VOLUME, "a section has 4096 indices")?,
                exact(section.biomes, BIOMES, "a section has 64 biomes")?,
            )
        };
        if palette.len() > VOLUME
            || indices
                .as_deref()
                .is_some_and(|i| i.iter().any(|&i| usize::from(i) >= palette.len()))
        {
            return Err(Error::invalid("an index is outside the palette"));
        }
        batch.sections.push(SectionWrite {
            y: section.y,
            palette,
            indices: indices.map(|i| &*i),
            biomes: biomes.map(|b| &*b),
        });
    }
    // SAFETY: guaranteed by the caller.
    let bytes = unsafe { crate::v2::generate::bytes_arg(data.block_entities_in) };
    if bytes.len() > MAX_BLOCK_ENTITY_BYTES {
        return Err(Error::new(
            soulshale_abi::v2::status::LIMIT,
            "too many block entity bytes",
        ));
    }
    if !bytes.is_empty() {
        let mut input = bytes;
        let mut budget = soulshale_nbt::Budget::file();
        let mut root = soulshale_nbt::read::read_named(&mut input, &mut budget)
            .map_err(|_| Error::invalid("the block entities are no NBT"))?;
        match root.remove(BLOCK_ENTITIES) {
            Some(soulshale_nbt::Tag::List(list)) => {
                for tag in list.0 {
                    let soulshale_nbt::Tag::Compound(c) = tag else {
                        return Err(Error::invalid("a block entity is no compound"));
                    };
                    batch.block_entities.push(c);
                }
            }
            None => {}
            Some(_) => return Err(Error::invalid("block_entities is no list")),
        }
    }
    data.changed = write(&batch)?;
    Ok(())
}

/// Captures plugins may hold at once: a plugin that never completes its captures cannot grow
/// the host's memory without bound.
const MAX_CAPTURES: usize = 1 << 16;

/// Chunks captured on their world's owner (`chunks.capture`) until a plugin thread completes
/// them (`chunks.capture_nbt`), by handle.
static CAPTURES: std::sync::Mutex<Option<Captures>> = std::sync::Mutex::new(None);

/// The open captures and the last handle given out.
type Captures = (u64, std::collections::HashMap<u64, Box<dyn ChunkCaptured>>);

/// Keeps a capture for its completion; its handle.
pub fn add_capture(capture: Box<dyn ChunkCaptured>) -> crate::v2::Result<u64> {
    let mut captures = CAPTURES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (next, map) = captures.get_or_insert_with(Default::default);
    if map.len() >= MAX_CAPTURES {
        return Err(crate::v2::Error::new(
            soulshale_abi::v2::status::LIMIT,
            "too many open chunk captures",
        ));
    }
    *next = next.wrapping_add(1).max(1);
    map.insert(*next, capture);
    Ok(*next)
}

/// Takes a capture by its handle.
pub fn take_capture(handle: u64) -> Option<Box<dyn ChunkCaptured>> {
    CAPTURES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_mut()
        .and_then(|(_, map)| map.remove(&handle))
}

/// One section of a batch read ([`ChunksWrite::read`]), filled by the world.
#[derive(Debug)]
pub struct SectionRead<'a> {
    /// Section Y.
    pub y: i32,
    /// Room for 4096 block state ids; the first `palette_len` are written.
    pub palette: &'a mut [u32],
    /// Entries of `palette` written.
    pub palette_len: u32,
    /// 4096 indices into `palette`, at `(y * 16 + z) * 16 + x`.
    pub indices: &'a mut [u16],
    /// 64 biome ids at `(y * 4 + z) * 4 + x`, when wanted.
    pub biomes: Option<&'a mut [u32]>,
}

/// A batch read of one chunk ([`soulshale_abi::ChunkData`]).
#[derive(Debug)]
pub struct ChunkRead<'a> {
    /// Chunk X.
    pub x: i32,
    /// Chunk Z.
    pub z: i32,
    /// Load the chunk first when it is not loaded ([`soulshale_abi::batch_flag::LOAD`]).
    pub load: bool,
    /// The sections to read.
    pub sections: Vec<SectionRead<'a>>,
    /// The chunk's block entities (`/data get block`), when wanted (`Some`, filled by the world).
    pub block_entities: Option<Vec<soulshale_nbt::Compound>>,
}

/// One section of a batch write ([`ChunksWrite::write`]); checked by the host: indices
/// are inside the palette.
#[derive(Clone, Copy, Debug)]
pub struct SectionWrite<'a> {
    /// Section Y.
    pub y: i32,
    /// Block state ids; [`soulshale_abi::limits::NO_BLOCK`] keeps the block.
    pub palette: &'a [u32],
    /// 4096 indices into `palette`, at `(y * 16 + z) * 16 + x`; `None` writes no blocks.
    pub indices: Option<&'a [u16]>,
    /// 64 biome ids at `(y * 4 + z) * 4 + x` ([`soulshale_abi::limits::NO_BLOCK`] keeps one).
    pub biomes: Option<&'a [u32]>,
}

/// A batch write of one chunk ([`soulshale_abi::ChunkData`]).
#[derive(Debug)]
pub struct ChunkWrite<'a> {
    /// Chunk X.
    pub x: i32,
    /// Chunk Z.
    pub z: i32,
    /// Load the chunk first when it is not loaded ([`soulshale_abi::batch_flag::LOAD`]).
    pub load: bool,
    /// Vanilla's updates for every changed block ([`soulshale_abi::batch_flag::UPDATE`]).
    pub update: bool,
    /// The sections to write.
    pub sections: Vec<SectionWrite<'a>>,
    /// Block entity data to merge after the blocks, with absolute `x`, `y`, `z`.
    pub block_entities: Vec<soulshale_nbt::Compound>,
}

/// A chunk captured on its world's owner ([`ChunksRead::capture`]), completed on another
/// thread.
pub trait ChunkCaptured: Send {
    /// The chunk as Vanilla's chunk NBT (a named root with an empty name, uncompressed);
    /// `None` for a chunk that was never saved. May wait for storage.
    fn nbt(self: Box<Self>) -> Result<Option<Vec<u8>>, soulshale_abi::Status>;
}
