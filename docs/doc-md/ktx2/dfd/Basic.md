**ktx2 > dfd > Basic**

# Module: dfd::Basic

## Contents

**Functions**

- [`from_format_with`](#from_format_with) - Creates a [`Basic`] DFD block for the given [`Format`](crate::Format),
- [`serialized_length`](#serialized_length) - Number of bytes the serialized form of this block will take up.

---

## ktx2::dfd::Basic::from_format_with

*Function*

Creates a [`Basic`] DFD block for the given [`Format`](crate::Format),
with optional overrides for transfer function, color primaries, color
model, and alpha premultiplication.

Returns the DFD block and the [`crate::Header::type_size`] that corresponds
to the provided format and overrides.

Parameters set to `None` use the format's natural defaults:

- `alpha_premultiplied` — when `true`, sets the
  [`ALPHA_PREMULTIPLIED`](DataFormatFlags::ALPHA_PREMULTIPLIED) flag,
  indicating that color channel values have already been scaled by the
  alpha channel. When `false` (the default), alpha is straight
  (non-premultiplied).

- `transfer_function` — overrides how encoded sample values are
  converted to linear light. The default depends on the format: sRGB
  format variants (e.g.
  [`R8G8B8A8_SRGB`](crate::Format::R8G8B8A8_SRGB)) default to
  [`TransferFunction::SRGB`]; all others default to
  [`TransferFunction::Linear`]. When you override the default
  transfer function, unlike with `srgb`-variant formats, the
  "alpha" channel is not automatically marked as linear by DFD generation,
  due to an ambiguity in the specification. See [this issue][ktx-spec-231].
  However, conventionally, the alpha channel of these formats is still expected to be linear.

- `color_primaries` — overrides the color primaries of the data.
  Defaults to [`ColorPrimaries::BT709`] (the sRGB/Rec. 709 primaries
  used by most consumer content).

- `color_model` — overrides the color model. Defaults to
  [`ColorModel::RGBSDA`] for most formats, [`ColorModel::YUVSDA`] for
  4:2:2 subsampled formats, or the intrinsic model for compressed
  formats. If this is changed from the default for the format,
  the dfd will be formally invalid, but this may be useful for
  some applications.

# Format-specific restrictions

Not all overrides are valid for all formats. The following restrictions
are enforced and will return an error if violated:

## Depth-stencil formats (e.g. [`D16_UNORM_S8_UINT`](crate::Format::D16_UNORM_S8_UINT), [`D32_SFLOAT_S8_UINT`](crate::Format::D32_SFLOAT_S8_UINT))

Depth-stencil formats have a fixed DFD layout. No overrides are
permitted: `alpha_premultiplied` must be `false`, and
`transfer_function`, `color_primaries`, and `color_model` must all be
`None`.

## Compressed formats (e.g. [`BC7_UNORM_BLOCK`](crate::Format::BC7_UNORM_BLOCK), [`ASTC_4x4_SRGB_BLOCK`](crate::Format::ASTC_4x4_SRGB_BLOCK))

Compressed formats must use their intrinsic color model (e.g.
[`ColorModel::BC7`], [`ColorModel::ASTC`]). The `color_model` parameter
must be `None`.

## sRGB variant rules

Formats that exist in both UNORM and SRGB variants (e.g.
[`R8G8B8A8_UNORM`](crate::Format::R8G8B8A8_UNORM) /
[`R8G8B8A8_SRGB`](crate::Format::R8G8B8A8_SRGB),
[`ASTC_4x4_UNORM_BLOCK`](crate::Format::ASTC_4x4_UNORM_BLOCK) /
[`ASTC_4x4_SRGB_BLOCK`](crate::Format::ASTC_4x4_SRGB_BLOCK)) have
strict transfer function requirements:

- UNORM variant (e.g.
  [`R8G8B8A8_UNORM`](crate::Format::R8G8B8A8_UNORM)): the transfer
  function must **not** be set to [`TransferFunction::SRGB`]. If you
  want sRGB encoding, use the SRGB variant of the format instead.

- SRGB variant (e.g.
  [`R8G8B8A8_SRGB`](crate::Format::R8G8B8A8_SRGB)): the transfer
  function **must** be [`TransferFunction::SRGB`] (or `None` to use
  the default). Overriding it to any other value is an error.

Formats without an sRGB counterpart (e.g.
[`R16_UNORM`](crate::Format::R16_UNORM),
[`R32_SFLOAT`](crate::Format::R32_SFLOAT),
[`ASTC_4x4_SFLOAT_BLOCK`](crate::Format::ASTC_4x4_SFLOAT_BLOCK))
have no transfer function restrictions.

# Errors

Returns a [`BuildError`] describing which constraint was
violated. See the variant documentation for details.

[ktx-spec-231]: https://github.com/KhronosGroup/KTX-Specification/issues/231

```rust
fn from_format_with(format: crate::Format, alpha_premultiplied: bool, transfer_function: Option<TransferFunction>, color_primaries: Option<ColorPrimaries>, color_model: Option<ColorModel>) -> Result<(Self, u32), BuildError>
```



## ktx2::dfd::Basic::serialized_length

*Function*

Number of bytes the serialized form of this block will take up.

```rust
fn serialized_length(self: &Self) -> usize
```



