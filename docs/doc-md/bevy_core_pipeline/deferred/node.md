**bevy_core_pipeline > deferred > node**

# Module: deferred::node

## Contents

**Functions**

- [`late_deferred_prepass`](#late_deferred_prepass)

---

## bevy_core_pipeline::deferred::node::late_deferred_prepass

*Function*

```rust
fn late_deferred_prepass(world: &World, view: bevy_render::ViewQuery<(&'static bevy_render::camera::ExtractedCamera, &'static bevy_render::view::ExtractedView, &'static bevy_render::view::ViewDepthStencilTexture, &'static crate::prepass::ViewPrepassTextures, Option<&'static bevy_camera::MainPassResolutionOverride>, Has<bevy_render::occlusion_culling::OcclusionCulling>, Has<bevy_render::view::NoIndirectDrawing>)>, opaque_deferred_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<super::Opaque3dDeferred>>, alpha_mask_deferred_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<super::AlphaMask3dDeferred>>, ctx: bevy_render::RenderContext)
```



