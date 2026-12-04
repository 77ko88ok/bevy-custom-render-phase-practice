**zeno > mask**

# Module: mask

## Contents

**Structs**

- [`Mask`](#mask) - Builder for configuring and rendering a mask.

**Enums**

- [`Format`](#format) - The desired output image format for rendering.

---

## zeno::mask::Format

*Enum*

The desired output image format for rendering.

**Variants:**
- `Alpha` - 8-bit alpha mask.
- `Subpixel` - 32-bit RGBA subpixel mask with 1/3 pixel offsets for the red and
- `CustomSubpixel([f32; 3])` - 32-bit RGBA subpixel mask with custom offsets.

**Methods:**

- `fn subpixel_bgra() -> Self` - Creates a format for BGRA subpixel rendering.
- `fn buffer_size(self: Self, width: u32, height: u32) -> usize` - Returns the necessary buffer size to hold an image of the specified

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zeno::mask::Mask

*Struct*

Builder for configuring and rendering a mask.

**Generic Parameters:**
- 'a
- 's
- D

**Methods:**

- `fn new(data: D) -> Self` - Creates a new mask builder for the specified path data.
- `fn with_scratch(data: D, scratch: &'s  mut Scratch) -> Self` - Creates a new mask builder for the specified path data and scratch memory.
- `fn style<impl Into<Style<'a>>>(self: & mut Self, style: impl Trait) -> & mut Self` - Sets the style of the path. The default is a non-zero fill.
- `fn transform(self: & mut Self, transform: Option<Transform>) -> & mut Self` - Sets the transformation matrix of the path.
- `fn format(self: & mut Self, format: Format) -> & mut Self` - Sets the desired format of the mask. The default value is an 8-bit
- `fn origin(self: & mut Self, origin: Origin) -> & mut Self` - Sets the origin that defines the coordinate system for the mask.
- `fn offset<impl Into<Vector>>(self: & mut Self, offset: impl Trait) -> & mut Self` - Sets the offset for the path's rendered bounds. To translate both the
- `fn size(self: & mut Self, width: u32, height: u32) -> & mut Self` - Sets an explicit size for the mask. If left unspecified, the size will
- `fn render_offset<impl Into<Vector>>(self: & mut Self, offset: impl Trait) -> & mut Self` - Sets an additional rendering offset for the mask. This offset does not
- `fn inspect<impl FnMut(Format, u32, u32)>(self: & mut Self, f: impl Trait) -> & mut Self` - Invokes a closure with the format, width and height of the mask provided
- `fn render_into(self: &Self, buffer: & mut [u8], pitch: Option<usize>) -> Placement` - Renders the mask into a byte buffer. If specified, the pitch describes
- `fn render(self: &Self) -> (Vec<u8>, Placement)` - Renders the mask to a newly allocated buffer.



