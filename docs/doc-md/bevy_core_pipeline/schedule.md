**bevy_core_pipeline > schedule**

# Module: schedule

## Contents

**Structs**

- [`Core2d`](#core2d) - Schedule label for the Core 2D rendering pipeline.
- [`Core3d`](#core3d) - Schedule label for the Core 3D rendering pipeline.
- [`RootNonCameraView`](#rootnoncameraview) - A render-world marker component for a view that corresponds to neither a

**Enums**

- [`Core2dSystems`](#core2dsystems) - System sets for the Core 2D rendering pipeline, defining the main stages of rendering.
- [`Core3dSystems`](#core3dsystems) - System sets for the Core 3D rendering pipeline, defining the main stages of rendering.

**Functions**

- [`camera_driver`](#camera_driver) - The default entry point for camera driven rendering added to the root [`bevy_render::renderer::RenderGraph`]

---

## bevy_core_pipeline::schedule::Core2d

*Struct*

Schedule label for the Core 2D rendering pipeline.

**Unit Struct**

**Methods:**

- `fn base_schedule() -> Schedule`

**Traits:** Eq

**Trait Implementations:**

- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_core_pipeline::schedule::Core2dSystems

*Enum*

System sets for the Core 2D rendering pipeline, defining the main stages of rendering.
These stages include and run in the following order:
- `Prepass`: Initial rendering operations, such as depth pre-pass.
- `MainPass`: The primary rendering operations, including drawing 2D sprites and meshes.
- `EarlyPostProcess`: Initial post processing effects.
- `PostProcess`: Final rendering operations, such as post-processing effects.

Additional systems can be added to these sets to customize the rendering pipeline, or additional
sets can be created relative to these core sets.

**Variants:**
- `Prepass`
- `MainPass`
- `EarlyPostProcess`
- `PostProcess`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_core_pipeline::schedule::Core3d

*Struct*

Schedule label for the Core 3D rendering pipeline.

**Unit Struct**

**Methods:**

- `fn base_schedule() -> Schedule`

**Traits:** Eq

**Trait Implementations:**

- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_core_pipeline::schedule::Core3dSystems

*Enum*

System sets for the Core 3D rendering pipeline, defining the main stages of rendering.
These stages include and run in the following order:
- `Prepass`: Initial rendering operations, such as depth pre-pass.
- `MainPass`: The primary rendering operations, including drawing opaque and transparent objects.
- `EarlyPostProcess`: Initial post processing effects.
- `PostProcess`: Final rendering operations, such as post-processing effects.

Additional systems can be added to these sets to customize the rendering pipeline, or additional
sets can be created relative to these core sets.

**Variants:**
- `Prepass`
- `MainPass`
- `EarlyPostProcess`
- `PostProcess`

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_core_pipeline::schedule::RootNonCameraView

*Struct*

A render-world marker component for a view that corresponds to neither a
camera nor a camera-associated shadow map.

This is used for point light and spot light shadow maps, since these aren't
associated with views.

**Tuple Struct**: `(bevy_ecs::InternedScheduleLabel)`

**Traits:** Copy

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_core_pipeline::schedule::camera_driver

*Function*

The default entry point for camera driven rendering added to the root [`bevy_render::renderer::RenderGraph`]
schedule. This system iterates over all cameras in the world, executing their associated
rendering schedules defined by the [`bevy_render::camera::CameraRenderGraph`] component.

After executing all camera schedules, it submits any pending command buffers to the GPU
and clears any swap chains that were not covered by a camera. Users can order any additional
operations (e.g. one-off compute passes) before or after this system in the root render
graph schedule.

```rust
fn camera_driver(world: & mut World, state: & mut bevy_ecs::system::SystemState<Query<(bevy_render::sync_world::MainEntity, &bevy_render::view::ExtractedWindow)>>)
```



