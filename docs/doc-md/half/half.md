**half**

# Module: half

## Contents

**Modules**

- [`prelude`](#prelude) - A collection of the most used items and traits in this crate for easy importing.
- [`slice`](#slice) - Contains utility functions and traits to convert between slices of [`u16`] bits and [`struct@f16`] or
- [`vec`](#vec) - Contains utility functions and traits to convert between vectors of [`u16`] bits and [`struct@f16`] or

---

## Module: prelude

A collection of the most used items and traits in this crate for easy importing.

# Examples

```rust
use half::prelude::*;
```



## Module: slice

Contains utility functions and traits to convert between slices of [`u16`] bits and [`struct@f16`] or
[`struct@bf16`] numbers.

The utility [`HalfBitsSliceExt`] sealed extension trait is implemented for `[u16]` slices,
while the utility [`HalfFloatSliceExt`] sealed extension trait is implemented for both `[f16]`
and `[bf16]` slices. These traits provide efficient conversions and reinterpret casting of
larger buffers of floating point values, and are automatically included in the
[`prelude`][crate::prelude] module.



## Module: vec

Contains utility functions and traits to convert between vectors of [`u16`] bits and [`struct@f16`] or
[`bf16`] vectors.

The utility [`HalfBitsVecExt`] sealed extension trait is implemented for [`Vec<u16>`] vectors,
while the utility [`HalfFloatVecExt`] sealed extension trait is implemented for both
[`Vec<f16>`] and [`Vec<bf16>`] vectors. These traits provide efficient conversions and
reinterpret casting of larger buffers of floating point values, and are automatically included
in the [`prelude`][crate::prelude] module.

This module is only available with the `std` or `alloc` feature.



