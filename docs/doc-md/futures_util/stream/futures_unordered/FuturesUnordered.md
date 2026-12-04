**futures_util > stream > futures_unordered > FuturesUnordered**

# Module: stream::futures_unordered::FuturesUnordered

## Contents

**Functions**

- [`new`](#new) - Constructs a new, empty [`FuturesUnordered`].
- [`push`](#push) - Push a future into the set.

---

## futures_util::stream::futures_unordered::FuturesUnordered::new

*Function*

Constructs a new, empty [`FuturesUnordered`].

The returned [`FuturesUnordered`] does not contain any futures.
In this state, [`FuturesUnordered::poll_next`](Stream::poll_next) will
return [`Poll::Ready(None)`](Poll::Ready).

```rust
fn new() -> Self
```



## futures_util::stream::futures_unordered::FuturesUnordered::push

*Function*

Push a future into the set.

This method adds the given future to the set. This method will not
call [`poll`](core::future::Future::poll) on the submitted future. The caller must
ensure that [`FuturesUnordered::poll_next`](Stream::poll_next) is called
in order to receive wake-up notifications for the given future.

```rust
fn push(self: &Self, future: Fut)
```



