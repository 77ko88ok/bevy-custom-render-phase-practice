**bevy_render > render_phase > draw_state > TrackedRenderPass**

# Module: render_phase::draw_state::TrackedRenderPass

## Contents

**Functions**

- [`draw`](#draw) - Draws primitives from the active vertex buffer(s).
- [`draw_indexed`](#draw_indexed) - Draws indexed primitives using the active index buffer and the active vertex buffer(s).
- [`pop_debug_group`](#pop_debug_group) - End the current debug group.
- [`push_debug_group`](#push_debug_group) - Start a new debug group.
- [`set_index_buffer`](#set_index_buffer) - Sets the active index buffer.
- [`set_vertex_buffer`](#set_vertex_buffer) - Assign a vertex buffer to a slot.

---

## bevy_render::render_phase::draw_state::TrackedRenderPass::draw

*Function*

Draws primitives from the active vertex buffer(s).

The active vertex buffer(s) can be set with [`TrackedRenderPass::set_vertex_buffer`].

```rust
fn draw(self: & mut Self, vertices: Range<u32>, instances: Range<u32>)
```



## bevy_render::render_phase::draw_state::TrackedRenderPass::draw_indexed

*Function*

Draws indexed primitives using the active index buffer and the active vertex buffer(s).

The active index buffer can be set with [`TrackedRenderPass::set_index_buffer`], while the
active vertex buffer(s) can be set with [`TrackedRenderPass::set_vertex_buffer`].

```rust
fn draw_indexed(self: & mut Self, indices: Range<u32>, base_vertex: i32, instances: Range<u32>)
```



## bevy_render::render_phase::draw_state::TrackedRenderPass::pop_debug_group

*Function*

End the current debug group.

Subsequent render commands and debug markers are not grouped anymore in
this group, but in the previous one (if any) or the default top-level one
if the debug group was the last one on the stack.

Note that [`push_debug_group`] and [`pop_debug_group`] must always be called in pairs.

This is a GPU debugging feature. This has no effect on the rendering itself.

[`push_debug_group`]: TrackedRenderPass::push_debug_group
[`pop_debug_group`]: TrackedRenderPass::pop_debug_group

```rust
fn pop_debug_group(self: & mut Self)
```



## bevy_render::render_phase::draw_state::TrackedRenderPass::push_debug_group

*Function*

Start a new debug group.

Push a new debug group over the internal stack. Subsequent render commands and debug
markers are grouped into this new group, until [`pop_debug_group`] is called.

```
# fn example(mut pass: bevy_render::render_phase::TrackedRenderPass<'static>) {
pass.push_debug_group("Render the car");
// [setup pipeline etc...]
pass.draw(0..64, 0..1);
pass.pop_debug_group();
# }
```

Note that [`push_debug_group`] and [`pop_debug_group`] must always be called in pairs.

This is a GPU debugging feature. This has no effect on the rendering itself.

[`push_debug_group`]: TrackedRenderPass::push_debug_group
[`pop_debug_group`]: TrackedRenderPass::pop_debug_group

```rust
fn push_debug_group(self: & mut Self, label: &str)
```



## bevy_render::render_phase::draw_state::TrackedRenderPass::set_index_buffer

*Function*

Sets the active index buffer.

Subsequent calls to [`TrackedRenderPass::draw_indexed`] will use the buffer referenced by
`buffer_slice` as the source index buffer.

```rust
fn set_index_buffer(self: & mut Self, buffer_slice: BufferSlice<'a>, index_format: IndexFormat)
```



## bevy_render::render_phase::draw_state::TrackedRenderPass::set_vertex_buffer

*Function*

Assign a vertex buffer to a slot.

Subsequent calls to [`draw`] and [`draw_indexed`] on this
[`TrackedRenderPass`] will use `buffer` as one of the source vertex buffers.

The `slot_index` refers to the index of the matching descriptor in
[`VertexState::buffers`](crate::render_resource::VertexState::buffers).

[`draw`]: TrackedRenderPass::draw
[`draw_indexed`]: TrackedRenderPass::draw_indexed

```rust
fn set_vertex_buffer(self: & mut Self, slot_index: usize, buffer_slice: BufferSlice<'a>)
```



