**bevy_core_pipeline > oit > resolve > node**

# Module: oit::resolve::node

## Contents

**Functions**

- [`oit_resolve`](#oit_resolve)

---

## bevy_core_pipeline::oit::resolve::node::oit_resolve

*Function*

```rust
fn oit_resolve(view: bevy_render::ViewQuery<(&bevy_render::camera::ExtractedCamera, &bevy_render::ViewTarget, &bevy_render::ViewUniformOffset, &super::OitResolvePipelineId, &bevy_render::ViewDepthStencilTexture, Option<&bevy_camera::MainPassResolutionOverride>, Has<crate::prepass::DepthPrepass>)>, resolve_pipeline: Option<Res<super::OitResolvePipeline>>, bind_group: Option<Res<super::OitResolveBindGroup>>, pipeline_cache: Res<bevy_render::PipelineCache>, ctx: bevy_render::RenderContext)
```



