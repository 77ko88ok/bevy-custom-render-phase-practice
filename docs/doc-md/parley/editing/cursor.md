**parley > editing > cursor**

# Module: editing::cursor

## Contents

**Structs**

- [`Cursor`](#cursor) - Defines a position with a text layout.

---

## parley::editing::cursor::Cursor

*Struct*

Defines a position with a text layout.

**Methods:**

- `fn from_byte_index<B>(layout: &Layout<B>, index: usize, affinity: Affinity) -> Self` - Creates a new cursor from the given byte index and affinity.
- `fn from_point<B>(layout: &Layout<B>, x: f32, y: f32) -> Self` - Creates a new cursor from the given coordinates.
- `fn index(self: &Self) -> usize` - Returns the logical text index of the cursor.
- `fn affinity(self: &Self) -> Affinity` - Returns the affinity of the cursor.
- `fn refresh<B>(self: &Self, layout: &Layout<B>) -> Self` - Returns a new cursor that is guaranteed to be within the bounds of the
- `fn previous_visual<B>(self: &Self, layout: &Layout<B>) -> Self` - Returns a new cursor that is positioned at the previous cluster boundary
- `fn next_visual<B>(self: &Self, layout: &Layout<B>) -> Self` - Returns a new cursor that is positioned at the next cluster boundary
- `fn next_visual_word<B>(self: &Self, layout: &Layout<B>) -> Self` - Returns a new cursor that is positioned at the next word boundary
- `fn previous_visual_word<B>(self: &Self, layout: &Layout<B>) -> Self` - Returns a new cursor that is positioned at the previous word boundary
- `fn next_logical_word<B>(self: &Self, layout: &Layout<B>) -> Self` - Returns a new cursor that is positioned at the next word boundary
- `fn previous_logical_word<B>(self: &Self, layout: &Layout<B>) -> Self` - Returns a new cursor that is positioned at the previous word boundary
- `fn geometry<B>(self: &Self, layout: &Layout<B>, width: f32) -> BoundingBox` - Returns a rectangle that represents the visual geometry of the cursor
- `fn logical_clusters<'a, B>(self: &Self, layout: &'a Layout<B>) -> [Option<Cluster<'a, B>>; 2]` - Returns the pair of clusters that logically bound the cursor
- `fn visual_clusters<'a, B>(self: &Self, layout: &'a Layout<B>) -> [Option<Cluster<'a, B>>; 2]` - Returns the pair of clusters that visually bound the cursor

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



