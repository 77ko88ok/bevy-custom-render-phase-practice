**accesskit_winit**

# Module: accesskit_winit

## Contents

**Structs**

- [`Adapter`](#adapter)
- [`Event`](#event)

**Enums**

- [`WindowEvent`](#windowevent)

---

## accesskit_winit::Adapter

*Struct*

**Methods:**

- `fn with_event_loop_proxy<T>(event_loop: &ActiveEventLoop, window: &Window, proxy: EventLoopProxy<T>) -> Self` - Creates a new AccessKit adapter for a winit window. This must be done
- `fn with_direct_handlers<impl 'static + ActivationHandler + Send, impl 'static + ActionHandler + Send, impl 'static + DeactivationHandler + Send>(event_loop: &ActiveEventLoop, window: &Window, activation_handler: impl Trait, action_handler: impl Trait, deactivation_handler: impl Trait) -> Self` - Creates a new AccessKit adapter for a winit window. This must be done
- `fn with_mixed_handlers<T, impl 'static + ActivationHandler + Send>(event_loop: &ActiveEventLoop, window: &Window, activation_handler: impl Trait, proxy: EventLoopProxy<T>) -> Self` - Creates a new AccessKit adapter for a winit window. This must be done
- `fn process_event(self: & mut Self, window: &Window, event: &WinitWindowEvent)` - Allows reacting to window events.
- `fn update_if_active<impl FnOnce() -> TreeUpdate>(self: & mut Self, updater: impl Trait)` - If and only if the tree has been initialized, call the provided function



## accesskit_winit::Event

*Struct*

**Fields:**
- `window_id: winit::WindowId`
- `window_event: WindowEvent`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## accesskit_winit::WindowEvent

*Enum*

**Variants:**
- `InitialTreeRequested`
- `ActionRequested(accesskit::ActionRequest)`
- `AccessibilityDeactivated`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



