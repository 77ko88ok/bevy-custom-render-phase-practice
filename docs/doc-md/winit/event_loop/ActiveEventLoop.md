**winit > event_loop > ActiveEventLoop**

# Module: event_loop::ActiveEventLoop

## Contents

**Functions**

- [`available_monitors`](#available_monitors) - Returns the list of all the monitors available on the system.
- [`create_window`](#create_window) - Create the window.
- [`exit`](#exit) - This exits the event loop.
- [`listen_device_events`](#listen_device_events) - Change if or when [`DeviceEvent`]s are captured.
- [`primary_monitor`](#primary_monitor) - Returns the primary monitor of the system.
- [`set_control_flow`](#set_control_flow) - Sets the [`ControlFlow`].

---

## winit::event_loop::ActiveEventLoop::available_monitors

*Function*

Returns the list of all the monitors available on the system.

```rust
fn available_monitors(self: &Self) -> impl Trait
```



## winit::event_loop::ActiveEventLoop::create_window

*Function*

Create the window.

Possible causes of error include denied permission, incompatible system, and lack of memory.

## Platform-specific

- **Web:** The window is created but not inserted into the web page automatically. Please
  see the web platform module for more information.

```rust
fn create_window(self: &Self, window_attributes: WindowAttributes) -> Result<Window, OsError>
```



## winit::event_loop::ActiveEventLoop::exit

*Function*

This exits the event loop.

See [`LoopExiting`][Event::LoopExiting].

```rust
fn exit(self: &Self)
```



## winit::event_loop::ActiveEventLoop::listen_device_events

*Function*

Change if or when [`DeviceEvent`]s are captured.

Since the [`DeviceEvent`] capture can lead to high CPU usage for unfocused windows, winit
will ignore them by default for unfocused windows on Linux/BSD. This method allows changing
this at runtime to explicitly capture them again.

## Platform-specific

- **Wayland / macOS / iOS / Android / Orbital:** Unsupported.

[`DeviceEvent`]: crate::event::DeviceEvent

```rust
fn listen_device_events(self: &Self, allowed: DeviceEvents)
```



## winit::event_loop::ActiveEventLoop::primary_monitor

*Function*

Returns the primary monitor of the system.

Returns `None` if it can't identify any monitor as a primary one.

## Platform-specific

**Wayland / Web:** Always returns `None`.

```rust
fn primary_monitor(self: &Self) -> Option<MonitorHandle>
```



## winit::event_loop::ActiveEventLoop::set_control_flow

*Function*

Sets the [`ControlFlow`].

```rust
fn set_control_flow(self: &Self, control_flow: ControlFlow)
```



