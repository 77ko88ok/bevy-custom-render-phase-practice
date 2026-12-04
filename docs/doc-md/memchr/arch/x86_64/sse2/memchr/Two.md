**memchr > arch > x86_64 > sse2 > memchr > Two**

# Module: arch::x86_64::sse2::memchr::Two

## Contents

**Functions**

- [`iter`](#iter) - Returns an iterator over all occurrences of the needle bytes in the
- [`new`](#new) - Create a new searcher that finds occurrences of the needle bytes given.

---

## memchr::arch::x86_64::sse2::memchr::Two::iter

*Function*

Returns an iterator over all occurrences of the needle bytes in the
given haystack.

The iterator returned implements `DoubleEndedIterator`. This means it
can also be used to find occurrences in reverse order.

```rust
fn iter<'a, 'h>(self: &'a Self, haystack: &'h [u8]) -> TwoIter<'a, 'h>
```



## memchr::arch::x86_64::sse2::memchr::Two::new

*Function*

Create a new searcher that finds occurrences of the needle bytes given.

This particular searcher is specialized to use SSE2 vector instructions
that typically make it quite fast.

If SSE2 is unavailable in the current environment, then `None` is
returned.

```rust
fn new(needle1: u8, needle2: u8) -> Option<Two>
```



