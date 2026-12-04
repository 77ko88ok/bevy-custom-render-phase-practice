**bevy_picking**

# Module: bevy_picking

## Contents

**Modules**

- [`backend`](#backend) - This module provides a simple interface for implementing a picking backend.
- [`cursor`](#cursor) - Provides a way to automatically set the mouse cursor based on hovered entity.
- [`events`](#events) - This module defines a stateful set of interaction events driven by the `PointerInput` stream
- [`hover`](#hover) - Determines which entities are being hovered by which pointers.
- [`input`](#input) - This module provides unsurprising default inputs to `bevy_picking` through [`PointerInput`].
- [`mesh_picking`](#mesh_picking) - A [mesh ray casting](ray_cast) backend for [`bevy_picking`](crate).
- [`pointer`](#pointer) - Types and systems for pointer inputs, such as position and buttons.
- [`prelude`](#prelude) - The picking prelude.
- [`window`](#window) - This module contains a basic backend that implements picking for window

**Structs**

- [`DefaultPickingPlugins`](#defaultpickingplugins) - One plugin that contains the [`PointerInputPlugin`](input::PointerInputPlugin), [`PickingPlugin`]
- [`InteractionPlugin`](#interactionplugin) - Generates [`Pointer`](events::Pointer) events and handles event bubbling.
- [`Pickable`](#pickable) - An optional component that marks an entity as usable by a backend, and overrides default
- [`PickingPlugin`](#pickingplugin) - This plugin sets up the core picking infrastructure. It receives input events, and provides the shared
- [`PickingSettings`](#pickingsettings) - Controls the behavior of picking

**Enums**

- [`PickingSystems`](#pickingsystems) - Groups the stages of the picking process under shared labels.

---

## bevy_picking::DefaultPickingPlugins

*Struct*

One plugin that contains the [`PointerInputPlugin`](input::PointerInputPlugin), [`PickingPlugin`]
and the [`InteractionPlugin`], this is probably the plugin that will be most used.

Note: for any of these plugins to work, they require a picking backend to be active,
The picking backend is responsible to turn an input, into a [`PointerHits`](`crate::backend::PointerHits`)
that [`PickingPlugin`] and [`InteractionPlugin`] will refine into [`bevy_ecs::observer::On`]s.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PluginGroup**
  - `fn build(self: Self) -> PluginGroupBuilder`



## bevy_picking::InteractionPlugin

*Struct*

Generates [`Pointer`](events::Pointer) events and handles event bubbling.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_picking::Pickable

*Struct*

An optional component that marks an entity as usable by a backend, and overrides default
picking behavior for an entity.

This allows you to make an entity non-hoverable, or allow items below it to be hovered.

See the documentation on the fields for more details.

**Fields:**
- `should_block_lower: bool` - Should this entity block entities below it from being picked?
- `is_hoverable: bool` - If this is set to `false` and `should_block_lower` is set to true, this entity will block

**Methods:**


**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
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
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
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



## bevy_picking::PickingPlugin

*Struct*

This plugin sets up the core picking infrastructure. It receives input events, and provides the shared
types used by other picking plugins.

Behavior of picking can be controlled by modifying [`PickingSettings`].

[`PickingSettings`] will be initialized with default values if it
is not present at the moment this is added to the app.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_picking::PickingSettings

*Struct*

Controls the behavior of picking

## Custom initialization
```
# use bevy_app::App;
# use bevy_picking::{PickingSettings, PickingPlugin};
# use core::time::Duration;
App::new()
    .insert_resource(PickingSettings {
        is_enabled: true,
        is_input_enabled: false,
        is_hover_enabled: true,
        is_window_picking_enabled: false,
        multi_click_interval: Duration::from_millis(450),
    })
    // or DefaultPlugins
    .add_plugins(PickingPlugin);
```

**Fields:**
- `is_enabled: bool` - Enables and disables all picking features.
- `is_input_enabled: bool` - Enables and disables input collection.
- `is_hover_enabled: bool` - Enables and disables updating interaction states of entities.
- `is_window_picking_enabled: bool` - Enables or disables picking for window entities.
- `multi_click_interval: core::time::Duration` - Maximum time between presses or clicks for them to count as consecutive.

**Methods:**

- `fn input_should_run(state: Res<Self>) -> bool` - Whether or not input collection systems should be running.
- `fn hover_should_run(state: Res<Self>) -> bool` - Whether or not systems updating entities' [`PickingInteraction`](hover::PickingInteraction)
- `fn window_picking_should_run(state: Res<Self>) -> bool` - Whether or not window entities should receive pick events.

**Traits:** Copy, Resource

**Trait Implementations:**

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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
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
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`



## bevy_picking::PickingSystems

*Enum*

Groups the stages of the picking process under shared labels.

**Variants:**
- `Input` - Produces pointer input events. In the [`First`] schedule.
- `PostInput` - Runs after input events are generated but before commands are flushed. In the [`First`]
- `ProcessInput` - Receives and processes pointer input events. In the [`PreUpdate`] schedule.
- `Backend` - Reads inputs and produces [`backend::PointerHits`]s. In the [`PreUpdate`] schedule.
- `Hover` - Reads [`backend::PointerHits`]s, and updates the hovermap, selection, and highlighting states. In
- `PostHover` - Runs after all the [`PickingSystems::Hover`] systems are done, before event listeners are triggered. In the
- `Last` - Runs after all other picking sets. In the [`PreUpdate`] schedule.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## Module: backend

This module provides a simple interface for implementing a picking backend.

Don't be dissuaded by terminology like "backend"; the idea is dead simple. `bevy_picking`
will tell you where pointers are, all you have to do is send an event if the pointers are
hitting something. That's it. The rest of this documentation explains the requirements in more
detail.

Because `bevy_picking` is very loosely coupled with its backends, you can mix and match as
many backends as you want. For example, you could use the `rapier` backend to raycast against
physics objects, a picking shader backend to pick non-physics meshes, and the `bevy_ui` backend
for your UI. The [`PointerHits`] instances produced by these various backends will be combined,
sorted, and used as a homogeneous input for the picking systems that consume these events.

## Implementation

- A picking backend only has one job: read [`PointerLocation`](crate::pointer::PointerLocation)
  components and produce [`PointerHits`] events. In plain English, a backend is provided the
  location of pointers, and is asked to provide a list of entities under those pointers.

- The [`PointerHits`] events produced by a backend do **not** need to be sorted or filtered, all
  that is needed is an unordered list of entities and their [`HitData`].

- Backends do not need to consider the [`Pickable`](crate::Pickable) component, though they may
  use it for optimization purposes. For example, a backend that traverses a spatial hierarchy
  may want to exit early if it intersects an entity that blocks lower entities from being
  picked.

### Raycasting Backends

Backends that require a ray to cast into the scene should use [`ray::RayMap`]. This
automatically constructs rays in world space for all cameras and pointers, handling details like
viewports and DPI for you.



## Module: cursor

Provides a way to automatically set the mouse cursor based on hovered entity.



## Module: events

This module defines a stateful set of interaction events driven by the `PointerInput` stream
and the hover state of each Pointer.

# Usage

To receive events from this module, you must use an [`Observer`] or [`MessageReader`] with [`PointerEvent`]s.
The simplest example, registering a callback when an entity is hovered over by a pointer, looks like this:

```rust
# use bevy_ecs::prelude::*;
# use bevy_picking::prelude::*;
# let mut world = World::default();
world.spawn_empty()
    .observe(|event: On<PointerOver>| {
        println!("I am being hovered over");
    });
```

Observers give us three important properties:
1. They allow for attaching event handlers to specific entities,
2. they allow events to bubble up the entity hierarchy,
3. and they allow events of different types to be called in a specific order.

The order in which interaction events are received is extremely important, and you can read more
about it on the docs for the dispatcher system: [`pointer_events`]. This system runs in
[`PreUpdate`](bevy_app::PreUpdate) in [`PickingSystems::Hover`](crate::PickingSystems::Hover). All pointer-event
observers resolve during the sync point between [`pointer_events`] and
[`update_interactions`](crate::hover::update_interactions).

# Events Types

The events this module defines fall into a few broad categories:
+ Hovering and movement: [`PointerOver`], [`PointerEnter`], [`PointerMove`], [`PointerLeave`], and [`PointerOut`].
+ Clicking and pressing: [`PointerPress`], [`PointerRelease`], and [`PointerClick`].
+ Dragging and dropping: [`PointerDragStart`], [`PointerDrag`], [`PointerDragEnd`], [`PointerDragEnter`], [`PointerDragOver`], [`PointerDragDrop`], [`PointerDragLeave`].

These events each have a [`Pointer`] field, which contains information about the pointer.



## Module: hover

Determines which entities are being hovered by which pointers.

The most important type in this module is the [`HoverMap`], which maps pointers to the entities
they are hovering over.



## Module: input

This module provides unsurprising default inputs to `bevy_picking` through [`PointerInput`].
The included systems are responsible for sending  mouse and touch inputs to their
respective `Pointer`s.

Because this has it's own plugin, it's easy to omit it, and provide your own inputs as
needed. Because `Pointer`s aren't coupled to the underlying input hardware, you can easily mock
inputs, and allow users full accessibility to map whatever inputs they need to pointer input.

If, for example, you wanted to add support for VR input, all you need to do is spawn a pointer
entity with a custom [`PointerId`], and write a system
that updates its position. If you want this to work properly with the existing interaction events,
you need to be sure that you also write a [`PointerInput`] event stream.



## Module: mesh_picking

A [mesh ray casting](ray_cast) backend for [`bevy_picking`](crate).

By default, all meshes that have [`bevy_asset::RenderAssetUsages::MAIN_WORLD`] are pickable.
Picking can be disabled for individual entities by adding [`Pickable::IGNORE`].

To make mesh picking entirely opt-in, set [`MeshPickingSettings::require_markers`]
to `true` and add [`MeshPickingCamera`] and [`Pickable`] components to the desired camera and
target entities.

To manually perform mesh ray casts independent of picking, use the [`MeshRayCast`] system parameter.

## Implementation Notes

- The `position` reported in `HitData` is in world space. The `normal` is a vector pointing
  away from the face, it is not guaranteed to be normalized for scaled meshes.



## Module: pointer

Types and systems for pointer inputs, such as position and buttons.

The picking system is built around the concept of a 'Pointer', which is an
abstract representation of a user input with a specific screen location. The cursor
and touch input is provided under [`input`](`crate::input`), but you can also implement
your own custom pointers by supplying a unique ID.

The purpose of this module is primarily to provide a common interface that can be
driven by lower-level input devices and consumed by higher-level interaction systems.



## Module: prelude

The picking prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: window

This module contains a basic backend that implements picking for window
entities.

Pointers can exist on windows, images, and gpu texture views. With
[`update_window_hits`] enabled, when a pointer hovers over a window that
window will be inserted as a pointer hit, listed behind all other pointer
hits. This means that when the pointer isn't hovering any other entities,
the picking events will be routed to the window.

## Implementation Notes

- This backend does not provide `normal` in `HitData`.



