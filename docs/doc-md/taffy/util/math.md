**taffy > util > math**

# Module: util::math

## Contents

**Traits**

- [`MaybeMath`](#maybemath) - A trait to conveniently calculate minimums and maximums when some data may not be defined

---

## taffy::util::math::MaybeMath

*Trait*

A trait to conveniently calculate minimums and maximums when some data may not be defined

If the left-hand value is [`None`], these operations return [`None`].
If the right-hand value is [`None`], it is treated as zero.

**Methods:**

- `maybe_min`: Returns the minimum of `self` and `rhs`
- `maybe_max`: Returns the maximum of `self` and `rhs`
- `maybe_clamp`: Returns `self` clamped between `min` and `max`
- `maybe_add`: Adds `self` and `rhs`.
- `maybe_sub`: Subtracts rhs from `self`, treating [`None`] values as default



