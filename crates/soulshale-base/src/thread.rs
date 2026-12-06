//! Scheduling priority of the calling thread.

/// Sets the calling thread's nice value (Linux; elsewhere nothing happens). Raising it needs no
/// rights; lowering it below the current value usually does and fails then.
///
/// # Errors
/// When the system does not allow it (a sandbox or seccomp filter, or a lower value without
/// the right to).
pub fn set_nice(nice: i32) -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: plain syscalls on the calling thread.
        unsafe {
            let tid = libc::syscall(libc::SYS_gettid);
            let tid = libc::id_t::try_from(tid).map_err(std::io::Error::other)?;
            if libc::setpriority(libc::PRIO_PROCESS, tid, nice) != 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = nice;
    Ok(())
}

/// Moves the calling thread to the idle scheduling class (Linux `SCHED_IDLE`; elsewhere
/// nothing happens): it runs only when no thread of a normal class wants the core, and a
/// waking normal thread takes the core from it at once. Needs no rights.
///
/// # Errors
/// When the system does not allow it (a sandbox or seccomp filter).
pub fn set_idle_class() -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        // Zeroed instead of a struct literal: musl's `sched_param` has more fields than glibc's.
        // SAFETY: `sched_param` is plain integers; all zeroes is a valid value (priority 0).
        let param: libc::sched_param = unsafe { std::mem::zeroed() };
        // SAFETY: a plain syscall on the calling thread (pid 0) with a valid parameter.
        if unsafe { libc::sched_setscheduler(0, libc::SCHED_IDLE, &raw const param) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

/// The calling thread's nice value (0 where it cannot be read).
pub fn nice() -> i32 {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: plain syscalls on the calling thread; `errno` is cleared first because -1 is
        // also a valid result.
        unsafe {
            let tid = libc::syscall(libc::SYS_gettid);
            let Ok(tid) = libc::id_t::try_from(tid) else {
                return 0;
            };
            *libc::__errno_location() = 0;
            let nice = libc::getpriority(libc::PRIO_PROCESS, tid);
            if *libc::__errno_location() == 0 {
                return nice;
            }
        }
    }
    0
}
