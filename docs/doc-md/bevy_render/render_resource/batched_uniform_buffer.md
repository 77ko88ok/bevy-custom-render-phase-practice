**bevy_render > render_resource > batched_uniform_buffer**

# Module: render_resource::batched_uniform_buffer

## Contents

**Structs**

- [`BatchedUniformBuffer`](#batcheduniformbuffer) - Similar to [`DynamicUniformBuffer`], except every N elements (depending on size)

---

## bevy_render::render_resource::batched_uniform_buffer::BatchedUniformBuffer

*Struct*

Similar to [`DynamicUniformBuffer`], except every N elements (depending on size)
are grouped into a batch as an `array<T, N>` in WGSL.

This reduces the number of rebindings required due to having to pass dynamic
offsets to bind group commands, and if indices into the array can be passed
in via other means, it enables batching of draw commands.

**Generic Parameters:**
- T



