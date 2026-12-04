**wgpu > api > blas**

# Module: api::blas

## Contents

**Structs**

- [`Blas`](#blas) - Bottom Level Acceleration Structure (BLAS).
- [`BlasAabbGeometry`](#blasaabbgeometry) - Definition for an axis-aligned bounding box geometry group for a bottom level acceleration structure.
- [`BlasAsyncError`](#blasasyncerror) - Error occurred when trying to asynchronously prepare a blas for compaction.
- [`BlasBuildEntry`](#blasbuildentry) - Builds the given sets of geometry into the given [Blas].
- [`BlasTriangleGeometry`](#blastrianglegeometry) - Definition for a triangle geometry for a Bottom Level Acceleration Structure (BLAS).
- [`ContextBlasAabbGeometry`](#contextblasaabbgeometry) - Context version of [BlasAabbGeometry].
- [`ContextBlasBuildEntry`](#contextblasbuildentry) - Context version see [BlasBuildEntry].
- [`ContextBlasTriangleGeometry`](#contextblastrianglegeometry) - Context version of [BlasTriangleGeometry].
- [`TlasInstance`](#tlasinstance) - Safe instance for a [Tlas].

**Enums**

- [`BlasGeometries`](#blasgeometries) - Contains the sets of geometry that go into a [Blas].
- [`ContextBlasGeometries`](#contextblasgeometries) - Context version of [BlasGeometries].

**Type Aliases**

- [`AccelerationStructureFlags`](#accelerationstructureflags) - Flags for an acceleration structure.
- [`AccelerationStructureGeometryFlags`](#accelerationstructuregeometryflags) - Flags for a geometry inside a bottom level acceleration structure.
- [`AccelerationStructureUpdateMode`](#accelerationstructureupdatemode) - Update mode for acceleration structure builds.
- [`BlasAABBGeometrySizeDescriptor`](#blasaabbgeometrysizedescriptor) - Descriptor for the size defining attributes of an AABB geometry group in a bottom level acceleration structure.
- [`BlasGeometrySizeDescriptors`](#blasgeometrysizedescriptors) - Descriptor for the size defining attributes, for a bottom level acceleration structure.
- [`BlasTriangleGeometrySizeDescriptor`](#blastrianglegeometrysizedescriptor) - Descriptor for the size defining attributes of a triangle geometry, for a bottom level acceleration structure.
- [`CreateBlasDescriptor`](#createblasdescriptor) - Descriptor to create bottom level acceleration structures.

---

## wgpu::api::blas::AccelerationStructureFlags

*Type Alias*: `wgt::AccelerationStructureFlags`

Flags for an acceleration structure.



## wgpu::api::blas::AccelerationStructureGeometryFlags

*Type Alias*: `wgt::AccelerationStructureGeometryFlags`

Flags for a geometry inside a bottom level acceleration structure.



## wgpu::api::blas::AccelerationStructureUpdateMode

*Type Alias*: `wgt::AccelerationStructureUpdateMode`

Update mode for acceleration structure builds.



## wgpu::api::blas::Blas

*Struct*

Bottom Level Acceleration Structure (BLAS).

A BLAS is a device-specific raytracing acceleration structure that contains geometry data.

These BLASes are combined with transform in a [TlasInstance] to create a [Tlas].

[Tlas]: crate::Tlas

**Methods:**

- `fn prepare_compaction_async<impl FnOnce(Result<(), BlasAsyncError>) + WasmNotSend + 'static>(self: &Self, callback: impl Trait)` - Asynchronously prepares this BLAS for compaction. The callback is called once all builds
- `fn ready_for_compaction(self: &Self) -> bool` - Checks whether this BLAS is ready for compaction. The returned value is `true` if
- `fn handle(self: &Self) -> Option<u64>` - Raw handle to the acceleration structure, used inside raw instance buffers.
- `fn as_hal<A>(self: & mut Self) -> Option<impl Trait>` - Get the [`wgpu_hal`] acceleration structure from this `Blas`.

**Traits:** Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu::api::blas::BlasAABBGeometrySizeDescriptor

*Type Alias*: `wgt::BlasAABBGeometrySizeDescriptor`

Descriptor for the size defining attributes of an AABB geometry group in a bottom level acceleration structure.



## wgpu::api::blas::BlasAabbGeometry

*Struct*

Definition for an axis-aligned bounding box geometry group for a bottom level acceleration structure.

Buffer data must contain `size.primitive_count` primitives at `primitive_offset`, each `size.stride` bytes,
with `stride` at least [`AABB_GEOMETRY_MIN_STRIDE`] and a multiple of 8.

**Generic Parameters:**
- 'a

**Fields:**
- `size: &'a BlasAABBGeometrySizeDescriptor` - Sub descriptor for the size defining attributes of this geometry.
- `stride: wgt::BufferAddress` - Stride in bytes between consecutive AABB primitives in the buffer (at least
- `aabb_buffer: &'a crate::Buffer` - Buffer containing packed AABB primitives (layout determined by `size.stride`).
- `primitive_offset: u32` - Byte offset to the first AABB primitive (must be a multiple of 8).

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::blas::BlasAsyncError

*Struct*

Error occurred when trying to asynchronously prepare a blas for compaction.

**Unit Struct**

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::blas::BlasBuildEntry

*Struct*

Builds the given sets of geometry into the given [Blas].

**Generic Parameters:**
- 'a

**Fields:**
- `blas: &'a Blas` - Reference to the acceleration structure.
- `geometry: BlasGeometries<'a>` - Geometries.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::blas::BlasGeometries

*Enum*

Contains the sets of geometry that go into a [Blas].

**Generic Parameters:**
- 'a

**Variants:**
- `TriangleGeometries(alloc::vec::Vec<BlasTriangleGeometry<'a>>)` - Triangle geometry variant.
- `AabbGeometries(alloc::vec::Vec<BlasAabbGeometry<'a>>)` - Procedural AABB geometry variant.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::blas::BlasGeometrySizeDescriptors

*Type Alias*: `wgt::BlasGeometrySizeDescriptors`

Descriptor for the size defining attributes, for a bottom level acceleration structure.



## wgpu::api::blas::BlasTriangleGeometry

*Struct*

Definition for a triangle geometry for a Bottom Level Acceleration Structure (BLAS).

The size must match the rest of the structures fields, otherwise the build will fail.
(e.g. if index count is present in the size, the index buffer must be present as well.)

**Generic Parameters:**
- 'a

**Fields:**
- `size: &'a BlasTriangleGeometrySizeDescriptor` - Sub descriptor for the size defining attributes of a triangle geometry.
- `vertex_buffer: &'a crate::Buffer` - Vertex buffer.
- `first_vertex: u32` - Offset into the vertex buffer as a factor of the vertex stride.
- `vertex_stride: wgt::BufferAddress` - Vertex stride, must be greater than [`wgpu_types::VertexFormat::min_acceleration_structure_vertex_stride`]
- `index_buffer: Option<&'a crate::Buffer>` - Index buffer (optional).
- `first_index: Option<u32>` - Number of indexes to skip in the index buffer (optional, required if index buffer is present).
- `transform_buffer: Option<&'a crate::Buffer>` - Transform buffer containing 3x4 (rows x columns, row major) affine transform matrices `[f32; 12]` (optional).
- `transform_buffer_offset: Option<wgt::BufferAddress>` - Transform buffer offset in bytes (optional, required if transform buffer is present).

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::blas::BlasTriangleGeometrySizeDescriptor

*Type Alias*: `wgt::BlasTriangleGeometrySizeDescriptor`

Descriptor for the size defining attributes of a triangle geometry, for a bottom level acceleration structure.



## wgpu::api::blas::ContextBlasAabbGeometry

*Struct*

Context version of [BlasAabbGeometry].

**Generic Parameters:**
- 'a



## wgpu::api::blas::ContextBlasBuildEntry

*Struct*

Context version see [BlasBuildEntry].

**Generic Parameters:**
- 'a



## wgpu::api::blas::ContextBlasGeometries

*Enum*

Context version of [BlasGeometries].

**Generic Parameters:**
- 'a

**Variants:**
- `TriangleGeometries(alloc::boxed::Box<dyn Iterator>)` - Triangle geometries.
- `AabbGeometries(alloc::boxed::Box<dyn Iterator>)` - AABB geometries.



## wgpu::api::blas::ContextBlasTriangleGeometry

*Struct*

Context version of [BlasTriangleGeometry].

**Generic Parameters:**
- 'a



## wgpu::api::blas::CreateBlasDescriptor

*Type Alias*: `wgt::CreateBlasDescriptor<crate::Label<'a>>`

Descriptor to create bottom level acceleration structures.



## wgpu::api::blas::TlasInstance

*Struct*

Safe instance for a [Tlas].

A TlasInstance may be made invalid, if a TlasInstance is invalid, any attempt to build a [Tlas] containing an
invalid TlasInstance will generate a validation error

Each one contains:
- A reference to a BLAS, this ***must*** be interacted with using [TlasInstance::new] or [TlasInstance::set_blas], a
  TlasInstance that references a BLAS keeps that BLAS from being dropped
- A user accessible transformation matrix
- A user accessible mask
- A user accessible custom index

[Tlas]: crate::Tlas

**Fields:**
- `transform: [f32; 12]` - Affine transform matrix 3x4 (rows x columns, row major order).
- `custom_data: u32` - Custom index for the instance used inside the shader.
- `mask: u8` - Mask for the instance used inside the shader to filter instances.

**Methods:**

- `fn new(blas: &Blas, transform: [f32; 12], custom_data: u32, mask: u8) -> Self` - Construct TlasInstance.
- `fn set_blas(self: & mut Self, blas: &Blas)` - Set the bottom level acceleration structure.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



