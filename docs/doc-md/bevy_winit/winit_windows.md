**bevy_winit > winit_windows**

# Module: winit_windows

## Contents

**Structs**

- [`WinitWindows`](#winitwindows) - A resource mapping window entities to their `winit`-backend [`Window`](winit::window::Window)

**Functions**

- [`get_selected_videomode`](#get_selected_videomode) - Returns some [`winit::monitor::VideoModeHandle`] given a [`MonitorHandle`] and a
- [`select_monitor`](#select_monitor) - Selects a monitor based on the given [`MonitorSelection`].
- [`winit_window_position`](#winit_window_position) - Compute the physical window position for a given [`WindowPosition`].

---

## bevy_winit::winit_windows::WinitWindows

*Struct*

A resource mapping window entities to their `winit`-backend [`Window`](winit::window::Window)
states.

**Fields:**
- `windows: bevy_platform::collections::HashMap<winit::WindowId, bevy_window::WindowWrapper<winit::Window>>` - Stores [`winit`] windows by window identifier.
- `entity_to_winit: bevy_ecs::entity::EntityHashMap<winit::WindowId>` - Maps entities to `winit` window identifiers.
- `winit_to_entity: bevy_platform::collections::HashMap<winit::WindowId, bevy_ecs::entity::Entity>` - Maps `winit` window identifiers to entities.

**Methods:**

- `fn new() -> Self` - Creates a new instance of `WinitWindows`.
- `fn create_window(self: & mut Self, event_loop: &ActiveEventLoop, entity: Entity, window: &Window, cursor_options: &CursorOptions, adapters: & mut AccessKitAdapters, handlers: & mut WinitActionRequestHandlers, accessibility_requested: &AccessibilityRequested, monitors: &WinitMonitors) -> &WindowWrapper<WinitWindow>` - Creates a `winit` window and associates it with our entity.
- `fn get_window(self: &Self, entity: Entity) -> Option<&WindowWrapper<WinitWindow>>` - Get the winit window that is associated with our entity.
- `fn get_window_entity(self: &Self, winit_id: WindowId) -> Option<Entity>` - Get the entity associated with the winit window id.
- `fn remove_window(self: & mut Self, entity: Entity) -> Option<WindowWrapper<WinitWindow>>` - Remove a window from winit.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_winit::winit_windows::get_selected_videomode

*Function*

Returns some [`winit::monitor::VideoModeHandle`] given a [`MonitorHandle`] and a
[`VideoModeSelection`] or None if no valid matching video mode was found.

```rust
fn get_selected_videomode(monitor: &winit::MonitorHandle, selection: &bevy_window::VideoModeSelection) -> Option<winit::VideoModeHandle>
```



## bevy_winit::winit_windows::select_monitor

*Function*

Selects a monitor based on the given [`MonitorSelection`].

```rust
fn select_monitor(monitors: &crate::winit_monitors::WinitMonitors, primary_monitor: Option<winit::MonitorHandle>, current_monitor: Option<winit::MonitorHandle>, monitor_selection: &bevy_window::MonitorSelection) -> Option<winit::MonitorHandle>
```



## bevy_winit::winit_windows::winit_window_position

*Function*

Compute the physical window position for a given [`WindowPosition`].

```rust
fn winit_window_position(position: &bevy_window::WindowPosition, resolution: &bevy_window::WindowResolution, monitors: &crate::winit_monitors::WinitMonitors, primary_monitor: Option<winit::MonitorHandle>, current_monitor: Option<winit::MonitorHandle>) -> Option<winit::PhysicalPosition<i32>>
```



