**wgpu_core > id**

# Module: id

## Contents

**Modules**

- [`markers`](#markers) - Marker types for each resource.

**Structs**

- [`Id`](#id) - An identifier for a wgpu object.
- [`RawId`](#rawid) - The raw underlying representation of an identifier.

**Traits**

- [`Marker`](#marker) - Marker trait used to determine which types uniquely identify a resource.

**Type Aliases**

- [`AdapterId`](#adapterid)
- [`BindGroupId`](#bindgroupid)
- [`BindGroupLayoutId`](#bindgrouplayoutid)
- [`BlasId`](#blasid)
- [`BufferId`](#bufferid)
- [`CommandBufferId`](#commandbufferid)
- [`CommandEncoderId`](#commandencoderid)
- [`ComputePassEncoderId`](#computepassencoderid)
- [`ComputePipelineId`](#computepipelineid)
- [`DeviceId`](#deviceid)
- [`ExternalTextureId`](#externaltextureid)
- [`PipelineCacheId`](#pipelinecacheid)
- [`PipelineLayoutId`](#pipelinelayoutid)
- [`QuerySetId`](#querysetid)
- [`QueueId`](#queueid)
- [`RenderBundleEncoderId`](#renderbundleencoderid)
- [`RenderBundleId`](#renderbundleid)
- [`RenderPassEncoderId`](#renderpassencoderid)
- [`RenderPipelineId`](#renderpipelineid)
- [`SamplerId`](#samplerid)
- [`ShaderModuleId`](#shadermoduleid)
- [`StagingBufferId`](#stagingbufferid)
- [`SurfaceId`](#surfaceid)
- [`TextureId`](#textureid)
- [`TextureViewId`](#textureviewid)
- [`TlasId`](#tlasid)

---

## wgpu_core::id::AdapterId

*Type Alias*: `Id<self::markers::Adapter>`



## wgpu_core::id::BindGroupId

*Type Alias*: `Id<self::markers::BindGroup>`



## wgpu_core::id::BindGroupLayoutId

*Type Alias*: `Id<self::markers::BindGroupLayout>`



## wgpu_core::id::BlasId

*Type Alias*: `Id<self::markers::Blas>`



## wgpu_core::id::BufferId

*Type Alias*: `Id<self::markers::Buffer>`



## wgpu_core::id::CommandBufferId

*Type Alias*: `Id<self::markers::CommandBuffer>`



## wgpu_core::id::CommandEncoderId

*Type Alias*: `Id<self::markers::CommandEncoder>`



## wgpu_core::id::ComputePassEncoderId

*Type Alias*: `Id<self::markers::ComputePassEncoder>`



## wgpu_core::id::ComputePipelineId

*Type Alias*: `Id<self::markers::ComputePipeline>`



## wgpu_core::id::DeviceId

*Type Alias*: `Id<self::markers::Device>`



## wgpu_core::id::ExternalTextureId

*Type Alias*: `Id<self::markers::ExternalTexture>`



## wgpu_core::id::Id

*Struct*

An identifier for a wgpu object.

An `Id<T>` value identifies a value stored in a [`Global`]'s [`Hub`].

[`Global`]: crate::global::Global
[`Hub`]: crate::hub::Hub

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn from_raw(raw: RawId) -> Self` - # Safety
- `fn into_raw(self: Self) -> RawId` - Coerce the identifiers into its raw underlying representation.
- `fn zip(index: u32, epoch: u32) -> Self`
- `fn unzip(self: Self) -> (u32, u32)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Debug**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`



## wgpu_core::id::Marker

*Trait*

Marker trait used to determine which types uniquely identify a resource.

For example, `Device<A>` will have the same type of identifier as
`Device<B>` because `Device<T>` for any `T` defines the same maker type.

**Methods:**

- `TYPE`



## wgpu_core::id::PipelineCacheId

*Type Alias*: `Id<self::markers::PipelineCache>`



## wgpu_core::id::PipelineLayoutId

*Type Alias*: `Id<self::markers::PipelineLayout>`



## wgpu_core::id::QuerySetId

*Type Alias*: `Id<self::markers::QuerySet>`



## wgpu_core::id::QueueId

*Type Alias*: `Id<self::markers::Queue>`



## wgpu_core::id::RawId

*Struct*

The raw underlying representation of an identifier.

**Tuple Struct**: `()`

**Methods:**

- `fn zip(index: u32, epoch: u32) -> RawId` - Zip together an identifier and return its raw underlying representation.
- `fn unzip(self: Self) -> (u32, u32)` - Unzip a raw identifier into its components.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_core::id::RenderBundleEncoderId

*Type Alias*: `Id<self::markers::RenderBundleEncoder>`



## wgpu_core::id::RenderBundleId

*Type Alias*: `Id<self::markers::RenderBundle>`



## wgpu_core::id::RenderPassEncoderId

*Type Alias*: `Id<self::markers::RenderPassEncoder>`



## wgpu_core::id::RenderPipelineId

*Type Alias*: `Id<self::markers::RenderPipeline>`



## wgpu_core::id::SamplerId

*Type Alias*: `Id<self::markers::Sampler>`



## wgpu_core::id::ShaderModuleId

*Type Alias*: `Id<self::markers::ShaderModule>`



## wgpu_core::id::StagingBufferId

*Type Alias*: `Id<self::markers::StagingBuffer>`



## wgpu_core::id::SurfaceId

*Type Alias*: `Id<self::markers::Surface>`



## wgpu_core::id::TextureId

*Type Alias*: `Id<self::markers::Texture>`



## wgpu_core::id::TextureViewId

*Type Alias*: `Id<self::markers::TextureView>`



## wgpu_core::id::TlasId

*Type Alias*: `Id<self::markers::Tlas>`



## Module: markers

Marker types for each resource.



