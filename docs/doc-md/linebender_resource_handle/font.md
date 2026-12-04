**linebender_resource_handle > font**

# Module: font

## Contents

**Structs**

- [`FontData`](#fontdata) - Owned shareable font resource.

---

## linebender_resource_handle::font::FontData

*Struct*

Owned shareable font resource.

**Fields:**
- `data: crate::Blob<u8>` - Blob containing the content of the font file.
- `index: u32` - Index of the font in a collection, or 0 for a single font.

**Methods:**

- `fn new(data: Blob<u8>, index: u32) -> Self` - Creates a new font with the given data and collection index.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



