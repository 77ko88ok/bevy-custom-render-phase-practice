**memchr > arch > all > memchr > One**

# Module: arch::all::memchr::One

## Contents

**Functions**

- [`count`](#count) - Counts all occurrences of this byte in the given haystack.
- [`find`](#find) - Return the first occurrence of the needle in the given haystack. If no
- [`iter`](#iter) - Returns an iterator over all occurrences of the needle byte in the

---

## memchr::arch::all::memchr::One::count

*Function*

Counts all occurrences of this byte in the given haystack.

```rust
fn count(self: &Self, haystack: &[u8]) -> usize
```



## memchr::arch::all::memchr::One::find

*Function*

Return the first occurrence of the needle in the given haystack. If no
such occurrence exists, then `None` is returned.

The occurrence is reported as an offset into `haystack`. Its maximum
value for a non-empty haystack is `haystack.len() - 1`.

```rust
fn find(self: &Self, haystack: &[u8]) -> Option<usize>
```



## memchr::arch::all::memchr::One::iter

*Function*

Returns an iterator over all occurrences of the needle byte in the
given haystack.

The iterator returned implements `DoubleEndedIterator`. This means it
can also be used to find occurrences in reverse order.

```rust
fn iter<'a, 'h>(self: &'a Self, haystack: &'h [u8]) -> OneIter<'a, 'h>
```



