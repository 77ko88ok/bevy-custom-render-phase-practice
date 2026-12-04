**wgpu > api > adapter > Adapter**

# Module: api::adapter::Adapter

## Contents

**Functions**

- [`request_device`](#request_device) - Requests a connection to a physical device, creating a logical device.

---

## wgpu::api::adapter::Adapter::request_device

*Function*

Requests a connection to a physical device, creating a logical device.

Returns the [`Device`] together with a [`Queue`] that executes command buffers.

[Per the WebGPU specification], an [`Adapter`] may only be used once to create a device.
If another device is wanted, call [`Instance::request_adapter()`] again to get a fresh
[`Adapter`].
However, `wgpu` does not currently enforce this restriction.

# Panics

- `request_device()` was already called on this `Adapter`.
- Features specified by `desc` are not supported by this adapter.
- Unsafe features were requested but not enabled when requesting the adapter.
- Limits requested exceed the values provided by the adapter.
- Adapter does not support all features wgpu requires to safely operate.

[Per the WebGPU specification]: https://www.w3.org/TR/webgpu/#dom-gpuadapter-requestdevice

```rust
fn request_device(self: &Self, desc: &DeviceDescriptor) -> impl Trait
```



