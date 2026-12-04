**swash > scale > Render**

# Module: scale::Render

## Contents

**Functions**

- [`format`](#format) - Specifies the target format for rasterizing an outline. Default is
- [`offset`](#offset) - Specifies an additional offset to apply when rasterizing an outline.
- [`render`](#render) - Renders the specified glyph using the current configuration.

---

## swash::scale::Render::format

*Function*

Specifies the target format for rasterizing an outline. Default is
[`Format::Alpha`].

```rust
fn format(self: & mut Self, format: Format) -> & mut Self
```



## swash::scale::Render::offset

*Function*

Specifies an additional offset to apply when rasterizing an outline.
Default is `(0, 0)`.

```rust
fn offset(self: & mut Self, offset: Vector) -> & mut Self
```



## swash::scale::Render::render

*Function*

Renders the specified glyph using the current configuration.

```rust
fn render(self: &Self, scaler: & mut Scaler, glyph_id: GlyphId) -> Option<Image>
```



