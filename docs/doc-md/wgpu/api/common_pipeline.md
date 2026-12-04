**wgpu > api > common_pipeline**

# Module: api::common_pipeline

## Contents

**Structs**

- [`PipelineCacheDescriptor`](#pipelinecachedescriptor) - Describes a pipeline cache, which allows reusing compilation work
- [`PipelineCompilationOptions`](#pipelinecompilationoptions) - Advanced options for use when a pipeline is compiled

---

## wgpu::api::common_pipeline::PipelineCacheDescriptor

*Struct*

Describes a pipeline cache, which allows reusing compilation work
between program runs.

For use with [`Device::create_pipeline_cache`].

This type is unique to the Rust API of `wgpu`.

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the pipeline cache. This might show up in some logs from `wgpu`
- `data: Option<&'a [u8]>` - The data used to initialise the cache initialise
- `fallback: bool` - Whether to create a cache without data when the provided data

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::common_pipeline::PipelineCompilationOptions

*Struct*

Advanced options for use when a pipeline is compiled

This implements `Default`, and for most users can be set to `Default::default()`

**Generic Parameters:**
- 'a

**Fields:**
- `constants: &'a [(&'a str, f64)]` - Specifies the values of pipeline-overridable constants in the shader module.
- `zero_initialize_workgroup_memory: bool` - Whether workgroup scoped memory will be initialized with zero values for this stage.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



