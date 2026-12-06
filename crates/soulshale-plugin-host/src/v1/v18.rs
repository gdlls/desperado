//! The host functions added with ABI 1.8: extra worlds (create, load, unload, list) and moving
//! players between worlds from any thread.

use soulshale_abi::{self as abi, Status, status};

use super::worlds::{handle, on_server, v1_status, v1_write};
use super::{arg, guard, with, write, write_str};
use crate::WorldCreator;
use crate::v2;

macro_rules! server {
    ($inner:expr) => {
        match $inner.server() {
            Some(server) => server,
            None => return status::WRONG_PHASE,
        }
    };
}

/// The world a [`abi::WorldCreate`] describes; `None` when it is invalid.
pub(crate) fn creator<'a>(spec: *const abi::WorldCreate) -> Option<WorldCreator<'a>> {
    // SAFETY: the plugin passes a valid record or null, valid for the call.
    let spec = unsafe { spec.as_ref() }?;
    if (spec.size as usize) < size_of::<abi::WorldCreate>()
        || spec.environment > abi::environment::THE_END
    {
        return None;
    }
    let (Ok(name), Ok(generator)) = (arg(spec.name), arg(spec.generator)) else {
        return None;
    };
    Some(WorldCreator {
        name,
        environment: spec.environment,
        generator,
        seed: (spec.flags & abi::world_create_flag::SEED != 0).then_some(spec.seed),
        structures: spec.flags & abi::world_create_flag::NO_STRUCTURES == 0,
        dimension_type: "",
        spawn: None,
    })
}

pub(crate) unsafe extern "C" fn world_create(
    id: abi::PluginId,
    spec: *const abi::WorldCreate,
    out: *mut u32,
) -> Status {
    on_server(id, |server, caller| {
        if creator(spec).is_none() {
            return status::INVALID_ARGUMENT;
        }
        // SAFETY: checked by `creator`.
        let spec = unsafe { &*spec };
        // ABI 1 creates the world unless its folder holds one: it has no `EXISTING`.
        let spec = abi::v2::worlds::WorldCreate {
            size: v2::table_size::<abi::v2::worlds::WorldCreate>(),
            name: spec.name,
            environment: spec.environment,
            generator: spec.generator,
            seed: spec.seed,
            flags: spec.flags & !abi::world_create_flag::EXISTING,
            dimension_type: abi::Str::new(""),
            spawn: abi::Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            spawn_yaw: 0.0,
        };
        let created = v2::WorldsGlobal::create(server, caller, &spec).map(|h| h.index);
        v1_write(out, created)
    })
}

/// ABI 1.17: `world_create` / `world_load` that opens the world at once in a context of the
/// global owner.
pub(crate) unsafe extern "C" fn world_open(
    raw: *mut abi::Context,
    spec: *const abi::WorldCreate,
    out: *mut u32,
) -> Status {
    guard(|| {
        if creator(spec).is_none() {
            return status::INVALID_ARGUMENT;
        }
        // SAFETY: checked by `creator`.
        let spec = unsafe { &*spec };
        let spec = abi::v2::worlds::WorldCreate {
            size: v2::table_size::<abi::v2::worlds::WorldCreate>(),
            name: spec.name,
            environment: spec.environment,
            generator: spec.generator,
            seed: spec.seed,
            flags: spec.flags,
            dimension_type: abi::Str::new(""),
            spawn: abi::Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            spawn_yaw: 0.0,
        };
        let mut opened = 0;
        let result = v2::host_ctx(raw, |call, ctx| {
            opened = <v2::HostCall<'_> as v2::worlds::WorldsHost>::open(call, ctx, &spec)?.index;
            Ok(())
        });
        match result {
            Ok(()) => write(out, opened),
            Err(e) if e.code == status::WRONG_PHASE => status::INVALID_ARGUMENT,
            Err(e) => e.code,
        }
    })
}

pub(crate) unsafe extern "C" fn world_load(
    id: abi::PluginId,
    name: abi::Str,
    out: *mut u32,
) -> Status {
    on_server(id, |server, caller| {
        if arg(name).is_err() {
            return status::INVALID_ARGUMENT;
        }
        let spec = abi::v2::worlds::WorldCreate {
            size: v2::table_size::<abi::v2::worlds::WorldCreate>(),
            name,
            environment: abi::environment::NORMAL,
            generator: abi::Str::new(""),
            seed: 0,
            flags: abi::world_create_flag::EXISTING,
            dimension_type: abi::Str::new(""),
            spawn: abi::Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            spawn_yaw: 0.0,
        };
        let loaded = v2::WorldsGlobal::create(server, caller, &spec).map(|h| h.index);
        v1_write(out, loaded)
    })
}

pub(crate) unsafe extern "C" fn world_unload(id: abi::PluginId, world: u32, save: u32) -> Status {
    on_server(id, |server, caller| {
        let Some(world) = handle(server, *caller, world) else {
            return status::NOT_FOUND;
        };
        match v2::WorldsGlobal::unload(server, caller, world, save != 0) {
            Ok(()) => status::OK,
            // ABI 1 answered `WRONG_OWNER` for the default world's dimensions.
            Err(e) if e.code == abi::v2::status::DENIED => status::WRONG_OWNER,
            Err(e) => v1_status(&e),
        }
    })
}

pub(crate) unsafe extern "C" fn world_count(id: abi::PluginId, out: *mut u32) -> Status {
    on_server(id, |server, caller| {
        let mut count = 0_u32;
        let listed = v2::WorldsGlobal::list(server, caller, &mut |_| count += 1);
        v1_write(out, listed.map(|()| count))
    })
}

pub(crate) unsafe extern "C" fn world_info(
    id: abi::PluginId,
    world: u32,
    out: *mut abi::WorldDetails,
    folder: *mut abi::StrBuf,
) -> Status {
    on_server(id, |server, caller| {
        let Some(world) = handle(server, *caller, world) else {
            return status::NOT_FOUND;
        };
        let mut found = None;
        let info = v2::WorldsGlobal::info(server, caller, world, &mut |info| {
            let details = abi::WorldDetails {
                size: abi::size_of::<abi::WorldDetails>(),
                environment: info.environment,
                flags: info.flags,
                seed: info.seed,
            };
            // SAFETY: the server's strings are valid for the call.
            found = Some((details, unsafe { super::str(info.folder) }.to_owned()));
        });
        if let Err(e) = info {
            return v1_status(&e);
        }
        let Some((details, name)) = found else {
            return status::NOT_FOUND;
        };
        let written = write(out, details);
        if written != status::OK || folder.is_null() {
            return written;
        }
        write_str(folder, &name)
    })
}

pub(crate) unsafe extern "C" fn player_move(
    id: abi::PluginId,
    player: abi::Uuid,
    to: *const abi::Location,
) -> Status {
    with(id, |inner, plugin| {
        // SAFETY: the plugin passes a valid record or null.
        let Some(to) = (unsafe { to.as_ref() }) else {
            return status::INVALID_ARGUMENT;
        };
        let server = server!(inner).api();
        let to = abi::v2::Location {
            world: v2::world_handle(server, to.world),
            pos: to.pos,
            yaw: to.yaw,
            pitch: to.pitch,
        };
        let caller = crate::v2::Caller::new(plugin);
        crate::v2::PlayersGlobal::move_to(server, &caller, player, &to)
            .err()
            .map_or(status::OK, |e| e.code)
    })
}
