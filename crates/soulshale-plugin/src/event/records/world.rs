//! Generated from the ABI's definition of the events by `tests/generated.rs`: do not edit.

#![allow(clippy::doc_markdown, reason = "the documentation is the definition's")]
#![allow(clippy::elidable_lifetime_names, reason = "generated uniformly for records with and without borrowed fields")]

use soulshale_abi::v2 as abi;

use crate::event::Event;

///  `CHUNK_LOAD` and `CHUNK_UNLOAD`.
///
/// The record of [`ChunkLoad`](super::super::ChunkLoad), [`ChunkUnload`](super::super::ChunkUnload).
#[derive(Debug)]
pub struct ChunkEvent<'a> {
    raw: &'a mut abi::events::ChunkEvent,
}

impl<'a> Event<'a> for ChunkEvent<'a> {
    type Raw = abi::events::ChunkEvent;

    fn wrap(raw: &'a mut abi::events::ChunkEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> ChunkEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::ChunkEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  Chunk X.
    pub fn x(&self) -> i32 {
        self.raw.x
    }

    ///  Chunk Z.
    pub fn z(&self) -> i32 {
        self.raw.z
    }

    ///  Whether it was generated now (loading).
    pub fn generated(&self) -> bool {
        self.raw.generated != 0
    }
}

///  `WORLD_SAVE`.
///
/// The record of [`WorldSave`](super::super::WorldSave).
#[derive(Debug)]
pub struct WorldEvent<'a> {
    raw: &'a mut abi::events::WorldEvent,
}

impl<'a> Event<'a> for WorldEvent<'a> {
    type Raw = abi::events::WorldEvent;

    fn wrap(raw: &'a mut abi::events::WorldEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> WorldEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::WorldEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }
}

///  `WEATHER_CHANGE`.
///
/// The record of [`WeatherChange`](super::super::WeatherChange).
#[derive(Debug)]
pub struct WeatherChangeEvent<'a> {
    raw: &'a mut abi::events::WeatherChangeEvent,
}

impl<'a> Event<'a> for WeatherChangeEvent<'a> {
    type Raw = abi::events::WeatherChangeEvent;

    fn wrap(raw: &'a mut abi::events::WeatherChangeEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> WeatherChangeEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::WeatherChangeEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The new weather (`worlds::weather`).
    pub fn to(&self) -> u32 {
        self.raw.to
    }

    ///  The old weather.
    pub fn from(&self) -> u32 {
        self.raw.from
    }

    ///  Since 2.17. Why, one of `weather_cause`.
    pub fn cause(&self) -> u32 {
        self.raw.cause
    }

    ///  Since 2.17. The thunder flag before and now (`weather_thunder`).
    pub fn thunder(&self) -> u32 {
        self.raw.thunder
    }
}

///  `TIME_SKIP`.
///
/// The record of [`TimeSkip`](super::super::TimeSkip).
#[derive(Debug)]
pub struct TimeSkipEvent<'a> {
    raw: &'a mut abi::events::TimeSkipEvent,
}

impl<'a> Event<'a> for TimeSkipEvent<'a> {
    type Raw = abi::events::TimeSkipEvent;

    fn wrap(raw: &'a mut abi::events::TimeSkipEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> TimeSkipEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::TimeSkipEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The ticks skipped; changeable.
    pub fn ticks(&self) -> i64 {
        self.raw.ticks
    }

    /// Changes `ticks`.
    pub fn set_ticks(&mut self, value: i64) {
        self.raw.ticks = value;
    }

    ///  Since 2.7. One of `time_skip_reason`.
    pub fn reason(&self) -> u32 {
        self.raw.reason
    }
}

///  `PORTAL_CREATE`.
///
/// The record of [`PortalCreate`](super::super::PortalCreate).
#[derive(Debug)]
pub struct PortalCreateEvent<'a> {
    raw: &'a mut abi::events::PortalCreateEvent,
}

impl<'a> Event<'a> for PortalCreateEvent<'a> {
    type Raw = abi::events::PortalCreateEvent;

    fn wrap(raw: &'a mut abi::events::PortalCreateEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> PortalCreateEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::PortalCreateEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The portal's lowest corner.
    pub fn pos(&self) -> abi::BlockPos {
        self.raw.pos
    }

    ///  The entity whose travel created it (`Uuid::NIL` when fire lit it).
    pub fn entity(&self) -> abi::Uuid {
        self.raw.entity
    }
}

///  `WORLD_LOAD` and `WORLD_UNLOAD`.
///
/// The record of [`WorldLoad`](super::super::WorldLoad), [`WorldUnload`](super::super::WorldUnload).
#[derive(Debug)]
pub struct WorldLoadEvent<'a> {
    raw: &'a mut abi::events::WorldLoadEvent,
}

impl<'a> Event<'a> for WorldLoadEvent<'a> {
    type Raw = abi::events::WorldLoadEvent;

    fn wrap(raw: &'a mut abi::events::WorldLoadEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> WorldLoadEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::WorldLoadEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  Its dimension key.
    pub fn dimension(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.dimension) }
    }

    ///  Its folder.
    pub fn folder(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.folder) }
    }

    ///  Whether its chunks are saved (unloading).
    pub fn save(&self) -> bool {
        self.raw.save != 0
    }
}

///  `WORLD_OVERLOAD`.
///
/// The record of [`WorldOverload`](super::super::WorldOverload).
#[derive(Debug)]
pub struct OverloadEvent<'a> {
    raw: &'a mut abi::events::OverloadEvent,
}

impl<'a> Event<'a> for OverloadEvent<'a> {
    type Raw = abi::events::OverloadEvent;

    fn wrap(raw: &'a mut abi::events::OverloadEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> OverloadEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::OverloadEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The new level (0: no load shed).
    pub fn level(&self) -> u32 {
        self.raw.level
    }

    ///  The old level.
    pub fn previous(&self) -> u32 {
        self.raw.previous
    }

    ///  The smoothed tick time in milliseconds.
    pub fn mspt(&self) -> f64 {
        self.raw.mspt
    }

    ///  What the level sheds.
    pub fn sheds(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.sheds) }
    }
}

///  `GENERIC_GAME_EVENT`.
///
/// The record of [`GenericGameEvent`](super::super::GenericGameEvent).
#[derive(Debug)]
pub struct GameSignalEvent<'a> {
    raw: &'a mut abi::events::GameSignalEvent,
}

impl<'a> Event<'a> for GameSignalEvent<'a> {
    type Raw = abi::events::GameSignalEvent;

    fn wrap(raw: &'a mut abi::events::GameSignalEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> GameSignalEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::GameSignalEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The game event, e.g. `minecraft:step`.
    pub fn event(&self) -> abi::Key {
        self.raw.event
    }

    ///  Where it happened.
    pub fn at(&self) -> abi::Vec3 {
        self.raw.at
    }

    ///  The entity behind it (`Uuid::NIL` for none).
    pub fn entity(&self) -> abi::Uuid {
        self.raw.entity
    }

    ///  How far it reaches in blocks; changeable (`GENERIC_GAME_EVENT`).
    pub fn radius(&self) -> i32 {
        self.raw.radius
    }

    /// Changes `radius`.
    pub fn set_radius(&mut self, value: i32) {
        self.raw.radius = value;
    }
}

///  `SPAWN_CHANGE`.
///
/// The record of [`SpawnChange`](super::super::SpawnChange).
#[derive(Debug)]
pub struct SpawnChangeEvent<'a> {
    raw: &'a mut abi::events::SpawnChangeEvent,
}

impl<'a> Event<'a> for SpawnChangeEvent<'a> {
    type Raw = abi::events::SpawnChangeEvent;

    fn wrap(raw: &'a mut abi::events::SpawnChangeEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> SpawnChangeEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::SpawnChangeEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The old spawn point.
    pub fn from(&self) -> abi::Location {
        self.raw.from
    }

    ///  The new spawn point.
    pub fn to(&self) -> abi::Location {
        self.raw.to
    }
}

///  `DIFFICULTY_CHANGE`.
///
/// The record of [`DifficultyChange`](super::super::DifficultyChange).
#[derive(Debug)]
pub struct DifficultyEvent<'a> {
    raw: &'a mut abi::events::DifficultyEvent,
}

impl<'a> Event<'a> for DifficultyEvent<'a> {
    type Raw = abi::events::DifficultyEvent;

    fn wrap(raw: &'a mut abi::events::DifficultyEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> DifficultyEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::DifficultyEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The new difficulty (0 peaceful to 3 hard).
    pub fn difficulty(&self) -> u32 {
        self.raw.difficulty
    }

    ///  The old difficulty.
    pub fn previous(&self) -> u32 {
        self.raw.previous
    }

    ///  Since 2.17. Whether a command (`difficulty`) changed it.
    pub fn by_command(&self) -> bool {
        self.raw.by_command != 0
    }

    ///  Since 2.17. The player who ran the command (`Uuid::NIL` for the console and
    ///  others).
    pub fn player(&self) -> abi::Uuid {
        self.raw.player
    }
}

///  `GAME_RULE_CHANGE`.
///
/// The record of [`GameRuleChange`](super::super::GameRuleChange).
#[derive(Debug)]
pub struct GameRuleEvent<'a> {
    raw: &'a mut abi::events::GameRuleEvent,
}

impl<'a> Event<'a> for GameRuleEvent<'a> {
    type Raw = abi::events::GameRuleEvent;

    fn wrap(raw: &'a mut abi::events::GameRuleEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> GameRuleEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::GameRuleEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The player that changed it (`Uuid::NIL` for the console and others).
    pub fn player(&self) -> abi::Uuid {
        self.raw.player
    }

    ///  The rule, e.g. `minecraft:keep_inventory`.
    pub fn rule(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.rule) }
    }

    ///  The new value as text.
    pub fn value(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.value) }
    }

    ///  Replaces the value (plain text).
    pub fn set_value(&mut self, text: &crate::Text) {
        crate::event::set_text(self.raw.value_out, text);
    }
}

///  `BORDER_SIZE_CHANGE`, `BORDER_SIZE_FINISH` and `BORDER_CENTER_CHANGE`.
///
/// The record of [`BorderSizeChange`](super::super::BorderSizeChange), [`BorderSizeFinish`](super::super::BorderSizeFinish), [`BorderCenterChange`](super::super::BorderCenterChange).
#[derive(Debug)]
pub struct BorderEvent<'a> {
    raw: &'a mut abi::events::BorderEvent,
}

impl<'a> Event<'a> for BorderEvent<'a> {
    type Raw = abi::events::BorderEvent;

    fn wrap(raw: &'a mut abi::events::BorderEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> BorderEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::BorderEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The size before.
    pub fn old_size(&self) -> f64 {
        self.raw.old_size
    }

    ///  The size after; changeable (`BORDER_SIZE_CHANGE`).
    pub fn new_size(&self) -> f64 {
        self.raw.new_size
    }

    /// Changes `new_size`.
    pub fn set_new_size(&mut self, value: f64) {
        self.raw.new_size = value;
    }

    ///  How long the change takes in ticks (0: at once); changeable
    ///  (`BORDER_SIZE_CHANGE`).
    pub fn duration(&self) -> i64 {
        self.raw.duration
    }

    /// Changes `duration`.
    pub fn set_duration(&mut self, value: i64) {
        self.raw.duration = value;
    }

    ///  The center before (X).
    pub fn old_x(&self) -> f64 {
        self.raw.old_x
    }

    ///  The center before (Z).
    pub fn old_z(&self) -> f64 {
        self.raw.old_z
    }

    ///  The center after (X); changeable (`BORDER_CENTER_CHANGE`).
    pub fn new_x(&self) -> f64 {
        self.raw.new_x
    }

    /// Changes `new_x`.
    pub fn set_new_x(&mut self, value: f64) {
        self.raw.new_x = value;
    }

    ///  The center after (Z); changeable (`BORDER_CENTER_CHANGE`).
    pub fn new_z(&self) -> f64 {
        self.raw.new_z
    }

    /// Changes `new_z`.
    pub fn set_new_z(&mut self, value: f64) {
        self.raw.new_z = value;
    }
}

///  `LIGHTNING_STRIKE`.
///
/// The record of [`LightningStrike`](super::super::LightningStrike).
#[derive(Debug)]
pub struct LightningEvent<'a> {
    raw: &'a mut abi::events::LightningEvent,
}

impl<'a> Event<'a> for LightningEvent<'a> {
    type Raw = abi::events::LightningEvent;

    fn wrap(raw: &'a mut abi::events::LightningEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> LightningEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::LightningEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The bolt (not in the world yet).
    pub fn bolt(&self) -> abi::Uuid {
        self.raw.bolt
    }

    ///  Where it strikes.
    pub fn pos(&self) -> abi::Vec3 {
        self.raw.pos
    }

    ///  Whether it is only an effect (no fire, no damage).
    pub fn visual(&self) -> bool {
        self.raw.visual != 0
    }

    ///  One of `lightning_cause`.
    pub fn cause(&self) -> u32 {
        self.raw.cause
    }
}

///  Since 2.9. `WORLD_PREGEN_START` and `WORLD_PREGEN_FINISH`.
///
/// The record of [`WorldPregenStart`](super::super::WorldPregenStart), [`WorldPregenFinish`](super::super::WorldPregenFinish).
#[derive(Debug)]
pub struct PregenEvent<'a> {
    raw: &'a mut abi::events::PregenEvent,
}

impl<'a> Event<'a> for PregenEvent<'a> {
    type Raw = abi::events::PregenEvent;

    fn wrap(raw: &'a mut abi::events::PregenEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> PregenEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::PregenEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  Chunk X of the center.
    pub fn center_x(&self) -> i32 {
        self.raw.center_x
    }

    ///  Chunk Z of the center.
    pub fn center_z(&self) -> i32 {
        self.raw.center_z
    }

    ///  Radius in chunks: the square of `2 * radius + 1` chunks on each side.
    pub fn radius(&self) -> i32 {
        self.raw.radius
    }

    ///  Chunks done (`WORLD_PREGEN_FINISH`; at the start those done before a restart).
    pub fn chunks(&self) -> u64 {
        self.raw.chunks
    }

    ///  Whether every chunk is done (`WORLD_PREGEN_FINISH`; false when cancelled).
    pub fn finished(&self) -> bool {
        self.raw.finished != 0
    }
}

///  `CHUNKS_SAVED`. Since 2.12.
///
/// The record of [`ChunksSaved`](super::super::ChunksSaved).
#[derive(Debug)]
pub struct ChunksSavedEvent<'a> {
    raw: &'a mut abi::events::ChunksSavedEvent,
}

impl<'a> Event<'a> for ChunksSavedEvent<'a> {
    type Raw = abi::events::ChunksSavedEvent;

    fn wrap(raw: &'a mut abi::events::ChunksSavedEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> ChunksSavedEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::ChunksSavedEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The chunks, each packed as `x & 0xffffffff | z << 32` (Vanilla's
    ///  `ChunkPos.toLong`). A capture (`chunks.capture`) taken in the handler reads
    ///  them at least as new as they were saved.
    pub fn chunks(&self) -> &'a [i64] {
        // SAFETY: the host's list is valid during the handler.
        unsafe { crate::event::slice(self.raw.chunks) }
    }
}

///  `RAID_TRIGGER`, `RAID_SPAWN_WAVE`, `RAID_FINISH` and `RAID_STOP`.
///
/// The record of [`RaidTrigger`](super::super::RaidTrigger), [`RaidSpawnWave`](super::super::RaidSpawnWave), [`RaidFinish`](super::super::RaidFinish), [`RaidStop`](super::super::RaidStop).
#[derive(Debug)]
pub struct RaidEvent<'a> {
    raw: &'a mut abi::events::RaidEvent,
}

impl<'a> Event<'a> for RaidEvent<'a> {
    type Raw = abi::events::RaidEvent;

    fn wrap(raw: &'a mut abi::events::RaidEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> RaidEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::RaidEvent {
        self.raw
    }

    ///  The world.
    pub fn world(&self) -> abi::WorldHandle {
        self.raw.world
    }

    ///  The raid's id.
    pub fn raid(&self) -> i32 {
        self.raw.raid
    }

    ///  Its center.
    pub fn center(&self) -> abi::BlockPos {
        self.raw.center
    }

    ///  The player that triggered it (`RAID_TRIGGER`).
    pub fn player(&self) -> abi::Uuid {
        self.raw.player
    }

    ///  The wave's leader (`RAID_SPAWN_WAVE`; `Uuid::NIL` for none).
    pub fn leader(&self) -> abi::Uuid {
        self.raw.leader
    }

    ///  The wave's raiders (`RAID_SPAWN_WAVE`) or the heroes (`RAID_FINISH`).
    pub fn entities(&self) -> &'a [abi::Uuid] {
        // SAFETY: the host's list is valid during the handler.
        unsafe { crate::event::slice(self.raw.entities) }
    }

    ///  One of `raid_stop_reason` (`RAID_STOP`).
    pub fn reason(&self) -> u32 {
        self.raw.reason
    }
}

///  `BEDROCK_FORM_RESPONSE`.
///
/// The record of [`BedrockFormResponse`](super::super::BedrockFormResponse).
#[derive(Debug)]
pub struct FormResponseEvent<'a> {
    raw: &'a mut abi::events::FormResponseEvent,
}

impl<'a> Event<'a> for FormResponseEvent<'a> {
    type Raw = abi::events::FormResponseEvent;

    fn wrap(raw: &'a mut abi::events::FormResponseEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> FormResponseEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::FormResponseEvent {
        self.raw
    }

    ///  The player (its Java UUID).
    pub fn player(&self) -> abi::Uuid {
        self.raw.player
    }

    ///  The form's id from `bedrock.send_form`.
    pub fn form(&self) -> u32 {
        self.raw.form
    }

    ///  Whether the player closed the form without an answer (`data` is empty).
    pub fn closed(&self) -> bool {
        self.raw.closed != 0
    }

    ///  The client's answer as JSON text, as the Bedrock form protocol defines it.
    pub fn data(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.data) }
    }
}

///  Since 2.9. `SERVER_MAINTENANCE`.
///
/// The record of [`ServerMaintenance`](super::super::ServerMaintenance).
#[derive(Debug)]
pub struct MaintenanceEvent<'a> {
    raw: &'a mut abi::events::MaintenanceEvent,
}

impl<'a> Event<'a> for MaintenanceEvent<'a> {
    type Raw = abi::events::MaintenanceEvent;

    fn wrap(raw: &'a mut abi::events::MaintenanceEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> MaintenanceEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::MaintenanceEvent {
        self.raw
    }

    ///  Whether maintenance mode turns on (off: false).
    pub fn on(&self) -> bool {
        self.raw.on != 0
    }

    ///  The reason (plain text; empty for none).
    pub fn reason(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.reason) }
    }
}

///  Since 2.9. `SERVER_RESTART_SCHEDULE` and `SERVER_RESTART_CANCEL`.
///
/// The record of [`ServerRestartSchedule`](super::super::ServerRestartSchedule), [`ServerRestartCancel`](super::super::ServerRestartCancel).
#[derive(Debug)]
pub struct RestartEvent<'a> {
    raw: &'a mut abi::events::RestartEvent,
}

impl<'a> Event<'a> for RestartEvent<'a> {
    type Raw = abi::events::RestartEvent;

    fn wrap(raw: &'a mut abi::events::RestartEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> RestartEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::RestartEvent {
        self.raw
    }

    ///  Seconds until the restart (`SERVER_RESTART_CANCEL`: those that were left).
    pub fn seconds(&self) -> u32 {
        self.raw.seconds
    }

    ///  The reason (plain text; empty for none).
    pub fn reason(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.reason) }
    }
}

///  Since 2.9. `SERVER_BACKUP_START` and `SERVER_BACKUP_FINISH`.
///
/// The record of [`ServerBackupStart`](super::super::ServerBackupStart), [`ServerBackupFinish`](super::super::ServerBackupFinish).
#[derive(Debug)]
pub struct BackupEvent<'a> {
    raw: &'a mut abi::events::BackupEvent,
}

impl<'a> Event<'a> for BackupEvent<'a> {
    type Raw = abi::events::BackupEvent;

    fn wrap(raw: &'a mut abi::events::BackupEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> BackupEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::BackupEvent {
        self.raw
    }

    ///  The archive (`SERVER_BACKUP_FINISH`); empty until then and when it failed.
    pub fn path(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.path) }
    }

    ///  Whether the archive was written (`SERVER_BACKUP_FINISH`).
    pub fn ok(&self) -> bool {
        self.raw.ok != 0
    }
}

///  Since 2.9. `PLAYER_VANISH`.
///
/// The record of [`PlayerVanish`](super::super::PlayerVanish).
#[derive(Debug)]
pub struct VanishEvent<'a> {
    raw: &'a mut abi::events::VanishEvent,
}

impl<'a> Event<'a> for VanishEvent<'a> {
    type Raw = abi::events::VanishEvent;

    fn wrap(raw: &'a mut abi::events::VanishEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> VanishEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::VanishEvent {
        self.raw
    }

    ///  The player.
    pub fn player(&self) -> abi::Uuid {
        self.raw.player
    }

    ///  Whether it vanishes (false: it is shown again).
    pub fn vanished(&self) -> bool {
        self.raw.vanished != 0
    }
}

///  An event of a kind from `kind_of`, fired by a plugin with `fire`.
///
/// The record of plugin events ([`Custom`](super::super::Custom)).
#[derive(Debug)]
pub struct CustomEvent<'a> {
    raw: &'a mut abi::events::CustomEvent,
}

impl<'a> Event<'a> for CustomEvent<'a> {
    type Raw = abi::events::CustomEvent;

    fn wrap(raw: &'a mut abi::events::CustomEvent) -> Self {
        Self { raw }
    }

    fn header(&self) -> &abi::EventHeader {
        &self.raw.header
    }

    fn header_mut(&mut self) -> &mut abi::EventHeader {
        &mut self.raw.header
    }
}

impl<'a> CustomEvent<'a> {
    /// The record as the ABI passes it.
    pub fn raw(&self) -> &abi::events::CustomEvent {
        self.raw
    }

    ///  The name the kind was registered with.
    pub fn name(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.name) }
    }

    ///  The id of the plugin that fired it.
    pub fn source(&self) -> &'a str {
        // SAFETY: the host's strings are valid during the handler.
        unsafe { crate::text::str(self.raw.source) }
    }

    ///  The payload, in a format the plugins agree on.
    pub fn data(&self) -> &'a [u8] {
        let b = self.raw.data;
        if b.len == 0 || b.ptr.is_null() {
            return &[];
        }
        // SAFETY: the host's bytes are valid during the handler.
        unsafe { std::slice::from_raw_parts(b.ptr, b.len) }
    }
}
