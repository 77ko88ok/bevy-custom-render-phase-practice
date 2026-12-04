**bevy_pbr > decal > clustered**

# Module: decal::clustered

## Contents

**Structs**

- [`ClusteredDecalPlugin`](#clustereddecalplugin) - A plugin that adds support for clustered decals.
- [`DecalsBuffer`](#decalsbuffer) - A render-world resource that holds the buffer of [`ClusteredDecal`]s ready
- [`RenderClusteredDecal`](#renderclustereddecal) - The GPU data structure that stores information about each decal.
- [`RenderClusteredDecals`](#renderclustereddecals) - Stores information about all the clustered decals in the scene.

**Functions**

- [`clustered_decals_are_usable`](#clustered_decals_are_usable) - Returns true if clustered decals are usable on the current platform or false
- [`extract_decals`](#extract_decals) - Extracts decals from the main world into the render world.

---

## bevy_pbr::decal::clustered::ClusteredDecalPlugin

*Struct*

A plugin that adds support for clustered decals.

In environments where bindless textures aren't available, clustered decals
can still be added to a scene, but they won't project any decals.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_pbr::decal::clustered::DecalsBuffer

*Struct*

A render-world resource that holds the buffer of [`ClusteredDecal`]s ready
to upload to the GPU.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_pbr::decal::clustered::RenderClusteredDecal

*Struct*

The GPU data structure that stores information about each decal.

**Traits:** ShaderSize, Zeroable, Copy, Pod

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`



## bevy_pbr::decal::clustered::RenderClusteredDecals

*Struct*

Stores information about all the clustered decals in the scene.

**Fields:**
- `binding_index_to_textures: Vec<bevy_asset::AssetId<bevy_image::Image>>` - Maps an index in the shader binding array to the associated decal image.

**Methods:**

- `fn insert_decal(self: & mut Self, entity: Entity, images: [Option<AssetId<Image>>; 4], local_from_world: Mat4, world_position: Vec3, bounding_sphere_radius: f32, tag: u32)` - Inserts a decal into the buffer, along with its associated textures.
- `fn get(self: &Self, entity: Entity) -> Option<usize>`
- `fn len(self: &Self) -> usize` - Returns the number of entries in the decal buffer, light textures included.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no entries in the decal buffer.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::decal::clustered::clustered_decals_are_usable

*Function*

Returns true if clustered decals are usable on the current platform or false
otherwise.

Clustered decals are currently disabled on macOS and iOS due to insufficient
texture bindings and limited bindless support in `wgpu`.

```rust
fn clustered_decals_are_usable(render_device: &bevy_render::RenderDevice, render_adapter: &bevy_render::RenderAdapter) -> bool
```



## bevy_pbr::decal::clustered::extract_decals

*Function*

Extracts decals from the main world into the render world.

```rust
fn extract_decals(decals: bevy_render::Extract<bevy_ecs::Query<(bevy_render::sync_world::RenderEntity, &bevy_light::ClusteredDecal, &bevy_transform::components::GlobalTransform, &bevy_camera::visibility::ViewVisibility)>>, spot_light_textures: bevy_render::Extract<bevy_ecs::Query<(bevy_render::sync_world::RenderEntity, &bevy_light::SpotLightTexture, &bevy_transform::components::GlobalTransform, &bevy_camera::visibility::ViewVisibility)>>, point_light_textures: bevy_render::Extract<bevy_ecs::Query<(bevy_render::sync_world::RenderEntity, &bevy_light::PointLightTexture, &bevy_transform::components::GlobalTransform, &bevy_camera::visibility::ViewVisibility)>>, directional_light_textures: bevy_render::Extract<bevy_ecs::Query<(bevy_render::sync_world::RenderEntity, &bevy_light::DirectionalLightTexture, &bevy_transform::components::GlobalTransform, &bevy_camera::visibility::ViewVisibility)>>, render_decals: bevy_ecs::ResMut<RenderClusteredDecals>)
```



