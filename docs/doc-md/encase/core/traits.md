**encase > core > traits**

# Module: core::traits

## Contents

**Structs**

- [`Metadata`](#metadata)

**Traits**

- [`CalculateSizeFor`](#calculatesizefor) - Trait implemented for
- [`CreateFrom`](#createfrom)
- [`ReadFrom`](#readfrom)
- [`RuntimeSizedArray`](#runtimesizedarray)
- [`ShaderSize`](#shadersize) - Trait implemented for all [WGSL fixed-footprint types](https://gpuweb.github.io/gpuweb/wgsl/#fixed-footprint-types)
- [`ShaderType`](#shadertype) - Base trait for all [WGSL host-shareable types](https://gpuweb.github.io/gpuweb/wgsl/#host-shareable-types)
- [`WriteInto`](#writeinto)

---

## encase::core::traits::CalculateSizeFor

*Trait*

Trait implemented for
[WGSL runtime-sized arrays](https://gpuweb.github.io/gpuweb/wgsl/#runtime-sized) and
[WGSL structs containing runtime-sized arrays](https://gpuweb.github.io/gpuweb/wgsl/#struct-types)
(non fixed-footprint types)

**Methods:**

- `calculate_size_for`: Returns the size of `Self` assuming the (contained) runtime-sized array has `nr_of_el` elements



## encase::core::traits::CreateFrom

*Trait*

**Methods:**

- `create_from`



## encase::core::traits::Metadata

*Struct*

**Generic Parameters:**
- E

**Fields:**
- `alignment: super::AlignmentValue`
- `has_uniform_min_alignment: bool`
- `min_size: super::SizeValue`
- `is_pod: bool`
- `extra: E`

**Methods:**

- `fn stride(self: Self) -> SizeValue`
- `fn el_padding(self: Self) -> u64`
- `fn col_padding(self: Self) -> u64`
- `fn from_alignment_and_size(alignment: u64, size: u64) -> Self`
- `fn alignment(self: Self) -> AlignmentValue`
- `fn uniform_min_alignment(self: Self) -> Option<AlignmentValue>`
- `fn min_size(self: Self) -> SizeValue`
- `fn is_pod(self: Self) -> bool`
- `fn pod(self: Self) -> Self`
- `fn no_pod(self: Self) -> Self`
- `fn offset(self: Self, i: usize) -> u64`
- `fn last_offset(self: Self) -> u64`
- `fn padding(self: Self, i: usize) -> u64`



## encase::core::traits::ReadFrom

*Trait*

**Methods:**

- `read_from`



## encase::core::traits::RuntimeSizedArray

*Trait*

**Methods:**

- `len`



## encase::core::traits::ShaderSize

*Trait*

Trait implemented for all [WGSL fixed-footprint types](https://gpuweb.github.io/gpuweb/wgsl/#fixed-footprint-types)

**Methods:**

- `SHADER_SIZE`: Represents [WGSL Size](https://gpuweb.github.io/gpuweb/wgsl/#alignment-and-size) (equivalent to [`ShaderType::min_size`])



## encase::core::traits::ShaderType

*Trait*

Base trait for all [WGSL host-shareable types](https://gpuweb.github.io/gpuweb/wgsl/#host-shareable-types)

**Methods:**

- `min_size`: Represents the minimum size of `Self` (equivalent to [GPUBufferBindingLayout.minBindingSize](https://gpuweb.github.io/gpuweb/#dom-gpubufferbindinglayout-minbindingsize))
- `size`: Returns the size of `Self` at runtime
- `assert_uniform_compat`: Asserts that `Self` meets the requirements of the



## encase::core::traits::WriteInto

*Trait*

**Methods:**

- `write_into`



