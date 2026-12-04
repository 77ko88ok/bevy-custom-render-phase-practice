**derive_more > try_unwrap**

# Module: try_unwrap

## Contents

**Structs**

- [`TryUnwrapError`](#tryunwraperror) - Error returned by the derived [`TryUnwrap`] implementation.

---

## derive_more::try_unwrap::TryUnwrapError

*Struct*

Error returned by the derived [`TryUnwrap`] implementation.

[`TryUnwrap`]: macro@crate::TryUnwrap

**Generic Parameters:**
- T

**Fields:**
- `input: T` - Original input value which failed to convert via the derived

**Traits:** Error, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



