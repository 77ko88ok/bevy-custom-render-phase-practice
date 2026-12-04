**swash > scale > Scaler**

# Module: scale::Scaler

## Contents

**Functions**

- [`scale_bitmap`](#scale_bitmap) - Scales a bitmap for the specified glyph and mode.
- [`scale_color_bitmap`](#scale_color_bitmap) - Scales a color bitmap for the specified glyph and mode.
- [`scale_color_outline`](#scale_color_outline) - Scales a color outline for the specified glyph.
- [`scale_color_outline_into`](#scale_color_outline_into) - Scales a color outline for the specified glyph into the provided outline.
- [`scale_outline`](#scale_outline) - Scales an outline for the specified glyph.
- [`scale_outline_into`](#scale_outline_into) - Scales an outline for the specified glyph into the provided outline.

---

## swash::scale::Scaler::scale_bitmap

*Function*

Scales a bitmap for the specified glyph and mode.

```rust
fn scale_bitmap(self: & mut Self, glyph_id: u16, strike: StrikeWith) -> Option<Image>
```



## swash::scale::Scaler::scale_color_bitmap

*Function*

Scales a color bitmap for the specified glyph and mode.

```rust
fn scale_color_bitmap(self: & mut Self, glyph_id: u16, strike: StrikeWith) -> Option<Image>
```



## swash::scale::Scaler::scale_color_outline

*Function*

Scales a color outline for the specified glyph.

```rust
fn scale_color_outline(self: & mut Self, glyph_id: GlyphId) -> Option<Outline>
```



## swash::scale::Scaler::scale_color_outline_into

*Function*

Scales a color outline for the specified glyph into the provided outline.

```rust
fn scale_color_outline_into(self: & mut Self, glyph_id: GlyphId, outline: & mut Outline) -> bool
```



## swash::scale::Scaler::scale_outline

*Function*

Scales an outline for the specified glyph.

```rust
fn scale_outline(self: & mut Self, glyph_id: GlyphId) -> Option<Outline>
```



## swash::scale::Scaler::scale_outline_into

*Function*

Scales an outline for the specified glyph into the provided outline.

```rust
fn scale_outline_into(self: & mut Self, glyph_id: GlyphId, outline: & mut Outline) -> bool
```



