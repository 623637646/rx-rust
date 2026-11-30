//! Releasing resources: the [`Disposable`] trait and its combinators.
//!
//! [`Observable::subscribe`](crate::observable::Observable::subscribe) returns a
//! [`DisposeOnDrop`]: dropping it disposes the resource inside, cancelling the subscription.
//! [`Scheduler::run_task`](crate::scheduler::Scheduler::run_task) uses the same wrapper to cancel
//! a task on drop. Operators build their disposals out of the small types here:
//!
//! - `()` disposes nothing;
//! - tuples of one to eight disposals dispose their elements from last to first, continuing in
//!   that order during unwinding if an element's disposal panics;
//! - [`CallbackDisposal`](callback_disposal::CallbackDisposal) runs a closure;
//! - [`ChainDisposal`] disposes two in order, [`EitherDisposal`] one of two;
//! - `Option` disposes the disposal it holds, if any;
//! - [`ReplaceableDisposal`](replaceable_disposal::ReplaceableDisposal) is a cloneable slot for a
//!   disposal that is built, or replaced, later;
//! - [`BoxedDisposal`] erases the type.
//!
//! [`DisposableExt`] wraps any disposal into these, and
//! [`delegate_disposal!`](crate::delegate_disposal) gives an operator a disposal of its own over
//! any of them, however shallow, so that its public type does not follow its implementation.
//!
//! # Examples
//! ```rust
//! use rx_rust::disposable::{Disposable, DisposableExt, callback_disposal::CallbackDisposal};
//! use std::cell::Cell;
//!
//! let disposed = Cell::new(0);
//! let disposal = CallbackDisposal::new(|| disposed.set(disposed.get() + 1))
//!     .then(CallbackDisposal::new(|| disposed.set(disposed.get() * 10)));
//!
//! disposal.dispose(); // Disposes the first, then the second.
//! assert_eq!(disposed.get(), 10);
//! ```

pub mod boxed_disposal;
pub mod callback_disposal;
pub mod chain_disposal;
mod delegate_disposal;
pub mod dispose_on_drop;
pub mod either_disposal;
pub(crate) mod flag_disposal;
pub mod replaceable_disposal;
mod tuple_disposal;

use crate::disposable::{
    boxed_disposal::{BoxedDisposal, SendBoxedDisposal},
    chain_disposal::ChainDisposal,
    dispose_on_drop::DisposeOnDrop,
    either_disposal::EitherDisposal,
};

/// A resource that is released exactly once, by consuming it.
///
/// Disposing takes `self`, so a disposal cannot be disposed twice, and a type that must dispose
/// when dropped wraps it in a [`DisposeOnDrop`].
pub trait Disposable {
    /// Releases the resource.
    fn dispose(self);
}

/// `()` is the disposal of a subscription that holds nothing to release: synchronous sources such
/// as [`Just`](crate::operators::creating::just::Just) have delivered everything before
/// `subscribe` returns, so their subscription has nothing to dispose of.
impl Disposable for () {
    fn dispose(self) {}
}

/// An `Option` disposes the disposal it holds, and nothing when it is `None`: an operator that
/// sometimes never subscribes to its source — `take(0)`, or a `start_with` whose prepended values
/// already ended the stream — returns one, so that both paths share one type.
///
/// # Examples
/// ```rust
/// use rx_rust::disposable::{Disposable, callback_disposal::CallbackDisposal};
///
/// let mut disposed = false;
/// Some(CallbackDisposal::new(|| disposed = true)).dispose();
/// assert!(disposed);
///
/// None::<()>.dispose(); // Nothing to release.
/// ```
impl<D: Disposable> Disposable for Option<D> {
    fn dispose(self) {
        if let Some(disposal) = self {
            disposal.dispose();
        }
    }
}

/// Combinators available on every [`Disposable`]. See the [module documentation](self).
pub trait DisposableExt: Disposable + Sized {
    /// Erases the type of this disposal.
    fn into_boxed<'dis>(self) -> BoxedDisposal<'dis>
    where
        Self: 'dis,
    {
        BoxedDisposal::new(self)
    }

    /// Erases the type of this disposal, keeping it `Send` and `Sync`.
    fn into_send_boxed<'dis>(self) -> SendBoxedDisposal<'dis>
    where
        Self: Send + Sync + 'dis,
    {
        SendBoxedDisposal::new(self)
    }

    /// Converts this disposal through [`From`] and wraps it in [`DisposeOnDrop`].
    ///
    /// Dropping or disposing the returned wrapper disposes the converted value. The conversion
    /// can name an operator's disposal through [`delegate_disposal!`](crate::delegate_disposal);
    /// to wrap a value without converting it, use [`DisposeOnDrop::new`].
    fn into_dispose_on_drop<D>(self) -> DisposeOnDrop<D>
    where
        D: Disposable + From<Self>,
    {
        DisposeOnDrop::new(self.into())
    }

    /// Chains `other` after this disposal, so that disposing the result disposes this one first.
    fn then<D: Disposable>(self, other: D) -> ChainDisposal<Self, D> {
        ChainDisposal::new(self, other)
    }

    /// Wraps this disposal as the left case of an [`EitherDisposal`].
    fn into_left<D2: Disposable>(self) -> EitherDisposal<Self, D2> {
        EitherDisposal::Left(self)
    }

    /// Wraps this disposal as the right case of an [`EitherDisposal`].
    fn into_right<D1: Disposable>(self) -> EitherDisposal<D1, Self> {
        EitherDisposal::Right(self)
    }
}

impl<D> DisposableExt for D where D: Disposable {}
