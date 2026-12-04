**crossbeam_queue > array_queue > ArrayQueue**

# Module: array_queue::ArrayQueue

## Contents

**Functions**

- [`force_push`](#force_push) - Pushes an element into the queue, replacing the oldest element if necessary.

---

## crossbeam_queue::array_queue::ArrayQueue::force_push

*Function*

Pushes an element into the queue, replacing the oldest element if necessary.

If the queue is full, the oldest element is replaced and returned,
otherwise `None` is returned.

# Examples

```
use crossbeam_queue::ArrayQueue;

let q = ArrayQueue::new(2);

assert_eq!(q.force_push(10), None);
assert_eq!(q.force_push(20), None);
assert_eq!(q.force_push(30), Some(10));
assert_eq!(q.pop(), Some(20));
```

```rust
fn force_push(self: &Self, value: T) -> Option<T>
```



