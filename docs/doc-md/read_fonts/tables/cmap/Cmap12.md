**read_fonts > tables > cmap > Cmap12**

# Module: tables::cmap::Cmap12

## Contents

**Functions**

- [`iter_with_limits`](#iter_with_limits) - Returns an iterator over all (codepoint, glyph identifier) pairs

---

## read_fonts::tables::cmap::Cmap12::iter_with_limits

*Function*

Returns an iterator over all (codepoint, glyph identifier) pairs
in the subtable within the given limits.

```rust
fn iter_with_limits(self: &Self, limits: CmapIterLimits) -> Cmap12Iter<'a>
```



