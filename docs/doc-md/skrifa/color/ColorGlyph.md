**skrifa > color > ColorGlyph**

# Module: color::ColorGlyph

## Contents

**Functions**

- [`paint`](#paint) - Evaluates the paint graph at the specified location in variation space

---

## skrifa::color::ColorGlyph::paint

*Function*

Evaluates the paint graph at the specified location in variation space
and emits the results to the given painter.


For a COLRv1 glyph, traverses the COLRv1 paint graph and invokes drawing callbacks on a
specified [`ColorPainter`] trait object.  The traversal operates in font
units and will call `ColorPainter` methods with font unit values. This
means, if you want to draw a COLRv1 glyph at a particular font size, the
canvas needs to have a transformation matrix applied so that it scales down
the drawing operations to `font_size / upem`.

# Arguments

* `glyph_id` the `GlyphId` to be drawn.
* `location` coordinates for specifying a variation instance. This can be empty.
* `painter` a client-provided [`ColorPainter`] implementation receiving drawing callbacks.


```rust
fn paint<impl Into<LocationRef<'a>>, impl ColorPainter>(self: &Self, location: impl Trait, painter: & mut impl Trait) -> Result<(), PaintError>
```



