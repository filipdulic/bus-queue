//! Flavor backed by [`std::sync::RwLock`], with no additional dependencies.
//!
//! Publishing takes the write lock and replaces the held `Option<Arc<T>>`, reading takes the
//! read lock and clones the current `Arc`. Picking this flavor keeps `arc-swap` out of the
//! dependency tree, at the cost of subscribers briefly serializing on the lock.
//!
//! Enabled by the `rwlock` Cargo feature (on by default). This module exports the usual flavor
//! items: `Slot`, `bounded`, `async_bounded`, and the `Publisher`, `Subscriber`,
//! `AsyncPublisher` and `AsyncSubscriber` type aliases.
#![allow(dead_code)]
use crate::{SwapSlot, async_publisher, async_subscriber, publisher, subscriber};
use std::sync::{Arc, RwLock};

pub struct Slot<T> {
    lock: RwLock<Option<Arc<T>>>,
}

impl<T> SwapSlot<T> for Slot<T> {
    fn store(&self, item: impl Into<Arc<T>>) {
        *self.lock.write().unwrap() = Some(item.into());
    }

    fn load(&self) -> Option<Arc<T>> {
        self.lock.read().unwrap().clone()
    }

    fn none() -> Self {
        Slot {
            lock: RwLock::new(None),
        }
    }
}

pub type Publisher<T> = publisher::Publisher<T, Slot<T>>;
pub type Subscriber<T> = subscriber::Subscriber<T, Slot<T>>;

pub fn bounded<T>(size: usize) -> (Publisher<T>, Subscriber<T>) {
    crate::bounded::<T, Slot<T>>(size)
}

pub type AsyncPublisher<T> = async_publisher::AsyncPublisher<T, Slot<T>>;
pub type AsyncSubscriber<T> = async_subscriber::AsyncSubscriber<T, Slot<T>>;

pub fn async_bounded<T>(size: usize) -> (AsyncPublisher<T>, AsyncSubscriber<T>) {
    crate::async_bounded::<T, Slot<T>>(size)
}

#[cfg(test)]
mod test {
    use crate::flavors::rw_lock::Slot;
    use crate::swap_slot::SwapSlot;
    use std::sync::Arc;

    #[test]
    fn test_rwslot_none() {
        let slot: Slot<()> = Slot::none();

        assert_eq!(slot.lock.read().unwrap().clone(), None);
    }

    #[test]
    fn test_rwslot_store() {
        let slot = Slot::none();

        slot.store(5);

        assert_eq!(slot.lock.read().unwrap().clone(), Some(Arc::new(5)));
    }

    #[test]
    fn test_rwslot_load() {
        let slot = Slot::none();
        slot.store(10);

        let arc = slot.load();

        assert_eq!(arc, Some(Arc::new(10)));
        assert_eq!(Arc::strong_count(&arc.unwrap()), 2)
    }
}
