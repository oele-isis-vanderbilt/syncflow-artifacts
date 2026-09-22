use std::sync::Arc;

use dashmap::{DashMap, Entry};
use tokio::sync::OwnedSemaphorePermit;
use tokio_util::sync::CancellationToken;

pub type SessionId = String;

#[derive(Debug)]
pub struct RoomHandle {
    pub cancel: CancellationToken,
}

#[derive(Clone, Debug, Default)]
pub struct RoomRegistry {
    rooms: Arc<DashMap<String, RoomHandle>>,
}

impl RoomRegistry {
    pub fn new() -> Self {
        Self {
            rooms: Arc::new(DashMap::new()),
        }
    }

    /// Registers `id` as running, with `handle`, IF AND ONLY IF `id` is
    /// not already present. Returns `true` if it was inserted (the caller
    /// should go ahead and spawn the room), `false` if `id` was already
    /// running (the caller should treat this as a duplicate delivery and
    /// not spawn a second task for it).
    pub fn try_insert(&self, id: SessionId, handle: RoomHandle) -> bool {
        match self.rooms.entry(id) {
            Entry::Occupied(_) => false,
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(handle);
                true
            }
        }
    }

    /// Removes `id`. Called when a room's task is ending, for any reason.
    /// Removing an id that isn't present is not an error (a guard might
    /// run its cleanup more than once in some code paths -- make that
    /// safe rather than assuming it never happens).
    pub fn remove(&self, id: &SessionId) {
        self.rooms.remove(id);
    }

    pub fn is_running(&self, id: &SessionId) -> bool {
        self.rooms.contains_key(id)
    }

    pub fn running_count(&self) -> usize {
        self.rooms.len()
    }
}

pub struct RoomGuard {
    id: SessionId,
    registry: RoomRegistry,
    _permit: OwnedSemaphorePermit,
}

impl RoomGuard {
    pub fn new(id: SessionId, registry: RoomRegistry, permit: OwnedSemaphorePermit) -> Self {
        Self {
            id,
            registry,
            _permit: permit,
        }
    }
}

impl Drop for RoomGuard {
    fn drop(&mut self) {
        self.registry.remove(&self.id);
    }
}
