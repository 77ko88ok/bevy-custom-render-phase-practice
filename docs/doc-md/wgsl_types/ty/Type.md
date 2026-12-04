**wgsl_types > ty > Type**

# Module: ty::Type

## Contents

**Functions**

- [`loaded`](#loaded) - Apply the load rule.
- [`min_size_of`](#min_size_of) - Variant of [`Type::size_of`], but for runtime-sized arrays, it returns the minimum
- [`size_of`](#size_of) - Compute the size of the type.

---

## wgsl_types::ty::Type::loaded

*Function*

Apply the load rule.

Reference: <https://www.w3.org/TR/WGSL/#load-rule>

```rust
fn loaded(self: Self) -> Self
```



## wgsl_types::ty::Type::min_size_of

*Function*

Variant of [`Type::size_of`], but for runtime-sized arrays, it returns the minimum
size of the array, i.e. the size of an array with one element.

```rust
fn min_size_of(self: &Self) -> Option<u32>
```



## wgsl_types::ty::Type::size_of

*Function*

Compute the size of the type.

Return `None` if the type is not host-shareable, or if it contains a
runtime-sized array. See [`Type::min_size_of`] for runtime-sized arrays.

Reference: <https://www.w3.org/TR/WGSL/#alignment-and-size>

```rust
fn size_of(self: &Self) -> Option<u32>
```



