**rand > distr > uniform > Uniform**

# Module: distr::uniform::Uniform

## Contents

**Functions**

- [`new`](#new) - Create a new `Uniform` instance, which samples uniformly from the half
- [`new_inclusive`](#new_inclusive) - Create a new `Uniform` instance, which samples uniformly from the closed

---

## rand::distr::uniform::Uniform::new

*Function*

Create a new `Uniform` instance, which samples uniformly from the half
open range `[low, high)` (excluding `high`).

For discrete types (e.g. integers), samples will always be strictly less
than `high`. For (approximations of) continuous types (e.g. `f32`, `f64`),
samples may equal `high` due to loss of precision but may not be
greater than `high`.

Fails if `low >= high`, or if `low`, `high` or the range `high - low` is
non-finite. In release mode, only the range is checked.

```rust
fn new<B1, B2>(low: B1, high: B2) -> Result<Uniform<X>, Error>
```



## rand::distr::uniform::Uniform::new_inclusive

*Function*

Create a new `Uniform` instance, which samples uniformly from the closed
range `[low, high]` (inclusive).

Fails if `low > high`, or if `low`, `high` or the range `high - low` is
non-finite. In release mode, only the range is checked.

```rust
fn new_inclusive<B1, B2>(low: B1, high: B2) -> Result<Uniform<X>, Error>
```



