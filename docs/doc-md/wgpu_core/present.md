**wgpu_core > present**

# Module: present

## Contents

**Structs**

- [`SurfaceOutput`](#surfaceoutput)

**Enums**

- [`ConfigureSurfaceError`](#configuresurfaceerror)
- [`SurfaceError`](#surfaceerror)

**Type Aliases**

- [`ResolvedSurfaceOutput`](#resolvedsurfaceoutput)

---

## wgpu_core::present::ConfigureSurfaceError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `InvalidSurface`
- `InvalidViewFormat(wgt::TextureFormat, wgt::TextureFormat)`
- `MissingDownlevelFlags(crate::MissingDownlevelFlags)`
- `PreviousOutputExists`
- `GpuWaitTimeout`
- `ZeroArea`
- `TooLarge{ width: u32, height: u32, max_texture_dimension_2d: u32 }`
- `UnsupportedQueueFamily`
- `UnsupportedFormat{ requested: wgt::TextureFormat, available: alloc::vec::Vec<wgt::TextureFormat> }`
- `UnsupportedColorSpace{ requested: wgt::SurfaceColorSpace, format: wgt::TextureFormat, available: wgt::SurfaceColorSpaces }`
- `UnsupportedPresentMode{ requested: wgt::PresentMode, available: alloc::vec::Vec<wgt::PresentMode> }`
- `UnsupportedAlphaMode{ requested: wgt::CompositeAlphaMode, available: alloc::vec::Vec<wgt::CompositeAlphaMode> }`
- `UnsupportedUsage{ requested: wgt::TextureUses, available: wgt::TextureUses }`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingDownlevelFlags) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **From**
  - `fn from(e: WaitIdleError) -> Self`



## wgpu_core::present::ResolvedSurfaceOutput

*Type Alias*: `SurfaceOutput<alloc::sync::Arc<resource::Texture>>`



## wgpu_core::present::SurfaceError

*Enum*

**Variants:**
- `Invalid`
- `NotConfigured`
- `Device(crate::DeviceError)`
- `AlreadyAcquired`
- `NothingToPresent`
- `TextureDestroyed`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::present::SurfaceOutput

*Struct*

**Generic Parameters:**
- T

**Fields:**
- `status: wgt::SurfaceStatus`
- `texture: Option<T>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



