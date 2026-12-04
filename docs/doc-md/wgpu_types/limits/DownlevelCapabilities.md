**wgpu_types > limits > DownlevelCapabilities**

# Module: limits::DownlevelCapabilities

## Contents

**Functions**

- [`is_webgpu_compliant`](#is_webgpu_compliant) - Returns true if the underlying platform offers complete support of the baseline WebGPU standard.

---

## wgpu_types::limits::DownlevelCapabilities::is_webgpu_compliant

*Function*

Returns true if the underlying platform offers complete support of the baseline WebGPU standard.

If this returns false, some parts of the API will result in validation errors where they would not normally.
These parts can be determined by the values in this structure.

```rust
fn is_webgpu_compliant(self: &Self) -> bool
```



