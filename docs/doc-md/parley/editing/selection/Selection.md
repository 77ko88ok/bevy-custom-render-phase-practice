**parley > editing > selection > Selection**

# Module: editing::selection::Selection

## Contents

**Functions**

- [`geometry_with`](#geometry_with) - Invokes `f` with the sequence of rectangles which represent the visual
- [`text_range`](#text_range) - Returns the underlying text range of the selection.

---

## parley::editing::selection::Selection::geometry_with

*Function*

Invokes `f` with the sequence of rectangles which represent the visual
geometry of this selection for the given layout, and the indices of the
lines to which they belong.

This avoids allocation if the intent is to render the rectangles
immediately.

```rust
fn geometry_with<B, impl FnMut(BoundingBox, usize)>(self: &Self, layout: &Layout<B>, f: impl Trait)
```



## parley::editing::selection::Selection::text_range

*Function*

Returns the underlying text range of the selection.

```rust
fn text_range(self: &Self) -> Range<usize>
```



