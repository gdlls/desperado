//! The global allocator of the release builds and its memory release hooks.
//!
//! The static (musl) builds and the glibc builds for plugins (soulshale-gnu, feature
//! `release-allocator`) bring their own allocator (`build.rs` sets `alloc`): musl's is slow
//! with many threads, and glibc's keeps more freed memory. jemalloc on x86-64: against
//! mimalloc, the same or more ticks and chunks per second with 15-35 MiB less RSS with players
//! online (#591); mimalloc on other architectures, where jemalloc's page size is fixed at build
//! time and would not start on kernels with 16 or 64 KiB pages. Other builds use the system
//! allocator.

#[cfg(alloc = "mimalloc")]
#[global_allocator]
static GLOBAL: Allocator = Allocator;

#[cfg(alloc = "jemalloc")]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

/// jemalloc's options for this server; `_RJEM_MALLOC_CONF` still overrides them. A background
/// thread returns freed pages after about 1 s instead of the allocating threads after 10 s,
/// and skips the "muzzy" stage, so RSS follows the live data (#591: 8 MiB less at idle than
/// jemalloc's defaults, ticks and chunk generation as fast as with mimalloc).
#[cfg(alloc = "jemalloc")]
#[unsafe(export_name = "_rjem_malloc_conf")]
static JEMALLOC_CONF: &u8 = &b"background_thread:true,dirty_decay_ms:1000,muzzy_decay_ms:0\0"[0];

/// Runs a jemalloc control command that takes and returns nothing.
#[cfg(alloc = "jemalloc")]
fn jemalloc_command(name: &core::ffi::CStr) {
    // SAFETY: `name` is a command without input or output (no pointers are read or written).
    unsafe {
        tikv_jemalloc_sys::mallctl(
            name.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
        );
    }
}

/// mimalloc, with blocks of 128-512 KiB on pages of their own (#412).
///
/// mimalloc keeps blocks of 84-512 KiB on shared 4 MiB pages and hands a page back only once
/// all its blocks are free: a few long-lived buffers of that size kept whole pages resident
/// with freed buffers around them (about 12 MiB after a player walked). A block of more than
/// 512 KiB gets a page of its own, which goes back as soon as the block is freed, and only its
/// touched part is resident; so blocks from 128 KiB on are asked for at that size (below
/// 128 KiB this saved nothing more). With the purge delay below, a freed page is reused
/// before it goes back while such blocks come often (generating chunks), so they cost no
/// more than on a shared page.
#[cfg(alloc = "mimalloc")]
struct Allocator;

#[cfg(alloc = "mimalloc")]
impl Allocator {
    /// The smallest block that gets a page of its own.
    const OWN_PAGE_MIN: usize = 128 * 1024;
    /// The size a block with a page of its own is asked for: just above mimalloc's largest
    /// block on shared pages (`MI_LARGE_MAX_OBJ_SIZE`, 512 KiB on 64-bit).
    const OWN_PAGE: usize = 512 * 1024 + 1;

    #[inline]
    fn size(size: usize) -> usize {
        if (Self::OWN_PAGE_MIN..Self::OWN_PAGE).contains(&size) {
            Self::OWN_PAGE
        } else {
            size
        }
    }
}

#[cfg(alloc = "mimalloc")]
mod mi {
    use core::ffi::c_void;

    // Part of the mimalloc library the global allocator links.
    unsafe extern "C" {
        pub fn mi_malloc_aligned(size: usize, alignment: usize) -> *mut c_void;
        pub fn mi_realloc_aligned(p: *mut c_void, size: usize, alignment: usize) -> *mut c_void;
    }
}

// SAFETY: mimalloc's functions as `mimalloc::MiMalloc` calls them; a block is only asked for
// larger than the layout, and mimalloc frees and reallocates any of its blocks whatever size it
// was asked for.
#[cfg(alloc = "mimalloc")]
unsafe impl std::alloc::GlobalAlloc for Allocator {
    #[inline]
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        // SAFETY: see the impl.
        unsafe { mi::mi_malloc_aligned(Self::size(layout.size()), layout.align()).cast() }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
        // At its own size: zeroing a reused page of its own would touch all of it.
        // SAFETY: see the impl.
        unsafe { std::alloc::GlobalAlloc::alloc_zeroed(&mimalloc::MiMalloc, layout) }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        // SAFETY: see the impl.
        unsafe { std::alloc::GlobalAlloc::dealloc(&mimalloc::MiMalloc, ptr, layout) }
    }

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new: usize) -> *mut u8 {
        // SAFETY: see the impl.
        unsafe { mi::mi_realloc_aligned(ptr.cast(), Self::size(new), layout.align()).cast() }
    }
}

/// mimalloc's defaults for this server, set before mimalloc reads its options (the program's
/// first constructors run before mimalloc's own); `MIMALLOC_<OPTION>` variables still win.
/// Committing arena memory only on use keeps transparent huge pages from filling and freed
/// memory from staying resident (#313: 20-60 MiB less RSS at idle and under load, #164).
/// Freed pages go back after 10 ms (mimalloc's default; 100 ms for arena pages) instead of at
/// once: the same RSS after load (the server's memory releases force it), and a page of its
/// own ([`Allocator`]) freed and asked for again soon after is not faulted in anew (#412).
#[cfg(all(target_os = "linux", alloc = "mimalloc"))]
#[used]
#[unsafe(link_section = ".init_array.00100")]
static MIMALLOC_DEFAULTS: extern "C" fn() = {
    extern "C" fn set() {
        unsafe extern "C" {
            fn mi_option_set_default(option: core::ffi::c_int, value: core::ffi::c_long);
        }
        // mimalloc's `mi_option_t`: arena_eager_commit and purge_delay.
        const ARENA_EAGER_COMMIT: core::ffi::c_int = 4;
        const PURGE_DELAY: core::ffi::c_int = 15;
        // SAFETY: only sets the default values of two options; allocates nothing.
        unsafe {
            mi_option_set_default(ARENA_EAGER_COMMIT, 0);
            mi_option_set_default(PURGE_DELAY, 10);
        }
    }
    set
};

/// Returns freed memory of the allocators to the system. glibc's malloc serves the server
/// itself without a release allocator, and C libraries and the Bukkit layer's Java runtime always: its
/// freed memory otherwise stays in the arenas of the threads that used it (#331).
pub(crate) fn release_memory() {
    #[cfg(alloc = "mimalloc")]
    release_thread_memory();
    // Purges the unused pages of all arenas (`MALLCTL_ARENAS_ALL`).
    #[cfg(alloc = "jemalloc")]
    jemalloc_command(c"arena.4096.purge");
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: `malloc_trim` may be called from any thread at any time.
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Returns what the calling thread's jemalloc cache keeps to its arena, so that the next
/// purge reaches it ([`soulshale_server::ServerBuilder::thread_memory_release`]).
#[cfg(alloc = "jemalloc")]
pub(crate) fn release_thread_memory() {
    jemalloc_command(c"thread.tcache.flush");
}

/// Returns what the calling thread's mimalloc heap keeps: mimalloc reaches only that heap, so
/// the server runs it on every thread ([`soulshale_server::ServerBuilder::thread_memory_release`]).
#[cfg(alloc = "mimalloc")]
pub(crate) fn release_thread_memory() {
    // Part of the mimalloc library the global allocator links.
    unsafe extern "C" {
        fn mi_collect(force: bool);
    }
    // SAFETY: `mi_collect` may be called from any thread at any time.
    unsafe { mi_collect(true) };
}
