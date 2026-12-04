**bevy_post_process > motion_blur > pipeline**

# Module: motion_blur::pipeline

## Contents

**Structs**

- [`MotionBlurPipeline`](#motionblurpipeline)
- [`MotionBlurPipelineId`](#motionblurpipelineid)
- [`MotionBlurPipelineKey`](#motionblurpipelinekey)

**Functions**

- [`init_motion_blur_pipeline`](#init_motion_blur_pipeline)

---

## bevy_post_process::motion_blur::pipeline::MotionBlurPipeline

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_post_process::motion_blur::pipeline::MotionBlurPipelineId

*Struct*

**Tuple Struct**: `(bevy_render::CachedRenderPipelineId)`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_post_process::motion_blur::pipeline::MotionBlurPipelineKey

*Struct*

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_post_process::motion_blur::pipeline::init_motion_blur_pipeline

*Function*

```rust
fn init_motion_blur_pipeline(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::renderer::RenderDevice>, fullscreen_shader: bevy_ecs::Res<bevy_core_pipeline::FullscreenShader>, asset_server: bevy_ecs::Res<bevy_asset::AssetServer>)
```



