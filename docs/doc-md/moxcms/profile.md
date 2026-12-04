**moxcms > profile**

# Module: profile

## Contents

**Structs**

- [`CicpProfile`](#cicpprofile) - A [Coding Independent Code Point](https://en.wikipedia.org/wiki/Coding-independent_code_points).
- [`ColorProfile`](#colorprofile) - ICC Profile representation
- [`DescriptionString`](#descriptionstring)
- [`LocalizableString`](#localizablestring)
- [`LutDataType`](#lutdatatype)
- [`LutMultidimensionalType`](#lutmultidimensionaltype)
- [`Measurement`](#measurement)
- [`ParsingOptions`](#parsingoptions)
- [`ViewingConditions`](#viewingconditions)

**Enums**

- [`DataColorSpace`](#datacolorspace)
- [`LutStore`](#lutstore)
- [`LutType`](#luttype)
- [`LutWarehouse`](#lutwarehouse)
- [`MeasurementGeometry`](#measurementgeometry)
- [`ProfileClass`](#profileclass)
- [`ProfileSignature`](#profilesignature)
- [`ProfileText`](#profiletext)
- [`ProfileVersion`](#profileversion)
- [`RenderingIntent`](#renderingintent)
- [`StandardIlluminant`](#standardilluminant)
- [`StandardObserver`](#standardobserver)
- [`TechnologySignatures`](#technologysignatures)

---

## moxcms::profile::CicpProfile

*Struct*

A [Coding Independent Code Point](https://en.wikipedia.org/wiki/Coding-independent_code_points).

**Fields:**
- `color_primaries: crate::cicp::CicpColorPrimaries`
- `transfer_characteristics: crate::cicp::TransferCharacteristics`
- `matrix_coefficients: crate::cicp::MatrixCoefficients`
- `full_range: bool`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::profile::ColorProfile

*Struct*

ICC Profile representation

**Fields:**
- `pcs: DataColorSpace`
- `color_space: DataColorSpace`
- `profile_class: ProfileClass`
- `rendering_intent: RenderingIntent`
- `red_colorant: crate::Xyzd`
- `green_colorant: crate::Xyzd`
- `blue_colorant: crate::Xyzd`
- `white_point: crate::Xyzd`
- `black_point: Option<crate::Xyzd>`
- `media_white_point: Option<crate::Xyzd>`
- `luminance: Option<crate::Xyzd>`
- `measurement: Option<Measurement>`
- `red_trc: Option<crate::trc::ToneReprCurve>`
- `green_trc: Option<crate::trc::ToneReprCurve>`
- `blue_trc: Option<crate::trc::ToneReprCurve>`
- `gray_trc: Option<crate::trc::ToneReprCurve>`
- `cicp: Option<CicpProfile>`
- `chromatic_adaptation: Option<crate::Matrix3d>`
- `lut_a_to_b_perceptual: Option<LutWarehouse>`
- `lut_a_to_b_colorimetric: Option<LutWarehouse>`
- `lut_a_to_b_saturation: Option<LutWarehouse>`
- `lut_b_to_a_perceptual: Option<LutWarehouse>`
- `lut_b_to_a_colorimetric: Option<LutWarehouse>`
- `lut_b_to_a_saturation: Option<LutWarehouse>`
- `gamut: Option<LutWarehouse>`
- `copyright: Option<ProfileText>`
- `description: Option<ProfileText>`
- `device_manufacturer: Option<ProfileText>`
- `device_model: Option<ProfileText>`
- `char_target: Option<ProfileText>`
- `viewing_conditions: Option<ViewingConditions>`
- `viewing_conditions_description: Option<ProfileText>`
- `technology: Option<TechnologySignatures>`
- `calibration_date: Option<crate::dat::ColorDateTime>`
- `creation_date_time: crate::dat::ColorDateTime`

**Methods:**

- `fn version(self: &Self) -> ProfileVersion` - Returns profile version
- `fn new_from_slice(slice: &[u8]) -> Result<Self, CmsError>`
- `fn new_from_slice_with_options(slice: &[u8], options: ParsingOptions) -> Result<Self, CmsError>`
- `fn colorant_matrix(self: &Self) -> Matrix3d`
- `fn colorants_matrix(white_point: XyY, primaries: ColorPrimaries) -> Matrix3d` - Computes colorants matrix. Returns not transposed matrix.
- `fn update_rgb_colorimetry(self: & mut Self, white_point: XyY, primaries: ColorPrimaries)` - Updates RGB triple colorimetry from 3 [Chromaticity] and white point
- `fn update_rgb_colorimetry_triplet(self: & mut Self, white_point: XyY, red_xyz: Xyzd, green_xyz: Xyzd, blue_xyz: Xyzd)` - Updates RGB triple colorimetry from 3 [Xyzd] and white point
- `fn update_rgb_colorimetry_from_cicp(self: & mut Self, cicp: CicpProfile) -> bool` - Updates RGB triple colorimetry from CICP
- `fn rgb_to_xyz(xyz_matrix: Matrix3f, wp: Xyz) -> Matrix3f`
- `fn rgb_to_xyz_d(xyz_matrix: Matrix3d, wp: Xyzd) -> Matrix3d` - If Primaries is invalid will return invalid matrix on const context.
- `fn rgb_to_xyz_matrix(self: &Self) -> Matrix3d` - Returns the RGB to XYZ transformation matrix.
- `fn transform_matrix(self: &Self, dest: &ColorProfile) -> Matrix3d` - Computes transform matrix RGB -> XYZ -> RGB
- `fn profile_volume(self: &Self) -> Option<f32>` - Returns volume of colors stored in profile
- `fn new_from_cicp(cicp_color_primaries: CicpProfile) -> ColorProfile` - Creates new profile from CICP
- `fn new_srgb() -> ColorProfile` - Creates new sRGB profile
- `fn new_adobe_rgb() -> ColorProfile` - Creates new Adobe RGB profile
- `fn new_display_p3() -> ColorProfile` - Creates new Display P3 profile
- `fn new_display_p3_pq() -> ColorProfile` - Creates new Display P3 PQ profile
- `fn new_dci_p3() -> ColorProfile` - Creates new DCI P3 profile
- `fn new_pro_photo_rgb() -> ColorProfile` - Creates new ProPhoto RGB profile
- `fn new_bt2020() -> ColorProfile` - Creates new Bt.2020 profile
- `fn new_bt2020_pq() -> ColorProfile` - Creates new Bt.2020 PQ profile
- `fn new_bt2020_hlg() -> ColorProfile` - Creates new Bt.2020 HLG profile
- `fn new_gray_with_gamma(gamma: f32) -> ColorProfile` - Creates new Monochrome profile
- `fn new_aces_aces_2065_1_linear() -> ColorProfile` - Creates new ACES 2065-1/AP0 profile
- `fn new_aces_cg_linear() -> ColorProfile` - Creates new ACEScg profile
- `fn new_lab() -> ColorProfile` - Creates new Generic CIE LAB profile
- `fn encode(self: &Self) -> Result<Vec<u8>, CmsError>` - Encodes profile
- `fn is_matrix_shaper(self: &Self) -> bool` - Checks if profile is valid *Matrix Shaper* profile
- `fn create_transform_16bit(self: &Self, src_layout: Layout, dst_pr: &ColorProfile, dst_layout: Layout, options: TransformOptions) -> Result<Arc<Transform16BitExecutor>, CmsError>` - Creates transform between source and destination profile
- `fn create_transform_12bit(self: &Self, src_layout: Layout, dst_pr: &ColorProfile, dst_layout: Layout, options: TransformOptions) -> Result<Arc<Transform16BitExecutor>, CmsError>` - Creates transform between source and destination profile
- `fn create_transform_10bit(self: &Self, src_layout: Layout, dst_pr: &ColorProfile, dst_layout: Layout, options: TransformOptions) -> Result<Arc<Transform16BitExecutor>, CmsError>` - Creates transform between source and destination profile
- `fn create_transform_f32(self: &Self, src_layout: Layout, dst_pr: &ColorProfile, dst_layout: Layout, options: TransformOptions) -> Result<Arc<TransformF32Executor>, CmsError>` - Creates transform between source and destination profile
- `fn create_transform_f64(self: &Self, src_layout: Layout, dst_pr: &ColorProfile, dst_layout: Layout, options: TransformOptions) -> Result<Arc<TransformF64Executor>, CmsError>` - Creates transform between source and destination profile
- `fn create_transform_8bit(self: &Self, src_layout: Layout, dst_pr: &ColorProfile, dst_layout: Layout, options: TransformOptions) -> Result<Arc<Transform8BitExecutor>, CmsError>` - Creates transform between source and destination profile
- `fn build_8bit_lin_table(self: &Self, trc: &Option<ToneReprCurve>) -> Result<Box<[f32; 256]>, CmsError>` - Produces LUT for 8 bit tone linearization
- `fn build_gray_linearize_table<T, const N, const BIT_DEPTH>(self: &Self) -> Result<Box<[f32; N]>, CmsError>` - Produces LUT for Gray transfer curve with N depth
- `fn build_r_linearize_table<T, const N, const BIT_DEPTH>(self: &Self, use_cicp: bool) -> Result<Box<[f32; N]>, CmsError>` - Produces LUT for Red transfer curve with N depth
- `fn build_g_linearize_table<T, const N, const BIT_DEPTH>(self: &Self, use_cicp: bool) -> Result<Box<[f32; N]>, CmsError>` - Produces LUT for Green transfer curve with N depth
- `fn build_b_linearize_table<T, const N, const BIT_DEPTH>(self: &Self, use_cicp: bool) -> Result<Box<[f32; N]>, CmsError>` - Produces LUT for Blue transfer curve with N depth
- `fn build_8bit_gamma_table(self: &Self, trc: &Option<ToneReprCurve>, use_cicp: bool) -> Result<Box<[u16; 65536]>, CmsError>` - Build gamma table for 8 bit depth
- `fn build_10bit_gamma_table(self: &Self, trc: &Option<ToneReprCurve>, use_cicp: bool) -> Result<Box<[u16; 65536]>, CmsError>` - Build gamma table for 10 bit depth
- `fn build_12bit_gamma_table(self: &Self, trc: &Option<ToneReprCurve>, use_cicp: bool) -> Result<Box<[u16; 65536]>, CmsError>` - Build gamma table for 12 bit depth
- `fn build_16bit_gamma_table(self: &Self, trc: &Option<ToneReprCurve>, use_cicp: bool) -> Result<Box<[u16; 65536]>, CmsError>` - Build gamma table for 16 bit depth
- `fn build_gamma_table<T, const BUCKET, const N, const BIT_DEPTH>(self: &Self, trc: &Option<ToneReprCurve>, use_cicp: bool) -> Result<Box<[T; BUCKET]>, CmsError>` - Builds gamma table checking CICP for Transfer characteristics first.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::profile::DataColorSpace

*Enum*

**Variants:**
- `Xyz`
- `Lab`
- `Luv`
- `YCbr`
- `Yxy`
- `Rgb`
- `Gray`
- `Hsv`
- `Hls`
- `Cmyk`
- `Cmy`
- `Color2`
- `Color3`
- `Color4`
- `Color5`
- `Color6`
- `Color7`
- `Color8`
- `Color9`
- `Color10`
- `Color11`
- `Color12`
- `Color13`
- `Color14`
- `Color15`

**Methods:**

- `fn check_layout(self: Self, layout: Layout) -> Result<(), CmsError>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(value: u32) -> Result<Self, <Self as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## moxcms::profile::DescriptionString

*Struct*

**Fields:**
- `ascii_string: String`
- `unicode_language_code: u32`
- `unicode_string: String`
- `script_code_code: i8`
- `mac_string: String`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::profile::LocalizableString

*Struct*

**Fields:**
- `language: String` - An ISO 639-1 value is expected; any text w. more than two symbols will be truncated
- `country: String` - An ISO 3166-1 value is expected; any text w. more than two symbols will be truncated
- `value: String`

**Methods:**

- `fn new(language: String, country: String, value: String) -> Self` - Creates new localizable string

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::profile::LutDataType

*Struct*

**Fields:**
- `num_input_channels: u8`
- `num_output_channels: u8`
- `num_clut_grid_points: u8`
- `matrix: crate::Matrix3d`
- `num_input_table_entries: u16`
- `num_output_table_entries: u16`
- `input_table: LutStore`
- `clut_table: LutStore`
- `output_table: LutStore`
- `lut_type: LutType`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::profile::LutMultidimensionalType

*Struct*

**Fields:**
- `num_input_channels: u8`
- `num_output_channels: u8`
- `grid_points: [u8; 16]`
- `clut: Option<LutStore>`
- `a_curves: Vec<crate::trc::ToneReprCurve>`
- `b_curves: Vec<crate::trc::ToneReprCurve>`
- `m_curves: Vec<crate::trc::ToneReprCurve>`
- `matrix: crate::Matrix3d`
- `bias: crate::Vector3d`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::profile::LutStore

*Enum*

**Variants:**
- `Store8(Vec<u8>)`
- `Store16(Vec<u16>)`

**Methods:**

- `fn to_clut_f32(self: &Self) -> Vec<f32>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::profile::LutType

*Enum*

**Variants:**
- `Lut8`
- `Lut16`
- `LutMab`
- `LutMba`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(value: u32) -> Result<Self, <Self as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## moxcms::profile::LutWarehouse

*Enum*

**Variants:**
- `Lut(LutDataType)`
- `Multidimensional(LutMultidimensionalType)`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::profile::Measurement

*Struct*

**Fields:**
- `observer: StandardObserver`
- `backing: crate::matrix::Xyz`
- `geometry: MeasurementGeometry`
- `flare: f32`
- `illuminant: StandardIlluminant`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## moxcms::profile::MeasurementGeometry

*Enum*

**Variants:**
- `Unknown`
- `D45to45` - 0°:45° or 45°:0°
- `D0to0` - 0°:d or d:0°

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: u32) -> Self`



## moxcms::profile::ParsingOptions

*Struct*

**Fields:**
- `max_profile_size: usize`
- `max_allowed_clut_size: usize`
- `max_allowed_trc_size: usize`

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::profile::ProfileClass

*Enum*

**Variants:**
- `InputDevice`
- `DisplayDevice`
- `OutputDevice`
- `DeviceLink`
- `ColorSpace`
- `Abstract`
- `Named`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **TryFrom**
  - `fn try_from(value: u32) -> Result<Self, <Self as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## moxcms::profile::ProfileSignature

*Enum*

**Variants:**
- `Acsp`

**Traits:** Copy, Eq

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(value: u32) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## moxcms::profile::ProfileText

*Enum*

**Variants:**
- `PlainString(String)`
- `Localizable(Vec<LocalizableString>)`
- `Description(DescriptionString)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::profile::ProfileVersion

*Enum*

**Variants:**
- `V2_0`
- `V2_1`
- `V2_2`
- `V2_3`
- `V2_4`
- `V4_0`
- `V4_1`
- `V4_2`
- `V4_3`
- `V4_4`
- `Unknown`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TryFrom**
  - `fn try_from(value: u32) -> Result<Self, <Self as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## moxcms::profile::RenderingIntent

*Enum*

**Variants:**
- `AbsoluteColorimetric`
- `Saturation`
- `RelativeColorimetric`
- `Perceptual`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **TryFrom**
  - `fn try_from(value: u32) -> Result<Self, <Self as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## moxcms::profile::StandardIlluminant

*Enum*

**Variants:**
- `Unknown`
- `D50`
- `D65`
- `D93`
- `F2`
- `D55`
- `A`
- `EquiPower`
- `F8`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: u32) -> Self`



## moxcms::profile::StandardObserver

*Enum*

**Variants:**
- `D50`
- `D65`
- `Unknown`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: u32) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::profile::TechnologySignatures

*Enum*

**Variants:**
- `FilmScanner`
- `DigitalCamera`
- `ReflectiveScanner`
- `InkJetPrinter`
- `ThermalWaxPrinter`
- `ElectrophotographicPrinter`
- `ElectrostaticPrinter`
- `DyeSublimationPrinter`
- `PhotographicPaperPrinter`
- `FilmWriter`
- `VideoMonitor`
- `VideoCamera`
- `ProjectionTelevision`
- `CathodeRayTubeDisplay`
- `PassiveMatrixDisplay`
- `ActiveMatrixDisplay`
- `LiquidCrystalDisplay`
- `OrganicLedDisplay`
- `PhotoCd`
- `PhotographicImageSetter`
- `Gravure`
- `OffsetLithography`
- `Silkscreen`
- `Flexography`
- `MotionPictureFilmScanner`
- `MotionPictureFilmRecorder`
- `DigitalMotionPictureCamera`
- `DigitalCinemaProjector`
- `Unknown(u32)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(value: u32) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::profile::ViewingConditions

*Struct*

**Fields:**
- `illuminant: crate::matrix::Xyz`
- `surround: crate::matrix::Xyz`
- `observer: StandardObserver`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



