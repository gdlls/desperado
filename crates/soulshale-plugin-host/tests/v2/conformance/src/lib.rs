//! Calls every function of every interface of ABI 2 with empty arguments (null records, empty
//! strings, nil UUIDs) through the C ABI: in `load` with the plugin's id and in `enable` with
//! the global owner's context. Every call must answer a known status and none may crash the
//! host; the calls are generated from the definition, so a function the host lacks fails to
//! build. The results go to the file named by `SOULSHALE_CONFORMANCE_OUT`, one
//! `<phase> <interface>.<function> <status>` per line.

#![allow(
    clippy::wildcard_imports,
    clippy::too_many_lines,
    reason = "a generated call of every function of every interface"
)]

use std::ffi::c_void;
use std::fmt::Write as _;
use std::sync::{Mutex, OnceLock, PoisonError};

use soulshale_abi::v2::*;

/// An argument of a test call: nothing, empty or null.
trait Dummy {
    fn dummy() -> Self;
}

macro_rules! zero {
    ($($t:ty),*) => { $( impl Dummy for $t { fn dummy() -> Self { Default::default() } } )* };
}

zero!(u8, u16, u32, u64, i32, i64, f32, f64);

impl<T> Dummy for *const T {
    fn dummy() -> Self {
        std::ptr::null()
    }
}

impl<T> Dummy for *mut T {
    fn dummy() -> Self {
        std::ptr::null_mut()
    }
}

impl<T> Dummy for Items<T> {
    fn dummy() -> Self {
        Items::EMPTY
    }
}

impl<T> Dummy for ItemsMut<T> {
    fn dummy() -> Self {
        ItemsMut {
            ptr: std::ptr::NonNull::dangling().as_ptr(),
            len: 0,
        }
    }
}

impl Dummy for Str {
    fn dummy() -> Self {
        Str::new("")
    }
}

impl Dummy for Bytes {
    fn dummy() -> Self {
        Bytes::new(&[])
    }
}

impl Dummy for Text {
    fn dummy() -> Self {
        Text::plain("")
    }
}

impl Dummy for Uuid {
    fn dummy() -> Self {
        Uuid::NIL
    }
}

impl Dummy for WorldHandle {
    fn dummy() -> Self {
        WorldHandle::NONE
    }
}

impl Dummy for BlockPos {
    fn dummy() -> Self {
        BlockPos { x: 0, y: 0, z: 0 }
    }
}

impl Dummy for Vec3 {
    fn dummy() -> Self {
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

impl Dummy for BlockBox {
    fn dummy() -> Self {
        BlockBox {
            min: BlockPos::dummy(),
            max: BlockPos::dummy(),
        }
    }
}

impl Dummy for Aabb {
    fn dummy() -> Self {
        // SAFETY: an all-zero box of six floats is valid.
        unsafe { std::mem::zeroed() }
    }
}

unsafe extern "C" fn no_permission(_: *mut c_void, _: Uuid, _: Str, _: *mut u32) -> Status {
    status::OK
}

impl Dummy for soulshale_abi::v2::slots::PermissionFn {
    fn dummy() -> Self {
        no_permission
    }
}

/// The first argument of a call: the plugin or the context.
macro_rules! first {
    (plugin, $plugin:expr, $ctx:expr) => {
        $plugin
    };
    (ctx, $plugin:expr, $ctx:expr) => {
        $ctx
    };
}

/// Calls every function of an interface; `out` collects `(name, status)`.
macro_rules! call_all {
    (
        $root:expr, $plugin:expr, $ctx:expr, $out:expr;
        interface $table:ident {
            $(
                $(#[doc = $fdoc:literal])*
                fn $f:ident ( $first:ident : $fty:ident $(, $p:ident : $pt:ident $(< $pa:ident >)? )* )
                    $( -> $rty:ident $(< $rarg:ident >)? )?
                    [ $($owner:tt)* ];
            )*
        }
    ) => {{
        let mut minor = 0u16;
        // SAFETY: the host's root table; the name is valid for the call.
        let table = unsafe {
            ($root.interface)($plugin, Str::new($table::NAME), $table::MAJOR, $table::MINOR, &raw mut minor)
        };
        // SAFETY: a table of this name and version.
        match unsafe { table.cast::<$table>().as_ref() } {
            None => $out.push((concat!(stringify!($table), " (missing)"), -1)),
            Some(t) => {
                $(
                    // SAFETY: every argument is empty, null or a valid dummy.
                    let status = unsafe {
                        (t.$f)(
                            first!($first, $plugin, $ctx),
                            $( <$pt $(< $pa >)? as Dummy>::dummy(), )*
                            $( <OutParam<$rty $(< $rarg >)?> as Dummy>::dummy(), )?
                        )
                    };
                    $out.push((concat!(stringify!($table), ".", stringify!($f)), status));
                )*
            }
        }
    }};
}

mod lifecycle {
    use super::*;
    use soulshale_abi::v2::lifecycle::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_lifecycle!(call_all { root, plugin, ctx, out; });
    }
}

mod data {
    use super::*;
    use soulshale_abi::v2::data::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_data!(call_all { root, plugin, ctx, out; });
    }
}

mod events {
    use super::*;
    use soulshale_abi::v2::events::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_events!(call_all { root, plugin, ctx, out; });
    }
}

mod commands {
    use super::*;
    use soulshale_abi::v2::commands::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_commands!(call_all { root, plugin, ctx, out; });
    }
}

mod players {
    use super::*;
    use soulshale_abi::v2::players::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_players!(call_all { root, plugin, ctx, out; });
    }
}

mod scoreboard {
    use super::*;
    use soulshale_abi::v2::scoreboard::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_scoreboard!(call_all { root, plugin, ctx, out; });
    }
}

mod bossbars {
    use super::*;
    use soulshale_abi::v2::bossbars::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_bossbars!(call_all { root, plugin, ctx, out; });
    }
}

mod recipes {
    use super::*;
    use soulshale_abi::v2::recipes::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_recipes!(call_all { root, plugin, ctx, out; });
    }
}

mod advancements {
    use super::*;
    use soulshale_abi::v2::advancements::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_advancements!(call_all { root, plugin, ctx, out; });
    }
}

mod server {
    use super::*;
    use soulshale_abi::v2::server::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_server!(call_all { root, plugin, ctx, out; });
    }
}

mod entities {
    use super::*;
    use soulshale_abi::v2::entities::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_entities!(call_all { root, plugin, ctx, out; });
    }
}

mod ai {
    use super::*;
    use soulshale_abi::v2::ai::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_ai!(call_all { root, plugin, ctx, out; });
    }
}

mod worlds {
    use super::*;
    use soulshale_abi::v2::worlds::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_worlds!(call_all { root, plugin, ctx, out; });
    }
}

mod blocks {
    use super::*;
    use soulshale_abi::v2::blocks::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_blocks!(call_all { root, plugin, ctx, out; });
    }
}

mod chunks {
    use super::*;
    use soulshale_abi::v2::chunks::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_chunks!(call_all { root, plugin, ctx, out; });
    }
}

mod items {
    use super::*;
    use soulshale_abi::v2::items::Items;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_items!(call_all { root, plugin, ctx, out; });
    }
}

mod inventories {
    use super::*;
    use soulshale_abi::v2::inventories::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_inventories!(call_all { root, plugin, ctx, out; });
    }
}

mod scheduler {
    use super::*;
    use soulshale_abi::v2::scheduler::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_scheduler!(call_all { root, plugin, ctx, out; });
    }
}

mod network {
    use super::*;
    use soulshale_abi::v2::network::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_network!(call_all { root, plugin, ctx, out; });
    }
}

mod slots {
    use super::*;
    use soulshale_abi::v2::slots::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_slots!(call_all { root, plugin, ctx, out; });
    }
}

mod hosting {
    use super::*;
    use soulshale_abi::v2::hosting::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_hosting!(call_all { root, plugin, ctx, out; });
    }
}

mod bedrock {
    use super::*;
    use soulshale_abi::v2::bedrock::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_bedrock!(call_all { root, plugin, ctx, out; });
    }
}

mod loot {
    use super::*;
    use soulshale_abi::v2::loot::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_loot!(call_all { root, plugin, ctx, out; });
    }
}

mod raids {
    use super::*;
    use soulshale_abi::v2::raids::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_raids!(call_all { root, plugin, ctx, out; });
    }
}

mod maps {
    use super::*;
    use soulshale_abi::v2::maps::*;

    #[allow(unused_variables, reason = "interfaces without context functions")]
    pub(super) fn call(
        root: &HostRoot,
        plugin: PluginId,
        ctx: Ctx,
        out: &mut Vec<(&'static str, Status)>,
    ) {
        soulshale_abi::soulshale_maps!(call_all { root, plugin, ctx, out; });
    }
}

static ROOT: OnceLock<(&'static HostRoot, PluginId)> = OnceLock::new();
static RESULTS: Mutex<String> = Mutex::new(String::new());

fn run(phase: &str, ctx: Ctx) {
    let Some(&(root, plugin)) = ROOT.get() else {
        return;
    };
    let mut out: Vec<(&str, Status)> = Vec::new();
    lifecycle::call(root, plugin, ctx, &mut out);
    data::call(root, plugin, ctx, &mut out);
    events::call(root, plugin, ctx, &mut out);
    commands::call(root, plugin, ctx, &mut out);
    players::call(root, plugin, ctx, &mut out);
    scoreboard::call(root, plugin, ctx, &mut out);
    bossbars::call(root, plugin, ctx, &mut out);
    server::call(root, plugin, ctx, &mut out);
    entities::call(root, plugin, ctx, &mut out);
    ai::call(root, plugin, ctx, &mut out);
    worlds::call(root, plugin, ctx, &mut out);
    blocks::call(root, plugin, ctx, &mut out);
    chunks::call(root, plugin, ctx, &mut out);
    items::call(root, plugin, ctx, &mut out);
    inventories::call(root, plugin, ctx, &mut out);
    recipes::call(root, plugin, ctx, &mut out);
    advancements::call(root, plugin, ctx, &mut out);
    scheduler::call(root, plugin, ctx, &mut out);
    network::call(root, plugin, ctx, &mut out);
    slots::call(root, plugin, ctx, &mut out);
    hosting::call(root, plugin, ctx, &mut out);
    bedrock::call(root, plugin, ctx, &mut out);
    loot::call(root, plugin, ctx, &mut out);
    raids::call(root, plugin, ctx, &mut out);
    maps::call(root, plugin, ctx, &mut out);
    let mut results = RESULTS.lock().unwrap_or_else(PoisonError::into_inner);
    for (name, status) in out {
        let _ = writeln!(results, "{phase} {name} {status}");
    }
    if let Some(path) = std::env::var_os("SOULSHALE_CONFORMANCE_OUT") {
        let _ = std::fs::write(path, results.as_bytes());
    }
}

unsafe extern "C" fn load(root: *const HostRoot, plugin: PluginId) -> Status {
    // SAFETY: the host's root table lives as long as the process.
    let Some(root) = (unsafe { root.as_ref() }) else {
        return status::INVALID_ARGUMENT;
    };
    let _ = ROOT.set((root, plugin));
    run("load", std::ptr::null_mut());
    status::OK
}

unsafe extern "C" fn enable(ctx: Ctx) -> Status {
    run("enable", ctx);
    // Events 2.14: a handler added after `load`, from another thread, gets the next events.
    let late = std::thread::spawn(subscribe_late).join();
    record("late events.subscribe", late.unwrap_or(status::ERROR));
    status::OK
}

/// Appends a result line and writes the results again.
fn record(name: &str, status: Status) {
    let mut results = RESULTS.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = writeln!(results, "{name} {status}");
    if let Some(path) = std::env::var_os("SOULSHALE_CONFORMANCE_OUT") {
        let _ = std::fs::write(path, results.as_bytes());
    }
}

/// Subscribes [`late_chat`] to chat messages.
fn subscribe_late() -> Status {
    use soulshale_abi::v2::events::{Events, SubscribeSpec, event};
    let Some(&(root, plugin)) = ROOT.get() else {
        return status::ERROR;
    };
    let mut minor = 0u16;
    // SAFETY: the host's root table; the name is valid for the call.
    let table = unsafe {
        (root.interface)(
            plugin,
            Str::new(Events::NAME),
            Events::MAJOR,
            14,
            &raw mut minor,
        )
    };
    // SAFETY: a table of this name and version.
    let Some(events) = (unsafe { table.cast::<Events>().as_ref() }) else {
        return status::UNSUPPORTED;
    };
    let spec = SubscribeSpec {
        size: soulshale_abi::size_of::<SubscribeSpec>(),
        kind: event::PLAYER_CHAT,
        priority: priority::NORMAL,
        flags: 0,
        run: late_chat,
        drop: None,
        user: std::ptr::null_mut(),
    };
    let mut handle = 0u64;
    // SAFETY: the spec and the out value live for the call.
    unsafe { (events.subscribe)(plugin, &raw const spec, &raw mut handle) }
}

unsafe extern "C" fn late_chat(_: *mut c_void, _: Ctx, _: *mut EventHeader) -> Status {
    record("late events.handler", status::OK);
    status::OK
}

unsafe extern "C" fn disable(_ctx: Ctx) -> Status {
    status::OK
}

/// Sync wrapper of the static plugin info.
struct Info(PluginInfo);

// SAFETY: the info only points to static data and functions.
unsafe impl Sync for Info {}
// SAFETY: as above.
unsafe impl Send for Info {}

static INFO: OnceLock<Info> = OnceLock::new();

/// The plugin's entry point.
#[unsafe(no_mangle)]
pub extern "C" fn soulshale_plugin_abi() -> *const PluginInfo {
    &raw const INFO
        .get_or_init(|| {
            Info(PluginInfo {
                size: soulshale_abi::size_of::<PluginInfo>(),
                abi_major: ABI_MAJOR,
                abi_minor: ABI_MINOR,
                panic_strategy: panic_strategy::UNWIND,
                data_version: 0,
                sdk_version: Str::new("conformance"),
                target: Str::new(env!("SOULSHALE_PLUGIN_TARGET")),
                flags: 0,
                load,
                enable,
                disable,
                save_state: None,
                restore_state: None,
            })
        })
        .0
}
