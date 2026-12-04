**wgpu > api > adapter**

# Module: api::adapter

## Contents

**Structs**

- [`Adapter`](#adapter) - Handle to a physical graphics and/or compute device.

**Type Aliases**

- [`RequestAdapterOptions`](#requestadapteroptions) - Additional information required when requesting an adapter.

---

## wgpu::api::adapter::Adapter

*Struct*

Handle to a physical graphics and/or compute device.

Adapters can be created using [`Instance::request_adapter`]
or other [`Instance`] methods.

Adapters can be used to open a connection to the corresponding [`Device`]
on the host system by using [`Adapter::request_device`].

Does not have to be kept alive.

Corresponds to [WebGPU `GPUAdapter`](https://gpuweb.github.io/gpuweb/#gpu-adapter).

**Methods:**

- `fn request_device(self: &Self, desc: &DeviceDescriptor) -> impl Trait` - Requests a connection to a physical device, creating a logical device.
- `fn create_device_from_hal<A>(self: &Self, hal_device: hal::OpenDevice<A>, desc: &DeviceDescriptor) -> Result<(Device, Queue), RequestDeviceError>` - Create a wgpu [`Device`] and [`Queue`] from a wgpu-hal [`hal::OpenDevice`].
- `fn as_hal<A>(self: &Self) -> Option<impl Trait>` - Get the [`wgpu_hal`] adapter from this `Adapter`.
- `fn is_surface_supported(self: &Self, surface: &Surface) -> bool` - Returns whether this adapter may present to the passed surface.
- `fn features(self: &Self) -> Features` - The features which can be used to create devices on this adapter.
- `fn limits(self: &Self) -> Limits` - The best limits which can be used to create devices on this adapter.
- `fn get_info(self: &Self) -> AdapterInfo` - Get info about the adapter itself.
- `fn get_downlevel_capabilities(self: &Self) -> DownlevelCapabilities` - Get info about the adapter itself.
- `fn get_texture_format_features(self: &Self, format: TextureFormat) -> TextureFormatFeatures` - Returns the features supported for a given texture format by this adapter.
- `fn get_presentation_timestamp(self: &Self) -> PresentationTimestamp` - Generates a timestamp using the clock used by the presentation engine.
- `fn cooperative_matrix_properties(self: &Self) -> Vec<CooperativeMatrixProperties>` - Returns the supported cooperative matrix configurations for this adapter.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## wgpu::api::adapter::RequestAdapterOptions

*Type Alias*: `RequestAdapterOptionsBase<&'a Surface<'b>>`

Additional information required when requesting an adapter.

For use with [`Instance::request_adapter`].

Corresponds to [WebGPU `GPURequestAdapterOptions`](
https://gpuweb.github.io/gpuweb/#dictdef-gpurequestadapteroptions).



