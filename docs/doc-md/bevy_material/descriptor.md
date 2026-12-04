**bevy_material > descriptor**

# Module: descriptor

## Contents

**Structs**

- [`BindGroupLayoutDescriptor`](#bindgrouplayoutdescriptor)
- [`CachedComputePipelineId`](#cachedcomputepipelineid) - Index of a cached compute pipeline in a `PipelineCache`.
- [`CachedRenderPipelineId`](#cachedrenderpipelineid) - Index of a cached render pipeline in a `PipelineCache`.
- [`ComputePipelineDescriptor`](#computepipelinedescriptor) - Describes a compute pipeline.
- [`FragmentState`](#fragmentstate) - Describes the fragment process in a render pipeline.
- [`MeshPipelineDescriptor`](#meshpipelinedescriptor) - Describes a Task and Mesh pipeline.
- [`MeshState`](#meshstate)
- [`NoFragmentStateError`](#nofragmentstateerror)
- [`RenderPipelineDescriptor`](#renderpipelinedescriptor) - Describes a render (graphics) pipeline.
- [`TaskState`](#taskstate)
- [`VertexState`](#vertexstate)

**Enums**

- [`PipelineDescriptor`](#pipelinedescriptor) - A descriptor for a [`Pipeline`](https://docs.rs/bevy/latest/bevy/render/render_resource/enum.Pipeline.html).

---

## bevy_material::descriptor::BindGroupLayoutDescriptor

*Struct*

**Fields:**
- `label: alloc::borrow::Cow<'static, str>` - Debug label of the bind group layout descriptor. This will show up in graphics debuggers for easy identification.
- `entries: Vec<wgpu_types::BindGroupLayoutEntry>`

**Methods:**

- `fn new<impl Into<Cow<'static, str>>>(label: impl Trait, entries: &[BindGroupLayoutEntry]) -> Self`

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_material::descriptor::CachedComputePipelineId

*Struct*

Index of a cached compute pipeline in a `PipelineCache`.

**Tuple Struct**: `()`

**Methods:**

- `fn new(id: usize) -> Self`
- `fn id(self: &Self) -> usize`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_material::descriptor::CachedRenderPipelineId

*Struct*

Index of a cached render pipeline in a `PipelineCache`.

**Tuple Struct**: `()`

**Methods:**

- `fn new(id: usize) -> Self`
- `fn id(self: &Self) -> usize`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## bevy_material::descriptor::ComputePipelineDescriptor

*Struct*

Describes a compute pipeline.

**Fields:**
- `label: Option<alloc::borrow::Cow<'static, str>>`
- `layout: Vec<BindGroupLayoutDescriptor>`
- `immediate_size: u32`
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The compiled shader module for this stage.
- `shader_defs: Vec<bevy_shader::ShaderDefVal>`
- `entry_point: Option<alloc::borrow::Cow<'static, str>>` - The name of the entry point in the compiled shader, or `None` if the default entry point
- `zero_initialize_workgroup_memory: bool` - Whether to zero-initialize workgroup memory by default. If you're not sure, set this to true.
- `constants: Vec<(alloc::borrow::Cow<'static, str>, f64)>` - Values for pipeline-overridable constants declared with `override` in the shader.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_material::descriptor::FragmentState

*Struct*

Describes the fragment process in a render pipeline.

**Fields:**
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The compiled shader module for this stage.
- `shader_defs: Vec<bevy_shader::ShaderDefVal>`
- `entry_point: Option<alloc::borrow::Cow<'static, str>>` - The name of the entry point in the compiled shader, or `None` if the default entry point
- `targets: Vec<Option<wgpu_types::ColorTargetState>>` - The color state of the render targets.
- `constants: Vec<(alloc::borrow::Cow<'static, str>, f64)>` - Values for pipeline-overridable constants declared with `override` in this shader stage.

**Methods:**

- `fn set_target(self: & mut Self, index: usize, target: ColorTargetState)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_material::descriptor::MeshPipelineDescriptor

*Struct*

Describes a Task and Mesh pipeline.

**Fields:**
- `label: Option<alloc::borrow::Cow<'static, str>>` - Debug label of the pipeline. This will show up in graphics debuggers for easy identification.
- `layout: Vec<BindGroupLayoutDescriptor>` - The layout of bind groups for this pipeline.
- `immediate_size: u32` - The immediate size for this pipeline.
- `task: Option<TaskState>` - The compiled task stage, its entry point, and the input buffers layout.
- `mesh: MeshState` - The compiled mesh stage, its entry point, and the input buffers layout.
- `primitive: wgpu_types::PrimitiveState` - The properties of the pipeline at the primitive assembly and rasterization level.
- `depth_stencil: Option<wgpu_types::DepthStencilState>` - The effect of draw calls on the depth and stencil aspects of the output target, if any.
- `multisample: wgpu_types::MultisampleState` - The multi-sampling properties of the pipeline.
- `fragment: Option<FragmentState>` - The compiled fragment stage, its entry point, and the color targets.
- `zero_initialize_workgroup_memory: bool`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_material::descriptor::MeshState

*Struct*

**Fields:**
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The compiled shader module for this stage.
- `shader_defs: Vec<bevy_shader::ShaderDefVal>`
- `entry_point: Option<alloc::borrow::Cow<'static, str>>` - The name of the entry point in the compiled shader, or `None` if the default entry point
- `constants: Vec<(alloc::borrow::Cow<'static, str>, f64)>` - Values for pipeline-overridable constants declared with `override` in this shader stage.

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_material::descriptor::NoFragmentStateError

*Struct*

**Unit Struct**

**Traits:** Error, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_material::descriptor::PipelineDescriptor

*Enum*

A descriptor for a [`Pipeline`](https://docs.rs/bevy/latest/bevy/render/render_resource/enum.Pipeline.html).

Used to store a heterogenous collection of render and compute pipeline descriptors together.

**Variants:**
- `RenderPipelineDescriptor(Box<RenderPipelineDescriptor>)`
- `ComputePipelineDescriptor(Box<ComputePipelineDescriptor>)`
- `MeshPipelineDescriptor(Box<MeshPipelineDescriptor>)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_material::descriptor::RenderPipelineDescriptor

*Struct*

Describes a render (graphics) pipeline.

**Fields:**
- `label: Option<alloc::borrow::Cow<'static, str>>` - Debug label of the pipeline. This will show up in graphics debuggers for easy identification.
- `layout: Vec<BindGroupLayoutDescriptor>` - The layout of bind groups for this pipeline.
- `immediate_size: u32` - The immediate size for this pipeline.
- `vertex: VertexState` - The compiled vertex stage, its entry point, and the input buffers layout.
- `primitive: wgpu_types::PrimitiveState` - The properties of the pipeline at the primitive assembly and rasterization level.
- `depth_stencil: Option<wgpu_types::DepthStencilState>` - The effect of draw calls on the depth and stencil aspects of the output target, if any.
- `multisample: wgpu_types::MultisampleState` - The multi-sampling properties of the pipeline.
- `fragment: Option<FragmentState>` - The compiled fragment stage, its entry point, and the color targets.
- `zero_initialize_workgroup_memory: bool` - Whether to zero-initialize workgroup memory by default. If you're not sure, set this to true.

**Methods:**

- `fn fragment_mut(self: & mut Self) -> Result<& mut FragmentState, NoFragmentStateError>`
- `fn set_layout(self: & mut Self, index: usize, layout: BindGroupLayoutDescriptor)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_material::descriptor::TaskState

*Struct*

**Fields:**
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The compiled shader module for this stage.
- `shader_defs: Vec<bevy_shader::ShaderDefVal>`
- `entry_point: Option<alloc::borrow::Cow<'static, str>>` - The name of the entry point in the compiled shader, or `None` if the default entry point
- `constants: Vec<(alloc::borrow::Cow<'static, str>, f64)>` - Values for pipeline-overridable constants declared with `override` in this shader stage.

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_material::descriptor::VertexState

*Struct*

**Fields:**
- `shader: bevy_asset::Handle<bevy_shader::Shader>` - The compiled shader module for this stage.
- `shader_defs: Vec<bevy_shader::ShaderDefVal>`
- `entry_point: Option<alloc::borrow::Cow<'static, str>>` - The name of the entry point in the compiled shader, or `None` if the default entry point
- `buffers: Vec<bevy_mesh::VertexBufferLayout>` - The format of any vertex buffers used with this pipeline.
- `constants: Vec<(alloc::borrow::Cow<'static, str>, f64)>` - Values for pipeline-overridable constants declared with `override` in this shader stage.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



