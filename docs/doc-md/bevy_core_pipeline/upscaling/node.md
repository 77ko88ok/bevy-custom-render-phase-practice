**bevy_core_pipeline > upscaling > node**

# Module: upscaling::node

## Contents

**Structs**

- [`UpscalingBindGroupCache`](#upscalingbindgroupcache)

**Functions**

- [`upscaling`](#upscaling)

---

## bevy_core_pipeline::upscaling::node::UpscalingBindGroupCache

*Struct*



## bevy_core_pipeline::upscaling::node::upscaling

*Function*

```rust
fn upscaling(view: bevy_render::ViewQuery<(&bevy_render::view::ViewTarget, &crate::upscaling::ViewUpscalingPipeline, Option<&bevy_render::camera::ExtractedCamera>)>, pipeline_cache: Res<bevy_render::PipelineCache>, blit_pipeline: Res<crate::blit::BlitPipeline>, clear_color_global: Res<bevy_camera::ClearColor>, cache: Local<UpscalingBindGroupCache>, ctx: bevy_render::RenderContext)
```



