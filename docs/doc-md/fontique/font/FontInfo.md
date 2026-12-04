**fontique > font > FontInfo**

# Module: font::FontInfo

## Contents

**Functions**

- [`axes`](#axes) - Returns the variation [axes] for the font.
- [`synthesis`](#synthesis) - Returns synthesis suggestions for this font with the given attributes.

---

## fontique::font::FontInfo::axes

*Function*

Returns the variation [axes] for the font.

[axes]: crate::AxisInfo

```rust
fn axes(self: &Self) -> &[AxisInfo]
```



## fontique::font::FontInfo::synthesis

*Function*

Returns synthesis suggestions for this font with the given attributes.

```rust
fn synthesis(self: &Self, width: FontWidth, style: FontStyle, weight: FontWeight) -> Synthesis
```



