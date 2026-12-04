**potential_utf > uchar**

# Module: uchar

## Contents

**Structs**

- [`PotentialCodePoint`](#potentialcodepoint) - A 24-bit numeric data type that is expected to be a Unicode scalar value, but is not

---

## potential_utf::uchar::PotentialCodePoint

*Struct*

A 24-bit numeric data type that is expected to be a Unicode scalar value, but is not
validated as such.

Use this type instead of `char` when you want to deal with data that is expected to be valid
Unicode scalar values, but you want control over when or if you validate that assumption.

# Examples

```
use potential_utf::PotentialCodePoint;

assert_eq!(PotentialCodePoint::from_u24(0x68).try_to_char(), Ok('h'));
assert_eq!(PotentialCodePoint::from_char('i').try_to_char(), Ok('i'));
assert_eq!(
    PotentialCodePoint::from_u24(0x1F44B).try_to_char(),
    Ok('👋')
);

assert!(PotentialCodePoint::from_u24(0xDE01).try_to_char().is_err());
assert_eq!(
    PotentialCodePoint::from_u24(0xDE01).to_char_lossy(),
    char::REPLACEMENT_CHARACTER
);
```

**Tuple Struct**: `()`

**Methods:**

- `fn from_char(c: char) -> Self` - Create a [`PotentialCodePoint`] from a `char`.
- `fn from_u24(c: u32) -> Self` - Create [`PotentialCodePoint`] from a u32 value, ignoring the most significant 8 bits.
- `fn try_to_char(self: Self) -> Result<char, core::char::CharTryFromError>` - Attempt to convert a [`PotentialCodePoint`] to a `char`.
- `fn to_char_lossy(self: Self) -> char` - Convert a [`PotentialCodePoint`] to a [`char`], returning [`char::REPLACEMENT_CHARACTER`]
- `fn to_char_unchecked(self: Self) -> char` - Convert a [`PotentialCodePoint`] to a `char` without checking that it is
- `fn to_unaligned(self: Self) -> zerovec::ule::RawBytesULE<3>` - For converting to the ULE type in a const context

**Traits:** Copy, EqULE, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(value: char) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &char) -> Option<Ordering>`
- **TryFrom**
  - `fn try_from(x: u32) -> Result<Self, ()>`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &char) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`



