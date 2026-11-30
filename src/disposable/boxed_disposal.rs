//! A disposal whose concrete type is erased.

use crate::disposable::Disposable;
use educe::Educe;

trait ErasedDisposable {
    fn dispose_boxed(self: Box<Self>);
}

impl<D> ErasedDisposable for D
where
    D: Disposable,
{
    fn dispose_boxed(self: Box<Self>) {
        Disposable::dispose(*self);
    }
}

macro_rules! boxed_disposal {
    ($(#[$meta:meta])* $name:ident $(, $marker:ident)*) => {
        $(#[$meta])*
        #[derive(Educe)]
        #[educe(Debug)]
        pub struct $name<'dis>(
            #[educe(Debug(ignore))] Box<dyn ErasedDisposable $(+ $marker)* + 'dis>,
        );

        impl<'dis> $name<'dis> {
            /// Boxes `disposal`.
            pub fn new(disposal: impl Disposable $(+ $marker)* + 'dis) -> Self {
                Self(Box::new(disposal))
            }
        }

        impl Disposable for $name<'_> {
            #[inline]
            fn dispose(self) {
                self.0.dispose_boxed();
            }
        }
    };
}

boxed_disposal!(
    /// A disposal whose concrete type is erased.
    ///
    /// [`Disposable::dispose`] takes `self` by value, which a `Box<dyn Disposable>` could not call
    /// (see <https://stackoverflow.com/q/46620790/9315497>), so the erasure goes through a private
    /// trait that disposes a `Box<Self>` instead. It is neither `Send` nor `Sync`;
    /// [`SendBoxedDisposal`] is both.
    ///
    /// # Examples
    /// ```rust
    /// use rx_rust::disposable::{
    ///     Disposable, DisposableExt, boxed_disposal::BoxedDisposal,
    ///     callback_disposal::CallbackDisposal,
    /// };
    ///
    /// let mut disposed = false;
    /// let boxed: BoxedDisposal<'_> = CallbackDisposal::new(|| disposed = true).into_boxed();
    /// boxed.dispose();
    /// assert!(disposed);
    /// ```
    BoxedDisposal
);

boxed_disposal!(
    /// A [`BoxedDisposal`] that is also `Send` and `Sync`, for a subscription that crosses threads.
    ///
    /// `Sync` costs the disposal nothing, since [`Disposable::dispose`] takes it by value and a
    /// shared reference can do nothing with it, while a subscription is what a user stores, often
    /// in a type that must be `Sync` regardless (a `static`, an FFI handle, a framework's shared
    /// state). Every disposal of the `Shared` mode is `Sync`; one that holds a `Cell` is refused,
    ///
    /// ```compile_fail
    /// use rx_rust::disposable::{
    ///     boxed_disposal::SendBoxedDisposal, callback_disposal::CallbackDisposal,
    /// };
    /// use std::cell::Cell;
    ///
    /// let disposed = Cell::new(false);
    /// let _disposal = SendBoxedDisposal::new(CallbackDisposal::new(move || disposed.set(true)));
    /// ```
    ///
    /// while the same disposal holding an `AtomicBool` is taken:
    ///
    /// ```rust
    /// use rx_rust::disposable::{
    ///     boxed_disposal::SendBoxedDisposal, callback_disposal::CallbackDisposal,
    /// };
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// let disposed = AtomicBool::new(false);
    /// let _disposal = SendBoxedDisposal::new(CallbackDisposal::new(move || {
    ///     disposed.store(true, Ordering::SeqCst)
    /// }));
    /// ```
    SendBoxedDisposal,
    Send,
    Sync
);
