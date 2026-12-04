**futures_util > stream > futures_ordered > FuturesOrdered**

# Module: stream::futures_ordered::FuturesOrdered

## Contents

**Functions**

- [`new`](#new) - Constructs a new, empty `FuturesOrdered`
- [`push_back`](#push_back) - Pushes a future to the back of the queue.
- [`push_front`](#push_front) - Pushes a future to the front of the queue.

---

## futures_util::stream::futures_ordered::FuturesOrdered::new

*Function*

Constructs a new, empty `FuturesOrdered`

The returned [`FuturesOrdered`] does not contain any futures and, in
this state, [`FuturesOrdered::poll_next`] will return
[`Poll::Ready(None)`](Poll::Ready).

```rust
fn new() -> Self
```



## futures_util::stream::futures_ordered::FuturesOrdered::push_back

*Function*

Pushes a future to the back of the queue.

This function submits the given future to the internal set for managing.
This function will not call [`poll`](Future::poll) on the submitted
future. The caller must ensure that [`FuturesOrdered::poll_next`] is
called in order to receive task notifications.

```rust
fn push_back(self: & mut Self, future: Fut)
```



## futures_util::stream::futures_ordered::FuturesOrdered::push_front

*Function*

Pushes a future to the front of the queue.

This function submits the given future to the internal set for managing.
This function will not call [`poll`](Future::poll) on the submitted
future. The caller must ensure that [`FuturesOrdered::poll_next`] is
called in order to receive task notifications. This future will be
the next future to be returned complete.

```rust
fn push_front(self: & mut Self, future: Fut)
```



