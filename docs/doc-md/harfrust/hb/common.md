**harfrust > hb > common**

# Module: hb::common

## Contents

**Modules**

- [`script`](#script) - Predefined scripts.

**Structs**

- [`Feature`](#feature) - A feature tag with an accompanying range specifying on which subslice of
- [`Language`](#language) - A language tag.
- [`Script`](#script) - A text script.
- [`Variation`](#variation) - A font variation.

**Enums**

- [`Direction`](#direction) - Defines the direction in which text is to be read.

---

## harfrust::hb::common::Direction

*Enum*

Defines the direction in which text is to be read.

**Variants:**
- `Invalid` - Initial, unset direction.
- `LeftToRight` - Text is set horizontally from left to right.
- `RightToLeft` - Text is set horizontally from right to left.
- `TopToBottom` - Text is set vertically from top to bottom.
- `BottomToTop` - Text is set vertically from bottom to top.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Default**
  - `fn default() -> Self`



## harfrust::hb::common::Feature

*Struct*

A feature tag with an accompanying range specifying on which subslice of
`shape`s input it should be applied.

**Fields:**
- `tag: read_fonts::types::Tag`
- `value: u32`
- `start: u32`
- `end: u32`

**Methods:**

- `fn new<impl RangeBounds<usize>>(tag: Tag, value: u32, range: impl Trait) -> Feature` - Create a new `Feature` struct.

**Traits:** Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>` - Parses a `Feature` form a string.



## harfrust::hb::common::Language

*Struct*

A language tag.

**Tuple Struct**: `()`

**Methods:**

- `fn new<impl AsRef<[u8]>>(bytes: impl Trait) -> Option<Self>` - Creates a new language from the given bytes.
- `fn as_bytes(self: &Self) -> &[u8]` - Returns the language as bytes.
- `fn as_str(self: &Self) -> &str` - Returns the language as a string.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## harfrust::hb::common::Script

*Struct*

A text script.

**Tuple Struct**: `()`

**Methods:**

- `fn from_iso15924_tag(tag: Tag) -> Option<Script>` - Converts an ISO 15924 script tag to a corresponding `Script`.
- `fn tag(self: &Self) -> Tag` - Returns script's tag.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## harfrust::hb::common::Variation

*Struct*

A font variation.

**Fields:**
- `tag: read_fonts::types::Tag`
- `value: f32`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: (Tag, f32)) -> Self`
- **From**
  - `fn from(value: (&str, f32)) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: &(Tag, f32)) -> Self`
- **From**
  - `fn from(value: &(&str, f32)) -> Self`
- **From**
  - `fn from(value: &Variation) -> Self`



## Module: script

Predefined scripts.



