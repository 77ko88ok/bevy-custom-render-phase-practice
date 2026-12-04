**read_fonts > model > font > tables**

# Module: model::font::tables

## Contents

**Structs**

- [`FontTableFunction`](#fonttablefunction) - Lazy, per table font data provided by a function.
- [`FontTables`](#fonttables) - Individual font table access.

---

## read_fonts::model::font::tables::FontTableFunction

*Struct*

Lazy, per table font data provided by a function.

**Methods:**

- `fn new(table_fn: Arc<dyn Fn>) -> Self` - Creates a new font table function with the given callback that should

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::model::font::tables::FontTables

*Struct*

Individual font table access.

**Tuple Struct**: `()`

**Methods:**

- `fn ankr_data(self: &Self) -> Option<&[u8]>` - Anchor point table data.
- `fn avar_data(self: &Self) -> Option<&[u8]>` - Axis variation table data.
- `fn base_data(self: &Self) -> Option<&[u8]>` - Baseline table data.
- `fn cff_data(self: &Self) -> Option<&[u8]>` - Compact font format table data.
- `fn cff2_data(self: &Self) -> Option<&[u8]>` - Compact font format 2.0 table data.
- `fn cbdt_data(self: &Self) -> Option<&[u8]>` - Color bitmap data table data.
- `fn cblc_data(self: &Self) -> Option<&[u8]>` - Color bitmap location table data.
- `fn colr_data(self: &Self) -> Option<&[u8]>` - Color table data.
- `fn cpal_data(self: &Self) -> Option<&[u8]>` - Color palette table data.
- `fn cmap_data(self: &Self) -> Option<&[u8]>` - Character to glyph mapping table data.
- `fn cvar_data(self: &Self) -> Option<&[u8]>` - CVT variations table data.
- `fn cvt_data(self: &Self) -> Option<&[u8]>` - Control value table data.
- `fn dsig_data(self: &Self) -> Option<&[u8]>` - Digital signature table data.
- `fn ebdt_data(self: &Self) -> Option<&[u8]>` - Embedded bitmap data table data.
- `fn eblc_data(self: &Self) -> Option<&[u8]>` - Embedded bitmap location data table data.
- `fn feat_data(self: &Self) -> Option<&[u8]>` - Font feature table data.
- `fn fpgm_data(self: &Self) -> Option<&[u8]>` - Font program table data.
- `fn fvar_data(self: &Self) -> Option<&[u8]>` - Font variations table data.
- `fn gasp_data(self: &Self) -> Option<&[u8]>` - Grid-fitting and scan-conversion procedure table data.
- `fn gdef_data(self: &Self) -> Option<&[u8]>` - Glyph definition table data.
- `fn glyf_data(self: &Self) -> Option<&[u8]>` - TrueType glyph data table data.
- `fn gpos_data(self: &Self) -> Option<&[u8]>` - Glyph positioning table data.
- `fn gsub_data(self: &Self) -> Option<&[u8]>` - Glyph substitution table data.
- `fn gvar_data(self: &Self) -> Option<&[u8]>` - Glyph variation table data.
- `fn hdmx_data(self: &Self) -> Option<&[u8]>` - Horizontal device metrics data.
- `fn head_data(self: &Self) -> Option<&[u8]>` - Font header table data.
- `fn hhea_data(self: &Self) -> Option<&[u8]>` - Horizontal header table data.
- `fn hmtx_data(self: &Self) -> Option<&[u8]>` - Horizontal metrics table data.
- `fn hvar_data(self: &Self) -> Option<&[u8]>` - Horizontal metrics variation table data.
- `fn ift_data(self: &Self) -> Option<&[u8]>` - Incremental font transfer table data.
- `fn iftx_data(self: &Self) -> Option<&[u8]>` - Incremental font transfer table data.
- `fn jstf_data(self: &Self) -> Option<&[u8]>` - Justification table data.
- `fn kern_data(self: &Self) -> Option<&[u8]>` - Kerning table data.
- `fn kerx_data(self: &Self) -> Option<&[u8]>` - Extended kerning table data.
- `fn loca_data(self: &Self) -> Option<&[u8]>` - Index to location table data.
- `fn ltag_data(self: &Self) -> Option<&[u8]>` - Language tag table data.
- `fn math_data(self: &Self) -> Option<&[u8]>` - Mathematical typesetting table data.
- `fn maxp_data(self: &Self) -> Option<&[u8]>` - Maximum profile table data.
- `fn meta_data(self: &Self) -> Option<&[u8]>` - Metadata table data.
- `fn morx_data(self: &Self) -> Option<&[u8]>` - Extended metamorphosis table data.
- `fn mvar_data(self: &Self) -> Option<&[u8]>` - Metrics variation table data.
- `fn name_data(self: &Self) -> Option<&[u8]>` - Naming table data.
- `fn os2_data(self: &Self) -> Option<&[u8]>` - OS/2 and Windows-specific metrics table data.
- `fn post_data(self: &Self) -> Option<&[u8]>` - PostScript information table data.
- `fn prep_data(self: &Self) -> Option<&[u8]>` - Control value program table data.
- `fn sbix_data(self: &Self) -> Option<&[u8]>` - Standard bitmap graphics table data.
- `fn stat_data(self: &Self) -> Option<&[u8]>` - Style attributes table data.
- `fn svg_data(self: &Self) -> Option<&[u8]>` - Scalable vector graphics table data.
- `fn trak_data(self: &Self) -> Option<&[u8]>` - Tracking table data.
- `fn varc_data(self: &Self) -> Option<&[u8]>` - Variable composite/component table data.
- `fn vhea_data(self: &Self) -> Option<&[u8]>` - Vertical header table data.
- `fn vmtx_data(self: &Self) -> Option<&[u8]>` - Vertical metrics table data.
- `fn vorg_data(self: &Self) -> Option<&[u8]>` - Vertical origin table data.
- `fn vvar_data(self: &Self) -> Option<&[u8]>` - Vertical metrics variation table data.
- `fn new<impl Into<FontSource>>(source: impl Trait, index: u32) -> Result<Self, ReadError>` - Creates a new set of font tables for the given source.



