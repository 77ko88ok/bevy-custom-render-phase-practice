**memchr > arch > all > packedpair > Finder**

# Module: arch::all::packedpair::Finder

## Contents

**Functions**

- [`find_prefilter`](#find_prefilter) - Run this finder on the given haystack as a prefilter.

---

## memchr::arch::all::packedpair::Finder::find_prefilter

*Function*

Run this finder on the given haystack as a prefilter.

If a candidate match is found, then an offset where the needle *could*
begin in the haystack is returned.

```rust
fn find_prefilter(self: &Self, haystack: &[u8]) -> Option<usize>
```



