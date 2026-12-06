//! The block position properties of blocks 2.6: the height adjusted temperature, a sign's
//! editor, a container lid a plugin keeps open and whether a chest is blocked.

use soulshale_abi::v2::blocks::block_prop;
use soulshale_abi::v2::{BlockPos, Uuid, Value, value_tag};
use soulshale_game::level::BlockEntity;
use soulshale_plugin_host::v2::{Error, Result};

use super::entity_gaps::{boolean, flag, float};
use super::{PluginWorld, ReadWorld};

fn at(pos: BlockPos) -> soulshale_base::BlockPos {
    soulshale_base::BlockPos::new(pos.x, pos.y, pos.z)
}

fn no_prop() -> Error {
    Error::invalid("the block has no such property")
}

/// A property of the block position.
pub(super) fn get(w: &impl ReadWorld, pos: BlockPos, prop: u32) -> Result<Value> {
    let level = w.level()?;
    let pos = at(pos);
    if level.loaded_block(pos).is_none() {
        return Err(Error::not_found("the chunk is not loaded"));
    }
    match prop {
        block_prop::TEMPERATURE => {
            let climate = level.climate().ok_or_else(no_prop)?;
            let biome = climate.biomes.get(level.biome(pos));
            let t = biome.temperature_at(pos.x, pos.y, pos.z, climate.sea_level);
            Ok(float(f64::from(t)))
        }
        block_prop::SIGN_EDITOR => match level.block_entity(pos) {
            Some(BlockEntity::Sign(s)) => Ok(Value {
                uuid: Uuid::from_u128(s.editor.unwrap_or(0)),
                tag: value_tag::UUID,
                ..float(0.0)
            }),
            _ => Err(no_prop()),
        },
        block_prop::LID_OPEN => soulshale_game::block::container::plugin_open(level, pos)
            .map(flag)
            .ok_or_else(no_prop),
        block_prop::CHEST_BLOCKED => {
            if level.block_entity(pos).is_none() {
                return Err(no_prop());
            }
            Ok(flag(soulshale_game::block::container::chest_blocked(
                level, pos,
            )))
        }
        _ => Err(no_prop()),
    }
}

/// Sets a property of the block position.
pub(super) fn set(w: &mut PluginWorld<'_>, pos: BlockPos, prop: u32, value: &Value) -> Result<()> {
    let level = w.0.level_mut();
    let pos = at(pos);
    if level.loaded_block(pos).is_none() {
        return Err(Error::not_found("the chunk is not loaded"));
    }
    match prop {
        block_prop::SIGN_EDITOR => match level.block_entity_mut(pos) {
            Some(BlockEntity::Sign(s)) if value.tag == value_tag::UUID => {
                let u = value.uuid.to_u128();
                s.editor = (u != 0).then_some(u);
                Ok(())
            }
            _ => Err(no_prop()),
        },
        block_prop::LID_OPEN => {
            let open = boolean(value).map_err(|_| Error::invalid("not a boolean"))?;
            if soulshale_game::block::container::set_plugin_open(level, pos, open) {
                Ok(())
            } else {
                Err(no_prop())
            }
        }
        _ => Err(no_prop()),
    }
}
