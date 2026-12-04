**wgpu > api > surface**

# Module: api::surface

## Contents

**Structs**

- [`CreateSurfaceError`](#createsurfaceerror) - [`Instance::create_surface()`] or a related function failed.
- [`Surface`](#surface) - Handle to a presentable surface.

**Enums**

- [`SurfaceTarget`](#surfacetarget) - The window/canvas/surface/swap-chain/etc. a surface is attached to, for use with safe surface creation.
- [`SurfaceTargetUnsafe`](#surfacetargetunsafe) - The window/canvas/surface/swap-chain/etc. a surface is attached to, for use with unsafe surface creation.

**Traits**

- [`DisplayAndWindowHandle`](#displayandwindowhandle) - Super trait for a pair of display and window handles as used in [`SurfaceTarget`].
- [`WindowHandle`](#windowhandle) - [`Send`]/[`Sync`] blanket trait for [`HasWindowHandle`] used in [`SurfaceTarget`].

**Type Aliases**

- [`SurfaceConfiguration`](#surfaceconfiguration) - Describes a [`Surface`].

---

## wgpu::api::surface::CreateSurfaceError

*Struct*

[`Instance::create_surface()`] or a related function failed.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn error::Error>`
- **From**
  - `fn from(e: wgc::instance::CreateSurfaceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu::api::surface::DisplayAndWindowHandle

*Trait*

Super trait for a pair of display and window handles as used in [`SurfaceTarget`].



## wgpu::api::surface::Surface

*Struct*

Handle to a presentable surface.

A `Surface` represents a platform-specific surface (e.g. a window) onto which rendered images may
be presented. A `Surface` may be created with the function [`Instance::create_surface`].

This type is unique to the Rust API of `wgpu`. In the WebGPU specification,
[`GPUCanvasContext`](https://gpuweb.github.io/gpuweb/#canvas-context)
serves a similar role.

**Generic Parameters:**
- 'window

**Methods:**

- `fn get_capabilities(self: &Self, adapter: &Adapter) -> SurfaceCapabilities` - Returns the capabilities of the surface when used with the given adapter.
- `fn display_hdr_info(self: &Self, adapter: &Adapter) -> DisplayHdrInfo` - Returns the HDR and luminance characteristics of the display backing this
- `fn get_default_config(self: &Self, adapter: &Adapter, width: u32, height: u32) -> Option<SurfaceConfiguration>` - Return a default `SurfaceConfiguration` from width and height to use for the [`Surface`] with this adapter.
- `fn configure(self: &Self, device: &Device, config: &SurfaceConfiguration)` - Initializes [`Surface`] for presentation.
- `fn get_configuration(self: &Self) -> Option<SurfaceConfiguration>` - Returns the current configuration of [`Surface`], if configured.
- `fn get_current_texture(self: &Self) -> CurrentSurfaceTexture` - Returns the next texture to be presented by the surface for drawing.
- `fn as_hal<A>(self: &Self) -> Option<impl Trait>` - Get the [`wgpu_hal`] surface from this `Surface`.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`



## wgpu::api::surface::SurfaceConfiguration

*Type Alias*: `wgt::SurfaceConfiguration<alloc::vec::Vec<TextureFormat>>`

Describes a [`Surface`].

For use with [`Surface::configure`].

Corresponds to [WebGPU `GPUCanvasConfiguration`](
https://gpuweb.github.io/gpuweb/#canvas-configuration).



## wgpu::api::surface::SurfaceTarget

*Enum*

The window/canvas/surface/swap-chain/etc. a surface is attached to, for use with safe surface creation.

This is either a window or an actual web canvas depending on the platform and
enabled features.
Refer to the individual variants for more information.

See also [`SurfaceTargetUnsafe`] for unsafe variants.

**Generic Parameters:**
- 'window

**Variants:**
- `DisplayAndWindow(alloc::boxed::Box<dyn DisplayAndWindowHandle>)` - Window and display handle producer.
- `Window(alloc::boxed::Box<dyn WindowHandle>)` - Window handle producer.

**Methods:**

- `fn from_window_without_display<impl WindowHandle + 'a>(window: impl Trait) -> Self` - Constructor for [`Self::Window`] without consuming a display handle

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(window: T) -> Self`



## wgpu::api::surface::SurfaceTargetUnsafe

*Enum*

The window/canvas/surface/swap-chain/etc. a surface is attached to, for use with unsafe surface creation.

This is either a window or an actual web canvas depending on the platform and
enabled features.
Refer to the individual variants for more information.

See also [`SurfaceTarget`] for safe variants.

**Variants:**
- `RawHandle{ raw_display_handle: Option<raw_window_handle::RawDisplayHandle>, raw_window_handle: raw_window_handle::RawWindowHandle }` - Raw window & display handle.
- `CompositionVisual(*mut core::ffi::c_void)` - Surface from `IDCompositionVisual`.
- `SurfaceHandle(*mut core::ffi::c_void)` - Surface from DX12 `DirectComposition` handle.
- `SwapChainPanel(*mut core::ffi::c_void)` - Surface from DX12 `SwapChainPanel`.

**Methods:**

- `fn from_display_and_window<impl HasDisplayHandle, impl HasWindowHandle>(display: &impl Trait, window: &impl Trait) -> Result<Self, raw_window_handle::HandleError>` - Creates a [`SurfaceTargetUnsafe::RawHandle`] from a display and window.
- `fn from_window<impl HasWindowHandle>(window: &impl Trait) -> Result<Self, raw_window_handle::HandleError>` - Creates a [`SurfaceTargetUnsafe::RawHandle`] from a window.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::surface::WindowHandle

*Trait*

[`Send`]/[`Sync`] blanket trait for [`HasWindowHandle`] used in [`SurfaceTarget`].



