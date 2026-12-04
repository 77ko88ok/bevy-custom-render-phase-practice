**euclid**

# Module: euclid

## Contents

**Modules**

- [`approxord`](#approxord) - Utilities for testing approximate ordering - especially true for
- [`default`](#default) - A set of aliases for all types, tagged with the default unknown unit.
- [`num`](#num) - A one-dimensional length, tagged with its units.

**Structs**

- [`UnknownUnit`](#unknownunit) - The default unit.

---

## euclid::UnknownUnit

*Struct*

The default unit.

**Unit Struct**

**Traits:** Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## Module: approxord

Utilities for testing approximate ordering - especially true for
floating point types, where NaN's cannot be ordered.



## Module: default

A set of aliases for all types, tagged with the default unknown unit.



## Module: num

A one-dimensional length, tagged with its units.



