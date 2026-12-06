//! The recording side of the block log (#668): while a cause is set (a player's packets, a
//! fire or fluid tick, a piston, an explosion, a mob's block change), every block change of
//! the level is noted with its old and new state, so that the server can write it to the
//! log in the background and roll it back later.
//!
//! Without a log the level holds `None` and [`Level::set_block_depth`] costs one branch more,
//! with a log but no cause (redstone, growth, the world's own ticks) two. Changes the
//! cause made directly are kept; of the changes they cause in turn (neighbour updates) only
//! those that make another block, so a lever does not log the redstone it powers, but a torch
//! that falls off a broken block is logged with the break.

use soulshale_base::BlockPos;
use soulshale_data::block::BlockState;
use soulshale_data::entity::EntityTypeId;
use soulshale_nbt::Compound;
use soulshale_world::entity::EntityId;
use soulshale_worldgen::behaviour::StateExt;

use super::{Level, update};
use crate::item::ItemStack;

/// Who or what makes the block changes while it is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// A player (UUID): its packets, its tick, the commands it runs.
    Player(u128),
    /// Fire spreading and burning blocks.
    Fire,
    /// Water flowing.
    Water,
    /// Lava flowing and setting fire.
    Lava,
    /// Pistons moving blocks.
    Piston,
    /// An explosion of an entity type (a creeper, TNT), or of a block without one.
    Explosion(Option<EntityTypeId>),
    /// A mob changing blocks (an enderman, a ravager, a wither).
    Entity(Option<EntityTypeId>),
}

impl Cause {
    /// The name of a cause without a player (`fire`, `creeper`); `None` for players.
    pub fn name(self) -> Option<String> {
        let kind = |k: Option<EntityTypeId>, without: &str| {
            k.map_or(without, |k| {
                let name = k.name();
                name.strip_prefix("minecraft:").unwrap_or(name)
            })
            .to_owned()
        };
        Some(match self {
            Cause::Player(_) => return None,
            Cause::Fire => "fire".to_owned(),
            Cause::Water => "water".to_owned(),
            Cause::Lava => "lava".to_owned(),
            Cause::Piston => "piston".to_owned(),
            Cause::Explosion(k) => kind(k, "explosion"),
            Cause::Entity(k) => kind(k, "entity"),
        })
    }
}

/// What the log records (`blocklog.record-*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "one switch per kind of change, as the settings name them"
)]
pub struct Kinds {
    /// Blocks players break, place and change.
    pub players: bool,
    /// Items players put into and take from containers.
    pub containers: bool,
    /// Sign texts players write.
    pub signs: bool,
    /// Blocks explosions destroy.
    pub explosions: bool,
    /// Fire spreading and burning blocks.
    pub fire: bool,
    /// Water and lava flowing.
    pub fluids: bool,
    /// Blocks pistons move.
    pub pistons: bool,
    /// Blocks mobs change.
    pub entities: bool,
}

impl Kinds {
    fn allows(self, cause: Cause) -> bool {
        match cause {
            Cause::Player(_) => self.players,
            Cause::Fire => self.fire,
            Cause::Water | Cause::Lava => self.fluids,
            Cause::Piston => self.pistons,
            Cause::Explosion(_) => self.explosions,
            Cause::Entity(_) => self.entities,
        }
    }
}

/// What a [`Change`] changed besides the block state.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// The block (with its block entity before, if it had one).
    Block,
    /// A sign's text: the block entity after (`old_nbt` holds the one before).
    Sign(Compound),
    /// Items put into (> 0) or taken from (< 0) the container: one item of the kind (count 1)
    /// and the amount.
    Container(ItemStack, i32),
}

/// One recorded change.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// The block.
    pub pos: BlockPos,
    /// The state before.
    pub old: BlockState,
    /// The state after.
    pub new: BlockState,
    /// The block entity before (`saveWithFullMetadata`), when the block had one.
    pub old_nbt: Option<Compound>,
    /// Who or what did it.
    pub cause: Cause,
    /// What else changed.
    pub what: What,
}

/// The cause of a block's scheduled tick: fire spreading and burning.
pub(super) fn block_tick_cause(state: BlockState) -> Option<Cause> {
    use soulshale_data::block::ids;
    (state.is(ids::FIRE) || state.is(ids::SOUL_FIRE)).then_some(Cause::Fire)
}

/// The cause of a fluid's tick.
pub(super) fn fluid_cause(fluid: soulshale_data::fluid::FluidState) -> Cause {
    if crate::block::fluid::is_lava(fluid) {
        Cause::Lava
    } else {
        Cause::Water
    }
}

/// The cause of a block event: pistons moving blocks.
pub(super) fn block_event_cause(state: BlockState) -> Option<Cause> {
    use soulshale_data::block::ids;
    (state.is(ids::PISTON) || state.is(ids::STICKY_PISTON)).then_some(Cause::Piston)
}

/// The containers open while their contents are watched: at most this many (a missed close
/// cannot grow the list).
const MAX_OPEN: usize = 512;

/// The log's state in a level.
#[derive(Debug)]
pub struct Recorder {
    kinds: Kinds,
    cause: Option<Cause>,
    /// Nesting of [`Level::set_block_depth`] calls under the cause.
    depth: u32,
    changes: Vec<Change>,
    /// The mobs that asked to change blocks since the last [`Level::take_logged_changes`]
    /// (position, entity type), for the cause of the world actions they queued.
    mob_causes: Vec<(BlockPos, EntityTypeId)>,
    /// The contents of containers players opened: player, container block, stacks.
    open: Vec<(EntityId, BlockPos, Vec<ItemStack>)>,
}

/// The cause a scope replaced, given back to [`Level::log_cause_end`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct LogScope(Saved);

#[derive(Clone, Copy, Debug)]
enum Saved {
    /// The scope changed nothing.
    Nothing,
    /// The cause before the scope.
    Cause(Option<Cause>),
}

impl Level {
    /// Turns the block log on with what it records, or off (`None`).
    pub fn set_block_log(&mut self, kinds: Option<Kinds>) {
        match (kinds, self.blocklog.as_deref_mut()) {
            (None, _) => self.blocklog = None,
            (Some(kinds), Some(log)) => log.kinds = kinds,
            (Some(kinds), None) => {
                self.blocklog = Some(Box::new(Recorder {
                    kinds,
                    cause: None,
                    depth: 0,
                    changes: Vec::new(),
                    mob_causes: Vec::new(),
                    open: Vec::new(),
                }));
            }
        }
    }

    /// Whether the block log records in this level.
    #[inline]
    pub fn block_log_on(&self) -> bool {
        self.blocklog.is_some()
    }

    /// What the block log records in this level; `None` while it is off.
    pub fn block_log_kinds(&self) -> Option<Kinds> {
        self.blocklog.as_deref().map(|log| log.kinds)
    }

    /// The changes recorded since the last call.
    pub fn take_logged_changes(&mut self) -> Vec<Change> {
        self.blocklog
            .as_deref_mut()
            .map(|log| {
                log.mob_causes.clear();
                std::mem::take(&mut log.changes)
            })
            .unwrap_or_default()
    }

    /// Takes the mobs' block change requests of a mob tick ([`crate::mob::MobContext`]), so
    /// that the world actions they queued name them ([`Self::mob_block_cause`]).
    pub fn note_mob_causes(&mut self, causes: &mut Vec<(BlockPos, EntityTypeId)>) {
        match self.blocklog.as_deref_mut() {
            Some(log) if log.mob_causes.len() < 65_536 => log.mob_causes.append(causes),
            _ => causes.clear(),
        }
    }

    /// The cause of a world action changing the block at `pos`: the entity `by` (a player or
    /// a mob) when known, else the mob that asked for it ([`Self::note_mob_causes`]).
    pub(crate) fn mob_block_cause(&self, pos: BlockPos, by: Option<EntityId>) -> Cause {
        if let Some(e) = by.and_then(|id| self.entities.store.get(id)) {
            return if e.kind().name() == "minecraft:player" {
                Cause::Player(e.uuid())
            } else {
                Cause::Entity(Some(e.kind()))
            };
        }
        let kind = self.blocklog.as_deref().and_then(|log| {
            log.mob_causes
                .iter()
                .rev()
                .find(|(p, _)| *p == pos)
                .map(|&(_, k)| k)
        });
        Cause::Entity(kind)
    }

    /// From now on the block changes are `cause`'s (computed only when the log records,
    /// and only kept when it records that kind) until [`Self::log_cause_end`].
    #[inline]
    pub fn log_cause_begin(&mut self, cause: impl FnOnce(&Level) -> Cause) -> LogScope {
        if self.blocklog.is_none() {
            return LogScope(Saved::Nothing);
        }
        self.log_cause_begin_cold(cause(self))
    }

    #[cold]
    fn log_cause_begin_cold(&mut self, cause: Cause) -> LogScope {
        let Some(log) = self.blocklog.as_deref_mut() else {
            return LogScope(Saved::Nothing);
        };
        let new = log.kinds.allows(cause).then_some(cause);
        LogScope(Saved::Cause(std::mem::replace(&mut log.cause, new)))
    }

    /// [`Self::log_cause_begin`] of a cause that may be none (then the scope changes nothing).
    #[inline]
    pub fn log_cause_begin_if(&mut self, cause: impl FnOnce() -> Option<Cause>) -> LogScope {
        if self.blocklog.is_none() {
            return LogScope(Saved::Nothing);
        }
        match cause() {
            Some(cause) => self.log_cause_begin_cold(cause),
            None => LogScope(Saved::Nothing),
        }
    }

    /// [`Self::log_cause_begin`] of the explosion of `source` (its entity type when it is
    /// still there). Kept out of line, so the explosion code is built as without a log.
    #[inline]
    pub(super) fn explosion_log_scope(&mut self, source: Option<EntityId>) -> LogScope {
        if self.blocklog.is_none() {
            return LogScope(Saved::Nothing);
        }
        self.explosion_log_scope_cold(source)
    }

    #[cold]
    #[inline(never)]
    fn explosion_log_scope_cold(&mut self, source: Option<EntityId>) -> LogScope {
        let kind = source.and_then(|s| self.entities.store.get(s).map(|e| e.kind()));
        self.log_cause_begin_cold(Cause::Explosion(kind))
    }

    /// Ends a scope of [`Self::log_cause_begin`]: the cause before it is back.
    #[inline]
    pub fn log_cause_end(&mut self, scope: LogScope) {
        if let (Saved::Cause(saved), Some(log)) = (scope.0, self.blocklog.as_deref_mut()) {
            log.cause = saved;
        }
    }

    /// Runs `f` with the block changes made by `cause` ([`Self::log_cause_begin`]).
    #[inline]
    pub fn with_log_cause<R>(
        &mut self,
        cause: impl FnOnce(&Level) -> Cause,
        f: impl FnOnce(&mut Level) -> R,
    ) -> R {
        let scope = self.log_cause_begin(cause);
        let result = f(self);
        self.log_cause_end(scope);
        result
    }

    /// Whether the block changes made now are recorded.
    #[inline]
    pub(super) fn log_has_cause(&self) -> bool {
        self.blocklog
            .as_deref()
            .is_some_and(|log| log.cause.is_some())
    }

    /// [`Self::set_block_depth`] while a cause is set: the change is recorded.
    #[cold]
    pub(super) fn set_block_logged(
        &mut self,
        pos: BlockPos,
        state: BlockState,
        flags: u32,
        limit: i32,
    ) -> bool {
        if !self.in_height(pos.y) {
            return false;
        }
        self.load_chunk(pos.chunk());
        let old = self.block(pos);
        let old_nbt = if old.block().info().block_entity == u16::MAX || old == state {
            None
        } else {
            self.block_entity_nbt(pos)
        };
        let Some(log) = self.blocklog.as_deref_mut() else {
            return self.set_block_plain(pos, state, flags, limit);
        };
        log.depth += 1;
        let (cause, direct) = (log.cause, log.depth == 1);
        let set = self.set_block_plain(pos, state, flags, limit);
        let Some(log) = self.blocklog.as_deref_mut() else {
            return set;
        };
        log.depth -= 1;
        let Some(cause) = cause else {
            return set;
        };
        let other_block = old.block() != state.block();
        if set && old != state && (other_block || (direct && matches!(cause, Cause::Player(_)))) {
            log.changes.push(Change {
                pos,
                old,
                new: state,
                old_nbt,
                cause,
                what: What::Block,
            });
        }
        set
    }

    /// Whether sign texts of players are recorded.
    pub(crate) fn logs_signs(&self) -> bool {
        self.blocklog.as_deref().is_some_and(|log| log.kinds.signs)
    }

    /// Records that `player` changed the sign at `pos`, which was `old` before.
    pub(crate) fn log_sign_change(&mut self, pos: BlockPos, player: u128, old: Option<Compound>) {
        let (Some(old), Some(new)) = (old, self.block_entity_nbt(pos)) else {
            return;
        };
        if old == new {
            return;
        }
        let state = self.block(pos);
        if let Some(log) = self.blocklog.as_deref_mut() {
            log.changes.push(Change {
                pos,
                old: state,
                new: state,
                old_nbt: Some(old),
                cause: Cause::Player(player),
                what: What::Sign(new),
            });
        }
    }

    /// A player opened the container at `pos`: its contents are kept to compare at
    /// [`Self::log_container_close`]. Mobs opening chests are not watched.
    pub(crate) fn log_container_open(&mut self, player: EntityId, pos: BlockPos) {
        let watched = self
            .blocklog
            .as_deref()
            .is_some_and(|log| log.kinds.containers);
        let by_player = self
            .entities
            .store
            .get(player)
            .is_some_and(|e| e.kind().name() == "minecraft:player");
        if !(watched && by_player) {
            return;
        }
        let Some(items) = crate::block::container::items(self, pos).map(<[ItemStack]>::to_vec)
        else {
            return;
        };
        if let Some(log) = self.blocklog.as_deref_mut() {
            log.open.retain(|(p, q, _)| (*p, *q) != (player, pos));
            if log.open.len() >= MAX_OPEN {
                log.open.remove(0);
            }
            log.open.push((player, pos, items));
        }
    }

    /// A player closed its container menu: what it put in and took out is recorded.
    pub(crate) fn log_container_close(&mut self, player: EntityId) {
        let Some(log) = self.blocklog.as_deref_mut() else {
            return;
        };
        if !log.open.iter().any(|(p, ..)| *p == player) {
            return;
        }
        let mut watched = Vec::new();
        log.open.retain(|entry| {
            if entry.0 == player {
                watched.push((entry.1, entry.2.clone()));
            }
            entry.0 != player
        });
        let Some(uuid) = self.entities.store.get(player).map(|e| e.uuid()) else {
            return;
        };
        for (pos, before) in watched {
            let Some(after) = crate::block::container::items(self, pos) else {
                continue;
            };
            if after.len() != before.len() {
                continue;
            }
            let diff = item_diff(&before, after);
            let state = self.block(pos);
            if let Some(log) = self.blocklog.as_deref_mut() {
                log.changes
                    .extend(diff.into_iter().map(|(item, amount)| Change {
                        pos,
                        old: state,
                        new: state,
                        old_nbt: None,
                        cause: Cause::Player(uuid),
                        what: What::Container(item, amount),
                    }));
            }
        }
    }

    /// Sets the block at `pos` to a state of the log (a rollback or restore): without
    /// neighbour updates, drops or `onPlace`, like a world editor; then the block entity from
    /// `nbt`. Returns whether the block changed.
    pub fn apply_logged_state(
        &mut self,
        pos: BlockPos,
        state: BlockState,
        nbt: Option<&Compound>,
    ) -> bool {
        let flags = update::CLIENTS
            | update::KNOWN_SHAPE
            | update::SUPPRESS_DROPS
            | update::SKIP_BLOCK_ENTITY_SIDEEFFECTS
            | update::SKIP_ON_PLACE;
        let changed = self.block(pos) != state && self.set_block_plain(pos, state, flags, 0);
        if let Some(nbt) = nbt
            && self.block(pos) == state
        {
            self.load_block_entity_nbt(pos, nbt);
            return true;
        }
        changed
    }

    /// Puts `amount` items like `item` into the container at `pos` (`amount` > 0) or takes
    /// them out (< 0), for a rollback or restore of container changes. Returns how many it
    /// moved.
    pub fn apply_logged_items(&mut self, pos: BlockPos, item: &ItemStack, amount: i32) -> i32 {
        let max = crate::item::max_stack_size(item).max(1);
        let Some(items) = crate::block::container::items_mut(self, pos) else {
            return 0;
        };
        let mut left = amount.abs();
        if amount > 0 {
            for slot in items
                .iter_mut()
                .filter(|s| s.same_item_same_components(item))
            {
                let n = left.min(max - slot.count).max(0);
                slot.count += n;
                left -= n;
            }
            for slot in items.iter_mut().filter(|s| s.is_empty()) {
                if left == 0 {
                    break;
                }
                let n = left.min(max);
                *slot = item.clone();
                slot.count = n;
                left -= n;
            }
        } else {
            for slot in items
                .iter_mut()
                .rev()
                .filter(|s| s.same_item_same_components(item))
            {
                let n = left.min(slot.count);
                slot.count -= n;
                left -= n;
                if slot.count == 0 {
                    *slot = ItemStack::EMPTY;
                }
            }
        }
        let moved = amount.abs() - left;
        if moved > 0 {
            crate::block::container::set_changed(self, pos);
        }
        moved
    }
}

/// The items put in (> 0) and taken out (< 0) between two contents, one per kind of item
/// (count 1).
fn item_diff(before: &[ItemStack], after: &[ItemStack]) -> Vec<(ItemStack, i32)> {
    let mut totals: Vec<(ItemStack, i32)> = Vec::new();
    let mut add = |stack: &ItemStack, sign: i32| {
        if stack.is_empty() {
            return;
        }
        if let Some((_, n)) = totals
            .iter_mut()
            .find(|(s, _)| s.same_item_same_components(stack))
        {
            *n += sign * stack.count;
        } else {
            let mut one = stack.clone();
            one.count = 1;
            totals.push((one, sign * stack.count));
        }
    };
    for s in before {
        add(s, -1);
    }
    for s in after {
        add(s, 1);
    }
    totals.retain(|(_, n)| *n != 0);
    totals
}
