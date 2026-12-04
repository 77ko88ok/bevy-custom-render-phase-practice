**bevy_pbr > prepass**

# Module: prepass

## Contents

**Structs**

- [`PendingPrepassMeshMaterialQueues`](#pendingprepassmeshmaterialqueues) - Holds all entities with mesh materials for which the prepass couldn't be
- [`PrepassPipeline`](#prepasspipeline)
- [`PrepassPipelinePlugin`](#prepasspipelineplugin) - Sets up everything required to use the prepass pipeline.
- [`PrepassPipelineSpecializer`](#prepasspipelinespecializer)
- [`PrepassPlugin`](#prepassplugin) - Sets up the prepasses for a material.
- [`PrepassViewBindGroup`](#prepassviewbindgroup)
- [`PreviousGlobalTransform`](#previousglobaltransform)
- [`PreviousTemporalJitter`](#previoustemporaljitter) - Render-world component recording the [`TemporalJitter`] a view was rendered with, plus
- [`SetPrepassEmptyMaterialBindGroup`](#setprepassemptymaterialbindgroup)
- [`SetPrepassViewBindGroup`](#setprepassviewbindgroup)
- [`SetPrepassViewEmptyBindGroup`](#setprepassviewemptybindgroup)
- [`SpecializedPrepassMaterialPipelineCache`](#specializedprepassmaterialpipelinecache) - Stores the [`SpecializedPrepassMaterialViewPipelineCache`] for each view.
- [`SpecializedPrepassMaterialViewPipelineCache`](#specializedprepassmaterialviewpipelinecache) - Stores the cached render pipeline ID for each entity in a single view, as
- [`ViewKeyPrepassCache`](#viewkeyprepasscache)

**Functions**

- [`check_prepass_views_need_specialization`](#check_prepass_views_need_specialization)
- [`extract_camera_previous_view_data`](#extract_camera_previous_view_data)
- [`init_prepass_pipeline`](#init_prepass_pipeline)
- [`init_prepass_view_bind_group`](#init_prepass_view_bind_group)
- [`prepare_prepass_view_bind_group`](#prepare_prepass_view_bind_group)
- [`prepare_previous_view_uniforms`](#prepare_previous_view_uniforms)
- [`queue_prepass_material_meshes`](#queue_prepass_material_meshes)
- [`update_mesh_previous_global_transforms`](#update_mesh_previous_global_transforms)
- [`update_previous_view_data`](#update_previous_view_data)

**Type Aliases**

- [`DrawDepthOnlyPrepass`](#drawdepthonlyprepass)
- [`DrawPrepass`](#drawprepass)

---

## bevy_pbr::prepass::DrawDepthOnlyPrepass

*Type Alias*: `(SetItemPipeline, SetPrepassViewBindGroup<0>, SetPrepassViewEmptyBindGroup<1>, crate::SetMeshBindGroup<2>, SetPrepassEmptyMaterialBindGroup<3>, crate::DrawMesh)`



## bevy_pbr::prepass::DrawPrepass

*Type Alias*: `(SetItemPipeline, SetPrepassViewBindGroup<0>, SetPrepassViewEmptyBindGroup<1>, crate::SetMeshBindGroup<2>, crate::SetMaterialBindGroup<3>, crate::DrawMesh)`



## bevy_pbr::prepass::PendingPrepassMeshMaterialQueues

*Struct*

Holds all entities with mesh materials for which the prepass couldn't be
specialized and/or queued because their materials hadn't loaded yet.

See the [`PendingQueues`] documentation for more information.

**Tuple Struct**: `(bevy_render::PendingQueues)`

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



## bevy_pbr::prepass::PrepassPipeline

*Struct*

**Fields:**
- `view_layout_motion_vectors: BindGroupLayoutDescriptor`
- `view_layout_no_motion_vectors: BindGroupLayoutDescriptor`
- `mesh_layouts: crate::MeshLayouts`
- `empty_layout: BindGroupLayoutDescriptor`
- `default_prepass_shader: bevy_asset::Handle<bevy_shader::Shader>`
- `skins_use_uniform_buffers: bool` - Whether skins will use uniform buffers on account of storage buffers
- `metadata_use_uniform_buffers: bool` - Whether mesh metadata will use uniform buffers on account of storage buffers
- `depth_clip_control_supported: bool`
- `binding_arrays_are_usable: bool` - Whether binding arrays (a.k.a. bindless textures) are usable on the
- `material_pipeline: crate::MaterialPipeline`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::prepass::PrepassPipelinePlugin

*Struct*

Sets up everything required to use the prepass pipeline.

This does not add the actual prepasses, see [`PrepassPlugin`] for that.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_pbr::prepass::PrepassPipelineSpecializer

*Struct*

**Fields:**
- `pipeline: PrepassPipeline`
- `properties: alloc::sync::Arc<bevy_material::MaterialProperties>`

**Trait Implementations:**

- **SpecializedMeshPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key, layout: &MeshVertexBufferLayoutRef) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError>`



## bevy_pbr::prepass::PrepassPlugin

*Struct*

Sets up the prepasses for a material.

This depends on the [`PrepassPipelinePlugin`].

**Fields:**
- `debug_flags: bevy_render::RenderDebugFlags` - Debugging flags that can optionally be set when constructing the renderer.

**Methods:**

- `fn new(debug_flags: RenderDebugFlags) -> Self` - Creates a new [`PrepassPlugin`] with the given debug flags.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_pbr::prepass::PrepassViewBindGroup

*Struct*

**Fields:**
- `motion_vectors: Option<BindGroup>`
- `no_motion_vectors: Option<BindGroup>`
- `empty_bind_group: BindGroup`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::prepass::PreviousGlobalTransform

*Struct*

**Tuple Struct**: `(bevy_math::Affine3A)`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::prepass::PreviousTemporalJitter

*Struct*

Render-world component recording the [`TemporalJitter`] a view was rendered with, plus
the viewport size it applies to, so that the *next* frame's [`prepare_previous_view_uniforms`]
can reproduce the jittered matrices the previous frame's depth/gbuffer were rasterized with.

**Fields:**
- `jitter: bevy_render::TemporalJitter`
- `view_size: bevy_math::Vec2`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::prepass::SetPrepassEmptyMaterialBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, _view: (), _entity: Option<()>, prepass_view_bind_group: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_pbr::prepass::SetPrepassViewBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, (view_uniform_offset, has_motion_vector_prepass, previous_view_uniform_offset): (&ViewUniformOffset, bool, Option<&PreviousViewUniformOffset>), _entity: Option<()>, prepass_view_bind_group: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_pbr::prepass::SetPrepassViewEmptyBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, _view: (), _entity: Option<()>, prepass_view_bind_group: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_pbr::prepass::SpecializedPrepassMaterialPipelineCache

*Struct*

Stores the [`SpecializedPrepassMaterialViewPipelineCache`] for each view.

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::prepass::SpecializedPrepassMaterialViewPipelineCache

*Struct*

Stores the cached render pipeline ID for each entity in a single view, as
well as the last time it was changed.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::prepass::ViewKeyPrepassCache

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
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::prepass::check_prepass_views_need_specialization

*Function*

```rust
fn check_prepass_views_need_specialization(view_key_cache: ResMut<ViewKeyPrepassCache>, dirty_specializations: ResMut<bevy_render::DirtySpecializations>, views: Query<(&bevy_render::ExtractedView, &bevy_render::Msaa, Option<&DepthPrepass>, Option<&NormalPrepass>, Option<&MotionVectorPrepass>)>)
```



## bevy_pbr::prepass::extract_camera_previous_view_data

*Function*

```rust
fn extract_camera_previous_view_data(commands: Commands, cameras_3d: bevy_render::Extract<Query<(bevy_render::RenderEntity, &bevy_camera::Camera, Option<&PreviousViewData>), With<bevy_camera::Camera3d>>>)
```



## bevy_pbr::prepass::init_prepass_pipeline

*Function*

```rust
fn init_prepass_pipeline(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_adapter: Res<bevy_render::RenderAdapter>, mesh_pipeline: Res<crate::MeshPipeline>, material_pipeline: Res<crate::MaterialPipeline>, asset_server: Res<bevy_asset::AssetServer>)
```



## bevy_pbr::prepass::init_prepass_view_bind_group

*Function*

```rust
fn init_prepass_view_bind_group(commands: Commands, render_device: Res<bevy_render::RenderDevice>, pipeline_cache: Res<PipelineCache>, pipeline: Res<PrepassPipeline>)
```



## bevy_pbr::prepass::prepare_prepass_view_bind_group

*Function*

```rust
fn prepare_prepass_view_bind_group(render_device: Res<bevy_render::RenderDevice>, pipeline_cache: Res<PipelineCache>, prepass_pipeline: Res<PrepassPipeline>, view_uniforms: Res<bevy_render::ViewUniforms>, globals_buffer: Res<bevy_render::GlobalsBuffer>, previous_view_uniforms: Res<PreviousViewUniforms>, visibility_ranges: Res<bevy_render::RenderVisibilityRanges>, prepass_view_bind_group: ResMut<PrepassViewBindGroup>)
```



## bevy_pbr::prepass::prepare_previous_view_uniforms

*Function*

```rust
fn prepare_previous_view_uniforms(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, previous_view_uniforms: ResMut<PreviousViewUniforms>, views: Query<(Entity, &bevy_render::ExtractedView, Option<&PreviousViewData>, Option<&PreviousTemporalJitter>, Option<&bevy_render::TemporalJitter>, Option<&bevy_camera::MainPassResolutionOverride>), Or<(With<bevy_camera::Camera3d>, With<crate::ShadowView>)>>)
```



## bevy_pbr::prepass::queue_prepass_material_meshes

*Function*

```rust
fn queue_prepass_material_meshes(render_mesh_instances: Res<crate::RenderMeshInstances>, render_materials: Res<bevy_render::erased_render_asset::ErasedRenderAssets<crate::PreparedMaterial>>, render_material_instances: Res<crate::RenderMaterialInstances>, mesh_allocator: Res<bevy_render::allocator::MeshAllocator>, gpu_preprocessing_support: Res<bevy_render::batching::gpu_preprocessing::GpuPreprocessingSupport>, opaque_prepass_render_phases: ResMut<ViewBinnedRenderPhases<Opaque3dPrepass>>, alpha_mask_prepass_render_phases: ResMut<ViewBinnedRenderPhases<AlphaMask3dPrepass>>, opaque_deferred_render_phases: ResMut<ViewBinnedRenderPhases<Opaque3dDeferred>>, alpha_mask_deferred_render_phases: ResMut<ViewBinnedRenderPhases<AlphaMask3dDeferred>>, views: Query<(&bevy_render::ExtractedView, &bevy_render::RenderVisibleEntities)>, specialized_material_pipeline_cache: Res<SpecializedPrepassMaterialPipelineCache>, pending_prepass_mesh_material_queues: ResMut<PendingPrepassMeshMaterialQueues>, dirty_specializations: Res<bevy_render::DirtySpecializations>, mesh_instances_queued_this_iteration_scratch_space: Local<bevy_render::MainEntityHashSet>)
```



## bevy_pbr::prepass::update_mesh_previous_global_transforms

*Function*

```rust
fn update_mesh_previous_global_transforms(commands: Commands, views: Query<&bevy_camera::Camera, Or<(With<bevy_camera::Camera3d>, With<crate::ShadowView>)>>, new_meshes: Query<(Entity, &bevy_transform::prelude::GlobalTransform), (With<bevy_mesh::Mesh3d>, Without<PreviousGlobalTransform>)>, meshes: Query<(Ref<bevy_transform::prelude::GlobalTransform>, & mut PreviousGlobalTransform), With<bevy_mesh::Mesh3d>>)
```



## bevy_pbr::prepass::update_previous_view_data

*Function*

```rust
fn update_previous_view_data(commands: Commands, query: Query<(Entity, &bevy_camera::Camera, &bevy_transform::prelude::GlobalTransform), Or<(With<bevy_camera::Camera3d>, With<crate::ShadowView>)>>)
```



