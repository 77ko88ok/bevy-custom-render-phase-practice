**wgpu > util > spirv**

# Module: util::spirv

## Contents

**Functions**

- [`make_spirv_raw`](#make_spirv_raw) - Version of [`make_spirv()`] intended for use with

---

## wgpu::util::spirv::make_spirv_raw

*Function*

Version of [`make_spirv()`] intended for use with
[`Device::create_shader_module_passthrough()`].

Returns a raw slice instead of [`ShaderSource`].

# Panics

This function panics if:

- `data.len()` is not a multiple of 4
- `data` does not begin with the SPIR-V magic number

It does not check that the data is a valid SPIR-V module in any other way.

```rust
fn make_spirv_raw(bytes: &[u8]) -> alloc::borrow::Cow<[u32]>
```



