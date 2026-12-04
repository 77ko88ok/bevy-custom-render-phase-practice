**memchr > arch > all > memchr > Three**

# Module: arch::all::memchr::Three

## Contents

**Functions**

- [`iter`](#iter) - Returns an iterator over all occurrences of one of the needle bytes in

---

## memchr::arch::all::memchr::Three::iter

*Function*

Returns an iterator over all occurrences of one of the needle bytes in
the given haystack.

The iterator returned implements `DoubleEndedIterator`. This means it
can also be used to find occurrences in reverse order.

```rust
fn iter<'a, 'h>(self: &'a Self, haystack: &'h [u8]) -> ThreeIter<'a, 'h>
```



