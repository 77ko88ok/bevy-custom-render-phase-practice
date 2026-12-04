**bevy_core_pipeline > deferred > copy_lighting_id**

# Module: deferred::copy_lighting_id

## Contents

**Structs**

- [`CopyDeferredLightingIdPipeline`](#copydeferredlightingidpipeline)
- [`CopyDeferredLightingIdPlugin`](#copydeferredlightingidplugin)
- [`DeferredLightingIdDepthTexture`](#deferredlightingiddepthtexture)

**Functions**

- [`copy_deferred_lighting_id`](#copy_deferred_lighting_id)
- [`init_copy_deferred_lighting_id_pipeline`](#init_copy_deferred_lighting_id_pipeline)

---

## bevy_core_pipeline::deferred::copy_lighting_id::CopyDeferredLightingIdPipeline

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::deferred::copy_lighting_id::CopyDeferredLightingIdPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_core_pipeline::deferred::copy_lighting_id::DeferredLightingIdDepthTexture

*Struct*

**Fields:**
- `texture: bevy_render::CachedTexture`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::deferred::copy_lighting_id::copy_deferred_lighting_id

*Function*

```rust
fn copy_deferred_lighting_id(view: bevy_render::renderer::ViewQuery<(&bevy_render::view::ViewTarget, &crate::ViewPrepassTextures, &DeferredLightingIdDepthTexture)>, copy_pipeline: Res<CopyDeferredLightingIdPipeline>, pipeline_cache: Res<PipelineCache>, ctx: bevy_render::renderer::RenderContext)
```



## bevy_core_pipeline::deferred::copy_lighting_id::init_copy_deferred_lighting_id_pipeline

*Function*

```rust
fn init_copy_deferred_lighting_id_pipeline(commands: Commands, fullscreen_shader: Res<crate::FullscreenShader>, asset_server: Res<bevy_asset::AssetServer>, pipeline_cache: Res<PipelineCache>)
```



