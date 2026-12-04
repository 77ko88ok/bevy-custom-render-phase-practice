**wgpu_types > binding**

# Module: binding

## Contents

**Structs**

- [`BindGroupLayoutEntry`](#bindgrouplayoutentry) - Describes a single binding inside a bind group.
- [`ShaderStages`](#shaderstages) - Describes the shader stages that a binding will be visible from.

**Enums**

- [`BindingType`](#bindingtype) - Type of a binding in a [bind group layout][`BindGroupLayoutEntry`].
- [`BufferBindingType`](#bufferbindingtype) - Specific type of a buffer binding.
- [`SamplerBindingType`](#samplerbindingtype) - Specific type of a sampler binding.

---

## wgpu_types::binding::BindGroupLayoutEntry

*Struct*

Describes a single binding inside a bind group.

Corresponds to [WebGPU `GPUBindGroupLayoutEntry`](
https://gpuweb.github.io/gpuweb/#dictdef-gpubindgrouplayoutentry).

**Fields:**
- `binding: u32` - Binding index. Must match shader index and be unique inside a `BindGroupLayout`. A binding
- `visibility: ShaderStages` - Which shader stages can see this binding.
- `ty: BindingType` - The type of the binding
- `count: Option<core::num::NonZeroU32>` - If the binding is an array of multiple resources. Corresponds to `binding_array<T>` in the shader.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wgpu_types::binding::BindingType

*Enum*

Type of a binding in a [bind group layout][`BindGroupLayoutEntry`].

For each binding in a layout, a [`BindGroup`] must provide a [`BindingResource`] of the
corresponding type.

Corresponds to WebGPU's mutually exclusive fields within [`GPUBindGroupLayoutEntry`](
https://gpuweb.github.io/gpuweb/#dictdef-gpubindgrouplayoutentry).

[`BindingResource`]: ../wgpu/enum.BindingResource.html
[`BindGroup`]: ../wgpu/struct.BindGroup.html

**Variants:**
- `Buffer{ ty: BufferBindingType, has_dynamic_offset: bool, min_binding_size: Option<crate::BufferSize> }` - A buffer binding.
- `Sampler(SamplerBindingType)` - A sampler that can be used to sample a texture.
- `Texture{ sample_type: crate::TextureSampleType, view_dimension: crate::TextureViewDimension, multisampled: bool }` - A texture binding.
- `StorageTexture{ access: crate::StorageTextureAccess, format: crate::TextureFormat, view_dimension: crate::TextureViewDimension }` - A storage texture.
- `AccelerationStructure{ vertex_return: bool }` - A ray-tracing acceleration structure binding.
- `ExternalTexture` - An external texture binding.

**Methods:**

- `fn has_dynamic_offset(self: &Self) -> bool` - Returns true for buffer bindings with dynamic offset enabled.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wgpu_types::binding::BufferBindingType

*Enum*

Specific type of a buffer binding.

Corresponds to [WebGPU `GPUBufferBindingType`](
https://gpuweb.github.io/gpuweb/#enumdef-gpubufferbindingtype).

**Variants:**
- `Uniform` - A buffer for uniform values.
- `Storage{ read_only: bool }` - A storage buffer.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::binding::SamplerBindingType

*Enum*

Specific type of a sampler binding.

For use in [`BindingType::Sampler`].

Corresponds to [WebGPU `GPUSamplerBindingType`](
https://gpuweb.github.io/gpuweb/#enumdef-gpusamplerbindingtype).

**Variants:**
- `Filtering` - The sampling result is produced based on more than a single color sample from a texture,
- `NonFiltering` - The sampling result is produced based on a single color sample from a texture.
- `Comparison` - Use as a comparison sampler instead of a normal sampler.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::binding::ShaderStages

*Struct*

Describes the shader stages that a binding will be visible from.

These can be combined so something that is visible from both vertex and fragment shaders can be defined as:

`ShaderStages::VERTEX | ShaderStages::FRAGMENT`

Corresponds to [WebGPU `GPUShaderStageFlags`](
https://gpuweb.github.io/gpuweb/#typedefdef-gpushaderstageflags).

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<ShaderStages>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<ShaderStages>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> ShaderStages`
  - `fn all_named() -> ShaderStages`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: ShaderStages) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.



