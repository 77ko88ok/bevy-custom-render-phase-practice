**bevy_post_process > bloom**

# Module: bloom

## Contents

**Structs**

- [`BloomBindGroups`](#bloombindgroups)
- [`BloomPlugin`](#bloomplugin)
- [`BloomTexture`](#bloomtexture)

**Functions**

- [`bloom`](#bloom)

---

## bevy_post_process::bloom::BloomBindGroups

*Struct*

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_post_process::bloom::BloomPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_post_process::bloom::BloomTexture

*Struct*

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_post_process::bloom::bloom

*Function*

```rust
fn bloom(view: bevy_render::ViewQuery<(&bevy_render::camera::ExtractedCamera, &bevy_render::view::ViewTarget, &BloomTexture, &BloomBindGroups, &bevy_render::DynamicUniformIndex<downsampling_pipeline::BloomUniforms>, &Bloom, &upsampling_pipeline::UpsamplingPipelineIds, &downsampling_pipeline::BloomDownsamplingPipelineIds)>, downsampling_pipeline_res: Res<downsampling_pipeline::BloomDownsamplingPipeline>, pipeline_cache: Res<PipelineCache>, uniforms: Res<bevy_render::ComponentUniforms<downsampling_pipeline::BloomUniforms>>, ctx: bevy_render::RenderContext)
```



