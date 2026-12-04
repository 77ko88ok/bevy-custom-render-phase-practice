**wgpu > util > encoder**

# Module: util::encoder

## Contents

**Traits**

- [`RenderEncoder`](#renderencoder) - Methods shared by [`RenderPass`] and [`RenderBundleEncoder`].

---

## wgpu::util::encoder::RenderEncoder

*Trait*

Methods shared by [`RenderPass`] and [`RenderBundleEncoder`].

**Methods:**

- `set_bind_group`: Sets the active bind group for a given bind group index. The bind group layout
- `set_pipeline`: Sets the active render pipeline.
- `set_index_buffer`: Sets the active index buffer.
- `set_vertex_buffer`: Assign a vertex buffer to a slot.
- `draw`: Draws primitives from the active vertex buffer(s).
- `draw_indexed`: Draws indexed primitives using the active index buffer and the active vertex buffers.
- `draw_indirect`: Draws primitives from the active vertex buffer(s) based on the contents of the `indirect_buffer`.
- `draw_indexed_indirect`: Draws indexed primitives using the active index buffer and the active vertex buffers,
- `set_immediates`: [`wgt::Features::IMMEDIATES`] must be enabled on the device in order to call this function.



