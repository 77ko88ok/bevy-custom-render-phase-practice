**bevy_pbr > render > light**

# Module: render::light

## Contents

**Structs**

- [`DirectionalLightViewEntities`](#directionallightviewentities) - Component automatically attached to a light entity to track light-view entities
- [`ExtractedDirectionalLight`](#extracteddirectionallight)
- [`ExtractedPointLight`](#extractedpointlight)
- [`ExtractedRectLight`](#extractedrectlight)
- [`GpuDirectionalCascade`](#gpudirectionalcascade)
- [`GpuDirectionalLight`](#gpudirectionallight)
- [`GpuLights`](#gpulights)
- [`GpuRectLight`](#gpurectlight)
- [`LightKeyCache`](#lightkeycache)
- [`LightMeta`](#lightmeta)
- [`PendingShadowQueues`](#pendingshadowqueues) - Holds all entities with mesh materials for which the shadow pass couldn't be
- [`PointAndSpotLightViewEntities`](#pointandspotlightviewentities) - A component that stores the shadow maps associated with a point or spot
- [`Shadow`](#shadow)
- [`ShadowBatchSetKey`](#shadowbatchsetkey) - Information that must be identical in order to place opaque meshes in the
- [`ShadowBinKey`](#shadowbinkey) - Data used to bin each object in the shadow map phase.
- [`ShadowSamplers`](#shadowsamplers)
- [`ShadowView`](#shadowview)
- [`SpecializedShadowMaterialPipelineCache`](#specializedshadowmaterialpipelinecache)
- [`SpecializedShadowMaterialViewPipelineCache`](#specializedshadowmaterialviewpipelinecache)
- [`ViewLightEntities`](#viewlightentities) - A component that holds the shadow cascade views for all shadow cascades
- [`ViewLightsUniformOffset`](#viewlightsuniformoffset)
- [`ViewShadowBindings`](#viewshadowbindings)

**Enums**

- [`LightEntity`](#lightentity)

**Functions**

- [`check_views_lights_need_specialization`](#check_views_lights_need_specialization)
- [`extract_ambient_light`](#extract_ambient_light)
- [`extract_ambient_light_resource`](#extract_ambient_light_resource)
- [`extract_lights`](#extract_lights)
- [`extract_shadow_filtering_method`](#extract_shadow_filtering_method)
- [`extract_shadow_lod_origin`](#extract_shadow_lod_origin) - An extraction system that determines the origin for LOD computation for
- [`init_shadow_samplers`](#init_shadow_samplers)
- [`per_view_shadow_pass`](#per_view_shadow_pass) - Renders the shadow maps that are associated with a specific view.
- [`prepare_lights`](#prepare_lights)
- [`queue_shadows`](#queue_shadows) - For each shadow cascade, iterates over all the meshes "visible" from it and
- [`shared_shadow_pass`](#shared_shadow_pass) - Renders the shadow maps that aren't associated with a specific view.

**Constants**

- [`EARLY_SHADOW_PASS`](#early_shadow_pass)
- [`LATE_SHADOW_PASS`](#late_shadow_pass)
- [`MAX_CASCADES_PER_LIGHT`](#max_cascades_per_light)
- [`MAX_DIRECTIONAL_LIGHTS`](#max_directional_lights)
- [`MAX_RECT_LIGHTS`](#max_rect_lights)

---

## bevy_pbr::render::light::DirectionalLightViewEntities

*Struct*

Component automatically attached to a light entity to track light-view entities
for each view.

**Tuple Struct**: `()`

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_pbr::render::light::EARLY_SHADOW_PASS

*Constant*: `bool`



## bevy_pbr::render::light::ExtractedDirectionalLight

*Struct*

**Fields:**
- `color: bevy_color::LinearRgba`
- `illuminance: f32`
- `transform: bevy_transform::components::GlobalTransform`
- `shadow_maps_enabled: bool`
- `contact_shadows_enabled: bool`
- `volumetric: bool`
- `affects_lightmapped_mesh_diffuse: bool` - whether this directional light contributes diffuse light to lightmapped
- `shadow_depth_bias: f32`
- `shadow_normal_bias: f32`
- `cascade_shadow_config: bevy_light::CascadeShadowConfig`
- `cascades: bevy_ecs::EntityHashMap<Vec<bevy_light::cascade::Cascade>>`
- `frusta: bevy_ecs::EntityHashMap<Vec<bevy_camera::primitives::Frustum>>`
- `soft_shadow_size: Option<f32>`
- `occlusion_culling: bool` - True if this light is using two-phase occlusion culling.
- `sun_disk_angular_size: f32`
- `sun_disk_intensity: f32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_pbr::render::light::ExtractedPointLight

*Struct*

**Fields:**
- `color: bevy_color::LinearRgba`
- `intensity: f32` - luminous intensity in lumens per steradian
- `range: f32`
- `radius: f32`
- `transform: bevy_transform::components::GlobalTransform`
- `shadow_maps_enabled: bool`
- `contact_shadows_enabled: bool`
- `shadow_depth_bias: f32`
- `shadow_normal_bias: f32`
- `shadow_map_near_z: f32`
- `spot_light_angles: Option<(f32, f32)>`
- `volumetric: bool`
- `soft_shadows_enabled: bool`
- `affects_lightmapped_mesh_diffuse: bool` - whether this point light contributes diffuse light to lightmapped meshes

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::light::ExtractedRectLight

*Struct*

**Fields:**
- `color: bevy_color::LinearRgba`
- `intensity: f32`
- `range: f32`
- `width: f32`
- `height: f32`
- `transform: bevy_transform::components::GlobalTransform`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_pbr::render::light::GpuDirectionalCascade

*Struct*

**Traits:** ShaderSize, Copy

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Default**
  - `fn default() -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::light::GpuDirectionalLight

*Struct*

**Traits:** ShaderSize, Copy

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Default**
  - `fn default() -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::light::GpuLights

*Struct*

**Traits:** ShaderSize, Copy

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::light::GpuRectLight

*Struct*

**Traits:** ShaderSize, Copy

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Default**
  - `fn default() -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::light::LATE_SHADOW_PASS

*Constant*: `bool`



## bevy_pbr::render::light::LightEntity

*Enum*

**Variants:**
- `Directional{ light_entity: Entity, cascade_index: usize }`
- `Point{ light_entity: Entity, face_index: usize }`
- `Spot{ light_entity: Entity }`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::light::LightKeyCache

*Struct*

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_pbr::render::light::LightMeta

*Struct*

**Fields:**
- `view_gpu_lights: DynamicUniformBuffer<GpuLights>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::render::light::MAX_CASCADES_PER_LIGHT

*Constant*: `usize`



## bevy_pbr::render::light::MAX_DIRECTIONAL_LIGHTS

*Constant*: `usize`



## bevy_pbr::render::light::MAX_RECT_LIGHTS

*Constant*: `usize`



## bevy_pbr::render::light::PendingShadowQueues

*Struct*

Holds all entities with mesh materials for which the shadow pass couldn't be
specialized and/or queued because their materials hadn't loaded yet.

See the [`PendingQueues`] documentation for more information.

**Tuple Struct**: `(bevy_render::camera::PendingQueues)`

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::light::PointAndSpotLightViewEntities

*Struct*

A component that stores the shadow maps associated with a point or spot
light.

This component is placed on the light, because these types of shadow maps
aren't associated with views.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::light::Shadow

*Struct*

**Fields:**
- `batch_set_key: ShadowBatchSetKey` - Determines which objects can be placed into a *batch set*.
- `bin_key: ShadowBinKey` - Information that separates items into bins.
- `representative_entity: (Entity, bevy_render::sync_world::MainEntity)`
- `batch_range: core::ops::Range<u32>`
- `extra_index: PhaseItemExtraIndex`

**Trait Implementations:**

- **PhaseItem**
  - `fn entity(self: &Self) -> Entity`
  - `fn main_entity(self: &Self) -> MainEntity`
  - `fn draw_function(self: &Self) -> DrawFunctionId`
  - `fn batch_range(self: &Self) -> &Range<u32>`
  - `fn batch_range_mut(self: & mut Self) -> & mut Range<u32>`
  - `fn extra_index(self: &Self) -> PhaseItemExtraIndex`
  - `fn batch_range_and_extra_index_mut(self: & mut Self) -> (& mut Range<u32>, & mut PhaseItemExtraIndex)`
- **CachedRenderPipelinePhaseItem**
  - `fn cached_pipeline(self: &Self) -> CachedRenderPipelineId`
- **BinnedPhaseItem**
  - `fn new(batch_set_key: <Self as >::BatchSetKey, bin_key: <Self as >::BinKey, representative_entity: (Entity, MainEntity), batch_range: Range<u32>, extra_index: PhaseItemExtraIndex) -> Self`



## bevy_pbr::render::light::ShadowBatchSetKey

*Struct*

Information that must be identical in order to place opaque meshes in the
same *batch set*.

A batch set is a set of batches that can be multi-drawn together, if
multi-draw is in use.

**Fields:**
- `pipeline: CachedRenderPipelineId` - The identifier of the render pipeline.
- `draw_function: DrawFunctionId` - The function used to draw.
- `material_bind_group_index: Option<u32>` - The ID of a bind group specific to the material.
- `slabs: bevy_render::mesh::allocator::MeshSlabs` - The IDs of the slabs of GPU memory in the mesh allocator that contain

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PhaseItemBatchSetKey**
  - `fn indexed(self: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_pbr::render::light::ShadowBinKey

*Struct*

Data used to bin each object in the shadow map phase.

**Fields:**
- `asset_id: bevy_asset::UntypedAssetId` - The object.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_pbr::render::light::ShadowSamplers

*Struct*

**Fields:**
- `point_light_comparison_sampler: Sampler`
- `directional_light_comparison_sampler: Sampler`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::render::light::ShadowView

*Struct*

**Fields:**
- `depth_attachment: DepthStencilViewAttachment`
- `pass_name: String`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::light::SpecializedShadowMaterialPipelineCache

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::light::SpecializedShadowMaterialViewPipelineCache

*Struct*

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::render::light::ViewLightEntities

*Struct*

A component that holds the shadow cascade views for all shadow cascades
associated with a camera.

Note: Despite the name, this component actually holds the shadow cascade
views, not the lights themselves.

**Fields:**
- `lights: Vec<Entity>` - The shadow cascade views for all shadow cascades associated with a

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::light::ViewLightsUniformOffset

*Struct*

**Fields:**
- `offset: u32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::light::ViewShadowBindings

*Struct*

**Fields:**
- `point_light_depth_texture: Texture`
- `point_light_depth_texture_view: TextureView`
- `directional_light_depth_texture: Texture`
- `directional_light_depth_texture_view: TextureView`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::light::check_views_lights_need_specialization

*Function*

```rust
fn check_views_lights_need_specialization(view_light_entities: Query<(&LightEntity, &bevy_render::view::ExtractedView)>, shadow_render_phases: Res<ViewBinnedRenderPhases<Shadow>>, light_key_cache: ResMut<LightKeyCache>, dirty_specializations: ResMut<bevy_render::camera::DirtySpecializations>)
```



## bevy_pbr::render::light::extract_ambient_light

*Function*

```rust
fn extract_ambient_light(commands: Commands, previous_len: Local<usize>, query: bevy_render::Extract<Query<(bevy_render::sync_world::RenderEntity, &bevy_light::AmbientLight)>>)
```



## bevy_pbr::render::light::extract_ambient_light_resource

*Function*

```rust
fn extract_ambient_light_resource(commands: Commands, main_resource: bevy_render::Extract<Option<Res<bevy_light::GlobalAmbientLight>>>, target_resource: Option<ResMut<bevy_light::GlobalAmbientLight>>)
```



## bevy_pbr::render::light::extract_lights

*Function*

```rust
fn extract_lights(commands: Commands, point_light_shadow_map: bevy_render::Extract<Res<bevy_light::PointLightShadowMap>>, directional_light_shadow_map: bevy_render::Extract<Res<bevy_light::DirectionalLightShadowMap>>, point_lights: bevy_render::Extract<Query<(Entity, bevy_render::sync_world::RenderEntity, &bevy_light::PointLight, &bevy_camera::visibility::CubemapVisibleEntities, &bevy_transform::components::GlobalTransform, &bevy_camera::visibility::ViewVisibility, &bevy_camera::primitives::CubemapFrusta, Option<&bevy_camera::visibility::RenderLayers>, Option<&bevy_light::VolumetricLight>), Or<(Changed<bevy_light::PointLight>, Changed<bevy_camera::visibility::CubemapVisibleEntities>, Changed<bevy_transform::components::GlobalTransform>, Changed<bevy_camera::visibility::ViewVisibility>, Changed<bevy_camera::visibility::RenderLayers>, Changed<bevy_camera::primitives::CubemapFrusta>, Changed<bevy_light::VolumetricLight>)>>>, spot_lights: bevy_render::Extract<Query<(Entity, bevy_render::sync_world::RenderEntity, &bevy_light::SpotLight, &bevy_camera::visibility::VisibleMeshEntities, &bevy_transform::components::GlobalTransform, &bevy_camera::visibility::ViewVisibility, &bevy_camera::primitives::Frustum, Option<&bevy_camera::visibility::RenderLayers>, Option<&bevy_light::VolumetricLight>), Or<(Changed<bevy_light::SpotLight>, Changed<bevy_camera::visibility::VisibleMeshEntities>, Changed<bevy_transform::components::GlobalTransform>, Changed<bevy_camera::visibility::ViewVisibility>, Changed<bevy_camera::visibility::RenderLayers>, Changed<bevy_camera::primitives::Frustum>, Changed<bevy_light::VolumetricLight>)>>>, directional_lights: bevy_render::Extract<Query<(Entity, bevy_render::sync_world::RenderEntity, &bevy_light::DirectionalLight, &bevy_camera::visibility::CascadesVisibleEntities, &bevy_light::Cascades, &bevy_light::CascadeShadowConfig, &bevy_camera::primitives::CascadesFrusta, &bevy_transform::components::GlobalTransform, &bevy_camera::visibility::ViewVisibility, Option<&bevy_camera::visibility::RenderLayers>, Option<&bevy_light::VolumetricLight>, Has<bevy_render::occlusion_culling::OcclusionCulling>, Option<&bevy_light::SunDisk>), (Without<bevy_light::SpotLight>, Or<(Changed<bevy_light::DirectionalLight>, Changed<bevy_camera::visibility::CascadesVisibleEntities>, Changed<bevy_light::Cascades>, Changed<bevy_light::CascadeShadowConfig>, Changed<bevy_camera::primitives::CascadesFrusta>, Changed<bevy_transform::components::GlobalTransform>, Changed<bevy_camera::visibility::ViewVisibility>, Changed<bevy_camera::visibility::RenderLayers>, Changed<bevy_light::VolumetricLight>, Changed<bevy_render::occlusion_culling::OcclusionCulling>, Changed<bevy_light::SunDisk>)>)>>, rect_lights: bevy_render::Extract<Query<(Entity, bevy_render::sync_world::RenderEntity, &bevy_light::RectLight, &bevy_transform::components::GlobalTransform, &bevy_camera::visibility::ViewVisibility, Option<&bevy_camera::visibility::RenderLayers>), Or<(Changed<bevy_light::RectLight>, Changed<bevy_transform::components::GlobalTransform>, Changed<bevy_camera::visibility::ViewVisibility>, Changed<bevy_camera::visibility::RenderLayers>)>>>, visibility_extraction_system_param: bevy_render::view::VisibilityExtractionSystemParam, existing_render_shadow_map_visible_entities: Query<(Entity, & mut bevy_render::view::RenderExtractedShadowMapVisibleEntities, & mut bevy_render::view::RenderShadowMapVisibleEntities)>, all_lights_found: Local<bevy_ecs::EntityHashSet>, rect_light_missing_luts_warning_emitted: Local<bool>, system_change_tick: bevy_ecs::system::SystemChangeTick)
```



## bevy_pbr::render::light::extract_shadow_filtering_method

*Function*

```rust
fn extract_shadow_filtering_method(commands: Commands, previous_len: Local<usize>, query: bevy_render::Extract<Query<(bevy_render::sync_world::RenderEntity, &bevy_light::ShadowFilteringMethod)>>)
```



## bevy_pbr::render::light::extract_shadow_lod_origin

*Function*

An extraction system that determines the origin for LOD computation for
point and spot light shadow maps and updates the [`RenderShadowLodOrigin`]
with the result.

See [`ShadowLodOrigin`] for more details on the algorithm that this system
uses.

```rust
fn extract_shadow_lod_origin(global_transform_query: bevy_render::Extract<Query<&bevy_transform::components::GlobalTransform>>, camera_query: bevy_render::Extract<Query<(Entity, &bevy_camera::RenderTarget), With<bevy_camera::Camera>>>, shadow_lod_origin_query: bevy_render::Extract<Query<Entity, With<bevy_camera::ShadowLodOrigin>>>, lights_query: bevy_render::Extract<Query<Entity, Or<(With<bevy_light::PointLight>, With<bevy_light::SpotLight>)>>>, render_shadow_lod_origin: ResMut<bevy_render::view::RenderShadowLodOrigin>)
```



## bevy_pbr::render::light::init_shadow_samplers

*Function*

```rust
fn init_shadow_samplers(commands: Commands, render_device: Res<bevy_render::RenderDevice>)
```



## bevy_pbr::render::light::per_view_shadow_pass

*Function*

Renders the shadow maps that are associated with a specific view.

At present, these consist of the directional light shadows.

```rust
fn per_view_shadow_pass<const IS_LATE>(world: &World, view: bevy_render::ViewQuery<&ViewLightEntities>, view_light_query: Query<(&ShadowView, &bevy_render::view::ExtractedView, Has<bevy_render::occlusion_culling::OcclusionCulling>, Has<PreprocessBindGroups>, Has<SkipGpuPreprocess>, Has<bevy_render::NoIndirectDrawing>)>, shadow_render_phases: Res<ViewBinnedRenderPhases<Shadow>>, preprocess_pipelines: Option<Res<PreprocessPipelines>>, build_indirect_params_bind_groups: Option<Res<BuildIndirectParametersBindGroups>>, pipeline_cache: Res<PipelineCache>, indirect_parameters_buffers: Option<Res<bevy_render::batching::gpu_preprocessing::IndirectParametersBuffers>>, build_indirect_parameters_metadata: Option<Res<bevy_render::batching::gpu_preprocessing::BuildIndirectParametersMetadata>>, ctx: bevy_render::RenderContext)
```



## bevy_pbr::render::light::prepare_lights

*Function*

```rust
fn prepare_lights(commands: Commands, texture_cache: ResMut<TextureCache>, (render_device, render_queue): (Res<bevy_render::RenderDevice>, Res<bevy_render::RenderQueue>), global_clusterable_object_meta: ResMut<GlobalClusterableObjectMeta>, light_meta: ResMut<LightMeta>, views: Query<(Entity, bevy_render::sync_world::MainEntity, &bevy_render::view::ExtractedView, &ExtractedClusterConfig, Option<&bevy_camera::visibility::RenderLayers>, Has<bevy_render::NoIndirectDrawing>, Option<&bevy_light::AmbientLight>), With<bevy_camera::Camera3d>>, ambient_light: Res<bevy_light::GlobalAmbientLight>, point_light_shadow_map: Res<bevy_light::PointLightShadowMap>, directional_light_shadow_map: Res<bevy_light::DirectionalLightShadowMap>, shadow_render_phases: ResMut<ViewBinnedRenderPhases<Shadow>>, (max_directional_lights_warning_emitted, max_rect_lights_warning_emitted, max_cascades_per_light_warning_emitted, live_shadow_mapping_lights): (Local<bool>, Local<bool>, Local<bool>, Local<bevy_platform::collections::HashSet<bevy_render::RetainedViewEntity>>), (point_lights, changed_point_lights, directional_lights, rect_lights, directional_light_view_entities): (Query<(Entity, &bevy_render::sync_world::MainEntity, &ExtractedPointLight, & mut PointAndSpotLightViewEntities, &bevy_camera::visibility::RenderLayers, AnyOf<(&bevy_camera::primitives::CubemapFrusta, &bevy_camera::primitives::Frustum)>)>, Query<(), Or<(Changed<ExtractedPointLight>, Changed<bevy_camera::primitives::CubemapFrusta>, Changed<bevy_camera::primitives::Frustum>, Changed<bevy_camera::visibility::RenderLayers>)>>, Query<(Entity, &bevy_render::sync_world::MainEntity, &ExtractedDirectionalLight, &bevy_camera::visibility::RenderLayers)>, Query<(Entity, &bevy_render::sync_world::MainEntity, &ExtractedRectLight, &bevy_camera::visibility::RenderLayers)>, Query<& mut DirectionalLightViewEntities>), sorted_cameras: Res<bevy_render::camera::SortedCameras>, (gpu_preprocessing_support, decals): (Res<bevy_render::GpuPreprocessingSupport>, Option<Res<decal::clustered::RenderClusteredDecals>>), (existing_shadow_views, light_key_cache, specialized_shadow_material_pipeline_cache): (Query<&ShadowView>, ResMut<LightKeyCache>, ResMut<SpecializedShadowMaterialPipelineCache>))
```



## bevy_pbr::render::light::queue_shadows

*Function*

For each shadow cascade, iterates over all the meshes "visible" from it and
adds them to [`BinnedRenderPhase`]s or [`SortedRenderPhase`]s as
appropriate.

```rust
fn queue_shadows(render_mesh_instances: Res<RenderMeshInstances>, render_materials: Res<bevy_render::erased_render_asset::ErasedRenderAssets<PreparedMaterial>>, render_material_instances: Res<RenderMaterialInstances>, shadow_render_phases: ResMut<ViewBinnedRenderPhases<Shadow>>, gpu_preprocessing_support: Res<bevy_render::GpuPreprocessingSupport>, mesh_allocator: Res<bevy_render::mesh::allocator::MeshAllocator>, view_light_entities: Query<(&LightEntity, &bevy_render::view::ExtractedView, &bevy_camera::visibility::RenderLayers)>, shadow_map_visible_entities_query: Query<&bevy_render::view::RenderShadowMapVisibleEntities>, specialized_material_pipeline_cache: Res<SpecializedShadowMaterialPipelineCache>, pending_shadow_queues: ResMut<PendingShadowQueues>, dirty_specializations: Res<bevy_render::camera::DirtySpecializations>, mesh_instances_queued_this_iteration_scratch_space: Local<bevy_render::sync_world::MainEntityHashSet>)
```



## bevy_pbr::render::light::shared_shadow_pass

*Function*

Renders the shadow maps that aren't associated with a specific view.

At present, these consist of the point and spot light shadow maps.

```rust
fn shared_shadow_pass<const IS_LATE>(world: &World, view_light_query: bevy_render::ViewQuery<(Entity, &ShadowView, &bevy_render::view::ExtractedView, Has<bevy_render::occlusion_culling::OcclusionCulling>)>, shadow_render_phases: Res<ViewBinnedRenderPhases<Shadow>>, ctx: bevy_render::RenderContext)
```



