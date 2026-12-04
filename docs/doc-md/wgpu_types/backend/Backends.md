**wgpu_types > backend > Backends**

# Module: backend::Backends

## Contents

**Functions**

- [`all`](#all) - Get a flags value with all known bits set.
- [`from_comma_list`](#from_comma_list) - Generates a set of backends from a comma separated list of case-insensitive backend names.

---

## wgpu_types::backend::Backends::all

*Function*

Get a flags value with all known bits set.

```rust
fn all() -> Self
```



## wgpu_types::backend::Backends::from_comma_list

*Function*

Generates a set of backends from a comma separated list of case-insensitive backend names.

Whitespace is stripped, so both 'gl, dx12' and 'gl,dx12' are valid.

Always returns WEBGPU on wasm over webgpu.

Names:
- vulkan = "vulkan" or "vk"
- dx12   = "dx12" or "d3d12"
- metal  = "metal" or "mtl"
- gles   = "opengl" or "gles" or "gl"
- webgpu = "webgpu"

```rust
fn from_comma_list(string: &str) -> Self
```



