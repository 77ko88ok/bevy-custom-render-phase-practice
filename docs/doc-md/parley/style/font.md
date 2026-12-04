**parley > style > font**

# Module: style::font

## Contents

**Enums**

- [`FontFeatures`](#fontfeatures) - Font feature settings that can be supplied as a raw source string or a parsed slice.
- [`FontVariations`](#fontvariations) - Font variation settings that can be supplied as a raw source string or a parsed slice.

---

## parley::style::font::FontFeatures

*Enum*

Font feature settings that can be supplied as a raw source string or a parsed slice.

**Generic Parameters:**
- 'a

**Variants:**
- `Source(alloc::borrow::Cow<'a, str>)` - Setting source in CSS format.
- `List(alloc::borrow::Cow<'a, [FontFeature]>)` - List of settings.

**Methods:**

- `fn empty() -> Self` - Creates an empty list of font features.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: &'a [FontFeature; N]) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: &'a [FontFeature]) -> Self`
- **From**
  - `fn from(value: &'a str) -> Self`



## parley::style::font::FontVariations

*Enum*

Font variation settings that can be supplied as a raw source string or a parsed slice.

**Generic Parameters:**
- 'a

**Variants:**
- `Source(alloc::borrow::Cow<'a, str>)` - Setting source in CSS format.
- `List(alloc::borrow::Cow<'a, [FontVariation]>)` - List of settings.

**Methods:**

- `fn empty() -> Self` - Creates an empty list of font variations.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: &'a [FontVariation; N]) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: &'a [FontVariation]) -> Self`
- **From**
  - `fn from(value: &'a str) -> Self`



