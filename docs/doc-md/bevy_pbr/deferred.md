**bevy_pbr > deferred**

# Module: deferred

## Contents

**Structs**

- [`DeferredLightingLayout`](#deferredlightinglayout)
- [`DeferredLightingPipeline`](#deferredlightingpipeline)
- [`DeferredPbrLightingPlugin`](#deferredpbrlightingplugin)
- [`PbrDeferredLightingDepthId`](#pbrdeferredlightingdepthid) - Component with a `depth_id` for specifying which corresponding materials should be rendered by this specific PBR deferred lighting pass.
- [`SkipDeferredLighting`](#skipdeferredlighting) - Component to skip running the deferred lighting pass in [`deferred_lighting`] for a specific view.

**Functions**

- [`deferred_lighting`](#deferred_lighting)
- [`init_deferred_lighting_layout`](#init_deferred_lighting_layout)
- [`insert_deferred_lighting_pass_id_component`](#insert_deferred_lighting_pass_id_component)
- [`prepare_deferred_lighting_pipelines`](#prepare_deferred_lighting_pipelines)

**Constants**

- [`DEFAULT_PBR_DEFERRED_LIGHTING_PASS_ID`](#default_pbr_deferred_lighting_pass_id)

---

## bevy_pbr::deferred::DEFAULT_PBR_DEFERRED_LIGHTING_PASS_ID

*Constant*: `u8`



## bevy_pbr::deferred::DeferredLightingLayout

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::deferred::DeferredLightingPipeline

*Struct*

**Fields:**
- `pipeline_id: CachedRenderPipelineId`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::deferred::DeferredPbrLightingPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_pbr::deferred::PbrDeferredLightingDepthId

*Struct*

Component with a `depth_id` for specifying which corresponding materials should be rendered by this specific PBR deferred lighting pass.

Will be automatically added to entities with the [`DeferredPrepass`] component that don't already have a [`PbrDeferredLightingDepthId`].

**Methods:**

- `fn new(value: u8) -> PbrDeferredLightingDepthId`
- `fn set(self: & mut Self, value: u8)`
- `fn get(self: &Self) -> u8`

**Traits:** ShaderSize, Copy, SyncComponent

**Trait Implementations:**

- **ExtractComponent**
  - `fn extract_component(item: bevy_ecs::query::QueryItem<<Self as >::QueryData>) -> ::core::option::Option<<Self as >::Out>`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`



## bevy_pbr::deferred::SkipDeferredLighting

*Struct*

Component to skip running the deferred lighting pass in [`deferred_lighting`] for a specific view.

This works like [`crate::PbrPlugin::add_default_deferred_lighting_plugin`], but is per-view instead of global.

Useful for cases where you want to generate a gbuffer, but skip the built-in deferred lighting pass
to run your own custom lighting pass instead.

Insert this component in the render world only.

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::deferred::deferred_lighting

*Function*

```rust
fn deferred_lighting(view: bevy_render::ViewQuery<(&crate::MeshViewBindGroup, &bevy_render::ViewTarget, &bevy_core_pipeline::copy_lighting_id::DeferredLightingIdDepthTexture, &DeferredLightingPipeline)>, pipeline_cache: Res<PipelineCache>, deferred_lighting_layout: Res<DeferredLightingLayout>, deferred_lighting_pass_id: Res<bevy_render::ComponentUniforms<PbrDeferredLightingDepthId>>, ctx: bevy_render::RenderContext)
```



## bevy_pbr::deferred::init_deferred_lighting_layout

*Function*

```rust
fn init_deferred_lighting_layout(commands: Commands, mesh_pipeline: Res<crate::MeshPipeline>, asset_server: Res<bevy_asset::AssetServer>)
```



## bevy_pbr::deferred::insert_deferred_lighting_pass_id_component

*Function*

```rust
fn insert_deferred_lighting_pass_id_component(commands: Commands, views: Query<Entity, (With<bevy_core_pipeline::prepass::DeferredPrepass>, Without<PbrDeferredLightingDepthId>)>)
```



## bevy_pbr::deferred::prepare_deferred_lighting_pipelines

*Function*

```rust
fn prepare_deferred_lighting_pipelines(commands: Commands, pipeline_cache: Res<PipelineCache>, view_key_cache: Res<crate::ViewKeyCache>, pipelines: ResMut<SpecializedRenderPipelines<DeferredLightingLayout>>, deferred_lighting_layout: Res<DeferredLightingLayout>, cameras: Query<(Entity, &bevy_render::ExtractedView, Has<bevy_core_pipeline::prepass::DeferredPrepass>, Has<SkipDeferredLighting>), With<bevy_render::camera::ExtractedCamera>>)
```



