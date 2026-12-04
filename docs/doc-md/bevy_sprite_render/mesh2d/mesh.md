**bevy_sprite_render > mesh2d > mesh**

# Module: mesh2d::mesh

## Contents

**Structs**

- [`DrawMesh2d`](#drawmesh2d)
- [`Mesh2dBindGroup`](#mesh2dbindgroup)
- [`Mesh2dMarker`](#mesh2dmarker)
- [`Mesh2dPipeline`](#mesh2dpipeline)
- [`Mesh2dPipelineKey`](#mesh2dpipelinekey)
- [`Mesh2dRenderPlugin`](#mesh2drenderplugin)
- [`Mesh2dTransforms`](#mesh2dtransforms)
- [`Mesh2dUniform`](#mesh2duniform)
- [`Mesh2dViewBindGroup`](#mesh2dviewbindgroup)
- [`MeshFlags`](#meshflags)
- [`RenderMesh2dInstance`](#rendermesh2dinstance)
- [`RenderMesh2dInstances`](#rendermesh2dinstances)
- [`SetMesh2dBindGroup`](#setmesh2dbindgroup)
- [`SetMesh2dViewBindGroup`](#setmesh2dviewbindgroup)
- [`ViewKeyCache`](#viewkeycache)

**Functions**

- [`check_views_need_specialization`](#check_views_need_specialization)
- [`extract_2d_meshes`](#extract_2d_meshes) - A render-world system that finds all 2D meshes in the main world that have
- [`init_batched_instance_buffer`](#init_batched_instance_buffer)
- [`init_mesh_2d_pipeline`](#init_mesh_2d_pipeline)
- [`prepare_mesh2d_bind_group`](#prepare_mesh2d_bind_group)
- [`prepare_mesh2d_view_bind_groups`](#prepare_mesh2d_view_bind_groups)

---

## bevy_sprite_render::mesh2d::mesh::DrawMesh2d

*Struct*

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(item: &P, _view: (), _item_query: Option<()>, (meshes, render_mesh2d_instances, mesh_allocator): SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_sprite_render::mesh2d::mesh::Mesh2dBindGroup

*Struct*

**Fields:**
- `value: bevy_platform::collections::HashMap<bevy_render::allocator::MeshSlabId, BindGroup>` - Maps metadata slab ID to bind group.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::mesh2d::mesh::Mesh2dMarker

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::mesh2d::mesh::Mesh2dPipeline

*Struct*

**Fields:**
- `view_layout: BindGroupLayoutDescriptor`
- `mesh_layout: BindGroupLayoutDescriptor`
- `shader: bevy_asset::Handle<bevy_shader::Shader>`
- `per_object_buffer_batch_size: Option<u32>`

**Traits:** Resource

**Trait Implementations:**

- **GetFullBatchData**
  - `fn get_binned_batch_data((mesh_instances, mesh_allocator): &SystemParamItem<<Self as >::Param>, main_entity: MainEntity) -> Option<<Self as >::BufferData>`
  - `fn get_index_and_compare_data(_: &SystemParamItem<<Self as >::Param>, _query_item: MainEntity) -> Option<(NonMaxU32, Option<(<Self as >::BatchSetCompareData, <Self as >::BatchCompareData)>)>`
  - `fn get_binned_index(_: &SystemParamItem<<Self as >::Param>, _query_item: MainEntity) -> Option<NonMaxU32>`
  - `fn write_batch_indirect_parameters_metadata(indexed: bool, base_output_index: u32, batch_set_index: Option<NonMaxU32>, indirect_parameters_buffer: & mut bevy_render::batching::gpu_preprocessing::UntypedPhaseIndirectParametersBuffers, indirect_parameters_offset: u32)`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **GetBatchData**
  - `fn get_batch_data((mesh_instances, mesh_allocator): &SystemParamItem<<Self as >::Param>, (_entity, main_entity): (Entity, MainEntity)) -> Option<(<Self as >::BufferData, Option<(<Self as >::BatchSetCompareData, <Self as >::BatchCompareData)>)>`
- **SpecializedMeshPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key, layout: &MeshVertexBufferLayoutRef) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError>`



## bevy_sprite_render::mesh2d::mesh::Mesh2dPipelineKey

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn from_msaa_samples(msaa_samples: u32) -> Self`
- `fn from_target_format(format: TextureFormat) -> Self` - Create a pipeline key from the view's color target format.
- `fn target_format(self: &Self) -> TextureFormat` - Color target format of the main pass for this pipeline key.
- `fn from_compositing_space(space: Option<CompositingSpace>) -> Self` - Key bits for a view's resolved [`CompositingSpace`].
- `fn msaa_samples(self: &Self) -> u32`
- `fn as_base_mesh_pipeline_key(self: &Self) -> BaseMeshPipelineKey`
- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u64` - Get the underlying bits value.
- `fn from_bits(bits: u64) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u64) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u64) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<Mesh2dPipelineKey>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<Mesh2dPipelineKey>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: u64) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u64`
  - `fn from_bits_retain(bits: u64) -> Mesh2dPipelineKey`
  - `fn all_named() -> Mesh2dPipelineKey`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: Mesh2dPipelineKey) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.



## bevy_sprite_render::mesh2d::mesh::Mesh2dRenderPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut bevy_app::App)`



## bevy_sprite_render::mesh2d::mesh::Mesh2dTransforms

*Struct*

**Fields:**
- `world_from_local: bevy_math::Affine3`
- `flags: u32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_sprite_render::mesh2d::mesh::Mesh2dUniform

*Struct*

**Fields:**
- `world_from_local: [bevy_math::Vec4; 3]`
- `local_from_world_transpose_a: [bevy_math::Vec4; 2]`
- `local_from_world_transpose_b: f32`
- `flags: u32`
- `material_bind_group_slot: u32`
- `tag: u32`
- `metadata_index: u32`

**Methods:**

- `fn from_components(mesh_transforms: &Mesh2dTransforms, material_bind_group_slot: MaterialBindGroupSlot, tag: u32, metadata_index: Option<u32>) -> Self` - Creates a new [`Mesh2dUniform`] from the given transform, bind group

**Traits:** ShaderSize, Copy

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_sprite_render::mesh2d::mesh::Mesh2dViewBindGroup

*Struct*

**Fields:**
- `value: BindGroup`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_sprite_render::mesh2d::mesh::MeshFlags

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<MeshFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<MeshFlags>` - Yield a set of contained named flags values.

**Traits:** PublicFlags

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> MeshFlags`
  - `fn all_named() -> MeshFlags`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: MeshFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.



## bevy_sprite_render::mesh2d::mesh::RenderMesh2dInstance

*Struct*

**Fields:**
- `transforms: Mesh2dTransforms`
- `material_bindings_index: bevy_render::MaterialBindingId`
- `mesh_asset_id: bevy_asset::AssetId<bevy_mesh::Mesh>`
- `automatic_batching: bool`
- `tag: u32`



## bevy_sprite_render::mesh2d::mesh::RenderMesh2dInstances

*Struct*

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_sprite_render::mesh2d::mesh::SetMesh2dBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(item: &P, _view: (), _item_query: Option<()>, (mesh2d_bind_group, render_mesh2d_instances, mesh_allocator, metadata_fallback_buffer): SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_sprite_render::mesh2d::mesh::SetMesh2dViewBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(_item: &P, (view_uniform, mesh2d_view_bind_group): ROQueryItem<'w, <Self as >::ViewQuery>, _view: Option<()>, _param: SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_sprite_render::mesh2d::mesh::ViewKeyCache

*Struct*

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_sprite_render::mesh2d::mesh::check_views_need_specialization

*Function*

```rust
fn check_views_need_specialization(view_key_cache: ResMut<ViewKeyCache>, dirty_specializations: ResMut<bevy_render::DirtySpecializations>, cameras: Query<(&bevy_render::MainEntity, &bevy_render::ExtractedView, &bevy_render::ExtractedCamera, &bevy_render::prelude::Msaa, Option<&bevy_core_pipeline::Tonemapping>, Option<&bevy_core_pipeline::DebandDither>, Option<&bevy_render::ResolvedCompositingSpace>)>)
```



## bevy_sprite_render::mesh2d::mesh::extract_2d_meshes

*Function*

A render-world system that finds all 2D meshes in the main world that have
been added, changed, or removed since the last frame and updates
[`RenderMesh2dInstances`] accordingly.

```rust
fn extract_2d_meshes(render_mesh_instances: ResMut<RenderMesh2dInstances>, render_material_instances: Res<crate::RenderMaterial2dInstances>, render_material_bindings: Res<bevy_render::RenderMaterialBindings>, changed_meshes_query: bevy_render::Extract<Query<(Entity, Read<bevy_camera::visibility::ViewVisibility>, Read<bevy_transform::components::GlobalTransform>, Read<bevy_mesh::Mesh2d>, Option<Read<bevy_mesh::MeshTag>>, Has<bevy_render::NoAutomaticBatching>), Or<(Changed<bevy_camera::visibility::ViewVisibility>, Changed<bevy_transform::components::GlobalTransform>, Changed<bevy_mesh::Mesh2d>, Changed<bevy_mesh::MeshTag>, Changed<bevy_render::NoAutomaticBatching>)>>>, all_meshes_query: bevy_render::Extract<Query<(Entity, Read<bevy_camera::visibility::ViewVisibility>, Read<bevy_transform::components::GlobalTransform>, Read<bevy_mesh::Mesh2d>, Option<Read<bevy_mesh::MeshTag>>, Has<bevy_render::NoAutomaticBatching>)>>, (removed_mesh2d_components, removed_no_automatic_batching_components, removed_mesh_tag_components): (bevy_render::Extract<RemovedComponents<bevy_mesh::Mesh2d>>, bevy_render::Extract<RemovedComponents<bevy_render::NoAutomaticBatching>>, bevy_render::Extract<RemovedComponents<bevy_mesh::MeshTag>>), reextract_entities: Local<bevy_render::sync_world::MainEntityHashSet>, reextract_entities_temp: Local<bevy_render::sync_world::MainEntityHashSet>)
```



## bevy_sprite_render::mesh2d::mesh::init_batched_instance_buffer

*Function*

```rust
fn init_batched_instance_buffer(commands: Commands, render_device: Res<bevy_render::renderer::RenderDevice>)
```



## bevy_sprite_render::mesh2d::mesh::init_mesh_2d_pipeline

*Function*

```rust
fn init_mesh_2d_pipeline(commands: Commands, render_device: Res<bevy_render::renderer::RenderDevice>, asset_server: Res<bevy_asset::AssetServer>)
```



## bevy_sprite_render::mesh2d::mesh::prepare_mesh2d_bind_group

*Function*

```rust
fn prepare_mesh2d_bind_group(mesh2d_pipeline: Res<Mesh2dPipeline>, render_device: Res<bevy_render::renderer::RenderDevice>, pipeline_cache: Res<PipelineCache>, mesh2d_uniforms: Res<bevy_render::BatchedInstanceBuffer<Mesh2dUniform>>, mesh_allocator: Res<bevy_render::allocator::MeshAllocator>, mesh2d_bind_group: ResMut<Mesh2dBindGroup>, metadata_fallback_buffer: Res<bevy_render::MeshMetadataFallbackBuffer>)
```



## bevy_sprite_render::mesh2d::mesh::prepare_mesh2d_view_bind_groups

*Function*

```rust
fn prepare_mesh2d_view_bind_groups(commands: Commands, render_device: Res<bevy_render::renderer::RenderDevice>, pipeline_cache: Res<PipelineCache>, mesh2d_pipeline: Res<Mesh2dPipeline>, view_uniforms: Res<bevy_render::ViewUniforms>, views: Query<(Entity, &bevy_core_pipeline::Tonemapping), (With<bevy_render::ExtractedView>, With<bevy_camera::Camera2d>)>, globals_buffer: Res<bevy_render::GlobalsBuffer>, tonemapping_luts: Res<bevy_core_pipeline::TonemappingLuts>, images: Res<bevy_render::render_asset::RenderAssets<bevy_render::GpuImage>>, fallback_image: Res<bevy_render::FallbackImage>)
```



