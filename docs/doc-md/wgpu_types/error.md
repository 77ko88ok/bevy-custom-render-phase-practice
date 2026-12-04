**wgpu_types > error**

# Module: error

## Contents

**Enums**

- [`ErrorType`](#errortype) - A classification of WebGPU error for implementers of the WebGPU API to use in their own error

**Traits**

- [`WebGpuError`](#webgpuerror) - A trait for querying the [`ErrorType`] classification of an error.

---

## wgpu_types::error::ErrorType

*Enum*

A classification of WebGPU error for implementers of the WebGPU API to use in their own error
layer(s).

Strongly correlates to the [`GPUError`] and [`GPUErrorFilter`] types in the WebGPU API, with an
additional [`Self::DeviceLost`] variant.

[`GPUError`]: https://gpuweb.github.io/gpuweb/#gpuerror
[`GPUErrorFilter`]: https://gpuweb.github.io/gpuweb/#enumdef-gpuerrorfilter

**Variants:**
- `Internal` - A [`GPUInternalError`].
- `OutOfMemory` - A [`GPUOutOfMemoryError`].
- `Validation` - A [`GPUValidationError`].
- `DeviceLost` - Indicates that device loss occurred. In JavaScript, this means the [`GPUDevice.lost`]

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::error::WebGpuError

*Trait*

A trait for querying the [`ErrorType`] classification of an error.

This is intended to be used as a convenience by implementations of WebGPU to classify errors
returned by [`wgpu_core`](crate).

**Methods:**

- `webgpu_error_type`: Determine the classification of this error as a WebGPU [`ErrorType`].



