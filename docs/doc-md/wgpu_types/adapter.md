**wgpu_types > adapter**

# Module: adapter

## Contents

**Structs**

- [`AdapterInfo`](#adapterinfo) - Information about an adapter.
- [`AdapterLimitBucketInfo`](#adapterlimitbucketinfo) - Information about the applied limit bucket, present in the `limit_bucket` field
- [`CooperativeMatrixProperties`](#cooperativematrixproperties) - Describes a supported cooperative matrix configuration.
- [`RequestAdapterOptions`](#requestadapteroptions) - Options for requesting adapter.

**Enums**

- [`CooperativeScalarType`](#cooperativescalartype) - The underlying scalar type of the cooperative matrix component.
- [`DeviceType`](#devicetype) - Supported physical device types.
- [`FeatureLevel`](#featurelevel) - A set of requested capabilities when choosing a physical adapter.
- [`PowerPreference`](#powerpreference) - Power Preference when choosing a physical adapter.
- [`RequestAdapterError`](#requestadaptererror) - Error when [`Instance::request_adapter()`] fails.

---

## wgpu_types::adapter::AdapterInfo

*Struct*

Information about an adapter.

**Fields:**
- `name: alloc::string::String` - Adapter name
- `vendor: u32` - [`Backend`]-specific vendor ID of the adapter
- `device: u32` - [`Backend`]-specific device ID of the adapter
- `device_type: DeviceType` - Type of device
- `device_pci_bus_id: alloc::string::String` - [`Backend`]-specific PCI bus ID of the adapter.
- `driver: alloc::string::String` - Driver name
- `driver_info: alloc::string::String` - Driver info
- `backend: crate::Backend` - Backend used for device
- `subgroup_min_size: u32` - Minimum possible size of a subgroup on this adapter. Will
- `subgroup_max_size: u32` - Maximum possible size of a subgroup on this adapter. Will
- `transient_saves_memory: Option<bool>` - Whether adding [`TextureUsages::TRANSIENT_ATTACHMENT`] to a texture will decrease memory usage.
- `limit_bucket: Option<AdapterLimitBucketInfo>` - If limit bucketing was requested, contains the name of the applied

**Methods:**

- `fn new(device_type: DeviceType, backend: Backend) -> Self` - Create a new `AdapterInfo` with the given device type and backend.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::adapter::AdapterLimitBucketInfo

*Struct*

Information about the applied limit bucket, present in the `limit_bucket` field
of [`AdapterInfo`] when limit bucketing is requested.

**Fields:**
- `name: alloc::borrow::Cow<'static, str>` - The name of the assigned bucket.
- `raw_limits: crate::Limits` - The adapter's original limits, before bucketing was applied.
- `raw_features: crate::Features` - The adapter's original features, before bucketing was applied.
- `raw_subgroup_min_size: u32` - The adapter's original subgroup_min_size, before bucketing was applied.
- `raw_subgroup_max_size: u32` - The adapter's original subgroup_max_size, before bucketing was applied.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::adapter::CooperativeMatrixProperties

*Struct*

Describes a supported cooperative matrix configuration.

Cooperative matrices perform the operation `C = A * B + C` where:
- `A` is an M×K matrix
- `B` is a K×N matrix
- `C` is an M×N matrix (both input accumulator and output)

**Fields:**
- `m_size: u32` - Number of rows in matrices A and C (M dimension)
- `n_size: u32` - Number of columns in matrices B and C (N dimension)
- `k_size: u32` - Number of columns in A / rows in B (K dimension)
- `ab_type: CooperativeScalarType` - Element type for input matrices A and B
- `cr_type: CooperativeScalarType` - Element type for accumulator matrix C and the result
- `saturating_accumulation: bool` - Whether saturating accumulation is supported.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::adapter::CooperativeScalarType

*Enum*

The underlying scalar type of the cooperative matrix component.

**Variants:**
- `F32` - 32-bit floating point.
- `F16` - 16-bit floating point.
- `I32` - 32-bit signed integer.
- `U32` - 32-bit unsigned integer.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::adapter::DeviceType

*Enum*

Supported physical device types.

**Variants:**
- `Other` - Other or Unknown.
- `IntegratedGpu` - Integrated GPU with shared CPU/GPU memory.
- `DiscreteGpu` - Discrete GPU with separate CPU/GPU memory.
- `VirtualGpu` - Virtual / Hosted.
- `Cpu` - Cpu / Software Rendering.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wgpu_types::adapter::FeatureLevel

*Enum*

A set of requested capabilities when choosing a physical adapter.

Corresponds to the defined values of [WebGPU feature level string](
https://gpuweb.github.io/gpuweb/#feature-level-string).

`wgpu` does not support compatibility-level adapters per se.

**Variants:**
- `Core` - The `core` capability set
- `Compatibility` - The `compatibility` capability set

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`



## wgpu_types::adapter::PowerPreference

*Enum*

Power Preference when choosing a physical adapter.

Corresponds to [WebGPU `GPUPowerPreference`](
https://gpuweb.github.io/gpuweb/#enumdef-gpupowerpreference).

**Variants:**
- `None` - Power usage is not considered when choosing an adapter.
- `LowPower` - Adapter that uses the least possible power. This is often an integrated GPU.
- `HighPerformance` - Adapter that has the highest performance. This is often a discrete GPU.

**Methods:**

- `fn from_env() -> Option<Self>` - Get a power preference from the environment variable `WGPU_POWER_PREF`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`



## wgpu_types::adapter::RequestAdapterError

*Enum*

Error when [`Instance::request_adapter()`] fails.

This type is not part of the WebGPU standard, where `requestAdapter()` would simply return null.

[`Instance::request_adapter()`]: ../wgpu/struct.Instance.html#method.request_adapter

**Variants:**
- `NotFound{  }` - No adapter available via the instance’s backends matched the request’s adapter criteria.
- `EnvNotSet` - Attempted to obtain adapter specified by environment variable, but the environment variable

**Traits:** Error

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::adapter::RequestAdapterOptions

*Struct*

Options for requesting adapter.

Corresponds to [WebGPU `GPURequestAdapterOptions`](
https://gpuweb.github.io/gpuweb/#dictdef-gpurequestadapteroptions),
with some wgpu extensions.

**Generic Parameters:**
- S

**Fields:**
- `power_preference: PowerPreference` - Power preference for the adapter.
- `force_fallback_adapter: bool` - Indicates that only a fallback adapter can be returned. This is generally a "software"
- `compatible_surface: Option<S>` - Surface that is required to be presentable with the requested adapter. This does not
- `apply_limit_buckets: bool` - Requests that the returned adapter's limits are mapped to one of several pre-defined

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



