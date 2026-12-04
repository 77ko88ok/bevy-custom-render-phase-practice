**rodio > math**

# Module: math

## Contents

**Functions**

- [`db_to_linear`](#db_to_linear) - Converts decibels to linear amplitude scale.
- [`linear_to_db`](#linear_to_db) - Converts linear amplitude scale to decibels.

---

## rodio::math::db_to_linear

*Function*

Converts decibels to linear amplitude scale.

This function converts a decibel value to its corresponding linear amplitude value
using the formula: `linear = 10^(decibels/20)` for amplitude.

# Arguments

* `decibels` - The decibel value to convert. Common ranges:
  - 0 dB = linear value of 1.0 (no change)
  - Positive dB values represent amplification (> 1.0)
  - Negative dB values represent attenuation (< 1.0)
  - -60 dB ≈ 0.001 (barely audible)
  - +20 dB = 10.0 (10x amplification)

# Returns

The linear amplitude value corresponding to the input decibels.

# Performance

This implementation is optimized for speed, being ~3-4% faster than the standard
`10f32.powf(decibels * 0.05)` approach, with a maximum error of only 2.48e-7
(representing about -132 dB precision).

```rust
fn db_to_linear(decibels: crate::common::Float) -> crate::common::Float
```



## rodio::math::linear_to_db

*Function*

Converts linear amplitude scale to decibels.

This function converts a linear amplitude value to its corresponding decibel value
using the formula: `decibels = 20 * log10(linear)` for amplitude.

# Arguments

* `linear` - The linear amplitude value to convert. Must be positive for meaningful results:
  - 1.0 = 0 dB (no change)
  - Values > 1.0 represent amplification (positive dB)
  - Values < 1.0 represent attenuation (negative dB)
  - 0.0 results in negative infinity
  - Negative values are not physically meaningful for amplitude

# Returns

The decibel value corresponding to the input linear amplitude.

# Performance

This implementation is optimized for speed, being faster than the standard
`20.0 * linear.log10()` approach while maintaining high precision.

# Special Cases

- `linear_to_db(0.0)` returns negative infinity
- Very small positive values approach negative infinity
- Negative values return NaN (not physically meaningful for amplitude)

```rust
fn linear_to_db(linear: crate::common::Float) -> crate::common::Float
```



