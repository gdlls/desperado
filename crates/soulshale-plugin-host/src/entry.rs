//! A plugin library's entry: its plugin info of ABI 1 or ABI 2.

use std::path::Path;

use soulshale_abi::{self as abi, Status, v2};

use crate::loader::{self, Manifest};

/// What the host keeps of a plugin's info, whichever ABI it was built for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Entry {
    /// The ABI major version the plugin was built for (1 or 2).
    pub(crate) abi_major: u16,
    /// Its minor version.
    pub(crate) abi_minor: u16,
    /// [`v2::plugin_flag`] (ABI 2 only).
    pub(crate) flags: u32,
    load: Load,
    pub(crate) enable: abi::LifecycleFn,
    pub(crate) disable: abi::LifecycleFn,
    pub(crate) save_state: Option<abi::SaveStateFn>,
    pub(crate) restore_state: Option<abi::RestoreStateFn>,
}

#[derive(Clone, Copy, Debug)]
enum Load {
    V1(abi::LoadFn),
    V2(v2::LoadFn),
}

impl Entry {
    /// Calls the plugin's `load` with the host's table of its ABI.
    ///
    /// # Safety
    /// `load` must be the validated entry of a plugin with the id `plugin`.
    pub(crate) unsafe fn load(&self, plugin: abi::PluginId) -> Status {
        match self.load {
            // SAFETY: guaranteed by the caller; the host tables are static.
            Load::V1(load) => unsafe { load(&crate::v1::HOST_API, plugin) },
            // SAFETY: as above.
            Load::V2(load) => unsafe { load(&crate::v2::root::ROOT, plugin) },
        }
    }

    /// Whether the plugin runs `enable` and `disable` on the exclusive owner (every world):
    /// always for ABI 1, on request for ABI 2.
    pub(crate) fn exclusive_lifecycle(&self) -> bool {
        self.abi_major == 1 || self.flags & v2::plugin_flag::EXCLUSIVE_LIFECYCLE != 0
    }

    /// Whether the plugin's handlers may run in the zones of a tiled entity phase (ABI 2 with
    /// [`v2::plugin_flag::REGION_SAFE`]).
    pub(crate) fn region_safe(&self) -> bool {
        self.abi_major >= 2 && self.flags & v2::plugin_flag::REGION_SAFE != 0
    }
}

/// Loads a plugin library. On Windows the DLLs it imports come only from the application
/// directory and the system directories, never from the working directory or `PATH`.
fn load_library(library: &Path) -> Result<libloading::Library, libloading::Error> {
    #[cfg(windows)]
    {
        use libloading::os::windows;
        // SAFETY: loading a library runs its initialisers: plugins are trusted code
        // (architecture 6.5). The library is never unloaded, so everything it hands out stays
        // valid.
        let lib = unsafe {
            windows::Library::load_with_flags(library, windows::LOAD_LIBRARY_SEARCH_DEFAULT_DIRS)
        };
        lib.map(Into::into)
    }
    #[cfg(not(windows))]
    {
        // SAFETY: loading a library runs its initialisers: plugins are trusted code
        // (architecture 6.5). The library is never unloaded, so everything it hands out stays
        // valid.
        unsafe { libloading::Library::new(library) }
    }
}

/// Opens a library and reads and validates its plugin info.
pub(crate) fn open(
    library: &Path,
    manifest: &Manifest,
    data_version: i32,
) -> Result<Entry, String> {
    let lib =
        load_library(library).map_err(|e| format!("cannot load {}: {e}", library.display()))?;
    // SAFETY: the symbol has an entry type of the ABI by contract; checked by its results below.
    let entry: abi::EntryFn = unsafe {
        *lib.get::<abi::EntryFn>(abi::ENTRY_SYMBOL.as_bytes())
            .or_else(|_| lib.get::<abi::EntryFn>(abi::LEGACY_ENTRY_SYMBOL.as_bytes()))
            .map_err(|_| format!("{} exports no {}", library.display(), abi::ENTRY_SYMBOL))?
    };
    // SAFETY: the entry returns a pointer to static plugin info, or null.
    let info = unsafe { entry() };
    if info.is_null() {
        return Err("the plugin returned no plugin info".into());
    }
    // SAFETY: non-null and static; every version of the record starts with its size and the
    // ABI version.
    let (size, major) = unsafe { ((*info).size as usize, (*info).abi_major) };
    let entry = if major == v2::ABI_MAJOR {
        check_size::<v2::PluginInfo>(size)?;
        // SAFETY: non-null, static and at least as large as this version's record.
        let info = unsafe { *info.cast::<v2::PluginInfo>() };
        loader::validate(
            &loader::Built {
                abi: (info.abi_major, info.abi_minor),
                panic_strategy: info.panic_strategy,
                target: info.target,
                data_version: info.data_version,
            },
            manifest,
            data_version,
        )?;
        Entry {
            abi_major: info.abi_major,
            abi_minor: info.abi_minor,
            flags: info.flags,
            load: Load::V2(info.load),
            enable: info.enable,
            disable: info.disable,
            save_state: info.save_state,
            restore_state: info.restore_state,
        }
    } else {
        check_size::<abi::PluginInfo>(size)?;
        // SAFETY: non-null, static and at least as large as this version's record.
        let info = unsafe { *info };
        loader::validate(
            &loader::Built {
                abi: (info.abi_major, info.abi_minor),
                panic_strategy: info.panic_strategy,
                target: info.target,
                data_version: info.data_version,
            },
            manifest,
            data_version,
        )?;
        Entry {
            abi_major: info.abi_major,
            abi_minor: info.abi_minor,
            flags: 0,
            load: Load::V1(info.load),
            enable: info.enable,
            disable: info.disable,
            save_state: info.save_state,
            restore_state: info.restore_state,
        }
    };
    std::mem::forget(lib);
    Ok(entry)
}

fn check_size<T>(size: usize) -> Result<(), String> {
    if size < size_of::<T>() {
        return Err(format!(
            "the plugin info has {size} bytes, expected {}",
            size_of::<T>()
        ));
    }
    Ok(())
}
