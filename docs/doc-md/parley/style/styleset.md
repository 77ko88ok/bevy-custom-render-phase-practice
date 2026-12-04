**parley > style > styleset**

# Module: style::styleset

## Contents

**Structs**

- [`StyleSet`](#styleset) - A long-lived collection of [`StyleProperties`](super::StyleProperty), containing at

---

## parley::style::styleset::StyleSet

*Struct*

A long-lived collection of [`StyleProperties`](super::StyleProperty), containing at
most one of each property.

This is used by [`PlainEditor`](crate::editing::PlainEditor) to provide a reasonably ergonomic
mutable API for styles applied to all text managed by it.
This can be accessed using [`PlainEditor::edit_styles`](crate::editing::PlainEditor::edit_styles).

These styles do not have a corresponding range, and are generally unsuited for rich text.

**Generic Parameters:**
- Brush

**Tuple Struct**: `()`

**Methods:**

- `fn new(font_size: f32) -> Self` - Create a new collection of styles.
- `fn insert(self: & mut Self, style: crate::StyleProperty<'static, Brush>) -> Option<crate::StyleProperty<'static, Brush>>` - Add `style` to this collection, returning any overwritten value.
- `fn retain<impl FnMut(&StyleProperty<Brush>) -> bool>(self: & mut Self, f: impl Trait)` - [Retain](alloc::vec::Vec::retain) only the styles for which `f` returns true.
- `fn remove(self: & mut Self, property: Discriminant<crate::StyleProperty<'static, Brush>>) -> Option<crate::StyleProperty<'static, Brush>>` - Remove the style with the discriminant `property`.
- `fn inner(self: &Self) -> &HashMap<Discriminant<crate::StyleProperty<'static, Brush>>, crate::StyleProperty<'static, Brush>>` - Read the raw underlying storage of this.
- `fn clear(self: & mut Self)` - Clear all styles.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



