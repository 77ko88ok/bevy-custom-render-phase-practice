**bevy_gizmos**

# Module: bevy_gizmos

## Contents

**Modules**

- [`aabb`](#aabb) - A module adding debug visualization of [`Aabb`]s.
- [`arcs`](#arcs) - Additional [`GizmoBuffer`] Functions -- Arcs
- [`arrows`](#arrows) - Additional [`GizmoBuffer`] Functions -- Arrows
- [`circles`](#circles) - Additional [`GizmoBuffer`] Functions -- Circles
- [`config`](#config) - A module for the [`GizmoConfig<T>`] [`Resource`].
- [`cross`](#cross) - Additional [`GizmoBuffer`] Functions -- Crosses
- [`curves`](#curves) - Additional [`GizmoBuffer`] Functions -- Curves
- [`frustum`](#frustum) - Module for the drawing of [`Frustum`]s.
- [`gizmos`](#gizmos) - A module for the [`Gizmos`] [`SystemParam`].
- [`grid`](#grid) - Additional [`GizmoBuffer`] Functions -- Grids
- [`prelude`](#prelude) - The gizmos prelude.
- [`primitives`](#primitives) - A module for rendering all [`bevy_shape`] primitives with [`Gizmos`](`crate::prelude::Gizmos`).
- [`retained`](#retained) - This module is for 'retained' alternatives to the 'immediate mode' [`Gizmos`](crate::gizmos::Gizmos) system parameter.
- [`rounded_box`](#rounded_box) - Additional [`GizmoBuffer`] Functions -- Rounded cuboids and rectangles
- [`skinned_mesh_bounds`](#skinned_mesh_bounds) - A module adding debug visualization of [`DynamicSkinnedMeshBounds`].
- [`stroke_text`](#stroke_text) - This module draws text gizmos using a stroke font.
- [`transform_gizmo`](#transform_gizmo) - Interactive transform gizmo for translating, rotating, and scaling entities.

**Macros**

- [`resolve_gizmo_camera`](#resolve_gizmo_camera) - Resolves which camera the gizmo should use.

**Structs**

- [`GizmoAsset`](#gizmoasset) - A collection of gizmos.
- [`GizmoHandles`](#gizmohandles) - Holds handles to the line gizmos for each gizmo configuration group
- [`GizmoMeshSystems`](#gizmomeshsystems) - System set for updating the rendering meshes for drawing gizmos.
- [`GizmoPlugin`](#gizmoplugin) - A [`Plugin`] that provides an immediate mode drawing api for visual debugging.

**Functions**

- [`clear_gizmo_context`](#clear_gizmo_context) - Clear out the contextual gizmos.
- [`collect_requested_gizmos`](#collect_requested_gizmos) - Collect the requested gizmos into a specific clear context.
- [`color_from_entity`](#color_from_entity) - Generates a random, well-dispersed color seeded by the provided `Entity`.
- [`end_gizmo_context`](#end_gizmo_context) - End this gizmo clearing context.
- [`propagate_gizmos`](#propagate_gizmos) - Propagate the contextual gizmo into the `Update` storage for rendering.
- [`start_gizmo_context`](#start_gizmo_context) - Start a new gizmo clearing context.

**Traits**

- [`AppGizmoBuilder`](#appgizmobuilder) - A extension trait adding `App::init_gizmo_group` and `App::insert_gizmo_config`.

---

## bevy_gizmos::AppGizmoBuilder

*Trait*

A extension trait adding `App::init_gizmo_group` and `App::insert_gizmo_config`.

**Methods:**

- `init_gizmo_group`: Registers [`GizmoConfigGroup`] in the app enabling the use of [Gizmos&lt;Config&gt;](crate::gizmos::Gizmos).
- `insert_gizmo_config`: Insert a [`GizmoConfig`] into a specific [`GizmoConfigGroup`].



## bevy_gizmos::GizmoAsset

*Struct*

A collection of gizmos.

Has the same gizmo drawing API as [`Gizmos`](crate::gizmos::Gizmos).

**Methods:**

- `fn buffer(self: &Self) -> &GizmoBuffer<ErasedGizmoConfigGroup, ()>` - A reference to the gizmo's vertex buffer.
- `fn new() -> Self` - Create a new [`GizmoAsset`].
- `fn config_typeid(self: &Self) -> TypeId` - The type of the gizmo's configuration group.

**Traits:** Asset

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_gizmos::GizmoHandles

*Struct*

Holds handles to the line gizmos for each gizmo configuration group

**Methods:**

- `fn handles(self: &Self) -> &TypeIdIndexMap<Option<Handle<GizmoAsset>>>` - The handles to the gizmo assets of each gizmo configuration group.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_gizmos::GizmoMeshSystems

*Struct*

System set for updating the rendering meshes for drawing gizmos.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_gizmos::GizmoPlugin

*Struct*

A [`Plugin`] that provides an immediate mode drawing api for visual debugging.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## Module: aabb

A module adding debug visualization of [`Aabb`]s.



## Module: arcs

Additional [`GizmoBuffer`] Functions -- Arcs

Includes the implementation of [`GizmoBuffer::arc_2d`],
and assorted support items.



## Module: arrows

Additional [`GizmoBuffer`] Functions -- Arrows

Includes the implementation of [`GizmoBuffer::arrow`] and [`GizmoBuffer::arrow_2d`],
and assorted support items.



## Module: circles

Additional [`GizmoBuffer`] Functions -- Circles

Includes the implementation of [`GizmoBuffer::circle`] and [`GizmoBuffer::circle_2d`],
and assorted support items.



## bevy_gizmos::clear_gizmo_context

*Function*

Clear out the contextual gizmos.

```rust
fn clear_gizmo_context<Config, Clear>(context: bevy_ecs::ResMut<gizmos::GizmoStorage<Config, Clear>>)
```



## bevy_gizmos::collect_requested_gizmos

*Function*

Collect the requested gizmos into a specific clear context.

```rust
fn collect_requested_gizmos<Config, Clear>(update: bevy_ecs::ResMut<gizmos::GizmoStorage<Config, ()>>, context: bevy_ecs::ResMut<gizmos::GizmoStorage<Config, Clear>>)
```



## bevy_gizmos::color_from_entity

*Function*

Generates a random, well-dispersed color seeded by the provided `Entity`.

```rust
fn color_from_entity(entity: bevy_ecs::prelude::Entity) -> bevy_color::Color
```



## Module: config

A module for the [`GizmoConfig<T>`] [`Resource`].



## Module: cross

Additional [`GizmoBuffer`] Functions -- Crosses

Includes the implementation of [`GizmoBuffer::cross`] and [`GizmoBuffer::cross_2d`],
and assorted support items.



## Module: curves

Additional [`GizmoBuffer`] Functions -- Curves

Includes the implementation of [`GizmoBuffer::curve_2d`],
[`GizmoBuffer::curve_3d`] and assorted support items.



## bevy_gizmos::end_gizmo_context

*Function*

End this gizmo clearing context.

Pop the default gizmos context out of the [`Swap<Clear>`] gizmo storage.

This must be called before [`GizmoMeshSystems`] in the [`Last`] schedule.

```rust
fn end_gizmo_context<Config, Clear>(swap: bevy_ecs::ResMut<gizmos::GizmoStorage<Config, gizmos::Swap<Clear>>>, default: bevy_ecs::ResMut<gizmos::GizmoStorage<Config, ()>>)
```



## Module: frustum

Module for the drawing of [`Frustum`]s.

Camera entities are spawned with a [`Frustum`] component,
which describes a camera's field of vision. With this module,
a camera's frustum can be drawn with gizmos. This is useful
for debugging what a camera can see and what entities in the scene
will be subject to the camera's frustum culling, especially when
combined with drawing [`Aabb`](bevy_camera::primitives::Aabb)
[`gizmos`](crate::aabb).

There are two ways to enable gizmo drawing of a [`Frustum`]:
1) The [`ShowFrustumGizmo`] component can be added to individual camera
   entities.
```rust
# use bevy_gizmos::frustum::ShowFrustumGizmo;
# use bevy_camera::Camera2d;
# use bevy_ecs::system::Commands;
fn setup(mut commands: Commands) {
    commands.spawn((Camera2d, ShowFrustumGizmo::default()));
}
```
2) Setting the [`FrustumGizmoConfigGroup`] configuration's `draw_all`
   field to `true` will draw every frustum. Note that this will include
   drawing `bevy_light` `SpotLight` [`Frustum`]s.
```rust
# use bevy_ecs::prelude::*;
# use bevy_gizmos::prelude::*;
fn turn_on_frustum_gizmos(mut config: ResMut<GizmoConfigStore>) {
   config.config_mut::<FrustumGizmoConfigGroup>().1.draw_all = true;
}
```



## Module: gizmos

A module for the [`Gizmos`] [`SystemParam`].



## Module: grid

Additional [`GizmoBuffer`] Functions -- Grids

Includes the implementation of [`GizmoBuffer::grid`] and [`GizmoBuffer::grid_2d`].
and assorted support items.



## Module: prelude

The gizmos prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: primitives

A module for rendering all [`bevy_shape`] primitives with [`Gizmos`](`crate::prelude::Gizmos`).



## bevy_gizmos::propagate_gizmos

*Function*

Propagate the contextual gizmo into the `Update` storage for rendering.

This should be before [`GizmoMeshSystems`].

```rust
fn propagate_gizmos<Config, Clear>(update_storage: bevy_ecs::ResMut<gizmos::GizmoStorage<Config, ()>>, contextual_storage: bevy_ecs::Res<gizmos::GizmoStorage<Config, Clear>>)
```



## bevy_gizmos::resolve_gizmo_camera

*Declarative Macro*

Resolves which camera the gizmo should use.

Prefers cameras marked with [`TransformGizmoCamera`]. Falls back to the sole
camera in the world when no marker is present, and warns when ambiguous.

```rust
macro_rules! resolve_gizmo_camera {
    ($marked:expr, $all:expr) => { ... };
}
```



## Module: retained

This module is for 'retained' alternatives to the 'immediate mode' [`Gizmos`](crate::gizmos::Gizmos) system parameter.



## Module: rounded_box

Additional [`GizmoBuffer`] Functions -- Rounded cuboids and rectangles

Includes the implementation of [`GizmoBuffer::rounded_rect`], [`GizmoBuffer::rounded_rect_2d`] and [`GizmoBuffer::rounded_cuboid`].
and assorted support items.



## Module: skinned_mesh_bounds

A module adding debug visualization of [`DynamicSkinnedMeshBounds`].



## bevy_gizmos::start_gizmo_context

*Function*

Start a new gizmo clearing context.

Internally this pushes the parent default context into a swap buffer.
Gizmo contexts should be handled like a stack, so if you push a new context,
you must pop the context before the parent context ends.

```rust
fn start_gizmo_context<Config, Clear>(swap: bevy_ecs::ResMut<gizmos::GizmoStorage<Config, gizmos::Swap<Clear>>>, default: bevy_ecs::ResMut<gizmos::GizmoStorage<Config, ()>>)
```



## Module: stroke_text

This module draws text gizmos using a stroke font.



## Module: transform_gizmo

Interactive transform gizmo for translating, rotating, and scaling entities.

This module provides an opt-in transform gizmo that renders visual handles on a
focused entity, allowing the user to click-and-drag to translate, rotate, or scale
it. The plugin does **not** handle keyboard input -- users set
[`TransformGizmoSettings::mode`] however they like (keyboard shortcuts, UI buttons,
gamepad, etc.).

# Quick start

1. Add [`TransformGizmoPlugin`] to your app.
2. Mark the camera with [`TransformGizmoCamera`].
3. Tag the entity you want to manipulate with [`TransformGizmoFocus`].

If there is exactly one camera in the world, the [`TransformGizmoCamera`] marker
is optional -- the gizmo will use that camera automatically. When multiple cameras
exist, the marker is required so the gizmo knows which one to use.



