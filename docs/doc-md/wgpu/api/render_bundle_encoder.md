**wgpu > api > render_bundle_encoder**

# Module: api::render_bundle_encoder

## Contents

**Structs**

- [`RenderBundleEncoder`](#renderbundleencoder) - Encodes a series of GPU operations into a reusable "render bundle".
- [`RenderBundleEncoderDescriptor`](#renderbundleencoderdescriptor) - Describes a [`RenderBundleEncoder`].

---

## wgpu::api::render_bundle_encoder::RenderBundleEncoder

*Struct*

Encodes a series of GPU operations into a reusable "render bundle".

It only supports a handful of render commands, but it makes them reusable.
It can be created with [`Device::create_render_bundle_encoder`].
It can be executed onto a [`CommandEncoder`] using [`RenderPass::execute_bundles`].

Executing a [`RenderBundle`] is often more efficient than issuing the underlying commands
manually.

Corresponds to [WebGPU `GPURenderBundleEncoder`](
https://gpuweb.github.io/gpuweb/#gpurenderbundleencoder).

**Generic Parameters:**
- 'a

**Methods:**

- `fn finish(self: Self, desc: &RenderBundleDescriptor) -> RenderBundle` - Finishes recording and returns a [`RenderBundle`] that can be executed in other render passes.
- `fn set_bind_group<'b, BG>(self: & mut Self, index: u32, bind_group: BG, offsets: &[DynamicOffset])` - Sets the active bind group for a given bind group index. The bind group layout
- `fn set_pipeline(self: & mut Self, pipeline: &'a RenderPipeline)` - Sets the active render pipeline.
- `fn set_index_buffer(self: & mut Self, buffer_slice: BufferSlice<'a>, index_format: IndexFormat)` - Sets the active index buffer.
- `fn set_vertex_buffer<'b, B>(self: & mut Self, slot: u32, buffer_slice: B)` - Assign a vertex buffer to a slot.
- `fn draw(self: & mut Self, vertices: Range<u32>, instances: Range<u32>)` - Draws primitives from the active vertex buffer(s).
- `fn draw_indexed(self: & mut Self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>)` - Draws indexed primitives using the active index buffer and the active vertex buffer(s).
- `fn draw_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: BufferAddress)` - Draws primitives from the active vertex buffer(s) based on the contents of the `indirect_buffer`.
- `fn draw_indexed_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: BufferAddress)` - Draws indexed primitives using the active index buffer and the active vertex buffers,
- `fn set_immediates(self: & mut Self, offset: u32, data: &[u8])` - Set immediate data for subsequent draw calls within the render bundle.

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **RenderEncoder**
  - `fn set_bind_group(self: & mut Self, index: u32, bind_group: Option<&'a BindGroup>, offsets: &[DynamicOffset])`
  - `fn set_pipeline(self: & mut Self, pipeline: &'a RenderPipeline)`
  - `fn set_index_buffer(self: & mut Self, buffer_slice: BufferSlice<'a>, index_format: IndexFormat)`
  - `fn set_vertex_buffer(self: & mut Self, slot: u32, buffer_slice: Option<BufferSlice<'a>>)`
  - `fn draw(self: & mut Self, vertices: Range<u32>, instances: Range<u32>)`
  - `fn draw_indexed(self: & mut Self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>)`
  - `fn draw_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: BufferAddress)`
  - `fn draw_indexed_indirect(self: & mut Self, indirect_buffer: &'a Buffer, indirect_offset: BufferAddress)`
  - `fn set_immediates(self: & mut Self, offset: u32, data: &[u8])`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`



## wgpu::api::render_bundle_encoder::RenderBundleEncoderDescriptor

*Struct*

Describes a [`RenderBundleEncoder`].

For use with [`Device::create_render_bundle_encoder`].

Corresponds to [WebGPU `GPURenderBundleEncoderDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpurenderbundleencoderdescriptor).

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the render bundle encoder. This will show up in graphics debuggers for easy identification.
- `color_formats: &'a [Option<TextureFormat>]` - The formats of the color attachments that this render bundle is capable to rendering to. This
- `depth_stencil: Option<RenderBundleDepthStencil>` - Information about the depth attachment that this render bundle is capable to rendering to. This
- `sample_count: u32` - Sample count this render bundle is capable of rendering to. This must match the pipelines and
- `multiview: Option<core::num::NonZeroU32>` - If this render bundle will rendering to multiple array layers in the attachments at the same time.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



