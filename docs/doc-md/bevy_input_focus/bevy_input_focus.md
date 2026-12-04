**bevy_input_focus**

# Module: bevy_input_focus

## Contents

**Modules**

- [`directional_navigation`](#directional_navigation) - A manual navigation framework for moving between focusable elements based on directional input.
- [`navigator`](#navigator) - Functions used by navigators to determine where to go next.
- [`pointer_focus`](#pointer_focus) - Pointer-driven focus: focus or blur entities in response to mouse/pointer clicks.
- [`tab_navigation`](#tab_navigation) - This module provides a framework for handling linear tab-key navigation in Bevy applications.

**Structs**

- [`AcquireFocus`](#acquirefocus) - An event which is used to set input focus. Trigger this on an entity, and it will bubble
- [`FocusedInput`](#focusedinput) - A bubble-able user input event that starts at the currently focused entity.
- [`InputDispatchPlugin`](#inputdispatchplugin) - Plugin which sets up systems for dispatching bubbling keyboard and gamepad button events to the focused entity.
- [`InputFocus`](#inputfocus) - Resource representing which entity has input focus, if any. Input events (other than pointer-like inputs) will be
- [`InputFocusPlugin`](#inputfocusplugin) - Plugin which sets up the core input focus system.
- [`InputFocusVisible`](#inputfocusvisible) - Resource representing whether the input focus indicator should be visible on UI elements.
- [`IsFocusedHelper`](#isfocusedhelper) - A system param that helps get information about the current focused entity.
- [`WindowTraversal`](#windowtraversal) - These are for accessing components defined on the targeted entity
- [`WindowTraversalItem`](#windowtraversalitem) - Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`WindowTraversal`], returned when iterating over query results.

**Enums**

- [`InputFocusSystems`](#inputfocussystems) - System sets for [`bevy_input_focus`](crate).

**Functions**

- [`dispatch_focused_input`](#dispatch_focused_input) - System which dispatches bubbled input events to the focused entity, or to the primary window
- [`on_window_acquire_focus_clear`](#on_window_acquire_focus_clear) - Observer which clears input focus when an [`AcquireFocus`] request bubbles all the way up
- [`set_initial_focus`](#set_initial_focus) - If no entity is focused, sets the focus to the primary window, if any.

**Traits**

- [`IsFocused`](#isfocused) - Trait which defines methods to check if an entity currently has focus.

---

## bevy_input_focus::AcquireFocus

*Struct*

An event which is used to set input focus. Trigger this on an entity, and it will bubble
until it finds a focusable entity, and then set focus to it.

**Fields:**
- `focused_entity: Entity` - The entity that has acquired focus.
- `window: Entity` - The primary window entity.

**Traits:** Event

**Trait Implementations:**

- **EntityEvent**
  - `fn event_target(self: &Self) -> bevy_ecs::entity::Entity`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **SetEntityEventTarget**
  - `fn set_event_target(self: & mut Self, entity: bevy_ecs::entity::Entity)`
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



## bevy_input_focus::FocusedInput

*Struct*

A bubble-able user input event that starts at the currently focused entity.

This event is normally dispatched to the current input focus entity, if any.
If no entity has input focus, then the event is dispatched to the main window.

To set up your own bubbling input event, add the [`dispatch_focused_input::<MyEvent>`](dispatch_focused_input) system to your app,
in the [`InputFocusSystems::Dispatch`] system set during [`PreUpdate`].

**Generic Parameters:**
- M

**Fields:**
- `focused_entity: Entity` - The entity that has received focused input.
- `input: M` - The underlying input message.

**Methods:**

- `fn new(focused_entity: Entity, input: M, window: Entity) -> Self` - Create a new focused input event.

**Traits:** Event

**Trait Implementations:**

- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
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
- **SetEntityEventTarget**
  - `fn set_event_target(self: & mut Self, entity: bevy_ecs::entity::Entity)`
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
- **EntityEvent**
  - `fn event_target(self: &Self) -> bevy_ecs::entity::Entity`



## bevy_input_focus::InputDispatchPlugin

*Struct*

Plugin which sets up systems for dispatching bubbling keyboard and gamepad button events to the focused entity.

To add bubbling to your own input events, add the [`dispatch_focused_input::<MyEvent>`](dispatch_focused_input) system to your app,
as described in the docs for [`FocusedInput`].

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_input_focus::InputFocus

*Struct*

Resource representing which entity has input focus, if any. Input events (other than pointer-like inputs) will be
dispatched to the current focus entity, or to the primary window if no entity has focus.

Changing the input focus is as easy as modifying this resource.

To detect when an entity gains or loses focus, listen for the [`FocusGained`] and [`FocusLost`] events.

# Examples

From within a system:

```rust
use bevy_ecs::prelude::*;
use bevy_input_focus::{FocusCause, InputFocus};

fn clear_focus(mut input_focus: ResMut<InputFocus>) {
  input_focus.clear();
}
```

With exclusive (or deferred) world access:

```rust
use bevy_ecs::prelude::*;
use bevy_input_focus::{FocusCause, InputFocus};

fn set_focus_from_world(world: &mut World) {
    let entity = world.spawn_empty().id();

    // Fetch the resource from the world
    let mut input_focus = world.resource_mut::<InputFocus>();
    // Then mutate it!
    input_focus.set(entity, FocusCause::Navigated);

    // Or you can just insert a fresh copy of the resource
    // which will overwrite the existing one.
    world.insert_resource(InputFocus::from_entity(entity));
}
```

**Methods:**

- `fn from_entity(entity: Entity) -> Self` - Create a new [`InputFocus`] resource with the given entity.
- `fn set(self: & mut Self, entity: Entity, cause: FocusCause)` - Set the entity with input focus.
- `fn get(self: &Self) -> Option<Entity>` - Returns the entity with input focus, if any.
- `fn clear(self: & mut Self)` - Clears input focus.

**Traits:** Resource

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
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
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_input_focus::InputFocusPlugin

*Struct*

Plugin which sets up the core input focus system.

This includes the[`InputFocus`] and [`InputFocusVisible`] resources,
[`set_initial_focus`] system to initialize the focus to the primary window, if any, at startup,
and [`process_recorded_focus_changes`] to send [`FocusGained`] and [`FocusLost`] events when the focused entity changes.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_input_focus::InputFocusSystems

*Enum*

System sets for [`bevy_input_focus`](crate).

These systems run in the [`PreUpdate`] schedule.

**Variants:**
- `Dispatch` - System which dispatches bubbled input events to the focused entity, or to the primary window.
- `FocusChangeEvents` - System which processes recorded focus changes and sends the appropriate [`FocusGained`] and [`FocusLost`] events.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_input_focus::InputFocusVisible

*Struct*

Resource representing whether the input focus indicator should be visible on UI elements.

Note that this resource is not used by [`bevy_input_focus`](crate) itself, but is provided for
convenience to UI widgets or frameworks that want to display a focus indicator.
[`InputFocus`] may still be `Some` even if the focus indicator is not visible.

The value of this resource should be set by your focus navigation solution.
For a desktop/web style of user interface this would be set to true when the user presses the tab key,
and set to false when the user clicks on a different element.
By contrast, a console-style UI intended to be navigated with a gamepad may always have the focus indicator visible.

To easily access information about whether focus indicators should be shown for a given entity, use the [`IsFocused`] trait.

By default, this resource is set to `false`.

**Tuple Struct**: `(bool)`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **Default**
  - `fn default() -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`



## bevy_input_focus::IsFocused

*Trait*

Trait which defines methods to check if an entity currently has focus.

This is implemented for [`World`] and [`IsFocusedHelper`].
[`DeferredWorld`](bevy_ecs::world::DeferredWorld) indirectly implements it through [`Deref`].

For use within systems, use [`IsFocusedHelper`].

Modify the [`InputFocus`] resource to change the focused entity.

[`Deref`]: std::ops::Deref

**Methods:**

- `is_focused`: Returns true if the given entity has input focus.
- `is_focus_within`: Returns true if the given entity or any of its descendants has input focus.
- `is_focus_visible`: Returns true if the given entity has input focus and the focus indicator should be visible.
- `is_focus_within_visible`: Returns true if the given entity, or any descendant, has input focus and the focus



## bevy_input_focus::IsFocusedHelper

*Struct*

A system param that helps get information about the current focused entity.

When working with the entire [`World`], consider using the [`IsFocused`] instead.

**Generic Parameters:**
- 'w
- 's

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`
- **IsFocused**
  - `fn is_focused(self: &Self, entity: Entity) -> bool`
  - `fn is_focus_within(self: &Self, entity: Entity) -> bool`
  - `fn is_focus_visible(self: &Self, entity: Entity) -> bool`
  - `fn is_focus_within_visible(self: &Self, entity: Entity) -> bool`



## bevy_input_focus::WindowTraversal

*Struct*

These are for accessing components defined on the targeted entity

**Traits:** SingleEntityQueryData, IterQueryData, ReadOnlyQueryData, ArchetypeQueryData

**Trait Implementations:**

- **Traversal**
  - `fn traverse(item: <Self as >::Item, event: &AcquireFocus) -> Option<Entity>`
- **WorldQuery**
  - `fn shrink_fetch<'__wlong, '__wshort>(fetch: <WindowTraversal as bevy_ecs::query::WorldQuery>::Fetch) -> <WindowTraversal as bevy_ecs::query::WorldQuery>::Fetch`
  - `fn init_fetch<'__w, '__s>(_world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'__w>, state: &'__s <Self as >::State, _last_run: bevy_ecs::change_detection::Tick, _this_run: bevy_ecs::change_detection::Tick) -> <Self as bevy_ecs::query::WorldQuery>::Fetch`
  - `fn set_archetype<'__w, '__s>(_fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _state: &'__s <Self as >::State, _archetype: &'__w bevy_ecs::archetype::Archetype, _table: &'__w bevy_ecs::storage::Table)` - SAFETY: we call `set_archetype` for each member that implements `Fetch`
  - `fn set_table<'__w, '__s>(_fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _state: &'__s <Self as >::State, _table: &'__w bevy_ecs::storage::Table)` - SAFETY: we call `set_table` for each member that implements `Fetch`
  - `fn update_component_access(state: &<Self as >::State, _access: & mut bevy_ecs::query::FilteredAccess)`
  - `fn init_nested_access(state: &<Self as >::State, _system_name: ::core::option::Option<&str>, _component_access_set: & mut bevy_ecs::query::FilteredAccessSet, _world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell)`
  - `fn init_state(world: & mut bevy_ecs::world::World) -> WindowTraversalState`
  - `fn get_state(components: &bevy_ecs::component::Components) -> ::core::option::Option<WindowTraversalState>`
  - `fn matches_component_set<impl ::core::ops::Fn(bevy_ecs::component::ComponentId) -> bool>(state: &<Self as >::State, _set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'__w>(_item: <Self as >::Item) -> <Self as >::Item`
- **Traversal**
  - `fn traverse(item: <Self as >::Item, event: &FocusedInput<M>) -> Option<Entity>`
- **QueryData**
  - `fn shrink<'__wlong, '__wshort, '__s>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn provide_extra_access(state: & mut <Self as >::State, access: & mut bevy_ecs::query::Access, available_access: &bevy_ecs::query::Access)`
  - `fn fetch<'__w, '__s>(_state: &'__s <Self as >::State, _fetch: & mut <Self as bevy_ecs::query::WorldQuery>::Fetch, _entity: bevy_ecs::entity::Entity, _table_row: bevy_ecs::storage::TableRow) -> ::core::option::Option<<Self as >::Item>` - SAFETY: we call `fetch` for each member that implements `Fetch`.
  - `fn iter_access(_state: &<Self as >::State) -> impl Trait`



## bevy_input_focus::WindowTraversalItem

*Struct*

Automatically generated [`WorldQuery`](bevy_ecs::query::WorldQuery) item type for [`WindowTraversal`], returned when iterating over query results.

**Generic Parameters:**
- '__w
- '__s



## Module: directional_navigation

A manual navigation framework for moving between focusable elements based on directional input.

Note: If using `bevy_ui`, this manual navigation framework is used to provide overrides
for its automatic navigation framework based on the `AutoDirectionalNavigation` component.
Most times, the automatic navigation framework alone should be sufficient.
If not using `bevy_ui`, this manual navigation framework can still be used by itself.

While virtual cursors are a common way to navigate UIs with a gamepad (or arrow keys!),
they are generally both slow and frustrating to use.
Instead, directional inputs should provide a direct way to snap between focusable elements.

Like the rest of this crate, the [`InputFocus`] resource is manipulated to track
the current focus.

This module's [`DirectionalNavigationMap`] stores a directed graph of focusable entities.
Each entity can have up to 8 neighbors, one for each [`CompassOctant`], balancing
flexibility and required precision.

Navigating between focusable entities (commonly UI nodes) is done by
passing a [`CompassOctant`] into the [`navigate`](DirectionalNavigation::navigate) method
from the [`DirectionalNavigation`] system parameter. Under the hood, the
[`DirectionalNavigationMap`] is used to return the focusable entity in a direction
for a given entity.

# Setting up Directional Navigation

## Automatic Navigation (Recommended)

The easiest way to set up navigation is to add the `AutoDirectionalNavigation` component
to your UI entities. This component is available in the `bevy_ui` crate. If you choose to
include automatic navigation, you should also use the `AutoDirectionalNavigator` system parameter
in that crate instead of [`DirectionalNavigation`].

## Combining Automatic Navigation with Manual Overrides

Following manual edges always take precedence, allowing you to use
automatic navigation for most UI elements while overriding specific connections for
special cases like wrapping menus or cross-layer navigation. If you need to override
automatic navigation behavior, use the [`DirectionalNavigationMap`] to define
overriding edges between UI entities.

## Manual Navigation Only

Manually define your navigation using the [`DirectionalNavigationMap`], and use the
[`DirectionalNavigation`] system parameter to navigate between components.
You can define navigation connections using methods like
[`add_edge`](DirectionalNavigationMap::add_edge) and
[`add_looping_edges`](DirectionalNavigationMap::add_looping_edges).

## When to Use Manual Navigation or Manual Overrides

While automatic navigation is recommended and satisfactory for most use cases,
using manual navigation only or integrating manual overrides to automatic navigation provide:

- **Precise control**: Define exact navigation flow, including non-obvious connections like looping edges
- **Cross-layer navigation**: Connect elements across different UI layers or z-index levels
- **Custom behavior**: Implement domain-specific navigation patterns (e.g., spreadsheet-style wrapping)



## bevy_input_focus::dispatch_focused_input

*Function*

System which dispatches bubbled input events to the focused entity, or to the primary window
if no entity has focus.

If the currently focused entity no longer exists (has been despawned), this system will
automatically clear the focus and dispatch events to the primary window instead.

```rust
fn dispatch_focused_input<M>(input_reader: MessageReader<M>, focus: ResMut<InputFocus>, windows: Query<Entity, With<bevy_window::PrimaryWindow>>, entities: &bevy_ecs::entity::Entities, commands: Commands)
```



## Module: navigator

Functions used by navigators to determine where to go next.



## bevy_input_focus::on_window_acquire_focus_clear

*Function*

Observer which clears input focus when an [`AcquireFocus`] request bubbles all the way up
to a [`Window`] without finding a focusable target.

This is the generalized half of focus acquisition: it has no knowledge of any specific
focus-navigation scheme. It is what makes "click outside to unfocus" work even when no
navigation framework (e.g. [`tab_navigation`]) is installed — an [`AcquireFocus`] triggered
on a non-focusable entity bubbles via [`WindowTraversal`] until it reaches the window, where
this observer clears focus. Actually *focusing* a target is the responsibility of a
navigation module: for tab navigation, that is
[`acquire_focus_tab_index`](tab_navigation::acquire_focus_tab_index), which stops the request
(and focuses the target) before it can reach the window.

Clearing focus relies on the request actually *reaching* the window via [`WindowTraversal`].
That traversal walks up [`ChildOf`] relationships, and — as a fallback — routes to
[`AcquireFocus::window`] once it runs off the end of the ancestor chain. Because of this
window fallback, the request target does *not* need to be a descendant of the window entity:
any non-window entity eventually reaches the window, where focus is cleared.

The `focus.get()` guard avoids spurious mutations so change detection only fires on real changes.
Verify against the `acquire_focus_*` tests before altering any of this.

```rust
fn on_window_acquire_focus_clear(acquire_focus: On<AcquireFocus>, windows: Query<(), With<bevy_window::Window>>, focus: ResMut<InputFocus>)
```



## Module: pointer_focus

Pointer-driven focus: focus or blur entities in response to mouse/pointer clicks.

This module is intentionally independent of any focus-navigation scheme (such as
[`tab_navigation`](crate::tab_navigation) or
[`directional_navigation`](crate::directional_navigation)). It only *requests* a focus change
by triggering a bubbling [`AcquireFocus`] event on the clicked entity;
how that request is resolved depends on which focus observers are installed.

Add [`PointerFocusPlugin`] to enable it. Requires the `bevy_picking` feature.



## bevy_input_focus::set_initial_focus

*Function*

If no entity is focused, sets the focus to the primary window, if any.

```rust
fn set_initial_focus(input_focus: ResMut<InputFocus>, window: Single<Entity, With<bevy_window::PrimaryWindow>>)
```



## Module: tab_navigation

This module provides a framework for handling linear tab-key navigation in Bevy applications.

The rules of tabbing are derived from the HTML specification, and are as follows:

* An index >= 0 means that the entity is tabbable via sequential navigation.
  The order of tabbing is determined by the index, with lower indices being tabbed first.
  If two entities have the same index, then the order is determined by the order of
  the entities in the ECS hierarchy (as determined by Parent/Child).
* An index < 0 means that the entity is not focusable via sequential navigation, but
  can still be focused via direct selection.

Tabbable entities must be descendants of a [`TabGroup`] entity, which is a component that
marks a tree of entities as containing tabbable elements. The order of tab groups
is determined by the [`TabGroup::order`] field, with lower orders being tabbed first. Modal tab groups
are used for UI elements that should only tab within themselves, such as modal dialog boxes.

To enable automatic tabbing, add the
[`TabNavigationPlugin`] and [`InputDispatchPlugin`](crate::InputDispatchPlugin) to your app.
This will install a keyboard event observer on the primary window which automatically handles
tab navigation for you.

Alternatively, if you want to have more control over tab navigation, or are using an input-action-mapping framework,
you can use the [`TabNavigation`] system parameter directly instead.
This object can be injected into your systems, and provides a [`navigate`](`TabNavigation::navigate`) method which can be
used to navigate between focusable entities.



