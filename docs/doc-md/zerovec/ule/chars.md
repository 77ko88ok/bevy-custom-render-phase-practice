**zerovec > ule > chars**

# Module: ule::chars

## Contents

**Structs**

- [`CharULE`](#charule) - A u8 array of little-endian data corresponding to a Unicode scalar value.

---

## zerovec::ule::chars::CharULE

*Struct*

A u8 array of little-endian data corresponding to a Unicode scalar value.

The bytes of a `CharULE` are guaranteed to represent a little-endian-encoded u32 that is a
valid `char` and can be converted without validation.

# Examples

Convert a `char` to a `CharULE` and back again:

```
use zerovec::ule::{AsULE, CharULE, ULE};

let c1 = '𑄃';
let ule = c1.to_unaligned();
assert_eq!(CharULE::slice_as_bytes(&[ule]), &[0x03, 0x11, 0x01]);
let c2 = char::from_unaligned(ule);
assert_eq!(c1, c2);
```

Attempt to parse invalid bytes to a `CharULE`:

```
use zerovec::ule::{CharULE, ULE};

let bytes: &[u8] = &[0xFF, 0xFF, 0xFF, 0xFF];
CharULE::parse_bytes_to_slice(bytes).expect_err("Invalid bytes");
```

**Tuple Struct**: `()`

**Methods:**

- `fn from_aligned(c: char) -> Self` - Converts a [`char`] to a [`CharULE`]. This is equivalent to calling
- `fn to_char(self: Self) -> char` - Converts this [`CharULE`] to a [`char`]. This is equivalent to calling
- `fn from_array<const N>(arr: [char; N]) -> [Self; N]` - Convert an array of `char` to an array of `CharULE`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`



