**half > slice**

# Module: slice

## Contents

**Traits**

- [`HalfBitsSliceExt`](#halfbitssliceext) - Extensions to `[u16]` slices to support reinterpret operations.
- [`HalfFloatSliceExt`](#halffloatsliceext) - Extensions to `[f16]` and `[bf16]` slices to support conversion and reinterpret operations.

---

## half::slice::HalfBitsSliceExt

*Trait*

Extensions to `[u16]` slices to support reinterpret operations.

This trait is sealed and cannot be implemented outside of this crate.

**Methods:**

- `reinterpret_cast`: Reinterprets a slice of [`u16`] bits as a slice of [`struct@f16`] or [`struct@bf16`] numbers.
- `reinterpret_cast_mut`: Reinterprets a mutable slice of [`u16`] bits as a mutable slice of [`struct@f16`] or [`struct@bf16`]



## half::slice::HalfFloatSliceExt

*Trait*

Extensions to `[f16]` and `[bf16]` slices to support conversion and reinterpret operations.

This trait is sealed and cannot be implemented outside of this crate.

**Methods:**

- `reinterpret_cast`: Reinterprets a slice of [`struct@f16`] or [`struct@bf16`] numbers as a slice of [`u16`] bits.
- `reinterpret_cast_mut`: Reinterprets a mutable slice of [`struct@f16`] or [`struct@bf16`] numbers as a mutable slice of [`u16`].
- `convert_from_f32_slice`: Converts all of the elements of a `[f32]` slice into [`struct@f16`] or [`struct@bf16`] values in `self`.
- `convert_from_f64_slice`: Converts all of the elements of a `[f64]` slice into [`struct@f16`] or [`struct@bf16`] values in `self`.
- `convert_to_f32_slice`: Converts all of the [`struct@f16`] or [`struct@bf16`] elements of `self` into [`f32`] values in `dst`.
- `convert_to_f64_slice`: Converts all of the [`struct@f16`] or [`struct@bf16`] elements of `self` into [`f64`] values in `dst`.
- `to_f32_vec`: Converts all of the [`struct@f16`] or [`struct@bf16`] elements of `self` into [`f32`] values in a new
- `to_f64_vec`: Converts all of the [`struct@f16`] or [`struct@bf16`] elements of `self` into [`f64`] values in a new



