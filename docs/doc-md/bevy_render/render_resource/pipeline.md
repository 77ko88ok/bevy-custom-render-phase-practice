**bevy_render > render_resource > pipeline**

# Module: render_resource::pipeline

## Contents

**Structs**

- [`ComputePipeline`](#computepipeline) - A [`ComputePipeline`] represents a compute pipeline and its single shader stage.
- [`ComputePipelineId`](#computepipelineid) - Globally unique 32-bit id, guaranteed via atomics on a static global.
- [`RenderPipeline`](#renderpipeline) - A [`RenderPipeline`] represents a graphics pipeline and its stages (shaders), bindings and vertex buffers.
- [`RenderPipelineId`](#renderpipelineid) - Globally unique 32-bit id, guaranteed via atomics on a static global.

---

## bevy_render::render_resource::pipeline::ComputePipeline

*Struct*

A [`ComputePipeline`] represents a compute pipeline and its single shader stage.

May be converted from and dereferences to a wgpu [`ComputePipeline`](wgpu::ComputePipeline).
Can be created via [`RenderDevice::create_compute_pipeline`](crate::renderer::RenderDevice::create_compute_pipeline).

**Methods:**

- `fn id(self: &Self) -> ComputePipelineId` - Returns the [`ComputePipelineId`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Specializable**
  - `fn queue(pipeline_cache: &PipelineCache, descriptor: <Self as >::Descriptor) -> <Self as >::CachedId`
  - `fn get_descriptor(pipeline_cache: &PipelineCache, id: CachedComputePipelineId) -> &<Self as >::Descriptor`
- **From**
  - `fn from(value: wgpu::ComputePipeline) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::render_resource::pipeline::ComputePipelineId

*Struct*

Globally unique 32-bit id, guaranteed via atomics on a static global.

Note that this means the id space is process-wide, as such it may potentially be exhausted
by a combination of long-running processes and multiple bevy `World`s, at which point we panic.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new id via fetch_add atomic on a static global.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(value: ::core::num::NonZero<u32>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## bevy_render::render_resource::pipeline::RenderPipeline

*Struct*

A [`RenderPipeline`] represents a graphics pipeline and its stages (shaders), bindings and vertex buffers.

May be converted from and dereferences to a wgpu [`RenderPipeline`](wgpu::RenderPipeline).
Can be created via [`RenderDevice::create_render_pipeline`](crate::renderer::RenderDevice::create_render_pipeline).

**Methods:**

- `fn id(self: &Self) -> RenderPipelineId`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Specializable**
  - `fn queue(pipeline_cache: &PipelineCache, descriptor: <Self as >::Descriptor) -> <Self as >::CachedId`
  - `fn get_descriptor(pipeline_cache: &PipelineCache, id: CachedRenderPipelineId) -> &<Self as >::Descriptor`
- **From**
  - `fn from(value: wgpu::RenderPipeline) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::render_resource::pipeline::RenderPipelineId

*Struct*

Globally unique 32-bit id, guaranteed via atomics on a static global.

Note that this means the id space is process-wide, as such it may potentially be exhausted
by a combination of long-running processes and multiple bevy `World`s, at which point we panic.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new id via fetch_add atomic on a static global.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(value: ::core::num::NonZero<u32>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



