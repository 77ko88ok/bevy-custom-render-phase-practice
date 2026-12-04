**encase > core > size_value**

# Module: core::size_value

## Contents

**Structs**

- [`SizeValue`](#sizevalue) - Helper type for size calculations

---

## encase::core::size_value::SizeValue

*Struct*

Helper type for size calculations

**Tuple Struct**: `(core::num::NonZeroU64)`

**Methods:**

- `fn new(val: u64) -> Self`
- `fn from(val: NonZeroU64) -> Self`
- `fn get(self: &Self) -> u64`
- `fn mul(self: Self, rhs: u64) -> Self`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



