//! [`NeighbourBiomes`]: the noise biomes of the 3×3 chunks around a chunk in the terrain stage.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "offsets within the 3×3 area and quart coordinates within 0..4: small, non-negative values"
)]

use soulshale_base::ChunkPos;
use soulshale_chunk::{BiomeId, Biomes, PalettedContainer};

use crate::biome::BiomeManager;
use crate::proto::ProtoChunk;

/// The noise biomes of a 3×3 chunk area around a chunk (row-major, `dz` outer, `dx` inner, the
/// centre at index 4), as the terrain stage reads them from its neighbours.
#[derive(Clone, Debug)]
pub struct NeighbourBiomes {
    min_section: i32,
    chunks: [Vec<PalettedContainer<Biomes>>; 9],
}

impl NeighbourBiomes {
    /// Collects the biomes of the 3×3 chunks around `center`; `chunk(dx, dz)` returns the
    /// neighbour at that offset (offsets in `-1..=1`), which must have finished [`super::Stage::Biomes`].
    pub fn collect<'a>(mut chunk: impl FnMut(i32, i32) -> &'a ProtoChunk) -> Self {
        let mut min_section = 0;
        let chunks = std::array::from_fn(|i| {
            let (dx, dz) = (i as i32 % 3 - 1, i as i32 / 3 - 1);
            let c = chunk(dx, dz);
            min_section = c.min_y() >> 4;
            c.biome_sections()
                .iter()
                .map(|s| s.biomes().clone())
                .collect()
        });
        Self {
            min_section,
            chunks,
        }
    }

    /// The biomes of the 3×3 chunks around a chunk: each chunk's biome containers, bottom
    /// section first, in the order of [`Self::collect`]; `min_section` is the lowest section Y.
    pub fn new(min_section: i32, chunks: [Vec<PalettedContainer<Biomes>>; 9]) -> Self {
        Self {
            min_section,
            chunks,
        }
    }

    /// `ChunkAccess.getNoiseBiome` of the chunk containing the quart, for quarts of the 3×3
    /// area around `center`.
    pub(super) fn noise_biome(
        &self,
        center: ChunkPos,
        quart_x: i32,
        quart_y: i32,
        quart_z: i32,
    ) -> BiomeId {
        let dx = (quart_x >> 2) - center.x;
        let dz = (quart_z >> 2) - center.z;
        debug_assert!((-1..=1).contains(&dx) && (-1..=1).contains(&dz));
        let sections = &self.chunks[((dz + 1) * 3 + dx + 1) as usize];
        let min_quart = self.min_section << 2;
        let max_quart = min_quart + (sections.len() as i32) * 4 - 1;
        let qy = quart_y.clamp(min_quart, max_quart);
        let section = ((qy >> 2) - self.min_section) as usize;
        sections[section].get_at((quart_x & 3) as u32, (qy & 3) as u32, (quart_z & 3) as u32)
    }

    /// `collectPossibleBiomes(region, 1)`: every biome in the 3×3 area, sorted.
    pub(super) fn possible_biomes(&self) -> Vec<BiomeId> {
        let mut out = Vec::new();
        for container in self.chunks.iter().flatten() {
            container.for_each_count(|biome, count| {
                if count > 0 && !out.contains(&biome) {
                    out.push(biome);
                }
            });
        }
        out.sort_unstable();
        out
    }

    /// `biomeManager.getBiome(x, y, z)` of a block of chunk `center` over these biomes; `only`
    /// is the single biome of the area, if it has one. The zoom picks one of the eight quarts
    /// around the block: when the area or those eight hold one biome, that is the answer
    /// without its hashing.
    pub(super) fn zoomed_biome(
        &self,
        manager: BiomeManager,
        center: ChunkPos,
        only: Option<BiomeId>,
        block: (i32, i32, i32),
    ) -> BiomeId {
        if let Some(biome) = only {
            return biome;
        }
        let (x, y, z) = block;
        let (qx, qy, qz) = (
            x.wrapping_sub(2) >> 2,
            y.wrapping_sub(2) >> 2,
            z.wrapping_sub(2) >> 2,
        );
        let first = self.noise_biome(center, qx, qy, qz);
        if (1..8).all(|i| {
            self.noise_biome(center, qx + (i >> 2), qy + ((i >> 1) & 1), qz + (i & 1)) == first
        }) {
            return first;
        }
        manager.get_biome(x, y, z, &mut |qx, qy, qz| {
            self.noise_biome(center, qx, qy, qz)
        })
    }
}
