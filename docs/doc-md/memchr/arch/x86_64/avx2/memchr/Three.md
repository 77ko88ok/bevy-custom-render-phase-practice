**memchr > arch > x86_64 > avx2 > memchr > Three**

# Module: arch::x86_64::avx2::memchr::Three

## Contents

**Functions**

- [`iter`](#iter) - Returns an iterator over all occurrences of the needle bytes in the
- [`new`](#new) - Create a new searcher that finds occurrences of the needle bytes given.

---

## memchr::arch::x86_64::avx2::memchr::Three::iter

*Function*

Returns an iterator over all occurrences of the needle bytes in the
given haystack.

The iterator returned implements `DoubleEndedIterator`. This means it
can also be used to find occurrences in reverse order.

```rust
fn iter<'a, 'h>(self: &'a Self, haystack: &'h [u8]) -> ThreeIter<'a, 'h>
```



## memchr::arch::x86_64::avx2::memchr::Three::new

*Function*

Create a new searcher that finds occurrences of the needle bytes given.

This particular searcher is specialized to use AVX2 vector instructions
that typically make it quite fast. (SSE2 is used for haystacks that
are too short to accommodate an AVX2 vector.)

If either SSE2 or AVX2 is unavailable in the current environment, then
`None` is returned.

```rust
fn new(needle1: u8, needle2: u8, needle3: u8) -> Option<Three>
```



