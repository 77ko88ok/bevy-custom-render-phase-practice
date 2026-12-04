**ash > vk > prelude**

# Module: vk::prelude

## Contents

**Structs**

- [`CStrTooLargeForStaticArray`](#cstrtoolargeforstaticarray)
- [`Packed24_8`](#packed24_8) - Holds 24 bits in the least significant bits of memory,

**Traits**

- [`TaggedStructure`](#taggedstructure) - Structures implementing this trait are layout-compatible with [`vk::BaseInStructure`] and

---

## ash::vk::prelude::CStrTooLargeForStaticArray

*Struct*

**Fields:**
- `static_array_size: usize`
- `c_str_size: usize`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## ash::vk::prelude::Packed24_8

*Struct*

Holds 24 bits in the least significant bits of memory,
and 8 bytes in the most significant bits of that memory,
occupying a single [`u32`] in total. This is commonly used in
[acceleration structure instances] such as
[`vk::AccelerationStructureInstanceKHR`],
[`vk::AccelerationStructureSRTMotionInstanceNV`] and
[`vk::AccelerationStructureMatrixMotionInstanceNV`].

[acceleration structure instances]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VkAccelerationStructureInstanceKHR.html#_description

**Tuple Struct**: `()`

**Methods:**

- `fn new(low_24: u32, high_8: u8) -> Self`
- `fn low_24(self: &Self) -> u32` - Extracts the least-significant 24 bits (3 bytes) of this integer
- `fn high_8(self: &Self) -> u8` - Extracts the most significant 8 bits (single byte) of this integer

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## ash::vk::prelude::TaggedStructure

*Trait*

Structures implementing this trait are layout-compatible with [`vk::BaseInStructure`] and
[`vk::BaseOutStructure`]. Such structures have an `s_type` field indicating its type, which
must always match the value of [`TaggedStructure::STRUCTURE_TYPE`].

**Methods:**

- `STRUCTURE_TYPE`



