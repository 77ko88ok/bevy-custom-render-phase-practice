**potential_utf > ustr**

# Module: ustr

## Contents

**Structs**

- [`PotentialUtf16`](#potentialutf16) - A `u16` slice that is expected to be a UTF-16 string but does not enforce that invariant.
- [`PotentialUtf8`](#potentialutf8) - A byte slice that is expected to be a UTF-8 string but does not enforce that invariant.

---

## potential_utf::ustr::PotentialUtf16

*Struct*

A `u16` slice that is expected to be a UTF-16 string but does not enforce that invariant.

See [`PotentialUtf8`] for more info.

**Tuple Struct**: `([u16])`

**Methods:**

- `fn from_slice(other: &[u16]) -> &Self` - Create a [`PotentialUtf16`] from a u16 slice.
- `fn chars(self: &Self) -> impl Trait` - Iterates the characters of the string.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## potential_utf::ustr::PotentialUtf8

*Struct*

A byte slice that is expected to be a UTF-8 string but does not enforce that invariant.

Use this type instead of `str` if you don't need to enforce UTF-8 during deserialization. For
example, strings that are keys of a map don't need to ever be reified as `str`s.

[`PotentialUtf8`] derefs to `[u8]`. To obtain a `str`, use [`Self::try_as_str()`].

The main advantage of this type over `[u8]` is that it serializes as a string in
human-readable formats like JSON.

# Examples

Using an [`PotentialUtf8`] as the key of a [`ZeroMap`]:

```
use potential_utf::PotentialUtf8;
use zerovec::ZeroMap;

// This map is cheap to deserialize, as we don't need to perform UTF-8 validation.
let map: ZeroMap<PotentialUtf8, u8> = [
    (PotentialUtf8::from_bytes(b"abc"), 11),
    (PotentialUtf8::from_bytes(b"def"), 22),
    (PotentialUtf8::from_bytes(b"ghi"), 33),
]
.into_iter()
.collect();

let key = "abc";
let value = map.get_copied(PotentialUtf8::from_str(key));
assert_eq!(Some(11), value);
```

[`ZeroMap`]: zerovec::ZeroMap

**Tuple Struct**: `([u8])`

**Methods:**

- `fn from_bytes(other: &[u8]) -> &Self` - Create a [`PotentialUtf8`] from a byte slice.
- `fn from_str(s: &str) -> &Self` - Create a [`PotentialUtf8`] from a string slice.
- `fn from_boxed_bytes(other: Box<[u8]>) -> Box<Self>` - Create a [`PotentialUtf8`] from boxed bytes.
- `fn from_boxed_str(other: Box<str>) -> Box<Self>` - Create a [`PotentialUtf8`] from a boxed `str`.
- `fn as_bytes(self: &Self) -> &[u8]` - Get the bytes from a [`PotentialUtf8`].
- `fn try_as_str(self: &Self) -> Result<&str, core::str::Utf8Error>` - Attempt to convert a [`PotentialUtf8`] to a `str`.

**Traits:** Eq, ZeroMapKV

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &str) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &str) -> bool`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **VarULE**
  - `fn validate_bytes(_: &[u8]) -> Result<(), zerovec::ule::UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



