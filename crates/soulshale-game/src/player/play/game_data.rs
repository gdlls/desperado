//! Which game data (the data packs' loot tables, recipes, tags) code without a server handle
//! reads: the data of the server whose thread it runs on. Every server owns a
//! [`GameDataCell`]; its threads and jobs bind it ([`bind_game_data`]). Threads without a
//! binding read [`GameDataCell::process`], the cell of the standalone server.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, PoisonError, RwLock};

use super::GameData;

/// One server's current game data, replaced by `/reload`.
#[derive(Debug, Default)]
pub struct GameDataCell {
    data: RwLock<Option<Arc<GameData>>>,
    /// Bumped by every [`GameDataCell::install`]: threads refresh their cached data when it
    /// moved.
    generation: AtomicU64,
}

impl GameDataCell {
    /// An empty cell of its own (a server beside others in one process, e.g. the parity
    /// harness's worlds).
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// The cell of threads without a binding: the standalone server's.
    pub fn process() -> &'static Arc<Self> {
        static PROCESS: OnceLock<Arc<GameDataCell>> = OnceLock::new();
        PROCESS.get_or_init(Self::new)
    }

    /// Installs `data`; `/reload` installs the reloaded data the same way.
    pub fn install(&self, data: Arc<GameData>) {
        *self.data.write().unwrap_or_else(PoisonError::into_inner) = Some(data);
        self.generation.fetch_add(1, Ordering::Release);
    }

    /// The installed data, if any.
    pub fn get(&self) -> Option<Arc<GameData>> {
        self.data
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// This thread's binding with its copy of the bound data and the generation it was taken at.
struct Bound {
    /// `None`: not bound, [`GameDataCell::process`] (resolved on first use).
    cell: Option<Arc<GameDataCell>>,
    generation: u64,
    data: Option<Arc<GameData>>,
}

thread_local! {
    static BOUND: RefCell<Bound> = const {
        RefCell::new(Bound { cell: None, generation: u64::MAX, data: None })
    };
}

/// Sets this thread's binding and returns the previous one; an error if the thread is inside a
/// [`with_game_data`] closure (the binding stays then).
fn rebind(
    cell: Option<Arc<GameDataCell>>,
) -> Result<Option<Arc<GameDataCell>>, std::cell::BorrowMutError> {
    BOUND.with(|b| {
        let mut b = b.try_borrow_mut()?;
        let same = match (&b.cell, &cell) {
            (Some(a), Some(c)) => Arc::ptr_eq(a, c),
            (None, None) => true,
            _ => false,
        };
        if !same {
            b.generation = u64::MAX;
            b.data = None;
        }
        Ok(std::mem::replace(&mut b.cell, cell))
    })
}

/// A binding of [`bind_game_data`]: the previous one comes back when it drops.
#[derive(Debug)]
#[must_use = "the binding ends when this drops"]
pub struct GameDataBinding {
    /// The binding before; `None` if this one was not set.
    previous: Option<Result<Option<Arc<GameDataCell>>, std::cell::BorrowMutError>>,
    /// Bindings belong to their thread.
    _thread: std::marker::PhantomData<*const ()>,
}

impl Drop for GameDataBinding {
    fn drop(&mut self) {
        if let Some(Ok(previous)) = self.previous.take() {
            let _ = rebind(previous);
        }
    }
}

/// Binds `cell` to this thread until the returned binding drops (jobs a server runs on shared
/// worker threads).
pub fn bind_game_data(cell: Arc<GameDataCell>) -> GameDataBinding {
    GameDataBinding {
        previous: Some(rebind(Some(cell))),
        _thread: std::marker::PhantomData,
    }
}

/// Binds `cell` to this thread for good (a server's own threads).
pub fn set_thread_game_data(cell: Arc<GameDataCell>) {
    let _ = rebind(Some(cell));
}

/// Ends this thread's binding if it is `cell` (a server that shuts down).
pub fn unbind_game_data(cell: &Arc<GameDataCell>) {
    let bound = BOUND.with(|b| {
        b.try_borrow()
            .is_ok_and(|b| b.cell.as_ref().is_some_and(|c| Arc::ptr_eq(c, cell)))
    });
    if bound {
        let _ = rebind(None);
    }
}

/// The cell this thread reads: its binding or [`GameDataCell::process`]. Jobs handed to other
/// threads take it along.
pub fn bound_game_data() -> Arc<GameDataCell> {
    BOUND
        .with(|b| b.try_borrow().ok().and_then(|b| b.cell.clone()))
        .unwrap_or_else(|| Arc::clone(GameDataCell::process()))
}

/// Installs the gameplay data in this thread's cell ([`bound_game_data`]).
pub fn install_game_data(data: Arc<GameData>) {
    bound_game_data().install(data);
}

/// Runs `f` with the game data of this thread's cell without a lock or a reference count
/// change: each thread keeps the data until its cell gets new data. For lookups on hot paths
/// (tag tests); a nested call during a reload may still see the previous data.
#[inline]
pub fn with_game_data<R>(f: impl FnOnce(Option<&GameData>) -> R) -> R {
    BOUND.with(|cache| {
        if let Ok(mut b) = cache.try_borrow_mut() {
            let b = &mut *b;
            let cell = b
                .cell
                .get_or_insert_with(|| Arc::clone(GameDataCell::process()));
            let generation = cell.generation.load(Ordering::Acquire);
            if b.generation != generation {
                b.data = cell.get();
                b.generation = generation;
            }
        }
        let b = cache.borrow();
        f(b.data.as_deref())
    })
}

/// The game data of this thread's cell, if any. Callers keep the returned data for one
/// operation, so a reload never changes the data in the middle of it.
pub fn game_data() -> Option<Arc<GameData>> {
    with_game_data(|_| ()); // refreshes this thread's copy
    BOUND.with(|b| b.borrow().data.clone())
}
