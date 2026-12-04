**bevy_post_process > msaa_writeback**

# Module: msaa_writeback

## Contents

**Structs**

- [`MsaaWritebackBlitPipeline`](#msaawritebackblitpipeline)
- [`MsaaWritebackPlugin`](#msaawritebackplugin) - This enables "msaa writeback" support for the `core_2d` and `core_3d` pipelines, which can be enabled on cameras

---

## bevy_post_process::msaa_writeback::MsaaWritebackBlitPipeline

*Struct*

**Tuple Struct**: `()`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_post_process::msaa_writeback::MsaaWritebackPlugin

*Struct*

This enables "msaa writeback" support for the `core_2d` and `core_3d` pipelines, which can be enabled on cameras
using [`bevy_camera::Camera::msaa_writeback`]. See the docs on that field for more information.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



