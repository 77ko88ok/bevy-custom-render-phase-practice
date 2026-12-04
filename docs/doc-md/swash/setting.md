**swash > setting**

# Module: setting

## Contents

**Structs**

- [`Setting`](#setting) - Setting combining a tag and a value for features and variations.

---

## swash::setting::Setting

*Struct*

Setting combining a tag and a value for features and variations.

**Generic Parameters:**
- T

**Fields:**
- `tag: super::Tag` - The tag that identifies the setting.
- `value: T` - The value for the setting.

**Methods:**

- `fn parse(s: &str) -> Option<Self>` - Parses a feature setting according to the CSS grammar.
- `fn parse_list(s: &str) -> impl Trait` - Parses a comma separated list of feature settings according to the CSS
- `fn parse(s: &str) -> Option<Self>` - Parses a variation setting according to the CSS grammar.
- `fn parse_list(s: &str) -> impl Trait` - Parses a comma separated list of variation settings according to the

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(v: &(&str, T)) -> Self`
- **From**
  - `fn from(v: &(Tag, T)) -> Self`
- **From**
  - `fn from(v: (&str, T)) -> Self`
- **From**
  - `fn from(v: (Tag, T)) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(v: &(&[u8; 4], T)) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(v: &([u8; 4], T)) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



