**arrayvec > errors**

# Module: errors

## Contents

**Structs**

- [`CapacityError`](#capacityerror) - Error value indicating insufficient capacity

---

## arrayvec::errors::CapacityError

*Struct*

Error value indicating insufficient capacity

**Generic Parameters:**
- T

**Methods:**

- `fn new(element: T) -> CapacityError<T>` - Create a new `CapacityError` from `element`.
- `fn element(self: Self) -> T` - Extract the overflowing element
- `fn simplify(self: Self) -> CapacityError` - Convert into a `CapacityError` that does not carry an element.

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`



