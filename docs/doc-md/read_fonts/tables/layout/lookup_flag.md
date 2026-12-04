**read_fonts > tables > layout > lookup_flag**

# Module: tables::layout::lookup_flag

## Contents

**Structs**

- [`LookupFlag`](#lookupflag) - The [LookupFlag](https://learn.microsoft.com/en-us/typography/opentype/spec/chapter2#lookupFlag) bit enumeration.

---

## read_fonts::tables::layout::lookup_flag::LookupFlag

*Struct*

The [LookupFlag](https://learn.microsoft.com/en-us/typography/opentype/spec/chapter2#lookupFlag) bit enumeration.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Return new, empty flags
- `fn from_bits_truncate(bits: u16) -> Self` - Construct a LookupFlag from a raw value, discarding invalid bits
- `fn to_bits(self: Self) -> u16` - Raw transmutation to u16.
- `fn contains(self: &Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn mark_attachment_class(self: Self) -> Option<u16>` - If not zero, skips over all marks of attachment type different from specified.
- `fn set_mark_attachment_class(self: & mut Self, val: u16)` - If not zero, skips over all marks of attachment type different from specified.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> <Self as >::Output`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Self)`
- **Sub**
  - `fn sub(self: Self, rhs: Self) -> Self` - Returns the difference between the flags in `self` and `other`.



