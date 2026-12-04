**wgpu_core > limits**

# Module: limits

## Contents

**Structs**

- [`FailedLimit`](#failedlimit)

**Functions**

- [`apply_limit_buckets`](#apply_limit_buckets) - Apply [limit bucketing][lt] to the adapter limits and features in `raw`.

---

## wgpu_core::limits::FailedLimit

*Struct*

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WebGpuError**
  - `fn webgpu_error_type(self: &Self) -> ErrorType`



## wgpu_core::limits::apply_limit_buckets

*Function*

Apply [limit bucketing][lt] to the adapter limits and features in `raw`.

Finds a supported bucket and replaces the capabilities with the set defined by
the bucket. If no suitable bucket is found, returns `None`, but this should only
happen with downlevel devices, and attempting to use limit bucketing with
downlevel devices is not recommended.

[lt]: self#Limit-bucketing

```rust
fn apply_limit_buckets(raw: hal::DynExposedAdapter) -> Option<hal::DynExposedAdapter>
```



