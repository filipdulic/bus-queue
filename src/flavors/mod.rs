//! Interchangeable synchronization strategies for the queue.
//!
//! A *flavor* is an implementation of [`SwapSlot`](crate::SwapSlot): the single value,
//! atomically replaced cell holding the most recently published item. The
//! [`Publisher`](crate::Publisher) writes into the slot of the shared
//! [`RingBuffer`](crate::RingBuffer) and the [`Subscriber`](crate::Subscriber) reads it back,
//! so a flavor only changes *how* that handover is synchronized, never the channel API.
//!
//! Every flavor module exports the same set of items:
//!
//! | Item | Description |
//! |---|---|
//! | `bounded(size)` | creates a `(Publisher<T>, Subscriber<T>)` pair |
//! | `async_bounded(size)` | creates an `(AsyncPublisher<T>, AsyncSubscriber<T>)` pair |
//! | `Slot<T>` | the flavor's own [`SwapSlot`](crate::SwapSlot) implementation |
//! | `Publisher<T>`, `Subscriber<T>` | type aliases with `Slot<T>` already filled in |
//! | `AsyncPublisher<T>`, `AsyncSubscriber<T>` | async type aliases with `Slot<T>` already filled in |
//!
//! Two flavors are provided, each behind its own Cargo feature. Both features are enabled by
//! default and can be selected individually through `default-features = false`:
//!
//! | Module | Cargo feature | Slot implementation |
//! |---|---|---|
//! | `arc_swap` | `arcswap` | lock-free `ArcSwapOption<T>` |
//! | `rw_lock` | `rwlock` | `std::sync::RwLock<Option<Arc<T>>>` |
//!
//! The type aliases differ per flavor, so the ends of one flavor cannot be mixed with the ends
//! of the other, but switching flavor requires no other change to the code.
#[cfg(feature = "arcswap")]
pub mod arc_swap;

#[cfg(feature = "rwlock")]
pub mod rw_lock;
