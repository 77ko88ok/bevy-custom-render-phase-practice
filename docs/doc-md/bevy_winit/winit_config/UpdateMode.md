**bevy_winit > winit_config > UpdateMode**

# Module: winit_config::UpdateMode

## Contents

**Functions**

- [`reactive`](#reactive) - Reactive mode, will update the app for any kind of event
- [`reactive_low_power`](#reactive_low_power) - Low power mode

---

## bevy_winit::winit_config::UpdateMode::reactive

*Function*

Reactive mode, will update the app for any kind of event

```rust
fn reactive(wait: Duration) -> Self
```



## bevy_winit::winit_config::UpdateMode::reactive_low_power

*Function*

Low power mode

Unlike [`Reactive`](`UpdateMode::reactive()`), this will ignore events that
don't come from interacting with a window, like [`MouseMotion`](winit::event::DeviceEvent::MouseMotion).
Use this if, for example, you only want your app to update when the mouse cursor is
moving over a window, not just moving in general. This can greatly reduce power consumption.

```rust
fn reactive_low_power(wait: Duration) -> Self
```



