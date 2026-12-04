**winit > window > WindowAttributes**

# Module: window::WindowAttributes

## Contents

**Functions**

- [`with_parent_window`](#with_parent_window) - Build window with parent window.
- [`with_transparent`](#with_transparent) - Sets whether the background of the window should be transparent.
- [`with_visible`](#with_visible) - Sets whether the window will be initially visible or hidden.

---

## winit::window::WindowAttributes::with_parent_window

*Function*

Build window with parent window.

The default is `None`.

## Safety

`parent_window` must be a valid window handle.

## Platform-specific

- **Windows** : A child window has the WS_CHILD style and is confined
  to the client area of its parent window. For more information, see
  <https://docs.microsoft.com/en-us/windows/win32/winmsg/window-features#child-windows>
- **X11**: A child window is confined to the client area of its parent window.
- **Android / iOS / Wayland / Web:** Unsupported.

```rust
fn with_parent_window(self: Self, parent_window: Option<rwh_06::RawWindowHandle>) -> Self
```



## winit::window::WindowAttributes::with_transparent

*Function*

Sets whether the background of the window should be transparent.

If this is `true`, writing colors with alpha values different than
`1.0` will produce a transparent window. On some platforms this
is more of a hint for the system and you'd still have the alpha
buffer. To control it see [`Window::set_transparent`].

The default is `false`.

```rust
fn with_transparent(self: Self, transparent: bool) -> Self
```



## winit::window::WindowAttributes::with_visible

*Function*

Sets whether the window will be initially visible or hidden.

The default is to show the window.

See [`Window::set_visible`] for details.

```rust
fn with_visible(self: Self, visible: bool) -> Self
```



