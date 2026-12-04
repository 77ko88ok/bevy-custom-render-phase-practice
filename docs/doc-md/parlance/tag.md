**parlance > tag**

# Module: tag

## Contents

**Structs**

- [`FontFeature`](#fontfeature) - OpenType font feature setting (tag + `u16` value).
- [`FontVariation`](#fontvariation) - OpenType font variation setting (tag + `f32` value).
- [`ParseSettingsError`](#parsesettingserror) - Error returned when parsing OpenType settings source strings.
- [`Tag`](#tag) - A 4-byte OpenType tag (for example `wght`, `liga`).

**Enums**

- [`ParseSettingsErrorKind`](#parsesettingserrorkind) - Kinds of errors that can occur when parsing OpenType settings source strings.

---

## parlance::tag::FontFeature

*Struct*

OpenType font feature setting (tag + `u16` value).

**Fields:**
- `tag: Tag` - The OpenType tag for this setting.
- `value: u16` - The feature value.

**Methods:**

- `fn new(tag: Tag, value: u16) -> Self` - Creates a new feature setting.
- `fn parse_css_list(s: &str) -> impl Trait` - Parses a comma-separated list of feature settings according to the CSS grammar.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parlance::tag::FontVariation

*Struct*

OpenType font variation setting (tag + `f32` value).

**Fields:**
- `tag: Tag` - The OpenType tag for this setting.
- `value: f32` - The variation value.

**Methods:**

- `fn new(tag: Tag, value: f32) -> Self` - Creates a new variation setting.
- `fn parse_css_list(s: &str) -> impl Trait` - Parses a comma-separated list of variation settings according to the CSS grammar.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parlance::tag::ParseSettingsError

*Struct*

Error returned when parsing OpenType settings source strings.

**Methods:**

- `fn kind(self: Self) -> ParseSettingsErrorKind` - Returns the error kind.
- `fn byte_offset(self: Self) -> usize` - Returns the byte offset into the source where the error was detected.
- `fn byte_span(self: Self) -> Option<(usize, usize)>` - Returns the byte span (start, end) for the token associated with this error, if available.

**Traits:** Eq, Error, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## parlance::tag::ParseSettingsErrorKind

*Enum*

Kinds of errors that can occur when parsing OpenType settings source strings.

**Variants:**
- `InvalidSyntax` - The source string does not conform to the supported syntax.
- `InvalidTag` - A quoted tag was invalid.
- `OutOfRange` - A numeric value was out of range for the target type.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parlance::tag::Tag

*Struct*

A 4-byte OpenType tag (for example `wght`, `liga`).

**Tuple Struct**: `()`

**Methods:**

- `fn new(bytes: &[u8; 4]) -> Self` - Creates a tag from a 4-byte array reference.
- `fn from_bytes(bytes: [u8; 4]) -> Self` - Creates a tag from 4 bytes.
- `fn to_bytes(self: Self) -> [u8; 4]` - Returns this tag as 4 bytes.
- `fn parse(s: &str) -> Option<Self>` - Parses a tag from a 4-character ASCII string.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



