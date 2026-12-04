**swash > scale > image**

# Module: scale::image

## Contents

**Structs**

- [`Image`](#image) - Scaled glyph image.

**Enums**

- [`Content`](#content) - Content of a scaled glyph image.

---

## swash::scale::image::Content

*Enum*

Content of a scaled glyph image.

**Variants:**
- `Mask` - 8-bit alpha mask.
- `SubpixelMask` - 32-bit RGBA subpixel mask.
- `Color` - 32-bit RGBA bitmap.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## swash::scale::image::Image

*Struct*

Scaled glyph image.

**Fields:**
- `source: super::Source` - Source of the image.
- `content: Content` - Content of the image.
- `placement: zeno::Placement` - Offset and size of the image.
- `data: alloc::vec::Vec<u8>` - Raw image data.

**Methods:**

- `fn new() -> Self` - Creates a new empty scaled image.
- `fn clear(self: & mut Self)` - Resets the image to a default state.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



