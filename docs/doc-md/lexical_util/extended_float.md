**lexical_util > extended_float**

# Module: extended_float

## Contents

**Structs**

- [`ExtendedFloat`](#extendedfloat) - Extended precision floating-point type.

---

## lexical_util::extended_float::ExtendedFloat

*Struct*

Extended precision floating-point type.

This doesn't have any methods because it's used for **very** different
things for the Lemire, Bellepheron, and other algorithms. In Grisu,
it's an unbiased representation, for Lemire, it's a biased representation.

**Generic Parameters:**
- M

**Fields:**
- `mant: M` - Mantissa for the extended-precision float.
- `exp: i32` - Binary exponent for the extended-precision float.

**Methods:**

- `fn mantissa(self: &Self) -> M` - Get the mantissa component.
- `fn exponent(self: &Self) -> i32` - Get the exponent component.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



