# 0017 — No `Sync` flavor of the boxed types

## Status

Rejected: a `Sync` (or `Send + Sync`) flavor of `BoxedObserver`, `BoxedDisposal` and the
one-shot `BoxedObservable`. The cloneable observable keeps the `Send + Sync` flavor it has.

## Context

Erasure comes in two flavors, picked by the thread mode
([decision 0002](0002-observable-types-and-thread-mode.md), point 8): the plain box for `Local`,
the `Send` box for `Shared` — `SendBoxedObserver`, `SendBoxedDisposal`, `SendBoxedObservable`,
`SendCloneableBoxedObservable` and the `For` forms. Only `SendCloneableBoxedObservable` is also
`Sync`. The question was whether the others should get a `Sync` flavor, or a `Send + Sync` one,
next to the `Send` one.

## Decision

They do not. `Sync` says that a `&T` may be shared between threads, so it is worth something only
for a type with methods on `&self`. The erased types have none:

- `Observer::on_next` takes `&mut self`, `on_termination` takes `self`;
- `Disposable::dispose` takes `self`;
- `Observable::subscribe` takes `self`;
- `Debug`, the one `&self` method of the boxes, ignores the erased field.

A thread holding a `&SyncBoxedObserver` could call nothing on it. Where an erased value is
shared, it is behind the mode's pointer, `Arc<Mutex<_>>` for `Shared`, and `Mutex<T>` is `Sync`
when `T` is only `Send`: the `Send` flavor is all the `Shared` mode needs.

The one erased type called through `&self` from several threads is the cloneable observable: its
clones share one `Arc<dyn Fn>` and may subscribe it at the same time. That is why
`SendCloneableBoxedObservable` already is `Send + Sync` and asks `Clone + Send + Sync` of its
source, while its observers and disposal stay `Send` only.

## Rejected

- **A `Sync` or `Send + Sync` flavor of the observer, disposal and one-shot observable.** It adds
  no capability, since nothing can be called through a shared reference, and it asks more of what
  it boxes: an observer that holds a `Cell`, a `RefCell`, an `mpsc::Receiver`, a
  `Box<dyn FnMut + Send>` or another `SendBoxedObserver` (itself not `Sync`) would be refused, and
  every observer built over an erased one would fail with it. No thread mode would pick it —
  `ObserverMode::BoxedObserver` and `BoxedObservableMode::Boxed` choose between two boxes, one per
  mode — so it would be public API outside the mode system, roughly doubling the boxed types
  already crossed by observer (`For` or not), cloning and `Send`.
- **Making the `Send` boxes `Sync` unconditionally.** A type reachable only through `&mut` or by
  value can soundly be `Sync` — the `SyncWrapper` pattern, `std::sync::Exclusive` (unstable) — and
  that would cost the boxes nothing. It needs `unsafe impl Sync`, which the crate's
  `#![forbid(unsafe_code)]` rules out.

## Consequences

A user type that holds a `SendBoxedObserver` (or disposal, or one-shot observable) is not `Sync`,
which matters only where something asks for `Sync` regardless: a `static` or a `OnceLock`, a
capture of an `Fn + Sync` closure. The user wraps the field in a `Mutex`, `Sync` for any `Send`
value at the cost of a lock, or in the `sync_wrapper` crate's `SyncWrapper`, which is `Sync` for
free; the crate itself provides neither.
