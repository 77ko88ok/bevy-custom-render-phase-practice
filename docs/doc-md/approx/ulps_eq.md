**approx > ulps_eq**

# Module: ulps_eq

## Contents

**Traits**

- [`UlpsEq`](#ulpseq) - Equality comparisons between two numbers using both the absolute difference and ULPs

---

## approx::ulps_eq::UlpsEq

*Trait*

Equality comparisons between two numbers using both the absolute difference and ULPs
(Units in Last Place) based comparisons.

**Methods:**

- `default_max_ulps`: The default ULPs to tolerate when testing values that are far-apart.
- `ulps_eq`: A test for equality that uses units in the last place (ULP) if the values are far apart.
- `ulps_ne`: The inverse of [`UlpsEq::ulps_eq`].



