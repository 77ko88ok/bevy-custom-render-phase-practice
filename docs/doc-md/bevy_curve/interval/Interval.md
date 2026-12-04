**bevy_curve > interval > Interval**

# Module: interval::Interval

## Contents

**Functions**

- [`new`](#new) - Create a new [`Interval`] with the specified `start` and `end`. The interval can be unbounded

---

## bevy_curve::interval::Interval::new

*Function*

Create a new [`Interval`] with the specified `start` and `end`. The interval can be unbounded
but cannot be empty (so `start` must be less than `end`) and neither endpoint can be NaN; invalid
parameters will result in an error.

```rust
fn new(start: f32, end: f32) -> Result<Self, InvalidIntervalError>
```



