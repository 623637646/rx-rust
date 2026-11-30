//! Subscribes to the source on a scheduler.
//!
//! The [`SubscribeOn`] operator, behind
//! [`ObservableExt::subscribe_on`](crate::observable::ObservableExt::subscribe_on).

use crate::{
    disposable::dispose_on_drop::DisposeOnDrop,
    observable::{JoinedSchedulerModeOf, Observable, ObservableTypes},
    observer::Observer,
    operators::utility::delay_subscription::{self, DelaySubscription, DelaySubscriptionTask},
    scheduler::{Scheduler, SchedulerTypes},
};
use educe::Educe;

/// Specifies the `Scheduler` on which an observer will subscribe to this observable.
/// See <https://reactivex.io/documentation/operators/subscribeon.html>
///
/// It is a [`DelaySubscription`] with no delay: its task subscribes as soon as it runs.
///
/// # Examples
/// ```rust
/// # #[cfg(not(feature = "tokio-scheduler"))]
/// # fn main() {}
/// # #[cfg(feature = "tokio-scheduler")]
/// #[tokio::main]
/// async fn main() {
///     use rx_rust::{
///         observable::ObservableExt,
///         operators::{creating::from_iter::FromIter, utility::subscribe_on::SubscribeOn},
///         scheduler::runtime::tokio::TokioScheduler,
///     };
///     use futures::StreamExt;
///
///     let values = SubscribeOn::new(FromIter::new([1, 2, 3]), TokioScheduler::current())
///         .into_stream()
///         .collect::<Vec<_>>()
///         .await;
///     assert_eq!(values, [1, 2, 3]);
/// }
/// ```
///
/// The whole source is subscribed from a task of `scheduler`, together with the schedulers its
/// own operators hold. A `Local` one among them is bound to the thread it was made on, so moving
/// the subscription to a `Shared` scheduler is refused at compile time:
///
/// ```compile_fail
/// use rx_rust::{
///     observable::ObservableExt, operators::creating::just::Just,
///     scheduler::runtime::tokio::{TokioLocalScheduler, TokioScheduler},
/// };
/// use std::time::Duration;
///
/// let _subscription = Just::new(1)
///     .delay(Duration::from_millis(5), TokioLocalScheduler::ambient())
///     .subscribe_on(TokioScheduler::current())
///     .subscribe_with_callback(|_| {}, |_| {});
/// ```
///
/// A `Shared` one moves with it:
///
/// ```no_run
/// use rx_rust::{
///     observable::ObservableExt, operators::creating::just::Just,
///     scheduler::runtime::tokio::{TokioLocalScheduler, TokioScheduler},
/// };
/// use std::time::Duration;
///
/// let _subscription = Just::new(1)
///     .delay(Duration::from_millis(5), TokioScheduler::current())
///     .subscribe_on(TokioScheduler::current())
///     .subscribe_with_callback(|_| {}, |_| {});
/// ```
///
/// The events then come from `scheduler`'s thread even when the source emits synchronously, so the
/// mode of a `SubscribeOn` joins the source's and the scheduler's. Merged with a source that emits
/// on the subscribing thread, it therefore makes the merge `Shared`, whose state both threads
/// reach:
///
/// ```no_run
/// use rx_rust::{
///     observable::ObservableExt, operators::creating::just::Just,
///     scheduler::runtime::tokio::TokioScheduler,
/// };
///
/// let _subscription = Just::new(1)
///     .subscribe_on(TokioScheduler::current())
///     .merge(Just::new(2))
///     .subscribe_with_callback(|_| {}, |_| {});
/// ```
#[derive(Educe)]
#[educe(Debug, Clone)]
pub struct SubscribeOn<OE, S> {
    source: OE,
    scheduler: S,
}

impl<OE, S> SubscribeOn<OE, S> {
    /// Creates a [`SubscribeOn`] over `source`;
    /// [`ObservableExt::subscribe_on`](crate::observable::ObservableExt::subscribe_on) is the
    /// fluent form.
    pub fn new(source: OE, scheduler: S) -> Self {
        Self { source, scheduler }
    }
}

impl<T, E, OE, S> ObservableTypes for SubscribeOn<OE, S>
where
    OE: ObservableTypes<Item = T, Error = E>,
    S: SchedulerTypes,
{
    type Item = T;
    type Error = E;
    /// The mode of the [`DelaySubscription`] it is, which joins the source's and the scheduler's.
    ///
    /// It is not the source's mode alone: `Just.subscribe_on(pool).merge(Just)` would then
    /// share the state of `merge` through an `Rc`, which both the pool's thread and the subscribing
    /// one reach.
    type Mode = JoinedSchedulerModeOf<OE, S>;
    /// The disposal of the [`DelaySubscription`] it is, with no delay.
    type Disposal =
        delay_subscription::Disposal<JoinedSchedulerModeOf<OE, S>, S::Disposal, OE::Disposal>;
}

impl<T, E, OE, S, OR> Observable<OR> for SubscribeOn<OE, S>
where
    OR: Observer<T, E>,
    OE: Observable<OR, Item = T, Error = E>,
    S: Scheduler<DelaySubscriptionTask<OE, OR, S>>,
{
    fn subscribe(self, observer: OR) -> DisposeOnDrop<Self::Disposal> {
        DelaySubscription::immediate(self.source, self.scheduler).subscribe(observer)
    }
}
