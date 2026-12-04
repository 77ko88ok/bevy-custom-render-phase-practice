**raw_window_handle > borrowed**

# Module: borrowed

## Contents

**Structs**

- [`DisplayHandle`](#displayhandle) - The handle to the display controller of the windowing system.
- [`WindowHandle`](#windowhandle) - The handle to a window.

**Traits**

- [`HasDisplayHandle`](#hasdisplayhandle) - A display that acts as a wrapper around a display handle.
- [`HasWindowHandle`](#haswindowhandle) - A handle to a window.

---

## raw_window_handle::borrowed::DisplayHandle

*Struct*

The handle to the display controller of the windowing system.

This is the primary return type of the [`HasDisplayHandle`] trait. It is guaranteed to contain
a valid platform-specific display handle for its lifetime.

**Generic Parameters:**
- 'a

**Methods:**

- `fn android() -> Self` - Create an Android-based display handle.
- `fn web() -> Self` - Create a Web-based display handle.
- `fn orbital() -> Self` - Create an Orbital-based display handle.
- `fn haiku() -> Self` - Create an Haiku-based display handle.
- `fn appkit() -> Self` - Create an AppKit-based display handle.
- `fn windows() -> Self` - Create a Windows-based display handle.
- `fn uikit() -> Self` - Create a UiKit-based display handle.
- `fn ohos() -> Self` - Create an OpenHarmony-based display handle.
- `fn borrow_raw(raw: RawDisplayHandle) -> Self` - Create a `DisplayHandle` from a [`RawDisplayHandle`].
- `fn as_raw(self: &Self) -> RawDisplayHandle` - Get the underlying raw display handle.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Borrow**
  - `fn borrow(self: &Self) -> &RawDisplayHandle`
- **HasDisplayHandle**
  - `fn display_handle(self: &Self) -> Result<DisplayHandle, HandleError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &RawDisplayHandle`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## raw_window_handle::borrowed::HasDisplayHandle

*Trait*

A display that acts as a wrapper around a display handle.

Objects that implement this trait should be able to return a [`DisplayHandle`] for the display
that they are associated with. This handle should last for the lifetime of the object, and should
return an error if the application is inactive.

Implementors of this trait will be windowing systems, like [`winit`] and [`sdl2`]. These windowing
systems should implement this trait on types that represent the top-level display server. It
should be implemented by tying the lifetime of the [`DisplayHandle`] to the lifetime of the
display object.

Users of this trait will include graphics libraries, like [`wgpu`] and [`glutin`]. These APIs
should be generic over a type that implements `HasDisplayHandle`, and should use the
[`DisplayHandle`] type to access the display handle.

Note that these requirements are not enforced on `HasDisplayHandle`, rather, they are enforced on the
constructors of [`DisplayHandle`]. This is because the `HasDisplayHandle` trait is safe to implement.

[`winit`]: https://crates.io/crates/winit
[`sdl2`]: https://crates.io/crates/sdl2
[`wgpu`]: https://crates.io/crates/wgpu
[`glutin`]: https://crates.io/crates/glutin

**Methods:**

- `display_handle`: Get a handle to the display controller of the windowing system.



## raw_window_handle::borrowed::HasWindowHandle

*Trait*

A handle to a window.

Objects that implement this trait should be able to return a [`WindowHandle`] for the window
that they are associated with. This handle should last for the lifetime of the object, and should
return an error if the application is inactive.

Implementors of this trait will be windowing systems, like [`winit`] and [`sdl2`]. These windowing
systems should implement this trait on types that represent windows.

Users of this trait will include graphics libraries, like [`wgpu`] and [`glutin`]. These APIs
should be generic over a type that implements `HasWindowHandle`, and should use the
[`WindowHandle`] type to access the window handle. The window handle should be acquired and held
while the window is being used, in order to ensure that the window is not deleted while it is in
use.

[`winit`]: https://crates.io/crates/winit
[`sdl2`]: https://crates.io/crates/sdl2
[`wgpu`]: https://crates.io/crates/wgpu
[`glutin`]: https://crates.io/crates/glutin

**Methods:**

- `window_handle`: Get a handle to the window.



## raw_window_handle::borrowed::WindowHandle

*Struct*

The handle to a window.

This is the primary return type of the [`HasWindowHandle`] trait. All *pointers* within this type
are guaranteed to be valid and not dangling for the lifetime of the handle. This excludes window IDs
like XIDs and the window ID for web platforms. See the documentation on the [`HasWindowHandle`]
trait for more information about these safety requirements.

This handle is guaranteed to be safe and valid.

**Generic Parameters:**
- 'a

**Methods:**

- `fn borrow_raw(raw: RawWindowHandle) -> Self` - Borrow a `WindowHandle` from a [`RawWindowHandle`].
- `fn as_raw(self: &Self) -> RawWindowHandle` - Get the underlying raw window handle.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Borrow**
  - `fn borrow(self: &Self) -> &RawWindowHandle`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &RawWindowHandle`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **HasWindowHandle**
  - `fn window_handle(self: &Self) -> Result<Self, HandleError>`



