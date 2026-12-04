**pxfm > powf**

# Module: powf

## Contents

**Functions**

- [`dirty_powf`](#dirty_powf) - Dirty fast pow
- [`f_powf`](#f_powf) - Power function
- [`powf`](#powf) - Power function for given value for const context.

---

## pxfm::powf::dirty_powf

*Function*

Dirty fast pow

```rust
fn dirty_powf(d: f32, n: f32) -> f32
```



## pxfm::powf::f_powf

*Function*

Power function

Max found ULP 0.5

```rust
fn f_powf(x: f32, y: f32) -> f32
```



## pxfm::powf::powf

*Function*

Power function for given value for const context.
This is simplified version just to make a good approximation on const context.

```rust
fn powf(d: f32, n: f32) -> f32
```



