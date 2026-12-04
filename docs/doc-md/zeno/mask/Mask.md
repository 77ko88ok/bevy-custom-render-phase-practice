**zeno > mask > Mask**

# Module: mask::Mask

## Contents

**Functions**

- [`offset`](#offset) - Sets the offset for the path's rendered bounds. To translate both the
- [`render_offset`](#render_offset) - Sets an additional rendering offset for the mask. This offset does not
- [`with_scratch`](#with_scratch) - Creates a new mask builder for the specified path data and scratch memory.

---

## zeno::mask::Mask::offset

*Function*

Sets the offset for the path's rendered bounds. To translate both the
path and its rendered bounding box, set both [`Self::offset`] and
[`Self::render_offset`].

```rust
fn offset<impl Into<Vector>>(self: & mut Self, offset: impl Trait) -> & mut Self
```



## zeno::mask::Mask::render_offset

*Function*

Sets an additional rendering offset for the mask. This offset does not
affect bounds or size computations and is only applied during
rendering.

```rust
fn render_offset<impl Into<Vector>>(self: & mut Self, offset: impl Trait) -> & mut Self
```



## zeno::mask::Mask::with_scratch

*Function*

Creates a new mask builder for the specified path data and scratch memory.

```rust
fn with_scratch(data: D, scratch: &'s  mut Scratch) -> Self
```



