**bevy_pbr > light_probe > generate**

# Module: light_probe::generate

## Contents

**Structs**

- [`DownsamplingConfig`](#downsamplingconfig) - Configuration for downsampling strategy based on device limits
- [`EnvironmentMapGenerationPlugin`](#environmentmapgenerationplugin)
- [`FilteringConstants`](#filteringconstants) - Constants for filtering
- [`GeneratorBindGroupLayouts`](#generatorbindgrouplayouts) - Stores the bind group layouts for the environment map generation pipelines
- [`GeneratorBindGroups`](#generatorbindgroups) - Stores bind groups for the environment map generation pipelines
- [`GeneratorPipelines`](#generatorpipelines) - Pipelines for the environment map generation pipelines
- [`GeneratorSamplers`](#generatorsamplers) - Samplers for the environment map generation pipelines
- [`IntermediateTextures`](#intermediatetextures)
- [`RenderEnvironmentMap`](#renderenvironmentmap)

**Functions**

- [`downsampling_system`](#downsampling_system)
- [`extract_generated_environment_map_entities`](#extract_generated_environment_map_entities)
- [`filtering_system`](#filtering_system)
- [`generate_environment_map_light`](#generate_environment_map_light) - System that generates an `EnvironmentMapLight` component based on the `GeneratedEnvironmentMapLight` component
- [`initialize_generated_environment_map_resources`](#initialize_generated_environment_map_resources) - Initializes all render-world resources used by the environment-map generator once on
- [`prepare_generated_environment_map_bind_groups`](#prepare_generated_environment_map_bind_groups) - Prepares bind groups for environment map generation pipelines
- [`prepare_generated_environment_map_intermediate_textures`](#prepare_generated_environment_map_intermediate_textures) - Prepares textures needed for single pass downsampling

---

## bevy_pbr::light_probe::generate::DownsamplingConfig

*Struct*

Configuration for downsampling strategy based on device limits

**Fields:**
- `combine_bind_group: bool`

**Traits:** Resource, Copy, Eq

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_pbr::light_probe::generate::EnvironmentMapGenerationPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, _: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_pbr::light_probe::generate::FilteringConstants

*Struct*

Constants for filtering

**Traits:** Copy, ShaderSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`



## bevy_pbr::light_probe::generate::GeneratorBindGroupLayouts

*Struct*

Stores the bind group layouts for the environment map generation pipelines

**Fields:**
- `downsampling_first: bevy_render::BindGroupLayoutDescriptor`
- `downsampling_second: bevy_render::BindGroupLayoutDescriptor`
- `radiance: bevy_render::BindGroupLayoutDescriptor`
- `irradiance: bevy_render::BindGroupLayoutDescriptor`
- `copy: bevy_render::BindGroupLayoutDescriptor`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::light_probe::generate::GeneratorBindGroups

*Struct*

Stores bind groups for the environment map generation pipelines

**Fields:**
- `downsampling_first: bevy_render::BindGroup`
- `downsampling_second: bevy_render::BindGroup`
- `radiance: Vec<bevy_render::BindGroup>`
- `irradiance: bevy_render::BindGroup`
- `copy: bevy_render::BindGroup`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::light_probe::generate::GeneratorPipelines

*Struct*

Pipelines for the environment map generation pipelines

**Fields:**
- `downsample_first: bevy_render::CachedComputePipelineId`
- `downsample_second: bevy_render::CachedComputePipelineId`
- `copy: bevy_render::CachedComputePipelineId`
- `radiance: bevy_render::CachedComputePipelineId`
- `irradiance: bevy_render::CachedComputePipelineId`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::light_probe::generate::GeneratorSamplers

*Struct*

Samplers for the environment map generation pipelines

**Fields:**
- `linear: bevy_render::Sampler`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::light_probe::generate::IntermediateTextures

*Struct*

**Fields:**
- `environment_map: bevy_render::CachedTexture`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::light_probe::generate::RenderEnvironmentMap

*Struct*

**Fields:**
- `environment_map: bevy_render::GpuImage`
- `diffuse_map: bevy_render::GpuImage`
- `specular_map: bevy_render::GpuImage`
- `intensity: f32`
- `rotation: bevy_math::Quat`
- `affects_lightmapped_mesh_diffuse: bool`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::light_probe::generate::downsampling_system

*Function*

```rust
fn downsampling_system(query: bevy_ecs::Query<(&GeneratorBindGroups, &RenderEnvironmentMap)>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, pipelines: Option<bevy_ecs::Res<GeneratorPipelines>>, ctx: bevy_render::RenderContext)
```



## bevy_pbr::light_probe::generate::extract_generated_environment_map_entities

*Function*

```rust
fn extract_generated_environment_map_entities(query: bevy_render::Extract<bevy_ecs::Query<(bevy_render::sync_world::RenderEntity, &bevy_light::GeneratedEnvironmentMapLight, &bevy_light::EnvironmentMapLight)>>, commands: bevy_ecs::Commands, render_images: bevy_ecs::Res<bevy_render::render_asset::RenderAssets<bevy_render::GpuImage>>)
```



## bevy_pbr::light_probe::generate::filtering_system

*Function*

```rust
fn filtering_system(query: bevy_ecs::Query<(&GeneratorBindGroups, &RenderEnvironmentMap)>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, pipelines: Option<bevy_ecs::Res<GeneratorPipelines>>, ctx: bevy_render::RenderContext)
```



## bevy_pbr::light_probe::generate::generate_environment_map_light

*Function*

System that generates an `EnvironmentMapLight` component based on the `GeneratedEnvironmentMapLight` component

```rust
fn generate_environment_map_light(commands: bevy_ecs::Commands, images: bevy_ecs::ResMut<bevy_asset::Assets<bevy_image::Image>>, query: bevy_ecs::Query<(bevy_ecs::entity::Entity, &bevy_light::GeneratedEnvironmentMapLight), bevy_ecs::query::Without<bevy_light::EnvironmentMapLight>>)
```



## bevy_pbr::light_probe::generate::initialize_generated_environment_map_resources

*Function*

Initializes all render-world resources used by the environment-map generator once on
[`bevy_render::RenderStartup`].

```rust
fn initialize_generated_environment_map_resources(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, render_adapter: bevy_ecs::Res<bevy_render::RenderAdapter>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, asset_server: bevy_ecs::Res<bevy_asset::AssetServer>, downsample_pipeline: bevy_ecs::Res<bevy_core_pipeline::mip_generation::DownsamplePipeline>, specialized_downsample_pipelines: bevy_ecs::ResMut<bevy_render::SpecializedComputePipelines<bevy_core_pipeline::mip_generation::DownsamplePipeline>>)
```



## bevy_pbr::light_probe::generate::prepare_generated_environment_map_bind_groups

*Function*

Prepares bind groups for environment map generation pipelines

```rust
fn prepare_generated_environment_map_bind_groups(light_probes: bevy_ecs::Query<(bevy_ecs::entity::Entity, &IntermediateTextures, &RenderEnvironmentMap)>, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, queue: bevy_ecs::Res<bevy_render::RenderQueue>, layouts: bevy_ecs::Res<GeneratorBindGroupLayouts>, samplers: bevy_ecs::Res<GeneratorSamplers>, render_images: bevy_ecs::Res<bevy_render::render_asset::RenderAssets<bevy_render::GpuImage>>, bluenoise: bevy_ecs::Res<crate::Bluenoise>, config: bevy_ecs::Res<DownsamplingConfig>, commands: bevy_ecs::Commands)
```



## bevy_pbr::light_probe::generate::prepare_generated_environment_map_intermediate_textures

*Function*

Prepares textures needed for single pass downsampling

```rust
fn prepare_generated_environment_map_intermediate_textures(light_probes: bevy_ecs::Query<(bevy_ecs::entity::Entity, &RenderEnvironmentMap)>, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, texture_cache: bevy_ecs::ResMut<bevy_render::TextureCache>, commands: bevy_ecs::Commands)
```



