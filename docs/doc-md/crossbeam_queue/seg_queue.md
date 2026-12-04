**crossbeam_queue > seg_queue**

# Module: seg_queue

## Contents

**Structs**

- [`IntoIter`](#intoiter)
- [`SegQueue`](#segqueue) - An unbounded multi-producer multi-consumer queue.

---

## crossbeam_queue::seg_queue::IntoIter

*Struct*

**Generic Parameters:**
- T



## crossbeam_queue::seg_queue::SegQueue

*Struct*

An unbounded multi-producer multi-consumer queue.

This queue is implemented as a linked list of segments, where each segment is a small buffer
that can hold a handful of elements. There is no limit to how many elements can be in the queue
at a time. However, since segments need to be dynamically allocated as elements get pushed,
this queue is somewhat slower than [`ArrayQueue`].

[`ArrayQueue`]: super::ArrayQueue

# Examples

```
use crossbeam_queue::SegQueue;

let q = SegQueue::new();

q.push('a');
q.push('b');

assert_eq!(q.pop(), Some('a'));
assert_eq!(q.pop(), Some('b'));
assert!(q.pop().is_none());
```

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> SegQueue<T>` - Creates a new unbounded queue.
- `fn push(self: &Self, value: T)` - Pushes back an element to the tail.
- `fn push_mut(self: & mut Self, value: T)` - Pushes an element to the queue with exclusive mutable access.
- `fn pop(self: &Self) -> Option<T>` - Pops the head element from the queue.
- `fn pop_mut(self: & mut Self) -> Option<T>` - Pops the head element from the queue using an exclusive reference.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the queue is empty.
- `fn len(self: &Self) -> usize` - Returns the number of elements in the queue.

**Traits:** Send, Sync

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Default**
  - `fn default() -> SegQueue<T>`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



