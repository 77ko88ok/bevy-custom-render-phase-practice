**concurrent_queue**

# Module: concurrent_queue

## Contents

**Structs**

- [`ConcurrentQueue`](#concurrentqueue) - A concurrent queue.
- [`ForcePushError`](#forcepusherror) - Error that occurs when force-pushing into a full queue.
- [`TryIter`](#tryiter) - An iterator that pops items from a [`ConcurrentQueue`].

**Enums**

- [`PopError`](#poperror) - Error which occurs when popping from an empty queue.
- [`PushError`](#pusherror) - Error which occurs when pushing into a full or closed queue.

---

## concurrent_queue::ConcurrentQueue

*Struct*

A concurrent queue.

# Examples

```
use concurrent_queue::{ConcurrentQueue, PopError, PushError};

let q = ConcurrentQueue::bounded(2);

assert_eq!(q.push('a'), Ok(()));
assert_eq!(q.push('b'), Ok(()));
assert_eq!(q.push('c'), Err(PushError::Full('c')));

assert_eq!(q.pop(), Ok('a'));
assert_eq!(q.pop(), Ok('b'));
assert_eq!(q.pop(), Err(PopError::Empty));
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn bounded(cap: usize) -> ConcurrentQueue<T>` - Creates a new bounded queue.
- `fn unbounded() -> ConcurrentQueue<T>` - Creates a new unbounded queue.
- `fn push(self: &Self, value: T) -> Result<(), PushError<T>>` - Attempts to push an item into the queue.
- `fn force_push(self: &Self, value: T) -> Result<Option<T>, ForcePushError<T>>` - Push an element into the queue, potentially displacing another element.
- `fn pop(self: &Self) -> Result<T, PopError>` - Attempts to pop an item from the queue.
- `fn try_iter(self: &Self) -> TryIter<T>` - Get an iterator over the items in the queue.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the queue is empty.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the queue is full.
- `fn len(self: &Self) -> usize` - Returns the number of items in the queue.
- `fn capacity(self: &Self) -> Option<usize>` - Returns the capacity of the queue.
- `fn close(self: &Self) -> bool` - Closes the queue.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the queue is closed.

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## concurrent_queue::ForcePushError

*Struct*

Error that occurs when force-pushing into a full queue.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Methods:**

- `fn into_inner(self: Self) -> T` - Return the inner value that failed to be force-pushed.

**Traits:** Copy, Error, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## concurrent_queue::PopError

*Enum*

Error which occurs when popping from an empty queue.

**Variants:**
- `Empty` - The queue is empty but not closed.
- `Closed` - The queue is empty and closed.

**Methods:**

- `fn is_empty(self: &Self) -> bool` - Returns `true` if the queue is empty but not closed.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the queue is empty and closed.

**Traits:** Eq, Copy, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## concurrent_queue::PushError

*Enum*

Error which occurs when pushing into a full or closed queue.

**Generic Parameters:**
- T

**Variants:**
- `Full(T)` - The queue is full but not closed.
- `Closed(T)` - The queue is closed.

**Methods:**

- `fn into_inner(self: Self) -> T` - Unwraps the item that couldn't be pushed.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the queue is full but not closed.
- `fn is_closed(self: &Self) -> bool` - Returns `true` if the queue is closed.

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## concurrent_queue::TryIter

*Struct*

An iterator that pops items from a [`ConcurrentQueue`].

This iterator will never block; it will return `None` once the queue has
been exhausted. Calling `next` after `None` may yield `Some(item)` if more items
are pushed to the queue.

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



