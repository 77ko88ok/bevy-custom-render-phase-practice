**raw_window_handle > unix**

# Module: unix

## Contents

**Structs**

- [`DrmDisplayHandle`](#drmdisplayhandle) - Raw display handle for the Linux Kernel Mode Set/Direct Rendering Manager.
- [`DrmWindowHandle`](#drmwindowhandle) - Raw window handle for the Linux Kernel Mode Set/Direct Rendering Manager.
- [`GbmDisplayHandle`](#gbmdisplayhandle) - Raw display handle for the Linux Generic Buffer Manager.
- [`GbmWindowHandle`](#gbmwindowhandle) - Raw window handle for the Linux Generic Buffer Manager.
- [`WaylandDisplayHandle`](#waylanddisplayhandle) - Raw display handle for Wayland.
- [`WaylandWindowHandle`](#waylandwindowhandle) - Raw window handle for Wayland.
- [`XcbDisplayHandle`](#xcbdisplayhandle) - Raw display handle for Xcb.
- [`XcbWindowHandle`](#xcbwindowhandle) - Raw window handle for Xcb.
- [`XlibDisplayHandle`](#xlibdisplayhandle) - Raw display handle for Xlib.
- [`XlibWindowHandle`](#xlibwindowhandle) - Raw window handle for Xlib.

---

## raw_window_handle::unix::DrmDisplayHandle

*Struct*

Raw display handle for the Linux Kernel Mode Set/Direct Rendering Manager.

**Fields:**
- `fd: i32` - The drm file descriptor.

**Methods:**

- `fn new(fd: i32) -> Self` - Create a new handle to a file descriptor.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## raw_window_handle::unix::DrmWindowHandle

*Struct*

Raw window handle for the Linux Kernel Mode Set/Direct Rendering Manager.

**Fields:**
- `plane: u32` - The primary drm plane handle.

**Methods:**

- `fn new(plane: u32) -> Self` - Create a new handle to a plane.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## raw_window_handle::unix::GbmDisplayHandle

*Struct*

Raw display handle for the Linux Generic Buffer Manager.

**Fields:**
- `gbm_device: core::ptr::NonNull<core::ffi::c_void>` - The gbm device.

**Methods:**

- `fn new(gbm_device: NonNull<c_void>) -> Self` - Create a new handle to a device.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## raw_window_handle::unix::GbmWindowHandle

*Struct*

Raw window handle for the Linux Generic Buffer Manager.

**Fields:**
- `gbm_surface: core::ptr::NonNull<core::ffi::c_void>` - The gbm surface.

**Methods:**

- `fn new(gbm_surface: NonNull<c_void>) -> Self` - Create a new handle to a surface.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## raw_window_handle::unix::WaylandDisplayHandle

*Struct*

Raw display handle for Wayland.

**Fields:**
- `display: core::ptr::NonNull<core::ffi::c_void>` - A pointer to a `wl_display`.

**Methods:**

- `fn new(display: NonNull<c_void>) -> Self` - Create a new display handle.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## raw_window_handle::unix::WaylandWindowHandle

*Struct*

Raw window handle for Wayland.

**Fields:**
- `surface: core::ptr::NonNull<core::ffi::c_void>` - A pointer to a `wl_surface`.

**Methods:**

- `fn new(surface: NonNull<c_void>) -> Self` - Create a new handle to a surface.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## raw_window_handle::unix::XcbDisplayHandle

*Struct*

Raw display handle for Xcb.

**Fields:**
- `connection: Option<core::ptr::NonNull<core::ffi::c_void>>` - A pointer to an X server `xcb_connection_t`.
- `screen: core::ffi::c_int` - An X11 screen to use with this display handle.

**Methods:**

- `fn new(connection: Option<NonNull<c_void>>, screen: c_int) -> Self` - Create a new handle to a connection and screen.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## raw_window_handle::unix::XcbWindowHandle

*Struct*

Raw window handle for Xcb.

**Fields:**
- `window: core::num::NonZeroU32` - An X11 `xcb_window_t`.
- `visual_id: Option<core::num::NonZeroU32>` - An X11 `xcb_visualid_t`.

**Methods:**

- `fn new(window: NonZeroU32) -> Self` - Create a new handle to a window.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## raw_window_handle::unix::XlibDisplayHandle

*Struct*

Raw display handle for Xlib.

**Fields:**
- `display: Option<core::ptr::NonNull<core::ffi::c_void>>` - A pointer to an Xlib `Display`.
- `screen: core::ffi::c_int` - An X11 screen to use with this display handle.

**Methods:**

- `fn new(display: Option<NonNull<c_void>>, screen: c_int) -> Self` - Create a new handle to a display.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## raw_window_handle::unix::XlibWindowHandle

*Struct*

Raw window handle for Xlib.

**Fields:**
- `window: core::ffi::c_ulong` - An Xlib `Window`.
- `visual_id: core::ffi::c_ulong` - An Xlib visual ID, or 0 if unknown.

**Methods:**

- `fn new(window: c_ulong) -> Self` - Create a new handle to a window.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



