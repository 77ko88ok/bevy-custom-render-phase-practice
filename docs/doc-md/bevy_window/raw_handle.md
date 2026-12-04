**bevy_window > raw_handle**

# Module: raw_handle

## Contents

**Structs**

- [`RawHandleWrapper`](#rawhandlewrapper) - A wrapper over [`RawWindowHandle`] and [`RawDisplayHandle`] that allows us to safely pass it across threads.
- [`RawHandleWrapperHolder`](#rawhandlewrapperholder) - Holder of the [`RawHandleWrapper`] with wrappers, to allow use in asynchronous context
- [`ThreadLockedRawWindowHandleWrapper`](#threadlockedrawwindowhandlewrapper) - A [`RawHandleWrapper`] that cannot be sent across threads.
- [`WindowWrapper`](#windowwrapper) - A wrapper over a window.

---

## bevy_window::raw_handle::RawHandleWrapper

*Struct*

A wrapper over [`RawWindowHandle`] and [`RawDisplayHandle`] that allows us to safely pass it across threads.

Depending on the platform, the underlying pointer-containing handle cannot be used on all threads,
and so we cannot simply make it (or any type that has a safe operation to get a [`RawWindowHandle`] or [`RawDisplayHandle`])
thread-safe.

**Methods:**

- `fn new<W>(window: &WindowWrapper<W>) -> Result<RawHandleWrapper, HandleError>` - Creates a `RawHandleWrapper` from a `WindowWrapper`.
- `fn get_handle(self: &Self) -> ThreadLockedRawWindowHandleWrapper` - Returns a [`HasWindowHandle`] + [`HasDisplayHandle`] impl, which exposes [`WindowHandle`] and [`DisplayHandle`].
- `fn get_window_handle(self: &Self) -> RawWindowHandle` - Gets the stored window handle.
- `fn set_window_handle(self: & mut Self, window_handle: RawWindowHandle) -> & mut Self` - Sets the window handle.
- `fn get_display_handle(self: &Self) -> RawDisplayHandle` - Gets the stored display handle
- `fn set_display_handle(self: & mut Self, display_handle: RawDisplayHandle) -> & mut Self` - Sets the display handle.

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_window::raw_handle::RawHandleWrapperHolder

*Struct*

Holder of the [`RawHandleWrapper`] with wrappers, to allow use in asynchronous context

**Tuple Struct**: `(alloc::sync::Arc<bevy_platform::sync::Mutex<Option<RawHandleWrapper>>>)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_window::raw_handle::ThreadLockedRawWindowHandleWrapper

*Struct*

A [`RawHandleWrapper`] that cannot be sent across threads.

This safely exposes [`RawWindowHandle`] and [`RawDisplayHandle`], but care must be taken to ensure that the construction itself is correct.

This can only be constructed via the [`RawHandleWrapper::get_handle()`] method;
be sure to read the safety docs there about platform-specific limitations.
In many cases, this should only be constructed on the main thread.

**Tuple Struct**: `()`

**Trait Implementations:**

- **HasWindowHandle**
  - `fn window_handle(self: &Self) -> Result<WindowHandle, HandleError>`
- **HasDisplayHandle**
  - `fn display_handle(self: &Self) -> Result<DisplayHandle, HandleError>`



## bevy_window::raw_handle::WindowWrapper

*Struct*

A wrapper over a window.

This allows us to extend the lifetime of the window, so it doesn't get eagerly dropped while a
pipelined renderer still has frames in flight that need to draw to it.

This is achieved by storing a shared reference to the window in the [`RawHandleWrapper`],
which gets picked up by the renderer during extraction.

**Generic Parameters:**
- W

**Methods:**

- `fn new(window: W) -> WindowWrapper<W>` - Creates a `WindowWrapper` from a window.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



