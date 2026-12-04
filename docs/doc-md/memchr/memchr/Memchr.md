**memchr > memchr > Memchr**

# Module: memchr::Memchr

## Contents

**Functions**

- [`new`](#new) - Returns an iterator over all occurrences of the needle byte in the

---

## memchr::memchr::Memchr::new

*Function*

Returns an iterator over all occurrences of the needle byte in the
given haystack.

The iterator returned implements `DoubleEndedIterator`. This means it
can also be used to find occurrences in reverse order.

```rust
fn new(needle1: u8, haystack: &'h [u8]) -> Memchr<'h>
```



