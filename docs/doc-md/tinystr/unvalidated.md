**tinystr > unvalidated**

# Module: unvalidated

## Contents

**Structs**

- [`UnvalidatedTinyAsciiStr`](#unvalidatedtinyasciistr) - A fixed-length bytes array that is expected to be an ASCII string but does not enforce that invariant.

---

## tinystr::unvalidated::UnvalidatedTinyAsciiStr

*Struct*

A fixed-length bytes array that is expected to be an ASCII string but does not enforce that invariant.

Use this type instead of `TinyAsciiStr` if you don't need to enforce ASCII during deserialization. For
example, strings that are keys of a map don't need to ever be reified as `TinyAsciiStr`s.

The main advantage of this type over `[u8; N]` is that it serializes as a string in
human-readable formats like JSON.

**Generic Parameters:**
- const N

**Tuple Struct**: `()`

**Methods:**

- `fn try_into_tinystr(self: Self) -> Result<TinyAsciiStr<N>, ParseError>` - Converts into a [`TinyAsciiStr`]. Fails if the bytes are not valid ASCII.
- `fn try_from_utf8(bytes: &[u8]) -> Result<Self, ParseError>` - Creates one of these from a byte slice. Fails if the bytes are too long, but
- `fn from_utf8_unchecked(bytes: [u8; N]) -> Self` - Creates one of these from a raw byte array.
- `fn default() -> Self` - Returns the empty string.

**Traits:** ZeroMapKV, Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(other: TinyAsciiStr<N>) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



