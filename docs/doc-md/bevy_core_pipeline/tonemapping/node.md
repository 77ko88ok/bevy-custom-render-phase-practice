**bevy_core_pipeline > tonemapping > node**

# Module: tonemapping::node

## Contents

**Structs**

- [`TonemappingBindGroupCache`](#tonemappingbindgroupcache) - Cached bind group state for tonemapping.

**Functions**

- [`tonemapping`](#tonemapping)

---

## bevy_core_pipeline::tonemapping::node::TonemappingBindGroupCache

*Struct*

Cached bind group state for tonemapping.



## bevy_core_pipeline::tonemapping::node::tonemapping

*Function*

```rust
fn tonemapping(view: bevy_render::ViewQuery<(&bevy_render::camera::ExtractedCamera, &bevy_render::ViewUniformOffset, &bevy_render::ViewTarget, &crate::tonemapping::ViewTonemappingPipeline, &super::Tonemapping)>, pipeline_cache: Res<bevy_render::PipelineCache>, tonemapping_pipeline: Res<crate::tonemapping::TonemappingPipeline>, gpu_images: Res<bevy_render::render_asset::RenderAssets<bevy_render::GpuImage>>, fallback_image: Res<bevy_render::FallbackImage>, view_uniforms: Res<bevy_render::ViewUniforms>, tonemapping_luts: Res<crate::tonemapping::TonemappingLuts>, cache: Local<TonemappingBindGroupCache>, ctx: bevy_render::RenderContext)
```



