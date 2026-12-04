**itertools > minmax**

# Module: minmax

## Contents

**Enums**

- [`MinMaxResult`](#minmaxresult) - `MinMaxResult` is an enum returned by `minmax`.

---

## itertools::minmax::MinMaxResult

*Enum*

`MinMaxResult` is an enum returned by `minmax`.

See [`.minmax()`](crate::Itertools::minmax) for more detail.

**Generic Parameters:**
- T

**Variants:**
- `NoElements` - Empty iterator
- `OneElement(T)` - Iterator with one element, so the minimum and maximum are the same
- `MinMax(T, T)` - More than one element in the iterator, the first element is not larger

**Methods:**

- `fn into_option(self: Self) -> Option<(T, T)>` - `into_option` creates an `Option` of type `(T, T)`. The returned `Option`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



