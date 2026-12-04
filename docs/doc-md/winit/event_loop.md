**winit > event_loop**

# Module: event_loop

## Contents

**Structs**

- [`ActiveEventLoop`](#activeeventloop) - Target that associates windows with an [`EventLoop`].
- [`AsyncRequestSerial`](#asyncrequestserial) - A unique identifier of the winit's async request.
- [`EventLoop`](#eventloop) - Provides a way to retrieve events from the system and from the windows that were registered to
- [`EventLoopBuilder`](#eventloopbuilder) - Object that allows building the event loop.
- [`EventLoopClosed`](#eventloopclosed) - The error that is returned when an [`EventLoopProxy`] attempts to wake up an [`EventLoop`] that
- [`EventLoopProxy`](#eventloopproxy) - Used to send custom events to [`EventLoop`].
- [`OwnedDisplayHandle`](#owneddisplayhandle) - A proxy for the underlying display handle.

**Enums**

- [`ControlFlow`](#controlflow) - Set through [`ActiveEventLoop::set_control_flow()`].
- [`DeviceEvents`](#deviceevents) - Control when device events are captured.

---

## winit::event_loop::ActiveEventLoop

*Struct*

Target that associates windows with an [`EventLoop`].

This type exists to allow you to create new windows while Winit executes
your callback.

**Methods:**

- `fn create_window(self: &Self, window_attributes: WindowAttributes) -> Result<Window, OsError>` - Create the window.
- `fn create_custom_cursor(self: &Self, custom_cursor: CustomCursorSource) -> CustomCursor` - Create custom cursor.
- `fn available_monitors(self: &Self) -> impl Trait` - Returns the list of all the monitors available on the system.
- `fn primary_monitor(self: &Self) -> Option<MonitorHandle>` - Returns the primary monitor of the system.
- `fn listen_device_events(self: &Self, allowed: DeviceEvents)` - Change if or when [`DeviceEvent`]s are captured.
- `fn system_theme(self: &Self) -> Option<Theme>` - Returns the current system theme.
- `fn set_control_flow(self: &Self, control_flow: ControlFlow)` - Sets the [`ControlFlow`].
- `fn control_flow(self: &Self) -> ControlFlow` - Gets the current [`ControlFlow`].
- `fn exit(self: &Self)` - This exits the event loop.
- `fn exiting(self: &Self) -> bool` - Returns if the [`EventLoop`] is about to stop.
- `fn owned_display_handle(self: &Self) -> OwnedDisplayHandle` - Gets a persistent reference to the underlying platform display.

**Trait Implementations:**

- **HasDisplayHandle**
  - `fn display_handle(self: &Self) -> Result<rwh_06::DisplayHandle, rwh_06::HandleError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## winit::event_loop::AsyncRequestSerial

*Struct*

A unique identifier of the winit's async request.

This could be used to identify the async request once it's done
and a specific action must be taken.

One of the handling scenarios could be to maintain a working list
containing [`AsyncRequestSerial`] and some closure associated with it.
Then once event is arriving the working list is being traversed and a job
executed and removed from the list.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::event_loop::ControlFlow

*Enum*

Set through [`ActiveEventLoop::set_control_flow()`].

Indicates the desired behavior of the event loop after [`Event::AboutToWait`] is emitted.

Defaults to [`Wait`].

[`Wait`]: Self::Wait

**Variants:**
- `Poll` - When the current loop iteration finishes, immediately begin a new iteration regardless of
- `Wait` - When the current loop iteration finishes, suspend the thread until another event arrives.
- `WaitUntil(std::time::Instant)` - When the current loop iteration finishes, suspend the thread until either another event

**Methods:**

- `fn wait_duration(timeout: Duration) -> Self` - Creates a [`ControlFlow`] that waits until a timeout has expired.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## winit::event_loop::DeviceEvents

*Enum*

Control when device events are captured.

**Variants:**
- `Always` - Report device events regardless of window focus.
- `WhenFocused` - Only capture device events while the window is focused.
- `Never` - Never capture device events.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::event_loop::EventLoop

*Struct*

Provides a way to retrieve events from the system and from the windows that were registered to
the events loop.

An `EventLoop` can be seen more or less as a "context". Calling [`EventLoop::new`]
initializes everything that will be required to create windows. For example on Linux creating
an event loop opens a connection to the X or Wayland server.

To wake up an `EventLoop` from a another thread, see the [`EventLoopProxy`] docs.

Note that this cannot be shared across threads (due to platform-dependant logic
forbidding it), as such it is neither [`Send`] nor [`Sync`]. If you need cross-thread access,
the [`Window`] created from this _can_ be sent to an other thread, and the
[`EventLoopProxy`] allows you to wake up an `EventLoop` from another thread.

[`Window`]: crate::window::Window

**Generic Parameters:**
- T

**Methods:**

- `fn with_user_event() -> EventLoopBuilder<T>` - Start building a new event loop, with the given type as the user event
- `fn run<F>(self: Self, event_handler: F) -> Result<(), EventLoopError>` - See [`run_app`].
- `fn run_app<A>(self: Self, app: & mut A) -> Result<(), EventLoopError>` - Run the application with the event loop on the calling thread.
- `fn create_proxy(self: &Self) -> EventLoopProxy<T>` - Creates an [`EventLoopProxy`] that can be used to dispatch user events
- `fn owned_display_handle(self: &Self) -> OwnedDisplayHandle` - Gets a persistent reference to the underlying platform display.
- `fn listen_device_events(self: &Self, allowed: DeviceEvents)` - Change if or when [`DeviceEvent`]s are captured.
- `fn set_control_flow(self: &Self, control_flow: ControlFlow)` - Sets the [`ControlFlow`].
- `fn create_window(self: &Self, window_attributes: WindowAttributes) -> Result<Window, OsError>` - Create a window.
- `fn create_custom_cursor(self: &Self, custom_cursor: CustomCursorSource) -> CustomCursor` - Create custom cursor.
- `fn new() -> Result<EventLoop<()>, EventLoopError>` - Create the event loop.
- `fn builder() -> EventLoopBuilder<()>` - Start building a new event loop.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **HasDisplayHandle**
  - `fn display_handle(self: &Self) -> Result<rwh_06::DisplayHandle, rwh_06::HandleError>`
- **EventLoopExtRunOnDemand**
  - `fn run_on_demand<F>(self: & mut Self, event_handler: F) -> Result<(), EventLoopError>`
- **EventLoopExtPumpEvents**
  - `fn pump_events<F>(self: & mut Self, timeout: Option<Duration>, event_handler: F) -> PumpStatus`



## winit::event_loop::EventLoopBuilder

*Struct*

Object that allows building the event loop.

This is used to make specifying options that affect the whole application
easier. But note that constructing multiple event loops is not supported.

This can be created using [`EventLoop::new`] or [`EventLoop::with_user_event`].

**Generic Parameters:**
- T

**Methods:**

- `fn build(self: & mut Self) -> Result<EventLoop<T>, EventLoopError>` - Builds a new event loop.
- `fn new() -> Self` - Start building a new event loop.

**Trait Implementations:**

- **EventLoopBuilderExtWindows**
  - `fn with_any_thread(self: & mut Self, any_thread: bool) -> & mut Self`
  - `fn with_dpi_aware(self: & mut Self, dpi_aware: bool) -> & mut Self`
  - `fn with_msg_hook<F>(self: & mut Self, callback: F) -> & mut Self`
- **Default**
  - `fn default() -> Self`



## winit::event_loop::EventLoopClosed

*Struct*

The error that is returned when an [`EventLoopProxy`] attempts to wake up an [`EventLoop`] that
no longer exists.

Contains the original event given to [`EventLoopProxy::send_event`].

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::event_loop::EventLoopProxy

*Struct*

Used to send custom events to [`EventLoop`].

**Generic Parameters:**
- T

**Methods:**

- `fn send_event(self: &Self, event: T) -> Result<(), EventLoopClosed<T>>` - Send an event to the [`EventLoop`] from which this proxy was created. This emits a

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::event_loop::OwnedDisplayHandle

*Struct*

A proxy for the underlying display handle.

The purpose of this type is to provide a cheaply cloneable handle to the underlying
display handle. This is often used by graphics APIs to connect to the underlying APIs.
It is difficult to keep a handle to the [`EventLoop`] type or the [`ActiveEventLoop`]
type. In contrast, this type involves no lifetimes and can be persisted for as long as
needed.

For all platforms, this is one of the following:

- A zero-sized type that is likely optimized out.
- A reference-counted pointer to the underlying type.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **HasDisplayHandle**
  - `fn display_handle(self: &Self) -> Result<rwh_06::DisplayHandle, rwh_06::HandleError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



