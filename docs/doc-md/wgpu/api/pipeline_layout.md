**wgpu > api > pipeline_layout**

# Module: api::pipeline_layout

## Contents

**Structs**

- [`PipelineLayout`](#pipelinelayout) - Handle to a pipeline layout.
- [`PipelineLayoutDescriptor`](#pipelinelayoutdescriptor) - Describes a [`PipelineLayout`].

---

## wgpu::api::pipeline_layout::PipelineLayout

*Struct*

Handle to a pipeline layout.

A `PipelineLayout` object describes the available binding groups of a pipeline.
It can be created with [`Device::create_pipeline_layout`].

Corresponds to [WebGPU `GPUPipelineLayout`](https://gpuweb.github.io/gpuweb/#gpupipelinelayout).

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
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



## wgpu::api::pipeline_layout::PipelineLayoutDescriptor

*Struct*

Describes a [`PipelineLayout`].

For use with [`Device::create_pipeline_layout`].

Corresponds to [WebGPU `GPUPipelineLayoutDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpupipelinelayoutdescriptor).

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the pipeline layout. This will show up in graphics debuggers for easy identification.
- `bind_group_layouts: &'a [Option<&'a BindGroupLayout>]` - Bind groups that this pipeline uses. The first entry will provide all the bindings for
- `immediate_size: u32` - The number of bytes of immediate data that are allocated for use

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



