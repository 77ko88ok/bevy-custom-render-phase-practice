**read_fonts > tables > cmap > Cmap13**

# Module: tables::cmap::Cmap13

## Contents

**Functions**

- [`iter_with_limits`](#iter_with_limits) - Returns an iterator over all (codepoint, glyph identifier) pairs

---

## read_fonts::tables::cmap::Cmap13::iter_with_limits

*Function*

Returns an iterator over all (codepoint, glyph identifier) pairs
in the subtable within the given limits.

```rust
fn iter_with_limits(self: &Self, limits: CmapIterLimits) -> Cmap13Iter<'a>
```



