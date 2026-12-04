**wgpu_core > pipeline_cache**

# Module: pipeline_cache

## Contents

**Enums**

- [`PipelineCacheValidationError`](#pipelinecachevalidationerror)

---

## wgpu_core::pipeline_cache::PipelineCacheValidationError

*Enum*

**Variants:**
- `Truncated`
- `Extended`
- `Corrupted`
- `Outdated`
- `DeviceMismatch`
- `Unsupported`

**Methods:**

- `fn was_avoidable(self: &Self) -> bool` - Could the error have been avoided?

**Traits:** Eq, Error

**Trait Implementations:**

- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



