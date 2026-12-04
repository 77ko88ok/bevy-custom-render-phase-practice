**wgpu_types > vertex**

# Module: vertex

## Contents

**Structs**

- [`VertexAttribute`](#vertexattribute) - Vertex inputs (attributes) to shaders.

**Enums**

- [`VertexStepMode`](#vertexstepmode) - Whether a vertex buffer is indexed by vertex or by instance.

---

## wgpu_types::vertex::VertexAttribute

*Struct*

Vertex inputs (attributes) to shaders.

These are used to specify the individual attributes within a [`VertexBufferLayout`].
See its documentation for an example.

The [`vertex_attr_array!`] macro can help create these with appropriate offsets.

Corresponds to [WebGPU `GPUVertexAttribute`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuvertexattribute).

[`vertex_attr_array!`]: ../wgpu/macro.vertex_attr_array.html
[`VertexBufferLayout`]: ../wgpu/struct.VertexBufferLayout.html

**Fields:**
- `format: nt::VertexFormat` - Format of the input
- `offset: crate::BufferAddress` - Byte offset of the start of the input
- `shader_location: crate::ShaderLocation` - Location for this input. Must match the location in the shader.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::vertex::VertexStepMode

*Enum*

Whether a vertex buffer is indexed by vertex or by instance.

Consider a call to [`RenderPass::draw`] like this:

```ignore
render_pass.draw(vertices, instances)
```

where `vertices` is a `Range<u32>` of vertex indices, and
`instances` is a `Range<u32>` of instance indices.

For this call, `wgpu` invokes the vertex shader entry point once
for every possible `(v, i)` pair, where `v` is drawn from
`vertices` and `i` is drawn from `instances`. These invocations
may happen in any order, and will usually run in parallel.

Each vertex buffer has a step mode, established by the
[`step_mode`] field of its [`VertexBufferLayout`], given when the
pipeline was created. Buffers whose step mode is [`Vertex`] use
`v` as the index into their contents, whereas buffers whose step
mode is [`Instance`] use `i`. The indicated buffer element then
contributes zero or more attribute values for the `(v, i)` vertex
shader invocation to use, based on the [`VertexBufferLayout`]'s
[`attributes`] list.

You can visualize the results from all these vertex shader
invocations as a matrix with a row for each `i` from `instances`,
and with a column for each `v` from `vertices`. In one sense, `v`
and `i` are symmetrical: both are used to index vertex buffers and
provide attribute values.  But the key difference between `v` and
`i` is that line and triangle primitives are built from the values
of each row, along which `i` is constant and `v` varies, not the
columns.

An indexed draw call works similarly:

```ignore
render_pass.draw_indexed(indices, base_vertex, instances)
```

The only difference is that `v` values are drawn from the contents
of the index buffer&mdash;specifically, the subrange of the index
buffer given by `indices`&mdash;instead of simply being sequential
integers, as they are in a `draw` call.

A non-instanced call, where `instances` is `0..1`, is simply a
matrix with only one row.

Corresponds to [WebGPU `GPUVertexStepMode`](
https://gpuweb.github.io/gpuweb/#enumdef-gpuvertexstepmode).

[`RenderPass::draw`]: ../wgpu/struct.RenderPass.html#method.draw
[`VertexBufferLayout`]: ../wgpu/struct.VertexBufferLayout.html
[`step_mode`]: ../wgpu/struct.VertexBufferLayout.html#structfield.step_mode
[`attributes`]: ../wgpu/struct.VertexBufferLayout.html#structfield.attributes
[`Vertex`]: VertexStepMode::Vertex
[`Instance`]: VertexStepMode::Instance

**Variants:**
- `Vertex` - Vertex data is advanced every vertex.
- `Instance` - Vertex data is advanced every instance.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



