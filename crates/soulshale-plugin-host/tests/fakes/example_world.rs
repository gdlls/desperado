//! The worlds and blocks of the fakes in ABI 2.

use soulshale_abi::v2::blocks::{BellState, Light};
use soulshale_abi::v2::worlds::{RayHit, RaySpec, WorldInfo, raytrace_flag};
use soulshale_abi::v2::{
    BlockBox, BlockPos, BlockState, Str, Uuid, Vec3, WorldHandle, block_state, status,
};
use soulshale_data::block::BlockId;
use soulshale_plugin_host::v2::{self, Caller, Error, Result};

use super::super::{FakeServer, FakeWorld, PLAYER};

const WORLDS: [&str; 2] = ["minecraft:overworld", "minecraft:the_nether"];

fn world(h: WorldHandle) -> Result<&'static str> {
    WORLDS
        .get(h.index as usize)
        .copied()
        .filter(|_| h.generation == 0)
        .ok_or_else(|| Error::not_found("no world"))
}

impl v2::WorldsGlobal for FakeServer {
    fn list(&self, _: &Caller<'_>, out: &mut dyn FnMut(&WorldHandle)) -> Result<()> {
        for index in 0..2 {
            out(&WorldHandle {
                index,
                generation: 0,
            });
        }
        Ok(())
    }

    fn info(&self, _: &Caller<'_>, h: WorldHandle, out: &mut dyn FnMut(&WorldInfo)) -> Result<()> {
        let name = world(h)?;
        out(&WorldInfo {
            size: 0,
            world: h,
            environment: 0,
            flags: 1,
            seed: 0,
            dimension: Str::new(name),
            folder: Str::new("world"),
            min_y: -64,
            height: 384,
            dimension_type: Str::new("minecraft:overworld"),
        });
        Ok(())
    }

    fn find(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: &str,
    ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::WorldHandle> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn create(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: &soulshale_abi::v2::worlds::WorldCreate,
    ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::WorldHandle> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn unload(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: soulshale_abi::v2::WorldHandle,
        _: bool,
    ) -> soulshale_plugin_host::v2::Result<()> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn time(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: soulshale_abi::v2::WorldHandle,
    ) -> soulshale_plugin_host::v2::Result<i64> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn set_time(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: soulshale_abi::v2::WorldHandle,
        _: i64,
    ) -> soulshale_plugin_host::v2::Result<()> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn weather(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: soulshale_abi::v2::WorldHandle,
    ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::WeatherInfo> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn set_weather(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: soulshale_abi::v2::WorldHandle,
        _: u32,
        _: i32,
    ) -> soulshale_plugin_host::v2::Result<()> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn game_rule(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: soulshale_abi::v2::WorldHandle,
        _: &str,
    ) -> soulshale_plugin_host::v2::Result<std::string::String> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn set_game_rule(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: soulshale_abi::v2::WorldHandle,
        _: &str,
        _: &str,
    ) -> soulshale_plugin_host::v2::Result<()> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }

    fn view_distance(&self, _: &Caller<'_>, h: WorldHandle) -> Result<i32> {
        world(h).map(|_| 10)
    }

    fn set_view_distance(&self, _: &Caller<'_>, _: WorldHandle, _: i32) -> Result<()> {
        Err(Error::unsupported())
    }

    fn simulation_distance(&self, _: &Caller<'_>, h: WorldHandle) -> Result<i32> {
        world(h).map(|_| 10)
    }

    fn set_simulation_distance(&self, _: &Caller<'_>, _: WorldHandle, _: i32) -> Result<()> {
        Err(Error::unsupported())
    }
}

fn text(state: soulshale_data::block::BlockState) -> String {
    let mut text = state.block().name().to_owned();
    let properties: Vec<String> = state
        .properties()
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    if !properties.is_empty() {
        text.push('[');
        text.push_str(&properties.join(","));
        text.push(']');
    }
    text
}

impl v2::BlocksGlobal for FakeServer {
    fn parse_state(&self, _: &Caller<'_>, text: &str) -> Result<BlockState> {
        let name = text.split('[').next().unwrap_or_default();
        BlockId::by_name(name)
            .map(|b| u32::from(b.default_state().0))
            .ok_or_else(|| Error::invalid("unknown block"))
    }

    fn state_text(&self, _: &Caller<'_>, state: BlockState) -> Result<String> {
        let state = soulshale_data::block::BlockState(
            u16::try_from(state).map_err(|_| Error::invalid("bad state"))?,
        );
        if !state.is_valid() {
            return Err(Error::invalid("bad state"));
        }
        Ok(text(state))
    }

    fn state_type(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: u32,
    ) -> soulshale_plugin_host::v2::Result<u32> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn face_sturdy(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: u32,
        _: u32,
        _: u32,
    ) -> soulshale_plugin_host::v2::Result<bool> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn state_shape(
        &self,
        _: &soulshale_plugin_host::v2::Caller<'_>,
        _: u32,
        _: BlockPos,
        _: &mut dyn FnMut(&soulshale_abi::v2::Aabb),
    ) -> soulshale_plugin_host::v2::Result<()> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
}

impl v2::BlocksRead for FakeWorld {
    fn prop(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: soulshale_abi::v2::BlockPos,
        _: u32,
    ) -> v2::Result<soulshale_abi::v2::Value> {
        Err(v2::Error::unsupported())
    }

    fn get(&self, _: WorldHandle, pos: BlockPos) -> Result<BlockState> {
        let log = BlockId::by_name("minecraft:oak_log").map(|b| u32::from(b.default_state().0));
        match log {
            Some(log) if (pos.x, pos.y, pos.z) == (1, 65, 9) => Ok(log),
            _ => Err(Error::code(status::NOT_LOADED)),
        }
    }

    fn get_box(&self, _: WorldHandle, _: BlockBox, out: &mut [BlockState]) -> Result<()> {
        out.fill(block_state::NONE);
        Ok(())
    }

    fn entity_nbt(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: soulshale_abi::BlockPos,
    ) -> soulshale_plugin_host::v2::Result<std::string::String> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn biome(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: soulshale_abi::BlockPos,
    ) -> soulshale_plugin_host::v2::Result<u32> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn light(&self, _: WorldHandle, _: BlockPos) -> Result<Light> {
        Err(Error::unsupported())
    }
    fn drops(
        &self,
        _: WorldHandle,
        _: BlockPos,
        _: u64,
        _: soulshale_abi::Uuid,
        _: &mut dyn FnMut(&u64),
    ) -> Result<()> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn signal(&self, _: WorldHandle, _: BlockPos, _: u32, _: u32) -> Result<u32> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn can_survive(&self, _: WorldHandle, _: BlockPos, _: BlockState) -> Result<bool> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn bell(&self, _: WorldHandle, _: BlockPos) -> Result<BellState> {
        Err(Error::unsupported())
    }

    fn destroy_progress(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: soulshale_abi::v2::BlockPos,
        _: soulshale_abi::v2::Uuid,
    ) -> soulshale_plugin_host::v2::Result<f32> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn is_suffocating(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: soulshale_abi::v2::BlockPos,
    ) -> soulshale_plugin_host::v2::Result<bool> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
}

impl v2::BlocksWrite for FakeWorld {
    fn set(&mut self, _: WorldHandle, _: BlockPos, _: BlockState, _: u32) -> Result<bool> {
        Ok(false)
    }

    fn set_box(&mut self, _: WorldHandle, _: BlockBox, _: &[BlockState], _: u32) -> Result<u64> {
        Ok(0)
    }
}

impl v2::WorldsRead for FakeWorld {
    fn poi(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: soulshale_abi::BlockPos,
        _: i32,
        _: u32,
        _: &mut dyn FnMut(&soulshale_abi::v2::worlds::PoiHit),
    ) -> soulshale_plugin_host::v2::Result<()> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn clock(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: u32,
    ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::ClockInfo> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn prop(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: u32,
    ) -> v2::Result<soulshale_abi::v2::Value> {
        Err(v2::Error::unsupported())
    }

    fn plugin_data(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: u32,
        _: i32,
        _: i32,
    ) -> v2::Result<Vec<u8>> {
        Err(v2::Error::unsupported())
    }

    fn game_time(&self, _: WorldHandle) -> Result<i64> {
        Ok(0)
    }

    fn sky_darken(&self, _: WorldHandle) -> Result<i32> {
        Ok(0)
    }

    fn raytrace(&self, _: WorldHandle, ray: &RaySpec) -> Result<RayHit> {
        assert_eq!(ray.ignore.to_u128(), PLAYER);
        assert!(ray.flags & raytrace_flag::BLOCKS != 0);
        assert!(
            (ray.to.z - ray.from.z - 50.0).abs() < 1e-9,
            "{:?} {:?}",
            ray.from,
            ray.to
        );
        Ok(RayHit {
            size: 0,
            kind: soulshale_abi::v2::worlds::ray_hit::BLOCK,
            pos: Vec3 {
                x: 1.0,
                y: 65.0,
                z: 9.0,
            },
            block: BlockPos { x: 1, y: 65, z: 9 },
            face: 2,
            entity: Uuid::NIL,
        })
    }

    fn spawn(
        &self,
        _: soulshale_abi::v2::WorldHandle,
    ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::Location> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn border(
        &self,
        _: soulshale_abi::v2::WorldHandle,
    ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::BorderInfo> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn collision_boxes(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: soulshale_abi::Aabb,
        _: u32,
        _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Aabb),
    ) -> soulshale_plugin_host::v2::Result<()> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn box_check(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: soulshale_abi::Aabb,
        _: u32,
    ) -> soulshale_plugin_host::v2::Result<u32> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn collide_move(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: &soulshale_abi::v2::worlds::MoveQuery,
    ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::MoveResult> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }

    fn spawn_limit(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: u32,
    ) -> soulshale_plugin_host::v2::Result<i32> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn ticks_per_spawn(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: u32,
    ) -> soulshale_plugin_host::v2::Result<i32> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn spawn_flags(
        &self,
        _: soulshale_abi::v2::WorldHandle,
    ) -> soulshale_plugin_host::v2::Result<u32> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn bonus_chest(
        &self,
        _: soulshale_abi::v2::WorldHandle,
    ) -> soulshale_plugin_host::v2::Result<bool> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
    fn dragon_fight(
        &self,
        _: soulshale_abi::v2::WorldHandle,
    ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::DragonFightInfo> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }

    fn locate_biome(
        &self,
        _: soulshale_abi::v2::WorldHandle,
        _: &soulshale_abi::v2::worlds::BiomeSearch,
    ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::BiomeHit> {
        Err(soulshale_plugin_host::v2::Error::unsupported())
    }
}
