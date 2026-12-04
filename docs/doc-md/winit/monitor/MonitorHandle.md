**winit > monitor > MonitorHandle**

# Module: monitor::MonitorHandle

## Contents

**Functions**

- [`scale_factor`](#scale_factor) - Returns the scale factor of the underlying monitor. To map logical pixels to physical
- [`video_modes`](#video_modes) - Returns all fullscreen video modes supported by this monitor.

---

## winit::monitor::MonitorHandle::scale_factor

*Function*

Returns the scale factor of the underlying monitor. To map logical pixels to physical
pixels and vice versa, use [`Window::scale_factor`].

See the [`dpi`] module for more information.

## Platform-specific

- **X11:** Can be overridden using the `WINIT_X11_SCALE_FACTOR` environment variable.
- **Wayland:** May differ from [`Window::scale_factor`].
- **Android:** Always returns 1.0.

[`Window::scale_factor`]: crate::window::Window::scale_factor

```rust
fn scale_factor(self: &Self) -> f64
```



## winit::monitor::MonitorHandle::video_modes

*Function*

Returns all fullscreen video modes supported by this monitor.

## Platform-specific

- **Web:** Always returns an empty iterator

```rust
fn video_modes(self: &Self) -> impl Trait
```



