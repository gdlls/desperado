//! Biomes (`/fillbiome`) and light of a world for plugins.

#![allow(
    clippy::cast_possible_truncation,
    reason = "Vanilla's numeric casts: `as` truncates, saturates and rounds like Java's primitive conversions"
)]

use super::ReadWorld;
use soulshale_abi::status;
use soulshale_base::BlockPos;
use soulshale_plugin_host::BlockBox;

use super::PluginWorld;

type Result<T> = std::result::Result<T, i32>;

/// The biome of the quart at a position (`getNoiseBiome(x >> 2, y >> 2, z >> 2)` as Bukkit's
/// `World.getBiome` reads it, the quart `/fillbiome` sets); outside loaded chunks the
/// generator's biome there (`getUncachedNoiseBiome`), [`status::NOT_FOUND`] without one.
pub(super) fn biome(w: &impl ReadWorld, [x, y, z]: [i32; 3]) -> Result<String> {
    use soulshale_worldgen::biome::BiomeResolver;
    let level = w.level()?;
    let pos = BlockPos::new(x, y, z);
    if !level.is_loaded(pos) {
        let generation = level.generation.as_ref().ok_or(status::NOT_FOUND)?;
        let terrain = generation.terrain();
        let mut resolver = terrain
            .biome_source()
            .create_caching_resolver(terrain.program(), terrain.climate());
        let id = resolver.noise_biome(x >> 2, y >> 2, z >> 2);
        return Ok(terrain.biomes().get(id).name.clone());
    }
    let climate = level.climate().ok_or(status::UNSUPPORTED)?;
    let chunk = level.chunks.chunk(pos.chunk()).ok_or(status::NOT_FOUND)?;
    // `LevelChunk.getNoiseBiome`: the quart Y is clamped to the chunk.
    let sections = chunk.chunk.sections();
    let min_quart = chunk.chunk.min_section().saturating_mul(4);
    let quarts = i32::try_from(sections.len()).unwrap_or(0).saturating_mul(4);
    let qy = (y >> 2).clamp(min_quart, min_quart + quarts - 1);
    let section = usize::try_from((qy - min_quart) >> 2)
        .ok()
        .and_then(|i| sections.get(i))
        .ok_or(status::NOT_FOUND)?;
    let local = |q: i32| u32::try_from(q & 3).unwrap_or(0);
    let id = section.biome(local(x >> 2), local(qy), local(z >> 2));
    climate
        .biomes
        .all()
        .get(usize::from(id))
        .map(|b| b.name.clone())
        .ok_or(status::NOT_FOUND)
}

/// `/fillbiome` without a filter over the box (quantized to quarts like the command): every
/// chunk of it must be loaded; clients get the changed chunks' biomes again.
pub(super) fn set_biome(w: &mut PluginWorld<'_>, area: BlockBox, biome: &str) -> Result<()> {
    let level = w.0.level_mut();
    let climate = level.climate().ok_or(status::UNSUPPORTED)?;
    let biome = climate
        .biomes
        .id_of(&super::player_props::qualified(biome))
        .ok_or(status::INVALID_ARGUMENT)?;
    // `FillBiomeCommand.quantize`.
    let quantize = |[x, y, z]: [i32; 3]| BlockPos::new(x & !3, y & !3, z & !3);
    let (min, max) = (quantize(area.min), quantize(area.max));
    crate::commands::fill_biome_box(level, min, max, biome, &|_| true)
        .map(|_| ())
        .map_err(|_| status::NOT_FOUND)
}

/// `getBrightness(SKY)` and `getBrightness(BLOCK)`; [`status::NOT_FOUND`] outside loaded
/// chunks.
pub(super) fn light(w: &impl ReadWorld, [x, y, z]: [i32; 3]) -> Result<(u32, u32)> {
    let level = w.level()?;
    let pos = BlockPos::new(x, y, z);
    if !level.is_loaded(pos) {
        return Err(status::NOT_FOUND);
    }
    let (sky, block) = level.light(pos);
    let clamp = |v: i32| u32::try_from(v.clamp(0, 15)).unwrap_or(0);
    Ok((clamp(sky), clamp(block)))
}

// --- Chunks -------------------------------------------------------------------------------
