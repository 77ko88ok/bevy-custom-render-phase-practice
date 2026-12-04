**bevy_input > button_input**

# Module: button_input

## Contents

**Structs**

- [`ButtonInput`](#buttoninput) - A "press-able" input of type `T`.

---

## bevy_input::button_input::ButtonInput

*Struct*

A "press-able" input of type `T`.

## Usage

This type can be used as a resource to keep the current state of an input, by reacting to
events from the input. For a given input value:

* [`ButtonInput::pressed`] will return `true` between a press and a release event.
* [`ButtonInput::just_pressed`] will return `true` for one frame after a press event.
* [`ButtonInput::just_released`] will return `true` for one frame after a release event.

## Multiple systems

In case multiple systems are checking for [`ButtonInput::just_pressed`] or [`ButtonInput::just_released`]
but only one should react, for example when modifying a
[`Resource`], you should consider clearing the input state, either by:

* Using [`ButtonInput::clear_just_pressed`] or [`ButtonInput::clear_just_released`] instead.
* Calling [`ButtonInput::clear`] or [`ButtonInput::reset`] immediately after the state change.

## Performance

For all operations, the following conventions are used:
- **n** is the number of stored inputs.
- **m** is the number of input arguments passed to the method.
- **\***-suffix denotes an amortized cost.
- **~**-suffix denotes an expected cost.

See Rust's [std::collections doc on performance](https://doc.rust-lang.org/std/collections/index.html#performance) for more details on the conventions used here.

| **[`ButtonInput`] operations**          | **Computational complexity** |
|-----------------------------------|------------------------------------|
| [`ButtonInput::any_just_pressed`]       | *O*(m)~                      |
| [`ButtonInput::any_just_released`]      | *O*(m)~                      |
| [`ButtonInput::any_pressed`]            | *O*(m)~                      |
| [`ButtonInput::get_just_pressed`]       | *O*(n)                       |
| [`ButtonInput::get_just_released`]      | *O*(n)                       |
| [`ButtonInput::get_pressed`]            | *O*(n)                       |
| [`ButtonInput::just_pressed`]           | *O*(1)~                      |
| [`ButtonInput::just_released`]          | *O*(1)~                      |
| [`ButtonInput::pressed`]                | *O*(1)~                      |
| [`ButtonInput::press`]                  | *O*(1)~*                     |
| [`ButtonInput::release`]                | *O*(1)~*                     |
| [`ButtonInput::release_all`]            | *O*(n)~*                     |
| [`ButtonInput::clear_just_pressed`]     | *O*(1)~                      |
| [`ButtonInput::clear_just_released`]    | *O*(1)~                      |
| [`ButtonInput::reset_all`]              | *O*(n)                       |
| [`ButtonInput::clear`]                  | *O*(n)                       |

## Window focus

`ButtonInput<KeyCode>` is tied to window focus. For example, if the user holds a button
while the window loses focus, [`ButtonInput::just_released`] will be triggered. Similarly if the window
regains focus, [`ButtonInput::just_pressed`] will be triggered.

`ButtonInput<GamepadButton>` is independent of window focus.

## Examples

Reading and checking against the current set of pressed buttons:
```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, Update};
# use bevy_ecs::{prelude::{IntoScheduleConfigs, Res, Resource, resource_changed}, schedule::SystemCondition};
# use bevy_input::{ButtonInput, prelude::{KeyCode, MouseButton}};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Update,
            print_mouse.run_if(resource_changed::<ButtonInput<MouseButton>>),
        )
        .add_systems(
            Update,
            print_keyboard.run_if(resource_changed::<ButtonInput<KeyCode>>),
        )
        .run();
}

fn print_mouse(mouse: Res<ButtonInput<MouseButton>>) {
    println!("Mouse: {:?}", mouse.get_pressed().collect::<Vec<_>>());
}

fn print_keyboard(keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
        && keyboard.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
        && keyboard.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
        && keyboard.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight])
        && keyboard.pressed(KeyCode::KeyL)
    {
        println!("On Windows this opens LinkedIn.");
    } else {
        println!("keyboard: {:?}", keyboard.get_pressed().collect::<Vec<_>>());
    }
}
```

## Note

When adding this resource for a new input type, you should:

* Call the [`ButtonInput::press`] method for each press event.
* Call the [`ButtonInput::release`] method for each release event.
* Call the [`ButtonInput::clear`] method at each frame start, before processing events.

Note: Calling `clear` from a [`ResMut`] will trigger change detection.
It may be preferable to use [`DetectChangesMut::bypass_change_detection`]
to avoid causing the resource to always be marked as changed.

[`ResMut`]: bevy_ecs::system::ResMut
[`DetectChangesMut::bypass_change_detection`]: bevy_ecs::change_detection::DetectChangesMut::bypass_change_detection

**Generic Parameters:**
- T

**Methods:**

- `fn press(self: & mut Self, input: T)` - Registers a press for the given `input`.
- `fn pressed(self: &Self, input: T) -> bool` - Returns `true` if the `input` has been pressed.
- `fn any_pressed<impl IntoIterator<Item = T>>(self: &Self, inputs: impl Trait) -> bool` - Returns `true` if any item in `inputs` has been pressed.
- `fn all_pressed<impl IntoIterator<Item = T>>(self: &Self, inputs: impl Trait) -> bool` - Returns `true` if all items in `inputs` have been pressed.
- `fn release(self: & mut Self, input: T)` - Registers a release for the given `input`.
- `fn release_all(self: & mut Self)` - Registers a release for all currently pressed inputs.
- `fn just_pressed(self: &Self, input: T) -> bool` - Returns `true` if the `input` has been pressed during the current frame.
- `fn any_just_pressed<impl IntoIterator<Item = T>>(self: &Self, inputs: impl Trait) -> bool` - Returns `true` if any item in `inputs` has been pressed during the current frame.
- `fn clear_just_pressed(self: & mut Self, input: T) -> bool` - Clears the `just_pressed` state of the `input` and returns `true` if the `input` has just been pressed.
- `fn just_released(self: &Self, input: T) -> bool` - Returns `true` if the `input` has been released during the current frame.
- `fn any_just_released<impl IntoIterator<Item = T>>(self: &Self, inputs: impl Trait) -> bool` - Returns `true` if any item in `inputs` has just been released.
- `fn all_just_released<impl IntoIterator<Item = T>>(self: &Self, inputs: impl Trait) -> bool` - Returns `true` if all items in `inputs` have just been released.
- `fn all_just_pressed<impl IntoIterator<Item = T>>(self: &Self, inputs: impl Trait) -> bool` - Returns `true` if all items in `inputs` have been just pressed.
- `fn clear_just_released(self: & mut Self, input: T) -> bool` - Clears the `just_released` state of the `input` and returns `true` if the `input` has just been released.
- `fn reset(self: & mut Self, input: T)` - Clears the `pressed`, `just_pressed` and `just_released` data of the `input`.
- `fn reset_all(self: & mut Self)` - Clears the `pressed`, `just_pressed`, and `just_released` data for every input.
- `fn clear(self: & mut Self)` - Clears the `just pressed` and `just released` data for every input.
- `fn get_pressed(self: &Self) -> impl Trait` - An iterator visiting every pressed input in arbitrary order.
- `fn get_just_pressed(self: &Self) -> impl Trait` - An iterator visiting every just pressed input in arbitrary order.
- `fn get_just_released(self: &Self) -> impl Trait` - An iterator visiting every just released input in arbitrary order.

**Traits:** Resource

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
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
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Default**
  - `fn default() -> Self`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`



