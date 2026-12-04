**num_bigint**

# Module: num_bigint

## Contents

**Structs**

- [`ParseBigIntError`](#parsebiginterror)
- [`TryFromBigIntError`](#tryfrombiginterror) - The error type returned when a checked conversion regarding big integer fails.

---

## num_bigint::ParseBigIntError

*Struct*

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Error**
  - `fn description(self: &Self) -> &str`



## num_bigint::TryFromBigIntError

*Struct*

The error type returned when a checked conversion regarding big integer fails.

**Generic Parameters:**
- T

**Methods:**

- `fn into_original(self: Self) -> T` - Extract the original value, if available. The value will be available

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Error**
  - `fn description(self: &Self) -> &str`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



