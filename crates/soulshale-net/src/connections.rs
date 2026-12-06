//! Connections by their number (the packet tap's `connection`), for plugins that talk to a
//! connection in any state: protocol translators that answer in the server's place before the
//! login, and configuration tasks that keep a client in configuration.

use crate::outbound::Outbound;
use crate::player::Injector;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::Notify;

/// Why a call on a connection failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionError {
    /// No open connection has this number.
    NotFound,
    /// The body is empty or too long.
    Invalid,
    /// Too many fed packets wait.
    Limit,
    /// The connection has left configuration.
    WrongPhase,
}

/// The longest body a plugin sends or feeds (Vanilla's limit of an uncompressed packet).
const MAX_BODY: usize = 1 << 23;

/// The plugins that keep one connection in configuration.
#[derive(Debug, Default)]
pub(crate) struct Holds {
    /// The holding plugins; `None` once the connection has left configuration.
    plugins: Mutex<Option<Vec<u32>>>,
    /// Wakes the read loop when the last hold is released.
    pub(crate) released: Notify,
}

impl Holds {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            plugins: Mutex::new(Some(Vec::new())),
            released: Notify::new(),
        })
    }

    /// No plugin holds the connection.
    pub(crate) fn is_free(&self) -> bool {
        self.plugins
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_none_or(Vec::is_empty)
    }

    /// The connection leaves configuration: later holds are refused.
    pub(crate) fn close(&self) {
        *self.plugins.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    fn hold(&self, plugin: u32) -> Result<(), ConnectionError> {
        let mut plugins = self.plugins.lock().unwrap_or_else(PoisonError::into_inner);
        let plugins = plugins.as_mut().ok_or(ConnectionError::WrongPhase)?;
        if !plugins.contains(&plugin) {
            plugins.push(plugin);
        }
        Ok(())
    }

    fn release(&self, plugin: u32) {
        let mut plugins = self.plugins.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(p) = plugins.as_mut()
            && let Some(i) = p.iter().position(|&x| x == plugin)
        {
            p.swap_remove(i);
            if p.is_empty() {
                self.released.notify_one();
            }
        }
    }
}

/// What a plugin reaches of one open connection.
struct Entry {
    out: Outbound,
    injector: Injector,
    holds: Arc<Holds>,
}

/// The open connections by number. Cheap to clone.
#[derive(Clone, Default)]
pub struct Connections(Arc<Mutex<HashMap<u64, Entry>>>);

impl std::fmt::Debug for Connections {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Connections").finish_non_exhaustive()
    }
}

impl Connections {
    pub(crate) fn add(
        &self,
        connection: u64,
        out: Outbound,
        injector: Injector,
        holds: Arc<Holds>,
    ) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                connection,
                Entry {
                    out,
                    injector,
                    holds,
                },
            );
    }

    pub(crate) fn remove(&self, connection: u64) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&connection);
    }

    fn with<R>(
        &self,
        connection: u64,
        f: impl FnOnce(&Entry) -> Result<R, ConnectionError>,
    ) -> Result<R, ConnectionError> {
        let map = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        map.get(&connection)
            .map_or(Err(ConnectionError::NotFound), f)
    }

    /// Sends a body (`id` + fields of the connection's current state) to the connection, in
    /// order with its packets and past the packet tap.
    pub fn send(&self, connection: u64, body: Vec<u8>) -> Result<(), ConnectionError> {
        if body.is_empty() || body.len() > MAX_BODY {
            return Err(ConnectionError::Invalid);
        }
        self.with(connection, |e| {
            if e.out.send_untapped(body) {
                Ok(())
            } else {
                Err(ConnectionError::NotFound)
            }
        })
    }

    /// Feeds a serverbound body into the connection as if the client sent it, in its current
    /// state, past the packet tap.
    pub fn receive(&self, connection: u64, body: Vec<u8>) -> Result<(), ConnectionError> {
        if body.is_empty() || body.len() > MAX_BODY {
            return Err(ConnectionError::Invalid);
        }
        self.with(connection, |e| {
            if e.injector.inject(body, true) {
                Ok(())
            } else {
                Err(ConnectionError::Limit)
            }
        })
    }

    /// Keeps the connection in configuration until `plugin` releases it.
    pub fn hold_configuration(&self, plugin: u32, connection: u64) -> Result<(), ConnectionError> {
        self.with(connection, |e| e.holds.hold(plugin))
    }

    /// Releases `plugin`'s hold on the connection; nothing when it holds none.
    pub fn release_configuration(
        &self,
        plugin: u32,
        connection: u64,
    ) -> Result<(), ConnectionError> {
        self.with(connection, |e| {
            e.holds.release(plugin);
            Ok(())
        })
    }
}

/// Removes a connection's entry and closes its outbound when dropped, also when the
/// connection's task panics: its socket and slot never stay behind.
pub(crate) struct Cleanup {
    pub(crate) connections: Connections,
    pub(crate) connection: u64,
    pub(crate) out: crate::Outbound,
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        self.connections.remove(self.connection);
        self.out.close();
    }
}
