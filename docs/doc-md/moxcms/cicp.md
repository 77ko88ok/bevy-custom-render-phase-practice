**moxcms > cicp**

# Module: cicp

## Contents

**Structs**

- [`ColorPrimaries`](#colorprimaries)

**Enums**

- [`CicpColorPrimaries`](#cicpcolorprimaries) - See [Rec. ITU-T H.273 (12/2016)](https://www.itu.int/rec/T-REC-H.273-201612-I/en) Table 2
- [`MatrixCoefficients`](#matrixcoefficients) - Matrix Coefficients Enum (from ISO/IEC 23091-4 / MPEG CICP)
- [`TransferCharacteristics`](#transfercharacteristics) - See [Rec. ITU-T H.273 (12/2016)](https://www.itu.int/rec/T-REC-H.273-201612-I/en) Table 3

---

## moxcms::cicp::CicpColorPrimaries

*Enum*

See [Rec. ITU-T H.273 (12/2016)](https://www.itu.int/rec/T-REC-H.273-201612-I/en) Table 2
Values 0, 3, 13–21, 23–255 are all reserved so all map to the same variant

**Variants:**
- `Reserved` - For future use by ITU-T | ISO/IEC
- `Bt709` - Rec. ITU-R BT.709-6<br />
- `Unspecified` - Unspecified<br />
- `Bt470M` - Rec. ITU-R BT.470-6 System M (historical)<br />
- `Bt470Bg` - Rec. ITU-R BT.470-6 System B, G (historical) Rec. ITU-R BT.601-7 625<br />
- `Bt601` - Rec. ITU-R BT.601-7 525<br />
- `Smpte240` - SMPTE 240M (1999) (historical) (functionally the same as the value 6)<br />
- `GenericFilm` - Generic film (colour filters using Illuminant C)<br />
- `Bt2020` - Rec. ITU-R BT.2020-2<br />
- `Xyz` - SMPTE ST 428-1<br />
- `Smpte431` - SMPTE RP 431-2 (2011)<br />
- `Smpte432` - SMPTE EG 432-1 (2010)<br />
- `Ebu3213` - EBU Tech. 3213-E (1975)<br />

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryFrom**
  - `fn try_from(value: u8) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::cicp::ColorPrimaries

*Struct*

**Fields:**
- `red: crate::Chromaticity`
- `green: crate::Chromaticity`
- `blue: crate::Chromaticity`

**Methods:**

- `fn transform_to_xyz_d<impl XyYRepresentable>(self: Self, white_point: impl Trait) -> Matrix3d` - Returns RGB -> XYZ conversion matrix
- `fn transform_to_xyz<impl XyYRepresentable>(self: Self, white_point: impl Trait) -> Matrix3f` - Returns RGB -> XYZ conversion matrix

**Traits:** Copy

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(value: CicpColorPrimaries) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::cicp::MatrixCoefficients

*Enum*

Matrix Coefficients Enum (from ISO/IEC 23091-4 / MPEG CICP)

**Variants:**
- `Identity`
- `Bt709`
- `Unspecified`
- `Reserved`
- `Fcc`
- `Bt470Bg`
- `Smpte170m`
- `Smpte240m`
- `YCgCo`
- `Bt2020Ncl`
- `Bt2020Cl`
- `Smpte2085`
- `ChromaticityDerivedNCL`
- `ChromaticityDerivedCL`
- `ICtCp`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryFrom**
  - `fn try_from(value: u8) -> Result<Self, CmsError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## moxcms::cicp::TransferCharacteristics

*Enum*

See [Rec. ITU-T H.273 (12/2016)](https://www.itu.int/rec/T-REC-H.273-201612-I/en) Table 3
Values 0, 3, 19–255 are all reserved so all map to the same variant

**Variants:**
- `Reserved` - For future use by ITU-T | ISO/IEC
- `Bt709` - Rec. ITU-R BT.709-6<br />
- `Unspecified` - Image characteristics are unknown or are determined by the application.<br />
- `Bt470M` - Rec. ITU-R BT.470-6 System M (historical)<br />
- `Bt470Bg` - Rec. ITU-R BT.470-6 System B, G (historical)<br />
- `Bt601` - Rec. ITU-R BT.601-7 525 or 625<br />
- `Smpte240` - SMPTE 240M (1999) (historical)<br />
- `Linear` - Linear transfer characteristics<br />
- `Log100` - Logarithmic transfer characteristic (100:1 range)<br />
- `Log100sqrt10` - Logarithmic transfer characteristic (100 * Sqrt( 10 ) : 1 range)<br />
- `Iec61966` - IEC 61966-2-4<br />
- `Bt1361` - Rec. ITU-R BT.1361-0 extended colour gamut system (historical)<br />
- `Srgb` - IEC 61966-2-1 sRGB or sYCC<br />
- `Bt202010bit` - Rec. ITU-R BT.2020-2 (10-bit system)<br />
- `Bt202012bit` - Rec. ITU-R BT.2020-2 (12-bit system)<br />
- `Smpte2084` - SMPTE ST 2084 for 10-, 12-, 14- and 16-bitsystems<br />
- `Smpte428` - SMPTE ST 428-1<br />
- `Hlg` - ARIB STD-B67<br />

**Methods:**

- `fn linearize(self: Self, v: f64) -> f64`
- `fn gamma(self: Self, v: f64) -> f64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(value: u8) -> Result<Self, <Self as >::Error>`



