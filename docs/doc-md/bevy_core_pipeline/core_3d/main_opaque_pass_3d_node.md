**bevy_core_pipeline > core_3d > main_opaque_pass_3d_node**

# Module: core_3d::main_opaque_pass_3d_node

## Contents

**Functions**

- [`main_opaque_pass_3d`](#main_opaque_pass_3d)

---

## bevy_core_pipeline::core_3d::main_opaque_pass_3d_node::main_opaque_pass_3d

*Function*

```rust
fn main_opaque_pass_3d(world: &World, view: bevy_render::ViewQuery<(&bevy_render::camera::ExtractedCamera, &bevy_render::ExtractedView, &bevy_render::ViewTarget, &bevy_render::ViewDepthStencilTexture, Option<&crate::SkyboxPipelineId>, Option<&crate::SkyboxBindGroup>, &bevy_render::ViewUniformOffset, Option<&bevy_camera::MainPassResolutionOverride>)>, opaque_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<crate::core_3d::Opaque3d>>, alpha_mask_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<super::AlphaMask3d>>, pipeline_cache: Res<bevy_render::PipelineCache>, ctx: bevy_render::RenderContext)
```



