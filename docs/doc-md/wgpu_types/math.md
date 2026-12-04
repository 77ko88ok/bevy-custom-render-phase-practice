**wgpu_types > math**

# Module: math

## Contents

**Functions**

- [`align_to`](#align_to) - Aligns a `value` to an `alignment`.

**Traits**

- [`AlignTo`](#alignto) - Trait for adjusting integers to the next multiple of an alignment.

---

## wgpu_types::math::AlignTo

*Trait*

Trait for adjusting integers to the next multiple of an alignment.

**Methods:**

- `align_to`: Aligns `self` to `alignment`.



## wgpu_types::math::align_to

*Function*

Aligns a `value` to an `alignment`.

Returns the first number greater than or equal to `value` that is also a
multiple of `alignment`. If `value` is already a multiple of `alignment`,
`value` will be returned.

# Panics

If aligning `value` to `alignment` would overflow.

# Examples

```
# use wgpu_types::math::align_to;
assert_eq!(align_to(253_u32, 16), 256);
assert_eq!(align_to(256_u32, 16), 256);
assert_eq!(align_to(0_u32, 16), 0);
```


```rust
fn align_to<T>(value: T, alignment: T) -> T
```



