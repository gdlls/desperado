//! `soulshale.worlds`: the host side of [`soulshale_abi::v2::worlds`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "the generated code names the types of the definition"
)]
use soulshale_abi::v2::worlds::*;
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

soulshale_abi::soulshale_worlds!(crate::v2::generate::host_interface {
    global WorldsGlobal, read WorldsRead, write WorldsWrite, host WorldsHost;
});

use crate::context::CallCtx;
use crate::v2::{Error, HostCall, Result, world_handle};

impl WorldsHost for HostCall<'_> {
    fn open(&self, ctx: &mut CallCtx<'_, '_>, spec: &WorldCreate) -> Result<WorldHandle> {
        let v1 = soulshale_abi::WorldCreate {
            size: soulshale_abi::size_of::<soulshale_abi::WorldCreate>(),
            name: spec.name,
            environment: spec.environment,
            generator: spec.generator,
            seed: spec.seed,
            flags: spec.flags,
        };
        let mut creator = crate::v1::v18::creator(&raw const v1)
            .filter(|_| spec.size as usize >= std::mem::offset_of!(WorldCreate, dimension_type))
            .ok_or_else(|| Error::invalid("invalid world spec"))?;
        if spec.size as usize >= std::mem::offset_of!(WorldCreate, spawn) {
            // SAFETY: the plugin's string is valid for the call.
            creator.dimension_type = unsafe { crate::v2::record_str(spec.dimension_type) }?;
        }
        if spec.size as usize >= size_of::<WorldCreate>()
            && spec.flags & world_create_flag::SPAWN != 0
        {
            creator.spawn = Some(([spec.spawn.x, spec.spawn.y, spec.spawn.z], spec.spawn_yaw));
        }
        let create = spec.flags & world_create_flag::EXISTING == 0;
        let server = self.inner.server().ok_or_else(Error::wrong_phase)?;
        if let Some(worlds) = ctx.worlds.as_deref_mut() {
            return worlds
                .open_world(&creator, create)
                .map(|index| world_handle(server.api(), index))
                .map_err(Error::from);
        }
        // Without the worlds lent: created or loaded by the server in its next phase.
        <dyn crate::v2::Server as WorldsGlobal>::create(
            server.api(),
            &crate::v2::Caller::new(self.plugin),
            spec,
        )
    }
}
