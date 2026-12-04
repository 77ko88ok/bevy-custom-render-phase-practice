**wgpu > api > compute_pipeline > ComputePipeline**

# Module: api::compute_pipeline::ComputePipeline

## Contents

**Functions**

- [`get_bind_group_layout`](#get_bind_group_layout) - Get an object representing the bind group layout at a given index.

---

## wgpu::api::compute_pipeline::ComputePipeline::get_bind_group_layout

*Function*

Get an object representing the bind group layout at a given index.

If this pipeline was created with a [default layout][ComputePipelineDescriptor::layout],
then bind groups created with the returned `BindGroupLayout` can only be used with this
pipeline.

This method will raise a validation error if there is no bind group layout at `index`.

```rust
fn get_bind_group_layout(self: &Self, index: u32) -> BindGroupLayout
```



