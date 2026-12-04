**wgpu_core > ray_tracing**

# Module: ray_tracing

## Contents

**Structs**

- [`BlasAabbGeometry`](#blasaabbgeometry)
- [`BlasBuildEntry`](#blasbuildentry)
- [`BlasTriangleGeometry`](#blastrianglegeometry)
- [`BlasTriangleGeometryInfo`](#blastrianglegeometryinfo) - [`BlasTriangleGeometry`], without the resources.
- [`OwnedBlasAabbGeometry`](#ownedblasaabbgeometry)
- [`OwnedBlasBuildEntry`](#ownedblasbuildentry)
- [`OwnedBlasTriangleGeometry`](#ownedblastrianglegeometry) - Like [`BlasTriangleGeometry`], but with owned data.
- [`OwnedTlasInstance`](#ownedtlasinstance)
- [`OwnedTlasPackage`](#ownedtlaspackage)
- [`TlasBuildEntry`](#tlasbuildentry)
- [`TlasInstance`](#tlasinstance)
- [`TlasPackage`](#tlaspackage)

**Enums**

- [`BlasGeometries`](#blasgeometries)
- [`BlasPrepareCompactError`](#blaspreparecompacterror)
- [`BuildAccelerationStructureError`](#buildaccelerationstructureerror) - Error encountered while attempting to do a copy on a command encoder.
- [`CompactBlasError`](#compactblaserror)
- [`CreateBlasError`](#createblaserror)
- [`CreateTlasError`](#createtlaserror)
- [`OwnedBlasGeometries`](#ownedblasgeometries)
- [`ValidateAsActionsError`](#validateasactionserror)

**Type Aliases**

- [`ArcBlasAabbGeometry`](#arcblasaabbgeometry)
- [`ArcBlasBuildEntry`](#arcblasbuildentry)
- [`ArcBlasGeometries`](#arcblasgeometries)
- [`ArcBlasTriangleGeometry`](#arcblastrianglegeometry)
- [`ArcTlasInstance`](#arctlasinstance)
- [`ArcTlasPackage`](#arctlaspackage)
- [`BlasCompactReadyPendingClosure`](#blascompactreadypendingclosure)
- [`TraceBlasAabbGeometry`](#traceblasaabbgeometry)
- [`TraceBlasBuildEntry`](#traceblasbuildentry)
- [`TraceBlasGeometries`](#traceblasgeometries)
- [`TraceBlasTriangleGeometry`](#traceblastrianglegeometry)
- [`TraceTlasInstance`](#tracetlasinstance)
- [`TraceTlasPackage`](#tracetlaspackage)

---

## wgpu_core::ray_tracing::ArcBlasAabbGeometry

*Type Alias*: `OwnedBlasAabbGeometry<crate::ArcReferences>`



## wgpu_core::ray_tracing::ArcBlasBuildEntry

*Type Alias*: `OwnedBlasBuildEntry<crate::ArcReferences>`



## wgpu_core::ray_tracing::ArcBlasGeometries

*Type Alias*: `OwnedBlasGeometries<crate::ArcReferences>`



## wgpu_core::ray_tracing::ArcBlasTriangleGeometry

*Type Alias*: `OwnedBlasTriangleGeometry<crate::ArcReferences>`



## wgpu_core::ray_tracing::ArcTlasInstance

*Type Alias*: `OwnedTlasInstance<crate::ArcReferences>`



## wgpu_core::ray_tracing::ArcTlasPackage

*Type Alias*: `OwnedTlasPackage<crate::ArcReferences>`



## wgpu_core::ray_tracing::BlasAabbGeometry

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `size: &'a wgt::BlasAABBGeometrySizeDescriptor`
- `stride: wgt::BufferAddress`
- `aabb_buffer: crate::BufferId`
- `primitive_offset: u32`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::ray_tracing::BlasBuildEntry

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `blas_id: crate::BlasId`
- `geometries: BlasGeometries<'a>`



## wgpu_core::ray_tracing::BlasCompactReadyPendingClosure

*Type Alias*: `(Option<crate::BlasCompactCallback>, crate::BlasPrepareCompactResult)`



## wgpu_core::ray_tracing::BlasGeometries

*Enum*

**Generic Parameters:**
- 'a

**Variants:**
- `TriangleGeometries(alloc::boxed::Box<dyn Iterator>)`
- `AabbGeometries(alloc::boxed::Box<dyn Iterator>)`



## wgpu_core::ray_tracing::BlasPrepareCompactError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `InvalidResource(crate::InvalidResourceError)`
- `CompactionPreparingAlready`
- `DoubleCompaction`
- `NotBuilt`
- `CompactionUnsupported`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::ray_tracing::BlasTriangleGeometry

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `size: &'a wgt::BlasTriangleGeometrySizeDescriptor`
- `vertex_buffer: crate::BufferId`
- `index_buffer: Option<crate::BufferId>`
- `transform_buffer: Option<crate::BufferId>`
- `first_vertex: u32`
- `vertex_stride: wgt::BufferAddress`
- `first_index: Option<u32>`
- `transform_buffer_offset: Option<wgt::BufferAddress>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::ray_tracing::BlasTriangleGeometryInfo

*Struct*

[`BlasTriangleGeometry`], without the resources.

**Fields:**
- `size: wgt::BlasTriangleGeometrySizeDescriptor`
- `first_vertex: u32`
- `vertex_stride: wgt::BufferAddress`
- `first_index: Option<u32>`
- `transform_buffer_offset: Option<wgt::BufferAddress>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::ray_tracing::BuildAccelerationStructureError

*Enum*

Error encountered while attempting to do a copy on a command encoder.

**Variants:**
- `EncoderState(crate::EncoderStateError)`
- `Device(crate::DeviceError)`
- `InvalidResource(crate::InvalidResourceError)`
- `DestroyedResource(crate::DestroyedResourceError)`
- `MissingBufferUsage(crate::MissingBufferUsageError)`
- `MissingFeatures(crate::MissingFeatures)`
- `InsufficientBufferSize{ buffer_ident: crate::ResourceErrorIdent, offset: wgt::BufferAddress, region_size: wgt::BufferAddress, buffer_size: wgt::BufferAddress }`
- `OffsetLimitedTo4GB{ buffer_ident: crate::ResourceErrorIdent, offset: wgt::BufferAddress, count: wgt::BufferAddress, stride: wgt::BufferAddress }`
- `UnalignedIndexBufferOffset(crate::ResourceErrorIdent)`
- `UnalignedTransformBufferOffset(crate::ResourceErrorIdent)`
- `InvalidIndexCount(crate::ResourceErrorIdent, u32)`
- `MissingAssociatedData(crate::ResourceErrorIdent)`
- `IncompatibleBlasBuildSizes(crate::ResourceErrorIdent)`
- `IncompatibleBlasFlags(crate::ResourceErrorIdent, wgt::AccelerationStructureGeometryFlags, wgt::AccelerationStructureGeometryFlags)`
- `IncompatibleBlasVertexCount(crate::ResourceErrorIdent, u32, u32)`
- `DifferentBlasVertexFormats(crate::ResourceErrorIdent, wgt::VertexFormat, wgt::VertexFormat)`
- `VertexStrideTooSmall(crate::ResourceErrorIdent, u64, u64)`
- `VertexStrideUnaligned(crate::ResourceErrorIdent, u64, u64)`
- `BlasIndexCountProvidedMismatch(crate::ResourceErrorIdent)`
- `IncompatibleBlasIndexCount(crate::ResourceErrorIdent, u32, u32)`
- `DifferentBlasIndexFormats(crate::ResourceErrorIdent, Option<wgt::IndexFormat>, Option<wgt::IndexFormat>)`
- `CompactedBlas(crate::ResourceErrorIdent)`
- `MissingIndexBuffer(crate::ResourceErrorIdent)`
- `TlasInvalidCustomIndex(crate::ResourceErrorIdent)`
- `TlasInstanceCountExceeded(crate::ResourceErrorIdent, u32, u32)`
- `TransformMissing(crate::ResourceErrorIdent)`
- `UseTransformMissing(crate::ResourceErrorIdent)`
- `TlasDependentMissingVertexReturn(crate::ResourceErrorIdent, crate::ResourceErrorIdent)`
- `BlasGeometryKindMismatch(crate::ResourceErrorIdent)`
- `IncompatibleBlasAabbPrimitiveCount(crate::ResourceErrorIdent, u32, u32)`
- `UnalignedAabbPrimitiveOffset(crate::ResourceErrorIdent)`
- `InvalidAabbStride(crate::ResourceErrorIdent, wgt::BufferAddress)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: EncoderStateError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingBufferUsageError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`



## wgpu_core::ray_tracing::CompactBlasError

*Enum*

**Variants:**
- `Encoder(crate::EncoderStateError)`
- `Device(crate::DeviceError)`
- `InvalidResource(crate::InvalidResourceError)`
- `DestroyedResource(crate::DestroyedResourceError)`
- `MissingFeatures(crate::MissingFeatures)`
- `BlasNotReady`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **From**
  - `fn from(source: EncoderStateError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::ray_tracing::CreateBlasError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `MissingFeatures(crate::MissingFeatures)`
- `MissingIndexData`
- `InvalidVertexFormat(wgt::VertexFormat, alloc::vec::Vec<wgt::VertexFormat>)`
- `TooManyGeometries(u32, u32)`
- `TooManyPrimitives(u32, u32)`
- `InvalidAabbStride(wgt::BufferAddress, wgt::BufferAddress)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wgpu_core::ray_tracing::CreateTlasError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `MissingFeatures(crate::MissingFeatures)`
- `DisallowedFlag(wgt::AccelerationStructureFlags)`
- `TooManyInstances(u32, u32)`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::ray_tracing::OwnedBlasAabbGeometry

*Struct*

**Generic Parameters:**
- R

**Fields:**
- `size: wgt::BlasAABBGeometrySizeDescriptor`
- `stride: wgt::BufferAddress`
- `aabb_buffer: <R as >::Buffer`
- `primitive_offset: u32`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::ray_tracing::OwnedBlasBuildEntry

*Struct*

**Generic Parameters:**
- R

**Fields:**
- `blas: <R as >::Blas`
- `geometries: OwnedBlasGeometries<R>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::ray_tracing::OwnedBlasGeometries

*Enum*

**Generic Parameters:**
- R

**Variants:**
- `TriangleGeometries(alloc::vec::Vec<OwnedBlasTriangleGeometry<R>>)`
- `AabbGeometries(alloc::vec::Vec<OwnedBlasAabbGeometry<R>>)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::ray_tracing::OwnedBlasTriangleGeometry

*Struct*

Like [`BlasTriangleGeometry`], but with owned data.

**Generic Parameters:**
- R

**Fields:**
- `size: wgt::BlasTriangleGeometrySizeDescriptor`
- `vertex_buffer: <R as >::Buffer`
- `index_buffer: Option<<R as >::Buffer>`
- `transform_buffer: Option<<R as >::Buffer>`
- `first_vertex: u32`
- `vertex_stride: wgt::BufferAddress`
- `first_index: Option<u32>`
- `transform_buffer_offset: Option<wgt::BufferAddress>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::ray_tracing::OwnedTlasInstance

*Struct*

**Generic Parameters:**
- R

**Fields:**
- `blas: <R as >::Blas`
- `transform: [f32; 12]`
- `custom_data: u32`
- `mask: u8`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::ray_tracing::OwnedTlasPackage

*Struct*

**Generic Parameters:**
- R

**Fields:**
- `tlas: <R as >::Tlas`
- `instances: alloc::vec::Vec<Option<OwnedTlasInstance<R>>>`
- `lowest_unmodified: u32`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::ray_tracing::TlasBuildEntry

*Struct*

**Fields:**
- `tlas_id: crate::TlasId`
- `instance_buffer_id: crate::BufferId`
- `instance_count: u32`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::ray_tracing::TlasInstance

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `blas_id: crate::BlasId`
- `transform: &'a [f32; 12]`
- `custom_data: u32`
- `mask: u8`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::ray_tracing::TlasPackage

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `tlas_id: crate::TlasId`
- `instances: alloc::boxed::Box<dyn Iterator>`
- `lowest_unmodified: u32`



## wgpu_core::ray_tracing::TraceBlasAabbGeometry

*Type Alias*: `OwnedBlasAabbGeometry<crate::IdReferences>`



## wgpu_core::ray_tracing::TraceBlasBuildEntry

*Type Alias*: `OwnedBlasBuildEntry<crate::IdReferences>`



## wgpu_core::ray_tracing::TraceBlasGeometries

*Type Alias*: `OwnedBlasGeometries<crate::IdReferences>`



## wgpu_core::ray_tracing::TraceBlasTriangleGeometry

*Type Alias*: `OwnedBlasTriangleGeometry<crate::IdReferences>`



## wgpu_core::ray_tracing::TraceTlasInstance

*Type Alias*: `OwnedTlasInstance<crate::IdReferences>`



## wgpu_core::ray_tracing::TraceTlasPackage

*Type Alias*: `OwnedTlasPackage<crate::IdReferences>`



## wgpu_core::ray_tracing::ValidateAsActionsError

*Enum*

**Variants:**
- `DestroyedResource(crate::DestroyedResourceError)`
- `UsedUnbuiltTlas(crate::ResourceErrorIdent)`
- `UsedUnbuiltBlas(crate::ResourceErrorIdent, crate::ResourceErrorIdent)`
- `BlasNewerThenTlas(crate::ResourceErrorIdent, crate::ResourceErrorIdent)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



