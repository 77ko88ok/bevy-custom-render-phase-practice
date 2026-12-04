**half > vec**

# Module: vec

## Contents

**Traits**

- [`HalfBitsVecExt`](#halfbitsvecext) - Extensions to [`Vec<u16>`] to support reinterpret operations.
- [`HalfFloatVecExt`](#halffloatvecext) - Extensions to [`Vec<f16>`] and [`Vec<bf16>`] to support reinterpret operations.

---

## half::vec::HalfBitsVecExt

*Trait*

Extensions to [`Vec<u16>`] to support reinterpret operations.

This trait is sealed and cannot be implemented outside of this crate.

**Methods:**

- `reinterpret_into`: Reinterprets a vector of [`u16`] bits as a vector of [`struct@f16`] or [`bf16`] numbers.



## half::vec::HalfFloatVecExt

*Trait*

Extensions to [`Vec<f16>`] and [`Vec<bf16>`] to support reinterpret operations.

This trait is sealed and cannot be implemented outside of this crate.

**Methods:**

- `reinterpret_into`: Reinterprets a vector of [`struct@f16`]or [`bf16`] numbers as a vector of [`u16`] bits.
- `from_f32_slice`: Converts all of the elements of a `[f32]` slice into a new [`struct@f16`] or [`bf16`] vector.
- `from_f64_slice`: Converts all of the elements of a `[f64]` slice into a new [`struct@f16`] or [`bf16`] vector.



