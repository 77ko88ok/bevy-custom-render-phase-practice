**futures_util > abortable > AbortHandle**

# Module: abortable::AbortHandle

## Contents

**Functions**

- [`abort`](#abort) - Abort the `Abortable` stream/future associated with this handle.
- [`new_pair`](#new_pair) - Creates an (`AbortHandle`, `AbortRegistration`) pair which can be used

---

## futures_util::abortable::AbortHandle::abort

*Function*

Abort the `Abortable` stream/future associated with this handle.

Notifies the Abortable task associated with this handle that it
should abort. Note that if the task is currently being polled on
another thread, it will not immediately stop running. Instead, it will
continue to run until its poll method returns.

```rust
fn abort(self: &Self)
```



## futures_util::abortable::AbortHandle::new_pair

*Function*

Creates an (`AbortHandle`, `AbortRegistration`) pair which can be used
to abort a running future or stream.

This function is usually paired with a call to [`Abortable::new`].

```rust
fn new_pair() -> (Self, AbortRegistration)
```



