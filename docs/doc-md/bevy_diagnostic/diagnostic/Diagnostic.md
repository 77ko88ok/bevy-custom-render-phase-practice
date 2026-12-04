**bevy_diagnostic > diagnostic > Diagnostic**

# Module: diagnostic::Diagnostic

## Contents

**Functions**

- [`smoothed`](#smoothed) - Return the exponential moving average of this diagnostic.
- [`with_smoothing_factor`](#with_smoothing_factor) - The smoothing factor used for the exponential smoothing used for

---

## bevy_diagnostic::diagnostic::Diagnostic::smoothed

*Function*

Return the exponential moving average of this diagnostic.

This is by default tuned to behave reasonably well for a typical
measurement that changes every frame such as frametime. This can be
adjusted using [`with_smoothing_factor`](Self::with_smoothing_factor).

```rust
fn smoothed(self: &Self) -> Option<f64>
```



## bevy_diagnostic::diagnostic::Diagnostic::with_smoothing_factor

*Function*

The smoothing factor used for the exponential smoothing used for
[`smoothed`](Self::smoothed).

If measurements come in less frequently than `smoothing_factor` seconds
apart, no smoothing will be applied. As measurements come in more
frequently, the smoothing takes a greater effect such that it takes
approximately `smoothing_factor` seconds for 83% of an instantaneous
change in measurement to be reflected in the smoothed value.

A smoothing factor of 0.0 will effectively disable smoothing.

```rust
fn with_smoothing_factor(self: Self, smoothing_factor: f64) -> Self
```



