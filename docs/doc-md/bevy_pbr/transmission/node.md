**bevy_pbr > transmission > node**

# Module: transmission::node

## Contents

**Functions**

- [`main_transmissive_pass_3d`](#main_transmissive_pass_3d)

---

## bevy_pbr::transmission::node::main_transmissive_pass_3d

*Function*

```rust
fn main_transmissive_pass_3d(world: &World, view: bevy_render::ViewQuery<(&bevy_render::camera::ExtractedCamera, &bevy_render::ExtractedView, &crate::ScreenSpaceTransmission, &bevy_render::ViewTarget, Option<&crate::ViewTransmissionTexture>, &bevy_render::ViewDepthStencilTexture, Option<&bevy_camera::MainPassResolutionOverride>)>, transmissive_phases: Res<bevy_render::render_phase::ViewSortedRenderPhases<crate::Transmissive3d>>, ctx: bevy_render::RenderContext)
```



