# 0017 — `Sync` for the erased disposal, not for the erased observer or observable

## Status

- `SendBoxedDisposal` is `Send + Sync`, and the `Send` boxed observables ask it of their source's
  disposal: adopted.
- A `Sync` flavor of `SendBoxedObserver`, or of the one-shot `SendBoxedObservable`: rejected.
- The cloneable observable keeps the `Send + Sync` it had.

## Context

Erasure comes in two flavors, picked by the thread mode
([decision 0002](0002-observable-types-and-thread-mode.md), point 8): the plain box for `Local`,
the `Send` box for `Shared` — `SendBoxedObserver`, `SendBoxedDisposal`, `SendBoxedObservable`,
`SendCloneableBoxedObservable` and the `For` forms. Only `SendCloneableBoxedObservable` was also
`Sync`.

`Sync` says that a `&T` may be shared between threads, so it is worth something only for a type
with methods on `&self`. The erased types have none: `Observer::on_next` takes `&mut self` and
`on_termination` `self`, `Disposable::dispose` and `Observable::subscribe` take `self`, and
`Debug`, the one `&self` method of the boxes, ignores the erased field. Requiring `Sync` of what a
box holds therefore buys nothing inside the crate, where a shared value sits behind the mode's
`Arc<Mutex<_>>` and `Mutex<T>` is `Sync` for any `T: Send`. What decides is outside the crate:
what a user stores, where something asks for `Sync` regardless, against what the bound would
refuse.

A user hit it with the disposal: `flutter_rust_bridge` asks the state it hands to Dart to be
`Sync`, that state held a `DisposeOnDrop<SendBoxedDisposal>`, and the user wrapped it in a `Mutex`
to get one. A `static`, a `OnceLock`, Bevy's `Resource`, axum's `State` and an `Fn + Sync` capture
ask the same.

## Decision

**The disposal is `Send + Sync`.** `SendBoxedDisposal` boxes a
`dyn ErasedDisposable + Send + Sync`, its `new` and `DisposableExt::into_send_boxed` ask
`Send + Sync`, and so do the `Send` boxed observables of their source's disposal, and
`IntoBoxedObservable` / `IntoCloneableBoxedObservable` for `Shared`.

The two sides of the trade:

- **What a user stores is the subscription.** An observer is handed over and kept by the source;
  a subscription stays with the user, often for the life of a component, in exactly the places
  that ask for `Sync`.
- **The disposals of the `Shared` mode are already `Sync`.** They are made of the mode's
  pointer, its flag, scheduler handles and the disposals of other sources, all `Sync`; a probe of
  subjects, `map`/`filter`, `merge`, `flat_map` over erased inners, `delay`, `observe_on` and
  `share_replay` found only the box itself losing it, and the test scheduler's `erase`, over every
  scheduler of the crate, needed only the bound added. What the bound refuses is a disposal that
  is `Send` but not `Sync` — one written by a user that captures a `Cell`, put in a `Send` box —
  which an `AtomicBool` replaces.

`Send` was kept, not replaced by `Sync`: a disposal that moves to another thread must still be
`Send`.

## Rejected

- **A `Sync` flavor of the observer, `Send + Sync` of `SendBoxedObserver`.** The trade goes the
  other way. An observer carries the user's callbacks and their state, often a `Cell`, a
  `RefCell`, an `mpsc::Receiver` or a `Box<dyn FnMut + Send>`, all refused by the bound; and
  nobody stores an observer where `Sync` is asked, since it is handed to the source.
- **`Sync` for the one-shot `SendBoxedObservable`.** Between the two: it is stored, but its
  source carries the operators' closures (`map`'s `F`), which are often `Send` without being
  `Sync`. Left as it is until a user needs it.
- **A third flavor, `SendSyncBoxedDisposal`, next to the `Send` one.** No thread mode would pick
  it — `BoxedObservableMode::Boxed` chooses one box per mode — so `into_boxed` would still return
  a subscription that is not `Sync`, and the public types would grow for a case the `Shared` mode
  meets anyway.
- **Renaming it `SendSyncBoxedDisposal`.** `Send` in the name of a box names its flavor, the one
  that crosses threads, not the set of auto traits it has: `SendCloneableBoxedObservable` has been
  `Send + Sync` under that name, and `SendBoxedObserver` is only `Send` under the same prefix. A
  second prefix for one of the four flavors would split a family that the mode picks as a whole,
  and `DisposableExt::into_send_boxed` would follow it, a rename for every user of the disposal
  to say what the documentation says.
- **Making the `Send` boxes `Sync` unconditionally.** A type reachable only through `&mut` or by
  value can soundly be `Sync` — the `SyncWrapper` pattern, `std::sync::Exclusive` (unstable) —
  and that would cost nothing and refuse nothing. It needs `unsafe impl Sync`, which the crate's
  `#![forbid(unsafe_code)]` rules out.

## Consequences

A user type holding a subscription of the `Shared` mode, erased or not, is `Sync`. A disposal
that is `Send` but not `Sync` no longer goes into a `SendBoxedDisposal`, nor does a source with
one into a `Send` boxed observable — a breaking change. A user type holding a `SendBoxedObserver`
or a one-shot `SendBoxedObservable` is still not `Sync`; where that matters, the user wraps the
field in a `Mutex`, `Sync` for any `Send` value at the cost of a lock, or in the `sync_wrapper`
crate's `SyncWrapper`, which is free.

## History

### No `Sync` for any erased type — replaced

The first version of this record rejected `Sync` for all three: none of the boxes has a `&self`
method, and the crate shares them behind a `Mutex`. It argued from the observer — the `Cell`s and
`RefCell`s the bound would refuse, a flavor no mode would pick — and applied the conclusion to the
disposal too, naming the user type that cannot be `Sync` only as a consequence. Neither argument
holds for the disposal: its `Shared` implementations are all `Sync`, and tightening the existing
`Send` flavor adds no type, so the mode still picks it. The subscription is also the erased value
users store most, so the consequence was the common case, as the `flutter_rust_bridge` user found.
