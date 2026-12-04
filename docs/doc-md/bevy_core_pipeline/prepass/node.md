**bevy_core_pipeline > prepass > node**

# Module: prepass::node

## Contents

**Functions**

- [`early_prepass`](#early_prepass)
- [`late_prepass`](#late_prepass)

---

## bevy_core_pipeline::prepass::node::early_prepass

*Function*

```rust
fn early_prepass(world: &World, view: bevy_render::ViewQuery<((&'static bevy_render::camera::ExtractedCamera, &'static bevy_render::ExtractedView, &'static bevy_render::ViewDepthStencilTexture, &'static super::ViewPrepassTextures, &'static bevy_render::ViewUniformOffset), (Option<&'static super::DeferredPrepass>, Option<&'static crate::prepass::background_motion_vectors::BackgroundMotionVectorsPipelineId>, Option<&'static crate::prepass::background_motion_vectors::BackgroundMotionVectorsBindGroup>, Option<&'static super::PreviousViewUniformOffset>, Option<&'static bevy_camera::MainPassResolutionOverride>), (Has<bevy_render::occlusion_culling::OcclusionCulling>, Has<bevy_render::NoIndirectDrawing>))>, opaque_prepass_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<super::Opaque3dPrepass>>, alpha_mask_prepass_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<super::AlphaMask3dPrepass>>, pipeline_cache: Res<bevy_render::PipelineCache>, ctx: bevy_render::RenderContext)
```



## bevy_core_pipeline::prepass::node::late_prepass

*Function*

```rust
fn late_prepass(world: &World, view: bevy_render::ViewQuery<((&'static bevy_render::camera::ExtractedCamera, &'static bevy_render::ExtractedView, &'static bevy_render::ViewDepthStencilTexture, &'static super::ViewPrepassTextures, &'static bevy_render::ViewUniformOffset), (Option<&'static super::DeferredPrepass>, Option<&'static crate::prepass::background_motion_vectors::BackgroundMotionVectorsPipelineId>, Option<&'static crate::prepass::background_motion_vectors::BackgroundMotionVectorsBindGroup>, Option<&'static super::PreviousViewUniformOffset>, Option<&'static bevy_camera::MainPassResolutionOverride>), (Has<bevy_render::occlusion_culling::OcclusionCulling>, Has<bevy_render::NoIndirectDrawing>))>, opaque_prepass_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<super::Opaque3dPrepass>>, alpha_mask_prepass_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<super::AlphaMask3dPrepass>>, pipeline_cache: Res<bevy_render::PipelineCache>, ctx: bevy_render::RenderContext)
```



