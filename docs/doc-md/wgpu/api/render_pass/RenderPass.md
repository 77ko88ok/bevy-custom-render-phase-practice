**wgpu > api > render_pass > RenderPass**

# Module: api::render_pass::RenderPass

## Contents

**Functions**

- [`begin_occlusion_query`](#begin_occlusion_query) - Start a occlusion query on this render pass. It can be ended with
- [`begin_pipeline_statistics_query`](#begin_pipeline_statistics_query) - Start a pipeline statistics query on this render pass. It can be ended with
- [`draw`](#draw) - Draws primitives from the active vertex buffer(s).
- [`draw_indexed`](#draw_indexed) - Draws indexed primitives using the active index buffer and the active vertex buffers.
- [`draw_mesh_tasks`](#draw_mesh_tasks) - Draws using a mesh pipeline.
- [`end_occlusion_query`](#end_occlusion_query) - End the occlusion query on this render pass. It can be started with
- [`end_pipeline_statistics_query`](#end_pipeline_statistics_query) - End the pipeline statistics query on this render pass. It can be started with
- [`execute_bundles`](#execute_bundles) - Execute a [render bundle][RenderBundle], which is a set of pre-recorded commands
- [`forget_lifetime`](#forget_lifetime) - Drops the lifetime relationship to the parent command encoder, making usage of
- [`map_buffer_on_submit`](#map_buffer_on_submit) - On submission, maps the buffer to host (CPU) memory, making it available
- [`set_bind_group`](#set_bind_group) - Sets the active bind group for a given bind group index. The bind group layout
- [`set_index_buffer`](#set_index_buffer) - Sets the active index buffer.
- [`set_vertex_buffer`](#set_vertex_buffer) - Assign a vertex buffer to a slot.
- [`set_viewport`](#set_viewport) - Sets the viewport used during the rasterization stage to linearly map

---

## wgpu::api::render_pass::RenderPass::begin_occlusion_query

*Function*

Start a occlusion query on this render pass. It can be ended with
[`end_occlusion_query`](Self::end_occlusion_query).
Occlusion queries may not be nested.

```rust
fn begin_occlusion_query(self: & mut Self, query_index: u32)
```



## wgpu::api::render_pass::RenderPass::begin_pipeline_statistics_query

*Function*

Start a pipeline statistics query on this render pass. It can be ended with
[`end_pipeline_statistics_query`](Self::end_pipeline_statistics_query).
Pipeline statistics queries may not be nested.

The amount of information collected by this query, and the space occupied in the query set,
is determined by the [`PipelineStatisticsTypes`] the query set was created with.
`query_index` is the index of the first query result slot that will be written to, and
`query_set` must have sufficient size to hold all results written starting at that slot.

```rust
fn begin_pipeline_statistics_query(self: & mut Self, query_set: &QuerySet, query_index: u32)
```



## wgpu::api::render_pass::RenderPass::draw

*Function*

Draws primitives from the active vertex buffer(s).

The active vertex buffer(s) can be set with [`RenderPass::set_vertex_buffer`].
This does not use an index buffer. If you need indexed drawing, see [`RenderPass::draw_indexed`]

Panics if `vertices` range is outside of the range of the vertices range of any set vertex buffer.

- `vertices`: The range of vertices to draw.
- `instances`: Range of instances to draw. Use `0..1` if instance buffers are not used.

E.g.of how its used internally
```rust ignore
for instance_id in instance_range {
    for vertex_id in vertex_range {
        let vertex = vertex[vertex_id];
        vertex_shader(vertex, vertex_id, instance_id);
    }
}
```

This drawing command uses the current render state, as set by preceding `set_*()` methods.
It is not affected by changes to the state that are performed after it is called.

```rust
fn draw(self: & mut Self, vertices: Range<u32>, instances: Range<u32>)
```



## wgpu::api::render_pass::RenderPass::draw_indexed

*Function*

Draws indexed primitives using the active index buffer and the active vertex buffers.

The active index buffer can be set with [`RenderPass::set_index_buffer`]
The active vertex buffers can be set with [`RenderPass::set_vertex_buffer`].

Panics if `indices` range is outside of the range of the indices range of the set index buffer.

- `indices`: The range of indices to draw.
- `base_vertex`: value added to each index value before indexing into the vertex buffers.
- `instances`: Range of instances to draw. Use `0..1` if instance buffers are not used.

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

This drawing command uses the current render state, as set by preceding `set_*()` methods.
It is not affected by changes to the state that are performed after it is called.

```rust
fn draw_indexed(self: & mut Self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>)
```



## wgpu::api::render_pass::RenderPass::draw_mesh_tasks

*Function*

Draws using a mesh pipeline.

The current pipeline must be a mesh pipeline.

If the current pipeline has a task shader, run it with an workgroup for
every `vec3<u32>(i, j, k)` where `i`, `j`, and `k` are between `0` and
`group_count_x`, `group_count_y`, and `group_count_z`. The invocation with
index zero in each group is responsible for determining the mesh shader dispatch.
Its return value indicates the number of workgroups of mesh shaders to invoke. It also
passes a payload value for them to consume. Because each task workgroup is essentially
a mesh shader draw call, mesh workgroups dispatched by different task workgroups
cannot interact in any way, and `workgroup_id` corresponds to its location in the
calling specific task shader's dispatch group.

If the current pipeline lacks a task shader, run its mesh shader with a
workgroup for every `vec3<u32>(i, j, k)` where `i`, `j`, and `k` are
between `0` and `group_count_x`, `group_count_y`, and `group_count_z`.

Each mesh shader workgroup outputs a set of vertices and indices for primitives.
The indices outputted correspond to the vertices outputted by that same workgroup;
there is no global vertex buffer. These primitives are passed to the rasterizer and
essentially treated like a vertex shader output, except that the mesh shader may
choose to cull specific primitives or pass per-primitive non-interpolated values
to the fragment shader. As such, each primitive is then rendered with the current
pipeline's fragment shader, if present. Otherwise, [No Color Output mode] is used.

[No Color Output mode]: https://www.w3.org/TR/webgpu/#no-color-output

```rust
fn draw_mesh_tasks(self: & mut Self, group_count_x: u32, group_count_y: u32, group_count_z: u32)
```



## wgpu::api::render_pass::RenderPass::end_occlusion_query

*Function*

End the occlusion query on this render pass. It can be started with
[`begin_occlusion_query`](Self::begin_occlusion_query).
Occlusion queries may not be nested.

```rust
fn end_occlusion_query(self: & mut Self)
```



## wgpu::api::render_pass::RenderPass::end_pipeline_statistics_query

*Function*

End the pipeline statistics query on this render pass. It can be started with
[`begin_pipeline_statistics_query`](Self::begin_pipeline_statistics_query).
Pipeline statistics queries may not be nested.

```rust
fn end_pipeline_statistics_query(self: & mut Self)
```



## wgpu::api::render_pass::RenderPass::execute_bundles

*Function*

Execute a [render bundle][RenderBundle], which is a set of pre-recorded commands
that can be run together.

Commands in the bundle do not inherit this render pass's current render state, and after the
bundle has executed, the state is **cleared** (reset to defaults, not the previous state).

```rust
fn execute_bundles<'a, I>(self: & mut Self, render_bundles: I)
```



## wgpu::api::render_pass::RenderPass::forget_lifetime

*Function*

Drops the lifetime relationship to the parent command encoder, making usage of
the encoder while this pass is recorded a run-time error instead.

Attention: As long as the render pass has not been ended, any mutating operation on the parent
command encoder will cause a run-time error and invalidate it!
By default, the lifetime constraint prevents this, but it can be useful
to handle this at run time, such as when storing the pass and encoder in the same
data structure.

This operation has no effect on pass recording.
It's a safe operation, since [`CommandEncoder`] is in a locked state as long as the pass is active
regardless of the lifetime constraint or its absence.

```rust
fn forget_lifetime(self: Self) -> RenderPass<'static>
```



## wgpu::api::render_pass::RenderPass::map_buffer_on_submit

*Function*

On submission, maps the buffer to host (CPU) memory, making it available
for reading or writing via [`get_mapped_range()`](Buffer::get_mapped_range).
The buffer becomes accessible once the `callback` is invoked with [`Ok`].

Use this when you need to submit work that uses the buffer before mapping it.
Because that submission must happen before calling `map_async`, this method
schedules the mapping for after submission, avoiding extra calls to
[`Buffer::map_async()`] or [`BufferSlice::map_async()`] and letting you start
the mapping from a more convenient place.

For the callback to run, either [`queue.submit(..)`][q::s], [`instance.poll_all(..)`][i::p_a],
or [`device.poll(..)`][d::p] must be called elsewhere in the runtime, possibly integrated
into an event loop or run on a separate thread.

The callback runs on the thread that first calls one of the above functions
after the GPU work completes. There are no restrictions on the code you can run
in the callback; however, on native the polling call will not return until the
callback finishes, so keep callbacks short (set flags, send messages, etc.).

While a buffer is mapped, it cannot be used by other commands; at any time,
either the GPU or the CPU has exclusive access to the buffer’s contents.

# Panics

- If `bounds` is outside the bounds of `buffer`.

# Panics During Submit

- If the buffer is already mapped.
- If the buffer’s [`BufferUsages`] do not allow the requested [`MapMode`].
- If `bounds` is outside of the bounds of `buffer`.
- If `bounds` does not start at a multiple of [`MAP_ALIGNMENT`].
- If `bounds` has a length that is not a multiple of 4.

[q::s]: Queue::submit
[i::p_a]: Instance::poll_all
[d::p]: Device::poll
[CEmbos]: CommandEncoder::map_buffer_on_submit
[CBmbos]: CommandBuffer::map_buffer_on_submit
[RPmbos]: RenderPass::map_buffer_on_submit
[CPmbos]: ComputePass::map_buffer_on_submit

```rust
fn map_buffer_on_submit<S, impl FnOnce(Result<(), BufferAsyncError>) + WasmNotSend + 'static>(self: &Self, buffer: &api::Buffer, mode: MapMode, bounds: S, callback: impl Trait)
```



## wgpu::api::render_pass::RenderPass::set_bind_group

*Function*

Sets the active bind group for a given bind group index. The bind group layout
in the active pipeline when any `draw_*()` method is called must match the layout of
this bind group.

If the bind group have dynamic offsets, provide them in binding order.
These offsets have to be aligned to [`Limits::min_uniform_buffer_offset_alignment`]
or [`Limits::min_storage_buffer_offset_alignment`] appropriately.

Subsequent draw calls’ shader executions will be able to access data in these bind groups.

```rust
fn set_bind_group<'a, BG>(self: & mut Self, index: u32, bind_group: BG, offsets: &[DynamicOffset])
```



## wgpu::api::render_pass::RenderPass::set_index_buffer

*Function*

Sets the active index buffer.

Subsequent calls to [`draw_indexed`](RenderPass::draw_indexed) on this [`RenderPass`] will
use `buffer` as the source index buffer.

# Panics

- If the buffer slice length is 0.

```rust
fn set_index_buffer(self: & mut Self, buffer_slice: BufferSlice, index_format: IndexFormat)
```



## wgpu::api::render_pass::RenderPass::set_vertex_buffer

*Function*

Assign a vertex buffer to a slot.

Subsequent calls to [`draw`] and [`draw_indexed`] on this
[`RenderPass`] will use `buffer` as one of the source vertex buffers.
The format of the data in the buffer is specified by the [`VertexBufferLayout`] in the
pipeline's [`VertexState`].

The `slot` refers to the index of the matching descriptor in
[`VertexState::buffers`].

[`draw`]: RenderPass::draw
[`draw_indexed`]: RenderPass::draw_indexed

# Panics

- If the buffer slice length is 0.

```rust
fn set_vertex_buffer<'b, B>(self: & mut Self, slot: u32, buffer_slice: B)
```



## wgpu::api::render_pass::RenderPass::set_viewport

*Function*

Sets the viewport used during the rasterization stage to linearly map
from [normalized device coordinates](https://www.w3.org/TR/webgpu/#ndc) to [viewport coordinates](https://www.w3.org/TR/webgpu/#viewport-coordinates).

Subsequent draw calls will only draw within this region.
If this method has not been called, the viewport defaults to the entire bounds of the render
targets.

```rust
fn set_viewport(self: & mut Self, x: f32, y: f32, w: f32, h: f32, min_depth: f32, max_depth: f32)
```



