**bevy_winit**

# Module: bevy_winit

## Contents

**Modules**

- [`accessibility`](#accessibility) - Helpers for mapping window entities to accessibility types
- [`converters`](#converters) - Helpers for mapping between winit and bevy types

**Structs**

- [`DisplayHandleWrapper`](#displayhandlewrapper) - A wrapper around [`winit::event_loop::OwnedDisplayHandle`]
- [`EventLoopProxyWrapper`](#eventloopproxywrapper) - A wrapper type around [`winit::event_loop::EventLoopProxy`] with the specific
- [`RawWinitWindowEvent`](#rawwinitwindowevent) - The original window event as produced by Winit. This is meant as an escape
- [`WinitPlugin`](#winitplugin) - A [`Plugin`] that uses `winit` to create and manage windows, and receive window and input

**Enums**

- [`WinitUserEvent`](#winituserevent) - Events that can be sent to perform actions inside the winit event loop.

**Constants**

- [`WINIT_WINDOWS`](#winit_windows) - Temporary storage of WinitWindows data to replace usage of `!Send` resources. This will be replaced with proper

**Type Aliases**

- [`CreateMonitorParams`](#createmonitorparams) - The parameters of the [`create_monitors`] system.
- [`CreateWindowParams`](#createwindowparams) - The parameters of the [`create_windows`] system.

---

## bevy_winit::CreateMonitorParams

*Type Alias*: `(Commands<'w, 's>, ResMut<'w, WinitMonitors>)`

The parameters of the [`create_monitors`] system.



## bevy_winit::CreateWindowParams

*Type Alias*: `(Commands<'w, 's>, Query<'w, 's, (Entity, &'static  mut bevy_window::Window, &'static bevy_window::CursorOptions, Option<&'static bevy_window::RawHandleWrapperHolder>), Added<bevy_window::Window>>, MessageWriter<'w, bevy_window::WindowCreated>, ResMut<'w, crate::WinitActionRequestHandlers>, Res<'w, bevy_a11y::AccessibilityRequested>, Res<'w, WinitMonitors>)`

The parameters of the [`create_windows`] system.



## bevy_winit::DisplayHandleWrapper

*Struct*

A wrapper around [`winit::event_loop::OwnedDisplayHandle`]

The `DisplayHandleWrapper` can be used to build integrations that rely on direct
access to the display handle

Use `Res<DisplayHandleWrapper>` to receive this resource.

**Tuple Struct**: `(winit::event_loop::OwnedDisplayHandle)`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_winit::EventLoopProxyWrapper

*Struct*

A wrapper type around [`winit::event_loop::EventLoopProxy`] with the specific
[`winit::event::Event::UserEvent`] used in the [`WinitPlugin`].

The `EventLoopProxy` can be used to request a redraw from outside bevy.

Use `Res<EventLoopProxyWrapper>` to retrieve this resource.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_winit::RawWinitWindowEvent

*Struct*

The original window event as produced by Winit. This is meant as an escape
hatch for power users that wish to add custom Winit integrations.
If you want to process events for your app or game, you should instead use
`bevy::window::WindowEvent`, or one of its sub-events.

When you receive this event it has already been handled by Bevy's main loop.
Sending these events will NOT cause them to be processed by Bevy.

**Fields:**
- `window_id: winit::window::WindowId` - The window for which the event was fired.
- `event: winit::event::WindowEvent` - The raw winit window event.

**Traits:** Message

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_winit::WINIT_WINDOWS

*Constant*: `$crate::thread::LocalKey<core::cell::RefCell<WinitWindows>>`

Temporary storage of WinitWindows data to replace usage of `!Send` resources. This will be replaced with proper
storage of `!Send` data after issue #17667 is complete.



## bevy_winit::WinitPlugin

*Struct*

A [`Plugin`] that uses `winit` to create and manage windows, and receive window and input
events.

This plugin will add systems and resources that sync with the `winit` backend and also
replace the existing [`App`] runner with one that constructs an [event loop](EventLoop) to
receive window and input events from the OS.

**Fields:**
- `run_on_any_thread: bool` - Allows the window (and the event loop) to be created on any thread

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn name(self: &Self) -> &str`
  - `fn build(self: &Self, app: & mut App)`



## bevy_winit::WinitUserEvent

*Enum*

Events that can be sent to perform actions inside the winit event loop.

Sent via the [`EventLoopProxyWrapper`] resource.

# Example

```
# use bevy_ecs::prelude::*;
# use bevy_winit::{EventLoopProxyWrapper, WinitUserEvent};
fn wakeup_system(event_loop_proxy: Res<EventLoopProxyWrapper>) -> Result {
    event_loop_proxy.send_event(WinitUserEvent::WakeUp)?;

    Ok(())
}
```

**Variants:**
- `WakeUp` - Dummy event that just wakes up the winit event loop
- `WindowAdded` - Tell winit that a window needs to be created

**Traits:** Copy

**Trait Implementations:**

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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`



## Module: accessibility

Helpers for mapping window entities to accessibility types



## Module: converters

Helpers for mapping between winit and bevy types



