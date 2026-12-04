**wgpu > api > compute_pipeline**

# Module: api::compute_pipeline

## Contents

**Structs**

- [`ComputePipeline`](#computepipeline) - Handle to a compute pipeline.
- [`ComputePipelineDescriptor`](#computepipelinedescriptor) - Describes a compute pipeline.

---

## wgpu::api::compute_pipeline::ComputePipeline

*Struct*

Handle to a compute pipeline.

A `ComputePipeline` object represents a compute pipeline and its single shader stage.
It can be created with [`Device::create_compute_pipeline`].

Corresponds to [WebGPU `GPUComputePipeline`](https://gpuweb.github.io/gpuweb/#compute-pipeline).

**Methods:**

- `fn get_bind_group_layout(self: &Self, index: u32) -> BindGroupLayout` - Get an object representing the bind group layout at a given index.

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



## wgpu::api::compute_pipeline::ComputePipelineDescriptor

*Struct*

Describes a compute pipeline.

For use with [`Device::create_compute_pipeline`].

Corresponds to [WebGPU `GPUComputePipelineDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpucomputepipelinedescriptor).

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the pipeline. This will show up in graphics debuggers for easy identification.
- `layout: Option<&'a PipelineLayout>` - The layout of bind groups for this pipeline.
- `module: &'a ShaderModule` - The compiled shader module for this stage.
- `entry_point: Option<&'a str>` - The name of the entry point in the compiled shader to use.
- `compilation_options: PipelineCompilationOptions<'a>` - Advanced options for when this pipeline is compiled
- `cache: Option<&'a PipelineCache>` - The pipeline cache to use when creating this pipeline.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



