**memchr > arch > all > twoway > Finder**

# Module: arch::all::twoway::Finder

## Contents

**Functions**

- [`new`](#new) - Create a searcher that finds occurrences of the given `needle`.

---

## memchr::arch::all::twoway::Finder::new

*Function*

Create a searcher that finds occurrences of the given `needle`.

An empty `needle` results in a match at every position in a haystack,
including at `haystack.len()`.

```rust
fn new(needle: &[u8]) -> Finder
```



