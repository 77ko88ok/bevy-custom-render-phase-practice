**icu_locale_core > preferences > extensions > unicode > keywords > currency**

# Module: preferences::extensions::unicode::keywords::currency

## Contents

**Structs**

- [`CurrencyType`](#currencytype) - A Unicode Currency Identifier defines a type of currency.

---

## icu_locale_core::preferences::extensions::unicode::keywords::currency::CurrencyType

*Struct*

A Unicode Currency Identifier defines a type of currency.

The valid values are listed in [LDML](https://unicode.org/reports/tr35/#UnicodeCurrencyIdentifier).

**Tuple Struct**: `()`

**Methods:**

- `fn iso_code(self: Self) -> TinyAsciiStr<3>` - Returns the ISO 4217 3-letter upper case currency code as a [`TinyAsciiStr<3>`].
- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn try_from_str(s: &str) -> Result<Self, crate::parser::errors::ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, crate::parser::errors::ParseError>` - See [`Self::try_from_str`]
- `fn try_from_raw(raw: [u8; 3]) -> Result<Self, crate::parser::errors::ParseError>` - Safely creates a [`CurrencyType`] from its raw format
- `fn from_raw_unchecked(v: [u8; 3]) -> Self` - Unsafely creates a [`CurrencyType`] from its raw format
- `fn into_raw(self: Self) -> [u8; 3]` - Deconstructs into a raw format to be consumed by
- `fn as_str(self: &Self) -> &str` - A helper function for displaying as a `&str`.
- `fn strict_cmp(self: Self, other: &[u8]) -> core::cmp::Ordering` - Compare with BCP-47 bytes.
- `fn normalizing_eq(self: Self, other: &str) -> bool` - Compare with a potentially unnormalized BCP-47 string.

**Traits:** Eq, Copy, NicheBytes, ZeroMapKV

**Trait Implementations:**

- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn write_to_parts<S>(self: &Self, sink: & mut S) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> $crate::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
  - `fn write_to_string(self: &Self) -> $crate::_internal::Cow<str>`
- **PreferenceKey**
  - `fn unicode_extension_key() -> Option<Key>`
  - `fn try_from_key_value(key: &Key, value: &Value) -> Result<Option<Self>, PreferencesParseError>`
  - `fn unicode_extension_value(self: &Self) -> Option<Value>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **TryFrom**
  - `fn try_from(input: &Value) -> Result<Self, <Self as >::Error>`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), zerovec::ule::UleError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **TryFrom**
  - `fn try_from(input: Value) -> Result<Self, <Self as >::Error>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



