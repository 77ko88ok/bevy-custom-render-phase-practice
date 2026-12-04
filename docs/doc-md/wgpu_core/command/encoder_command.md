**wgpu_core > command > encoder_command**

# Module: command::encoder_command

## Contents

**Structs**

- [`ArcReferences`](#arcreferences) - Reference wgpu objects via `Arc`s.
- [`IdReferences`](#idreferences) - Reference wgpu objects via numeric IDs assigned by [`crate::identity::IdentityManager`].

**Enums**

- [`Command`](#command)

**Traits**

- [`ReferenceType`](#referencetype)

**Type Aliases**

- [`ArcCommand`](#arccommand)

---

## wgpu_core::command::encoder_command::ArcCommand

*Type Alias*: `Command<ArcReferences>`



## wgpu_core::command::encoder_command::ArcReferences

*Struct*

Reference wgpu objects via `Arc`s.

**Unit Struct**

**Traits:** ReferenceType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::encoder_command::Command

*Enum*

**Generic Parameters:**
- R

**Variants:**
- `CopyBufferToBuffer{ src: <R as >::Buffer, src_offset: wgt::BufferAddress, dst: <R as >::Buffer, dst_offset: wgt::BufferAddress, size: Option<wgt::BufferAddress> }`
- `CopyBufferToTexture{ src: wgt::TexelCopyBufferInfo<<R as >::Buffer>, dst: wgt::TexelCopyTextureInfo<<R as >::Texture>, size: wgt::Extent3d }`
- `CopyTextureToBuffer{ src: wgt::TexelCopyTextureInfo<<R as >::Texture>, dst: wgt::TexelCopyBufferInfo<<R as >::Buffer>, size: wgt::Extent3d }`
- `CopyTextureToTexture{ src: wgt::TexelCopyTextureInfo<<R as >::Texture>, dst: wgt::TexelCopyTextureInfo<<R as >::Texture>, size: wgt::Extent3d }`
- `ClearBuffer{ dst: <R as >::Buffer, offset: wgt::BufferAddress, size: Option<wgt::BufferAddress> }`
- `ClearTexture{ dst: <R as >::Texture, subresource_range: wgt::ImageSubresourceRange }`
- `WriteTimestamp{ query_set: <R as >::QuerySet, query_index: u32 }`
- `ResolveQuerySet{ query_set: <R as >::QuerySet, start_query: u32, query_count: u32, destination: <R as >::Buffer, destination_offset: wgt::BufferAddress }`
- `PushDebugGroup(alloc::string::String)`
- `PopDebugGroup`
- `InsertDebugMarker(alloc::string::String)`
- `RunComputePass{ pass: crate::command::BasePass<crate::command::ComputeCommand<R>, core::convert::Infallible>, timestamp_writes: Option<crate::command::PassTimestampWrites<<R as >::QuerySet>> }`
- `RunRenderPass{ pass: crate::command::BasePass<crate::command::RenderCommand<R>, core::convert::Infallible>, color_attachments: crate::command::ColorAttachments<<R as >::TextureView>, depth_stencil_attachment: Option<crate::command::ResolvedRenderPassDepthStencilAttachment<<R as >::TextureView>>, timestamp_writes: Option<crate::command::PassTimestampWrites<<R as >::QuerySet>>, occlusion_query_set: Option<<R as >::QuerySet>, multiview_mask: Option<core::num::NonZero<u32>> }`
- `BuildAccelerationStructures{ blas: alloc::vec::Vec<crate::ray_tracing::OwnedBlasBuildEntry<R>>, tlas: alloc::vec::Vec<crate::ray_tracing::OwnedTlasPackage<R>> }`
- `TransitionResources{ buffer_transitions: alloc::vec::Vec<wgt::BufferTransition<<R as >::Buffer>>, texture_transitions: alloc::vec::Vec<wgt::TextureTransition<<R as >::Texture>> }`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::encoder_command::IdReferences

*Struct*

Reference wgpu objects via numeric IDs assigned by [`crate::identity::IdentityManager`].

**Unit Struct**

**Traits:** ReferenceType

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::command::encoder_command::ReferenceType

*Trait*

**Methods:**

- `Buffer`
- `Surface`
- `Texture`
- `TextureView`
- `ExternalTexture`
- `QuerySet`
- `BindGroup`
- `RenderPipeline`
- `RenderBundle`
- `ComputePipeline`
- `Blas`
- `Tlas`



