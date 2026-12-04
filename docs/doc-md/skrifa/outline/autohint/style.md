**skrifa > outline > autohint > style**

# Module: outline::autohint::style

## Contents

**Structs**

- [`GlyphStyle`](#glyphstyle) - Defines the script and style associated with a single glyph.
- [`ScriptClass`](#scriptclass) - Defines the basic properties for each script supported by the
- [`StyleClass`](#styleclass) - Defines the basic properties for each style supported by the

**Enums**

- [`ScriptGroup`](#scriptgroup) - Determines which algorithms the autohinter will use while generating

**Constants**

- [`SCRIPT_CLASSES`](#script_classes)
- [`STYLE_CLASSES`](#style_classes)

---

## skrifa::outline::autohint::style::GlyphStyle

*Struct*

Defines the script and style associated with a single glyph.

**Tuple Struct**: `()`

**Methods:**

- `fn from_raw_parts(style_index: u16, is_non_base: bool, is_digit: bool) -> Self` - Constructs a new glyph style from the given style index and properties.
- `fn is_unassigned(self: Self) -> bool` - Returns true if this glyph doesn't have an assigned style.
- `fn is_non_base(self: Self) -> bool` - Returns true if this glyph is a non-base (usually a mark).
- `fn is_digit(self: Self) -> bool` - Returns true if this glyph is a digit.
- `fn style_class(self: Self) -> Option<&'static StyleClass>` - Returns the associated style class for this glyph.
- `fn style_index(self: Self) -> Option<u16>` - Returns the index of the style class for this class.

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



## skrifa::outline::autohint::style::SCRIPT_CLASSES

*Constant*: `&[ScriptClass]`



## skrifa::outline::autohint::style::STYLE_CLASSES

*Constant*: `&[StyleClass]`



## skrifa::outline::autohint::style::ScriptClass

*Struct*

Defines the basic properties for each script supported by the
autohinter.

**Fields:**
- `name: &'static str` - The name of the script class.
- `group: ScriptGroup` - Group that defines how glyphs belonging to this script are hinted.
- `tag: raw::types::Tag` - Unicode tag for the script.
- `hint_top_to_bottom: bool` - True if outline edges are processed top to bottom.
- `std_chars: &'static str` - Characters used to define standard width and height of stems.
- `blues: &'static [(&'static str, super::metrics::BlueZones)]` - "Blue" characters used to define alignment zones.

**Methods:**


**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::outline::autohint::style::ScriptGroup

*Enum*

Determines which algorithms the autohinter will use while generating
metrics and processing a glyph outline.

**Variants:**
- `Default` - All scripts that are not CJK or Indic.
- `Cjk`
- `Indic`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## skrifa::outline::autohint::style::StyleClass

*Struct*

Defines the basic properties for each style supported by the
autohinter.

There's mostly a 1:1 correspondence between styles and scripts except
in the cases where style coverage is determined by OpenType feature
coverage.

**Fields:**
- `name: &'static str` - The name of the style class.
- `index: usize` - Index of self in the STYLE_CLASSES array.
- `script: &'static ScriptClass` - Associated Unicode script.
- `feature: Option<raw::types::Tag>` - OpenType feature tag for styles that derive coverage from layout

**Methods:**


**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



