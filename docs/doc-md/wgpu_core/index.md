# wgpu_core

This library safely implements WebGPU on native platforms.
It is designed for integration into browsers, as well as wrapping
into other language-specific user-friendly libraries.

## Feature flags
 See documentation for the `wgpu` crate for more in-depth information on these features.
 ### Logging Configuration
* **`api_log_info`** —  Log all API entry points at info instead of trace level.
  Also, promotes certain debug log calls to info.
* **`resource_log_info`** —  Log resource lifecycle management at info instead of trace level.

 ### Runtime Checks
* **`strict_asserts`** —  Apply run-time checks, even in release builds. These are in addition
  to the validation carried out at public APIs in all builds.

 ### Debugging
* **`observe_locks`** —  Enable lock order observation.

 ### Serialization
* **`serde`** —  Enables serialization via `serde` on common wgpu types.
* **`trace`** —  Enable API tracing.
* **`replay`** —  Enable API replaying

 ### Shading Language Support
* **`wgsl`** —  Enable `ShaderModuleSource::Wgsl`
* **`glsl`** —  Enable `ShaderModuleSource::Glsl`
* **`spirv`** —  Enable `ShaderModuleSource::SpirV`

 ### Other
* **`counters`** —  Internally count resources and events for debugging purposes. If the counters
  feature is disabled, the counting infrastructure is removed from the build and
  the exposed counters always return 0.
* **`fragile-send-sync-non-atomic-wasm`** —  Implement `Send` and `Sync` on Wasm, but only if atomics are not enabled.
* **`std`** *(enabled by default)* —  Enable certain items to be `Send` and `Sync` when they would not otherwise be.
  Also enables backtraces in some error cases when also under cfg(debug_assertions).

 ### External libraries
 The following features facilitate integration with third-party supporting libraries.
* **`static-dxc`** —  Enable using the `mach-dxcompiler-rs` crate to compile DX12 shaders.
* **`portable-atomic`** —  Enable portable atomics on platforms that do not support 64bit atomics.

 ### Target Conditional Features
* **`dx12`** —  DX12 backend
* **`metal`** —  Metal backend
* **`vulkan`** —  Vulkan backend, only available on Windows, Linux, Android
* **`gles`** —  OpenGL backend, only available on Windows, Linux, Android, and Emscripten
* **`webgl`** —  WebGL backend, only available on Emscripten
* **`angle`** —  OpenGL backend, on macOS only
* **`vulkan-portability`** —  Vulkan portability backend, only available on macOS
* **`renderdoc`** —  Renderdoc integration, only available on Windows, Linux, and Android
* **`drm`** —  Support creating textures from DRM display/window handles.
* **`noop`** —  Enable the `noop` backend.


## Modules

### [`wgpu_core`](wgpu_core.md)

*1 function, 17 modules, 3 type aliases, 5 macros*

### [`binding_model`](binding_model.md)

*11 structs, 12 enums, 5 type aliases*

### [`command`](command.md)

*1 module, 3 structs, 3 type aliases, 8 enums*

### [`command::bind`](command/bind.md)

*1 enum*

### [`command::bundle`](command/bundle.md)

*1 module, 1 type alias, 3 enums, 4 structs*

### [`command::bundle::bundle_ffi`](command/bundle/bundle_ffi.md)

*12 functions*

### [`command::clear`](command/clear.md)

*1 enum*

### [`command::compute`](command/compute.md)

*1 type alias, 2 enums, 3 structs*

### [`command::compute_command`](command/compute_command.md)

*1 enum, 1 type alias*

### [`command::draw`](command/draw.md)

*1 struct, 2 enums*

### [`command::encoder_command`](command/encoder_command.md)

*1 enum, 1 trait, 1 type alias, 2 structs*

### [`command::ffi`](command/ffi.md)

*4 type aliases*

### [`command::pass`](command/pass.md)

*3 structs*

### [`command::query`](command/query.md)

*4 enums*

### [`command::render`](command/render.md)

*3 type aliases, 5 enums, 7 structs*

### [`command::render_command`](command/render_command.md)

*1 type alias*

### [`command::timestamp_writes`](command/timestamp_writes.md)

*1 struct*

### [`command::transfer`](command/transfer.md)

*2 enums*

### [`command::transition_resources`](command/transition_resources.md)

*1 enum*

### [`device`](device.md)

*1 constant, 3 enums, 3 type aliases, 4 modules, 5 structs*

### [`device::bgl`](device/bgl.md)

*1 struct*

### [`device::life`](device/life.md)

*1 enum*

### [`device::queue`](device/queue.md)

*1 struct, 1 type alias, 3 enums*

### [`device::resource`](device/resource.md)

*2 structs*

### [`device::resource::Device`](device/resource/Device.md)

*1 function*

### [`error`](error.md)

*1 type alias, 2 structs*

### [`global`](global.md)

*2 structs*

### [`global::Global`](global/Global.md)

*8 functions*

### [`hub`](hub.md)

*2 structs*

### [`id`](id.md)

*1 module, 1 trait, 2 structs, 26 type aliases*

### [`id::markers`](id/markers.md)

*26 enums*

### [`identity`](identity.md)

*1 struct*

### [`identity::IdentityManager`](identity/IdentityManager.md)

*1 function*

### [`instance`](instance.md)

*1 type alias, 3 enums, 3 structs*

### [`instance::Instance`](instance/Instance.md)

*1 function*

### [`limits`](limits.md)

*1 function, 1 struct*

### [`lock::vanilla`](lock/vanilla.md)

*1 struct*

### [`pipeline`](pipeline.md)

*18 structs, 8 enums, 9 type aliases*

### [`pipeline_cache`](pipeline_cache.md)

*1 enum*

### [`present`](present.md)

*1 struct, 1 type alias, 2 enums*

### [`ray_tracing`](ray_tracing.md)

*12 structs, 13 type aliases, 8 enums*

### [`registry`](registry.md)

*1 struct*

### [`resource`](resource.md)

*10 type aliases, 16 enums, 21 structs, 4 traits*

### [`resource::Buffer`](resource/Buffer.md)

*1 function*

### [`scratch`](scratch.md)

*1 struct*

### [`snatch`](snatch.md)

*1 struct*

### [`timestamp_normalization`](timestamp_normalization.md)

*1 enum*

### [`track`](track.md)

*1 enum, 1 struct*

### [`validation`](validation.md)

*1 module, 3 functions, 5 structs, 9 enums*

### [`validation::shader_io_deductions`](validation/shader_io_deductions.md)

*3 enums*

