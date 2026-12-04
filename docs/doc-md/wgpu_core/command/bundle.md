**wgpu_core > command > bundle**

# Module: command::bundle

## Contents

**Modules**

- [`bundle_ffi`](#bundle_ffi)

**Structs**

- [`RenderBundle`](#renderbundle) - cbindgen:ignore
- [`RenderBundleEncoder`](#renderbundleencoder)
- [`RenderBundleEncoderDescriptor`](#renderbundleencoderdescriptor) - Describes a [`RenderBundleEncoder`].
- [`RenderBundleError`](#renderbundleerror) - Error encountered when finishing recording a render bundle.

**Enums**

- [`CreateRenderBundleError`](#createrenderbundleerror) - Error type returned from `RenderBundleEncoder::new` if the sample count is invalid.
- [`ExecutionError`](#executionerror) - Error type returned from `RenderBundleEncoder::new` if the sample count is invalid.
- [`RenderBundleErrorInner`](#renderbundleerrorinner) - Error encountered when finishing recording a render bundle.

**Type Aliases**

- [`RenderBundleDescriptor`](#renderbundledescriptor)

---

## wgpu_core::command::bundle::CreateRenderBundleError

*Enum*

Error type returned from `RenderBundleEncoder::new` if the sample count is invalid.

**Variants:**
- `ColorAttachment(crate::ColorAttachmentError)`
- `FormatNotColor(wgt::TextureFormat)`
- `FormatNotRenderable(wgt::TextureFormat)`
- `FormatNotDepthOrStencil(wgt::TextureFormat)`
- `NoAttachment`
- `InvalidSampleCount(u32)`
- `MissingFeatures(crate::MissingFeatures)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: MissingFeatures) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: ColorAttachmentError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::command::bundle::ExecutionError

*Enum*

Error type returned from `RenderBundleEncoder::new` if the sample count is invalid.

**Variants:**
- `Device(crate::DeviceError)`
- `DestroyedResource(crate::DestroyedResourceError)`
- `Unimplemented(&'static str)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`



## wgpu_core::command::bundle::RenderBundle

*Struct*

cbindgen:ignore

**Traits:** ResourceType, Sync, Send

**Trait Implementations:**

- **ParentDevice**
  - `fn device(self: &Self) -> &Arc<Device>`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Labeled**
  - `fn label(self: &Self) -> &str`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::command::bundle::RenderBundleDescriptor

*Type Alias*: `wgt::RenderBundleDescriptor<crate::Label<'a>>`



## wgpu_core::command::bundle::RenderBundleEncoder

*Struct*

**Methods:**

- `fn new(desc: &RenderBundleEncoderDescriptor, device: Option<&Arc<Device>>, parent_id: id::DeviceId) -> Result<Self, CreateRenderBundleError>` - Create a new `RenderBundleEncoder`.
- `fn dummy(parent_id: id::DeviceId) -> Self`
- `fn parent(self: &Self) -> id::DeviceId`
- `fn set_index_buffer(self: & mut Self, buffer: id::BufferId, index_format: wgt::IndexFormat, offset: wgt::BufferAddress, size: Option<wgt::BufferSize>) -> Result<(), PassStateError>`
- `fn set_bind_group(self: & mut Self, index: u32, bind_group_id: Option<id::BindGroupId>, offsets: &[wgt::DynamicOffset]) -> Result<(), PassStateError>`
- `fn set_pipeline(self: & mut Self, pipeline_id: id::RenderPipelineId) -> Result<(), PassStateError>`
- `fn set_vertex_buffer(self: & mut Self, slot: u32, buffer_id: Option<id::BufferId>, offset: wgt::BufferAddress, size: Option<wgt::BufferSize>) -> Result<(), PassStateError>`
- `fn set_immediates(self: & mut Self, offset: u32, data: &[u8]) -> Result<(), PassStateError>`
- `fn draw(self: & mut Self, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> Result<(), PassStateError>`
- `fn draw_indexed(self: & mut Self, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32) -> Result<(), PassStateError>`
- `fn draw_indirect(self: & mut Self, buffer_id: id::BufferId, offset: wgt::BufferAddress) -> Result<(), PassStateError>`
- `fn draw_indexed_indirect(self: & mut Self, buffer_id: id::BufferId, offset: wgt::BufferAddress) -> Result<(), PassStateError>`
- `fn push_debug_group(self: & mut Self, _label: &str) -> Result<(), PassStateError>`
- `fn pop_debug_group(self: & mut Self) -> Result<(), PassStateError>`
- `fn insert_debug_marker(self: & mut Self, _label: &str) -> Result<(), PassStateError>`

**Traits:** ResourceType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::command::bundle::RenderBundleEncoderDescriptor

*Struct*

Describes a [`RenderBundleEncoder`].

**Generic Parameters:**
- 'a

**Fields:**
- `label: crate::Label<'a>` - Debug label of the render bundle encoder.
- `color_formats: alloc::Cow<'a, [Option<wgt::TextureFormat>]>` - The formats of the color attachments that this render bundle is capable
- `depth_stencil: Option<wgt::RenderBundleDepthStencil>` - Information about the depth attachment that this render bundle is
- `sample_count: u32` - Sample count this render bundle is capable of rendering to.
- `multiview: Option<core::NonZeroU32>` - If this render bundle will rendering to multiple array layers in the

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::command::bundle::RenderBundleError

*Struct*

Error encountered when finishing recording a render bundle.

**Fields:**
- `scope: crate::PassErrorScope`

**Methods:**

- `fn from_device_error(e: DeviceError) -> Self`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## wgpu_core::command::bundle::RenderBundleErrorInner

*Enum*

Error encountered when finishing recording a render bundle.

**Variants:**
- `Create(CreateRenderBundleError)`
- `Device(crate::DeviceError)`
- `RenderCommand(crate::RenderCommandError)`
- `Draw(crate::DrawError)`
- `MissingDownlevelFlags(crate::MissingDownlevelFlags)`
- `Bind(crate::BindError)`
- `InvalidResource(crate::InvalidResourceError)`
- `Ended`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DrawError) -> Self`
- **From**
  - `fn from(t: T) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(source: BindError) -> Self`
- **From**
  - `fn from(source: CreateRenderBundleError) -> Self`
- **From**
  - `fn from(source: InvalidResourceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`



## Module: bundle_ffi



