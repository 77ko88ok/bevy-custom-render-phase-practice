**wgpu_types > device**

# Module: device

## Contents

**Structs**

- [`DeviceDescriptor`](#devicedescriptor) - Describes a [`Device`](../wgpu/struct.Device.html).

**Enums**

- [`MemoryHints`](#memoryhints) - Hints to the device about the memory allocation strategy.
- [`Trace`](#trace) - Controls API call tracing and specifies where the trace is written.

---

## wgpu_types::device::DeviceDescriptor

*Struct*

Describes a [`Device`](../wgpu/struct.Device.html).

Corresponds to [WebGPU `GPUDeviceDescriptor`](
https://gpuweb.github.io/gpuweb/#gpudevicedescriptor).

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Debug label for the device.
- `required_features: crate::Features` - Specifies the features that are required by the device request.
- `required_limits: crate::Limits` - Specifies the limits that are required by the device request.
- `experimental_features: crate::ExperimentalFeatures` - Specifies whether `self.required_features` is allowed to contain experimental features.
- `memory_hints: MemoryHints` - Hints for memory allocation strategies.
- `trace: Trace` - Whether API tracing for debugging is enabled,

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> DeviceDescriptor<K>` - Takes a closure and maps the label of the device descriptor into another.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::device::MemoryHints

*Enum*

Hints to the device about the memory allocation strategy.

Some backends may ignore these hints.

**Variants:**
- `Performance` - Favor performance over memory usage (the default value).
- `MemoryUsage` - Favor memory usage over performance.
- `Manual{ suballocated_device_memory_block_size: core::ops::Range<u64> }` - Applications that have control over the content that is rendered

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`



## wgpu_types::device::Trace

*Enum*

Controls API call tracing and specifies where the trace is written.

**Variants:**
- `Off` - Tracing disabled.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



