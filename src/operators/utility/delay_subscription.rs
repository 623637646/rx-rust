//! Subscribes to the source after a delay.
//!
//! The [`DelaySubscription`] operator, behind
//! [`ObservableExt::delay_subscription`](crate::observable::ObservableExt::delay_subscription).

use crate::{
    delegate_disposal,
    disposable::{
        Disposable, chain_disposal::ChainDisposal, dispose_on_drop::DisposeOnDrop,
        replaceable_disposal::ReplaceableDisposal,
    },
    observable::{JoinedSchedulerModeOf, Observable, ObservableTypes},
    observer::Observer,
    scheduler::{OnceContext, Scheduler, SchedulerTypes, Task},
    thread_mode::ThreadMode,
};
use educe::Educe;
use std::time::Duration;

/// Subscribes to the source only once a span of time has passed, on a scheduler.
/// See <https://reactivex.io/documentation/operators/delay.html> (`delaySubscription`).
///
/// Where [`Delay`](crate::operators::utility::delay::Delay) subscribes at once and shifts every
/// item, this shifts the subscription itself: a cold source starts later, and a hot one is joined
/// later, so what it emits in the meantime is not seen. A disposal before the delay is over
/// cancels the subscription, which then never happens.
///
/// The source is subscribed from a task of `scheduler`, so the mode joins the source's and the
/// scheduler's. A [`SubscribeOn`](crate::operators::utility::subscribe_on::SubscribeOn) is this
/// operator with no delay; its documentation shows what the joined mode means.
///
/// It is also what a [`Retry`](crate::operators::error_handling::retry::Retry) with a back-off
/// retries with; see its documentation.
///
/// # Examples
/// ```rust
/// use rx_rust::{
///     observable::ObservableExt,
///     observer::Termination,
///     operators::{creating::just::Just, utility::delay_subscription::DelaySubscription},
///     scheduler::virtual_time::VirtualTime,
///     thread_mode::mutable::{MutableExt, MutableHelper},
/// };
/// use std::{sync::{Arc, Mutex}, time::Duration};
///
/// let time = VirtualTime::new();
/// let values = Arc::new(Mutex::new(Vec::new()));
/// let values_observer = values.clone();
///
/// let _subscription =
///     DelaySubscription::new(Just::new(1), Duration::from_millis(5), time.scheduler())
///         .subscribe_with_callback(
///             move |value| values_observer.with_mut(|values| values.push(value)),
///             |termination| assert_eq!(termination, Termination::Completed),
///         );
///
/// time.advance_by(Duration::from_millis(4));
/// assert!(values.with_ref(Vec::is_empty)); // Not subscribed yet.
/// time.advance_by(Duration::from_millis(1));
/// assert_eq!(values.clone_value(), [1]);
/// ```
#[derive(Educe)]
#[educe(Debug, Clone)]
pub struct DelaySubscription<OE, S> {
    source: OE,
    /// How long the task waits before it subscribes: `None` only for a
    /// [`SubscribeOn`](crate::operators::utility::subscribe_on::SubscribeOn), whose task runs at
    /// once.
    delay: Option<Duration>,
    scheduler: S,
}

impl<OE, S> DelaySubscription<OE, S> {
    /// Creates a [`DelaySubscription`] over `source`;
    /// [`ObservableExt::delay_subscription`](crate::observable::ObservableExt::delay_subscription)
    /// is the fluent form.
    pub fn new(source: OE, delay: Duration, scheduler: S) -> Self {
        Self {
            source,
            delay: Some(delay),
            scheduler,
        }
    }

    /// A [`DelaySubscription`] whose task subscribes as soon as it runs, what a
    /// [`SubscribeOn`](crate::operators::utility::subscribe_on::SubscribeOn) is.
    pub(crate) fn immediate(source: OE, scheduler: S) -> Self {
        Self {
            source,
            delay: None,
            scheduler,
        }
    }
}

delegate_disposal!(
    Disposal<M, SD, D>,
    ChainDisposal<SD, ReplaceableDisposal<M, D>>,
    where M: ThreadMode, D: Disposable
);

/// The slot the task puts the source's subscription into once it has subscribed.
type UpstreamSlot<OE, S> =
    ReplaceableDisposal<JoinedSchedulerModeOf<OE, S>, <OE as ObservableTypes>::Disposal>;

/// The task of a [`DelaySubscription`]: the source, the observer, and where to put the
/// subscription.
pub(crate) type DelaySubscriptionTask<OE, OR, S> = OnceContext<(OE, OR, UpstreamSlot<OE, S>)>;

impl<T, E, OE, S> ObservableTypes for DelaySubscription<OE, S>
where
    OE: ObservableTypes<Item = T, Error = E>,
    S: SchedulerTypes,
{
    type Item = T;
    type Error = E;
    /// Relative to the thread that subscribes, the events come from the scheduler's thread, where
    /// the subscription is moved, and the source may move them again, so the mode is both joined.
    type Mode = JoinedSchedulerModeOf<OE, S>;
    /// First the task that subscribes, then the subscription it made.
    type Disposal = Disposal<JoinedSchedulerModeOf<OE, S>, S::Disposal, OE::Disposal>;
}

impl<T, E, OE, S, OR> Observable<OR> for DelaySubscription<OE, S>
where
    OR: Observer<T, E>,
    OE: Observable<OR, Item = T, Error = E>,
    S: Scheduler<DelaySubscriptionTask<OE, OR, S>>,
{
    fn subscribe(self, observer: OR) -> DisposeOnDrop<Self::Disposal> {
        // The subscription happens later, and the disposal may come first: the slot then hands
        // the subscription back to be disposed at once.
        let upstream_slot = UpstreamSlot::<OE, S>::default();
        let task = Task::once(
            (self.source, observer, upstream_slot.clone()),
            |(source, observer, upstream_slot)| {
                upstream_slot.replace_with(|| source.subscribe(observer));
            },
        );
        let disposal = self.scheduler.run_task(task, self.delay);
        disposal.then(upstream_slot).map_inner_into()
    }
}
