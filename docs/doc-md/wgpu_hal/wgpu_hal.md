**wgpu_hal**

# Module: wgpu_hal

## Contents

**Modules**

- [`api`](#api)
- [`auxil`](#auxil)
- [`dx12`](#dx12) -  DirectX12 API internals.
- [`noop`](#noop) - A dummy API implementation.
- [`vulkan`](#vulkan) -  Vulkan API internals.

**Structs**

- [`AccelerationStructureAABBs`](#accelerationstructureaabbs) - * `offset` - offset in bytes
- [`AccelerationStructureBarrier`](#accelerationstructurebarrier)
- [`AccelerationStructureBuildSizes`](#accelerationstructurebuildsizes) - Information of the required size for a corresponding entries struct (+ flags)
- [`AccelerationStructureCopy`](#accelerationstructurecopy)
- [`AccelerationStructureDescriptor`](#accelerationstructuredescriptor)
- [`AccelerationStructureInstances`](#accelerationstructureinstances) - * `offset` - offset in bytes
- [`AccelerationStructureTriangleIndices`](#accelerationstructuretriangleindices) - * `offset` - offset in bytes
- [`AccelerationStructureTriangleTransform`](#accelerationstructuretriangletransform) - * `offset` - offset in bytes
- [`AccelerationStructureTriangles`](#accelerationstructuretriangles) - * `first_vertex` - offset in the vertex buffer (as number of vertices)
- [`AccelerationStructureUses`](#accelerationstructureuses)
- [`AcquiredSurfaceTexture`](#acquiredsurfacetexture)
- [`Alignments`](#alignments)
- [`Attachment`](#attachment)
- [`AttachmentOps`](#attachmentops) - Attachment load and store operations.
- [`BindGroupDescriptor`](#bindgroupdescriptor) -  BindGroup descriptor.
- [`BindGroupEntry`](#bindgroupentry) - cbindgen:ignore
- [`BindGroupLayoutDescriptor`](#bindgrouplayoutdescriptor) - BindGroupLayout descriptor.
- [`BindGroupLayoutFlags`](#bindgrouplayoutflags) - Pipeline layout creation flags.
- [`BufferBarrier`](#bufferbarrier)
- [`BufferBinding`](#bufferbinding) - A region of a buffer made visible to shaders via a [`BindGroup`].
- [`BufferCopy`](#buffercopy)
- [`BufferDescriptor`](#bufferdescriptor)
- [`BufferMapping`](#buffermapping)
- [`BufferTextureCopy`](#buffertexturecopy)
- [`BuildAccelerationStructureDescriptor`](#buildaccelerationstructuredescriptor) - Updates use source_acceleration_structure if present, else the update will be performed in place.
- [`Capabilities`](#capabilities)
- [`ColorAttachment`](#colorattachment)
- [`CommandEncoderDescriptor`](#commandencoderdescriptor)
- [`ComputePassDescriptor`](#computepassdescriptor)
- [`ComputePipelineDescriptor`](#computepipelinedescriptor) - Describes a compute pipeline.
- [`CopyExtent`](#copyextent)
- [`DebugSource`](#debugsource)
- [`DepthStencilAttachment`](#depthstencilattachment)
- [`DropGuard`](#dropguard)
- [`ExposedAdapter`](#exposedadapter) - An adapter with all the information needed to reason about its capabilities.
- [`ExternalTextureBinding`](#externaltexturebinding)
- [`FormatAspects`](#formataspects) - Texture format capability flags.
- [`GetAccelerationStructureBuildSizesDescriptor`](#getaccelerationstructurebuildsizesdescriptor) - - All buffers, buffer addresses and offsets will be ignored.
- [`InstanceDescriptor`](#instancedescriptor)
- [`InstanceError`](#instanceerror) - Error occurring while trying to create an instance, or create a surface from an instance;
- [`MemoryFlags`](#memoryflags)
- [`NagaShader`](#nagashader) - Naga shader module.
- [`OpenDevice`](#opendevice) - An open connection to a device and a queue.
- [`PassTimestampWrites`](#passtimestampwrites)
- [`PipelineCacheDescriptor`](#pipelinecachedescriptor)
- [`PipelineGroupData`](#pipelinegroupdata)
- [`PipelineLayoutDescriptor`](#pipelinelayoutdescriptor)
- [`PipelineLayoutFlags`](#pipelinelayoutflags) - Pipeline layout creation flags.
- [`ProgrammableStage`](#programmablestage) - Describes a programmable pipeline stage.
- [`RayObjectIntersectionState`](#rayobjectintersectionstate)
- [`RayTracingPassDescriptor`](#raytracingpassdescriptor)
- [`RayTracingPipelineDescriptor`](#raytracingpipelinedescriptor) - Describes a ray tracing pipeline.
- [`Rect`](#rect)
- [`RenderPassDescriptor`](#renderpassdescriptor)
- [`RenderPipelineDescriptor`](#renderpipelinedescriptor) - Describes a render (graphics) pipeline.
- [`SamplerDescriptor`](#samplerdescriptor)
- [`ShaderModuleDescriptor`](#shadermoduledescriptor)
- [`StateTransition`](#statetransition)
- [`SurfaceCapabilities`](#surfacecapabilities) - Describes information about what a `Surface`'s presentation capabilities are.
- [`SurfaceConfiguration`](#surfaceconfiguration)
- [`Telemetry`](#telemetry) - Pluggable telemetry, mainly to be used by Firefox.
- [`TextureBarrier`](#texturebarrier)
- [`TextureBinding`](#texturebinding)
- [`TextureCopy`](#texturecopy)
- [`TextureCopyBase`](#texturecopybase)
- [`TextureDescriptor`](#texturedescriptor)
- [`TextureFormatCapabilities`](#textureformatcapabilities) - Texture format capability flags.
- [`TextureViewDescriptor`](#textureviewdescriptor) -  TextureView descriptor.
- [`TlasInstance`](#tlasinstance)
- [`VertexBufferLayout`](#vertexbufferlayout) - Describes how the vertex buffer is interpreted.

**Enums**

- [`AccelerationStructureBuildMode`](#accelerationstructurebuildmode)
- [`AccelerationStructureEntries`](#accelerationstructureentries) - Entries for a single descriptor
- [`AccelerationStructureFormat`](#accelerationstructureformat)
- [`D3D12ExposeAdapterResult`](#d3d12exposeadapterresult)
- [`DeviceError`](#deviceerror)
- [`PipelineCacheError`](#pipelinecacheerror)
- [`PipelineError`](#pipelineerror)
- [`ShaderError`](#shadererror)
- [`ShaderInput`](#shaderinput) - Shader input.
- [`SurfaceError`](#surfaceerror)
- [`VertexProcessor`](#vertexprocessor)

**Traits**

- [`Adapter`](#adapter)
- [`Api`](#api) - All the types and methods that make up a implementation on top of a backend.
- [`CommandEncoder`](#commandencoder) - Encoder and allocation pool for `CommandBuffer`s.
- [`Device`](#device) - A connection to a GPU and a pool of resources to use with it.
- [`Instance`](#instance)
- [`Queue`](#queue)
- [`ShouldBeNonZeroExt`](#shouldbenonzeroext) - Temporary convenience trait to let us call `.get()` on `u64`s in code that
- [`Surface`](#surface)

**Constants**

- [`MAX_ANISOTROPY`](#max_anisotropy)
- [`MAX_BIND_GROUPS`](#max_bind_groups)
- [`MAX_COLOR_ATTACHMENTS`](#max_color_attachments)
- [`MAX_CONCURRENT_SHADER_STAGES`](#max_concurrent_shader_stages)
- [`MAX_MIP_LEVELS`](#max_mip_levels)
- [`MAX_VERTEX_BUFFERS`](#max_vertex_buffers)
- [`QUERY_SIZE`](#query_size) - Size of a single occlusion/timestamp query, when copied into a buffer, in bytes.

**Type Aliases**

- [`AtomicFenceValue`](#atomicfencevalue)
- [`DropCallback`](#dropcallback) - A callback to signal that wgpu is no longer using a resource.
- [`FenceValue`](#fencevalue)
- [`Label`](#label)
- [`MemoryRange`](#memoryrange)

---

## wgpu_hal::AccelerationStructureAABBs

*Struct*

* `offset` - offset in bytes

**Generic Parameters:**
- 'a
- B

**Fields:**
- `buffer: Option<&'a B>`
- `offset: u32`
- `count: u32`
- `stride: wgt::BufferAddress`
- `flags: AccelerationStructureGeometryFlags`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::AccelerationStructureBarrier

*Struct*

**Fields:**
- `usage: StateTransition<AccelerationStructureUses>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::AccelerationStructureBuildMode

*Enum*

**Variants:**
- `Build`
- `Update`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::AccelerationStructureBuildSizes

*Struct*

Information of the required size for a corresponding entries struct (+ flags)

**Fields:**
- `acceleration_structure_size: wgt::BufferAddress`
- `update_scratch_size: wgt::BufferAddress`
- `build_scratch_size: wgt::BufferAddress`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## wgpu_hal::AccelerationStructureCopy

*Struct*

**Fields:**
- `copy_flags: wgt::AccelerationStructureCopy`
- `type_flags: wgt::AccelerationStructureType`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::AccelerationStructureDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>`
- `size: wgt::BufferAddress`
- `format: AccelerationStructureFormat`
- `allow_compaction: bool`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::AccelerationStructureEntries

*Enum*

Entries for a single descriptor
* `Instances` - Multiple instances for a top level acceleration structure
* `Triangles` - Multiple triangle meshes for a bottom level acceleration structure
* `AABBs` - List of list of axis aligned bounding boxes for a bottom level acceleration structure

**Generic Parameters:**
- 'a
- B

**Variants:**
- `Instances(AccelerationStructureInstances<'a, B>)`
- `Triangles(alloc::vec::Vec<AccelerationStructureTriangles<'a, B>>)`
- `AABBs(alloc::vec::Vec<AccelerationStructureAABBs<'a, B>>)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::AccelerationStructureFormat

*Enum*

**Variants:**
- `TopLevel`
- `BottomLevel`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_hal::AccelerationStructureInstances

*Struct*

* `offset` - offset in bytes

**Generic Parameters:**
- 'a
- B

**Fields:**
- `buffer: Option<&'a B>`
- `offset: u32`
- `count: u32`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::AccelerationStructureTriangleIndices

*Struct*

* `offset` - offset in bytes

**Generic Parameters:**
- 'a
- B

**Fields:**
- `format: wgt::IndexFormat`
- `buffer: Option<&'a B>`
- `offset: u32`
- `count: u32`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::AccelerationStructureTriangleTransform

*Struct*

* `offset` - offset in bytes

**Generic Parameters:**
- 'a
- B

**Fields:**
- `buffer: &'a B`
- `offset: u32`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::AccelerationStructureTriangles

*Struct*

* `first_vertex` - offset in the vertex buffer (as number of vertices)
* `indices` - optional index buffer with attributes
* `transform` - optional transform

**Generic Parameters:**
- 'a
- B

**Fields:**
- `vertex_buffer: Option<&'a B>`
- `vertex_format: wgt::VertexFormat`
- `first_vertex: u32`
- `vertex_count: u32`
- `vertex_stride: wgt::BufferAddress`
- `indices: Option<AccelerationStructureTriangleIndices<'a, B>>`
- `transform: Option<AccelerationStructureTriangleTransform<'a, B>>`
- `flags: AccelerationStructureGeometryFlags`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::AccelerationStructureUses

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> $crate::iter::Iter<AccelerationStructureUses>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<AccelerationStructureUses>` - Yield a set of contained named flags values.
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

**Traits:** Eq, PublicFlags, Copy

**Trait Implementations:**

- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> AccelerationStructureUses`
  - `fn all_named() -> AccelerationStructureUses`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: AccelerationStructureUses) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.



## wgpu_hal::AcquiredSurfaceTexture

*Struct*

**Generic Parameters:**
- A

**Fields:**
- `texture: <A as >::SurfaceTexture`
- `suboptimal: bool` - The presentation configuration no longer matches

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::Adapter

*Trait*

**Methods:**

- `A`
- `open`
- `texture_format_capabilities`: Return the set of supported capabilities for a texture format.
- `surface_capabilities`: Returns the capabilities of working with a specified surface.
- `surface_display_hdr_info`: Returns the HDR / luminance characteristics of the display backing
- `get_presentation_timestamp`: Creates a [`PresentationTimestamp`] using the adapter's WSI.
- `get_ordered_buffer_usages`: The combination of all usages that the are guaranteed to be be ordered by the hardware.
- `get_ordered_texture_usages`: The combination of all usages that the are guaranteed to be be ordered by the hardware.



## wgpu_hal::Alignments

*Struct*

**Fields:**
- `buffer_copy_offset: wgt::BufferSize` - The alignment of the start of the buffer used as a GPU copy source.
- `buffer_copy_pitch: wgt::BufferSize` - The alignment of the row pitch of the texture data stored in a buffer that is
- `uniform_bounds_check_alignment: wgt::BufferSize` - The finest alignment of bound range checking for uniform buffers.
- `raw_tlas_instance_size: u32` - The size of the raw TLAS instance
- `ray_tracing_scratch_buffer_alignment: u32` - What the scratch buffer for building an acceleration structure must be aligned to
- `ray_tracing_pipeline_group_data_size: u32` - How large a single piece of group data is. That is, how large the vector returned
- `ray_tracing_pipeline_group_data_alignment: u32` - If ray tracing pipelines are implemented, this must be a power of two (and non zero).
- `ray_tracing_pipeline_data_offset_alignment: u32` - If ray tracing pipelines are implemented, this must be a power of two (and non zero).

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::Api

*Trait*

All the types and methods that make up a implementation on top of a backend.

Only the types that have non-dyn trait bounds have methods on them. Most methods
are either on [`CommandEncoder`] or [`Device`].

The api can either be used through generics (through use of this trait and associated
types) or dynamically through using the `Dyn*` traits.

**Methods:**

- `VARIANT`
- `Instance`
- `Surface`
- `Adapter`
- `Device`
- `Queue`
- `CommandEncoder`
- `CommandBuffer`: This API's command buffer type.
- `Buffer`
- `Texture`
- `SurfaceTexture`
- `TextureView`
- `Sampler`
- `QuerySet`
- `Fence`: A value you can block on to wait for something to finish.
- `BindGroupLayout`
- `BindGroup`
- `PipelineLayout`
- `ShaderModule`
- `RenderPipeline`
- `ComputePipeline`
- `RayTracingPipeline`
- `PipelineCache`
- `AccelerationStructure`



## wgpu_hal::AtomicFenceValue

*Type Alias*: `core::sync::atomic::AtomicU64`



## wgpu_hal::Attachment

*Struct*

**Generic Parameters:**
- 'a
- T

**Fields:**
- `view: &'a T`
- `usage: wgt::TextureUses` - Contains either a single mutating usage as a target,

**Methods:**

- `fn expect_downcast<B>(self: &Self) -> Attachment<'a, B>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::AttachmentOps

*Struct*

Attachment load and store operations.

There must be at least one flag from the LOAD group and one from the STORE group set.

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
- `fn iter(self: &Self) -> $crate::iter::Iter<AttachmentOps>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<AttachmentOps>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> AttachmentOps`
  - `fn all_named() -> AttachmentOps`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: AttachmentOps) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::BindGroupDescriptor

*Struct*

 BindGroup descriptor.

 Valid usage:
. - `entries` has to be sorted by ascending `BindGroupEntry::binding`
. - `entries` has to have the same set of `BindGroupEntry::binding` as `layout`
. - each entry has to be compatible with the `layout`
. - each entry's `BindGroupEntry::resource_index` is within range
    of the corresponding resource array, selected by the relevant
    `BindGroupLayoutEntry`.

**Generic Parameters:**
- 'a
- Bgl
- B
- S
- T
- A

**Fields:**
- `label: Label<'a>`
- `layout: &'a Bgl`
- `buffers: &'a [BufferBinding<'a, B>]`
- `samplers: &'a [&'a S]`
- `textures: &'a [TextureBinding<'a, T>]`
- `entries: &'a [BindGroupEntry]`
- `acceleration_structures: &'a [&'a A]`
- `external_textures: &'a [ExternalTextureBinding<'a, B, T>]`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::BindGroupEntry

*Struct*

cbindgen:ignore

**Fields:**
- `binding: u32`
- `resource_index: u32`
- `count: u32`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::BindGroupLayoutDescriptor

*Struct*

BindGroupLayout descriptor.

Valid usage:
- `entries` are sorted by ascending `wgt::BindGroupLayoutEntry::binding`

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>`
- `flags: BindGroupLayoutFlags`
- `entries: &'a [wgt::BindGroupLayoutEntry]`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::BindGroupLayoutFlags

*Struct*

Pipeline layout creation flags.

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
- `fn iter(self: &Self) -> $crate::iter::Iter<BindGroupLayoutFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<BindGroupLayoutFlags>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> BindGroupLayoutFlags`
  - `fn all_named() -> BindGroupLayoutFlags`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: BindGroupLayoutFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.



## wgpu_hal::BufferBarrier

*Struct*

**Generic Parameters:**
- 'a
- B

**Fields:**
- `buffer: &'a B`
- `usage: StateTransition<wgt::BufferUses>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::BufferBinding

*Struct*

A region of a buffer made visible to shaders via a [`BindGroup`].

[`BindGroup`]: Api::BindGroup

## Construction

The recommended way to construct a `BufferBinding` is using the `binding`
method on a wgpu-core `Buffer`, which will validate the binding size
against the buffer size. A `new_unchecked` constructor is also provided for
cases where direct construction is necessary.

## Accessible region

`wgpu_hal` guarantees that shaders compiled with
[`ShaderModuleDescriptor::runtime_checks`] set to `true` cannot read or
write data via this binding outside the *accessible region* of a buffer:

- The accessible region starts at [`offset`].

- For [`Storage`] bindings, the size of the accessible region is [`size`],
  which must be a multiple of 4.

- For [`Uniform`] bindings, the size of the accessible region is [`size`]
  rounded up to the next multiple of
  [`Alignments::uniform_bounds_check_alignment`].

Note that this guarantee is stricter than WGSL's requirements for
[out-of-bounds accesses][woob], as WGSL allows them to return values from
elsewhere in the buffer. But this guarantee is necessary anyway, to permit
`wgpu-core` to avoid clearing uninitialized regions of buffers that will
never be read by the application before they are overwritten. This
optimization consults bind group buffer binding regions to determine which
parts of which buffers shaders might observe. This optimization is only
sound if shader access is bounds-checked.

## Zero-length bindings

Some back ends cannot tolerate zero-length regions; for example, see
[VUID-VkDescriptorBufferInfo-offset-00340][340] and
[VUID-VkDescriptorBufferInfo-range-00341][341], or the
documentation for GLES's [glBindBufferRange][bbr]. This documentation
previously stated that a `BufferBinding` must have `offset` strictly less
than the size of the buffer, but this restriction was not honored elsewhere
in the code, so has been removed. However, it remains the case that
some backends do not support zero-length bindings, so additional
logic is needed somewhere to handle this properly. See
[#3170](https://github.com/gfx-rs/wgpu/issues/3170).

[`offset`]: BufferBinding::offset
[`size`]: BufferBinding::size
[`Storage`]: wgt::BufferBindingType::Storage
[`Uniform`]: wgt::BufferBindingType::Uniform
[340]: https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#VUID-VkDescriptorBufferInfo-offset-00340
[341]: https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#VUID-VkDescriptorBufferInfo-range-00341
[bbr]: https://registry.khronos.org/OpenGL-Refpages/es3.0/html/glBindBufferRange.xhtml
[woob]: https://gpuweb.github.io/gpuweb/wgsl/#out-of-bounds-access-sec

**Generic Parameters:**
- 'a
- B

**Fields:**
- `offset: wgt::BufferAddress` - The offset at which the bound region starts.
- `size: Option<wgt::BufferSize>` - The size of the region bound, in bytes.

**Methods:**

- `fn expect_downcast<B>(self: Self) -> BufferBinding<'a, B>`
- `fn new_unchecked<S>(buffer: &'a B, offset: wgt::BufferAddress, size: S) -> Self` - Construct a `BufferBinding` with the given contents.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::BufferCopy

*Struct*

**Fields:**
- `src_offset: wgt::BufferAddress`
- `dst_offset: wgt::BufferAddress`
- `size: wgt::BufferSize`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::BufferDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>`
- `size: wgt::BufferAddress`
- `usage: wgt::BufferUses`
- `memory_flags: MemoryFlags`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::BufferMapping

*Struct*

**Fields:**
- `ptr: core::ptr::NonNull<u8>`
- `is_coherent: bool`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::BufferTextureCopy

*Struct*

**Fields:**
- `buffer_layout: wgt::TexelCopyBufferLayout`
- `texture_base: TextureCopyBase`
- `size: CopyExtent`

**Methods:**

- `fn clamp_size_to_virtual(self: & mut Self, full_size: &crate::CopyExtent)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::BuildAccelerationStructureDescriptor

*Struct*

Updates use source_acceleration_structure if present, else the update will be performed in place.
For updates, only the data is allowed to change (not the meta data or sizes).

**Generic Parameters:**
- 'a
- B
- A

**Fields:**
- `entries: &'a AccelerationStructureEntries<'a, B>`
- `mode: AccelerationStructureBuildMode`
- `flags: AccelerationStructureBuildFlags`
- `source_acceleration_structure: Option<&'a A>`
- `destination_acceleration_structure: &'a A`
- `scratch_buffer: &'a B`
- `scratch_buffer_offset: wgt::BufferAddress`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::Capabilities

*Struct*

**Fields:**
- `limits: wgt::Limits`
- `alignments: Alignments`
- `downlevel: wgt::DownlevelCapabilities`
- `cooperative_matrix_properties: alloc::vec::Vec<wgt::CooperativeMatrixProperties>` - Supported cooperative matrix configurations.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::ColorAttachment

*Struct*

**Generic Parameters:**
- 'a
- T

**Fields:**
- `target: Attachment<'a, T>`
- `depth_slice: Option<u32>`
- `resolve_target: Option<Attachment<'a, T>>`
- `ops: AttachmentOps`
- `clear_value: wgt::Color`

**Methods:**

- `fn expect_downcast<B>(self: &Self) -> ColorAttachment<'a, B>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::CommandEncoder

*Trait*

Encoder and allocation pool for `CommandBuffer`s.

A `CommandEncoder` not only constructs `CommandBuffer`s but also
acts as the allocation pool that owns the buffers' underlying
storage. Thus, `CommandBuffer`s must not outlive the
`CommandEncoder` that created them.

The life cycle of a `CommandBuffer` is as follows:

- Call [`Device::create_command_encoder`] to create a new
  `CommandEncoder`, in the "closed" state.

- Call `begin_encoding` on a closed `CommandEncoder` to begin
  recording commands. This puts the `CommandEncoder` in the
  "recording" state.

- Call methods like `copy_buffer_to_buffer`, `begin_render_pass`,
  etc. on a "recording" `CommandEncoder` to add commands to the
  list. (If an error occurs, you must call `discard_encoding`; see
  below.)

- Call `end_encoding` on a recording `CommandEncoder` to close the
  encoder and construct a fresh `CommandBuffer` consisting of the
  list of commands recorded up to that point.

- Call `discard_encoding` on a recording `CommandEncoder` to drop
  the commands recorded thus far and close the encoder. This is
  the only safe thing to do on a `CommandEncoder` if an error has
  occurred while recording commands.

- Call `reset_all` on a closed `CommandEncoder`, passing all the
  live `CommandBuffers` built from it. All the `CommandBuffer`s
  are destroyed, and their resources are freed.

# Safety

- The `CommandEncoder` must be in the states described above to
  make the given calls.

- A `CommandBuffer` that has been submitted for execution on the
  GPU must live until its execution is complete.

- A `CommandBuffer` must not outlive the `CommandEncoder` that
  built it.

It is the user's responsibility to meet this requirements. This
allows `CommandEncoder` implementations to keep their state
tracking to a minimum.

**Methods:**

- `A`
- `begin_encoding`: Begin encoding a new command buffer.
- `discard_encoding`: Discard the command list under construction.
- `end_encoding`: Return a fresh [`CommandBuffer`] holding the recorded commands.
- `reset_all`: Reclaim all resources belonging to this `CommandEncoder`.
- `transition_buffers`
- `transition_textures`
- `clear_buffer`
- `copy_buffer_to_buffer`
- `copy_texture_to_texture`: Copy from one texture to another.
- `copy_buffer_to_texture`: Copy from buffer to texture.
- `copy_texture_to_buffer`: Copy from texture to buffer.
- `copy_acceleration_structure_to_acceleration_structure`
- `set_bind_group`: Sets the bind group at `index` to `group`.
- `set_immediates`: Sets a range in immediate data.
- `insert_debug_marker`
- `begin_debug_marker`
- `end_debug_marker`
- `begin_query`: # Safety:
- `end_query`: # Safety:
- `write_timestamp`
- `reset_queries`
- `copy_query_results`
- `begin_render_pass`: Begin a new render pass, clearing all active bindings.
- `end_render_pass`: End the current render pass.
- `set_render_pipeline`
- `set_index_buffer`
- `set_vertex_buffer`
- `set_viewport`
- `set_scissor_rect`
- `set_stencil_reference`
- `set_blend_constants`
- `draw`
- `draw_indexed`
- `draw_indirect`
- `draw_indexed_indirect`
- `draw_indirect_count`
- `draw_indexed_indirect_count`
- `draw_mesh_tasks`
- `draw_mesh_tasks_indirect`
- `draw_mesh_tasks_indirect_count`
- `begin_compute_pass`: Begin a new compute pass, clearing all active bindings.
- `end_compute_pass`: End the current compute pass.
- `set_compute_pipeline`
- `dispatch_workgroups`
- `dispatch_workgroups_indirect`
- `begin_ray_tracing_pass`: Begin a new ray tracing pass, clearing all active bindings.
- `end_ray_tracing_pass`: End the current compute pass.
- `set_ray_tracing_pipeline`: # Safety
- `trace_rays`
- `build_acceleration_structures`: To get the required sizes for the buffer allocations use `get_acceleration_structure_build_sizes` per descriptor
- `place_acceleration_structure_barrier`
- `read_acceleration_structure_compact_size`
- `set_acceleration_structure_dependencies`



## wgpu_hal::CommandEncoderDescriptor

*Struct*

**Generic Parameters:**
- 'a
- Q

**Fields:**
- `label: Label<'a>`
- `queue: &'a Q`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::ComputePassDescriptor

*Struct*

**Generic Parameters:**
- 'a
- Q

**Fields:**
- `label: Label<'a>`
- `timestamp_writes: Option<PassTimestampWrites<'a, Q>>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::ComputePipelineDescriptor

*Struct*

Describes a compute pipeline.

**Generic Parameters:**
- 'a
- Pl
- M
- Pc

**Fields:**
- `label: Label<'a>`
- `layout: &'a Pl` - The layout of bind groups for this pipeline.
- `stage: ProgrammableStage<'a, M>` - The compiled compute stage and its entry point.
- `cache: Option<&'a Pc>` - The cache which will be used and filled when compiling this pipeline

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::CopyExtent

*Struct*

**Fields:**
- `width: u32`
- `height: u32`
- `depth: u32`

**Methods:**

- `fn map_extent_to_copy_size(extent: &wgt::Extent3d, dim: wgt::TextureDimension) -> Self`
- `fn min(self: &Self, other: &Self) -> Self`
- `fn at_mip_level(self: &Self, level: u32) -> Self`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: wgt::Extent3d) -> Self`



## wgpu_hal::D3D12ExposeAdapterResult

*Enum*

**Variants:**
- `CreateDeviceError(dx12::CreateDeviceError)`
- `UnknownFeatureLevel(i32)`
- `ResourceBindingTier2Requirement`
- `ShaderModel6Requirement`
- `Success(dx12::FeatureLevel, dx12::ShaderModel)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::DebugSource

*Struct*

**Fields:**
- `file_name: alloc::borrow::Cow<'static, str>`
- `source_code: alloc::borrow::Cow<'static, str>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::DepthStencilAttachment

*Struct*

**Generic Parameters:**
- 'a
- T

**Fields:**
- `target: Attachment<'a, T>`
- `depth_ops: AttachmentOps`
- `stencil_ops: AttachmentOps`
- `clear_value: (f32, u32)`

**Methods:**

- `fn expect_downcast<B>(self: &Self) -> DepthStencilAttachment<'a, B>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::Device

*Trait*

A connection to a GPU and a pool of resources to use with it.

A `wgpu-hal` `Device` represents an open connection to a specific graphics
processor, controlled via the backend [`Device::A`]. A `Device` is mostly
used for creating resources. Each `Device` has an associated [`Queue`] used
for command submission.

On Vulkan a `Device` corresponds to a logical device ([`VkDevice`]). Other
backends don't have an exact analog: for example, [`ID3D12Device`]s and
[`MTLDevice`]s are owned by the backends' [`wgpu_hal::Adapter`]
implementations, and shared by all [`wgpu_hal::Device`]s created from that
`Adapter`.

A `Device`'s life cycle is generally:

1)  Obtain a `Device` and its associated [`Queue`] by calling
    [`Adapter::open`].

    Alternatively, the backend-specific types that implement [`Adapter`] often
    have methods for creating a `wgpu-hal` `Device` from a platform-specific
    handle. For example, [`vulkan::Adapter::device_from_raw`] can create a
    [`vulkan::Device`] from an [`ash::Device`].

1)  Create resources to use on the device by calling methods like
    [`Device::create_texture`] or [`Device::create_shader_module`].

1)  Call [`Device::create_command_encoder`] to obtain a [`CommandEncoder`],
    which you can use to build [`CommandBuffer`]s holding commands to be
    executed on the GPU.

1)  Call [`Queue::submit`] on the `Device`'s associated [`Queue`] to submit
    [`CommandBuffer`]s for execution on the GPU. If needed, call
    [`Device::wait`] to wait for them to finish execution.

1)  Free resources with methods like [`Device::destroy_texture`] or
    [`Device::destroy_shader_module`].

1)  Drop the device.

[`vkDevice`]: https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#VkDevice
[`ID3D12Device`]: https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nn-d3d12-id3d12device
[`MTLDevice`]: https://developer.apple.com/documentation/metal/mtldevice
[`wgpu_hal::Adapter`]: Adapter
[`wgpu_hal::Device`]: Device
[`vulkan::Adapter::device_from_raw`]: vulkan/struct.Adapter.html#method.device_from_raw
[`vulkan::Device`]: vulkan/struct.Device.html
[`ash::Device`]: https://docs.rs/ash/latest/ash/struct.Device.html
[`CommandBuffer`]: Api::CommandBuffer

# Safety

As with other `wgpu-hal` APIs, [validation] is the caller's
responsibility. Here are the general requirements for all `Device`
methods:

- Any resource passed to a `Device` method must have been created by that
  `Device`. For example, a [`Texture`] passed to [`Device::destroy_texture`] must
  have been created with the `Device` passed as `self`.

- Resources may not be destroyed if they are used by any submitted command
  buffers that have not yet finished execution.

[validation]: index.html#validation-is-the-calling-codes-responsibility-not-wgpu-hals
[`Texture`]: Api::Texture

**Methods:**

- `A`
- `create_buffer`: Creates a new buffer.
- `destroy_buffer`: Free `buffer` and any GPU resources it owns.
- `add_raw_buffer`: A hook for when a wgpu-core buffer is created from a raw wgpu-hal buffer.
- `map_buffer`: Return a pointer to CPU memory mapping the contents of `buffer`.
- `unmap_buffer`: Remove the mapping established by the last call to [`Device::map_buffer`].
- `flush_mapped_ranges`: Indicate that CPU writes to mapped buffer memory should be made visible to the GPU.
- `invalidate_mapped_ranges`: Indicate that GPU writes to mapped buffer memory should be made visible to the CPU.
- `create_texture`: Creates a new texture.
- `destroy_texture`
- `add_raw_texture`: A hook for when a wgpu-core texture is created from a raw wgpu-hal texture.
- `create_texture_view`
- `destroy_texture_view`
- `create_sampler`
- `destroy_sampler`
- `create_command_encoder`: Create a fresh [`CommandEncoder`].
- `create_bind_group_layout`: Creates a bind group layout.
- `destroy_bind_group_layout`
- `create_pipeline_layout`
- `destroy_pipeline_layout`
- `create_bind_group`
- `destroy_bind_group`
- `create_shader_module`
- `destroy_shader_module`
- `create_render_pipeline`
- `destroy_render_pipeline`
- `create_compute_pipeline`
- `destroy_compute_pipeline`
- `create_ray_tracing_pipeline`
- `destroy_ray_tracing_pipeline`
- `get_raytracing_pipeline_group_data`: Obtain the opaque data from each group, behaves as if group 0 is the ray generation, group 1
- `create_pipeline_cache`
- `pipeline_cache_validation_key`
- `destroy_pipeline_cache`
- `create_query_set`
- `destroy_query_set`
- `create_fence`
- `destroy_fence`
- `get_fence_value`
- `wait`: Wait for `fence` to reach `value`.
- `start_graphics_debugger_capture`: Start a graphics debugger capture.
- `stop_graphics_debugger_capture`: Stop a graphics debugger capture.
- `pipeline_cache_get_data`
- `create_acceleration_structure`
- `get_acceleration_structure_build_sizes`
- `get_acceleration_structure_device_address`
- `destroy_acceleration_structure`
- `tlas_instance_to_bytes`
- `get_internal_counters`
- `generate_allocator_report`
- `check_if_oom`



## wgpu_hal::DeviceError

*Enum*

**Variants:**
- `OutOfMemory`
- `Lost`
- `Unexpected`

**Traits:** Error, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(result: gpu_allocator::AllocationError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_hal::DropCallback

*Type Alias*: `alloc::boxed::Box<dyn FnOnce>`

A callback to signal that wgpu is no longer using a resource.



## wgpu_hal::DropGuard

*Struct*

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_hal::ExposedAdapter

*Struct*

An adapter with all the information needed to reason about its capabilities.

These are either made by [`Instance::enumerate_adapters`] or by backend specific
methods on the backend [`Instance`] or [`Adapter`].

**Generic Parameters:**
- A

**Fields:**
- `adapter: <A as >::Adapter`
- `info: wgt::AdapterInfo`
- `features: wgt::Features`
- `capabilities: Capabilities`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::ExternalTextureBinding

*Struct*

**Generic Parameters:**
- 'a
- B
- T

**Fields:**
- `planes: [TextureBinding<'a, T>; 3]`
- `params: BufferBinding<'a, B>`

**Methods:**

- `fn expect_downcast<B, T>(self: Self) -> ExternalTextureBinding<'a, B, T>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::FenceValue

*Type Alias*: `u64`



## wgpu_hal::FormatAspects

*Struct*

Texture format capability flags.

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
- `fn iter(self: &Self) -> $crate::iter::Iter<FormatAspects>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<FormatAspects>` - Yield a set of contained named flags values.
- `fn new(format: wgt::TextureFormat, aspect: wgt::TextureAspect) -> Self`
- `fn is_one(self: &Self) -> bool` - Returns `true` if only one flag is set
- `fn map(self: &Self) -> wgt::TextureAspect`

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: FormatAspects) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(format: wgt::TextureFormat) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> FormatAspects`
  - `fn all_named() -> FormatAspects`



## wgpu_hal::GetAccelerationStructureBuildSizesDescriptor

*Struct*

- All buffers, buffer addresses and offsets will be ignored.
- The build mode will be ignored.
- Reducing the amount of Instances, Triangle groups or AABB groups (or the number of Triangles/AABBs in corresponding groups),
  may result in reduced size requirements.
- Any other change may result in a bigger or smaller size requirement.

**Generic Parameters:**
- 'a
- B

**Fields:**
- `entries: &'a AccelerationStructureEntries<'a, B>`
- `flags: AccelerationStructureBuildFlags`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::Instance

*Trait*

**Methods:**

- `A`
- `init`
- `create_surface`
- `enumerate_adapters`: `surface_hint` is only used by the GLES backend targeting WebGL2



## wgpu_hal::InstanceDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `name: &'a str`
- `flags: wgt::InstanceFlags`
- `memory_budget_thresholds: wgt::MemoryBudgetThresholds`
- `backend_options: wgt::BackendOptions`
- `telemetry: Option<Telemetry>`
- `display: Option<raw_window_handle::DisplayHandle<'a>>` - This is a borrow because the surrounding `core::Instance` keeps the owned display handle

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::InstanceError

*Struct*

Error occurring while trying to create an instance, or create a surface from an instance;
typically relating to the state of the underlying graphics API or hardware.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_hal::Label

*Type Alias*: `Option<&'a str>`



## wgpu_hal::MAX_ANISOTROPY

*Constant*: `u8`



## wgpu_hal::MAX_BIND_GROUPS

*Constant*: `usize`



## wgpu_hal::MAX_COLOR_ATTACHMENTS

*Constant*: `usize`



## wgpu_hal::MAX_CONCURRENT_SHADER_STAGES

*Constant*: `usize`



## wgpu_hal::MAX_MIP_LEVELS

*Constant*: `u32`



## wgpu_hal::MAX_VERTEX_BUFFERS

*Constant*: `usize`



## wgpu_hal::MemoryFlags

*Struct*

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
- `fn iter(self: &Self) -> $crate::iter::Iter<MemoryFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<MemoryFlags>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> MemoryFlags`
  - `fn all_named() -> MemoryFlags`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: MemoryFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## wgpu_hal::MemoryRange

*Type Alias*: `core::Range<wgt::BufferAddress>`



## wgpu_hal::NagaShader

*Struct*

Naga shader module.

**Fields:**
- `module: alloc::borrow::Cow<'static, naga::Module>` - Shader module IR.
- `info: naga::valid::ModuleInfo` - Analysis information of the module.
- `debug_source: Option<DebugSource>` - Source codes for debug

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> fmt::Result`



## wgpu_hal::OpenDevice

*Struct*

An open connection to a device and a queue.

This can be created from [`Adapter::open`] or backend
specific methods on the backend's [`Instance`] or [`Adapter`].

**Generic Parameters:**
- A

**Fields:**
- `device: <A as >::Device`
- `queue: <A as >::Queue`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::PassTimestampWrites

*Struct*

**Generic Parameters:**
- 'a
- Q

**Fields:**
- `query_set: &'a Q`
- `beginning_of_pass_write_index: Option<u32>`
- `end_of_pass_write_index: Option<u32>`

**Methods:**

- `fn expect_downcast<B>(self: &Self) -> PassTimestampWrites<'a, B>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::PipelineCacheDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>`
- `data: Option<&'a [u8]>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::PipelineCacheError

*Enum*

**Variants:**
- `Device(DeviceError)`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_hal::PipelineError

*Enum*

**Variants:**
- `Linkage(wgt::ShaderStages, alloc::string::String)`
- `EntryPoint(naga::ShaderStage)`
- `Device(DeviceError)`
- `PipelineConstants(wgt::ShaderStages, alloc::string::String)`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_hal::PipelineGroupData

*Struct*

**Generic Parameters:**
- 'a
- B

**Fields:**
- `buffer: &'a B`
- `offset: wgt::BufferAddress`
- `stride: u64`
- `count: u64`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::PipelineLayoutDescriptor

*Struct*

**Generic Parameters:**
- 'a
- B

**Fields:**
- `label: Label<'a>`
- `flags: PipelineLayoutFlags`
- `bind_group_layouts: &'a [Option<&'a B>]`
- `immediate_size: u32`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::PipelineLayoutFlags

*Struct*

Pipeline layout creation flags.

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
- `fn iter(self: &Self) -> $crate::iter::Iter<PipelineLayoutFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<PipelineLayoutFlags>` - Yield a set of contained named flags values.

**Traits:** Eq, PublicFlags, Copy

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> PipelineLayoutFlags`
  - `fn all_named() -> PipelineLayoutFlags`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: PipelineLayoutFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.



## wgpu_hal::ProgrammableStage

*Struct*

Describes a programmable pipeline stage.

**Generic Parameters:**
- 'a
- M

**Fields:**
- `module: &'a M` - The compiled shader module for this stage.
- `entry_point: &'a str` - The name of the entry point in the compiled shader. There must be a function with this name
- `constants: &'a naga::back::PipelineConstants` - Pipeline constants
- `zero_initialize_workgroup_memory: bool` - Whether workgroup scoped memory will be initialized with zero values for this stage.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::QUERY_SIZE

*Constant*: `wgt::BufferAddress`

Size of a single occlusion/timestamp query, when copied into a buffer, in bytes.
cbindgen:ignore



## wgpu_hal::Queue

*Trait*

**Methods:**

- `A`
- `submit`: Submit `command_buffers` for execution on GPU.
- `present`: Present a surface texture to the screen.
- `wait_for_idle`: Block until all previously submitted work on this queue has completed,
- `get_timestamp_period`



## wgpu_hal::RayObjectIntersectionState

*Struct*

**Generic Parameters:**
- 'a
- M

**Fields:**
- `closest_hit: ProgrammableStage<'a, M>`
- `any_hit: Option<ProgrammableStage<'a, M>>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::RayTracingPassDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::RayTracingPipelineDescriptor

*Struct*

Describes a ray tracing pipeline.

**Generic Parameters:**
- 'a
- Pl
- M
- Pc

**Fields:**
- `label: Label<'a>`
- `layout: &'a Pl` - The layout of bind groups for this pipeline.
- `ray_generation: ProgrammableStage<'a, M>` - The ray generation stage.
- `miss: ProgrammableStage<'a, M>` - The miss stage.
- `intersection: &'a [RayObjectIntersectionState<'a, M>]` - All the object intersection stages.
- `max_recursion_depth: u32` - The maximum recursion depth allowed for the ray tracing (ray_generation shader counts as depth 0).
- `cache: Option<&'a Pc>` - The cache which will be used and filled when compiling this pipeline

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::Rect

*Struct*

**Generic Parameters:**
- T

**Fields:**
- `x: T`
- `y: T`
- `w: T`
- `h: T`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::RenderPassDescriptor

*Struct*

**Generic Parameters:**
- 'a
- Q
- T

**Fields:**
- `label: Label<'a>`
- `extent: wgt::Extent3d`
- `sample_count: u32`
- `color_attachments: &'a [Option<ColorAttachment<'a, T>>]`
- `depth_stencil_attachment: Option<DepthStencilAttachment<'a, T>>`
- `multiview_mask: Option<core::NonZeroU32>`
- `timestamp_writes: Option<PassTimestampWrites<'a, Q>>`
- `occlusion_query_set: Option<&'a Q>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::RenderPipelineDescriptor

*Struct*

Describes a render (graphics) pipeline.

**Generic Parameters:**
- 'a
- Pl
- M
- Pc

**Fields:**
- `label: Label<'a>`
- `layout: &'a Pl` - The layout of bind groups for this pipeline.
- `vertex_processor: VertexProcessor<'a, M>` - The vertex processing state(vertex shader + buffers or task + mesh shaders)
- `primitive: wgt::PrimitiveState` - The properties of the pipeline at the primitive assembly and rasterization level.
- `depth_stencil: Option<wgt::DepthStencilState>` - The effect of draw calls on the depth and stencil aspects of the output target, if any.
- `multisample: wgt::MultisampleState` - The multi-sampling properties of the pipeline.
- `fragment_stage: Option<ProgrammableStage<'a, M>>` - The fragment stage for this pipeline.
- `color_targets: &'a [Option<wgt::ColorTargetState>]` - The effect of draw calls on the color aspect of the output target.
- `multiview_mask: Option<core::NonZeroU32>` - If the pipeline will be used with a multiview render pass, this indicates how many array
- `cache: Option<&'a Pc>` - The cache which will be used and filled when compiling this pipeline

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::SamplerDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>`
- `address_modes: [wgt::AddressMode; 3]`
- `mag_filter: wgt::FilterMode`
- `min_filter: wgt::FilterMode`
- `mipmap_filter: wgt::MipmapFilterMode`
- `lod_clamp: core::Range<f32>`
- `compare: Option<wgt::CompareFunction>`
- `anisotropy_clamp: u16`
- `border_color: Option<wgt::SamplerBorderColor>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::ShaderError

*Enum*

**Variants:**
- `Compilation(alloc::string::String)`
- `Device(DeviceError)`

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wgpu_hal::ShaderInput

*Enum*

Shader input.

**Generic Parameters:**
- 'a

**Variants:**
- `Naga(NagaShader)`
- `MetalLib{ file: &'a [u8], num_workgroups: hashbrown::HashMap<alloc::string::String, (u32, u32, u32)> }`
- `Msl{ shader: &'a str, num_workgroups: hashbrown::HashMap<alloc::string::String, (u32, u32, u32)> }`
- `SpirV(&'a [u32])`
- `Dxil{ shader: &'a [u8] }`
- `Hlsl{ shader: &'a str }`
- `Glsl{ shader: &'a str }`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_hal::ShaderModuleDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>`
- `runtime_checks: wgt::ShaderRuntimeChecks` - # Safety

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::ShouldBeNonZeroExt

*Trait*

Temporary convenience trait to let us call `.get()` on `u64`s in code that
really wants to be using `NonZeroU64`.
TODO(<https://github.com/gfx-rs/wgpu/issues/3170>): remove this

**Methods:**

- `get`



## wgpu_hal::StateTransition

*Struct*

**Generic Parameters:**
- T

**Fields:**
- `from: T`
- `to: T`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::Surface

*Trait*

**Methods:**

- `A`
- `configure`: Configure `self` to use `device`.
- `unconfigure`: Unconfigure `self` on `device`.
- `acquire_texture`: Return the next texture to be presented by `self`, for the caller to draw on.
- `discard_texture`: Relinquish an acquired texture without presenting it.



## wgpu_hal::SurfaceCapabilities

*Struct*

Describes information about what a `Surface`'s presentation capabilities are.
Fetch this with [Adapter::surface_capabilities].

**Fields:**
- `formats: alloc::vec::Vec<wgt::SurfaceFormatCapabilities>` - List of supported texture formats together with the color spaces
- `maximum_frame_latency: core::RangeInclusive<u32>` - Range for the number of queued frames.
- `current_extent: Option<wgt::Extent3d>` - Current extent of the surface, if known.
- `usage: wgt::TextureUses` - Supported texture usage flags.
- `present_modes: alloc::vec::Vec<wgt::PresentMode>` - List of supported V-sync modes.
- `composite_alpha_modes: alloc::vec::Vec<wgt::CompositeAlphaMode>` - List of supported alpha composition modes.

**Methods:**

- `fn texture_formats(self: &Self) -> impl Trait` - Returns the supported texture formats, dropping the per-format color-space

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::SurfaceConfiguration

*Struct*

**Fields:**
- `maximum_frame_latency: u32` - Maximum number of queued frames. Must be in
- `present_mode: wgt::PresentMode` - Vertical synchronization mode.
- `composite_alpha_mode: wgt::CompositeAlphaMode` - Alpha composition mode.
- `format: wgt::TextureFormat` - Format of the surface textures.
- `color_space: wgt::SurfaceColorSpace` - Color space in which the presentation engine interprets the surface
- `extent: wgt::Extent3d` - Requested texture extent. Must be in
- `usage: wgt::TextureUses` - Allowed usage of surface textures,
- `view_formats: alloc::vec::Vec<wgt::TextureFormat>` - Allows views of swapchain texture to have a different format

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::SurfaceError

*Enum*

**Variants:**
- `Lost`
- `Outdated`
- `Timeout`
- `Occluded`
- `Device(DeviceError)`
- `Other(&'static str)`

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::Telemetry

*Struct*

Pluggable telemetry, mainly to be used by Firefox.

**Fields:**
- `d3d12_expose_adapter: fn(...)`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::TextureBarrier

*Struct*

**Generic Parameters:**
- 'a
- T

**Fields:**
- `texture: &'a T`
- `range: wgt::ImageSubresourceRange`
- `usage: StateTransition<wgt::TextureUses>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::TextureBinding

*Struct*

**Generic Parameters:**
- 'a
- T

**Fields:**
- `view: &'a T`
- `usage: wgt::TextureUses`

**Methods:**

- `fn expect_downcast<T>(self: Self) -> TextureBinding<'a, T>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::TextureCopy

*Struct*

**Fields:**
- `src_base: TextureCopyBase`
- `dst_base: TextureCopyBase`
- `size: CopyExtent`

**Methods:**

- `fn clamp_size_to_virtual(self: & mut Self, full_src_size: &crate::CopyExtent, full_dst_size: &crate::CopyExtent)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::TextureCopyBase

*Struct*

**Fields:**
- `mip_level: u32`
- `array_layer: u32`
- `origin: wgt::Origin3d` - Origin within a texture.
- `aspect: FormatAspects`

**Methods:**

- `fn max_copy_size(self: &Self, full_size: &crate::CopyExtent) -> crate::CopyExtent`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::TextureDescriptor

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>`
- `size: wgt::Extent3d`
- `mip_level_count: u32`
- `sample_count: u32`
- `dimension: wgt::TextureDimension`
- `format: wgt::TextureFormat`
- `usage: wgt::TextureUses`
- `memory_flags: MemoryFlags`
- `view_formats: alloc::vec::Vec<wgt::TextureFormat>` - Allows views of this texture to have a different format

**Methods:**

- `fn copy_extent(self: &Self) -> CopyExtent`
- `fn is_cube_compatible(self: &Self) -> bool`
- `fn array_layer_count(self: &Self) -> u32`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::TextureFormatCapabilities

*Struct*

Texture format capability flags.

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
- `fn iter(self: &Self) -> $crate::iter::Iter<TextureFormatCapabilities>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<TextureFormatCapabilities>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> TextureFormatCapabilities`
  - `fn all_named() -> TextureFormatCapabilities`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: TextureFormatCapabilities) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.



## wgpu_hal::TextureViewDescriptor

*Struct*

 TextureView descriptor.

 Valid usage:
. - `format` has to be the same as `TextureDescriptor::format`
. - `dimension` has to be compatible with `TextureDescriptor::dimension`
. - `usage` has to be a subset of `TextureDescriptor::usage`
. - `range` has to be a subset of parent texture

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>`
- `format: wgt::TextureFormat`
- `dimension: wgt::TextureViewDimension`
- `usage: wgt::TextureUses`
- `range: wgt::ImageSubresourceRange`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::TlasInstance

*Struct*

**Fields:**
- `transform: [f32; 12]`
- `custom_data: u32`
- `mask: u8`
- `blas_address: u64`
- `pipeline_intersection_data_offset: u32` - The offset for the index into the intersection hit

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_hal::VertexBufferLayout

*Struct*

Describes how the vertex buffer is interpreted.

**Generic Parameters:**
- 'a

**Fields:**
- `array_stride: wgt::BufferAddress` - The stride, in bytes, between elements of this buffer.
- `step_mode: wgt::VertexStepMode` - How often this vertex buffer is "stepped" forward.
- `attributes: &'a [wgt::VertexAttribute]` - The list of attributes which comprise a single vertex.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::VertexProcessor

*Enum*

**Generic Parameters:**
- 'a
- M

**Variants:**
- `Standard{ vertex_buffers: &'a [Option<VertexBufferLayout<'a>>], vertex_stage: ProgrammableStage<'a, M> }`
- `Mesh{ task_stage: Option<ProgrammableStage<'a, M>>, mesh_stage: ProgrammableStage<'a, M> }`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: api



## Module: auxil



## Module: dx12

 DirectX12 API internals.
# DirectX12 API internals.

Generally the mapping is straightforward.

## Resource transitions

D3D12 API matches WebGPU internal states very well. The only
caveat here is issuing a special UAV barrier whenever both source
and destination states match, and they are for storage sync.

## Memory

For now, all resources are created with "committed" memory.

## Sampler Descriptor Management

At most one descriptor heap of each type can be bound at once. This
means that the descriptors from all bind groups need to be present
in the same heap, and they need to be contiguous within that heap.
This is not a problem for the SRV/CBV/UAV heap as it can be sized into
the millions of entries. However the sampler heap is limited to 2048 entries.

In order to work around this limitation, we refer to samplers indirectly by index.
The entire sampler heap is bound at once and a buffer containing all sampler indexes
for that bind group is bound. The shader then uses the index to look up the sampler
in the heap. To help visualize this, the generated HLSL looks like this:

```wgsl
@group(0) @binding(2) var myLinearSampler: sampler;
@group(1) @binding(1) var myAnisoSampler: sampler;
@group(1) @binding(4) var myCompSampler: sampler;
```

```cpp
// These bindings alias the same descriptors. Depending on the type, the shader will use the correct one.
SamplerState nagaSamplerHeap[2048]: register(s0, space0);
SamplerComparisonState nagaComparisonSamplerHeap[2048]: register(s2048, space1);

StructuredBuffer<uint> nagaGroup0SamplerIndexArray : register(t0, space0);
StructuredBuffer<uint> nagaGroup1SamplerIndexArray : register(t1, space0);

// Indexes into group 0 index array
static const SamplerState myLinearSampler = nagaSamplerHeap[nagaGroup0SamplerIndexArray[0]];

// Indexes into group 1 index array
static const SamplerState myAnisoSampler = nagaSamplerHeap[nagaGroup1SamplerIndexArray[0]];
static const SamplerComparisonState myCompSampler = nagaComparisonSamplerHeap[nagaGroup1SamplerIndexArray[1]];
```

Without this transform we would need separate set of sampler descriptors for each unique combination of samplers
in a bind group. This results in a lot of duplication and makes it easy to hit the 2048 limit. With the transform
the limit is merely 2048 unique samplers in existence, which is much more reasonable.

## Resource binding

See [`crate::Device::create_pipeline_layout`] documentation for the structure
of the root signature corresponding to WebGPU pipeline layout.

Binding groups is mostly straightforward, with one big caveat:
all bindings have to be reset whenever the root signature changes.
This is the rule of D3D12, and we can do nothing to help it.

We detect this change at both [`crate::CommandEncoder::set_bind_group`]
and [`crate::CommandEncoder::set_render_pipeline`] with
[`crate::CommandEncoder::set_compute_pipeline`].

For this reason, in order avoid repeating the binding code,
we are binding everything in `CommandEncoder::update_root_elements`.
When the pipeline layout is changed, we reset all bindings.
Otherwise, we pass a range corresponding only to the current bind group.

!



## Module: noop

A dummy API implementation.



## Module: vulkan

 Vulkan API internals.
# Vulkan API internals.

## Stack memory

Ash expects slices, which we don't generally have available.
We cope with this requirement by the combination of the following ways:
  - temporarily allocating `Vec` on heap, where overhead is permitted
  - growing temporary local storage

## Framebuffers and Render passes

Render passes are cached on the device and kept forever.

Framebuffers are also cached on the device, but they are removed when
any of the image views (they have) gets removed.
If Vulkan supports image-less framebuffers,
then the actual views are excluded from the framebuffer key.

## Fences

If timeline semaphores are available, they are used 1:1 with wgpu-hal fences.
Otherwise, we manage a pool of `VkFence` objects behind each `hal::Fence`.

!



