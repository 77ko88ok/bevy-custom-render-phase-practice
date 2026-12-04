**wgpu_types > ray_tracing**

# Module: ray_tracing

## Contents

**Structs**

- [`AccelerationStructureFlags`](#accelerationstructureflags) - Flags for acceleration structures
- [`AccelerationStructureGeometryFlags`](#accelerationstructuregeometryflags) - Flags for acceleration structure geometries
- [`BlasAABBGeometrySizeDescriptor`](#blasaabbgeometrysizedescriptor) - Descriptor for size-defining attributes of one AABB geometry group in a bottom level acceleration structure.
- [`BlasTriangleGeometrySizeDescriptor`](#blastrianglegeometrysizedescriptor) - Descriptor for all size defining attributes of a single triangle geometry inside a bottom level acceleration structure.
- [`CreateBlasDescriptor`](#createblasdescriptor) - Descriptor for creating a bottom level acceleration structure.
- [`CreateTlasDescriptor`](#createtlasdescriptor) - Descriptor for creating a top level acceleration structure.

**Enums**

- [`AccelerationStructureCopy`](#accelerationstructurecopy) - What a copy between acceleration structures should do
- [`AccelerationStructureType`](#accelerationstructuretype) - What type the data of an acceleration structure is
- [`AccelerationStructureUpdateMode`](#accelerationstructureupdatemode) - Update mode for acceleration structure builds.
- [`BlasGeometrySizeDescriptors`](#blasgeometrysizedescriptors) - Descriptor for all size defining attributes of all geometries inside a bottom level acceleration structure.

**Constants**

- [`AABB_GEOMETRY_MIN_STRIDE`](#aabb_geometry_min_stride) - Minimum stride for AABB geometry (24 bytes: two `vec3<f32>`).
- [`INSTANCE_BUFFER_ALIGNMENT`](#instance_buffer_alignment) - Alignment requirement for instance buffers used in acceleration structure builds (`build_acceleration_structures_unsafe_tlas`)
- [`TRANSFORM_BUFFER_ALIGNMENT`](#transform_buffer_alignment) - Alignment requirement for transform buffers used in acceleration structure builds

---

## wgpu_types::ray_tracing::AABB_GEOMETRY_MIN_STRIDE

*Constant*: `crate::BufferAddress`

Minimum stride for AABB geometry (24 bytes: two `vec3<f32>`).



## wgpu_types::ray_tracing::AccelerationStructureCopy

*Enum*

What a copy between acceleration structures should do

**Variants:**
- `Clone` - Directly duplicate an acceleration structure to another
- `Compact` - Duplicate and compact an acceleration structure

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



## wgpu_types::ray_tracing::AccelerationStructureFlags

*Struct*

Flags for acceleration structures

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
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
- `fn iter(self: &Self) -> $crate::iter::Iter<AccelerationStructureFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<AccelerationStructureFlags>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> AccelerationStructureFlags`
  - `fn all_named() -> AccelerationStructureFlags`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: AccelerationStructureFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## wgpu_types::ray_tracing::AccelerationStructureGeometryFlags

*Struct*

Flags for acceleration structure geometries

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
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
- `fn iter(self: &Self) -> $crate::iter::Iter<AccelerationStructureGeometryFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<AccelerationStructureGeometryFlags>` - Yield a set of contained named flags values.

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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> AccelerationStructureGeometryFlags`
  - `fn all_named() -> AccelerationStructureGeometryFlags`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: AccelerationStructureGeometryFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.



## wgpu_types::ray_tracing::AccelerationStructureType

*Enum*

What type the data of an acceleration structure is

**Variants:**
- `Triangles` - The types of the acceleration structure are triangles
- `AABBs` - The types of the acceleration structure are axis aligned bounding boxes
- `Instances` - The types of the acceleration structure are instances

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



## wgpu_types::ray_tracing::AccelerationStructureUpdateMode

*Enum*

Update mode for acceleration structure builds.

**Variants:**
- `Build` - Always perform a full build.
- `PreferUpdate` - If possible, perform an incremental update.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::ray_tracing::BlasAABBGeometrySizeDescriptor

*Struct*

Descriptor for size-defining attributes of one AABB geometry group in a bottom level acceleration structure.

Each primitive is one axis-aligned bounding box, typically stored as two `vec3<f32>` min/max corners.

**Fields:**
- `primitive_count: u32` - Number of AABB primitives in this geometry.
- `flags: AccelerationStructureGeometryFlags` - Flags for the geometry.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::ray_tracing::BlasGeometrySizeDescriptors

*Enum*

Descriptor for all size defining attributes of all geometries inside a bottom level acceleration structure.

**Variants:**
- `Triangles{ descriptors: alloc::vec::Vec<BlasTriangleGeometrySizeDescriptor> }` - Triangle geometry version.
- `AABBs{ descriptors: alloc::vec::Vec<BlasAABBGeometrySizeDescriptor> }` - AABB geometry version.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::ray_tracing::BlasTriangleGeometrySizeDescriptor

*Struct*

Descriptor for all size defining attributes of a single triangle geometry inside a bottom level acceleration structure.

**Fields:**
- `vertex_format: crate::VertexFormat` - Format of a vertex position, must be [`VertexFormat::Float32x3`]
- `vertex_count: u32` - Number of vertices.
- `index_format: Option<crate::IndexFormat>` - Format of an index. Only needed if an index buffer is used.
- `index_count: Option<u32>` - Number of indices. Only needed if an index buffer is used.
- `flags: AccelerationStructureGeometryFlags` - Flags for the geometry.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::ray_tracing::CreateBlasDescriptor

*Struct*

Descriptor for creating a bottom level acceleration structure.

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Label for the bottom level acceleration structure.
- `flags: AccelerationStructureFlags` - Flags for the bottom level acceleration structure.
- `update_mode: AccelerationStructureUpdateMode` - Update mode for the bottom level acceleration structure.

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> CreateBlasDescriptor<K>` - Takes a closure and maps the label of the blas descriptor into another.

**Traits:** Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::ray_tracing::CreateTlasDescriptor

*Struct*

Descriptor for creating a top level acceleration structure.

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Label for the top level acceleration structure.
- `max_instances: u32` - Number of instances that can be stored in the acceleration structure.
- `flags: AccelerationStructureFlags` - Flags for the bottom level acceleration structure.
- `update_mode: AccelerationStructureUpdateMode` - Update mode for the bottom level acceleration structure.

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> CreateTlasDescriptor<K>` - Takes a closure and maps the label of the blas descriptor into another.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::ray_tracing::INSTANCE_BUFFER_ALIGNMENT

*Constant*: `crate::BufferAddress`

Alignment requirement for instance buffers used in acceleration structure builds (`build_acceleration_structures_unsafe_tlas`)



## wgpu_types::ray_tracing::TRANSFORM_BUFFER_ALIGNMENT

*Constant*: `crate::BufferAddress`

Alignment requirement for transform buffers used in acceleration structure builds



