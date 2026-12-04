**parlance > font_family**

# Module: font_family

## Contents

**Structs**

- [`ParseFontFamilyError`](#parsefontfamilyerror) - Error returned when parsing CSS `font-family` strings.

**Enums**

- [`FontFamily`](#fontfamily) - CSS `font-family` property value.
- [`FontFamilyName`](#fontfamilyname) - A single named or generic font family.
- [`ParseFontFamilyErrorKind`](#parsefontfamilyerrorkind) - Kinds of errors that can occur when parsing CSS `font-family` strings.

---

## parlance::font_family::FontFamily

*Enum*

CSS `font-family` property value.

<https://developer.mozilla.org/en-US/docs/Web/CSS/font-family>

**Generic Parameters:**
- 'a

**Variants:**
- `Source(alloc::borrow::Cow<'a, str>)` - Font family list in CSS format.
- `Single(FontFamilyName<'a>)` - Single font family.
- `List(alloc::borrow::Cow<'a, [FontFamilyName<'a>]>)` - Ordered list of font families.

**Methods:**

- `fn named(name: &'a str) -> Self` - Creates a `font-family` value consisting of a single named family.
- `fn into_owned(self: Self) -> FontFamily<'static>` - Returns an owned (`'static`) version of this `font-family` value.

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(s: &'a str) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(f: FontFamilyName<'a>) -> Self`
- **From**
  - `fn from(fs: &'a [FontFamilyName<'a>]) -> Self`
- **From**
  - `fn from(f: GenericFamily) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parlance::font_family::FontFamilyName

*Enum*

A single named or generic font family.

This corresponds to one entry in a CSS `font-family` list.

<https://developer.mozilla.org/en-US/docs/Web/CSS/font-family>

**Generic Parameters:**
- 'a

**Variants:**
- `Named(alloc::borrow::Cow<'a, str>)` - A named font family.
- `Generic(crate::GenericFamily)` - A generic font family.

**Methods:**

- `fn named(name: &'a str) -> Self` - Creates a named font family from a borrowed string.
- `fn parse(s: &'a str) -> Option<Self>` - Parses a font family containing a name or a generic family.
- `fn parse_css_list(s: &'a str) -> impl Trait` - Parses a comma separated list of font families.
- `fn into_owned(self: Self) -> FontFamilyName<'static>` - Returns an owned (`'static`) version of this font family name.

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(f: GenericFamily) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parlance::font_family::ParseFontFamilyError

*Struct*

Error returned when parsing CSS `font-family` strings.

**Methods:**

- `fn kind(self: Self) -> ParseFontFamilyErrorKind` - Returns the error kind.
- `fn byte_offset(self: Self) -> usize` - Returns the byte offset into the source where the error was detected.
- `fn byte_span(self: Self) -> Option<(usize, usize)>` - Returns the byte span (start, end) for the token associated with this error, if available.

**Traits:** Copy, Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## parlance::font_family::ParseFontFamilyErrorKind

*Enum*

Kinds of errors that can occur when parsing CSS `font-family` strings.

**Variants:**
- `InvalidSyntax` - The source string does not conform to the supported syntax.
- `UnterminatedString` - A quoted family name was missing a closing quote.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



