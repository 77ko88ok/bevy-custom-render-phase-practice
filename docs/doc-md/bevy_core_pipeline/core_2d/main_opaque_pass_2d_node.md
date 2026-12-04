**bevy_core_pipeline > core_2d > main_opaque_pass_2d_node**

# Module: core_2d::main_opaque_pass_2d_node

## Contents

**Functions**

- [`main_opaque_pass_2d`](#main_opaque_pass_2d)

---

## bevy_core_pipeline::core_2d::main_opaque_pass_2d_node::main_opaque_pass_2d

*Function*

```rust
fn main_opaque_pass_2d(world: &World, view: bevy_render::ViewQuery<(&bevy_render::camera::ExtractedCamera, &bevy_render::ExtractedView, &bevy_render::ViewTarget, &bevy_render::ViewDepthStencilTexture)>, opaque_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<crate::core_2d::Opaque2d>>, alpha_mask_phases: Res<bevy_render::render_phase::ViewBinnedRenderPhases<super::AlphaMask2d>>, ctx: bevy_render::RenderContext)
```



