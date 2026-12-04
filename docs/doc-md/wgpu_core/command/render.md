**wgpu_core > command > render**

# Module: command::render

## Contents

**Structs**

- [`PassChannel`](#passchannel) - Describes an individual channel within a render pass, such as color, depth, or stencil.
- [`RenderPass`](#renderpass) - A pass's [encoder state](https://www.w3.org/TR/webgpu/#encoder-state) and
- [`RenderPassColorAttachment`](#renderpasscolorattachment) - Describes a color attachment to a render pass.
- [`RenderPassDepthStencilAttachment`](#renderpassdepthstencilattachment) - Describes a depth/stencil attachment to a render pass.
- [`RenderPassDescriptor`](#renderpassdescriptor) - Describes the attachments of a render pass.
- [`RenderPassError`](#renderpasserror) - Error encountered when performing a render pass.
- [`ResolvedRenderPassDepthStencilAttachment`](#resolvedrenderpassdepthstencilattachment) - Describes a depth/stencil attachment to a render pass.

**Enums**

- [`AttachmentError`](#attachmenterror)
- [`AttachmentErrorLocation`](#attachmenterrorlocation) - Describes an attachment location in words.
- [`ColorAttachmentError`](#colorattachmenterror)
- [`RenderPassErrorInner`](#renderpasserrorinner) - Error encountered when performing a render pass.
- [`ResolvedPassChannel`](#resolvedpasschannel) - Describes an individual channel within a render pass, such as color, depth, or stencil.

**Type Aliases**

- [`ArcRenderPassColorAttachment`](#arcrenderpasscolorattachment)
- [`ColorAttachments`](#colorattachments)
- [`RenderBasePass`](#renderbasepass)

---

## wgpu_core::command::render::ArcRenderPassColorAttachment

*Type Alias*: `RenderPassColorAttachment<alloc::sync::Arc<crate::TextureView>>`



## wgpu_core::command::render::AttachmentError

*Enum*

**Variants:**
- `InvalidDepthStencilAttachmentFormat(wgt::TextureFormat)`
- `InvalidTransientDepthAttachmentOps((LoadOp<Option<f32>>, StoreOp))`
- `ReadOnlyTransientDepthAttachment`
- `InvalidTransientStencilAttachmentOps((LoadOp<Option<u32>>, StoreOp))`
- `ReadOnlyTransientStencilAttachment`
- `ReadOnlyWithLoad`
- `ReadOnlyWithStore`
- `DepthOpsWithoutAspect{ format: wgt::TextureFormat, ops: (Option<LoadOp<Option<f32>>>, Option<StoreOp>) }`
- `StencilOpsWithoutAspect{ format: wgt::TextureFormat, ops: (Option<LoadOp<Option<u32>>>, Option<StoreOp>) }`
- `NoLoad`
- `NoStore`
- `NoClearValue`
- `ClearValueOutOfRange(f32)`
- `LoadOpDontCareUnderStrictWebgpuCompliance`

**Traits:** Error

**Trait Implementations:**

- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::render::AttachmentErrorLocation

*Enum*

Describes an attachment location in words.

Can be used as "the {loc} has..." or "{loc} has..."

**Variants:**
- `Color{ index: usize, resolve: bool }`
- `Depth`

**Traits:** Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::render::ColorAttachmentError

*Enum*

**Variants:**
- `InvalidFormat(wgt::TextureFormat)`
- `TooMany{ given: usize, limit: usize }`
- `TooManyBytesPerSample{ total: u32, limit: u32 }`
- `DepthSliceLimit{ given: u32, limit: u32 }`
- `MissingDepthSlice`
- `UnneededDepthSlice`
- `SubresourceOverlap{ view: crate::ResourceErrorIdent, mip_level: u32, depth_or_array_layer: u32 }`
- `InvalidTransientAttachmentOp((LoadOp<wgt::Color>, StoreOp))`
- `LoadOpDontCareUnderStrictWebgpuCompliance`

**Traits:** Error

**Trait Implementations:**

- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::render::ColorAttachments

*Type Alias*: `smallvec::SmallVec<[Option<RenderPassColorAttachment<TV>>; 1]>`



## wgpu_core::command::render::PassChannel

*Struct*

Describes an individual channel within a render pass, such as color, depth, or stencil.

A channel must either be read-only, or it must specify both load and store
operations. See [`ResolvedPassChannel`] for a validated version.

**Generic Parameters:**
- V

**Fields:**
- `load_op: Option<LoadOp<V>>` - Operation to perform to the output attachment at the start of a
- `store_op: Option<StoreOp>` - Operation to perform to the output attachment at the end of a renderpass.
- `read_only: bool` - If true, the relevant channel is not changed by a renderpass, and the

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::command::render::RenderBasePass

*Type Alias*: `crate::BasePass<crate::render_command::ArcRenderCommand, RenderPassError>`



## wgpu_core::command::render::RenderPass

*Struct*

A pass's [encoder state](https://www.w3.org/TR/webgpu/#encoder-state) and
its validity are two distinct conditions, i.e., the full matrix of
(open, ended) x (valid, invalid) is possible.

The presence or absence of the `parent` `Option` indicates the pass's state.
The presence or absence of an error in `base.error` indicates the pass's
validity.

**Methods:**

- `fn label(self: &Self) -> Option<&str>`

**Traits:** ResourceType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_core::command::render::RenderPassColorAttachment

*Struct*

Describes a color attachment to a render pass.

**Generic Parameters:**
- TV

**Fields:**
- `view: TV` - The view to use as an attachment.
- `depth_slice: Option<u32>` - The depth slice index of a 3D view. It must not be provided if the view is not 3D.
- `resolve_target: Option<TV>` - The view that will receive the resolved output if multisampling is used.
- `load_op: LoadOp<wgt::Color>` - Operation to perform to the output attachment at the start of a
- `store_op: StoreOp` - Operation to perform to the output attachment at the end of a renderpass.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::command::render::RenderPassDepthStencilAttachment

*Struct*

Describes a depth/stencil attachment to a render pass.

This version uses the unvalidated [`PassChannel`].

**Generic Parameters:**
- TV

**Fields:**
- `view: TV` - The view to use as an attachment.
- `depth: PassChannel<Option<f32>>` - What operations will be performed on the depth part of the attachment.
- `stencil: PassChannel<Option<u32>>` - What operations will be performed on the stencil part of the attachment.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::render::RenderPassDescriptor

*Struct*

Describes the attachments of a render pass.

**Generic Parameters:**
- 'a

**Fields:**
- `label: crate::Label<'a>`
- `color_attachments: alloc::borrow::Cow<'a, [Option<RenderPassColorAttachment>]>` - The color attachments of the render pass.
- `depth_stencil_attachment: Option<RenderPassDepthStencilAttachment<id::TextureViewId>>` - The depth and stencil attachment of the render pass, if any.
- `timestamp_writes: Option<crate::PassTimestampWrites>` - Defines where and when timestamp values will be written for this pass.
- `occlusion_query_set: Option<id::QuerySetId>` - Defines where the occlusion query results will be stored for this pass.
- `multiview_mask: Option<core::num::NonZeroU32>` - The multiview array layers that will be used

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_core::command::render::RenderPassError

*Struct*

Error encountered when performing a render pass.

**Fields:**
- `scope: crate::PassErrorScope`

**Trait Implementations:**

- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::command::render::RenderPassErrorInner

*Enum*

Error encountered when performing a render pass.

**Variants:**
- `Device(crate::DeviceError)`
- `ColorAttachment(ColorAttachmentError)`
- `InvalidAttachment(AttachmentError)`
- `EncoderState(crate::EncoderStateError)`
- `InvalidParentEncoder`
- `DebugGroupError(crate::DebugGroupError)`
- `UnsupportedResolveTargetFormat{ location: AttachmentErrorLocation, format: wgt::TextureFormat }`
- `InvalidTransientResolveTarget{ location: AttachmentErrorLocation }`
- `MissingAttachments`
- `TextureViewIsNotRenderable{ location: AttachmentErrorLocation, reason: crate::TextureViewNotRenderableReason }`
- `AttachmentsDimensionMismatch{ expected_location: AttachmentErrorLocation, expected_extent: wgt::Extent3d, actual_location: AttachmentErrorLocation, actual_extent: wgt::Extent3d }`
- `AttachmentSampleCountMismatch{ expected_location: AttachmentErrorLocation, expected_samples: u32, actual_location: AttachmentErrorLocation, actual_samples: u32 }`
- `InvalidResolveSampleCounts{ location: AttachmentErrorLocation, src: u32, dst: u32 }`
- `MismatchedResolveTextureFormat{ location: AttachmentErrorLocation, src: wgt::TextureFormat, dst: wgt::TextureFormat }`
- `InvalidDepthOps`
- `InvalidStencilOps`
- `InvalidValuesOffset(pass::InvalidValuesOffset)`
- `MissingFeatures(crate::MissingFeatures)`
- `MissingDownlevelFlags(crate::MissingDownlevelFlags)`
- `UnalignedIndirectBufferOffset(wgt::BufferAddress)`
- `IndirectBufferOverrun{ count: u32, offset: u64, args_size: u64, buffer_size: u64 }`
- `IndirectCountBufferOverrun{ count_bytes: u64, begin_count_offset: u64, count_buffer_size: u64 }`
- `ResourceUsageCompatibility(crate::ResourceUsageCompatibilityError)`
- `IncompatibleBundleTargets(crate::RenderPassCompatibilityError)`
- `IncompatibleBundleReadOnlyDepthStencil{ pass_depth: bool, pass_stencil: bool, bundle_depth: bool, bundle_stencil: bool }`
- `RenderCommand(crate::RenderCommandError)`
- `Draw(crate::DrawError)`
- `Bind(crate::BindError)`
- `QueryUse(crate::QueryUseError)`
- `MultiViewMismatch`
- `MultiViewDimensionMismatch`
- `TooManyMultiviewViews`
- `MissingOcclusionQuerySet`
- `DestroyedResource(crate::DestroyedResourceError)`
- `PassEnded`
- `InvalidResource(crate::InvalidResourceError)`
- `TimestampWrites(crate::TimestampWritesError)`

**Trait Implementations:**

- **From**
  - `fn from(error: ImmediateUploadError) -> Self`
- **From**
  - `fn from(source: AttachmentError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: EncoderStateError) -> Self`
- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`
- **From**
  - `fn from(source: BindError) -> Self`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **From**
  - `fn from(error: MissingTextureUsageError) -> Self`
- **From**
  - `fn from(source: QueryUseError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **From**
  - `fn from(error: MissingBufferUsageError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: ColorAttachmentError) -> Self`
- **From**
  - `fn from(source: RenderCommandError) -> Self`
- **From**
  - `fn from(source: DebugGroupError) -> Self`
- **From**
  - `fn from(source: RenderPassCompatibilityError) -> Self`
- **From**
  - `fn from(source: TimestampWritesError) -> Self`
- **From**
  - `fn from(source: DrawError) -> Self`



## wgpu_core::command::render::ResolvedPassChannel

*Enum*

Describes an individual channel within a render pass, such as color, depth, or stencil.

Unlike [`PassChannel`], this version uses the Rust type system to guarantee
a valid specification.

**Generic Parameters:**
- V

**Variants:**
- `ReadOnly`
- `Operational(wgt::Operations<V>)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::render::ResolvedRenderPassDepthStencilAttachment

*Struct*

Describes a depth/stencil attachment to a render pass.

This version uses the validated [`ResolvedPassChannel`].

**Generic Parameters:**
- TV

**Fields:**
- `view: TV` - The view to use as an attachment.
- `depth: ResolvedPassChannel<f32>` - What operations will be performed on the depth part of the attachment.
- `stencil: ResolvedPassChannel<u32>` - What operations will be performed on the stencil part of the attachment.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



