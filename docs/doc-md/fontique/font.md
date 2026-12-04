**fontique > font**

# Module: font

## Contents

**Structs**

- [`AxisInfo`](#axisinfo) - An axis of variation for a variable font.
- [`FontInfo`](#fontinfo) - Representation of a single font in a family.
- [`FontInfoOverride`](#fontinfooverride) - Helper for specifying aspects of a font's metadata to be overridden when the
- [`Synthesis`](#synthesis) - Suggestions for synthesizing a set of font attributes for a given

---

## fontique::font::AxisInfo

*Struct*

An axis of variation for a variable font.

Instances of this can be obtained from [`FontInfo::axes`].

These give the [`Tag`] and range of valid values for a given font
variation. In `parley`, these values are used to create a
`FontVariation`.

OpenType defines some common axes:

* [Italic](https://fonts.google.com/knowledge/glossary/italic_axis) or `ital`
* [Optical Size](https://fonts.google.com/knowledge/glossary/optical_size_axis) or `opsz`
* [Slant](https://fonts.google.com/knowledge/glossary/slant_axis) or `slnt`
* [FontWeight](https://fonts.google.com/knowledge/glossary/weight_axis) or `wght`
* [Width](https://fonts.google.com/knowledge/glossary/width_axis) or `wdth`

For a broader explanation of this, see
[Axis in Variable Fonts](https://fonts.google.com/knowledge/glossary/axis_in_variable_fonts)
from Google Fonts.

**Fields:**
- `tag: read_fonts::types::Tag` - The tag that identifies the axis.
- `min: f32` - The inclusive minimum value of the axis.
- `max: f32` - The inclusive maximum value of the axis.
- `default: f32` - The default value of the axis.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## fontique::font::FontInfo

*Struct*

Representation of a single font in a family.

**Methods:**

- `fn from_source(source: SourceInfo, index: u32) -> Option<Self>` - Creates a new font object from the given source and index.
- `fn source(self: &Self) -> &SourceInfo` - Returns an object describing how to locate the data containing this
- `fn index(self: &Self) -> u32` - Returns the index of the font in a collection.
- `fn load(self: &Self, source_cache: Option<& mut SourceCache>) -> Option<Blob<u8>>` - Attempts to load the font, optionally from a source cache.
- `fn width(self: &Self) -> FontWidth` - Returns the visual width of the font-- a relative change from the normal
- `fn style(self: &Self) -> FontStyle` - Returns the visual style or 'slope' of the font.
- `fn weight(self: &Self) -> FontWeight` - Returns the visual weight class of the font, typically on a scale
- `fn synthesis(self: &Self, width: FontWidth, style: FontStyle, weight: FontWeight) -> Synthesis` - Returns synthesis suggestions for this font with the given attributes.
- `fn axes(self: &Self) -> &[AxisInfo]` - Returns the variation [axes] for the font.
- `fn has_weight_axis(self: &Self) -> bool` - Returns `true` if the font has a `wght` [axis].
- `fn has_width_axis(self: &Self) -> bool` - Returns `true` if the font has a `wdth` [axis].
- `fn has_slant_axis(self: &Self) -> bool` - Returns `true` if the font has a `slnt` [axis].
- `fn has_italic_axis(self: &Self) -> bool` - Returns `true` if the font has an `ital` [axis].
- `fn has_optical_size_axis(self: &Self) -> bool` - Returns `true` if the font as an `opsz` [axis].
- `fn charmap_index(self: &Self) -> CharmapIndex` - Returns the index used for constructing a [Charmap] for this font.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## fontique::font::FontInfoOverride

*Struct*

Helper for specifying aspects of a font's metadata to be overridden when the
font is registered. Helpful when implementing a `@font-face`-like API, which
allows those defining the fonts to specify certain font properties manually.

**Generic Parameters:**
- 'a

**Fields:**
- `family_name: Option<&'a str>` - Font family name to be used instead of the one specified in the font
- `width: Option<crate::FontWidth>` - Font width to be used instead of the one specified in the font itself.
- `style: Option<crate::FontStyle>` - Font's visual style / "slope" to be used instead of the one specified in
- `weight: Option<crate::FontWeight>` - Font weight to be used instead of the one specified in the font itself.
- `axes: Option<&'a [(read_fonts::types::Tag, f32)]>` - Default values for the font's variation axes. Axes not included within

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## fontique::font::Synthesis

*Struct*

Suggestions for synthesizing a set of font attributes for a given
font.

Instances of this can be obtained from [`FontInfo::synthesis`]
as well as [`QueryFont::synthesis`].

[`QueryFont::synthesis`]: crate::QueryFont::synthesis

**Methods:**

- `fn any(self: &Self) -> bool` - Returns `true` if any synthesis suggestions are available.
- `fn variation_settings(self: &Self) -> &[(Tag, f32)]` - Returns the variation settings that should be applied to match the
- `fn embolden(self: &Self) -> bool` - Returns `true` if the scaler should apply a faux bold.
- `fn skew(self: &Self) -> Option<f32>` - Returns a skew angle for faux italic/oblique, if requested.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



