**approx > relative_eq**

# Module: relative_eq

## Contents

**Traits**

- [`RelativeEq`](#relativeeq) - Equality comparisons between two numbers using both the absolute difference and

---

## approx::relative_eq::RelativeEq

*Trait*

Equality comparisons between two numbers using both the absolute difference and
relative based comparisons.

**Methods:**

- `default_max_relative`: The default relative tolerance for testing values that are far-apart.
- `relative_eq`: A test for equality that uses a relative comparison if the values are far apart.
- `relative_ne`: The inverse of [`RelativeEq::relative_eq`].



