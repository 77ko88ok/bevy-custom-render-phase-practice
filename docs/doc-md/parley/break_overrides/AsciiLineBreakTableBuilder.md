**parley > break_overrides > AsciiLineBreakTableBuilder**

# Module: break_overrides::AsciiLineBreakTableBuilder

## Contents

**Functions**

- [`build`](#build) - Compress the dense grid into a row-deduplicated [`AsciiLineBreakTable`]

---

## parley::break_overrides::AsciiLineBreakTableBuilder::build

*Function*

Compress the dense grid into a row-deduplicated [`AsciiLineBreakTable`]
with at most `N` distinct rows.

# Panics

Panics if `N` does not exactly match the number of distinct rows required.

```rust
fn build<const N>(self: &Self) -> AsciiLineBreakTable<N>
```



