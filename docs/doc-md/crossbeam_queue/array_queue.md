**crossbeam_queue > array_queue**

# Module: array_queue

## Contents

**Structs**

- [`ArrayQueue`](#arrayqueue) - A bounded multi-producer multi-consumer queue.
- [`IntoIter`](#intoiter)

---

## crossbeam_queue::array_queue::ArrayQueue

*Struct*

A bounded multi-producer multi-consumer queue.

This queue allocates a fixed-capacity buffer on construction, which is used to store pushed
elements. The queue cannot hold more elements than the buffer allows. Attempting to push an
element into a full queue will fail. Alternatively, [`force_push`] makes it possible for
this queue to be used as a ring-buffer. Having a buffer allocated upfront makes this queue
a bit faster than [`SegQueue`].

[`force_push`]: ArrayQueue::force_push
[`SegQueue`]: super::SegQueue

# Examples

```
use crossbeam_queue::ArrayQueue;

let q = ArrayQueue::new(2);

assert_eq!(q.push('a'), Ok(()));
assert_eq!(q.push('b'), Ok(()));
assert_eq!(q.push('c'), Err('c'));
assert_eq!(q.pop(), Some('a'));
```

**Generic Parameters:**
- T

**Methods:**

- `fn new(cap: usize) -> ArrayQueue<T>` - Creates a new bounded queue with the given capacity.
- `fn push(self: &Self, value: T) -> Result<(), T>` - Attempts to push an element into the queue.
- `fn push_mut(self: & mut Self, value: T) -> Result<(), T>` - Attempts to push an element using an exclusive reference of the queue.
- `fn force_push(self: &Self, value: T) -> Option<T>` - Pushes an element into the queue, replacing the oldest element if necessary.
- `fn pop(self: &Self) -> Option<T>` - Attempts to pop an element from the queue.
- `fn pop_mut(self: & mut Self) -> Option<T>` - Attempts to pop an element using an exclusive reference of the queue.
- `fn capacity(self: &Self) -> usize` - Returns the capacity of the queue.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the queue is empty.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the queue is full.
- `fn len(self: &Self) -> usize` - Returns the number of elements in the queue.

**Traits:** Send, Sync

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## crossbeam_queue::array_queue::IntoIter

*Struct*

**Generic Parameters:**
- T



