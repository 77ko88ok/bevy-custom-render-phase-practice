**winit > window > Window**

# Module: window::Window

## Contents

**Functions**

- [`available_monitors`](#available_monitors) - Returns the list of all the monitors available on the system.
- [`id`](#id) - Returns an identifier unique to the window.
- [`inner_size`](#inner_size) - Returns the physical size of the window's client area.
- [`outer_position`](#outer_position) - Returns the position of the top-left hand corner of the window relative to the
- [`pre_present_notify`](#pre_present_notify) - Notify the windowing system before presenting to the window.
- [`request_inner_size`](#request_inner_size) - Request the new size for the window.
- [`request_redraw`](#request_redraw) - Queues a [`WindowEvent::RedrawRequested`] event to be emitted that aligns with the windowing
- [`scale_factor`](#scale_factor) - Returns the scale factor that can be used to map logical pixels to physical pixels, and
- [`set_blur`](#set_blur) - Change the window blur state.
- [`set_cursor`](#set_cursor) - Modifies the cursor icon of the window.
- [`set_cursor_grab`](#set_cursor_grab) - Set grabbing [mode][CursorGrabMode] on the cursor preventing it from leaving the window.
- [`set_decorations`](#set_decorations) - Turn window decorations on or off.
- [`set_enabled_buttons`](#set_enabled_buttons) - Sets the enabled window buttons.
- [`set_fullscreen`](#set_fullscreen) - Sets the window to fullscreen or back.
- [`set_ime_allowed`](#set_ime_allowed) - Sets whether the window should get IME events
- [`set_ime_cursor_area`](#set_ime_cursor_area) - Set the IME cursor editing area, where the `position` is the top left corner of that area
- [`set_ime_purpose`](#set_ime_purpose) - Sets the IME purpose for the window using [`ImePurpose`].
- [`set_max_inner_size`](#set_max_inner_size) - Sets a maximum dimension size for the window.
- [`set_maximized`](#set_maximized) - Sets the window to maximized or back.
- [`set_min_inner_size`](#set_min_inner_size) - Sets a minimum dimension size for the window.
- [`set_outer_position`](#set_outer_position) - Modifies the position of the window.
- [`set_resizable`](#set_resizable) - Sets whether the window is resizable or not.
- [`set_resize_increments`](#set_resize_increments) - Sets window resize increments.
- [`set_theme`](#set_theme) - Set or override the window theme.
- [`set_title`](#set_title) - Modifies the title of the window.
- [`set_transparent`](#set_transparent) - Change the window transparency state.
- [`set_visible`](#set_visible) - Modifies the window's visibility.
- [`set_window_icon`](#set_window_icon) - Sets the window icon.

---

## winit::window::Window::available_monitors

*Function*

Returns the list of all the monitors available on the system.

This is the same as [`ActiveEventLoop::available_monitors`], and is provided for
convenience.

[`ActiveEventLoop::available_monitors`]: crate::event_loop::ActiveEventLoop::available_monitors

```rust
fn available_monitors(self: &Self) -> impl Trait
```



## winit::window::Window::id

*Function*

Returns an identifier unique to the window.

```rust
fn id(self: &Self) -> WindowId
```



## winit::window::Window::inner_size

*Function*

Returns the physical size of the window's client area.

The client area is the content of the window, excluding the title bar and borders.

## Platform-specific

- **iOS:** Can only be called on the main thread. Returns the `PhysicalSize` of the window's
  [safe area] in screen space coordinates.
- **Web:** Returns the size of the canvas element. Doesn't account for CSS [`transform`].

[safe area]: https://developer.apple.com/documentation/uikit/uiview/2891103-safeareainsets?language=objc
[`transform`]: https://developer.mozilla.org/en-US/docs/Web/CSS/transform

```rust
fn inner_size(self: &Self) -> PhysicalSize<u32>
```



## winit::window::Window::outer_position

*Function*

Returns the position of the top-left hand corner of the window relative to the
top-left hand corner of the desktop.

Note that the top-left hand corner of the desktop is not necessarily the same as
the screen. If the user uses a desktop with multiple monitors, the top-left hand corner
of the desktop is the top-left hand corner of the monitor at the top-left of the desktop.

The coordinates can be negative if the top-left hand corner of the window is outside
of the visible screen region.

## Platform-specific

- **iOS:** Can only be called on the main thread. Returns the top left coordinates of the
  window in the screen space coordinate system.
- **Web:** Returns the top-left coordinates relative to the viewport.
- **Android / Wayland:** Always returns [`NotSupportedError`].

```rust
fn outer_position(self: &Self) -> Result<PhysicalPosition<i32>, NotSupportedError>
```



## winit::window::Window::pre_present_notify

*Function*

Notify the windowing system before presenting to the window.

You should call this event after your drawing operations, but before you submit
the buffer to the display or commit your drawings. Doing so will help winit to properly
schedule and make assumptions about its internal state. For example, it could properly
throttle [`WindowEvent::RedrawRequested`].

## Example

This example illustrates how it looks with OpenGL, but it applies to other graphics
APIs and software rendering.

```no_run
# use winit::window::Window;
# fn swap_buffers() {}
# fn scope(window: &Window) {
// Do the actual drawing with OpenGL.

// Notify winit that we're about to submit buffer to the windowing system.
window.pre_present_notify();

// Submit buffer to the windowing system.
swap_buffers();
# }
```

## Platform-specific

- **Android / iOS / X11 / Web / Windows / macOS / Orbital:** Unsupported.
- **Wayland:** Schedules a frame callback to throttle [`WindowEvent::RedrawRequested`].

[`WindowEvent::RedrawRequested`]: crate::event::WindowEvent::RedrawRequested

```rust
fn pre_present_notify(self: &Self)
```



## winit::window::Window::request_inner_size

*Function*

Request the new size for the window.

On platforms where the size is entirely controlled by the user the
applied size will be returned immediately, resize event in such case
may not be generated.

On platforms where resizing is disallowed by the windowing system, the current
inner size is returned immediately, and the user one is ignored.

When `None` is returned, it means that the request went to the display system,
and the actual size will be delivered later with the [`WindowEvent::Resized`].

See [`Window::inner_size`] for more information about the values.

The request could automatically un-maximize the window if it's maximized.

```no_run
# use winit::dpi::{LogicalSize, PhysicalSize};
# use winit::window::Window;
# fn scope(window: &Window) {
// Specify the size in logical dimensions like this:
let _ = window.request_inner_size(LogicalSize::new(400.0, 200.0));

// Or specify the size in physical dimensions like this:
let _ = window.request_inner_size(PhysicalSize::new(400, 200));
# }
```

## Platform-specific

- **Web:** Sets the size of the canvas element. Doesn't account for CSS [`transform`].

[`WindowEvent::Resized`]: crate::event::WindowEvent::Resized
[`transform`]: https://developer.mozilla.org/en-US/docs/Web/CSS/transform

```rust
fn request_inner_size<S>(self: &Self, size: S) -> Option<PhysicalSize<u32>>
```



## winit::window::Window::request_redraw

*Function*

Queues a [`WindowEvent::RedrawRequested`] event to be emitted that aligns with the windowing
system drawing loop.

This is the **strongly encouraged** method of redrawing windows, as it can integrate with
OS-requested redraws (e.g. when a window gets resized). To improve the event delivery
consider using [`Window::pre_present_notify`] as described in docs.

Applications should always aim to redraw whenever they receive a `RedrawRequested` event.

There are no strong guarantees about when exactly a `RedrawRequest` event will be emitted
with respect to other events, since the requirements can vary significantly between
windowing systems.

However as the event aligns with the windowing system drawing loop, it may not arrive in
same or even next event loop iteration.

## Platform-specific

- **Windows** This API uses `RedrawWindow` to request a `WM_PAINT` message and
  `RedrawRequested` is emitted in sync with any `WM_PAINT` messages.
- **iOS:** Can only be called on the main thread.
- **Wayland:** The events are aligned with the frame callbacks when
  [`Window::pre_present_notify`] is used.
- **Web:** [`WindowEvent::RedrawRequested`] will be aligned with the
  `requestAnimationFrame`.

[`WindowEvent::RedrawRequested`]: crate::event::WindowEvent::RedrawRequested

```rust
fn request_redraw(self: &Self)
```



## winit::window::Window::scale_factor

*Function*

Returns the scale factor that can be used to map logical pixels to physical pixels, and
vice versa.

Note that this value can change depending on user action (for example if the window is
moved to another screen); as such, tracking [`WindowEvent::ScaleFactorChanged`] events is
the most robust way to track the DPI you need to use to draw.

This value may differ from [`MonitorHandle::scale_factor`].

See the [`dpi`] crate for more information.

## Platform-specific

The scale factor is calculated differently on different platforms:

- **Windows:** On Windows 8 and 10, per-monitor scaling is readily configured by users from
  the display settings. While users are free to select any option they want, they're only
  given a selection of "nice" scale factors, i.e. 1.0, 1.25, 1.5... on Windows 7. The scale
  factor is global and changing it requires logging out. See [this article][windows_1] for
  technical details.
- **macOS:** Recent macOS versions allow the user to change the scaling factor for specific
  displays. When available, the user may pick a per-monitor scaling factor from a set of
  pre-defined settings. All "retina displays" have a scaling factor above 1.0 by default,
  but the specific value varies across devices.
- **X11:** Many man-hours have been spent trying to figure out how to handle DPI in X11.
  Winit currently uses a three-pronged approach:
  + Use the value in the `WINIT_X11_SCALE_FACTOR` environment variable if present.
  + If not present, use the value set in `Xft.dpi` in Xresources.
  + Otherwise, calculate the scale factor based on the millimeter monitor dimensions
    provided by XRandR.

  If `WINIT_X11_SCALE_FACTOR` is set to `randr`, it'll ignore the `Xft.dpi` field and use
  the   XRandR scaling method. Generally speaking, you should try to configure the
  standard system   variables to do what you want before resorting to
  `WINIT_X11_SCALE_FACTOR`.
- **Wayland:** The scale factor is suggested by the compositor for each window individually
  by using the wp-fractional-scale protocol if available. Falls back to integer-scale
  factors otherwise.

  The monitor scale factor may differ from the window scale factor.
- **iOS:** Scale factors are set by Apple to the value that best suits the device, and range
  from `1.0` to `3.0`. See [this article][apple_1] and [this article][apple_2] for more
  information.

  This uses the underlying `UIView`'s [`contentScaleFactor`].
- **Android:** Scale factors are set by the manufacturer to the value that best suits the
  device, and range from `1.0` to `4.0`. See [this article][android_1] for more information.

  This is currently unimplemented, and this function always returns 1.0.
- **Web:** The scale factor is the ratio between CSS pixels and the physical device pixels.
  In other words, it is the value of [`window.devicePixelRatio`][web_1]. It is affected by
  both the screen scaling and the browser zoom level and can go below `1.0`.
- **Orbital:** This is currently unimplemented, and this function always returns 1.0.

[`WindowEvent::ScaleFactorChanged`]: crate::event::WindowEvent::ScaleFactorChanged
[windows_1]: https://docs.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows
[apple_1]: https://developer.apple.com/library/archive/documentation/DeviceInformation/Reference/iOSDeviceCompatibility/Displays/Displays.html
[apple_2]: https://developer.apple.com/design/human-interface-guidelines/macos/icons-and-images/image-size-and-resolution/
[android_1]: https://developer.android.com/training/multiscreen/screendensities
[web_1]: https://developer.mozilla.org/en-US/docs/Web/API/Window/devicePixelRatio
[`contentScaleFactor`]: https://developer.apple.com/documentation/uikit/uiview/1622657-contentscalefactor?language=objc

```rust
fn scale_factor(self: &Self) -> f64
```



## winit::window::Window::set_blur

*Function*

Change the window blur state.

If `true`, this will make the transparent window background blurry.

## Platform-specific

- **Android / iOS / X11 / Web / Windows:** Unsupported.
- **Wayland:** Only works with org_kde_kwin_blur_manager protocol.

```rust
fn set_blur(self: &Self, blur: bool)
```



## winit::window::Window::set_cursor

*Function*

Modifies the cursor icon of the window.

## Platform-specific

- **iOS / Android / Orbital:** Unsupported.
- **Web:** Custom cursors have to be loaded and decoded first, until then the previous
  cursor is shown.

```rust
fn set_cursor<impl Into<Cursor>>(self: &Self, cursor: impl Trait)
```



## winit::window::Window::set_cursor_grab

*Function*

Set grabbing [mode][CursorGrabMode] on the cursor preventing it from leaving the window.

# Example

First try confining the cursor, and if that fails, try locking it instead.

```no_run
# use winit::window::{CursorGrabMode, Window};
# fn scope(window: &Window) {
window
    .set_cursor_grab(CursorGrabMode::Confined)
    .or_else(|_e| window.set_cursor_grab(CursorGrabMode::Locked))
    .unwrap();
# }
```

```rust
fn set_cursor_grab(self: &Self, mode: CursorGrabMode) -> Result<(), ExternalError>
```



## winit::window::Window::set_decorations

*Function*

Turn window decorations on or off.

Enable/disable window decorations provided by the server or Winit.
By default this is enabled. Note that fullscreen windows and windows on
mobile and web platforms naturally do not have decorations.

## Platform-specific

- **iOS / Android / Web:** No effect.

```rust
fn set_decorations(self: &Self, decorations: bool)
```



## winit::window::Window::set_enabled_buttons

*Function*

Sets the enabled window buttons.

## Platform-specific

- **Wayland / X11 / Orbital:** Not implemented.
- **Web / iOS / Android:** Unsupported.

```rust
fn set_enabled_buttons(self: &Self, buttons: WindowButtons)
```



## winit::window::Window::set_fullscreen

*Function*

Sets the window to fullscreen or back.

## Platform-specific

- **macOS:** [`Fullscreen::Exclusive`] provides true exclusive mode with a video mode
  change. *Caveat!* macOS doesn't provide task switching (or spaces!) while in exclusive
  fullscreen mode. This mode should be used when a video mode change is desired, but for a
  better user experience, borderless fullscreen might be preferred.

  [`Fullscreen::Borderless`] provides a borderless fullscreen window on a
  separate space. This is the idiomatic way for fullscreen games to work
  on macOS. See `WindowExtMacOs::set_simple_fullscreen` if
  separate spaces are not preferred.

  The dock and the menu bar are disabled in exclusive fullscreen mode.
- **iOS:** Can only be called on the main thread.
- **Wayland:** Does not support exclusive fullscreen mode and will no-op a request.
- **Windows:** Screen saver is disabled in fullscreen mode.
- **Android / Orbital:** Unsupported.
- **Web:** Does nothing without a [transient activation].

[transient activation]: https://developer.mozilla.org/en-US/docs/Glossary/Transient_activation

```rust
fn set_fullscreen(self: &Self, fullscreen: Option<Fullscreen>)
```



## winit::window::Window::set_ime_allowed

*Function*

Sets whether the window should get IME events

When IME is allowed, the window will receive [`Ime`] events, and during the
preedit phase the window will NOT get [`KeyboardInput`] events. The window
should allow IME while it is expecting text input.

When IME is not allowed, the window won't receive [`Ime`] events, and will
receive [`KeyboardInput`] events for every keypress instead. Not allowing
IME is useful for games for example.

IME is **not** allowed by default.

## Platform-specific

- **macOS:** IME must be enabled to receive text-input where dead-key sequences are
  combined.
- **iOS / Android:** This will show / hide the soft keyboard.
- **Web / Orbital:** Unsupported.
- **X11**: Enabling IME will disable dead keys reporting during compose.

[`Ime`]: crate::event::WindowEvent::Ime
[`KeyboardInput`]: crate::event::WindowEvent::KeyboardInput

```rust
fn set_ime_allowed(self: &Self, allowed: bool)
```



## winit::window::Window::set_ime_cursor_area

*Function*

Set the IME cursor editing area, where the `position` is the top left corner of that area
and `size` is the size of this area starting from the position. An example of such area
could be a input field in the UI or line in the editor.

The windowing system could place a candidate box close to that area, but try to not obscure
the specified area, so the user input to it stays visible.

The candidate box is the window / popup / overlay that allows you to select the desired
characters. The look of this box may differ between input devices, even on the same
platform.

(Apple's official term is "candidate window", see their [chinese] and [japanese] guides).

## Example

```no_run
# use winit::dpi::{LogicalPosition, PhysicalPosition, LogicalSize, PhysicalSize};
# use winit::window::Window;
# fn scope(window: &Window) {
// Specify the position in logical dimensions like this:
window.set_ime_cursor_area(LogicalPosition::new(400.0, 200.0), LogicalSize::new(100, 100));

// Or specify the position in physical dimensions like this:
window.set_ime_cursor_area(PhysicalPosition::new(400, 200), PhysicalSize::new(100, 100));
# }
```

## Platform-specific

- **X11:** - area is not supported, only position.
- **iOS / Android / Web / Orbital:** Unsupported.

[chinese]: https://support.apple.com/guide/chinese-input-method/use-the-candidate-window-cim12992/104/mac/12.0
[japanese]: https://support.apple.com/guide/japanese-input-method/use-the-candidate-window-jpim10262/6.3/mac/12.0

```rust
fn set_ime_cursor_area<P, S>(self: &Self, position: P, size: S)
```



## winit::window::Window::set_ime_purpose

*Function*

Sets the IME purpose for the window using [`ImePurpose`].

## Platform-specific

- **iOS / Android / Web / Windows / X11 / macOS / Orbital:** Unsupported.

```rust
fn set_ime_purpose(self: &Self, purpose: ImePurpose)
```



## winit::window::Window::set_max_inner_size

*Function*

Sets a maximum dimension size for the window.

```no_run
# use winit::dpi::{LogicalSize, PhysicalSize};
# use winit::window::Window;
# fn scope(window: &Window) {
// Specify the size in logical dimensions like this:
window.set_max_inner_size(Some(LogicalSize::new(400.0, 200.0)));

// Or specify the size in physical dimensions like this:
window.set_max_inner_size(Some(PhysicalSize::new(400, 200)));
# }
```

## Platform-specific

- **iOS / Android / Orbital:** Unsupported.

```rust
fn set_max_inner_size<S>(self: &Self, max_size: Option<S>)
```



## winit::window::Window::set_maximized

*Function*

Sets the window to maximized or back.

## Platform-specific

- **iOS / Android / Web:** Unsupported.

```rust
fn set_maximized(self: &Self, maximized: bool)
```



## winit::window::Window::set_min_inner_size

*Function*

Sets a minimum dimension size for the window.

```no_run
# use winit::dpi::{LogicalSize, PhysicalSize};
# use winit::window::Window;
# fn scope(window: &Window) {
// Specify the size in logical dimensions like this:
window.set_min_inner_size(Some(LogicalSize::new(400.0, 200.0)));

// Or specify the size in physical dimensions like this:
window.set_min_inner_size(Some(PhysicalSize::new(400, 200)));
# }
```

## Platform-specific

- **iOS / Android / Orbital:** Unsupported.

```rust
fn set_min_inner_size<S>(self: &Self, min_size: Option<S>)
```



## winit::window::Window::set_outer_position

*Function*

Modifies the position of the window.

See [`Window::outer_position`] for more information about the coordinates.
This automatically un-maximizes the window if it's maximized.

```no_run
# use winit::dpi::{LogicalPosition, PhysicalPosition};
# use winit::window::Window;
# fn scope(window: &Window) {
// Specify the position in logical dimensions like this:
window.set_outer_position(LogicalPosition::new(400.0, 200.0));

// Or specify the position in physical dimensions like this:
window.set_outer_position(PhysicalPosition::new(400, 200));
# }
```

## Platform-specific

- **iOS:** Can only be called on the main thread. Sets the top left coordinates of the
  window in the screen space coordinate system.
- **Web:** Sets the top-left coordinates relative to the viewport. Doesn't account for CSS
  [`transform`].
- **Android / Wayland:** Unsupported.

[`transform`]: https://developer.mozilla.org/en-US/docs/Web/CSS/transform

```rust
fn set_outer_position<P>(self: &Self, position: P)
```



## winit::window::Window::set_resizable

*Function*

Sets whether the window is resizable or not.

Note that making the window unresizable doesn't exempt you from handling
[`WindowEvent::Resized`], as that event can still be triggered by DPI scaling, entering
fullscreen mode, etc. Also, the window could still be resized by calling
[`Window::request_inner_size`].

## Platform-specific

This only has an effect on desktop platforms.

- **X11:** Due to a bug in XFCE, this has no effect on Xfwm.
- **iOS / Android / Web:** Unsupported.

[`WindowEvent::Resized`]: crate::event::WindowEvent::Resized

```rust
fn set_resizable(self: &Self, resizable: bool)
```



## winit::window::Window::set_resize_increments

*Function*

Sets window resize increments.

This is a niche constraint hint usually employed by terminal emulators
and other apps that need "blocky" resizes.

## Platform-specific

- **macOS:** Increments are converted to logical size and then macOS rounds them to whole
  numbers.
- **iOS / Android / Web / Orbital:** Unsupported.

```rust
fn set_resize_increments<S>(self: &Self, increments: Option<S>)
```



## winit::window::Window::set_theme

*Function*

Set or override the window theme.

Specify `None` to reset the theme to the system default.

## Platform-specific

- **Wayland:** Sets the theme for the client side decorations. Using `None` will use dbus to
  get the system preference.
- **X11:** Sets `_GTK_THEME_VARIANT` hint to `dark` or `light` and if `None` is used, it
  will default to  [`Theme::Dark`].
- **iOS / Android / Web / Orbital:** Unsupported.

```rust
fn set_theme(self: &Self, theme: Option<Theme>)
```



## winit::window::Window::set_title

*Function*

Modifies the title of the window.

## Platform-specific

- **iOS / Android:** Unsupported.

```rust
fn set_title(self: &Self, title: &str)
```



## winit::window::Window::set_transparent

*Function*

Change the window transparency state.

This is just a hint that may not change anything about
the window transparency, however doing a mismatch between
the content of your window and this hint may result in
visual artifacts.

The default value follows the [`WindowAttributes::with_transparent`].

## Platform-specific

- **macOS:** This will reset the window's background color.
- **Web / iOS / Android:** Unsupported.
- **X11:** Can only be set while building the window, with
  [`WindowAttributes::with_transparent`].

```rust
fn set_transparent(self: &Self, transparent: bool)
```



## winit::window::Window::set_visible

*Function*

Modifies the window's visibility.

If `false`, this will hide the window. If `true`, this will show the window.

## Platform-specific

- **Android / Wayland / Web:** Unsupported.
- **iOS:** Can only be called on the main thread.

```rust
fn set_visible(self: &Self, visible: bool)
```



## winit::window::Window::set_window_icon

*Function*

Sets the window icon.

On Windows and X11, this is typically the small icon in the top-left
corner of the titlebar.

## Platform-specific

- **iOS / Android / Web / Wayland / macOS / Orbital:** Unsupported.

- **Windows:** Sets `ICON_SMALL`. The base size for a window icon is 16x16, but it's
  recommended to account for screen scaling and pick a multiple of that, i.e. 32x32.

- **X11:** Has no universal guidelines for icon sizes, so you're at the whims of the WM.
  That said, it's usually in the same ballpark as on Windows.

```rust
fn set_window_icon(self: &Self, window_icon: Option<Icon>)
```



