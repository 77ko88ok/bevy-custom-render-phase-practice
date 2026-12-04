**wgpu > api > render_pipeline**

# Module: api::render_pipeline

## Contents

**Structs**

- [`FragmentState`](#fragmentstate) - Describes the fragment processing in a render pipeline.
- [`MeshPipelineDescriptor`](#meshpipelinedescriptor) - Describes a mesh shader (graphics) pipeline.
- [`MeshState`](#meshstate) - Describes the mesh shader stage in a mesh shader pipeline.
- [`RenderPipeline`](#renderpipeline) - Handle to a rendering (graphics) pipeline.
- [`RenderPipelineDescriptor`](#renderpipelinedescriptor) - Describes a render (graphics) pipeline.
- [`TaskState`](#taskstate) - Describes the task shader stage in a mesh shader pipeline.
- [`VertexBufferLayout`](#vertexbufferlayout) - Specifies an interpretation of the bytes of a vertex buffer as vertex attributes.
- [`VertexState`](#vertexstate) - Describes the vertex processing in a render pipeline.

---

## wgpu::api::render_pipeline::FragmentState

*Struct*

Describes the fragment processing in a render pipeline.

For use in [`RenderPipelineDescriptor`].

Corresponds to [WebGPU `GPUFragmentState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpufragmentstate).

**Generic Parameters:**
- 'a

**Fields:**
- `module: &'a ShaderModule` - The compiled shader module for this stage.
- `entry_point: Option<&'a str>` - The name of the entry point in the compiled shader to use.
- `compilation_options: PipelineCompilationOptions<'a>` - Advanced options for when this pipeline is compiled
- `targets: &'a [Option<ColorTargetState>]` - The color state of the render targets.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::render_pipeline::MeshPipelineDescriptor

*Struct*

Describes a mesh shader (graphics) pipeline.

For use with [`Device::create_mesh_pipeline`]. A mesh pipeline is very much
like a render pipeline, except that instead of [`RenderPass::draw`] it is
invoked with [`RenderPass::draw_mesh_tasks`], and instead of a vertex shader
and a fragment shader:

- [`task`] specifies an optional task shader entry point, which determines how
  many groups of mesh shaders to dispatch.

- [`mesh`] specifies a mesh shader entry point, which generates groups of
  primitives to draw

- [`fragment`] specifies as fragment shader for drawing those primitives,
  just like in an ordinary render pipeline.

The key difference is that, whereas a vertex shader is invoked on the
elements of vertex buffers, the task shader gets to decide how many mesh
shader workgroups to make, and then each mesh shader workgroup gets to
decide which primitives it wants to generate, and what their vertex
attributes are. Task and mesh shaders can use whatever they please as
inputs, like a compute shader. However, they cannot use specialized vertex
or index buffers.

A mesh pipeline is invoked by [`RenderPass::draw_mesh_tasks`], which looks
like a compute shader dispatch with [`ComputePass::dispatch_workgroups`]:
you pass `x`, `y`, and `z` values indicating the number of task shaders to
invoke in parallel. The output value of the first thread in a task shader
workgroup determines how many mesh workgroups should be dispatched from there.
Those mesh workgroups also get a special payload passed from the task shader.

If the task shader is omitted, then the (`x`, `y`, `z`) parameters to
`draw_mesh_tasks` are used to decide how many invocations of the mesh shader
to invoke directly, without a task payload.

[vertex formats]: wgpu_types::VertexFormat
[`task`]: Self::task
[`mesh`]: Self::mesh
[`fragment`]: Self::fragment

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the pipeline. This will show up in graphics debuggers for easy identification.
- `layout: Option<&'a PipelineLayout>` - The layout of bind groups for this pipeline.
- `task: Option<TaskState<'a>>` - The mesh pipeline's task shader.
- `mesh: MeshState<'a>` - The compiled mesh stage and its entry point
- `primitive: PrimitiveState` - The properties of the pipeline at the primitive assembly and rasterization level.
- `depth_stencil: Option<DepthStencilState>` - The effect of draw calls on the depth and stencil aspects of the output target, if any.
- `multisample: MultisampleState` - The multi-sampling properties of the pipeline.
- `fragment: Option<FragmentState<'a>>` - The compiled fragment stage, its entry point, and the color targets.
- `multiview: Option<core::num::NonZeroU32>` - If the pipeline will be used with a multiview render pass, this indicates how many array
- `cache: Option<&'a PipelineCache>` - The pipeline cache to use when creating this pipeline.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::render_pipeline::MeshState

*Struct*

Describes the mesh shader stage in a mesh shader pipeline.

For use in [`MeshPipelineDescriptor`]

**Generic Parameters:**
- 'a

**Fields:**
- `module: &'a ShaderModule` - The compiled shader module for this stage.
- `entry_point: Option<&'a str>` - The name of the entry point in the compiled shader to use.
- `compilation_options: PipelineCompilationOptions<'a>` - Advanced options for when this pipeline is compiled

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::render_pipeline::RenderPipeline

*Struct*

Handle to a rendering (graphics) pipeline.

A `RenderPipeline` object represents a graphics pipeline and its stages, bindings, vertex
buffers and targets. It can be created with [`Device::create_render_pipeline`].

Corresponds to [WebGPU `GPURenderPipeline`](https://gpuweb.github.io/gpuweb/#render-pipeline).

**Methods:**

- `fn get_bind_group_layout(self: &Self, index: u32) -> BindGroupLayout` - Get an object representing the bind group layout at a given index.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`



## wgpu::api::render_pipeline::RenderPipelineDescriptor

*Struct*

Describes a render (graphics) pipeline.

For use with [`Device::create_render_pipeline`].

Corresponds to [WebGPU `GPURenderPipelineDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpurenderpipelinedescriptor).

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the pipeline. This will show up in graphics debuggers for easy identification.
- `layout: Option<&'a PipelineLayout>` - The layout of bind groups for this pipeline.
- `vertex: VertexState<'a>` - The compiled vertex stage, its entry point, and the input buffers layout.
- `primitive: PrimitiveState` - The properties of the pipeline at the primitive assembly and rasterization level.
- `depth_stencil: Option<DepthStencilState>` - The effect of draw calls on the depth and stencil aspects of the output target, if any.
- `multisample: MultisampleState` - The multi-sampling properties of the pipeline.
- `fragment: Option<FragmentState<'a>>` - The compiled fragment stage, its entry point, and the color targets.
- `multiview_mask: Option<core::num::NonZeroU32>` - If the pipeline will be used with a multiview render pass, this indicates what multiview
- `cache: Option<&'a PipelineCache>` - The pipeline cache to use when creating this pipeline.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::render_pipeline::TaskState

*Struct*

Describes the task shader stage in a mesh shader pipeline.

For use in [`MeshPipelineDescriptor`]

**Generic Parameters:**
- 'a

**Fields:**
- `module: &'a ShaderModule` - The compiled shader module for this stage.
- `entry_point: Option<&'a str>` - The name of the task shader entry point in the shader module to use.
- `compilation_options: PipelineCompilationOptions<'a>` - Advanced options for when this pipeline is compiled.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::render_pipeline::VertexBufferLayout

*Struct*

Specifies an interpretation of the bytes of a vertex buffer as vertex attributes.

Use this in a [`RenderPipelineDescriptor`] to describe the format of the vertex buffers that
are passed to [`RenderPass::set_vertex_buffer()`].

Corresponds to [WebGPU `GPUVertexBufferLayout`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuvertexbufferlayout).

# Example

The following example defines a `struct` with three fields,
and a [`VertexBufferLayout`] that contains [`VertexAttribute`]s for each field,
using the [`vertex_attr_array!`] macro to compute attribute offsets:

```
#[repr(C, packed)]
struct Vertex {
    foo: [f32; 2],
    bar: f32,
    baz: [u16; 4],
}

impl Vertex {
    /// Layout to use with a buffer whose contents are a `[Vertex]`.
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Self>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![
            0 => Float32x2,
            1 => Float32,
            2 => Uint16x4,
        ],
    };
}

# assert_eq!(Vertex::LAYOUT.attributes[2].offset, Vertex::LAYOUT.array_stride - 2 * 4);

**Generic Parameters:**
- 'a

**Fields:**
- `array_stride: BufferAddress` - The stride, in bytes, between elements of this buffer (between vertices).
- `step_mode: VertexStepMode` - How often this vertex buffer is "stepped" forward.
- `attributes: &'a [VertexAttribute]` - The list of attributes which comprise a single vertex.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu::api::render_pipeline::VertexState

*Struct*

Describes the vertex processing in a render pipeline.

For use in [`RenderPipelineDescriptor`].

Corresponds to [WebGPU `GPUVertexState`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuvertexstate).

**Generic Parameters:**
- 'a

**Fields:**
- `module: &'a ShaderModule` - The compiled shader module for this stage.
- `entry_point: Option<&'a str>` - The name of the entry point in the compiled shader to use.
- `compilation_options: PipelineCompilationOptions<'a>` - Advanced options for when this pipeline is compiled
- `buffers: &'a [Option<VertexBufferLayout<'a>>]` - The format of any vertex buffers used with this pipeline via

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



