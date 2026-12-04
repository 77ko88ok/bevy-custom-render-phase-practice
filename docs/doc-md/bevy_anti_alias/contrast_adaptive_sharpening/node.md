**bevy_anti_alias > contrast_adaptive_sharpening > node**

# Module: contrast_adaptive_sharpening::node

## Contents

**Functions**

- [`cas`](#cas)

---

## bevy_anti_alias::contrast_adaptive_sharpening::node::cas

*Function*

```rust
fn cas(view: bevy_render::ViewQuery<(&bevy_render::ViewTarget, &crate::contrast_adaptive_sharpening::ViewCasPipeline, &bevy_render::DynamicUniformIndex<super::CasUniform>), With<bevy_render::ExtractedView>>, sharpening_pipeline: Res<super::CasPipeline>, pipeline_cache: Res<bevy_render::PipelineCache>, uniforms: Res<bevy_render::ComponentUniforms<super::CasUniform>>, ctx: bevy_render::RenderContext, cached_bind_group: Local<Option<(bevy_render::BufferId, bevy_render::TextureViewId, bevy_render::BindGroup)>>)
```



