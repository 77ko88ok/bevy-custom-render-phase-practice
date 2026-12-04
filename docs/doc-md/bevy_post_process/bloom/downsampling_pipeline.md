**bevy_post_process > bloom > downsampling_pipeline**

# Module: bloom::downsampling_pipeline

## Contents

**Structs**

- [`BloomDownsamplingPipeline`](#bloomdownsamplingpipeline)
- [`BloomDownsamplingPipelineIds`](#bloomdownsamplingpipelineids)
- [`BloomDownsamplingPipelineKeys`](#bloomdownsamplingpipelinekeys)
- [`BloomUniforms`](#bloomuniforms) - The uniform struct extracted from [`Bloom`] attached to a Camera.

---

## bevy_post_process::bloom::downsampling_pipeline::BloomDownsamplingPipeline

*Struct*

**Fields:**
- `bind_group_layout: BindGroupLayoutDescriptor` - Layout with a texture, a sampler, and uniforms
- `sampler: Sampler`
- `fullscreen_shader: bevy_core_pipeline::FullscreenShader` - The asset handle for the fullscreen vertex shader.
- `fragment_shader: bevy_asset::Handle<bevy_shader::Shader>` - The fragment shader asset handle.



## bevy_post_process::bloom::downsampling_pipeline::BloomDownsamplingPipelineIds

*Struct*

**Fields:**
- `main: CachedRenderPipelineId`
- `first: CachedRenderPipelineId`



## bevy_post_process::bloom::downsampling_pipeline::BloomDownsamplingPipelineKeys

*Struct*



## bevy_post_process::bloom::downsampling_pipeline::BloomUniforms

*Struct*

The uniform struct extracted from [`Bloom`] attached to a Camera.
Will be available for use in the Bloom shader.

**Fields:**
- `threshold_precomputations: bevy_math::Vec4`
- `viewport: bevy_math::Vec4`
- `scale: bevy_math::Vec2`
- `aspect: f32`



