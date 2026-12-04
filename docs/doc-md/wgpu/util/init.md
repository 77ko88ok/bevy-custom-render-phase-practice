**wgpu > util > init**

# Module: util::init

## Contents

**Functions**

- [`initialize_adapter_from_env`](#initialize_adapter_from_env) - Initialize the adapter obeying the `WGPU_ADAPTER_NAME` environment variable.
- [`initialize_adapter_from_env_or_default`](#initialize_adapter_from_env_or_default) - Initialize the adapter obeying the `WGPU_ADAPTER_NAME` environment variable and if it doesn't exist fall back on a default adapter.
- [`is_browser_webgpu_supported`](#is_browser_webgpu_supported) - Determines whether the [`Backends::BROWSER_WEBGPU`] backend is supported.
- [`new_instance_with_webgpu_detection`](#new_instance_with_webgpu_detection) - Create an new instance of wgpu, but disabling [`Backends::BROWSER_WEBGPU`] if no WebGPU support was detected.

---

## wgpu::util::init::initialize_adapter_from_env

*Function*

Initialize the adapter obeying the `WGPU_ADAPTER_NAME` environment variable.

```rust
fn initialize_adapter_from_env(instance: &crate::Instance, compatible_surface: Option<&crate::Surface>) -> Result<crate::Adapter, wgt::RequestAdapterError>
```



## wgpu::util::init::initialize_adapter_from_env_or_default

*Function*

Initialize the adapter obeying the `WGPU_ADAPTER_NAME` environment variable and if it doesn't exist fall back on a default adapter.

```rust
fn initialize_adapter_from_env_or_default(instance: &crate::Instance, compatible_surface: Option<&crate::Surface>) -> Result<crate::Adapter, wgt::RequestAdapterError>
```



## wgpu::util::init::is_browser_webgpu_supported

*Function*

Determines whether the [`Backends::BROWSER_WEBGPU`] backend is supported.

The result can only be true if this is called from the main thread or a dedicated worker.
For convenience, this is also supported on non-wasm targets, always returning false there.

```rust
fn is_browser_webgpu_supported() -> bool
```



## wgpu::util::init::new_instance_with_webgpu_detection

*Function*

Create an new instance of wgpu, but disabling [`Backends::BROWSER_WEBGPU`] if no WebGPU support was detected.

If the instance descriptor enables [`Backends::BROWSER_WEBGPU`],
this checks via [`is_browser_webgpu_supported`] for WebGPU support before forwarding
the descriptor with or without [`Backends::BROWSER_WEBGPU`] respectively to [`Instance::new`].

You should prefer this method over [`Instance::new`] if you want to target WebGPU and automatically
fall back to WebGL if WebGPU is not available.
This is because WebGPU support has to be decided upon instance creation and [`Instance::new`]
(being a `sync` function) can't establish WebGPU support (details see [`is_browser_webgpu_supported`]).

# Panics

If no backend feature for the active target platform is enabled,
this method will panic, see [`Instance::enabled_backend_features()`].

```rust
fn new_instance_with_webgpu_detection(instance_desc: wgt::InstanceDescriptor) -> crate::Instance
```



