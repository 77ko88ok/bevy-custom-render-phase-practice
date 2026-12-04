**itertools > tuple_impl > Tuples**

# Module: tuple_impl::Tuples

## Contents

**Functions**

- [`into_buffer`](#into_buffer) - Return a buffer with the produced items that was not enough to be grouped in a tuple.

---

## itertools::tuple_impl::Tuples::into_buffer

*Function*

Return a buffer with the produced items that was not enough to be grouped in a tuple.

```
use itertools::Itertools;

let mut iter = (0..5).tuples();
assert_eq!(Some((0, 1, 2)), iter.next());
assert_eq!(None, iter.next());
itertools::assert_equal(vec![3, 4], iter.into_buffer());
```

```rust
fn into_buffer(self: Self) -> TupleBuffer<T>
```



