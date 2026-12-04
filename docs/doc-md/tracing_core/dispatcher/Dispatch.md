**tracing_core > dispatcher > Dispatch**

# Module: dispatcher::Dispatch

## Contents

**Functions**

- [`downgrade`](#downgrade) - Creates a [`WeakDispatch`] from this `Dispatch`.
- [`try_close`](#try_close) - Notifies the subscriber that a [span ID] has been dropped, and returns

---

## tracing_core::dispatcher::Dispatch::downgrade

*Function*

Creates a [`WeakDispatch`] from this `Dispatch`.

A [`WeakDispatch`] is similar to a [`Dispatch`], but it does not prevent
the underlying [`Subscriber`] from being dropped. Instead, it only permits
access while other references to the `Subscriber` exist. This is equivalent
to the standard library's [`Arc::downgrade`] method, but for `Dispatch`
rather than `Arc`.

The primary use for creating a [`WeakDispatch`] is to allow a `Subscriber`
to hold a cyclical reference to itself without creating a memory leak.
See [here] for details.

[`Arc::downgrade`]: std::sync::Arc::downgrade
[here]: Subscriber#avoiding-memory-leaks

```rust
fn downgrade(self: &Self) -> WeakDispatch
```



## tracing_core::dispatcher::Dispatch::try_close

*Function*

Notifies the subscriber that a [span ID] has been dropped, and returns
`true` if there are now 0 IDs referring to that span.

This function must only be called with span IDs that were returned by
this `Dispatch`'s [`new_span`] function. The `tracing` crate upholds
this guarantee and any other libraries implementing instrumentation APIs
must as well.

This calls the [`try_close`] function on the [`Subscriber`] that this
 `Dispatch` forwards to.

[span ID]: super::span::Id
[`Subscriber`]: super::subscriber::Subscriber
[`try_close`]: super::subscriber::Subscriber::try_close
[`new_span`]: super::subscriber::Subscriber::new_span

```rust
fn try_close(self: &Self, id: span::Id) -> bool
```



