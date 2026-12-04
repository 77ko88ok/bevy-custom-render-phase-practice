**harfrust > hb > face > ShapeOptions**

# Module: hb::face::ShapeOptions

## Contents

**Functions**

- [`scale`](#scale) - Sets the scale factor to use during shaping.

---

## harfrust::hb::face::ShapeOptions::scale

*Function*

Sets the scale factor to use during shaping.

The font scale is a number related to, but not the same as, font size.
Typically the client establishes a scale factor to be used between the
two. For example, 64, or 256, which would be the fractional-precision
part of the font scale. This is necessary because position and metric
values are integer types and you need to leave room for fractional
values in there.

For example, to set the font size to 20, with 64 levels of fractional
precision you would call provide a scale of `20 * 64`.

In the example above, even what font size 20 means is up to you. It
might be 20 pixels, or 20 points, or 20 millimeters. HarfRust does
not care about that.

The choice of scale is yours but needs to be consistent between what
you set here, and what you expect as output as well as the values
returned by [font functions](FontFuncs).

This defaults to `None` which means that no scale is applied-- positions
and metrics will be returned in font units.

```rust
fn scale(self: Self, scale: Option<i32>) -> Self
```



