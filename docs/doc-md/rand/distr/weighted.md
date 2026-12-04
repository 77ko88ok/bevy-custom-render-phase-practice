**rand > distr > weighted**

# Module: distr::weighted

## Contents

**Enums**

- [`Error`](#error) - Invalid weight errors

**Traits**

- [`Weight`](#weight) - Bounds on a weight

---

## rand::distr::weighted::Error

*Enum*

Invalid weight errors

This type represents errors from [`WeightedIndex::new`],
[`WeightedIndex::update_weights`] and other weighted distributions.

**Variants:**
- `InvalidInput` - The input weight sequence is empty, too long, or wrongly ordered
- `InvalidWeight` - A weight is negative, too large for the distribution, or not a valid number
- `InsufficientNonZero` - Not enough non-zero weights are available to sample values
- `Overflow` - Overflow when calculating the sum of weights

**Traits:** Eq, Copy, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## rand::distr::weighted::Weight

*Trait*

Bounds on a weight

See usage in [`WeightedIndex`].

**Methods:**

- `ZERO`: Representation of 0
- `checked_add_assign`: Checked addition



