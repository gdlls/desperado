//! `soulshale.events`: the host side of [`soulshale_abi::v2::events`].

use std::sync::atomic::Ordering;

use soulshale_abi::v2::events::{Events, SubscribeSpec, event};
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

soulshale_abi::soulshale_events!(crate::v2::generate::host_interface {
    global EventsGlobal, read EventsRead, write EventsWrite, host EventsHost;
});

mod client;
pub(crate) mod convert;
pub(crate) mod game;
mod gameplay;
mod inventory_v2;
mod only_v2;
pub(crate) mod systems;
mod text;

/// The longest plugin event name in bytes.
const MAX_NAME: usize = 256;

impl EventsHost for crate::v2::HostCall<'_> {
    fn subscribe(&self, spec: &SubscribeSpec) -> crate::v2::Result<u64> {
        // Since 2.14 also after `load`: the subscriptions are a snapshot replaced under the
        // bus's writer lock, so a dispatch takes no lock either way.
        let late = !self.inner.may_register(self.plugin);
        if late && (!self.inner.is_running() || !self.plugin.enabled.load(Ordering::Acquire)) {
            return Err(crate::v2::Error::new(
                soulshale_abi::v2::status::WRONG_PHASE,
                "handlers are added in load or while the plugin is enabled",
            ));
        }
        if (spec.size as usize) < size_of::<SubscribeSpec>() {
            return Err(crate::v2::Error::invalid("the spec is too small"));
        }
        self.inner.events.add_v2(self.plugin, spec)
    }

    fn unsubscribe(&self, handler: u64) -> crate::v2::Result<()> {
        if self.inner.events.remove_id(self.plugin.local, handler) {
            Ok(())
        } else {
            Err(crate::v2::Error::not_found(
                "no handler of this plugin with that handle",
            ))
        }
    }

    fn kind_of(&self, name: &str) -> crate::v2::Result<u32> {
        if name.is_empty() || name.len() > MAX_NAME {
            return Err(crate::v2::Error::invalid(
                "an event name has 1 to 256 bytes",
            ));
        }
        self.inner.events.custom_kind_v2(name).ok_or_else(|| {
            crate::v2::Error::new(soulshale_abi::v2::status::LIMIT, "too many plugin events")
        })
    }

    fn fire(&self, ctx: Ctx, kind: u32, data: &[u8]) -> crate::v2::Result<bool> {
        let index = kind
            .checked_sub(event::FIRST_CUSTOM)
            .and_then(|i| usize::try_from(i).ok())
            .ok_or_else(|| crate::v2::Error::invalid("not a plugin event kind (events.kind_of)"))?;
        // SAFETY: checked against the contexts of this thread's running callbacks.
        let mut held = (!ctx.is_null())
            .then(|| unsafe { crate::context::ctx(ctx) })
            .map(|held| held.ok_or_else(crate::v2::Error::wrong_phase))
            .transpose()?;
        let world = held
            .as_mut()
            .and_then(|c| crate::context::reborrow(&mut c.world));
        let source = (self.plugin.local, self.plugin.id());
        self.inner
            .fire_custom(index, source, data, world, false)
            .map_err(crate::v2::Error::from)
    }
}
