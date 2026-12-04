**memchr > arch > x86_64 > sse2 > packedpair > Finder**

# Module: arch::x86_64::sse2::packedpair::Finder

## Contents

**Functions**

- [`min_haystack_len`](#min_haystack_len) - Returns the minimum haystack length that this `Finder` can search.
- [`new`](#new) - Create a new pair searcher. The searcher returned can either report
- [`with_pair`](#with_pair) - Create a new "packed pair" finder using the pair of bytes given.

---

## memchr::arch::x86_64::sse2::packedpair::Finder::min_haystack_len

*Function*

Returns the minimum haystack length that this `Finder` can search.

Using a haystack with length smaller than this in a search will result
in a panic. The reason for this restriction is that this finder is
meant to be a low-level component that is part of a larger substring
strategy. In that sense, it avoids trying to handle all cases and
instead only handles the cases that it can handle very well.

```rust
fn min_haystack_len(self: &Self) -> usize
```



## memchr::arch::x86_64::sse2::packedpair::Finder::new

*Function*

Create a new pair searcher. The searcher returned can either report
exact matches of `needle` or act as a prefilter and report candidate
positions of `needle`.

If SSE2 is unavailable in the current environment or if a [`Pair`]
could not be constructed from the needle given, then `None` is
returned.

```rust
fn new(needle: &[u8]) -> Option<Finder>
```



## memchr::arch::x86_64::sse2::packedpair::Finder::with_pair

*Function*

Create a new "packed pair" finder using the pair of bytes given.

This constructor permits callers to control precisely which pair of
bytes is used as a predicate.

If SSE2 is unavailable in the current environment, then `None` is
returned.

```rust
fn with_pair(needle: &[u8], pair: Pair) -> Option<Finder>
```



