**wgpu_core > command > draw**

# Module: command::draw

## Contents

**Structs**

- [`Rect`](#rect)

**Enums**

- [`DrawError`](#drawerror) - Error validating a draw call.
- [`RenderCommandError`](#rendercommanderror) - Error encountered when encoding a render command.

---

## wgpu_core::command::draw::DrawError

*Enum*

Error validating a draw call.

**Variants:**
- `MissingBlendConstant`
- `MissingPipeline(pass::MissingPipeline)`
- `MissingVertexBuffer{ pipeline: crate::ResourceErrorIdent, index: usize }`
- `MissingIndexBuffer`
- `IncompatibleBindGroup(alloc::boxed::Box<super::bind::BinderError>)`
- `VertexBeyondLimit{ last_vertex: u64, vertex_limit: u64, slot: u32 }`
- `InstanceBeyondLimit{ last_instance: u64, instance_limit: u64, slot: u32 }`
- `IndexBeyondLimit{ last_index: u64, index_limit: u64 }`
- `UnmatchedStripIndexFormat{ pipeline: crate::ResourceErrorIdent, strip_index_format: Option<wgt::IndexFormat>, buffer_format: wgt::IndexFormat }`
- `BindingSizeTooSmall(crate::LateMinBufferBindingSizeMismatch)`
- `WrongPipelineType{ wanted_mesh_pipeline: bool }`
- `InvalidGroupSize(crate::validation::InvalidWorkgroupSizeError)`
- `MeshPipelineMultiviewLimitsViolated{ highest_view_index: u32, max_multiviews: u32 }`
- `MissingImmediateData{ missing: naga::valid::ImmediateSlots }`
- `TooManyBindGroupsPlusVertexBuffers{ given: u32, limit: u32 }`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: Box<BinderError>) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: LateMinBufferBindingSizeMismatch) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: InvalidWorkgroupSizeError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::command::draw::Rect

*Struct*

**Generic Parameters:**
- T

**Fields:**
- `x: T`
- `y: T`
- `w: T`
- `h: T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::command::draw::RenderCommandError

*Enum*

Error encountered when encoding a render command.
This is the shared error set between render bundles and passes.

**Variants:**
- `BindGroupIndexOutOfRange(pass::BindGroupIndexOutOfRange)`
- `VertexBufferIndexOutOfRange{ index: u32, max: u32 }`
- `UnalignedVertexBuffer{ slot: u32, offset: u64 }`
- `UnalignedIndexBuffer{ offset: u64, alignment: usize }`
- `IncompatiblePipelineTargets(crate::device::RenderPassCompatibilityError)`
- `IncompatibleDepthAccess(crate::ResourceErrorIdent)`
- `IncompatibleStencilAccess(crate::ResourceErrorIdent)`
- `ResourceUsageCompatibility(crate::track::ResourceUsageCompatibilityError)`
- `DestroyedResource(crate::DestroyedResourceError)`
- `MissingBufferUsage(crate::MissingBufferUsageError)`
- `MissingTextureUsage(crate::MissingTextureUsageError)`
- `ImmediateData(crate::ImmediateUploadError)`
- `BindingError(crate::BindingError)`
- `InvalidViewportRectSize{ w: f32, h: f32, max: u32 }`
- `InvalidViewportRectPosition{ rect: Rect<f32>, min: f32, max: f32 }`
- `InvalidViewportDepth(f32, f32)`
- `InvalidScissorRect(Rect<u32>, wgt::Extent3d)`
- `Unimplemented(&'static str)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DestroyedResourceError) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: ImmediateUploadError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: crate::device::RenderPassCompatibilityError) -> Self`
- **From**
  - `fn from(source: MissingTextureUsageError) -> Self`
- **From**
  - `fn from(source: BindingError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingBufferUsageError) -> Self`



