**raw_window_handle**

# Module: raw_window_handle

## Contents

**Enums**

- [`HandleError`](#handleerror) - An error that can occur while fetching a display or window handle.
- [`RawDisplayHandle`](#rawdisplayhandle) - A display server handle for a particular windowing system.
- [`RawWindowHandle`](#rawwindowhandle) - A window handle for a particular windowing system.

**Traits**

- [`HasRawDisplayHandle`](#hasrawdisplayhandle) - Display that wraps around a raw display handle.
- [`HasRawWindowHandle`](#hasrawwindowhandle) - Window that wraps around a raw window handle.

---

## raw_window_handle::HandleError

*Enum*

An error that can occur while fetching a display or window handle.

**Variants:**
- `NotSupported` - The underlying handle cannot be represented using the types in this crate.
- `Unavailable` - The underlying handle is not available.

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## raw_window_handle::HasRawDisplayHandle

*Trait*

Display that wraps around a raw display handle.

# Safety

Users can safely assume that pointers and non-zero fields are valid, and it is up to the
implementer of this trait to ensure that condition is upheld.

Despite that qualification, implementers should still make a best-effort attempt to fill in all
available fields. If an implementation doesn't, and a downstream user needs the field, it should
try to derive the field from other fields the implementer *does* provide via whatever methods the
platform provides.

The exact handles returned by `raw_display_handle` must remain consistent between multiple calls
to `raw_display_handle` as long as not indicated otherwise by platform specific events.

**Methods:**

- `raw_display_handle`



## raw_window_handle::HasRawWindowHandle

*Trait*

Window that wraps around a raw window handle.

# Safety

Users can safely assume that pointers and non-zero fields are valid, and it is up to the
implementer of this trait to ensure that condition is upheld.

Despite that qualification, implementers should still make a best-effort attempt to fill in all
available fields. If an implementation doesn't, and a downstream user needs the field, it should
try to derive the field from other fields the implementer *does* provide via whatever methods the
platform provides.

The exact handles returned by `raw_window_handle` must remain consistent between multiple calls
to `raw_window_handle` as long as not indicated otherwise by platform specific events.

**Methods:**

- `raw_window_handle`



## raw_window_handle::RawDisplayHandle

*Enum*

A display server handle for a particular windowing system.

The display usually represents a connection to some display server, but it is not necessarily
tied to a particular window. Some APIs can use the display handle without ever creating a window
handle (e.g. offscreen rendering, headless event handling).

Each variant contains a struct with fields specific to that windowing system
(e.g. [`XlibDisplayHandle`] contains a [Display] connection to an X Server,
[`WaylandDisplayHandle`] uses [wl_display] to connect to a compositor). Not all windowing
systems have a separate display handle (or they haven't been implemented yet) and their variants
contain empty structs.

[Display]: https://www.x.org/releases/current/doc/libX11/libX11/libX11.html#Display_Functions
[wl_display]: https://wayland.freedesktop.org/docs/html/apb.html#Client-classwl__display

# Variant Availability

Note that all variants are present on all targets (none are disabled behind
`#[cfg]`s), but see the "Availability Hints" section on each variant for
some hints on where this variant might be expected.

Note that these "Availability Hints" are not normative. That is to say, a
[`HasDisplayHandle`] implementor is completely allowed to return something
unexpected. (For example, it's legal for someone to return a
[`RawDisplayHandle::Xlib`] on macOS, it would just be weird, and probably
requires something like XQuartz be used).

**Variants:**
- `UiKit(UiKitDisplayHandle)` - A raw display handle for UIKit (Apple's non-macOS windowing library).
- `AppKit(AppKitDisplayHandle)` - A raw display handle for AppKit.
- `Orbital(OrbitalDisplayHandle)` - A raw display handle for the Redox operating system.
- `Ohos(OhosDisplayHandle)` - A raw display handle for OpenHarmony OS NDK
- `Xlib(XlibDisplayHandle)` - A raw display handle for Xlib.
- `Xcb(XcbDisplayHandle)` - A raw display handle for Xcb.
- `Wayland(WaylandDisplayHandle)` - A raw display handle for Wayland.
- `Drm(DrmDisplayHandle)` - A raw display handle for the Linux Kernel Mode Set/Direct Rendering Manager
- `Gbm(GbmDisplayHandle)` - A raw display handle for the Linux Generic Buffer Manager.
- `Windows(WindowsDisplayHandle)` - A raw display handle for Win32.
- `Web(WebDisplayHandle)` - A raw display handle for the Web.
- `Android(AndroidDisplayHandle)` - A raw display handle for Android NDK.
- `Haiku(HaikuDisplayHandle)` - A raw display handle for Haiku.

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(value: WebDisplayHandle) -> Self`
- **From**
  - `fn from(value: GbmDisplayHandle) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: XlibDisplayHandle) -> Self`
- **From**
  - `fn from(value: XcbDisplayHandle) -> Self`
- **From**
  - `fn from(value: DrmDisplayHandle) -> Self`
- **From**
  - `fn from(value: UiKitDisplayHandle) -> Self`
- **From**
  - `fn from(handle: DisplayHandle) -> Self`
- **From**
  - `fn from(value: WaylandDisplayHandle) -> Self`
- **From**
  - `fn from(value: WindowsDisplayHandle) -> Self`
- **From**
  - `fn from(value: HaikuDisplayHandle) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: AppKitDisplayHandle) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: OrbitalDisplayHandle) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(value: OhosDisplayHandle) -> Self`
- **From**
  - `fn from(value: AndroidDisplayHandle) -> Self`



## raw_window_handle::RawWindowHandle

*Enum*

A window handle for a particular windowing system.

Each variant contains a struct with fields specific to that windowing system
(e.g. [`Win32WindowHandle`] will include a [HWND], [`WaylandWindowHandle`] uses [wl_surface],
etc.)

[HWND]: https://learn.microsoft.com/en-us/windows/win32/winmsg/about-windows#window-handle
[wl_surface]: https://wayland.freedesktop.org/docs/html/apa.html#protocol-spec-wl_surface

# Variant Availability

Note that all variants are present on all targets (none are disabled behind
`#[cfg]`s), but see the "Availability Hints" section on each variant for
some hints on where this variant might be expected.

Note that these "Availability Hints" are not normative. That is to say, a
[`HasWindowHandle`] implementor is completely allowed to return something
unexpected. (For example, it's legal for someone to return a
[`RawWindowHandle::Xlib`] on macOS, it would just be weird, and probably
requires something like XQuartz be used).

**Variants:**
- `UiKit(UiKitWindowHandle)` - A raw window handle for UIKit (Apple's non-macOS windowing library).
- `AppKit(AppKitWindowHandle)` - A raw window handle for AppKit.
- `Orbital(OrbitalWindowHandle)` - A raw window handle for the Redox operating system.
- `OhosNdk(OhosNdkWindowHandle)` - A raw window handle for the OpenHarmony OS NDK
- `Xlib(XlibWindowHandle)` - A raw window handle for Xlib.
- `Xcb(XcbWindowHandle)` - A raw window handle for Xcb.
- `Wayland(WaylandWindowHandle)` - A raw window handle for Wayland.
- `Drm(DrmWindowHandle)` - A raw window handle for the Linux Kernel Mode Set/Direct Rendering Manager
- `Gbm(GbmWindowHandle)` - A raw window handle for the Linux Generic Buffer Manager.
- `Win32(Win32WindowHandle)` - A raw window handle for Win32.
- `WinRt(WinRtWindowHandle)` - A raw window handle for WinRT.
- `Web(WebWindowHandle)` - A raw window handle for the Web.
- `WebCanvas(WebCanvasWindowHandle)` - A raw window handle for a Web canvas registered via [`wasm-bindgen`].
- `WebOffscreenCanvas(WebOffscreenCanvasWindowHandle)` - A raw window handle for a Web offscreen canvas registered via [`wasm-bindgen`].
- `AndroidNdk(AndroidNdkWindowHandle)` - A raw window handle for Android NDK.
- `Haiku(HaikuWindowHandle)` - A raw window handle for Haiku.

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(value: Win32WindowHandle) -> Self`
- **From**
  - `fn from(value: HaikuWindowHandle) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: AndroidNdkWindowHandle) -> Self`
- **From**
  - `fn from(value: GbmWindowHandle) -> Self`
- **From**
  - `fn from(value: UiKitWindowHandle) -> Self`
- **From**
  - `fn from(value: DrmWindowHandle) -> Self`
- **From**
  - `fn from(value: AppKitWindowHandle) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: WaylandWindowHandle) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: OrbitalWindowHandle) -> Self`
- **From**
  - `fn from(value: XlibWindowHandle) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(value: XcbWindowHandle) -> Self`
- **From**
  - `fn from(value: WebOffscreenCanvasWindowHandle) -> Self`
- **From**
  - `fn from(handle: WindowHandle) -> Self`
- **From**
  - `fn from(value: OhosNdkWindowHandle) -> Self`
- **From**
  - `fn from(value: WebCanvasWindowHandle) -> Self`
- **From**
  - `fn from(value: WinRtWindowHandle) -> Self`
- **From**
  - `fn from(value: WebWindowHandle) -> Self`



