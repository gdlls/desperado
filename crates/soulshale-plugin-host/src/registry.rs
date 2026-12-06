//! Plugins' changes of data-driven registry entries while the server loads its data packs
//! (`soulshale.data` 2.7 `modify_registry`, Paper's `RegistryEntryAddEvent`). They are
//! registered in `load`, run once per start and are freed when their plugin is unloaded.

use std::ffi::c_void;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use soulshale_abi::v2::{self as abi, status};
use soulshale_data::dynamic_registries::{DIMENSION, WORLD};

use crate::{Inner, Plugin, PluginHost};

/// One change a plugin registered.
pub(crate) struct Modifier {
    plugin: Weak<Plugin>,
    local: u32,
    registry: String,
    /// The one entry it changes; empty for all.
    entry: String,
    run: abi::data::RegistryEntryFn,
    drop: Option<abi::DropFn>,
    user: *mut c_void,
}

impl Drop for Modifier {
    fn drop(&mut self) {
        let (Some(drop), Some(plugin)) = (self.drop, self.plugin.upgrade()) else {
            return;
        };
        let user = self.user;
        plugin.call_always("dropping a registry change's data", || {
            // SAFETY: the plugin's drop function takes its own data, once.
            unsafe { drop(user) };
            status::OK
        });
    }
}

/// The registered changes, in plugin load order.
#[derive(Default)]
pub(crate) struct Modifiers {
    list: Mutex<Vec<Modifier>>,
}

// SAFETY: `user` is the plugin's data, which it declares usable from the starting thread (the
// only one that calls `run`) and its unloading.
unsafe impl Send for Modifiers {}
// SAFETY: as above; the list is behind a mutex.
unsafe impl Sync for Modifiers {}

impl Modifiers {
    pub(crate) fn add(
        &self,
        plugin: &Arc<Plugin>,
        spec: &abi::data::RegistryModifierSpec,
    ) -> crate::v2::Result<()> {
        if (spec.size as usize) < size_of::<abi::data::RegistryModifierSpec>() {
            return Err(crate::v2::Error::invalid("the spec is too small"));
        }
        // SAFETY: the plugin's strings are valid for the call.
        let (registry, entry) = unsafe {
            (
                crate::context::str_checked(spec.registry),
                crate::context::str_checked(spec.entry),
            )
        };
        let (Some(registry), Some(entry)) = (registry, entry) else {
            return Err(crate::v2::Error::invalid("registry or entry is not UTF-8"));
        };
        if !WORLD.iter().chain(DIMENSION.iter()).any(|r| *r == registry) {
            return Err(crate::v2::Error::not_found(format!(
                "{registry} is not a data-driven registry"
            )));
        }
        let modifier = Modifier {
            plugin: Arc::downgrade(plugin),
            local: plugin.local,
            registry: registry.to_owned(),
            entry: entry.to_owned(),
            run: spec.run,
            drop: spec.drop,
            user: spec.user,
        };
        let mut list = self.list.lock().unwrap_or_else(PoisonError::into_inner);
        // Plugins in load order; a plugin's own in registration order.
        let at = list
            .iter()
            .position(|m| m.local > modifier.local)
            .unwrap_or(list.len());
        list.insert(at, modifier);
        Ok(())
    }

    /// Removes (and frees) a plugin's changes.
    pub(crate) fn remove_plugin(&self, local: u32) {
        let removed: Vec<Modifier> = {
            let mut list = self.list.lock().unwrap_or_else(PoisonError::into_inner);
            let (gone, kept) = std::mem::take(&mut *list)
                .into_iter()
                .partition(|m| m.local == local);
            *list = kept;
            gone
        };
        drop(removed);
    }

    fn wants(&self, registry: &str) -> bool {
        self.list
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|m| m.registry == registry)
    }

    fn any(&self) -> bool {
        !self
            .list
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty()
    }

    fn modify(&self, registry: &str, id: &str, json: &str) -> Option<String> {
        let list = self.list.lock().unwrap_or_else(PoisonError::into_inner);
        let mut current: Option<String> = None;
        for m in list
            .iter()
            .filter(|m| m.registry == registry && (m.entry.is_empty() || m.entry == id))
        {
            let Some(plugin) = m.plugin.upgrade() else {
                continue;
            };
            let mut out = Replacement(None);
            let record = abi::TextOut {
                size: soulshale_abi::size_of::<abi::TextOut>(),
                state: std::ptr::from_mut(&mut out).cast(),
                set: set_replacement,
            };
            let seen = current.as_deref().unwrap_or(json);
            let (run, user) = (m.run, m.user);
            let code = plugin.call_always("changing a registry entry", || {
                // SAFETY: the plugin's function with its own data; the strings and the out
                // record outlive the call.
                unsafe {
                    run(
                        user,
                        abi::Str::new(registry),
                        abi::Str::new(id),
                        abi::Str::new(seen),
                        &raw const record,
                    )
                }
            });
            if code == status::OK
                && let Some(text) = out.0.filter(|t| !t.is_empty())
            {
                current = Some(text);
            }
        }
        current
    }
}

/// The text a handler set (`out.set`).
struct Replacement(Option<String>);

/// The set function of the out record of [`Modifiers::modify`]; the format is ignored.
unsafe extern "C" fn set_replacement(state: *mut c_void, text: abi::Str, _format: u32) {
    let _ = panic::catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the host passes its own replacement as state for the call.
        let Some(out) = (unsafe { state.cast::<Replacement>().as_mut() }) else {
            return;
        };
        // SAFETY: the plugin's string is valid for the call.
        if let Some(text) = unsafe { crate::context::str_checked(text) } {
            out.0 = Some(text.to_owned());
        }
    }));
}

impl PluginHost {
    /// Whether a plugin changes entries of any data-driven registry (`modify_registry`).
    pub fn modifies_registries(&self) -> bool {
        self.inner.registry_modifiers.any()
    }

    /// Whether a plugin changes entries of the registry `registry`.
    pub fn modifies_registry(&self, registry: &str) -> bool {
        self.inner.registry_modifiers.wants(registry)
    }

    /// The entry `id` of `registry` (its merged JSON) as the plugins change it, in load order;
    /// `None` when none does.
    pub fn modify_registry_entry(&self, registry: &str, id: &str, json: &str) -> Option<String> {
        self.inner.registry_modifiers.modify(registry, id, json)
    }
}

impl Inner {
    pub(crate) fn add_registry_modifier(
        &self,
        plugin: &Arc<Plugin>,
        spec: &abi::data::RegistryModifierSpec,
    ) -> crate::v2::Result<()> {
        if !self.may_register(plugin) {
            return Err(crate::v2::Error::new(
                status::WRONG_PHASE,
                "registry entries are changed in load",
            ));
        }
        self.registry_modifiers.add(plugin, spec)
    }
}
