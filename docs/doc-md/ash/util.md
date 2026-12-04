**ash > util**

# Module: util

## Contents

**Structs**

- [`Align`](#align) - [`Align`] handles dynamic alignment. The is useful for dynamic uniform buffers where
- [`AlignIter`](#aligniter)

**Functions**

- [`read_spv`](#read_spv) - Decode SPIR-V from bytes.

---

## ash::util::Align

*Struct*

[`Align`] handles dynamic alignment. The is useful for dynamic uniform buffers where
the alignment might be different. For example a 4x4 f32 matrix has a size of 64 bytes
but the min alignment for a dynamic uniform buffer might be 256 bytes. A slice of `&[Mat4x4<f32>]`
has a memory layout of `[[64 bytes], [64 bytes], [64 bytes]]`, but it might need to have a memory
layout of `[[256 bytes], [256 bytes], [256 bytes]]`.
[`Align::copy_from_slice`] will copy a slice of `&[T]` directly into the host memory without
an additional allocation and with the correct alignment.

**Generic Parameters:**
- T

**Methods:**

- `fn copy_from_slice(self: & mut Self, slice: &[T])`
- `fn new(ptr: *mut c_void, alignment: vk::DeviceSize, size: vk::DeviceSize) -> Self`
- `fn iter_mut(self: & mut Self) -> AlignIter<T>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## ash::util::AlignIter

*Struct*

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## ash::util::read_spv

*Function*

Decode SPIR-V from bytes.

This function handles SPIR-V of arbitrary endianness gracefully, and returns correctly aligned
storage.

# Examples
```no_run
// Decode SPIR-V from a file
let mut file = std::fs::File::open("/path/to/shader.spv").unwrap();
let words = ash::util::read_spv(&mut file).unwrap();
```
```
// Decode SPIR-V from memory
const SPIRV: &[u8] = &[
    // ...
#   0x03, 0x02, 0x23, 0x07,
];
let words = ash::util::read_spv(&mut std::io::Cursor::new(&SPIRV[..])).unwrap();
```

```rust
fn read_spv<R>(x: & mut R) -> io::Result<Vec<u32>>
```



