**bevy_post_process > motion_blur**

# Module: motion_blur

## Contents

**Modules**

- [`pipeline`](#pipeline)

**Structs**

- [`MotionBlur`](#motionblur) - A component that enables and configures motion blur when added to a camera.
- [`MotionBlurPlugin`](#motionblurplugin) - Adds support for per-object motion blur to the app. See [`MotionBlur`] for details.

**Functions**

- [`motion_blur`](#motion_blur)

---

## bevy_post_process::motion_blur::MotionBlur

*Struct*

A component that enables and configures motion blur when added to a camera.

Motion blur is an effect that simulates how moving objects blur as they change position during
the exposure of film, a sensor, or an eyeball.

Because rendering simulates discrete steps in time, we use per-pixel motion vectors to estimate
the path of objects between frames. This kind of implementation has some artifacts:
- Fast moving objects in front of a stationary object or when in front of empty space, will not
  have their edges blurred.
- Transparent objects do not write to depth or motion vectors, so they cannot be blurred.

Other approaches, such as *A Reconstruction Filter for Plausible Motion Blur* produce more
correct results, but are more expensive and complex, and have other kinds of artifacts. This
implementation is relatively inexpensive and effective.

# Usage

Add the [`MotionBlur`] component to a camera to enable and configure motion blur for that
camera.

```
# use bevy_post_process::motion_blur::MotionBlur;
# use bevy_camera::Camera3d;
# use bevy_ecs::prelude::*;
# fn test(mut commands: Commands) {
commands.spawn((
    Camera3d::default(),
    MotionBlur::default(),
));
# }
````

**Fields:**
- `shutter_angle: f32` - The strength of motion blur from `0.0` to `1.0`.
- `samples: u32` - The quality of motion blur, corresponding to the number of per-pixel samples taken in each

**Traits:** SyncComponent

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **ExtractComponent**
  - `fn extract_component(item: QueryItem<<Self as >::QueryData>) -> Option<<Self as >::Out>`
- **Default**
  - `fn default() -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_post_process::motion_blur::MotionBlurPlugin

*Struct*

Adds support for per-object motion blur to the app. See [`MotionBlur`] for details.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_post_process::motion_blur::motion_blur

*Function*

```rust
fn motion_blur(view: bevy_render::ViewQuery<(&bevy_render::ViewTarget, &crate::MotionBlurPipelineId, &bevy_core_pipeline::ViewPrepassTextures, &bevy_render::ViewDepthStencilTexture, &MotionBlurUniform, &bevy_render::Msaa)>, motion_blur_pipeline: bevy_ecs::Res<crate::MotionBlurPipeline>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, settings_uniforms: bevy_ecs::Res<bevy_render::ComponentUniforms<MotionBlurUniform>>, globals_buffer: bevy_ecs::Res<bevy_render::globals::GlobalsBuffer>, ctx: bevy_render::RenderContext)
```



## Module: pipeline



