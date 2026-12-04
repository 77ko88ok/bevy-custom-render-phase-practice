**bevy_pbr > cluster**

# Module: cluster

## Contents

**Structs**

- [`ExtractedClusterConfig`](#extractedclusterconfig)
- [`ExtractedClusterableObjects`](#extractedclusterableobjects)
- [`GlobalClusterableObjectMeta`](#globalclusterableobjectmeta) - Contains information about clusterable objects in the scene that's global:
- [`GpuClusteredLight`](#gpuclusteredlight) - The GPU-side structure that stores information about a clustered light
- [`GpuClusteredLights`](#gpuclusteredlights) - GPU buffers that hold data about the clustered lights.
- [`ViewClusterBindings`](#viewclusterbindings)

**Functions**

- [`extract_clusters_for_cpu_clustering`](#extract_clusters_for_cpu_clustering) - Extracts the clusters that the CPU produced into the render world.
- [`gpu_clustering_is_enabled`](#gpu_clustering_is_enabled) - A run condition that tests whether GPU clustering is enabled.
- [`gpu_clustering_is_enabled_during_extraction`](#gpu_clustering_is_enabled_during_extraction) - A run condition that tests whether GPU clustering is enabled.
- [`init_global_clusterable_object_meta`](#init_global_clusterable_object_meta)
- [`prepare_clusters_for_cpu_clustering`](#prepare_clusters_for_cpu_clustering) - Creates and populates the GPU buffers that store clusters when CPU

**Constants**

- [`CLUSTERED_FORWARD_STORAGE_BUFFER_COUNT`](#clustered_forward_storage_buffer_count)
- [`GPU_CLUSTERING_INITIAL_INDEX_LIST_CAPACITY`](#gpu_clustering_initial_index_list_capacity) - The initial capacity of the clustered object index list.
- [`GPU_CLUSTERING_INITIAL_Z_SLICE_LIST_CAPACITY`](#gpu_clustering_initial_z_slice_list_capacity) - The initial capacity of the Z slice list.
- [`MAX_UNIFORM_BUFFER_CLUSTERABLE_OBJECTS`](#max_uniform_buffer_clusterable_objects)

---

## bevy_pbr::cluster::CLUSTERED_FORWARD_STORAGE_BUFFER_COUNT

*Constant*: `u32`



## bevy_pbr::cluster::ExtractedClusterConfig

*Struct*

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **From**
  - `fn from(clusters: &'a Clusters) -> Self`



## bevy_pbr::cluster::ExtractedClusterableObjects

*Struct*

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::cluster::GPU_CLUSTERING_INITIAL_INDEX_LIST_CAPACITY

*Constant*: `usize`

The initial capacity of the clustered object index list.

The application can override this by setting
[`GlobalClusterGpuSettings::initial_index_list_capacity`].



## bevy_pbr::cluster::GPU_CLUSTERING_INITIAL_Z_SLICE_LIST_CAPACITY

*Constant*: `usize`

The initial capacity of the Z slice list.

The application can override this by setting
[`GlobalClusterGpuSettings::initial_z_slice_list_capacity`].



## bevy_pbr::cluster::GlobalClusterableObjectMeta

*Struct*

Contains information about clusterable objects in the scene that's global:
i.e. not specific to any view.

**Fields:**
- `gpu_clustered_lights: GpuClusteredLights` - GPU buffers that hold data about the clustered lights.
- `entity_to_index: bevy_ecs::entity::EntityHashMap<usize>` - Maps a *render-world* entity to the index in the appropriate list.

**Methods:**

- `fn new(buffer_binding_type: BufferBindingType) -> Self`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::cluster::GpuClusteredLight

*Struct*

The GPU-side structure that stores information about a clustered light
(point, spot or rectangle).

This is *not* used for other clustered objects, such as light probes.

**Traits:** Copy, ShaderSize, Pod, Zeroable

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Default**
  - `fn default() -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`



## bevy_pbr::cluster::GpuClusteredLights

*Struct*

GPU buffers that hold data about the clustered lights.

This is only for lights. Data about other clusterable objects are stored in
other buffers.

This has two variants in order to handle platforms in which storage buffers
aren't available.

**Methods:**

- `fn binding(self: &Self) -> Option<BindingResource>`
- `fn min_size(buffer_binding_type: BufferBindingType) -> NonZero<u64>`
- `fn max_clustered_lights(self: &Self) -> Option<usize>`



## bevy_pbr::cluster::MAX_UNIFORM_BUFFER_CLUSTERABLE_OBJECTS

*Constant*: `usize`



## bevy_pbr::cluster::ViewClusterBindings

*Struct*

**Methods:**

- `fn new(buffer_binding_type: BufferBindingType) -> Self`
- `fn clear(self: & mut Self)`
- `fn n_indices(self: &Self) -> usize`
- `fn push_index(self: & mut Self, index: usize)` - Pushes the index of a clustered object to the GPU buffer.
- `fn push_dummy_index(self: & mut Self)` - Pushes a placeholder -1 index to the GPU buffer.
- `fn reserve_clusters(self: & mut Self, clusters: usize)` - Reserves space in the cluster offsets-and-counts list for `clusters`
- `fn reserve_indices(self: & mut Self, elements: usize)` - Reserves space in the index lists for `elements` indices.
- `fn write_buffers(self: & mut Self, render_device: &RenderDevice, render_queue: &RenderQueue)`
- `fn clusterable_object_index_lists_binding(self: &Self) -> Option<BindingResource>`
- `fn offsets_and_counts_binding(self: &Self) -> Option<BindingResource>`
- `fn min_size_clusterable_object_index_lists(buffer_binding_type: BufferBindingType) -> NonZero<u64>`
- `fn min_size_cluster_offsets_and_counts(buffer_binding_type: BufferBindingType) -> NonZero<u64>`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::cluster::extract_clusters_for_cpu_clustering

*Function*

Extracts the clusters that the CPU produced into the render world.

```rust
fn extract_clusters_for_cpu_clustering(commands: Commands, views: bevy_render::Extract<Query<(bevy_render::RenderEntity, &bevy_light::Clusters, &bevy_camera::Camera)>>, mapper: bevy_render::Extract<Query<(Option<&bevy_render::RenderEntity>, (Has<bevy_light::PointLight>, Has<bevy_light::SpotLight>, Has<bevy_light::RectLight>, Has<bevy_light::EnvironmentMapLight>, Has<bevy_light::IrradianceVolume>, Has<bevy_light::ClusteredDecal>)), Or<(With<bevy_light::PointLight>, With<bevy_light::SpotLight>, With<bevy_light::RectLight>, With<bevy_light::EnvironmentMapLight>, With<bevy_light::IrradianceVolume>, With<bevy_light::ClusteredDecal>)>>>, global_cluster_settings: bevy_render::Extract<Res<bevy_light::GlobalClusterSettings>>)
```



## bevy_pbr::cluster::gpu_clustering_is_enabled

*Function*

A run condition that tests whether GPU clustering is enabled.

This is the version for use in non-extraction systems.

```rust
fn gpu_clustering_is_enabled(global_cluster_settings: Res<bevy_light::GlobalClusterSettings>) -> bool
```



## bevy_pbr::cluster::gpu_clustering_is_enabled_during_extraction

*Function*

A run condition that tests whether GPU clustering is enabled.

This is the version for use in extraction systems.

```rust
fn gpu_clustering_is_enabled_during_extraction(global_cluster_settings: bevy_render::Extract<Res<bevy_light::GlobalClusterSettings>>) -> bool
```



## bevy_pbr::cluster::init_global_clusterable_object_meta

*Function*

```rust
fn init_global_clusterable_object_meta(commands: Commands, render_device: Res<bevy_render::RenderDevice>)
```



## bevy_pbr::cluster::prepare_clusters_for_cpu_clustering

*Function*

Creates and populates the GPU buffers that store clusters when CPU
clustering is being used.

```rust
fn prepare_clusters_for_cpu_clustering(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, mesh_pipeline: Res<crate::MeshPipeline>, global_clusterable_object_meta: Res<GlobalClusterableObjectMeta>, views: Query<(Entity, &ExtractedClusterableObjects, Option<&crate::RenderViewLightProbes<bevy_light::EnvironmentMapLight>>, Option<&crate::RenderViewLightProbes<bevy_light::IrradianceVolume>>)>)
```



