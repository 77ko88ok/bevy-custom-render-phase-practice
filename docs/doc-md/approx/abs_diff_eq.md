**approx > abs_diff_eq**

# Module: abs_diff_eq

## Contents

**Traits**

- [`AbsDiffEq`](#absdiffeq) - Equality that is defined using the absolute difference of two numbers.

---

## approx::abs_diff_eq::AbsDiffEq

*Trait*

Equality that is defined using the absolute difference of two numbers.

**Methods:**

- `Epsilon`: Used for specifying relative comparisons.
- `default_epsilon`: The default tolerance to use when testing values that are close together.
- `abs_diff_eq`: A test for equality that uses the absolute difference to compute the approximate
- `abs_diff_ne`: The inverse of [`AbsDiffEq::abs_diff_eq`].



