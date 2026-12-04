**wgpu_core > instance**

# Module: instance

## Contents

**Structs**

- [`Adapter`](#adapter)
- [`Instance`](#instance)
- [`Surface`](#surface)

**Enums**

- [`CreateSurfaceError`](#createsurfaceerror)
- [`GetSurfaceSupportError`](#getsurfacesupporterror)
- [`RequestDeviceError`](#requestdeviceerror) - Error when requesting a device from the adapter

**Type Aliases**

- [`RequestAdapterOptions`](#requestadapteroptions)

---

## wgpu_core::instance::Adapter

*Struct*

**Methods:**

- `fn new(raw: hal::DynExposedAdapter) -> Self`
- `fn backend(self: &Self) -> Backend` - Returns the backend this adapter is using.
- `fn is_surface_supported(self: &Self, surface: &Surface) -> bool`
- `fn get_info(self: &Self) -> wgt::AdapterInfo`
- `fn features(self: &Self) -> wgt::Features`
- `fn limits(self: &Self) -> wgt::Limits`
- `fn downlevel_capabilities(self: &Self) -> wgt::DownlevelCapabilities`
- `fn get_presentation_timestamp(self: &Self) -> wgt::PresentationTimestamp`
- `fn cooperative_matrix_properties(self: &Self) -> Vec<wgt::CooperativeMatrixProperties>`
- `fn get_texture_format_features(self: &Self, format: wgt::TextureFormat) -> wgt::TextureFormatFeatures`
- `fn create_device_and_queue(self: &Arc<Self>, desc: &DeviceDescriptor, instance_flags: InstanceFlags) -> Result<(Arc<Device>, Arc<Queue>), RequestDeviceError>`

**Traits:** ResourceType



## wgpu_core::instance::CreateSurfaceError

*Enum*

**Variants:**
- `BackendNotEnabled(wgt::Backend)`
- `FailedToCreateSurfaceForAnyBackend(hashbrown::HashMap<wgt::Backend, hal::InstanceError>)`
- `MismatchingDisplayHandle`
- `MissingDisplayHandle`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::instance::GetSurfaceSupportError

*Enum*

**Variants:**
- `NotSupportedByBackend(wgt::Backend)`
- `FailedToRetrieveSurfaceCapabilitiesForAdapter`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_core::instance::Instance

*Struct*

**Fields:**
- `flags: wgt::InstanceFlags`

**Methods:**

- `fn new(name: &str, instance_desc: wgt::InstanceDescriptor, telemetry: Option<hal::Telemetry>) -> Self`
- `fn raw(self: &Self, backend: Backend) -> Option<&dyn hal::DynInstance>`
- `fn as_hal<A>(self: &Self) -> Option<&<A as >::Instance>` - # Safety
- `fn create_surface(self: &Self, display_handle: Option<raw_window_handle::RawDisplayHandle>, window_handle: raw_window_handle::RawWindowHandle) -> Result<Surface, CreateSurfaceError>` - Creates a new surface targeting the given display/window handles.
- `fn create_surface_from_visual(self: &Self, visual: *mut core::ffi::c_void) -> Result<Surface, CreateSurfaceError>` - # Safety
- `fn create_surface_from_surface_handle(self: &Self, surface_handle: *mut core::ffi::c_void) -> Result<Surface, CreateSurfaceError>` - # Safety
- `fn create_surface_from_swap_chain_panel(self: &Self, swap_chain_panel: *mut core::ffi::c_void) -> Result<Surface, CreateSurfaceError>` - # Safety
- `fn enumerate_adapters(self: &Self, backends: Backends, apply_limit_buckets: bool) -> Vec<Adapter>`
- `fn request_adapter(self: &Self, desc: &wgt::RequestAdapterOptions<&Surface>, backends: Backends) -> Result<Adapter, wgt::RequestAdapterError>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## wgpu_core::instance::RequestAdapterOptions

*Type Alias*: `wgt::RequestAdapterOptions<crate::SurfaceId>`



## wgpu_core::instance::RequestDeviceError

*Enum*

Error when requesting a device from the adapter

**Variants:**
- `Device(crate::DeviceError)`
- `LimitsExceeded(crate::FailedLimit)`
- `TimestampNormalizerInitFailed(crate::timestamp_normalization::TimestampNormalizerInitError)`
- `UnsupportedFeature(wgt::Features)`
- `ExperimentalFeaturesNotEnabled(wgt::Features)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: FailedLimit) -> Self`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## wgpu_core::instance::Surface

*Struct*

**Fields:**
- `surface_per_backend: hashbrown::HashMap<wgt::Backend, alloc::boxed::Box<dyn hal::DynSurface>>`

**Methods:**

- `fn get_capabilities(self: &Self, adapter: &Adapter) -> Result<hal::SurfaceCapabilities, GetSurfaceSupportError>`
- `fn get_capabilities_with_raw(self: &Self, adapter: &hal::DynExposedAdapter) -> Result<hal::SurfaceCapabilities, GetSurfaceSupportError>`
- `fn display_hdr_info(self: &Self, adapter: &Adapter) -> wgt::DisplayHdrInfo` - Returns the HDR / luminance characteristics of the display backing this
- `fn display_hdr_info_with_raw(self: &Self, adapter: &hal::DynExposedAdapter) -> wgt::DisplayHdrInfo`
- `fn raw(self: &Self, backend: Backend) -> Option<&dyn hal::DynSurface>`
- `fn get_current_texture(self: &Self) -> Result<ResolvedSurfaceOutput, SurfaceError>`
- `fn present(self: &Self) -> Result<Status, SurfaceError>`
- `fn discard(self: &Self) -> Result<(), SurfaceError>`
- `fn release(self: &Self) -> Result<(), SurfaceError>` - Like `discard`, drops the inner texture reference, but skips the

**Traits:** ResourceType

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



