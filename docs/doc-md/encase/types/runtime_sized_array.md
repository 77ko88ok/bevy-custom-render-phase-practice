**encase > types > runtime_sized_array**

# Module: types::runtime_sized_array

## Contents

**Structs**

- [`ArrayLength`](#arraylength) - Helper type meant to be used together with the [`derive@ShaderType`] derive macro

**Traits**

- [`Length`](#length)
- [`Truncate`](#truncate)

---

## encase::types::runtime_sized_array::ArrayLength

*Struct*

Helper type meant to be used together with the [`derive@ShaderType`] derive macro

This type should be interpreted as an [`u32`] in the shader

# Problem

There are cases where the use of the WGSL function [`arrayLength()`](https://gpuweb.github.io/gpuweb/wgsl/#array-builtin-functions)
might be inadequate because of its return value

- being a minimum of 1 due to how [`minBindingSize` is calculated](https://gpuweb.github.io/gpuweb/#ref-for-dom-gpubufferbindinglayout-minbindingsize%E2%91%A7)

- possibly being higher than expected due to padding at the end of a struct or buffer being interpreted as array elements

- representing the capacity of the array for use cases that require oversized buffers

# Solution

Using this type on a field of a struct with the [`derive@ShaderType`] derive macro will automatically:

- on write, write the length of the contained runtime-sized array as an [`u32`] to the buffer

- on read, read the value as an [`u32`] from the buffer (rep as `LEN`) and when reading the elements of the contained runtime-sized array a max of `LEN` elements will be read

**Unit Struct**

**Traits:** Eq, Copy, ShaderSize, ShaderType

**Trait Implementations:**

- **CreateFrom**
  - `fn create_from<B>(reader: & mut Reader<B>) -> Self`
- **Default**
  - `fn default() -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut Reader<B>)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## encase::types::runtime_sized_array::Length

*Trait*

**Methods:**

- `length`



## encase::types::runtime_sized_array::Truncate

*Trait*

**Methods:**

- `truncate`



