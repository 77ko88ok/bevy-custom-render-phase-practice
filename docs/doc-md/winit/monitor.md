**winit > monitor**

# Module: monitor

## Contents

**Structs**

- [`MonitorHandle`](#monitorhandle) - Handle to a monitor.
- [`VideoModeHandle`](#videomodehandle) - Describes a fullscreen video mode of a monitor.

**Type Aliases**

- [`VideoMode`](#videomode) - Deprecated! Use `VideoModeHandle` instead.

---

## winit::monitor::MonitorHandle

*Struct*

Handle to a monitor.

Allows you to retrieve information about a given monitor and can be used in [`Window`] creation.

[`Window`]: crate::window::Window

**Methods:**

- `fn name(self: &Self) -> Option<String>` - Returns a human-readable name of the monitor.
- `fn size(self: &Self) -> PhysicalSize<u32>` - Returns the monitor's resolution.
- `fn position(self: &Self) -> PhysicalPosition<i32>` - Returns the top-left corner position of the monitor relative to the larger full
- `fn refresh_rate_millihertz(self: &Self) -> Option<u32>` - The monitor refresh rate used by the system.
- `fn scale_factor(self: &Self) -> f64` - Returns the scale factor of the underlying monitor. To map logical pixels to physical
- `fn video_modes(self: &Self) -> impl Trait` - Returns all fullscreen video modes supported by this monitor.

**Traits:** Eq

**Trait Implementations:**

- **MonitorHandleExtWindows**
  - `fn native_id(self: &Self) -> String`
  - `fn hmonitor(self: &Self) -> HMONITOR`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::monitor::VideoMode

*Type Alias*: `VideoModeHandle`

Deprecated! Use `VideoModeHandle` instead.



## winit::monitor::VideoModeHandle

*Struct*

Describes a fullscreen video mode of a monitor.

Can be acquired with [`MonitorHandle::video_modes`].

**Methods:**

- `fn size(self: &Self) -> PhysicalSize<u32>` - Returns the resolution of this video mode.
- `fn bit_depth(self: &Self) -> u16` - Returns the bit depth of this video mode, as in how many bits you have
- `fn refresh_rate_millihertz(self: &Self) -> u32` - Returns the refresh rate of this video mode in mHz.
- `fn monitor(self: &Self) -> MonitorHandle` - Returns the monitor that this video mode is valid for. Each monitor has

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &VideoModeHandle) -> std::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &VideoModeHandle) -> Option<std::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



