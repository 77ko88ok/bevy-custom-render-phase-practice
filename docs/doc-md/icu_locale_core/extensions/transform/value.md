**icu_locale_core > extensions > transform > value**

# Module: extensions::transform::value

## Contents

**Structs**

- [`Value`](#value) - A value used in a list of [`Fields`](super::Fields).

---

## icu_locale_core::extensions::transform::value::Value

*Struct*

A value used in a list of [`Fields`](super::Fields).

The value has to be a sequence of one or more alphanumerical strings
separated by `-`.
Each part of the sequence has to be no shorter than three characters and no
longer than 8.

# Examples

```
use icu::locale::extensions::transform::Value;

"hybrid".parse::<Value>().expect("Valid Value.");

"hybrid-foobar".parse::<Value>().expect("Valid Value.");

"no".parse::<Value>().expect_err("Invalid Value.");
```

**Tuple Struct**: `()`

**Methods:**

- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



