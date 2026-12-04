**icu_locale_core > extensions > private**

# Module: extensions::private

## Contents

**Structs**

- [`Private`](#private) - A list of [`Private Use Extensions`] as defined in [`Unicode Locale

---

## icu_locale_core::extensions::private::Private

*Struct*

A list of [`Private Use Extensions`] as defined in [`Unicode Locale
Identifier`] specification.

Those extensions are treated as a pass-through, and no Unicode related
behavior depends on them.

# Examples

```
use icu::locale::extensions::private::{Private, Subtag};

let subtag1: Subtag = "foo".parse().expect("Failed to parse a Subtag.");
let subtag2: Subtag = "bar".parse().expect("Failed to parse a Subtag.");

let private = Private::from_vec_unchecked(vec![subtag1, subtag2]);
assert_eq!(&private.to_string(), "x-foo-bar");
```

[`Private Use Extensions`]: https://unicode.org/reports/tr35/#pu_extensions
[`Unicode Locale Identifier`]: https://unicode.org/reports/tr35/#Unicode_locale_identifier

**Tuple Struct**: `()`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn new() -> Self` - Returns a new empty list of private-use extensions. Same as [`default()`](Default::default()), but is `const`.
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn from_vec_unchecked(input: Vec<Subtag>) -> Self` - A constructor which takes a list of [`Subtag`]s.
- `fn new_single(input: Subtag) -> Self` - A constructor which takes a single [`Subtag`].
- `fn clear(self: & mut Self)` - Empties the [`Private`] list.

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



