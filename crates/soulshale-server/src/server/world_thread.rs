//! The thread of a world in parallel mode: ticks on command, runs the world's tasks in between,
//! and keeps a world whose tick panicked until the stop saves it.

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use super::{ServerMsg, StartError, WorldMsg, crash, lent};
use crate::budget::Budget;
use crate::compute::Compute;
use crate::global::Global;
use crate::watchdog::Heartbeat;
use crate::world::{ServerWorld, TickContext};

pub(super) struct WorldThread {
    pub(super) sender: Sender<WorldMsg>,
    /// Ends with an error when the world could not be saved after a crash.
    pub(super) handle: JoinHandle<()>,
}

pub(super) fn spawn_world_thread(
    mut world: ServerWorld,
    compute: &Compute,
    budget: &Arc<Budget>,
    global: &Arc<Global>,
    server: Sender<ServerMsg>,
    heartbeat: Arc<Heartbeat>,
) -> Result<WorldThread, StartError> {
    let (sender, receiver) = mpsc::channel::<WorldMsg>();
    let wake = sender.clone();
    world.set_chunk_waker(Arc::new(move || {
        let _ = wake.send(WorldMsg::Task(Box::new(ServerWorld::pump_chunks)));
    }));
    // A paused world gets no ticks: a no-op task lets its thread hand back memory.
    let idle = sender.clone();
    budget.add_idle_waker(Box::new(move || {
        let _ = idle.send(WorldMsg::Task(Box::new(|_| {})));
    }));
    let name = format!("World {}", world.dimension());
    let id = world.id();
    let thread_compute = compute.clone();
    let global = Arc::clone(global);
    let budget = Arc::clone(budget);
    let body = move || {
        soulshale_game::player::play::set_thread_game_data(Arc::clone(global.game_cell()));
        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            world_loop(
                &mut world,
                &receiver,
                &server,
                &thread_compute,
                &budget,
                &global,
                &heartbeat,
            );
        }));
        if let Err(payload) = result {
            heartbeat.leave();
            crash::report(
                global.operator.dir(),
                &global.version,
                &format!("Ticking world {}", world.dimension()),
                payload.as_ref(),
            );
            let _ = server.send(ServerMsg::WorldCrashed(id));
            crashed_loop(&mut world, &receiver, &server, &global);
        }
    };
    let handle = compute
        .scheduler()
        .spawn_thread(name, Box::new(body))
        .map_err(|e| StartError::Io(format!("cannot start a world thread: {e}")))?;
    Ok(WorldThread { sender, handle })
}

/// The loop of a world thread: ticks on command and runs the world's tasks in between.
fn world_loop(
    world: &mut ServerWorld,
    receiver: &Receiver<WorldMsg>,
    server: &Sender<ServerMsg>,
    compute: &Compute,
    budget: &Budget,
    global: &Global,
    heartbeat: &Heartbeat,
) {
    for msg in receiver {
        heartbeat.enter(&global.clock);
        match msg {
            WorldMsg::Tick {
                tick,
                runs_normally,
                deadline,
            } => {
                let mut outbox = Vec::new();
                let mut ctx = TickContext::new(
                    world.id(),
                    tick,
                    runs_normally,
                    deadline,
                    compute,
                    global,
                    &mut outbox,
                );
                world.tick(&mut ctx);
                let _ = server.send(ServerMsg::WorldTicked(world.id(), outbox));
            }
            WorldMsg::Task(task) => task(world),
            WorldMsg::Lend(reply) => lent::lend(world, reply, || heartbeat.leave()),
            WorldMsg::Stop { save } => {
                world.stop(global, save);
                heartbeat.leave();
                return;
            }
        }
        heartbeat.leave();
        budget.release_thread_memory();
    }
}

/// After a panic the world neither ticks nor runs tasks any more; the server stops, and the
/// stop saves the world as it was at the crash, like Vanilla's `stopServer` after a crashed
/// tick. A panic of that save ends the thread with an error, so the shutdown can say the world
/// was not saved.
fn crashed_loop(
    world: &mut ServerWorld,
    receiver: &Receiver<WorldMsg>,
    server: &Sender<ServerMsg>,
    global: &Global,
) {
    for msg in receiver {
        match msg {
            // The server may have sent the tick before it saw the crash: it waits for an answer.
            WorldMsg::Tick { .. } => {
                let _ = server.send(ServerMsg::WorldTicked(world.id(), Vec::new()));
            }
            // A dropped reply tells the server the world is not lent.
            WorldMsg::Task(_) | WorldMsg::Lend(_) => {}
            WorldMsg::Stop { save } => {
                world.stop(global, save);
                return;
            }
        }
    }
}
