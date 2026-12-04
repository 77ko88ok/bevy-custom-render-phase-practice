**bevy_picking > input**

# Module: input

## Contents

**Modules**

- [`prelude`](#prelude) - The picking input prelude.

**Structs**

- [`PointerInputPlugin`](#pointerinputplugin) - Adds mouse and touch inputs for picking pointers to your app. This is a default input plugin,
- [`PointerInputSettings`](#pointerinputsettings) - Settings for enabling and disabling updating mouse and touch inputs for picking

**Functions**

- [`deactivate_touch_pointers`](#deactivate_touch_pointers) - Deactivates unused touch pointers.
- [`mouse_pick_events`](#mouse_pick_events) - Sends mouse pointer events to be processed by the core plugin
- [`spawn_mouse_pointer`](#spawn_mouse_pointer) - Spawns the default mouse pointer.
- [`touch_pick_events`](#touch_pick_events) - Sends touch pointer events to be consumed by the core plugin

---

## bevy_picking::input::PointerInputPlugin

*Struct*

Adds mouse and touch inputs for picking pointers to your app. This is a default input plugin,
that you can replace with your own plugin as needed.

Toggling mouse input or touch input can be done at runtime by modifying
[`PointerInputSettings`] resource.

[`PointerInputSettings`] can be initialized with custom values, but will be
initialized with default values if it is not present at the moment this is
added to the app.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_picking::input::PointerInputSettings

*Struct*

Settings for enabling and disabling updating mouse and touch inputs for picking

## Custom initialization
```
# use bevy_app::App;
# use bevy_picking::input::{PointerInputSettings,PointerInputPlugin};
App::new()
    .insert_resource(PointerInputSettings {
        is_touch_enabled: false,
        is_mouse_enabled: true,
    })
    // or DefaultPlugins
    .add_plugins(PointerInputPlugin);
```

**Fields:**
- `is_touch_enabled: bool` - Should touch inputs be updated?
- `is_mouse_enabled: bool` - Should mouse inputs be updated?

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
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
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
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`



## bevy_picking::input::deactivate_touch_pointers

*Function*

Deactivates unused touch pointers.

Because each new touch gets assigned a new ID, we need to remove the pointers associated with
touches that are no longer active.

```rust
fn deactivate_touch_pointers(commands: Commands, despawn_list: Local<bevy_platform::collections::HashSet<(Entity, crate::pointer::PointerId)>>, pointers: Query<(Entity, &crate::pointer::PointerId)>, touches: MessageReader<bevy_input::TouchInput>)
```



## bevy_picking::input::mouse_pick_events

*Function*

Sends mouse pointer events to be processed by the core plugin

```rust
fn mouse_pick_events(window_events: MessageReader<bevy_window::WindowEvent>, primary_window: Query<Entity, With<bevy_window::PrimaryWindow>>, cursor_last: Local<bevy_math::Vec2>, pointer_inputs: MessageWriter<crate::pointer::PointerInput>)
```



## Module: prelude

The picking input prelude.

This includes the most common types in this module, re-exported for your convenience.



## bevy_picking::input::spawn_mouse_pointer

*Function*

Spawns the default mouse pointer.

```rust
fn spawn_mouse_pointer(commands: Commands)
```



## bevy_picking::input::touch_pick_events

*Function*

Sends touch pointer events to be consumed by the core plugin

```rust
fn touch_pick_events(window_events: MessageReader<bevy_window::WindowEvent>, primary_window: Query<Entity, With<bevy_window::PrimaryWindow>>, touch_cache: Local<bevy_platform::collections::HashMap<u64, bevy_input::TouchInput>>, commands: Commands, pointer_inputs: MessageWriter<crate::pointer::PointerInput>)
```



