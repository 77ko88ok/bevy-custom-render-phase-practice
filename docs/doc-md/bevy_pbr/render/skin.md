**bevy_pbr > render > skin**

# Module: render::skin

## Contents

**Structs**

- [`SkinByteOffset`](#skinbyteoffset) - The location of the first joint matrix in the skin uniform buffer.
- [`SkinUniforms`](#skinuniforms) - The GPU buffers containing joint matrices for all skinned meshes.

**Functions**

- [`extract_skins`](#extract_skins)
- [`prepare_skins`](#prepare_skins) - Uploads the buffers containing the joints to the GPU.
- [`skins_use_uniform_buffers`](#skins_use_uniform_buffers) - Returns true if skinning must use uniforms (and dynamic offsets) because

**Constants**

- [`MAX_JOINTS`](#max_joints) - Maximum number of joints supported for skinned meshes.

---

## bevy_pbr::render::skin::MAX_JOINTS

*Constant*: `usize`

Maximum number of joints supported for skinned meshes.

It is used to allocate buffers.
The correctness of the value depends on the GPU/platform.
The current value is chosen because it is guaranteed to work everywhere.
To allow for bigger values, a check must be made for the limits
of the GPU at runtime, which would mean not using consts anymore.



## bevy_pbr::render::skin::SkinByteOffset

*Struct*

The location of the first joint matrix in the skin uniform buffer.

**Fields:**
- `byte_offset: u32` - The byte offset of the first joint matrix.



## bevy_pbr::render::skin::SkinUniforms

*Struct*

The GPU buffers containing joint matrices for all skinned meshes.

This is double-buffered: we store the joint matrices of each mesh for the
previous frame in addition to those of each mesh for the current frame. This
is for motion vector calculation. Every frame, we swap buffers and overwrite
the joint matrix buffer from two frames ago with the data for the current
frame.

Notes on implementation: see comment on top of the `extract_skins` system.

**Fields:**
- `current_staging_buffer: Vec<bevy_math::Mat4>` - The CPU-side buffer that stores the joint matrices for skinned meshes in
- `current_buffer: bevy_render::render_resource::Buffer` - The GPU-side buffer that stores the joint matrices for skinned meshes in
- `prev_buffer: bevy_render::render_resource::Buffer` - The GPU-side buffer that stores the joint matrices for skinned meshes in

**Methods:**

- `fn skin_index(self: &Self, skin: MainEntity) -> Option<u32>` - Returns the current offset in joints of the skin in the buffer.
- `fn skin_byte_offset(self: &Self, skin: MainEntity) -> Option<SkinByteOffset>` - Returns the current offset in bytes of the skin in the buffer.
- `fn all_skins(self: &Self) -> impl Trait` - Returns an iterator over all skins in the scene.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::render::skin::extract_skins

*Function*

```rust
fn extract_skins(skin_uniforms: ResMut<SkinUniforms>, skinned_meshes: bevy_render::Extract<Query<(Entity, &bevy_mesh::skinning::SkinnedMesh)>>, changed_skinned_meshes: bevy_render::Extract<Query<(Entity, &bevy_camera::visibility::ViewVisibility, &bevy_mesh::skinning::SkinnedMesh), Or<(Changed<bevy_camera::visibility::ViewVisibility>, Changed<bevy_mesh::skinning::SkinnedMesh>, bevy_asset::prelude::AssetChanged<bevy_mesh::skinning::SkinnedMesh>)>>>, skinned_mesh_inverse_bindposes: bevy_render::Extract<Res<bevy_asset::Assets<bevy_mesh::skinning::SkinnedMeshInverseBindposes>>>, changed_transforms: bevy_render::Extract<Query<(Entity, &bevy_transform::prelude::GlobalTransform), Changed<bevy_transform::prelude::GlobalTransform>>>, joints: bevy_render::Extract<Query<&bevy_transform::prelude::GlobalTransform>>, removed_skinned_meshes_query: bevy_render::Extract<RemovedComponents<bevy_mesh::skinning::SkinnedMesh>>)
```



## bevy_pbr::render::skin::prepare_skins

*Function*

Uploads the buffers containing the joints to the GPU.

```rust
fn prepare_skins(render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, uniform: ResMut<SkinUniforms>)
```



## bevy_pbr::render::skin::skins_use_uniform_buffers

*Function*

Returns true if skinning must use uniforms (and dynamic offsets) because
storage buffers aren't supported on the current platform.

```rust
fn skins_use_uniform_buffers(limits: &bevy_render::settings::WgpuLimits) -> bool
```



