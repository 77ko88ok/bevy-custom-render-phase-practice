**wgpu > api > render_bundle_encoder > RenderBundleEncoder**

# Module: api::render_bundle_encoder::RenderBundleEncoder

## Contents

**Functions**

- [`draw`](#draw) - Draws primitives from the active vertex buffer(s).
- [`draw_indexed`](#draw_indexed) - Draws indexed primitives using the active index buffer and the active vertex buffer(s).
- [`finish`](#finish) - Finishes recording and returns a [`RenderBundle`] that can be executed in other render passes.
- [`set_index_buffer`](#set_index_buffer) - Sets the active index buffer.
- [`set_vertex_buffer`](#set_vertex_buffer) - Assign a vertex buffer to a slot.

---

## wgpu::api::render_bundle_encoder::RenderBundleEncoder::draw

*Function*

Draws primitives from the active vertex buffer(s).

The active vertex buffers can be set with [`RenderBundleEncoder::set_vertex_buffer`].
Does not use an Index Buffer. If you need this see [`RenderBundleEncoder::draw_indexed`]

Panics if vertices Range is outside of the range of the vertices range of any set vertex buffer.

vertices: The range of vertices to draw.
instances: Range of Instances to draw. Use 0..1 if instance buffers are not used.
E.g.of how its used internally
```rust ignore
for instance_id in instance_range {
    for vertex_id in vertex_range {
        let vertex = vertex[vertex_id];
        vertex_shader(vertex, vertex_id, instance_id);
    }
}
```

```rust
fn draw(self: & mut Self, vertices: Range<u32>, instances: Range<u32>)
```



## wgpu::api::render_bundle_encoder::RenderBundleEncoder::draw_indexed

*Function*

Draws indexed primitives using the active index buffer and the active vertex buffer(s).

The active index buffer can be set with [`RenderBundleEncoder::set_index_buffer`].
The active vertex buffer(s) can be set with [`RenderBundleEncoder::set_vertex_buffer`].

Panics if indices Range is outside of the range of the indices range of any set index buffer.

indices: The range of indices to draw.
base_vertex: value added to each index value before indexing into the vertex buffers.
instances: Range of Instances to draw. Use 0..1 if instance buffers are not used.
E.g.of how its used internally
```rust ignore
for instance_id in instance_range {
    for index_index in index_range {
        let vertex_id = index_buffer[index_index];
        let adjusted_vertex_id = vertex_id + base_vertex;
        let vertex = vertex[adjusted_vertex_id];
        vertex_shader(vertex, adjusted_vertex_id, instance_id);
    }
}
```

```rust
fn draw_indexed(self: & mut Self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>)
```



## wgpu::api::render_bundle_encoder::RenderBundleEncoder::finish

*Function*

Finishes recording and returns a [`RenderBundle`] that can be executed in other render passes.

```rust
fn finish(self: Self, desc: &RenderBundleDescriptor) -> RenderBundle
```



## wgpu::api::render_bundle_encoder::RenderBundleEncoder::set_index_buffer

*Function*

Sets the active index buffer.

Subsequent calls to [`draw_indexed`](RenderBundleEncoder::draw_indexed) on this [`RenderBundleEncoder`] will
use `buffer` as the source index buffer.

# Panics

- If the buffer slice length is 0.

```rust
fn set_index_buffer(self: & mut Self, buffer_slice: BufferSlice<'a>, index_format: IndexFormat)
```



## wgpu::api::render_bundle_encoder::RenderBundleEncoder::set_vertex_buffer

*Function*

Assign a vertex buffer to a slot.

Subsequent calls to [`draw`] and [`draw_indexed`] on this
[`RenderBundleEncoder`] will use `buffer` as one of the source vertex buffers.

The `slot` refers to the index of the matching descriptor in
[`VertexState::buffers`].

[`draw`]: RenderBundleEncoder::draw
[`draw_indexed`]: RenderBundleEncoder::draw_indexed

# Panics

- If the buffer slice length is 0.

```rust
fn set_vertex_buffer<'b, B>(self: & mut Self, slot: u32, buffer_slice: B)
```



