**tinystr > ascii**

# Module: ascii

## Contents

**Structs**

- [`TinyAsciiStr`](#tinyasciistr)

---

## tinystr::ascii::TinyAsciiStr

*Struct*

**Generic Parameters:**
- const N

**Methods:**

- `fn to_ascii_lowercase(self: Self) -> Self` - Converts this type to its ASCII lower case equivalent in-place.
- `fn to_ascii_titlecase(self: Self) -> Self` - Converts this type to its ASCII title case equivalent in-place.
- `fn to_ascii_uppercase(self: Self) -> Self` - Converts this type to its ASCII upper case equivalent in-place.
- `fn default() -> Self`
- `fn try_from_str(s: &str) -> Result<Self, ParseError>`
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - Creates a `TinyAsciiStr<N>` from the given UTF-8 slice.
- `fn try_from_utf16(code_units: &[u16]) -> Result<Self, ParseError>` - Creates a `TinyAsciiStr<N>` from the given UTF-16 slice.
- `fn from_utf8_lossy(code_units: &[u8], replacement: u8) -> Self` - Creates a `TinyAsciiStr<N>` from a UTF-8 slice, replacing invalid code units.
- `fn from_utf16_lossy(code_units: &[u16], replacement: u8) -> Self` - Creates a `TinyAsciiStr<N>` from a UTF-16 slice, replacing invalid code units.
- `fn try_from_raw(raw: [u8; N]) -> Result<Self, ParseError>` - Attempts to parse a fixed-length byte array to a `TinyAsciiStr`.
- `fn new_unsigned_decimal(number: u32) -> Result<Self, Self>` - Creates a `TinyAsciiStr<N>` containing the decimal representation of
- `fn as_str(self: &Self) -> &str`
- `fn len(self: &Self) -> usize`
- `fn is_empty(self: &Self) -> bool`
- `fn as_utf8(self: &Self) -> &[u8]`
- `fn all_bytes(self: &Self) -> &[u8; N]`
- `fn resize<const M>(self: Self) -> TinyAsciiStr<M>` - Resizes a `TinyAsciiStr<N>` to a `TinyAsciiStr<M>`.
- `fn concat<const M, const Q>(self: Self, other: TinyAsciiStr<M>) -> TinyAsciiStr<Q>` - Returns a `TinyAsciiStr<Q>` with the concatenation of this string,
- `fn from_utf8_unchecked(code_units: [u8; N]) -> Self` - # Safety
- `fn is_ascii_alphabetic(self: &Self) -> bool` - Checks if the value is composed of ASCII alphabetic characters:
- `fn is_ascii_alphanumeric(self: &Self) -> bool` - Checks if the value is composed of ASCII alphanumeric characters:
- `fn is_ascii_numeric(self: &Self) -> bool` - Checks if the value is composed of ASCII decimal digits:
- `fn is_ascii_lowercase(self: &Self) -> bool` - Checks if the value is in ASCII lower case.
- `fn is_ascii_titlecase(self: &Self) -> bool` - Checks if the value is in ASCII title case.
- `fn is_ascii_uppercase(self: &Self) -> bool` - Checks if the value is in ASCII upper case.
- `fn is_ascii_alphabetic_lowercase(self: &Self) -> bool` - Checks if the value is composed of ASCII alphabetic lower case characters:
- `fn is_ascii_alphabetic_titlecase(self: &Self) -> bool` - Checks if the value is composed of ASCII alphabetic, with the first character being ASCII uppercase, and all others ASCII lowercase.
- `fn is_ascii_alphabetic_uppercase(self: &Self) -> bool` - Checks if the value is composed of ASCII alphabetic upper case characters:
- `fn to_unvalidated(self: Self) -> UnvalidatedTinyAsciiStr<N>`

**Traits:** ZeroMapKV, NicheBytes, Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &String) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &&str) -> bool`
- **Deref**
  - `fn deref(self: &Self) -> &str`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &str) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **Borrow**
  - `fn borrow(self: &Self) -> &str`



