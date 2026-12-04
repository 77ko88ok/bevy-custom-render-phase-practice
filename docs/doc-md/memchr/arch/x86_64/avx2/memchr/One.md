**memchr > arch > x86_64 > avx2 > memchr > One**

# Module: arch::x86_64::avx2::memchr::One

## Contents

**Functions**

- [`count`](#count) - Counts all occurrences of this byte in the given haystack.
- [`find`](#find) - Return the first occurrence of one of the needle bytes in the given
- [`iter`](#iter) - Returns an iterator over all occurrences of the needle byte in the
- [`new`](#new) - Create a new searcher that finds occurrences of the needle byte given.

---

## memchr::arch::x86_64::avx2::memchr::One::count

*Function*

Counts all occurrences of this byte in the given haystack.

```rust
fn count(self: &Self, haystack: &[u8]) -> usize
```



## memchr::arch::x86_64::avx2::memchr::One::find

*Function*

Return the first occurrence of one of the needle bytes in the given
haystack. If no such occurrence exists, then `None` is returned.

The occurrence is reported as an offset into `haystack`. Its maximum
value is `haystack.len() - 1`.

```rust
fn find(self: &Self, haystack: &[u8]) -> Option<usize>
```



## memchr::arch::x86_64::avx2::memchr::One::iter

*Function*

Returns an iterator over all occurrences of the needle byte in the
given haystack.

The iterator returned implements `DoubleEndedIterator`. This means it
can also be used to find occurrences in reverse order.

```rust
fn iter<'a, 'h>(self: &'a Self, haystack: &'h [u8]) -> OneIter<'a, 'h>
```



## memchr::arch::x86_64::avx2::memchr::One::new

*Function*

Create a new searcher that finds occurrences of the needle byte given.

This particular searcher is specialized to use AVX2 vector instructions
that typically make it quite fast. (SSE2 is used for haystacks that
are too short to accommodate an AVX2 vector.)

If either SSE2 or AVX2 is unavailable in the current environment, then
`None` is returned.

```rust
fn new(needle: u8) -> Option<One>
```



