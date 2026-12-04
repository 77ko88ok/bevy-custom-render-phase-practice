**skrifa > outline > OutlineGlyph**

# Module: outline::OutlineGlyph

## Contents

**Functions**

- [`draw_memory_size`](#draw_memory_size) - Returns the size (in bytes) of the temporary memory required to draw
- [`format`](#format) - Returns the underlying source format for this outline.

---

## skrifa::outline::OutlineGlyph::draw_memory_size

*Function*

Returns the size (in bytes) of the temporary memory required to draw
this outline.

This is used to compute the size of the memory buffer required for the
[`DrawSettings::with_memory`] method.

The `hinting` parameter determines which hinting method, if any, will
be used for drawing which has an effect on memory requirements.

The appropriate hinting types are as follows:

| For draw settings                  | Use hinting           |
|------------------------------------|-----------------------|
| [`DrawSettings::unhinted`]         | [`Hinting::None`]     |
| [`DrawSettings::hinted`]           | [`Hinting::Embedded`] |

```rust
fn draw_memory_size(self: &Self, hinting: Hinting) -> usize
```



## skrifa::outline::OutlineGlyph::format

*Function*

Returns the underlying source format for this outline.

```rust
fn format(self: &Self) -> OutlineGlyphFormat
```



