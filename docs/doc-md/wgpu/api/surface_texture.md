**wgpu > api > surface_texture**

# Module: api::surface_texture

## Contents

**Structs**

- [`SurfaceTexture`](#surfacetexture) - Surface texture that can be rendered to.

**Enums**

- [`CurrentSurfaceTexture`](#currentsurfacetexture) - Result of a call to [`Surface::get_current_texture`].

---

## wgpu::api::surface_texture::CurrentSurfaceTexture

*Enum*

Result of a call to [`Surface::get_current_texture`].

See variant documentation for how to handle each case.

**Variants:**
- `Success(SurfaceTexture)` - Successfully acquired a surface texture with no issues.
- `Suboptimal(SurfaceTexture)` - Successfully acquired a surface texture, but texture no longer matches the properties of the underlying surface.
- `Timeout` - A timeout was encountered while trying to acquire the next frame.
- `Occluded` - The window is occluded (e.g. minimized or behind another window).
- `Outdated` - The underlying surface has changed, and therefore the surface configuration is outdated.
- `Lost` - The surface has been lost and needs to be recreated.
- `Validation` - A validation error inside [`Surface::get_current_texture()`] was raised

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::surface_texture::SurfaceTexture

*Struct*

Surface texture that can be rendered to.
Result of a successful call to [`Surface::get_current_texture`].

This type is unique to the Rust API of `wgpu`. In the WebGPU specification,
the [`GPUCanvasContext`](https://gpuweb.github.io/gpuweb/#canvas-context) provides
a texture without any additional information.

**Fields:**
- `texture: Texture` - Accessible view of the frame.

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



