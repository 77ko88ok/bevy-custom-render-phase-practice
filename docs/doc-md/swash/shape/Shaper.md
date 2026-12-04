**swash > shape > Shaper**

# Module: shape::Shaper

## Contents

**Functions**

- [`add_str`](#add_str) - Adds a string to the shaper.
- [`normalized_coords`](#normalized_coords) - Returns the current normalized variation coordinates in use by the
- [`shape_with`](#shape_with) - Shapes the text and invokes the specified closure with each

---

## swash::shape::Shaper::add_str

*Function*

Adds a string to the shaper.

```rust
fn add_str(self: & mut Self, s: &str)
```



## swash::shape::Shaper::normalized_coords

*Function*

Returns the current normalized variation coordinates in use by the
shaper.

```rust
fn normalized_coords(self: &Self) -> &[NormalizedCoord]
```



## swash::shape::Shaper::shape_with

*Function*

Shapes the text and invokes the specified closure with each
resulting glyph cluster.

```rust
fn shape_with<impl FnMut(&GlyphCluster)>(self: Self, f: impl Trait)
```



