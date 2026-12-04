**bevy_core_pipeline > oit > resolve**

# Module: oit::resolve

## Contents

**Modules**

- [`node`](#node) - Contains the render node used to run the resolve pass.

**Structs**

- [`OitResolveBindGroup`](#oitresolvebindgroup) - Bind group for the OIT resolve pass.
- [`OitResolvePipeline`](#oitresolvepipeline) - Bind group layouts used for the OIT resolve pass.
- [`OitResolvePipelineId`](#oitresolvepipelineid)
- [`OitResolvePipelineKey`](#oitresolvepipelinekey) - This key is used to cache the pipeline id and to specialize the render pipeline descriptor.
- [`OitResolvePlugin`](#oitresolveplugin) - Plugin needed to resolve the Order Independent Transparency (OIT) buffer to the screen.

**Functions**

- [`is_oit_supported`](#is_oit_supported)
- [`prepare_oit_resolve_bind_group`](#prepare_oit_resolve_bind_group)
- [`queue_oit_resolve_pipeline`](#queue_oit_resolve_pipeline)

**Constants**

- [`OIT_REQUIRED_STORAGE_BUFFERS`](#oit_required_storage_buffers) - Minimum required value of `wgpu::Limits::max_storage_buffers_per_shader_stage`.

---

## bevy_core_pipeline::oit::resolve::OIT_REQUIRED_STORAGE_BUFFERS

*Constant*: `u32`

Minimum required value of `wgpu::Limits::max_storage_buffers_per_shader_stage`.



## bevy_core_pipeline::oit::resolve::OitResolveBindGroup

*Struct*

Bind group for the OIT resolve pass.

**Tuple Struct**: `(bevy_render::BindGroup)`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::oit::resolve::OitResolvePipeline

*Struct*

Bind group layouts used for the OIT resolve pass.

**Fields:**
- `view_bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - View bind group layout.
- `oit_depth_bind_group_layout: bevy_render::BindGroupLayoutDescriptor` - Depth bind group layout.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::oit::resolve::OitResolvePipelineId

*Struct*

**Tuple Struct**: `(bevy_render::CachedRenderPipelineId)`

**Traits:** Copy

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_core_pipeline::oit::resolve::OitResolvePipelineKey

*Struct*

This key is used to cache the pipeline id and to specialize the render pipeline descriptor.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_core_pipeline::oit::resolve::OitResolvePlugin

*Struct*

Plugin needed to resolve the Order Independent Transparency (OIT) buffer to the screen.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut bevy_app::App)`
  - `fn finish(self: &Self, app: & mut bevy_app::App)`



## bevy_core_pipeline::oit::resolve::is_oit_supported

*Function*

```rust
fn is_oit_supported(adapter: &bevy_render::RenderAdapter, device: &bevy_render::RenderDevice, warn: bool) -> bool
```



## Module: node

Contains the render node used to run the resolve pass.



## bevy_core_pipeline::oit::resolve::prepare_oit_resolve_bind_group

*Function*

```rust
fn prepare_oit_resolve_bind_group(commands: Commands, resolve_pipeline: Res<OitResolvePipeline>, render_device: Res<bevy_render::RenderDevice>, view_uniforms: Res<bevy_render::ViewUniforms>, pipeline_cache: Res<bevy_render::PipelineCache>, buffers: Res<super::OitBuffers>)
```



## bevy_core_pipeline::oit::resolve::queue_oit_resolve_pipeline

*Function*

```rust
fn queue_oit_resolve_pipeline(commands: Commands, pipeline_cache: Res<bevy_render::PipelineCache>, resolve_pipeline: Res<OitResolvePipeline>, cameras: Query<(Entity, &bevy_render::ExtractedView, &crate::oit::OrderIndependentTransparencySettings, Has<crate::prepass::DepthPrepass>), (With<crate::oit::OrderIndependentTransparencySettings>, With<bevy_render::camera::ExtractedCamera>)>, fullscreen_shader: Res<crate::FullscreenShader>, asset_server: Res<bevy_asset::AssetServer>, cached_pipeline_id: Local<bevy_ecs::EntityHashMap<(OitResolvePipelineKey, bevy_render::CachedRenderPipelineId)>>)
```



