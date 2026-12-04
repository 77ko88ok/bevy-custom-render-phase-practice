**read_fonts > tables > colr**

# Module: tables::colr

## Contents

**Structs**

- [`Affine2x3`](#affine2x3) - [Affine2x3](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-12-and-13-painttransform-paintvartransform) record
- [`BaseGlyph`](#baseglyph) - [BaseGlyph](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyph-and-layer-records) record
- [`BaseGlyphList`](#baseglyphlist) - [BaseGlyphList](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) table
- [`BaseGlyphPaint`](#baseglyphpaint) - [BaseGlyphPaint](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) record
- [`Clip`](#clip) - [Clip](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) record
- [`ClipBoxFormat1`](#clipboxformat1) - [ClipBoxFormat1](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) record
- [`ClipBoxFormat2`](#clipboxformat2) - [ClipBoxFormat2](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) record
- [`ClipList`](#cliplist) - [ClipList](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) table
- [`ColorIndex`](#colorindex) - [ColorIndex](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) record
- [`ColorLine`](#colorline) - [ColorLine](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) table
- [`ColorStop`](#colorstop) - [ColorStop](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) record
- [`Colr`](#colr) - [COLR (Color)](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#colr-header) table
- [`Layer`](#layer) - [Layer](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyph-and-layer-records) record
- [`LayerList`](#layerlist) - [LayerList](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) table
- [`PaintColrGlyph`](#paintcolrglyph) - [PaintColrGlyph](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-11-paintcolrglyph) table
- [`PaintColrLayers`](#paintcolrlayers) - [PaintColrLayers](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-1-paintcolrlayers) table
- [`PaintComposite`](#paintcomposite) - [PaintComposite](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-32-paintcomposite) table
- [`PaintGlyph`](#paintglyph) - [PaintGlyph](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-10-paintglyph) table
- [`PaintLinearGradient`](#paintlineargradient) - [PaintLinearGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-4-and-5-paintlineargradient-paintvarlineargradient) table
- [`PaintRadialGradient`](#paintradialgradient) - [PaintRadialGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-6-and-7-paintradialgradient-paintvarradialgradient) table
- [`PaintRotate`](#paintrotate) - [PaintRotate](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-24-to-27-paintrotate-paintvarrotate-paintrotatearoundcenter-paintvarrotatearoundcenter) table
- [`PaintRotateAroundCenter`](#paintrotatearoundcenter) - [PaintRotateAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-24-to-27-paintrotate-paintvarrotate-paintrotatearoundcenter-paintvarrotatearoundcenter) table
- [`PaintScale`](#paintscale) - [PaintScale](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table
- [`PaintScaleAroundCenter`](#paintscalearoundcenter) - [PaintScaleAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table
- [`PaintScaleUniform`](#paintscaleuniform) - [PaintScaleUniform](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table
- [`PaintScaleUniformAroundCenter`](#paintscaleuniformaroundcenter) - [PaintScaleUniformAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table
- [`PaintSkew`](#paintskew) - [PaintSkew](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-28-to-31-paintskew-paintvarskew-paintskewaroundcenter-paintvarskewaroundcenter) table
- [`PaintSkewAroundCenter`](#paintskewaroundcenter) - [PaintSkewAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-28-to-31-paintskew-paintvarskew-paintskewaroundcenter-paintvarskewaroundcenter) table
- [`PaintSolid`](#paintsolid) - [PaintSolid](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-2-and-3-paintsolid-paintvarsolid) table
- [`PaintSweepGradient`](#paintsweepgradient) - [PaintSweepGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-8-and-9-paintsweepgradient-paintvarsweepgradient) table
- [`PaintTransform`](#painttransform) - [PaintTransform](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-12-and-13-painttransform-paintvartransform) table
- [`PaintTranslate`](#painttranslate) - [PaintTranslate](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-14-and-15-painttranslate-paintvartranslate) table
- [`PaintVarLinearGradient`](#paintvarlineargradient) - [PaintVarLinearGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-4-and-5-paintlineargradient-paintvarlineargradient) table
- [`PaintVarRadialGradient`](#paintvarradialgradient) - [PaintVarRadialGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-6-and-7-paintradialgradient-paintvarradialgradient) table
- [`PaintVarRotate`](#paintvarrotate) - [PaintVarRotate](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-24-to-27-paintrotate-paintvarrotate-paintrotatearoundcenter-paintvarrotatearoundcenter) table
- [`PaintVarRotateAroundCenter`](#paintvarrotatearoundcenter) - [PaintVarRotateAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-24-to-27-paintrotate-paintvarrotate-paintrotatearoundcenter-paintvarrotatearoundcenter) table
- [`PaintVarScale`](#paintvarscale) - [PaintVarScale](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table
- [`PaintVarScaleAroundCenter`](#paintvarscalearoundcenter) - [PaintVarScaleAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table
- [`PaintVarScaleUniform`](#paintvarscaleuniform) - [PaintVarScaleUniform](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table
- [`PaintVarScaleUniformAroundCenter`](#paintvarscaleuniformaroundcenter) - [PaintVarScaleUniformAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table
- [`PaintVarSkew`](#paintvarskew) - [PaintVarSkew](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-28-to-31-paintskew-paintvarskew-paintskewaroundcenter-paintvarskewaroundcenter) table
- [`PaintVarSkewAroundCenter`](#paintvarskewaroundcenter) - [PaintVarSkewAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-28-to-31-paintskew-paintvarskew-paintskewaroundcenter-paintvarskewaroundcenter) table
- [`PaintVarSolid`](#paintvarsolid) - [PaintVarSolid](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-2-and-3-paintsolid-paintvarsolid) table
- [`PaintVarSweepGradient`](#paintvarsweepgradient) - [PaintVarSweepGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-8-and-9-paintsweepgradient-paintvarsweepgradient) table
- [`PaintVarTransform`](#paintvartransform) - [PaintVarTransform](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-12-and-13-painttransform-paintvartransform) table
- [`PaintVarTranslate`](#paintvartranslate) - [PaintVarTranslate](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-14-and-15-painttranslate-paintvartranslate) table
- [`VarAffine2x3`](#varaffine2x3) - [VarAffine2x3](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-12-and-13-painttransform-paintvartransform) record
- [`VarColorIndex`](#varcolorindex) - [VarColorIndex](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) record
- [`VarColorLine`](#varcolorline) - [VarColorLine](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) table
- [`VarColorStop`](#varcolorstop) - [VarColorStop](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) record

**Enums**

- [`ClipBox`](#clipbox) - [ClipBox](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) table
- [`CompositeMode`](#compositemode) - [CompositeMode](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-32-paintcomposite) enumeration
- [`Extend`](#extend) - [Extend](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) enumeration
- [`Paint`](#paint) - [Paint](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#paint-tables) tables

**Type Aliases**

- [`PaintId`](#paintid) - Unique paint identifier used for detecting cycles in the paint graph.

---

## read_fonts::tables::colr::Affine2x3

*Struct*

[Affine2x3](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-12-and-13-painttransform-paintvartransform) record

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn xx(self: &Self) -> Fixed` - x-component of transformed x-basis vector.
- `fn yx(self: &Self) -> Fixed` - y-component of transformed x-basis vector.
- `fn xy(self: &Self) -> Fixed` - x-component of transformed y-basis vector.
- `fn yy(self: &Self) -> Fixed` - y-component of transformed y-basis vector.
- `fn dx(self: &Self) -> Fixed` - Translation in x direction.
- `fn dy(self: &Self) -> Fixed` - Translation in y direction.
- `fn xx_byte_range(self: &Self) -> Range<usize>`
- `fn yx_byte_range(self: &Self) -> Range<usize>`
- `fn xy_byte_range(self: &Self) -> Range<usize>`
- `fn yy_byte_range(self: &Self) -> Range<usize>`
- `fn dx_byte_range(self: &Self) -> Range<usize>`
- `fn dy_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::BaseGlyph

*Struct*

[BaseGlyph](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyph-and-layer-records) record

**Fields:**
- `glyph_id: BigEndian<GlyphId16>` - Glyph ID of the base glyph.
- `first_layer_index: BigEndian<u16>` - Index (base 0) into the layerRecords array.
- `num_layers: BigEndian<u16>` - Number of color layers associated with this glyph.

**Methods:**

- `fn glyph_id(self: &Self) -> GlyphId16` - Glyph ID of the base glyph.
- `fn first_layer_index(self: &Self) -> u16` - Index (base 0) into the layerRecords array.
- `fn num_layers(self: &Self) -> u16` - Number of color layers associated with this glyph.

**Traits:** Eq, Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## read_fonts::tables::colr::BaseGlyphList

*Struct*

[BaseGlyphList](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn num_base_glyph_paint_records(self: &Self) -> u32`
- `fn base_glyph_paint_records(self: &Self) -> &'a [BaseGlyphPaint]`
- `fn num_base_glyph_paint_records_byte_range(self: &Self) -> Range<usize>`
- `fn base_glyph_paint_records_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::colr::BaseGlyphPaint

*Struct*

[BaseGlyphPaint](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) record

**Fields:**
- `glyph_id: BigEndian<GlyphId16>` - Glyph ID of the base glyph.
- `paint_offset: BigEndian<Offset32>` - Offset to a Paint table, from the beginning of the [`BaseGlyphList`] table.

**Methods:**

- `fn glyph_id(self: &Self) -> GlyphId16` - Glyph ID of the base glyph.
- `fn paint_offset(self: &Self) -> Offset32` - Offset to a Paint table, from the beginning of the [`BaseGlyphList`] table.
- `fn paint<'a>(self: &Self, data: FontData<'a>) -> Result<Paint<'a>, ReadError>` - Offset to a Paint table, from the beginning of the [`BaseGlyphList`] table.

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::Clip

*Struct*

[Clip](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) record

**Fields:**
- `start_glyph_id: BigEndian<GlyphId16>` - First glyph ID in the range.
- `end_glyph_id: BigEndian<GlyphId16>` - Last glyph ID in the range.
- `clip_box_offset: BigEndian<Offset24>` - Offset to a ClipBox table, from the beginning of the [`ClipList`] table.

**Methods:**

- `fn start_glyph_id(self: &Self) -> GlyphId16` - First glyph ID in the range.
- `fn end_glyph_id(self: &Self) -> GlyphId16` - Last glyph ID in the range.
- `fn clip_box_offset(self: &Self) -> Offset24` - Offset to a ClipBox table, from the beginning of the [`ClipList`] table.
- `fn clip_box<'a>(self: &Self, data: FontData<'a>) -> Result<ClipBox<'a>, ReadError>` - Offset to a ClipBox table, from the beginning of the [`ClipList`] table.

**Traits:** AnyBitPattern, FixedSize, Copy, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::tables::colr::ClipBox

*Enum*

[ClipBox](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) table

**Generic Parameters:**
- 'a

**Variants:**
- `Format1(ClipBoxFormat1<'a>)`
- `Format2(ClipBoxFormat2<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn format(self: &Self) -> u8` - Set to 1.
- `fn x_min(self: &Self) -> FWord` - Minimum x of clip box.
- `fn y_min(self: &Self) -> FWord` - Minimum y of clip box.
- `fn x_max(self: &Self) -> FWord` - Maximum x of clip box.
- `fn y_max(self: &Self) -> FWord` - Maximum y of clip box.

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::ClipBoxFormat1

*Struct*

[ClipBoxFormat1](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) record

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 1.
- `fn x_min(self: &Self) -> FWord` - Minimum x of clip box.
- `fn y_min(self: &Self) -> FWord` - Minimum y of clip box.
- `fn x_max(self: &Self) -> FWord` - Maximum x of clip box.
- `fn y_max(self: &Self) -> FWord` - Maximum y of clip box.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn x_min_byte_range(self: &Self) -> Range<usize>`
- `fn y_min_byte_range(self: &Self) -> Range<usize>`
- `fn x_max_byte_range(self: &Self) -> Range<usize>`
- `fn y_max_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::ClipBoxFormat2

*Struct*

[ClipBoxFormat2](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) record

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 2.
- `fn x_min(self: &Self) -> FWord` - Minimum x of clip box. For variation, use varIndexBase + 0.
- `fn y_min(self: &Self) -> FWord` - Minimum y of clip box. For variation, use varIndexBase + 1.
- `fn x_max(self: &Self) -> FWord` - Maximum x of clip box. For variation, use varIndexBase + 2.
- `fn y_max(self: &Self) -> FWord` - Maximum y of clip box. For variation, use varIndexBase + 3.
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn x_min_byte_range(self: &Self) -> Range<usize>`
- `fn y_min_byte_range(self: &Self) -> Range<usize>`
- `fn x_max_byte_range(self: &Self) -> Range<usize>`
- `fn y_max_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::ClipList

*Struct*

[ClipList](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 1.
- `fn num_clips(self: &Self) -> u32` - Number of Clip records.
- `fn clips(self: &Self) -> &'a [Clip]` - Clip records. Sorted by startGlyphID.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn num_clips_byte_range(self: &Self) -> Range<usize>`
- `fn clips_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::ColorIndex

*Struct*

[ColorIndex](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) record

**Fields:**
- `palette_index: BigEndian<u16>` - Index for a CPAL palette entry.
- `alpha: BigEndian<F2Dot14>` - Alpha value.

**Methods:**

- `fn palette_index(self: &Self) -> u16` - Index for a CPAL palette entry.
- `fn alpha(self: &Self) -> F2Dot14` - Alpha value.

**Traits:** Eq, Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## read_fonts::tables::colr::ColorLine

*Struct*

[ColorLine](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn extend(self: &Self) -> Extend` - An Extend enum value.
- `fn num_stops(self: &Self) -> u16` - Number of ColorStop records.
- `fn color_stops(self: &Self) -> &'a [ColorStop]`
- `fn extend_byte_range(self: &Self) -> Range<usize>`
- `fn num_stops_byte_range(self: &Self) -> Range<usize>`
- `fn color_stops_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::ColorStop

*Struct*

[ColorStop](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) record

**Fields:**
- `stop_offset: BigEndian<F2Dot14>` - Position on a color line.
- `palette_index: BigEndian<u16>` - Index for a CPAL palette entry.
- `alpha: BigEndian<F2Dot14>` - Alpha value.

**Methods:**

- `fn stop_offset(self: &Self) -> F2Dot14` - Position on a color line.
- `fn palette_index(self: &Self) -> u16` - Index for a CPAL palette entry.
- `fn alpha(self: &Self) -> F2Dot14` - Alpha value.

**Traits:** AnyBitPattern, FixedSize, Copy, Eq, Zeroable

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## read_fonts::tables::colr::Colr

*Struct*

[COLR (Color)](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#colr-header) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn v0_base_glyph(self: &Self, glyph_id: GlyphId) -> Result<Option<Range<usize>>, ReadError>` - Returns the COLRv0 base glyph for the given glyph identifier.
- `fn v0_layer(self: &Self, index: usize) -> Result<(GlyphId16, u16), ReadError>` - Returns the COLRv0 layer at the given index.
- `fn v1_base_glyph(self: &Self, glyph_id: GlyphId) -> Result<Option<(Paint<'a>, PaintId)>, ReadError>` - Returns the COLRv1 base glyph for the given glyph identifier.
- `fn v1_layer(self: &Self, index: usize) -> Result<(Paint<'a>, PaintId), ReadError>` - Returns the COLRv1 layer at the given index.
- `fn v1_clip_box(self: &Self, glyph_id: GlyphId) -> Result<Option<ClipBox<'a>>, ReadError>` - Returns the COLRv1 clip box for the given glyph identifier.
- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u16` - Table version number - set to 0 or 1.
- `fn num_base_glyph_records(self: &Self) -> u16` - Number of BaseGlyph records; may be 0 in a version 1 table.
- `fn base_glyph_records_offset(self: &Self) -> Nullable<Offset32>` - Offset to baseGlyphRecords array (may be NULL).
- `fn base_glyph_records(self: &Self) -> Option<Result<&'a [BaseGlyph], ReadError>>` - Attempt to resolve [`base_glyph_records_offset`][Self::base_glyph_records_offset].
- `fn layer_records_offset(self: &Self) -> Nullable<Offset32>` - Offset to layerRecords array (may be NULL).
- `fn layer_records(self: &Self) -> Option<Result<&'a [Layer], ReadError>>` - Attempt to resolve [`layer_records_offset`][Self::layer_records_offset].
- `fn num_layer_records(self: &Self) -> u16` - Number of Layer records; may be 0 in a version 1 table.
- `fn base_glyph_list_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to BaseGlyphList table.
- `fn base_glyph_list(self: &Self) -> Option<Result<BaseGlyphList<'a>, ReadError>>` - Attempt to resolve [`base_glyph_list_offset`][Self::base_glyph_list_offset].
- `fn layer_list_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to LayerList table (may be NULL).
- `fn layer_list(self: &Self) -> Option<Result<LayerList<'a>, ReadError>>` - Attempt to resolve [`layer_list_offset`][Self::layer_list_offset].
- `fn clip_list_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to ClipList table (may be NULL).
- `fn clip_list(self: &Self) -> Option<Result<ClipList<'a>, ReadError>>` - Attempt to resolve [`clip_list_offset`][Self::clip_list_offset].
- `fn var_index_map_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to DeltaSetIndexMap table (may be NULL).
- `fn var_index_map(self: &Self) -> Option<Result<DeltaSetIndexMap<'a>, ReadError>>` - Attempt to resolve [`var_index_map_offset`][Self::var_index_map_offset].
- `fn item_variation_store_offset(self: &Self) -> Option<Nullable<Offset32>>` - Offset to ItemVariationStore (may be NULL).
- `fn item_variation_store(self: &Self) -> Option<Result<ItemVariationStore<'a>, ReadError>>` - Attempt to resolve [`item_variation_store_offset`][Self::item_variation_store_offset].
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn num_base_glyph_records_byte_range(self: &Self) -> Range<usize>`
- `fn base_glyph_records_offset_byte_range(self: &Self) -> Range<usize>`
- `fn layer_records_offset_byte_range(self: &Self) -> Range<usize>`
- `fn num_layer_records_byte_range(self: &Self) -> Range<usize>`
- `fn base_glyph_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn layer_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn clip_list_offset_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_map_offset_byte_range(self: &Self) -> Range<usize>`
- `fn item_variation_store_offset_byte_range(self: &Self) -> Range<usize>`
- `fn v0_closure_palette_indices(self: &Self, glyph_set: &IntSet<GlyphId>, palette_indices: & mut IntSet<u16>)`
- `fn v1_closure(self: &Self, glyph_set: & mut IntSet<GlyphId>, layer_indices: & mut IntSet<u32>, palette_indices: & mut IntSet<u16>, variation_indices: & mut IntSet<u32>)` - Collect the transitive closure of v1 glyphs,layer/paletted indices and variation/delta set indices for COLRv1
- `fn v0_closure_glyphs(self: &Self, glyph_set: &IntSet<GlyphId>, glyphset_colrv0: & mut IntSet<GlyphId>)` - Collect the transitive closure of V0 glyphs needed for all of the input glyphs set

**Traits:** TopLevelTable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::CompositeMode

*Enum*

[CompositeMode](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-32-paintcomposite) enumeration

**Variants:**
- `Clear`
- `Src`
- `Dest`
- `SrcOver`
- `DestOver`
- `SrcIn`
- `DestIn`
- `SrcOut`
- `DestOut`
- `SrcAtop`
- `DestAtop`
- `Xor`
- `Plus`
- `Screen`
- `Overlay`
- `Darken`
- `Lighten`
- `ColorDodge`
- `ColorBurn`
- `HardLight`
- `SoftLight`
- `Difference`
- `Exclusion`
- `Multiply`
- `HslHue`
- `HslSaturation`
- `HslColor`
- `HslLuminosity`

**Methods:**

- `fn new(raw: u8) -> Self` - Create from a raw scalar.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`



## read_fonts::tables::colr::Extend

*Enum*

[Extend](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) enumeration

**Variants:**
- `Pad`
- `Repeat`
- `Reflect`

**Methods:**

- `fn new(raw: u8) -> Self` - Create from a raw scalar.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## read_fonts::tables::colr::Layer

*Struct*

[Layer](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyph-and-layer-records) record

**Fields:**
- `glyph_id: BigEndian<GlyphId16>` - Glyph ID of the glyph used for a given layer.
- `palette_index: BigEndian<u16>` - Index (base 0) for a palette entry in the CPAL table.

**Methods:**

- `fn glyph_id(self: &Self) -> GlyphId16` - Glyph ID of the glyph used for a given layer.
- `fn palette_index(self: &Self) -> u16` - Index (base 0) for a palette entry in the CPAL table.

**Traits:** Zeroable, AnyBitPattern, FixedSize, Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::LayerList

*Struct*

[LayerList](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#baseglyphlist-layerlist-and-cliplist) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn num_layers(self: &Self) -> u32`
- `fn paint_offsets(self: &Self) -> &'a [BigEndian<Offset32>]` - Offsets to Paint tables.
- `fn paints(self: &Self) -> ArrayOfOffsets<'a, Paint<'a>, Offset32>` - A dynamically resolving wrapper for [`paint_offsets`][Self::paint_offsets].
- `fn num_layers_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offsets_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::Paint

*Enum*

[Paint](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#paint-tables) tables

**Generic Parameters:**
- 'a

**Variants:**
- `ColrLayers(PaintColrLayers<'a>)`
- `Solid(PaintSolid<'a>)`
- `VarSolid(PaintVarSolid<'a>)`
- `LinearGradient(PaintLinearGradient<'a>)`
- `VarLinearGradient(PaintVarLinearGradient<'a>)`
- `RadialGradient(PaintRadialGradient<'a>)`
- `VarRadialGradient(PaintVarRadialGradient<'a>)`
- `SweepGradient(PaintSweepGradient<'a>)`
- `VarSweepGradient(PaintVarSweepGradient<'a>)`
- `Glyph(PaintGlyph<'a>)`
- `ColrGlyph(PaintColrGlyph<'a>)`
- `Transform(PaintTransform<'a>)`
- `VarTransform(PaintVarTransform<'a>)`
- `Translate(PaintTranslate<'a>)`
- `VarTranslate(PaintVarTranslate<'a>)`
- `Scale(PaintScale<'a>)`
- `VarScale(PaintVarScale<'a>)`
- `ScaleAroundCenter(PaintScaleAroundCenter<'a>)`
- `VarScaleAroundCenter(PaintVarScaleAroundCenter<'a>)`
- `ScaleUniform(PaintScaleUniform<'a>)`
- `VarScaleUniform(PaintVarScaleUniform<'a>)`
- `ScaleUniformAroundCenter(PaintScaleUniformAroundCenter<'a>)`
- `VarScaleUniformAroundCenter(PaintVarScaleUniformAroundCenter<'a>)`
- `Rotate(PaintRotate<'a>)`
- `VarRotate(PaintVarRotate<'a>)`
- `RotateAroundCenter(PaintRotateAroundCenter<'a>)`
- `VarRotateAroundCenter(PaintVarRotateAroundCenter<'a>)`
- `Skew(PaintSkew<'a>)`
- `VarSkew(PaintVarSkew<'a>)`
- `SkewAroundCenter(PaintSkewAroundCenter<'a>)`
- `VarSkewAroundCenter(PaintVarSkewAroundCenter<'a>)`
- `Composite(PaintComposite<'a>)`

**Methods:**

- `fn offset_data(self: &Self) -> FontData<'a>` - Return the `FontData` used to resolve offsets for this table.
- `fn format(self: &Self) -> u8` - Set to 1.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintColrGlyph

*Struct*

[PaintColrGlyph](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-11-paintcolrglyph) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 11.
- `fn glyph_id(self: &Self) -> GlyphId16` - Glyph ID for a BaseGlyphList base glyph.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_id_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintColrLayers

*Struct*

[PaintColrLayers](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-1-paintcolrlayers) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 1.
- `fn num_layers(self: &Self) -> u8` - Number of offsets to paint tables to read from LayerList.
- `fn first_layer_index(self: &Self) -> u32` - Index (base 0) into the LayerList.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn num_layers_byte_range(self: &Self) -> Range<usize>`
- `fn first_layer_index_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::colr::PaintComposite

*Struct*

[PaintComposite](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-32-paintcomposite) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 32.
- `fn source_paint_offset(self: &Self) -> Offset24` - Offset to a source Paint table.
- `fn source_paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`source_paint_offset`][Self::source_paint_offset].
- `fn composite_mode(self: &Self) -> CompositeMode` - A CompositeMode enumeration value.
- `fn backdrop_paint_offset(self: &Self) -> Offset24` - Offset to a backdrop Paint table.
- `fn backdrop_paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`backdrop_paint_offset`][Self::backdrop_paint_offset].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn source_paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn composite_mode_byte_range(self: &Self) -> Range<usize>`
- `fn backdrop_paint_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::colr::PaintGlyph

*Struct*

[PaintGlyph](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#format-10-paintglyph) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 10.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint table.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn glyph_id(self: &Self) -> GlyphId16` - Glyph ID for the source outline.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn glyph_id_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintId

*Type Alias*: `usize`

Unique paint identifier used for detecting cycles in the paint graph.



## read_fonts::tables::colr::PaintLinearGradient

*Struct*

[PaintLinearGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-4-and-5-paintlineargradient-paintvarlineargradient) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 4.
- `fn color_line_offset(self: &Self) -> Offset24` - Offset to ColorLine table.
- `fn color_line(self: &Self) -> Result<ColorLine<'a>, ReadError>` - Attempt to resolve [`color_line_offset`][Self::color_line_offset].
- `fn x0(self: &Self) -> FWord` - Start point (p₀) x coordinate.
- `fn y0(self: &Self) -> FWord` - Start point (p₀) y coordinate.
- `fn x1(self: &Self) -> FWord` - End point (p₁) x coordinate.
- `fn y1(self: &Self) -> FWord` - End point (p₁) y coordinate.
- `fn x2(self: &Self) -> FWord` - Rotation point (p₂) x coordinate.
- `fn y2(self: &Self) -> FWord` - Rotation point (p₂) y coordinate.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn color_line_offset_byte_range(self: &Self) -> Range<usize>`
- `fn x0_byte_range(self: &Self) -> Range<usize>`
- `fn y0_byte_range(self: &Self) -> Range<usize>`
- `fn x1_byte_range(self: &Self) -> Range<usize>`
- `fn y1_byte_range(self: &Self) -> Range<usize>`
- `fn x2_byte_range(self: &Self) -> Range<usize>`
- `fn y2_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::PaintRadialGradient

*Struct*

[PaintRadialGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-6-and-7-paintradialgradient-paintvarradialgradient) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 6.
- `fn color_line_offset(self: &Self) -> Offset24` - Offset to ColorLine table.
- `fn color_line(self: &Self) -> Result<ColorLine<'a>, ReadError>` - Attempt to resolve [`color_line_offset`][Self::color_line_offset].
- `fn x0(self: &Self) -> FWord` - Start circle center x coordinate.
- `fn y0(self: &Self) -> FWord` - Start circle center y coordinate.
- `fn radius0(self: &Self) -> UfWord` - Start circle radius.
- `fn x1(self: &Self) -> FWord` - End circle center x coordinate.
- `fn y1(self: &Self) -> FWord` - End circle center y coordinate.
- `fn radius1(self: &Self) -> UfWord` - End circle radius.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn color_line_offset_byte_range(self: &Self) -> Range<usize>`
- `fn x0_byte_range(self: &Self) -> Range<usize>`
- `fn y0_byte_range(self: &Self) -> Range<usize>`
- `fn radius0_byte_range(self: &Self) -> Range<usize>`
- `fn x1_byte_range(self: &Self) -> Range<usize>`
- `fn y1_byte_range(self: &Self) -> Range<usize>`
- `fn radius1_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintRotate

*Struct*

[PaintRotate](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-24-to-27-paintrotate-paintvarrotate-paintrotatearoundcenter-paintvarrotatearoundcenter) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 24.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn angle(self: &Self) -> F2Dot14` - Rotation angle, 180° in counter-clockwise degrees per 1.0 of
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn angle_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintRotateAroundCenter

*Struct*

[PaintRotateAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-24-to-27-paintrotate-paintvarrotate-paintrotatearoundcenter-paintvarrotatearoundcenter) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 26.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn angle(self: &Self) -> F2Dot14` - Rotation angle, 180° in counter-clockwise degrees per 1.0 of
- `fn center_x(self: &Self) -> FWord` - x coordinate for the center of rotation.
- `fn center_y(self: &Self) -> FWord` - y coordinate for the center of rotation.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn angle_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintScale

*Struct*

[PaintScale](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 16.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn scale_x(self: &Self) -> F2Dot14` - Scale factor in x direction.
- `fn scale_y(self: &Self) -> F2Dot14` - Scale factor in y direction.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn scale_x_byte_range(self: &Self) -> Range<usize>`
- `fn scale_y_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintScaleAroundCenter

*Struct*

[PaintScaleAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 18.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn scale_x(self: &Self) -> F2Dot14` - Scale factor in x direction.
- `fn scale_y(self: &Self) -> F2Dot14` - Scale factor in y direction.
- `fn center_x(self: &Self) -> FWord` - x coordinate for the center of scaling.
- `fn center_y(self: &Self) -> FWord` - y coordinate for the center of scaling.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn scale_x_byte_range(self: &Self) -> Range<usize>`
- `fn scale_y_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintScaleUniform

*Struct*

[PaintScaleUniform](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 20.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn scale(self: &Self) -> F2Dot14` - Scale factor in x and y directions.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn scale_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintScaleUniformAroundCenter

*Struct*

[PaintScaleUniformAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 22.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn scale(self: &Self) -> F2Dot14` - Scale factor in x and y directions.
- `fn center_x(self: &Self) -> FWord` - x coordinate for the center of scaling.
- `fn center_y(self: &Self) -> FWord` - y coordinate for the center of scaling.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn scale_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintSkew

*Struct*

[PaintSkew](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-28-to-31-paintskew-paintvarskew-paintskewaroundcenter-paintvarskewaroundcenter) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 28.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn x_skew_angle(self: &Self) -> F2Dot14` - Angle of skew in the direction of the x-axis, 180° in
- `fn y_skew_angle(self: &Self) -> F2Dot14` - Angle of skew in the direction of the y-axis, 180° in
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn x_skew_angle_byte_range(self: &Self) -> Range<usize>`
- `fn y_skew_angle_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::colr::PaintSkewAroundCenter

*Struct*

[PaintSkewAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-28-to-31-paintskew-paintvarskew-paintskewaroundcenter-paintvarskewaroundcenter) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 30.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn x_skew_angle(self: &Self) -> F2Dot14` - Angle of skew in the direction of the x-axis, 180° in
- `fn y_skew_angle(self: &Self) -> F2Dot14` - Angle of skew in the direction of the y-axis, 180° in
- `fn center_x(self: &Self) -> FWord` - x coordinate for the center of rotation.
- `fn center_y(self: &Self) -> FWord` - y coordinate for the center of rotation.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn x_skew_angle_byte_range(self: &Self) -> Range<usize>`
- `fn y_skew_angle_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::colr::PaintSolid

*Struct*

[PaintSolid](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-2-and-3-paintsolid-paintvarsolid) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 2.
- `fn palette_index(self: &Self) -> u16` - Index for a CPAL palette entry.
- `fn alpha(self: &Self) -> F2Dot14` - Alpha value.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn palette_index_byte_range(self: &Self) -> Range<usize>`
- `fn alpha_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintSweepGradient

*Struct*

[PaintSweepGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-8-and-9-paintsweepgradient-paintvarsweepgradient) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 8.
- `fn color_line_offset(self: &Self) -> Offset24` - Offset to ColorLine table.
- `fn color_line(self: &Self) -> Result<ColorLine<'a>, ReadError>` - Attempt to resolve [`color_line_offset`][Self::color_line_offset].
- `fn center_x(self: &Self) -> FWord` - Center x coordinate.
- `fn center_y(self: &Self) -> FWord` - Center y coordinate.
- `fn start_angle(self: &Self) -> F2Dot14` - Start of the angular range of the gradient, 180° in
- `fn end_angle(self: &Self) -> F2Dot14` - End of the angular range of the gradient, 180° in
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn color_line_offset_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`
- `fn start_angle_byte_range(self: &Self) -> Range<usize>`
- `fn end_angle_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintTransform

*Struct*

[PaintTransform](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-12-and-13-painttransform-paintvartransform) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 12.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn transform_offset(self: &Self) -> Offset24` - Offset to an Affine2x3 table.
- `fn transform(self: &Self) -> Result<Affine2x3<'a>, ReadError>` - Attempt to resolve [`transform_offset`][Self::transform_offset].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn transform_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintTranslate

*Struct*

[PaintTranslate](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-14-and-15-painttranslate-paintvartranslate) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 14.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn dx(self: &Self) -> FWord` - Translation in x direction.
- `fn dy(self: &Self) -> FWord` - Translation in y direction.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn dx_byte_range(self: &Self) -> Range<usize>`
- `fn dy_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarLinearGradient

*Struct*

[PaintVarLinearGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-4-and-5-paintlineargradient-paintvarlineargradient) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 5.
- `fn color_line_offset(self: &Self) -> Offset24` - Offset to VarColorLine table.
- `fn color_line(self: &Self) -> Result<VarColorLine<'a>, ReadError>` - Attempt to resolve [`color_line_offset`][Self::color_line_offset].
- `fn x0(self: &Self) -> FWord` - Start point (p₀) x coordinate. For variation, use
- `fn y0(self: &Self) -> FWord` - Start point (p₀) y coordinate. For variation, use
- `fn x1(self: &Self) -> FWord` - End point (p₁) x coordinate. For variation, use varIndexBase
- `fn y1(self: &Self) -> FWord` - End point (p₁) y coordinate. For variation, use varIndexBase
- `fn x2(self: &Self) -> FWord` - Rotation point (p₂) x coordinate. For variation, use
- `fn y2(self: &Self) -> FWord` - Rotation point (p₂) y coordinate. For variation, use
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn color_line_offset_byte_range(self: &Self) -> Range<usize>`
- `fn x0_byte_range(self: &Self) -> Range<usize>`
- `fn y0_byte_range(self: &Self) -> Range<usize>`
- `fn x1_byte_range(self: &Self) -> Range<usize>`
- `fn y1_byte_range(self: &Self) -> Range<usize>`
- `fn x2_byte_range(self: &Self) -> Range<usize>`
- `fn y2_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarRadialGradient

*Struct*

[PaintVarRadialGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-6-and-7-paintradialgradient-paintvarradialgradient) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 7.
- `fn color_line_offset(self: &Self) -> Offset24` - Offset to VarColorLine table.
- `fn color_line(self: &Self) -> Result<VarColorLine<'a>, ReadError>` - Attempt to resolve [`color_line_offset`][Self::color_line_offset].
- `fn x0(self: &Self) -> FWord` - Start circle center x coordinate. For variation, use
- `fn y0(self: &Self) -> FWord` - Start circle center y coordinate. For variation, use
- `fn radius0(self: &Self) -> UfWord` - Start circle radius. For variation, use varIndexBase + 2.
- `fn x1(self: &Self) -> FWord` - End circle center x coordinate. For variation, use varIndexBase
- `fn y1(self: &Self) -> FWord` - End circle center y coordinate. For variation, use varIndexBase
- `fn radius1(self: &Self) -> UfWord` - End circle radius. For variation, use varIndexBase + 5.
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn color_line_offset_byte_range(self: &Self) -> Range<usize>`
- `fn x0_byte_range(self: &Self) -> Range<usize>`
- `fn y0_byte_range(self: &Self) -> Range<usize>`
- `fn radius0_byte_range(self: &Self) -> Range<usize>`
- `fn x1_byte_range(self: &Self) -> Range<usize>`
- `fn y1_byte_range(self: &Self) -> Range<usize>`
- `fn radius1_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::PaintVarRotate

*Struct*

[PaintVarRotate](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-24-to-27-paintrotate-paintvarrotate-paintrotatearoundcenter-paintvarrotatearoundcenter) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 25.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn angle(self: &Self) -> F2Dot14` - Rotation angle, 180° in counter-clockwise degrees per 1.0 of
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn angle_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarRotateAroundCenter

*Struct*

[PaintVarRotateAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-24-to-27-paintrotate-paintvarrotate-paintrotatearoundcenter-paintvarrotatearoundcenter) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 27.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn angle(self: &Self) -> F2Dot14` - Rotation angle, 180° in counter-clockwise degrees per 1.0 of
- `fn center_x(self: &Self) -> FWord` - x coordinate for the center of rotation. For variation, use
- `fn center_y(self: &Self) -> FWord` - y coordinate for the center of rotation. For variation, use
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn angle_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarScale

*Struct*

[PaintVarScale](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 17.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn scale_x(self: &Self) -> F2Dot14` - Scale factor in x direction. For variation, use varIndexBase +
- `fn scale_y(self: &Self) -> F2Dot14` - Scale factor in y direction. For variation, use varIndexBase +
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn scale_x_byte_range(self: &Self) -> Range<usize>`
- `fn scale_y_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarScaleAroundCenter

*Struct*

[PaintVarScaleAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 19.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn scale_x(self: &Self) -> F2Dot14` - Scale factor in x direction. For variation, use varIndexBase +
- `fn scale_y(self: &Self) -> F2Dot14` - Scale factor in y direction. For variation, use varIndexBase +
- `fn center_x(self: &Self) -> FWord` - x coordinate for the center of scaling. For variation, use
- `fn center_y(self: &Self) -> FWord` - y coordinate for the center of scaling. For variation, use
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn scale_x_byte_range(self: &Self) -> Range<usize>`
- `fn scale_y_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarScaleUniform

*Struct*

[PaintVarScaleUniform](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 21.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn scale(self: &Self) -> F2Dot14` - Scale factor in x and y directions. For variation, use
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn scale_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarScaleUniformAroundCenter

*Struct*

[PaintVarScaleUniformAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-16-to-23-paintscale-and-variant-scaling-formats) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 23.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn scale(self: &Self) -> F2Dot14` - Scale factor in x and y directions. For variation, use
- `fn center_x(self: &Self) -> FWord` - x coordinate for the center of scaling. For variation, use
- `fn center_y(self: &Self) -> FWord` - y coordinate for the center of scaling. For variation, use
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn scale_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarSkew

*Struct*

[PaintVarSkew](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-28-to-31-paintskew-paintvarskew-paintskewaroundcenter-paintvarskewaroundcenter) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 29.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn x_skew_angle(self: &Self) -> F2Dot14` - Angle of skew in the direction of the x-axis, 180° ┬░ in
- `fn y_skew_angle(self: &Self) -> F2Dot14` - Angle of skew in the direction of the y-axis, 180° in
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn x_skew_angle_byte_range(self: &Self) -> Range<usize>`
- `fn y_skew_angle_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::PaintVarSkewAroundCenter

*Struct*

[PaintVarSkewAroundCenter](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-28-to-31-paintskew-paintvarskew-paintskewaroundcenter-paintvarskewaroundcenter) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 31.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn x_skew_angle(self: &Self) -> F2Dot14` - Angle of skew in the direction of the x-axis, 180° in
- `fn y_skew_angle(self: &Self) -> F2Dot14` - Angle of skew in the direction of the y-axis, 180° in
- `fn center_x(self: &Self) -> FWord` - x coordinate for the center of rotation. For variation, use
- `fn center_y(self: &Self) -> FWord` - y coordinate for the center of rotation. For variation, use
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn x_skew_angle_byte_range(self: &Self) -> Range<usize>`
- `fn y_skew_angle_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`



## read_fonts::tables::colr::PaintVarSolid

*Struct*

[PaintVarSolid](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-2-and-3-paintsolid-paintvarsolid) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 3.
- `fn palette_index(self: &Self) -> u16` - Index for a CPAL palette entry.
- `fn alpha(self: &Self) -> F2Dot14` - Alpha value. For variation, use varIndexBase + 0.
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn palette_index_byte_range(self: &Self) -> Range<usize>`
- `fn alpha_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::PaintVarSweepGradient

*Struct*

[PaintVarSweepGradient](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-8-and-9-paintsweepgradient-paintvarsweepgradient) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 9.
- `fn color_line_offset(self: &Self) -> Offset24` - Offset to VarColorLine table.
- `fn color_line(self: &Self) -> Result<VarColorLine<'a>, ReadError>` - Attempt to resolve [`color_line_offset`][Self::color_line_offset].
- `fn center_x(self: &Self) -> FWord` - Center x coordinate. For variation, use varIndexBase + 0.
- `fn center_y(self: &Self) -> FWord` - Center y coordinate. For variation, use varIndexBase + 1.
- `fn start_angle(self: &Self) -> F2Dot14` - Start of the angular range of the gradient, 180° in
- `fn end_angle(self: &Self) -> F2Dot14` - End of the angular range of the gradient, 180° in
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn color_line_offset_byte_range(self: &Self) -> Range<usize>`
- `fn center_x_byte_range(self: &Self) -> Range<usize>`
- `fn center_y_byte_range(self: &Self) -> Range<usize>`
- `fn start_angle_byte_range(self: &Self) -> Range<usize>`
- `fn end_angle_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarTransform

*Struct*

[PaintVarTransform](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-12-and-13-painttransform-paintvartransform) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 13.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn transform_offset(self: &Self) -> Offset24` - Offset to a VarAffine2x3 table.
- `fn transform(self: &Self) -> Result<VarAffine2x3<'a>, ReadError>` - Attempt to resolve [`transform_offset`][Self::transform_offset].
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn transform_offset_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::PaintVarTranslate

*Struct*

[PaintVarTranslate](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-14-and-15-painttranslate-paintvartranslate) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn format(self: &Self) -> u8` - Set to 15.
- `fn paint_offset(self: &Self) -> Offset24` - Offset to a Paint subtable.
- `fn paint(self: &Self) -> Result<Paint<'a>, ReadError>` - Attempt to resolve [`paint_offset`][Self::paint_offset].
- `fn dx(self: &Self) -> FWord` - Translation in x direction. For variation, use varIndexBase + 0.
- `fn dy(self: &Self) -> FWord` - Translation in y direction. For variation, use varIndexBase + 1.
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn format_byte_range(self: &Self) -> Range<usize>`
- `fn paint_offset_byte_range(self: &Self) -> Range<usize>`
- `fn dx_byte_range(self: &Self) -> Range<usize>`
- `fn dy_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::VarAffine2x3

*Struct*

[VarAffine2x3](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#formats-12-and-13-painttransform-paintvartransform) record

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn xx(self: &Self) -> Fixed` - x-component of transformed x-basis vector. For variation, use
- `fn yx(self: &Self) -> Fixed` - y-component of transformed x-basis vector. For variation, use
- `fn xy(self: &Self) -> Fixed` - x-component of transformed y-basis vector. For variation, use
- `fn yy(self: &Self) -> Fixed` - y-component of transformed y-basis vector. For variation, use
- `fn dx(self: &Self) -> Fixed` - Translation in x direction. For variation, use varIndexBase + 4.
- `fn dy(self: &Self) -> Fixed` - Translation in y direction. For variation, use varIndexBase + 5.
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.
- `fn xx_byte_range(self: &Self) -> Range<usize>`
- `fn yx_byte_range(self: &Self) -> Range<usize>`
- `fn xy_byte_range(self: &Self) -> Range<usize>`
- `fn yy_byte_range(self: &Self) -> Range<usize>`
- `fn dx_byte_range(self: &Self) -> Range<usize>`
- `fn dy_byte_range(self: &Self) -> Range<usize>`
- `fn var_index_base_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::colr::VarColorIndex

*Struct*

[VarColorIndex](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) record

**Fields:**
- `palette_index: BigEndian<u16>` - Index for a CPAL palette entry.
- `alpha: BigEndian<F2Dot14>` - Alpha value. For variation, use varIndexBase + 0.
- `var_index_base: BigEndian<u32>` - Base index into DeltaSetIndexMap.

**Methods:**

- `fn palette_index(self: &Self) -> u16` - Index for a CPAL palette entry.
- `fn alpha(self: &Self) -> F2Dot14` - Alpha value. For variation, use varIndexBase + 0.
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.

**Traits:** Eq, Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## read_fonts::tables::colr::VarColorLine

*Struct*

[VarColorLine](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn extend(self: &Self) -> Extend` - An Extend enum value.
- `fn num_stops(self: &Self) -> u16` - Number of ColorStop records.
- `fn color_stops(self: &Self) -> &'a [VarColorStop]` - Allows for variations.
- `fn extend_byte_range(self: &Self) -> Range<usize>`
- `fn num_stops_byte_range(self: &Self) -> Range<usize>`
- `fn color_stops_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`



## read_fonts::tables::colr::VarColorStop

*Struct*

[VarColorStop](https://learn.microsoft.com/en-us/typography/opentype/spec/colr#color-references-colorstop-and-colorline) record

**Fields:**
- `stop_offset: BigEndian<F2Dot14>` - Position on a color line. For variation, use varIndexBase + 0.
- `palette_index: BigEndian<u16>` - Index for a CPAL palette entry.
- `alpha: BigEndian<F2Dot14>` - Alpha value. For variation, use varIndexBase + 1.
- `var_index_base: BigEndian<u32>` - Base index into DeltaSetIndexMap.

**Methods:**

- `fn stop_offset(self: &Self) -> F2Dot14` - Position on a color line. For variation, use varIndexBase + 0.
- `fn palette_index(self: &Self) -> u16` - Index for a CPAL palette entry.
- `fn alpha(self: &Self) -> F2Dot14` - Alpha value. For variation, use varIndexBase + 1.
- `fn var_index_base(self: &Self) -> u32` - Base index into DeltaSetIndexMap.

**Traits:** Eq, Zeroable, AnyBitPattern, FixedSize, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



