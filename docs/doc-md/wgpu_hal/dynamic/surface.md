**wgpu_hal > dynamic > surface**

# Module: dynamic::surface

## Contents

**Structs**

- [`DynAcquiredSurfaceTexture`](#dynacquiredsurfacetexture)

**Traits**

- [`DynSurface`](#dynsurface)

---

## wgpu_hal::dynamic::surface::DynAcquiredSurfaceTexture

*Struct*

**Fields:**
- `texture: alloc::boxed::Box<dyn DynSurfaceTexture>`
- `suboptimal: bool` - The presentation configuration no longer matches

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_hal::dynamic::surface::DynSurface

*Trait*

**Methods:**

- `configure`
- `unconfigure`
- `acquire_texture`
- `discard_texture`



