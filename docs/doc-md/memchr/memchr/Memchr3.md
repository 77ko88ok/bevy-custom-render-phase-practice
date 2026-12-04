**memchr > memchr > Memchr3**

# Module: memchr::Memchr3

## Contents

**Functions**

- [`new`](#new) - Returns an iterator over all occurrences of the needle bytes in the

---

## memchr::memchr::Memchr3::new

*Function*

Returns an iterator over all occurrences of the needle bytes in the
given haystack.

The iterator returned implements `DoubleEndedIterator`. This means it
can also be used to find occurrences in reverse order.

```rust
fn new(needle1: u8, needle2: u8, needle3: u8, haystack: &'h [u8]) -> Memchr3<'h>
```



