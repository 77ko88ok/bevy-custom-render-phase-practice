**ktx2 > dfd > generate**

# Module: dfd::generate

## Contents

**Enums**

- [`BuildError`](#builderror) - Error type for DFD generation and validation.

---

## ktx2::dfd::generate::BuildError

*Enum*

Error type for DFD generation and validation.

**Variants:**
- `UnsupportedFormat` - The [`Format`] is not recognized by the DFD generation table.
- `DepthStencilPremultipliedAlpha` - Premultiplied alpha was requested for a depth-stencil format, which has
- `DepthStencilTransferFunction` - A transfer function override was specified for a depth-stencil format.
- `DepthStencilColorPrimaries` - A color primaries override was specified for a depth-stencil format.
- `DepthStencilColorModel` - A color model override was specified for a depth-stencil format.
- `CompressedColorModel` - A color model override was specified for a compressed format. Compressed
- `SrgbTransferNotAllowed` - The transfer function was set to sRGB, but this format has a dedicated
- `SrgbTransferRequired` - The transfer function was overridden to a non-sRGB value, but this

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



