//! Worlds 2.7: Paper's void damage settings and the block entity counts of a world, where
//! lightning strikes, and the plugin data of a world (`BukkitValues` of `level.dat`) and of
//! its chunks (`ChunkBukkitValues`).

use soulshale_abi::v2::worlds::{data_scope, world_prop};
use soulshale_abi::v2::{BlockPos, Value};
use soulshale_base::ChunkPos;
use soulshale_game::level::Level;
use soulshale_nbt::read::Budget;
use soulshale_nbt::{Compound, Tag};
use soulshale_plugin_host::v2::{Error, Result};

use super::entity_gaps::{boolean, flag, float, int};
use super::{PluginWorld, ReadWorld};
use crate::global::Global;

/// `level.dat` key of the overworld's plugin data (Paper's).
const WORLD_KEY: &str = "BukkitValues";
/// `level.dat` key of the other worlds' plugin data, by dimension.
const OTHER_WORLDS_KEY: &str = "SoulshaleBukkitValues";
/// The chunk tag of a chunk's plugin data (Paper's).
const CHUNK_KEY: &str = "ChunkBukkitValues";

fn invalid() -> Error {
    Error::invalid("no such world property")
}

/// The rain or thunder flag of `prop` ([`world_prop::RAINING`], [`world_prop::THUNDERING`]);
/// `None` for other properties.
pub(super) fn weather_flag(
    weather: &soulshale_game::survival::weather::WeatherData,
    prop: u32,
) -> Option<Value> {
    match prop {
        world_prop::RAINING => Some(flag(weather.raining)),
        world_prop::THUNDERING => Some(flag(weather.thundering)),
        _ => None,
    }
}

/// A property of the world.
pub(super) fn get(w: &impl ReadWorld, prop: u32) -> Result<Value> {
    let level = w.level()?;
    let v = level.settings.void_damage;
    Ok(match prop {
        world_prop::VOID_DAMAGE => flag(v.enabled),
        world_prop::VOID_DAMAGE_AMOUNT => float(f64::from(v.amount)),
        world_prop::VOID_DAMAGE_OFFSET => float(v.offset),
        world_prop::BLOCK_ENTITIES => {
            int(i64::try_from(level.block_entities.len()).unwrap_or(i64::MAX))
        }
        world_prop::TICKING_BLOCK_ENTITIES => {
            int(i64::try_from(level.block_entities.ticking()).unwrap_or(i64::MAX))
        }
        // Kept with the world's players and the server, which a view while the world ticks
        // does not reach.
        world_prop::HARDCORE
        | world_prop::DIFFICULTY
        | world_prop::RAINING
        | world_prop::THUNDERING => return Err(Error::wrong_owner()),
        _ => return Err(invalid()),
    })
}

fn number(v: &Value) -> Result<f64> {
    let n = match v.tag {
        soulshale_abi::v2::value_tag::FLOAT => v.f,
        #[allow(
            clippy::cast_precision_loss,
            reason = "plugin settings are small numbers"
        )]
        soulshale_abi::v2::value_tag::INT | soulshale_abi::v2::value_tag::BOOL => v.i as f64,
        _ => return Err(Error::invalid("not a number")),
    };
    if n.is_finite() {
        Ok(n)
    } else {
        Err(Error::invalid("not finite"))
    }
}

/// Sets a property of the world.
pub(super) fn set(w: &mut PluginWorld<'_>, prop: u32, value: &Value) -> Result<()> {
    if prop == world_prop::HARDCORE {
        return super::world_queries::set_hardcore(w, value);
    }
    if prop == world_prop::DIFFICULTY {
        return set_difficulty(w, value);
    }
    if matches!(prop, world_prop::RAINING | world_prop::THUNDERING) {
        let on = boolean(value).map_err(|_| Error::invalid("not a boolean"))?;
        let mut weather = w.1.level.weather();
        if prop == world_prop::RAINING {
            weather.raining = on;
            weather.rain_time = 0;
        } else {
            weather.thundering = on;
            weather.thunder_time = 0;
        }
        weather.clear_weather_time = 0;
        return Ok(());
    }
    let mut v = w.0.level().settings.void_damage;
    match prop {
        world_prop::VOID_DAMAGE => {
            v.enabled = boolean(value).map_err(|_| Error::invalid("not a boolean"))?;
        }
        world_prop::VOID_DAMAGE_AMOUNT => {
            #[allow(clippy::cast_possible_truncation, reason = "Paper keeps a float")]
            let amount = number(value)? as f32;
            v.amount = amount;
        }
        world_prop::VOID_DAMAGE_OFFSET => v.offset = number(value)?,
        _ => return Err(invalid()),
    }
    w.0.level_mut().settings.void_damage = v;
    w.0.survival.void_damage = v;
    Ok(())
}

/// Bukkit's `World.setDifficulty` (`MinecraftServer.setDifficulty` without a command): the
/// difficulty, sent to the players, with `DIFFICULTY_CHANGE` of this world.
fn set_difficulty(w: &mut PluginWorld<'_>, value: &Value) -> Result<()> {
    let id = number(value)?;
    if !(0.0..=3.0).contains(&id) || id.fract() != 0.0 {
        return Err(Error::invalid("not a difficulty"));
    }
    #[allow(clippy::cast_possible_truncation, reason = "checked to be 0 to 3")]
    let difficulty = soulshale_game::survival::rules::Difficulty::from_id(id as i32);
    let global = w.1;
    let previous = global.level.difficulty();
    if previous == difficulty {
        return Ok(());
    }
    global.level.set_difficulty(difficulty);
    global
        .players
        .broadcast(&crate::survival::change_difficulty(&global.level), None);
    if global
        .plugins
        .wants(soulshale_abi::host_slot::DIFFICULTY_CHANGE)
    {
        let mut ev = soulshale_game::hooks::Event {
            value: i64::from(difficulty.id()),
            extra: i64::from(previous.id()),
            ..soulshale_game::hooks::Event::new(soulshale_abi::host_slot::DIFFICULTY_CHANGE)
        };
        crate::plugins::fire_detached(global, w.0.id(), &mut ev);
    }
    Ok(())
}

/// `findLightningTargetAround` or, with `rod_only`, `findLightningRod`.
pub(super) fn lightning_target(w: &mut PluginWorld<'_>, pos: BlockPos, rod_only: bool) -> Value {
    let level = w.0.level_mut();
    let at = soulshale_base::BlockPos::new(pos.x, pos.y, pos.z);
    let hit = if rod_only {
        soulshale_game::lightning::find_lightning_rod(level, at)
            .map(|p| soulshale_base::BlockPos::new(p.x, p.y.saturating_add(1), p.z))
    } else {
        Some(soulshale_game::lightning::find_target_around(level, at))
    };
    hit.map_or_else(
        || Value {
            tag: soulshale_abi::v2::value_tag::NONE,
            ..flag(false)
        },
        |p| Value {
            tag: soulshale_abi::v2::value_tag::VEC3,
            v: soulshale_abi::v2::Vec3 {
                x: f64::from(p.x),
                y: f64::from(p.y),
                z: f64::from(p.z),
            },
            ..flag(false)
        },
    )
}

/// `findRespawnAndUseSpawnBlock` for the respawn point `at` without using an anchor charge.
pub(super) fn respawn_position(
    w: &mut PluginWorld<'_>,
    world: soulshale_abi::v2::WorldHandle,
    at: &soulshale_abi::v2::Location,
    forced: bool,
) -> Result<soulshale_abi::v2::Location> {
    let finite = [
        at.pos.x,
        at.pos.y,
        at.pos.z,
        f64::from(at.yaw),
        f64::from(at.pitch),
    ];
    if !finite.iter().all(|v| v.is_finite()) {
        return Err(Error::invalid("the respawn point is not finite"));
    }
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a block coordinate, Java's (int) floor"
    )]
    let block = |v: f64| v.floor() as i32;
    let config = soulshale_game::survival::player::RespawnConfig {
        dimension: String::new(),
        pos: soulshale_base::BlockPos::new(block(at.pos.x), block(at.pos.y), block(at.pos.z)),
        yaw: at.yaw,
        pitch: at.pitch,
        forced,
    };
    let level = w.0.level_mut();
    soulshale_game::survival::respawn::find_respawn_and_use_spawn_block(level, &config, false)
        .map(|(p, yaw, pitch)| soulshale_abi::v2::Location {
            world,
            pos: soulshale_abi::v2::Vec3 {
                x: p.x,
                y: p.y,
                z: p.z,
            },
            yaw,
            pitch,
        })
        .ok_or_else(|| Error::not_found("no usable respawn block there"))
}

/// The stored tags of a loaded chunk besides those the game decodes.
fn chunk_tags(level: &Level, x: i32, z: i32) -> Result<Compound> {
    let chunk = level
        .chunks
        .chunk(ChunkPos::new(x, z))
        .ok_or_else(|| Error::not_found("the chunk is not loaded"))?;
    let Some(bytes) = chunk.extra.clone() else {
        return Ok(Compound::new());
    };
    match soulshale_nbt::read::read_network(&mut &bytes[..], &mut Budget::record(bytes.len())) {
        Ok(Some(Tag::Compound(c))) => Ok(c),
        _ => Ok(Compound::new()),
    }
}

fn named(c: &Compound) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    soulshale_nbt::write::write_named("", c, &mut out)
        .map_err(|_| Error::invalid("the data cannot be written"))?;
    Ok(out)
}

/// The world's plugin data in `level.dat`.
fn world_data(global: &Global, dimension: &str) -> Option<Compound> {
    if dimension == "minecraft:overworld" {
        return global
            .level
            .legacy(WORLD_KEY)
            .and_then(|t| t.as_compound().cloned());
    }
    global.level.legacy(OTHER_WORLDS_KEY).and_then(|t| {
        t.as_compound()
            .and_then(|c| c.get(dimension))
            .and_then(Tag::as_compound)
            .cloned()
    })
}

/// The plugin data of the world (`global` needed) or a loaded chunk.
pub(super) fn plugin_data(
    level: &Level,
    global: Option<&Global>,
    scope: u32,
    x: i32,
    z: i32,
) -> Result<Vec<u8>> {
    let data = match scope {
        data_scope::WORLD => {
            let global = global.ok_or_else(Error::wrong_owner)?;
            world_data(global, &level.settings.dimension)
        }
        data_scope::CHUNK => chunk_tags(level, x, z)?
            .get(CHUNK_KEY)
            .and_then(Tag::as_compound)
            .cloned(),
        _ => return Err(Error::invalid("no such data scope")),
    };
    match data {
        Some(c) if !c.is_empty() => named(&c),
        _ => Ok(Vec::new()),
    }
}

/// Replaces the plugin data of the world or a loaded chunk.
pub(super) fn set_plugin_data(
    w: &mut PluginWorld<'_>,
    scope: u32,
    x: i32,
    z: i32,
    nbt: &[u8],
) -> Result<()> {
    let data = if nbt.is_empty() {
        Compound::new()
    } else {
        soulshale_nbt::read::read_named(&mut &nbt[..], &mut Budget::record(nbt.len()))
            .map_err(|_| Error::invalid("the data is no named compound"))?
    };
    let value = (!data.is_empty()).then_some(Tag::Compound(data));
    match scope {
        data_scope::WORLD => {
            let dimension = w.0.level().settings.dimension.clone();
            let level = &w.1.level;
            if dimension == "minecraft:overworld" {
                level.set_other(WORLD_KEY, value);
            } else {
                let mut all = level
                    .legacy(OTHER_WORLDS_KEY)
                    .and_then(|t| t.as_compound().cloned())
                    .unwrap_or_default();
                match value {
                    Some(v) => all.insert(dimension, v),
                    None => {
                        all.remove(&dimension);
                    }
                }
                level.set_other(
                    OTHER_WORLDS_KEY,
                    (!all.is_empty()).then_some(Tag::Compound(all)),
                );
            }
            Ok(())
        }
        data_scope::CHUNK => {
            let level = w.0.level_mut();
            let mut tags = chunk_tags(level, x, z)?;
            match value {
                Some(v) => tags.insert(CHUNK_KEY, v),
                None => {
                    if tags.remove(CHUNK_KEY).is_none() {
                        return Ok(());
                    }
                }
            }
            let extra = if tags.is_empty() {
                None
            } else {
                let mut out = Vec::new();
                soulshale_nbt::write::write_network_compound(&tags, &mut out)
                    .map_err(|_| Error::invalid("the data cannot be written"))?;
                Some(out.into())
            };
            level.chunks.set_stored_extra(ChunkPos::new(x, z), extra);
            Ok(())
        }
        _ => Err(Error::invalid("no such data scope")),
    }
}
