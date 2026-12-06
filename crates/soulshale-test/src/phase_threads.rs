//! A scheduler that runs the urgent jobs of the tick phases on helper threads and every
//! background job inline.
//!
//! The scenario worlds run without network and with blocking chunk tickets, so background jobs
//! (chunk generation, lighting, saving, compression) must stay synchronous: chunks have to
//! arrive in the tick that asks for them, or a scenario's trace depends on timing. What can be
//! measured with it is the *tick phases*: [`soulshale_server::Scheduler::spawn_urgent`] jobs
//! (players' collisions and block walks worked out ahead, parallel tracking, fan-out, the mobs'
//! path searches) go to `helpers` threads, and [`soulshale_server::Scheduler::help`] lets the
//! waiting thread take part.
//!
//! [`soulshale_server::InlineScheduler`] is the same without the helpers.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;

use soulshale_server::{Job, Scheduler};

/// What the phase threads did, process-wide ([`counters`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhaseCounters {
    /// Urgent jobs queued through `spawn_urgent`.
    pub spawned: u64,
    /// Urgent jobs the waiting thread ran itself through `help`.
    pub helped: u64,
    /// Times a helper thread had to wait on the condvar for a job.
    pub helper_waits: u64,
}

static SPAWNED: AtomicU64 = AtomicU64::new(0);
static HELPED: AtomicU64 = AtomicU64::new(0);
static HELPER_WAITS: AtomicU64 = AtomicU64::new(0);

/// The counters of every [`PhaseThreads`] of this process so far.
pub fn counters() -> PhaseCounters {
    PhaseCounters {
        spawned: SPAWNED.load(Ordering::Relaxed),
        helped: HELPED.load(Ordering::Relaxed),
        helper_waits: HELPER_WAITS.load(Ordering::Relaxed),
    }
}

impl PhaseCounters {
    /// What happened between `earlier` and `self`.
    pub fn since(&self, earlier: &PhaseCounters) -> PhaseCounters {
        PhaseCounters {
            spawned: self.spawned.saturating_sub(earlier.spawned),
            helped: self.helped.saturating_sub(earlier.helped),
            helper_waits: self.helper_waits.saturating_sub(earlier.helper_waits),
        }
    }
}

/// A scheduler with `helpers` threads for the urgent jobs of the tick phases and every
/// background job inline (chunks generate and load in the tick that asks, as with
/// [`soulshale_server::InlineScheduler`]).
#[allow(missing_debug_implementations, reason = "threads and a job queue")]
pub struct PhaseThreads {
    queue: Arc<(Mutex<Queue>, Condvar)>,
    helpers: usize,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

#[derive(Default)]
struct Queue {
    jobs: VecDeque<Job>,
    stop: bool,
}

impl PhaseThreads {
    /// `helpers` threads besides the thread that waits for a tick phase.
    pub fn new(helpers: usize) -> PhaseThreads {
        let queue: Arc<(Mutex<Queue>, Condvar)> = Arc::default();
        let threads = (0..helpers)
            .map(|_| {
                let queue = Arc::clone(&queue);
                std::thread::spawn(move || {
                    loop {
                        let job = {
                            let (lock, ready) = &*queue;
                            let mut q = lock.lock().unwrap_or_else(PoisonError::into_inner);
                            loop {
                                if let Some(job) = q.jobs.pop_front() {
                                    break job;
                                }
                                if q.stop {
                                    return;
                                }
                                HELPER_WAITS.fetch_add(1, Ordering::Relaxed);
                                q = ready.wait(q).unwrap_or_else(PoisonError::into_inner);
                            }
                        };
                        job();
                    }
                })
            })
            .collect();
        PhaseThreads {
            queue,
            helpers,
            threads: Mutex::new(threads),
        }
    }
}

impl Scheduler for PhaseThreads {
    fn workers(&self) -> usize {
        0
    }
    fn phase_helpers(&self) -> usize {
        self.helpers
    }
    fn spawn_urgent(&self, job: Job) {
        SPAWNED.fetch_add(1, Ordering::Relaxed);
        let (lock, ready) = &*self.queue;
        lock.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .jobs
            .push_back(job);
        ready.notify_one();
    }
    fn spawn_background(&self, _priority: u32, job: Job) {
        job();
    }
    fn help(&self) -> bool {
        let job = self
            .queue
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .jobs
            .pop_front();
        let ran = job.map(|job| job()).is_some();
        if ran {
            HELPED.fetch_add(1, Ordering::Relaxed);
        }
        ran
    }
    fn spawn_thread(&self, name: String, body: Job) -> std::io::Result<JoinHandle<()>> {
        std::thread::Builder::new().name(name).spawn(body)
    }
    fn shutdown(&self) {
        let (lock, ready) = &*self.queue;
        lock.lock().unwrap_or_else(PoisonError::into_inner).stop = true;
        ready.notify_all();
        let threads =
            std::mem::take(&mut *self.threads.lock().unwrap_or_else(PoisonError::into_inner));
        for thread in threads {
            let _ = thread.join();
        }
    }
}

impl Drop for PhaseThreads {
    fn drop(&mut self) {
        self.shutdown();
    }
}
