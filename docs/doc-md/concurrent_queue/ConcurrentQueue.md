**concurrent_queue > ConcurrentQueue**

# Module: ConcurrentQueue

## Contents

**Functions**

- [`bounded`](#bounded) - Creates a new bounded queue.
- [`close`](#close) - Closes the queue.
- [`unbounded`](#unbounded) - Creates a new unbounded queue.

---

## concurrent_queue::ConcurrentQueue::bounded

*Function*

Creates a new bounded queue.

The queue allocates enough space for `cap` items.

# Panics

If the capacity is zero, this constructor will panic.

# Examples

```
use concurrent_queue::ConcurrentQueue;

let q = ConcurrentQueue::<i32>::bounded(100);
```

```rust
fn bounded(cap: usize) -> ConcurrentQueue<T>
```



## concurrent_queue::ConcurrentQueue::close

*Function*

Closes the queue.

Returns `true` if this call closed the queue, or `false` if it was already closed.

When a queue is closed, no more items can be pushed but the remaining items can still be
popped.

# Examples

```
use concurrent_queue::{ConcurrentQueue, PopError, PushError};

let q = ConcurrentQueue::unbounded();
assert_eq!(q.push(10), Ok(()));

assert!(q.close());  // `true` because this call closes the queue.
assert!(!q.close()); // `false` because the queue is already closed.

// Cannot push any more items when closed.
assert_eq!(q.push(20), Err(PushError::Closed(20)));

// Remaining items can still be popped.
assert_eq!(q.pop(), Ok(10));

// When no more items are present, the error is `Closed`.
assert_eq!(q.pop(), Err(PopError::Closed));
```

```rust
fn close(self: &Self) -> bool
```



## concurrent_queue::ConcurrentQueue::unbounded

*Function*

Creates a new unbounded queue.

# Examples

```
use concurrent_queue::ConcurrentQueue;

let q = ConcurrentQueue::<i32>::unbounded();
```

```rust
fn unbounded() -> ConcurrentQueue<T>
```



