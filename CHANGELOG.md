# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [4.0.0] - 2026-11-30

### Migrating from 3.x

What a program meets as it upgrades. Every breaking change is under Changed and Removed; most
only affect code that writes out an operator's `Disposal` type or writes its own operators.

3.x | 4.0
--- | ---
`hook_on_next(\|o: &mut dyn Observer<T, E>, v\| …)`, a closure that annotates its observer | `hook_on_next_dyn(…)`, or `HookOnNext::new_dyn(…)`
`hook_on_next(\|o, v\| o.on_next(v))`, `Observer` not in scope | `use rx_rust::observer::Observer;`
`HookOnNext::new::<T, E>(…)` | `HookOnNext::new(…)`, or `HookOnNext::new::<OR>(…)`
`Distinct<OE, fn(&T) -> T>`, `DistinctUntilChanged<OE, fn(&T) -> T>` | `Distinct<OE>`, `DistinctUntilChanged<OE>`
`SendBoxedDisposal::new(d)`, `d.into_send_boxed()`, `d` `Send` but not `Sync` | make `d` `Sync` (its state under a `Mutex`), or `BoxedDisposal::new(d)`
`subscribe_on::Disposal<M, SD, D>` | `delay_subscription::Disposal<M, SD, D>`
`Merge<S, Unlimited>`, `ConcatEager<S, Unlimited>` | `Merge<S>`, `ConcatEager<S>` (or `Merge<S, ()>`)
`subscribe_with_auto_dispose_on_termination::DisposalOf<OE>` | a `Disposal` of the operator's own, `delegate_disposal!` over `subscribe_with_auto_dispose_on_termination::Disposal<OE::Mode, OE::Disposal>`
`join::DisposalOf<OE, OE2, DL, DR>`, `join::ModeOf<…>` | `<Join<…> as ObservableTypes>::Disposal`, `::Mode`
`either_observable::Disposal<D1, D2>` | `EitherDisposal<D1, D2>`

### Added

- `ObservableExt::hook_on_next_dyn` and `HookOnNext::new_dyn`: the form of `hook_on_next` whose
  callback gets the downstream observer as a `&mut dyn Observer`, so that it subscribes any
  observer. It allocates nothing.

### Changed

- **Breaking:** `hook_on_next` hands its callback an `Emitter`, the downstream observer itself,
  instead of a `&mut dyn Observer`: the call is static and inlines into the operator, where a
  vtable stood on the path of every item. `HookOnNext` gains a `const DYN: bool = false`
  parameter, and `HookOnNext::new` takes the observer type `OR` as its type parameter instead of
  `T, E`. A closure that leaves its parameters unannotated is unaffected, except that calling a
  method on the observer needs `Observer` in scope. One that annotates the observer as
  `&mut dyn Observer<T, E>` moves to `hook_on_next_dyn`.
- **Breaking:** `SendBoxedDisposal` boxes a `dyn ErasedDisposable + Send + Sync`: its `new`,
  `DisposableExt::into_send_boxed` and the subscription of `SendBoxedObservable` and
  `SendCloneableBoxedObservable` ask `Sync` of the disposal too. A subscription is what a program
  stores, often where `Sync` is required — a static, a framework's shared state — and every
  disposal of the `Shared` mode already is. See `docs/decisions/0017-sync-erased-disposal.md`.
- **Breaking:** `distinct` and `distinct_until_changed` without a key selector are forms of their
  own: `Distinct<OE>` and `DistinctUntilChanged<OE>` (`F` defaults to `()`) instead of
  `Distinct<OE, fn(&T) -> T>`. They no longer pass every item through a function pointer that
  clones it: `distinct` keeps the items themselves, and `distinct_until_changed` compares them
  with `PartialEq` and clones only those it emits. Their fluent methods no longer ask
  `Item: Clone`; the `Observable` impls ask what they need (`Clone + Eq + Hash`,
  `Clone + PartialEq`).
- **Breaking:** an operator's `Disposal` is its own unless no other implementation would change
  it — one passed through from its source, that of the operator it is by definition, or one that
  is what the observable is — so that rewriting an operator no longer changes its public type:
  - `single`, `element_at`, `take_while`, `contains`, `all` and `dematerialize` each have a
    `Disposal<M, D>` of their own instead of
    `subscribe_with_auto_dispose_on_termination::Disposal`, and `first`, which is
    `element_at(0)`, takes `element_at::Disposal`;
  - `join` and `group_join` each have a `Disposal` of their own instead of re-exporting the
    machinery's;
  - `buffer_with_time` has a `Disposal` of its own instead of
    `buffer_with_time_and_shift::Disposal`;
  - `subscribe_on`, which is `delay_subscription` with no delay, takes
    `delay_subscription::Disposal`;
  - `EitherObservable`'s is `EitherDisposal` itself, not a delegate around it;
  - the disposals of `zip` and `with_latest_from` are parameterized by what the operator's types
    decide: `zip::Disposal<M, T, E, D>` (the queues come from the item `T`) and
    `with_latest_from::Disposal<M, T, E, I, SL, D>` (the slots and the source's disposal, rather
    than the tuple of them).

  A program that only stores a subscription, or erases it, is unaffected.
- **Breaking:** the limit of a `Merge` or a `ConcatEager` with none is `()`, the default, instead
  of `Unlimited`; a limited one is still a `NonZeroUsize`.
- The `Disposal`s of `catch`, `switch_if_empty`, `observe_on`, `do_after_disposal` and the
  operators over an `Option` ask nothing of their inner disposal in their where-clause that the
  inner type does not ask itself.
- `last` keeps the one item it may emit in an `Option`, `ignore_elements` drops each item in its
  own observer, and a unicast subject takes its event constructor as an `impl FnOnce`.
- The buffer and window operators whose groups may overlap clone an item through a zero-sized
  type rather than through a `fn(&T) -> T`, so the clone is inlined — a copy for a `Copy`
  item — and the operators that never overlap compile no clone at all. No public signature
  changes for it.

### Removed

- **Breaking:** `subscribe_on::Disposal`. Use `delay_subscription::Disposal`.
- **Breaking:** `merge::Unlimited` and `concat_eager::Unlimited`. Use `()`.
- **Breaking:** `subscribe_with_auto_dispose_on_termination::DisposalOf`. An operator written
  outside the crate names its own `Disposal` with `delegate_disposal!`, as the example of
  `subscribe_with_context` now does.
- **Breaking:** `join::DisposalOf`, `join::ModeOf`, and the same in `group_join`.
- **Breaking:** `either_observable::Disposal`. `EitherObservable`'s disposal is `EitherDisposal`.
- **Breaking:** the re-exports of the observers and helper types of the operators built on shared
  machinery, none of which a program can build or needs to name — a bound goes on the operator,
  `BufferWithCount<OE>: Observable<OR>`: `SpanObserver` from `debounce`, `audit` and
  `throttle_latest`; `Bundles`, `Windows`, `Action`, `DelegateObserver` and the source, boundary,
  time and count observers and their aliases from the buffer and window operators;
  `DurationObserver`, `LeftObserver` and `RightObserver` from `join` and `group_join`; `Enqueue`,
  `Identity`, `Replace`, `Ignore`, `SourceObserver` and `InnerObserver` from the flattening
  operators; the reorder types from `concat_eager` and `concat_eager_all`. `merge` keeps a
  `#[doc(hidden)]` `MergeObserver`.
- The hidden `observable::CollectedCursor`, `SourceSet::CollectedCursor`, `TupleIndex`,
  `ListSlots`, `ReservationSlot`, `TupleSlots` and `IntoReversed` re-exports, which no public
  signature names.

## [3.0.0] - 2026-11-25

### Migrating from 2.x

The renames and moves most programs meet. Every breaking change is under Changed and Removed.

2.x | 3.0
--- | ---
`Flow::Continue`, `Flow::Stop`, `flow.is_stop()` | `Flow::Continue(())`, `Flow::Break(())`, `flow.is_break()`
`a.merge_with(b)`, `a.concat_with(b)`, `a.amb_with(b)` | `a.merge(b)`, `a.concat(b)`, `a.amb(b)`
`Zip::new(a, b)`, and `CombineLatest`, `Merge`, `Concat` | `Zip::new((a, b))`
`Amb::new(list)` | `Amb::new_from_iter(list)`
`MergeAll::new_from_iter(list)`, `ConcatAll::new_from_iter(list)` | `Merge::new_from_iter(list)`, `Concat::new_from_iter(list)`
`Switch::new_from_iter(list)` | `Switch::new(FromIter::new(list).with_error_type())`
`Interval::with_initial_delay(delay, period, scheduler)` | `Interval::new(period, scheduler).initial_delay(delay)`
`Range::new(iterable)` | `FromIter::new(iterable)`, unless it is a range
`source.into_send_boxed()` on a `Shared` source | `source.into_boxed()`
`source.into_send_boxed()` on a `Local` source | `SendBoxedObservable::new(source)`
`a.take_until(subject)`, the subject's item type inferred as `()` | `PublishSubject::<(), _, _>::local()`
`OptionDisposal::some(d)`, `d.into_option()` | `Some(d)`
`observer::BoxedObserverExt` | `observer::boxed_observer::BoxedObserverExt`
`disposable::delegate_disposal!` | `rx_rust::delegate_disposal!`
`true` / `false` from a `Task::periodic` or `Task::from_stream_then` callback | `ControlFlow::Continue(())` / `ControlFlow::Break(())`
`context.update_flow(…)` | `context.update(…).flow()`

### Fixed

- The minimum `educe` is 0.8.1: the crate does not build with 0.8.0, which `educe = "0.8"` let a
  lock file select. The minimum `async-io` is 2.1, which `smol` already asks for.
- A context's update no longer runs once the termination of its stream is queued behind a running
  delivery. `merge_all` and `switch` could subscribe an inner observable whose events would all be
  rejected, and `SubscriptionContext::update_flow` could answer `Flow::Continue`, so that a source
  kept emitting into a stream that was over. See
  `docs/decisions/0015-no-update-behind-a-queued-termination.md`.
- `concat_all` and `concat_map` give the stream up when subscribing an inner observable panics,
  or disposing the one that completed, as `merge_all`, `switch` and `exhaust_all` do. The
  place of that inner observable used to stay taken: every later one waited in the queue, and the
  stream never completed.
- `average` switches to a running mean when finite values overflow its `f64` sum, preserving
  the existing summation and rounding for inputs whose sum stays in range.
- `ChainDisposal` disposes its second resource even if disposing the first panics.
- Observable stream adapters retain the caller's waker only while a poll is pending, releasing
  it when a value, an error or the end of the stream is returned.
- `buffer_with_time` and `buffer_with_time_or_count` keep their subscription-time deadlines when
  subscribing to the source or starting the scheduler task takes time.
- Operators that subscribe two sources, or a source and a timer, skip the second subscription
  once their result stream is over while they are being assembled: a source that terminates as it
  is subscribed, a notifier that fires at once, a downstream answering `Flow::Break(())`, or the first
  window of `window` being refused.
- `Task::periodic` waits for its anchor before its first step, even without an initial delay.
- `observe_on` no longer delivers an error after the subscription is disposed by the drop of a
  value that error preempts.

### Added

- `join` combines every item of two sources whose windows overlap, a window staying open until the
  observable that its duration selector returns emits or completes. `group_join` pairs every item
  of the left source with an observable of the right items that overlap it.
- `filter_map`, `pairwise` and `single` filter optional mapping results, emit adjacent pairs,
  and require exactly one source item, respectively.
- `buffer_with_count_and_skip` and `window_with_count_and_skip` support overlapping groups and
  gaps; `with_latest_from` combines primary emissions with the latest auxiliary values, and
  `switch_if_empty` subscribes a fallback after an empty completion.
- `buffer_with_time_and_shift` and `window_with_time_and_shift` open groups at fixed intervals.
  Groups overlap when the interval is shorter than their duration and leave gaps when it is longer.
- `stop_on_disposal` delivers nothing more to its observer once the subscription is disposed and
  answers `Flow::Break(())` from then on. A disposal alone does not stop an operator that sends
  several notifications for one event of its source — the replay and the completion of
  `take_last`, the last bundle of `buffer_with_count` — so this is for a subscription that may be
  disposed from inside one of its notifications by something that cannot answer `Flow::Break(())`.
- `audit` emits the latest item of each source-triggered time span, `delay_subscription` defers
  subscribing on a scheduler, and `do_finally` runs cleanup once the stream ends for any reason.
- `throttle_latest` emits an item at once, then, while items keep coming, the latest one at the
  end of each time span: a leading- and trailing-edge throttle.
- `CombineLatest`, `Zip`, `Merge` and `Concat` accept tuples of one to eight sources and expose
  `new_from_iter` for runtime-sized inputs. `Concat` pulls from an iterator one source at a time.
- `max_concurrency(n)` limits concurrent subscriptions in `Merge`, `MergeAll` and `FlatMap`.
- `concat_eager`, `concat_eager_all` and `concat_eager_map` subscribe to sources concurrently
  and emit their values in source order. Values from a later source are buffered without a size
  limit while they wait for their turn. Each operator supports `max_concurrency(n)`.
- `exhaust_all` ignores inner observables that arrive while one is active. `exhaust_map`
  also skips the selector for those emissions.
- `ForkJoin` emits the last value from each source once all sources complete with at least one
  value. Use `ForkJoin::new((a, b, ...))` or `ForkJoin::new_from_iter(list)`, and
  `a.fork_join(b)` for two sources.
- `operators::creating::from_stream_acked::FromStreamAcked` and
  `from_try_stream_acked::FromTryStreamAcked` convert a stream as `FromStream` and `FromTryStream`
  do, but send each item with a `StreamAck`, and poll the stream only while they hold a permit:
  one by default, `permits(n)` for `n`. Dropping a `StreamAck` gives its permit back, so a
  downstream that keeps it until the item is handled — asynchronously or not — sets the pace at
  which the stream is read: a large file read chunk by chunk, each chunk uploaded before the next
  is read. See `docs/decisions/0010-acknowledged-stream-sources.md`.
- `ObservableExt::hold(resource)` keeps a value for as long as the subscription to its source
  lasts, and drops it when the subscription ends. Holding a `StreamAck` in the observable made of
  an item, inside a `concat_map` or a `flat_map`, acknowledges the item once that observable has
  ended.
- `operators::utility::using::Using` is ReactiveX's `Using`: each subscription creates a
  resource, builds the observable from it, and drops it when the subscription ends — before the
  termination is delivered, so that a `retry` creates the next resource only once the previous one
  is gone. A resource factory that returns an `Err` ends the subscription with that error.
- `ObservableExt::repeat_source(callback)` is the operator form of ReactiveX's `Repeat`: after
  each completion it asks the callback for the next observable and subscribes to it, until the
  callback returns `None`, which completes downstream; an error is not repeated. Like `retry`, it
  repeats a source that completes as it is subscribed once that `subscribe` has returned, so the
  rounds take the stack of one subscription, and disposes each round before subscribing the next.
- `ObservableExt::window_with_time(time_span, scheduler)` and
  `window_with_time_or_count(count, time_span, scheduler)` are the windowed twins of
  `buffer_with_time` and `buffer_with_time_or_count`: the first window opens at the subscription
  and is completed one `time_span` later, at a fixed rate, and the second also completes a window
  as soon as it holds `count` items, which restarts the timer.
- `operators::combining::when::When` is ReactiveX's `And` / `Then` / `When`: over a tuple of up
  to eight sources, each of up to eight plans — `a.and(b).then(selector)`, up to eight sources —
  waits until every source of its pattern has an item, takes the first of each and emits what its selector makes of
  them. Plans may share a source, and an item goes to the first plan, in the order given, that it
  completes. A plan retires once one of its sources has completed with nothing queued; a source
  that no remaining plan uses is then disposed, or never subscribed, and the stream completes once
  every plan has retired. A pattern that names a source twice fails to build.
- `scheduler::Task::from_stream_acked_then`, with `scheduler::StreamAck` and
  `StreamAckedThenContext`: the task behind the two sources, public like `from_stream_then`, for
  operators written outside the crate.
- `utils::subscribe_with_context::subscribe_with_context_two_steps`, with `TwoStepsContext` and
  `TwoStepsDisposal`: subscribes an operator's two sources — or its source and its scheduler
  task — in order, skips the second one once the stream is already over, and disposes them in the
  opposite order. Public like `subscribe_with_context`, for operators written outside the crate.
- `SubscriptionContext::is_active` answers whether the stream is still running — not stopped, and
  no termination queued. An operator assembling its subscription
  in more steps than two, or in an order of its own, asks before a step whose side effects a
  stream that is already over has no use for.
- `examples/large_file.rs`: a file read chunk by chunk, each chunk uploaded before the next is
  read.
- Operators are found by the names they have in other ReactiveX libraries and in Rust's iterators
  and streams (`tap`, `merge_map`, `race`, `dedup`, …), as `#[doc(alias)]`s, and by what they do,
  in the tables of the `operators` module. Each operator's module now starts with what it does.

### Changed

- **Breaking:** the notifier of `take_until`, `skip_until`, `sample`, `buffer` and `window` may emit
  items of any type, which are ignored, so `Empty` and `Never` are notifiers too, and
  `.map(|_| ())` is no longer needed. A notifier whose item type was inferred from the former `()`
  must now state it: `PublishSubject::<(), _, _>::local()`.
- **Breaking:** `Option<D>` is a `Disposable` itself, which disposes the disposal it holds, if any.
  It replaces `OptionDisposal<D>`.
- **Breaking:** `debug::Disposal` no longer names the item and error types:
  `Disposal<D, C, F, T, E>` is now `Disposal<D, C, F>`. A subscription to borrowed items is no
  longer tied to their lifetime by `debug`.
- **Breaking:** the initial delay of an `Interval` is a method instead of a constructor. Replace
  `Interval::with_initial_delay(initial_delay, period, scheduler)` with
  `Interval::new(period, scheduler).initial_delay(initial_delay)`.
- **Breaking:** subscribing to `Range` requires an input that implements both `IntoIterator` and
  `RangeBounds`, such as `1..4`, `1..=3` or `1..`. Use `FromIter::new(values)` for other iterables.
- **Breaking:** `Flow` is an alias of the standard `ControlFlow<()>`, so that a flow forwards with
  `?` and drives `Iterator::try_for_each`. Replace `Flow::Continue` with `Flow::Continue(())`,
  `Flow::Stop` with `Flow::Break(())` and `is_stop()` with `is_break()`. To import the variants
  directly, use `std::ops::ControlFlow::{Break, Continue}`. Callbacks passed to `Task::periodic`,
  `Task::from_stream_then` and `Task::from_stream_acked_then` now return `ControlFlow<()>`.
  Replace `true` with `ControlFlow::Continue(())` and `false` with `ControlFlow::Break(())`.
  An observer's `on_next` already returns this type.
- **Breaking:** `BoxedObserverExt` moved to `observer::boxed_observer`, next to the boxes it makes.
  Import it from there instead of from `observer`.
- **Breaking:** `delegate_disposal!` is no longer re-exported by `disposable`. Import it from the
  crate root, `rx_rust::delegate_disposal`.
- **Breaking:** the disposals of `BufferWithTime` and `WindowWithCount` are
  `buffer_with_time_and_shift::Disposal` and `window_with_count_and_skip::Disposal`, those of the
  operators they are built on.
- **Breaking:** `into_boxed` and `into_cloneable_boxed` erase an observable into the box its mode
  picks (`BoxedObservableMode`): `BoxedObservable` / `CloneableBoxedObservable` for `Local`,
  `SendBoxedObservable` / `SendCloneableBoxedObservable` for `Shared`
  (`docs/decisions/0002-observable-types-and-thread-mode.md`, point 8). Replace
  `into_send_boxed` / `into_send_cloneable_boxed` on a `Shared` source with `into_boxed` /
  `into_cloneable_boxed`; on a `Local` one, with `SendBoxedObservable::new(source)` /
  `SendCloneableBoxedObservable::new(source)`, or `into_shared()` in front. A `Shared` source
  that is not `Send` goes into `BoxedObservable::new`.
- **Breaking for specialized schedulers:** `buffer_with_time` and `window_with_time` use the
  task context of their time-and-shift counterparts. A custom scheduler that only implements
  `Scheduler<PeriodicContext<C>>` needs a generic `Scheduler<C>` implementation for these operators.
- **Breaking:** `CombineLatest::new`, `Zip::new`, `Merge::new` and `Concat::new` now take a tuple.
  Migrate `Operator::new(a, b)` to `Operator::new((a, b))` and explicit type annotations from
  `Operator<A, B>` to `Operator<(A, B)>`. For iterator-based races, use
  `Amb::new_from_iter(list)` in place of `Amb::new(list)`.
- **Breaking:** `merge_all`, `concat_all`, `switch` and their mapping forms
  are built on one state machine (`docs/decisions/0013-one-flattening-machine.md`). The combining
  modules now expose the hidden `SourceObserver` and `InnerObserver` types, and
  `concat_all::Disposal` is gone: `ConcatAll` and `ConcatMap` have the `merge_all::Disposal` of
  the `MergeAll` they are. `ConcatMap` and `SwitchMap` no longer subscribe their source with a
  `MapObserver`.
- A flattening operator holds an inner observable's place until the inner completes and its
  `subscribe` call has returned. Then it can subscribe queued work or complete the stream.
- **Breaking:** `ObservableExt::merge_with`, `amb_with` and `concat_with` are renamed `merge`,
  `amb` and `concat`, as `zip` and `combine_latest` are named: no method that combines `self` with
  another observable has a `_with` suffix.
- **Breaking:** `ThreadMode::Flag` can only be raised. It is `thread_mode::mutable::LocalFlag` or
  `SharedFlag` instead of `Rc<Cell<bool>>` / `Arc<AtomicBool>`, reached through the new
  `RaiseOnlyFlag` trait — `raise()` and `is_raised()` — so a flag seen raised stays raised. The
  trait is sealed: `LocalFlag` and `SharedFlag` are its only implementations. A state that
  turns back belongs under the lock of `ThreadMode::Ptr`.
- `scheduler::drive` accepts a `sleep` whose future resolves to anything, not only to `()`; what
  it resolves to is ignored, only its completion counts. A runtime timer that answers a value —
  smol's `Timer::after`, which resolves to an `Instant` — is handed over as it is, instead of
  being wrapped in a future of its own.
- The `ObservableTypes` impls of the operators carry only the bounds their `Item`, `Error`, `Mode`
  and `Disposal` need. `Scan`'s `T: Clone`, `Filter`'s `F: FnMut(&T) -> bool` and 37 more are
  gone, so naming an operator's types no longer asks a caller that reads `OE::Item` alone to
  prove them. The `Observable` impls and the fluent methods still check them, where a mismatch is
  now reported: on subscription rather than on the type.
- **Breaking:** `utils::serialized_delivery` is no longer public: `SerializedDelivery` and
  `DeliveryStop` are the machinery `subscribe_with_context` and the subjects are made of, and an
  operator written outside the crate gets the same serialized delivery from a
  `SubscriptionContext`. What a context's update takes and answers — `UpdateOutcome`, `Updated`,
  `DropUndecided` and `DropDecided` — moved to `utils::subscribe_with_context`.
- **Breaking:** `SubscriptionContext::update` answers an `Updated<R>` — `Ran { result, flow }`, or
  `Ended` when the context had stopped or a termination was already queued, the callback not being
  run — instead of `Result<R, DeliveryStopped>`, and `update_flow` is gone: `.flow()` is what an
  `on_next` answers, `.result()` the result of the callback, as an `Option`. A model that stops its
  caller, an inner observable that has been superseded say, calls `UpdateOutcome::answering_stop`
  instead of returning a `Flow` as its result. `DeliveryStopped` is removed.
- `observe_on` delivers each value without taking the lock of its queue, which the source pushes
  the next values through: a flag raised with the lock, as the subscription is disposed or an
  error queued, tells the task when it must look before the next value.
- The operators built on `subscribe_with_context` and the subjects take the lock of their queue
  once per batch of the values queued meanwhile — by other threads, or from inside a
  notification — rather than once per value, and deliver the batch without it, reading a flag
  raised with the lock as the subscription is disposed. The values of a batch left undelivered,
  as the subscription is disposed or the downstream stops, are now dropped after the operator's
  sources and its downstream observer are released rather than before.
- An observer that is released without a termination is dropped before the values it will never
  see: the items left of a replay of `ReplaySubject` or of a unicast subject, those left of
  `take_last`, and the open bundle of `buffer_with_count`. It is dropped after the resource of
  `using`, and after the stream or the future of a `Task`, whether or not the task has run.
- A unicast subject replays the events buffered before its subscription in batches, taking the
  lock of its pipe once per batch of the values queued meanwhile rather than once per value.
- A unicast sender releases the shared pipe state once it takes over the observer and the
  subscribing call returns, instead of retaining that allocation until the sender is dropped.
- `observe_on` starts its task before it subscribes to the source. On a scheduler running beside
  the subscribing thread, the values a synchronous source sends as it is subscribed are delivered
  meanwhile, and a downstream that stops — a `take(1)` — stops the source before its subscription
  returns, rather than after it has sent everything, which an infinite iterator never did. If the
  source's subscription panics, the downstream observer is now released when the scheduler drops
  the cancelled task, not as the subscription unwinds.

### Removed

- **Breaking:** `disposable::option_disposal` and `DisposableExt::into_option`. Write `Some(d)` and
  `None`.
- **Breaking:** `ObservableExt::into_send_boxed`, `into_send_cloneable_boxed` and the four `_for` methods
  (`into_boxed_for`, …). `into_boxed` covers the first two through the mode; the `For` types
  keep their constructors, `BoxedObservableFor::new(source)`, whose observer type is inferred
  from the first subscription.
- **Breaking:** `Switch::new_from_iter`. Use
  `Switch::new(FromIter::new(list).with_error_type())` to switch over an iterator of observables.
- **Breaking:** `MergeAll::new_from_iter` and `ConcatAll::new_from_iter`. They merged and
  concatenated a list of observables as `Merge::new_from_iter` and `Concat::new_from_iter` do,
  which are the list forms of `merge` and `concat`; `MergeAll` and `ConcatAll` keep `new`, over
  an observable of observables.
- **Breaking:** `thread_mode::mutable::MutableBoolHelper`. It read and wrote the flag of either
  mode as a `bool`, which a flag no longer offers; an `AtomicBool` or a `Cell<bool>` of your own
  is read and written with its own methods.

## [2.0.1] - 2026-10-28

### Added

- `examples/`: runnable programs, from the first steps to common scenarios — `basics`, `subject`,
  `search_as_you_type`, `retry`, `virtual_time` and `form_validation` — each run with
  `cargo run --example <name>` and listed in the README.
- `docs/stream-comparison.md`: when to reach for an observable rather than a `Stream`, with the
  same program written both ways, and how the two convert into each other. The README links it.

### Changed

- The examples in the documentation write only the type arguments that inference cannot reach.

## [2.0.0] - 2026-10-27

### Added

- `ConnectableController::reset_on_error(bool)` / `reset_on_complete(bool)` and
  `RefCount::reset_on_ref_count_zero(bool)` choose when the subject of a connectable is reset: when
  its source fails, when it completes, and when the last subscriber of a ref count leaves. All
  three reset by default; `reset_on_complete(false)` keeps a completed subject, so that a late
  subscriber still gets what it replays and the source is not connected again — nor kept alive by
  that subscriber, which holds only the subject — and `reset_on_ref_count_zero(false)` keeps the
  source connected without subscribers. See
  `docs/decisions/0007-a-subject-per-round.md`.
- `ObservableExt::publish_behavior(initial_value)` and
  `ObservableExt::share_behavior(initial_value)` multicast through a `BehaviorSubject`, so every
  subscriber receives the current value — the
  initial one until the source emits — before what follows it. They complete the set next to
  `publish` / `share` (`PublishSubject`), `publish_last` / `share_last` (`AsyncSubject`) and
  `replay` / `share_replay` (`ReplaySubject`), and
  `subject::behavior_subject::BehaviorSubjectOf<'or, OE>` names the subject they build, as the
  other three subjects' `…Of` aliases do.
- `Debug` for `disposable::chain_disposal::ChainDisposal`, for the disposal types
  `delegate_disposal!` generates, whenever the disposal inside them is `Debug`, and for the
  schedulers' own disposals (`TokioDisposal`, `SmolDisposal`, `FuturesDisposal`,
  `VirtualTimeDisposal`), so that the `DisposeOnDrop` a `subscribe` or a `run_task` returns can be
  printed whatever it is built of. `ChainDisposal` is `Clone` as well, when both of its sides are.
- `scheduler::TaskHandler<TC, P>`, the `fn` type of a task's handler, is public: it is what
  `Task::new` and `Task::with_pinned` take, and its documentation states what the handler must do
  with the waker in `cx` and that the `Instant` is the scheduler's time, not `Instant::now()`.
- `observable::JoinedModeOf<A, B>`, the mode of an operator with two sources. It is an alias, so
  every type it names is unchanged.
- The other aliases for the shapes the crate's operators spell out are public as well, so that a
  caller can write the name a signature uses, and an operator written outside the crate the same
  shorthand: `observable::ChainDisposalOf<A, B>`, the disposals of the two sources `A` and `B`
  chained, `A`'s disposed first, as `merge`, `zip` and the other two-source operators chain them;
  `observable::JoinedSchedulerModeOf<OE, S>`, the `Mode` of `delay`, `debounce`, `timeout`,
  `subscribe_on`, `buffer_with_time` and `buffer_with_time_or_count`;
  `observable::ChainSchedulerDisposalOf<S, OE>`, the disposal of a task on `S` chained before that
  of the source `OE`, as the context of `delay` and `debounce` owns it;
  `observable::BoxedObserverOf<'a, OE>`, the observer the callback of
  `hook_on_subscription_boxed` gets; `utils::subscribe_with_auto_dispose_on_termination::ObserverOf`
  and `DisposalOf`, the observer and the `Disposal` of an operator built on that helper, as `take`
  and `first` are; and `operators::others::debug::DebugPrintCallback<C, T, E>`, the callback type
  of `debug_to_stdout`. They are aliases, so every type they name is unchanged.
- `scheduler::Clock`, `SystemClock` and `virtual_time::VirtualClock`: a handle on a scheduler's
  clock that can go where the scheduler cannot, such as a background producer feeding a local
  scheduler.
- `Next::PendingUntil(instant)`: a task waits for its waker or for the instant, whichever
  comes first. `drive` and `VirtualTime` support it.
- `Task::wakeable(state, step)` returns a task and the `TaskWaker` that wakes it from outside,
  from another thread than the scheduler's in the `Shared` mode: the task registers its waker
  before each step, so no wake is lost, and dropping the `TaskWaker` tells the task that nothing
  will wake it anymore. `WakeableContext` is its state type.
- `scheduler::virtual_time`: `VirtualTime`, a clock that a test moves forward with `advance_by`,
  and its `VirtualTimeScheduler`, which queues the tasks and runs them, on the calling thread, at
  the instants they are due; `VirtualTime::clock` is the virtual clock alone. Time-based tests
  become exact, synchronous and instant.
- `SchedulerTypes::clock`, the scheduler's `Clock` (`SystemClock` for the built-in schedulers).
  Every operator that measures time reads it there, so that a scheduler with a clock of its own,
  such as `VirtualTimeScheduler` (`VirtualClock`), drives the deadlines and timestamps of the
  operators it is given.
- `ObservableExt::into_shared` (`operators::others::into_shared::IntoShared`) declares an
  observable `Shared`, so that a `Local` source such as `Just` erases into the same type as a
  `Shared` one.
- `Debug` for the public types that lacked it: `thread_mode::{Local, Shared}`,
  `observer::emitter::Emitter`, `scheduler::{Task, Stepper}`, the `UnicastSender`,
  `UnicastObservable`, `BoxedUnicastObservable` and `Disposal` of `subject::unicast_subject`, the
  disposals of `amb` and `debug`, and `utils::serialized_delivery::{DropUndecided, DropDecided}`.
  With the disposals, the `DisposeOnDrop` a `subscribe` returns can be printed for those operators
  too.
- `Debug` for the task states `scheduler::{OnceContext, PeriodicContext, FutureThenContext,
  StreamThenContext, WakeableContext}`, whatever state they carry, which is not printed.

### Changed

- **Breaking:** a connectable creates a new subject for each round instead of keeping one for its
  whole life. `ConnectableController::new` and `ObservableExt::multicast` take a context and a
  `fn(&mut C) -> S` subject factory instead of a subject — what the factory needs goes in the
  context, which is the third type parameter of `ConnectableController<OE, S, C = ()>` and
  `RefCount<OE, S, C = ()>` — and `observable()` returns a `MulticastObservable`, which joins the
  current subject, instead of a `SubjectObservable` pinned to one. `publish`, `publish_behavior`,
  `publish_last` and `replay` now require `Item` and `Error` to be `Clone`, since the controller
  stores the subject's mode pointer. A terminated source no longer leaves later subscribers with
  only the termination — they start a new round, with a new connection — and the current value of
  `share_behavior` or the buffer of `share_replay` no longer leaks into the next connection, so
  `share_replay` and `share_last` start over once the source terminates. The `reset_on_*` options
  above keep the previous behavior where it was wanted.
- **Breaking:** `observer::emitter::Emitter<OR, M>` is now `Emitter<M, OR>`, the mode first, like
  every other type that takes one (`ReplaceableDisposal<M, D>`, the operators' observers). The
  callbacks of `Create::local` / `shared` and of `hook_on_subscription` / `hook_on_termination`
  infer it, so only code naming the type itself changes.
- **Breaking:** disposal and adapter APIs now name their behavior explicitly:
  `disposable::shared_disposal::SharedDisposal` becomes
  `disposable::replaceable_disposal::ReplaceableDisposal`, with `replace_with` instead of
  `replace`. Its `D` is the inner disposal: the slot holds the `DisposeOnDrop<D>` that
  `replace_with`'s builder returns, as `subscribe` and `run_task` do, so dropping its last clone
  disposes it; `DisposeOnDrop::map_into` becomes `map_inner_into`. `Subject::terminated` becomes
  `termination`. The stream conversions are
  `into_stream_with_buffer` and `into_try_stream_with_buffer`. Debug printing uses
  `Debug::with_stdout` and `ObservableExt::debug_to_stdout` instead of
  `DefaultPrintType`, `new_default_print` and `debug_default_print`. The crate-private
  `utils::subscription_slot::SubscriptionSlot` becomes `utils::reservation_slot::ReservationSlot`.
  The stdout debug printer labels subscription events `Subscribed`.
- **Breaking:** `disposable::bound_drop_disposal::BoundDropDisposal` is now
  `disposable::dispose_on_drop::DisposeOnDrop`, and the `observable::Subscription` alias is
  removed. Observable and scheduler APIs return `DisposeOnDrop<D>` directly.
  `DisposableExt::into_subscription` becomes `into_dispose_on_drop`, and
  `preceded_by_bound` becomes `preceded_by_wrapped`; disposal behavior is unchanged.
- **Breaking:** `Interval` emits its first value one period after the subscription, as ReactiveX
  does, instead of at once. `Interval::new(period, scheduler)` replaces
  `Interval::new(period, scheduler, delay)`, and `Interval::with_initial_delay(initial_delay,
  period, scheduler)` takes an initial delay of its own. The former behavior is
  `Interval::with_initial_delay(Duration::ZERO, period, scheduler)` for `None`, and
  `with_initial_delay(delay, period, scheduler)` for `Some(delay)`. The old three-argument call no
  longer compiles, so no caller changes timing silently.
- **Breaking:** `buffer_with_time` and `buffer_with_time_or_count` (and `BufferWithTime::new`,
  `BufferWithTimeOrCount::new`) lose their `delay: Option<Duration>` argument and time their first
  bundle one `time_span` after the subscription, as ReactiveX does. With `None`, the first bundle
  used to be emitted at once, and so empty.
- **Breaking:** `throttle`, `timestamp` and `time_interval` take a `Clock`, not a scheduler, since
  they schedule nothing: `.throttle(span, scheduler.clock())`, `.timestamp(SystemClock)`,
  `.time_interval(time.clock())` on a `VirtualTime`. The operator is then `Send` whatever
  scheduler the clock comes from, and needs no runtime feature. The observer of `timeout` holds
  only the scheduler's `Clock`, so a local scheduler can time a background source.
- **Breaking:** `SchedulerTypes` requires `type Clock: Clock` and `fn clock(&self)`, the only
  source of its time: there is no `now` method on the scheduler, `scheduler.clock().now()` reads
  it. A custom scheduler on the system's clock adds `type Clock = SystemClock` and
  `fn clock(&self) -> SystemClock { SystemClock }`.
- **Breaking:** a task handler returns a `Next` (formerly `TaskState`) rather than a
  `Poll<TaskState>`, and so does `Stepper::step`: `Poll::Pending` is `Next::Pending`, and `Next::PendingUntil` is a
  `Pending` with a deadline. A handler that forwards a poll matches on it
  (`let Poll::Ready(output) = future.poll(cx) else { return Next::Pending };`). A scheduler
  that steps tasks itself handles the two new variants.
- **Breaking:** a task step is given the scheduler's time: `TaskHandler` takes a fourth argument,
  `now: Instant`, and so does `Stepper::step`. A `Next::SleepUntil` is an instant on that
  clock. `drive` takes the clock of the scheduler
  it runs for (`drive(task, delay, scheduler.clock(), sleep)`), whose time it passes to every
  step.
- A `delay` given to `Scheduler::run_task` that is too long for an `Instant` to represent never
  ends: the task is never started and is kept until it is disposed. Tokio's timer used to fire it
  after some thirty years.
- **Breaking:** `utils::pending_events::EventBatch` moved to `observer::EventBatch`, next to
  `Event` and `Termination`.
- **Breaking:** the crate-internal parts of `utils` are no longer public:
  `utils::id_generator`, `utils::on_panic`, `utils::pending_events` (`PendingEvents`),
  `utils::subscription_slot`, `utils::serialized_multicast` (`SerializedMulticast`, `Admission`,
  `MulticastDisposal`) and `utils::resubscribe` (`Resubscribe`). They appear in no public
  signature: the multicast is reached through the subjects it is made of, and the re-subscription
  through `retry` and `concat_all`. The helpers for writing an operator
  (`subscribe_with_context`, `subscribe_with_auto_dispose_on_termination`,
  `serialized_delivery`) stay public.
- The observer type each operator subscribes its source with (`MapObserver`, `FilterObserver`,
  `TakeObserver`, … — 75 of them) is `#[doc(hidden)]`. They remain `pub`, because the non-boxed
  `create`, `hook_on_subscription` and `hook_on_termination` hand the downstream observer to a
  user closure whose signature names the type, so this is a documentation change, not an API one:
  nothing that compiled before stops compiling. The crate now denies `missing_docs`, so a public
  item is either documented or hidden.
- **Breaking:** the MSRV is 1.89 (was 1.88), for educe 0.8 (was 0.6). educe 0.6 bounded a derived
  `Eq` by `PartialEq` only, which made `Termination<f64>`, `Event<f64, _>`, `EventBatch`,
  `DebugEvent` and `timeout::Error` `Eq` over a type that is not; they now require `Eq`.
- The derived `Debug` of erased types, subjects and internal handles prints the type's name only,
  instead of `std::any::type_name` with its path and type arguments.
- **Breaking:** `Observable<'or, T, E>` is split into `ObservableTypes`, with the associated types
  `Item`, `Error`, `Mode` and `Disposal`, and `Observable<OR>`, whose `subscribe` takes the
  observer type as a trait parameter. There is no `'or` lifetime anymore, and the disposal never
  names the observer. A custom observable implements both traits and names, in its bounds, the
  observer it subscribes its source with. See
  `docs/decisions/0002-observable-types-and-thread-mode.md`.
- **Breaking:** the thread mode is part of the type instead of a build setting. Every observable
  declares `Mode = thread_mode::Local` (`Rc<RefCell<_>>`, nothing needs to be `Send`) or
  `thread_mode::Shared` (`Arc<Mutex<_>>`); sources that can be either have `local` / `shared`
  constructors (`Create`, the subjects), and operators over several sources take the joined mode.
  `Send` is only required where a value crosses threads.
- **Breaking:** the `single-threaded` feature and `utils::types` (`Shared`, `Mutable`, `MaybeSend`,
  `MaybeSync`) are removed. All features are additive: the scheduler features can be enabled
  together, and `local-pool-scheduler` no longer excludes the others.
- **Breaking:** `Scheduler` is now `Scheduler<TC, P>` over `SchedulerTypes { Mode, Disposal }` and
  runs a nameable `Task` (a context, an optional future or stream, and a `fn` handler), built with
  `Task::new`, `with_pinned`, `once`, `periodic`, `wakeable`, `from_future_then` or
  `from_stream_then`. The closure-based `schedule`, `schedule_recursively`,
  `schedule_periodically`, `spawn_future` and `schedule_stream` are removed: the task's state
  carries what the closure captured (`scheduler.run_task(Task::once(state, |state| …), delay)`,
  `Task::periodic`, or `Task::new` for a step that decides when it runs next), and code that holds
  a concrete runtime's scheduler can spawn on that runtime directly. `sleep` is removed too: an
  operator schedules a task, and a test on `VirtualTime` advances its clock.
- **Breaking:** type erasure is explicit: `into_boxed` / `into_cloneable_boxed` erase without
  `Send`, `into_send_boxed` / `into_send_cloneable_boxed` (and `SendBoxedObserver`,
  `SendBoxedDisposal`) keep it, and `into_boxed_for` / `into_send_boxed_for` fix the observer type.
- **Breaking:** `Create::local` / `Create::shared` hand the builder an `Emitter`, the unboxed
  downstream observer (no allocation, static dispatch); such a `Create` subscribes one observer
  type only. The former behavior, a boxed observer and a `Create` that subscribes any observer, is
  `Create::local_boxed` / `Create::shared_boxed`. Both forms are one type,
  `Create<T, E, D, F, M, const BOXED: bool = false>`.
- **Breaking:** the lock helpers moved from `utils::mutable` to `thread_mode::mutable`, next to the
  modes that pick the locks; `thread_mode` depends on nothing else in the crate. The boxed observer
  of a mode is `ObserverMode::BoxedObserver`, and `IntoBoxedObserver` lives with it in
  `observer::boxed_observer`; box with `M::boxed(observer)` (was `observer.into_mode_boxed()`).
- **Breaking:** Tokio's multi-threaded scheduler is `TokioScheduler` instead of
  `tokio::runtime::Handle` itself: `TokioScheduler::current()` (or `Default`) takes the current
  runtime's handle, `try_current()` returns `None` outside of a runtime, and
  `from_handle(handle)` wraps a given one.
- **Breaking:** `SmolScheduler` is no longer a unit struct: `SmolScheduler::global()` (or
  `Default`) is the former value, and `SmolScheduler::from_executor(&executor)` runs on an
  `Executor` of your own.
- **Breaking:** the scheduler implementations moved under `scheduler::runtime`, one module per
  runtime: `scheduler::tokio_scheduler` is `scheduler::runtime::tokio`, and likewise `smol`. The `thread-pool-scheduler` and `local-pool-scheduler` features are merged into
  `futures-scheduler`, whose executors are wrapped like the others:
  `ThreadPoolScheduler::from_pool(pool)` and `LocalPoolScheduler::from_spawner(spawner)` instead of
  `ThreadPool` and `LocalSpawner` themselves.
- **Breaking:** each scheduler's disposal is a type of the crate: `TokioDisposal`, `SmolDisposal`,
  and `FuturesDisposal` for both `futures` schedulers (was `ThreadPoolDisposal` and
  `LocalSpawnerDisposal`), instead of `tokio::task::JoinHandle<()>` and `smol::Task<()>`;
  `Disposable` is no longer implemented for those two runtime types.
- New single-threaded (`Local`) schedulers, whose tasks need not be `Send`:
  `TokioLocalScheduler` — `ambient()` for the `LocalSet` the calling thread runs,
  `from_local_set(&local_set)` for a given one, which also accepts tasks before it runs —,
  and `SmolLocalScheduler::from_executor(&executor)` over a `LocalExecutor`. A scheduler built from an executor holds it
  weakly, so a pending task does not keep its executor alive; running a task after the executor is
  dropped panics.
- **Breaking:** `publish`, `replay`, `share`, … multicast through a subject of the source's mode;
  `share*` require `Item: Clone` and `Error: Clone`.
- After a dispose, a context-based operator releases its observer as the source drops its handle on
  the context, which is in practice before `dispose` returns, even while a scheduler task still
  holds another; nothing is delivered after the dispose either way. `delay` and `observe_on` keep
  delivering the values already scheduled when their source terminates.
- A source that drops its observer without a termination has stopped sending; it no longer
  disposes the subscription. The work the operator already accepted runs its course, and the
  downstream observer is then dropped, never terminated: `observe_on` and `delay` deliver the
  values they hold, `debounce` emits its pending value when the quiet period ends, `timeout` fails
  with `Error::Timeout` (so does `Never.timeout(…)`, which never fired before), and
  `buffer_with_time` / `buffer_with_time_or_count` keep cutting buffers until the subscription is
  disposed. Before, all of that was dropped, and what reached the observer depended on timing. See
  `docs/decisions/0004-a-source-that-drops-its-observer.md`.
- **Breaking:** `utils::subscribe_with_context::WeakSubscriptionContext`,
  `SubscriptionContext::downgrade`, `utils::serialized_delivery::WeakSerializedDelivery` and
  `SerializedDelivery::downgrade` are removed. A scheduler task holds a clone of the context, which
  no longer keeps a disposed observer alive: a handle dropped after a disposal releases it. Nothing
  else in the crate needed a weak handle; a reference cycle through a delivery is broken when it
  stops, as the one through a source subscription always was.
- A `Scheduler` should drop a disposed task promptly, since the task may hold an operator's context
  and with it the downstream observer, and its disposal must be a handle to the task that does not
  keep the task's state alive; see `SchedulerTypes::Disposal`. The built-in schedulers do both.
- **Breaking:** `utils::subscribe_with_context` has one entry point: the context always owns the
  source subscription and disposes it as soon as it stops. `subscribe_with_context_owning_source`
  is renamed `subscribe_with_context`, which replaces the non-owning one, and `ContextDisposal` is
  renamed `Disposal`, which replaces the old chained one; `SubscriptionContext` has no default for
  its source disposal any more. `observe_on`, `delay` and `debounce` now dispose their source when
  downstream answers `Flow::Stop` from their scheduler task, instead of when the source next sends
  — and so on that task's thread, as after delivering a termination. In exchange, their source's
  disposal must be `Send + 'static` where the scheduler's tasks must be, as `timeout`'s already
  was. See `docs/decisions/0005-the-context-owns-its-source.md`.
- **Breaking:** the observers that `delay`, `debounce`, `observe_on` and
  `buffer_with_time_or_count` give their source no longer hold the scheduler, so a `Shared`
  source, which may send from another thread, builds with a single-threaded scheduler:
  `observe_on(TokioLocalScheduler::ambient())` moves the events of a background source onto a
  `LocalSet`. `delay`, `debounce` and `observe_on` run one task for the whole subscription, started
  when they are subscribed and parked on `Next::Pending` / `Next::PendingUntil` while nothing is
  due, instead of one per burst of events; the source's observer wakes it (`Task::wakeable`). A
  custom scheduler must step a task again once its waker is woken, as the built-in ones do.
  `DelayObserver`, `DebounceObserver` and `BufferWithTimeOrCountObserver` take the clock's type
  instead of the scheduler's, and `ObserveOnObserver` takes neither.
- **Breaking:** the task of `observe_on` owns the downstream observer, and the observer it gives
  its source holds only the queued events and the task's waker: `ObserveOnObserver<M, T, E>` names
  neither the downstream observer nor the source's disposal. The downstream observer never leaves
  the scheduler's thread, so with a single-threaded scheduler it need not be `Send`, even behind a
  `Shared` source: a background source observed on a `LocalSet` by callbacks that hold `Rc`s
  builds. A disposal still stops the delivery at once, but releases that observer only when the
  scheduler drops the cancelled task, on the scheduler's thread. A task dropped by its runtime
  before it finished now disposes the source. See
  `docs/decisions/0006-observe-on-task-owns-its-observer.md`.
- **Breaking:** behind a source that requires a `Send` observer — any in the `Shared` mode —
  `retry` requires its error type and its source's disposal to be `Send`. An error that arrives on
  another thread while a subscription is being made waits for it to return and is retried by the
  thread that made it, and the source's subscription is disposed by the first retry, on whichever
  thread runs it. The `Local` mode has neither requirement.
- Fewer allocations in the buffering operators. `buffer_with_count` prepares each bundle with
  room for `count` items, as `buffer_with_time_or_count` does, so a full bundle is built with a
  single allocation. `buffer`, `buffer_with_time` and `buffer_with_time_or_count` emit an empty
  bundle as a new `Vec`, which allocates nothing, and keep the room already prepared for the next
  one. `observe_on` leaves its queue, each time it takes the values out to deliver them, with as
  much room as they took, so the values queued meanwhile do not grow it from nothing.
- `debug_to_stdout` prints a disposal as `Disposed`, the name of its `DebugEvent`, instead of
  `Dispose`.
- `SubscriptionContext::update_flow` takes an update whose result is `IntoFlow`: `()`, as before,
  when downstream alone decides the answer, or a `Flow` when the model decides too, under the
  same lock that queued the events. `Flow::Stop` from either side is the answer.
- **Breaking:** `IntoFlow` moves from `observer::callback_observer` to `observer`, next to `Flow`,
  since `update_flow` takes it as well as `CallbackObserver`.
- **Breaking:** `ObservableExt::catch`, `combine_latest`, `concat_all`, `concat_map`, `flat_map`,
  `merge_all`, `switch`, `switch_map` and `zip` drop a type parameter that appeared in their bounds
  only — the item type of the other or inner observable, or the error type of the one `catch`
  switches to — and that nothing could infer it from. A call that names its type parameters with a
  turbofish names one fewer; every other call is unchanged.
- **Breaking:** the constructors of the operators drop the same kind of type parameter: the item
  or error type that appeared in a single `Item = …` or `Error = …` bound and in nothing else.
  `new` — and `new_from_iter` or `new_with_key_selector` where there is one — changes for `All`,
  `Average`, `Buffer`, `Catch`, `CombineLatest`, `ConcatAll`, `ConcatMap`, `Contains`, `Count`,
  `DefaultIfEmpty`, `Distinct`, `DistinctUntilChanged`, `DoAfterNext`, `DoAfterTermination`,
  `DoBeforeNext`, `DoBeforeTermination`, `Filter`, `FlatMap`, `GroupBy`, `Map`, `MapErr`,
  `MergeAll`, `Reduce`, `Sample`, `Scan`, `SkipUntil`, `SkipWhile`, `StartWith`, `Switch`,
  `SwitchMap`, `TakeUntil`, `TakeWhile`, `Window` and `Zip`. The type parameters that unify two
  sources, or give a closure its signature, stay. Again only a turbofish call changes.
- **Breaking:** the future and stream adapters move out of `operators::others`, since they are
  not operators but what an observable becomes, next to the boxed observables:
  `ObservableFuture` and `ObservableTryFuture` to `observable::future`, and `ObservableStream`,
  `ObservableTryStream` and the buffers `StreamBuffer`, `Unbounded`, `Latest`, `Bounded` and
  `Overflow` to `observable::stream`. The `into_future`, `into_stream`, … methods are unchanged.
- `distinct_until_changed` and `distinct_until_changed_with_key_selector` compare their keys with
  `PartialEq` instead of requiring `Eq`, so a key such as an `f64` works. A key that is not equal
  to itself, such as `f64::NAN`, never counts as a repeat.
- **Breaking:** `skip_until` answers its notifier `Flow::Stop` on its first item, as ReactiveX
  unsubscribes from it there: what the notifier sends afterwards, an error included, no longer
  reaches the result. A notifier that failed after opening the gate used to fail the result.

### Fixed

- `switch` drops errors from stale inner observables outside its context lock, so an error's
  destructor can re-enter the operator without panicking or deadlocking.

- `switch` answers `Flow::Stop` to a value of an inner observable it has already switched away
  from. The value was dropped, but the inner was told to go on: one that had not honored its
  disposal yet kept sending into nothing.

- `retry` no longer overflows the stack when its sources keep failing synchronously: an observable
  that fails while it is being subscribed is retried once its `subscribe` has returned, in a loop,
  instead of from inside it, so each retry used to nest one subscription deeper. The subscription
  of the observable that failed is now disposed before the next one is subscribed, rather than
  after — and so is the source's, which used to be kept until the whole subscription was disposed.

- A `RefCount` whose source panics while it is connected or disconnected — the subject factory,
  cloning the source, subscribing to it or disposing that subscription — keeps working once the
  panic is caught: its controller is given back disconnected and the subscriber that was
  connecting is counted out, so the next subscriber connects again. The controller used to be
  lost, and the `RefCount` never connected again. A thread that unwinds never connects the source
  — a panic there would abort the process — so subscribers still waiting for a connection get it
  from the next subscription or disposal.

- A subject that delivers from a `Drop` run by an unwinding panic — the disposal of a subscription
  the unwind drops, say — is no longer killed as if one of its observers had panicked: the guards
  that undo a panicking callback mistook the unwind already under way for one of their own.

- `observe_on` delivers an error before the values still queued when it was sent, even when it
  comes while the task is delivering a batch of earlier values: the rest of that batch used to be
  delivered first.

- A delay, period, time span or timeout too long for an `Instant` to represent no longer panics on
  overflow; its deadline is never reached instead. `delay` never delivers the value, nor anything
  after it, `timeout` never fires, `debounce` never emits the pending value, and `interval` and
  the `buffer_with_time*` timers stop.

### Removed

- **Breaking:** the `disposable::empty_disposal` module. It only held `impl Disposable for ()`,
  which is a trait implementation and stays in effect; nothing could be named through the path.
- **Breaking:** the `async-std-scheduler` feature and `AsyncStdScheduler`. async-std is
  discontinued upstream, which points to smol instead: use `smol-scheduler` and
  `SmolScheduler::global()`.

## [1.0.1] - 2026-09-14

### Added

- GitHub Actions: `ci.yml` (rustfmt, clippy, `cargo hack` check of every feature, MSRV, docs and
  doctests, nextest per scheduler feature) and `release.yml` (publishes a pushed version tag to
  crates.io through Trusted Publishing and creates the GitHub Release from this file).
- A `ci` nextest profile that retries timing-sensitive tests and reports flaky ones.

### Changed

- `Cargo.toml` metadata: `license = "MIT"` (was `license-file`), plus `keywords` and `categories`
  for crates.io.
- The published crate now contains only `src/`, `Cargo.toml`, `LICENSE` and `README.md`
  (`include` whitelist); tests, editor settings and contributor docs stay in the repository.
- `educe` and `futures` are required at their actual 0.x minor (`0.6` / `0.3`) instead of any
  `0.*`. educe stays on 0.6: 0.7+ needs rustc 1.89, above this crate's MSRV.
- `DebugEvent<'a, T, E>` spells out the `T: 'a, E: 'a` bounds that its reference fields already
  implied. No caller is affected.
- The `paste` dev-dependency (archived upstream) is replaced with the drop-in `pastey`.

### Fixed

- README install snippet said `0.3`; it now matches the released `1.0`.
- README `LICENSE` links were relative and resolved nowhere on docs.rs / crates.io; they now point
  at the file on GitHub.

## [1.0.0] - 2026-09-14

First stable release. Most of the crate was reworked between 0.3 and 1.0, so this entry lists the
themes rather than every change.

### Added

- `Observer::on_next` returns `Flow` (`Continue` / `Stop`), letting an observer stop its source
  synchronously; every operator forwards the answer back to the source.
- `Stream` / `Future` bridges: `from_try_future`, `from_try_stream`, `observable_future`,
  `observable_try_future`, `observable_try_stream`, and `into_stream_with` with the `StreamBuffer`
  strategies (`Latest`, `Bounded`, or your own) that bound what a `Stream` keeps between two polls.
- `smol` runtime support (`smol-scheduler` feature).
- `unicast_subject()` / `unicast_subject_with_capacity()`: a single-consumer channel-like subject
  (`UnicastSender` + `UnicastObservable`).
- Operators: `collect`, `map_err`, `with_error_type`, `with_item_type`.
- `EitherDisposal`; `delegate_disposal!` usable outside the crate.
- Operator-building helpers `subscribe_with_context`, `subscribe_with_context_owning_source` and
  `subscribe_with_auto_dispose_on_termination`, with `SerializedDelivery` / `SerializedMulticast`
  underneath; nearly every stateful operator and all subjects are built on them.

### Changed

- `Subscription` is typed by its disposal (`Subscription<D>`) instead of lifetime-erased.
- `NecessarySend` / `NecessarySendSync` are now `MaybeSend` / `MaybeSync` in `utils::types`, next
  to `Shared` / `Mutable`, so the same code compiles in single-threaded and multi-threaded builds.
- `ConnectableObservable` uses a typestate and can be reconnected; `RefCount` connects outside its
  lock.
- `Scheduler` reworked: an associated disposal type (`Scheduler::D`), cooperative yielding,
  correct Tokio runtime context.
- `MutableHelper` lost the `safe_lock_*` family; locks are reached through `with_mut` / `with_ref`
  and the one-shot `MutableExt` helpers.

### Removed

- `on_backpressure`, `on_backpressure_buffer`, `on_backpressure_latest`. Backpressure is handled on
  the `Stream` side via `into_stream_with` (see the README's "Backpressure" section).

### Fixed

- Race conditions in `switch`, `catch`, `unicast_subject`, `subscribe_with_context`,
  `ConnectableObservable` / `RefCount`, and around `MutableBool`.
- `skip_until` / `take_until` now complete when the notifier completes without emitting.
- `concat` disposes its second source on unsubscription; `concat_all` / `merge_all` / `switch`
  carry the right error type from `from_iter`.
- `retry` with a synchronously throwing source; `replay_subject` replays before an error;
  `from_stream` stops polling once the observer stops.

## [0.3.0] - 2025-12-17

### Added

- `CloneableBoxedObservable`.

### Changed

- `Subscription` performance improvements.
- `NecessarySend` renamed back to `NecessarySendSync`, with `Sync` included again.

## [0.2.2] - 2025-12-13

### Changed

- `NecessarySendSync` renamed to `NecessarySend`; the `Sync` bound was dropped.

### Fixed

- Compile error in `debug.rs`.

## [0.2.1] - 2025-11-28

### Added

- `Debug` implementations for public structs.

## [0.2.0] - 2025-11-13

Initial public release on crates.io.

[Unreleased]: https://github.com/623637646/rx-rust/compare/4.0.0...HEAD
[4.0.0]: https://github.com/623637646/rx-rust/compare/3.0.0...4.0.0
[3.0.0]: https://github.com/623637646/rx-rust/compare/2.0.1...3.0.0
[2.0.1]: https://github.com/623637646/rx-rust/compare/2.0.0...2.0.1
[2.0.0]: https://github.com/623637646/rx-rust/compare/1.0.1...2.0.0
[1.0.1]: https://github.com/623637646/rx-rust/compare/1.0.0...1.0.1
[1.0.0]: https://github.com/623637646/rx-rust/compare/0.3.0...1.0.0
[0.3.0]: https://github.com/623637646/rx-rust/compare/0.2.2...0.3.0
[0.2.2]: https://github.com/623637646/rx-rust/compare/0.2.1...0.2.2
[0.2.1]: https://github.com/623637646/rx-rust/compare/0.2.0...0.2.1
[0.2.0]: https://github.com/623637646/rx-rust/releases/tag/0.2.0
