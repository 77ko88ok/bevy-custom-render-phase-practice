**bevy_winit > system**

# Module: system

## Contents

**Functions**

- [`create_monitors`](#create_monitors) - Synchronize available monitors as reported by [`winit`] with [`Monitor`] entities in the world.
- [`create_windows`](#create_windows) - Creates new windows on the [`winit`] backend for each entity with a newly-added

---

## bevy_winit::system::create_monitors

*Function*

Synchronize available monitors as reported by [`winit`] with [`Monitor`] entities in the world.

```rust
fn create_monitors(event_loop: &winit::event_loop::ActiveEventLoop, (commands, monitors): bevy_ecs::SystemParamItem<crate::CreateMonitorParams>)
```



## bevy_winit::system::create_windows

*Function*

Creates new windows on the [`winit`] backend for each entity with a newly-added
[`Window`] component.

If any of these entities are missing required components, those will be added with their
default values.

```rust
fn create_windows(event_loop: &winit::event_loop::ActiveEventLoop, (commands, created_windows, window_created_events, handlers, accessibility_requested, monitors): bevy_ecs::SystemParamItem<crate::CreateWindowParams>)
```



