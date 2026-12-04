# wgpu

`wgpu` is a cross-platform, safe, pure-Rust graphics API. It runs natively on
Vulkan, Metal, D3D12, and OpenGL; and on top of WebGL2 and WebGPU on wasm.

The API is based on the [WebGPU standard][webgpu], but is a fully native Rust library.
It serves as the core of the WebGPU integration in Firefox, Servo, and Deno.

[webgpu]: https://gpuweb.github.io/gpuweb/

## Getting Started

The main entry point to the API is the [`Instance`] type, from which you can create [`Adapter`], [`Device`], and [`Surface`].

If you are new to `wgpu` and graphics programming, we recommend starting with [Learn Wgpu].
<!-- Note, "Learn Wgpu" is using the capitalization style in their header, NOT our styling -->

Additionally, [WebGPU Fundamentals] is a tutorial for WebGPU which is very similar to our API, minus differences between Rust and Javascript.

We have a [wiki](https://github.com/gfx-rs/wgpu/wiki) which has information on useful architecture patterns, debugging tips, and more getting started information.

There are examples for this version [available on GitHub](https://github.com/gfx-rs/wgpu/tree/v30/examples#readme).

The API is refcounted, so all handles are cloneable, and if you create a resource which references another,
it will automatically keep dependent resources alive.

`wgpu` uses the coordinate systems of D3D and Metal. Depth ranges from [0, 1].

| Render                | Texture                |
| --------------------- | ---------------------- |
| ![render_coordinates] | ![texture_coordinates] |

`wgpu`'s MSRV is **1.87**.

[Learn Wgpu]: https://sotrh.github.io/learn-wgpu/
[WebGPU Fundamentals]: https://webgpufundamentals.org/
[render_coordinates]: https://raw.githubusercontent.com/gfx-rs/wgpu/refs/heads/v30/docs/render_coordinates.png
[texture_coordinates]: https://raw.githubusercontent.com/gfx-rs/wgpu/refs/heads/v30/docs/texture_coordinates.png

## Extension Specifications

While the core of `wgpu` is based on the WebGPU standard, we also support extensions that allow for features that the standard does not have yet.
For high-level documentation on how to use these extensions, see documentation on [`Features`] or the relevant specification:

🧪EXPERIMENTAL🧪 APIs are subject to change and may allow undefined behavior if used incorrectly.

- 🧪EXPERIMENTAL🧪 [Ray Tracing](https://github.com/gfx-rs/wgpu/blob/v30/docs/api-specs/ray_tracing.md).
- 🧪EXPERIMENTAL🧪 [Mesh Shading](https://github.com/gfx-rs/wgpu/blob/v30/docs/api-specs/mesh_shading.md).

## Shader Support

`wgpu` can consume shaders in [WGSL](https://gpuweb.github.io/gpuweb/wgsl/), SPIR-V, and GLSL.
Both [HLSL](https://github.com/Microsoft/DirectXShaderCompiler) and [GLSL](https://github.com/KhronosGroup/glslang)
have compilers to target SPIR-V. All of these shader languages can be used with any backend as we handle all of the conversions. Additionally, support for these shader inputs is not going away.

While WebGPU does not support any shading language other than WGSL, we will automatically convert your
non-WGSL shaders if you're running on WebGPU.

WGSL is always supported by default, but GLSL and SPIR-V need features enabled to compile in support.

To enable WGSL shaders, enable the `wgsl` feature of `wgpu` (enabled by default).
To enable SPIR-V shaders, enable the `spirv` feature of `wgpu`.
To enable GLSL shaders, enable the `glsl` feature of `wgpu`.

## Feature flags
 ### Backends
* **`dx12`** *(enabled by default)* —  Enables the DX12 backend on Windows.
* **`metal`** *(enabled by default)* —  Enables the Metal backend on macOS & iOS.
* **`vulkan`** *(enabled by default)* —  Enables the Vulkan backend on Windows, Linux, and Android.
* **`gles`** *(enabled by default)* —  Enables the OpenGL/GLES backend on Windows, Linux, Android, and Emscripten.
* **`webgpu`** *(enabled by default)* —  Enables the WebGPU backend on WebAssembly.

 ### Conditional Backends
* **`angle`** —  Enables the GLES backend on macOS only for use with [ANGLE](https://github.com/google/angle).
* **`vulkan-portability`** —  Enables the Vulkan backend on macOS & iOS only for use with [MoltenVK](https://github.com/KhronosGroup/MoltenVK).
* **`webgl`** —  Enables the GLES backend on WebAssembly only.

 ### Backend features
* **`drm`** —  Support creating textures from DRM display/window handles.
* **`noop`** —  Enables the noop backend for testing.
 
  This backend allows creating resources such as buffers and textures,
  but performs no computation.
  Because it lacks basic functionality, it is only actually used if explicitly enabled
  through `NoopBackendOptions`.

 **Note:** In the documentation, if you see that an item depends on a backend,
 it means that the item is only available when that backend is enabled _and_ the backend
 is supported on the current platform.
 ### Shading language support
 These features enable support for that input language on all platforms.
 We will translate the input language to whatever the backend requires.
* **`spirv`** —  Enable accepting SPIR-V shaders as input.
* **`glsl`** —  Enable accepting GLSL shaders as input.
* **`wgsl`** *(enabled by default)* —  Enable accepting WGSL shaders as input.
* **`naga-ir`** —  Enable accepting naga IR shaders as input.

 ### Assertions and Serialization
* **`strict_asserts`** —  Apply run-time checks, even in release builds. These are in addition
  to the validation carried out at public APIs in all builds.
* **`serde`** —  Enables serialization via `serde` on common wgpu types.
* **`trace`** —  Allow writing of trace capture files. See [`Adapter::request_device`].

 ### External libraries
 The following features facilitate integration with third-party supporting libraries.
* **`static-dxc`** —  Enables statically linking DXC.
 
  Normally, to use the modern DXC shader compiler with wgpu, the final application
  must be shipped alongside `dxcompiler.dll` (min v1.8.2502) (which can be downloaded from [Microsoft's GitHub][dxc]).
  This feature statically links a version of DXC so that no external binaries are required
  to compile DX12 shaders.
 
  [dxc]: https://github.com/Microsoft/DirectXShaderCompiler

 ### Other
* **`counters`** —  Internally count resources and events for debugging purposes. If the counters
  feature is disabled, the counting infrastructure is removed from the build and
  the exposed counters always return 0.
* **`fragile-send-sync-non-atomic-wasm`** —  Implement `Send` and `Sync` on Wasm, but only if atomics are not enabled.
 
  WebGL/WebGPU objects can not be shared between threads.
  However, it can be useful to artificially mark them as `Send` and `Sync`
  anyways to make it easier to write cross-platform code.
  This is technically *very* unsafe in a multithreaded environment,
  but on a wasm binary compiled without atomics is a definitionally single-threaded environment.
* **`web`** *(enabled by default)* —  Use web-specific libraries on WASM
 
  Those libraries (wasm-bindgen, web-sys, js-sys) can only be used when there is a JavaScript
  context around the WASM VM, e.g., when the WASM binary is used in a browser.
* **`std`** *(enabled by default)* —  Enables use of the standard library within `wgpu` and its dependencies.
 
  This can allow for better error reporting and for improved multithreading
  support.
* **`parking_lot`** *(enabled by default)* —  Uses `parking_lot` as the implementation for locking primitives.
 
  This is a recommended feature for most users and should only be disabled when
  required, e.g., for `no_std` support.
  If disabled, either `std::sync::Mutex` or `core::cell::RefCell` will be used,
  based on whether `std` is enabled or not.
* **`exhaust`** —  Enables `exhaust` method for `TextureFormat` of `wgpu-types`.
 
  This is relevant for `wgpu-info`.

### Feature Aliases

These features aren't actually features on the crate itself, but a convenient shorthand for
complicated cases.

- **`wgpu_core`** --- Enabled when there is any non-webgpu backend enabled on the platform.
- **`naga`** --- Enabled when target `glsl` or `spirv` input is enabled, or when `wgpu_core` is enabled.

## Surface color spaces and HDR output

A surface can present in different color spaces to get HDR or wide-gamut
output onto the screen. This is configured through
[`SurfaceConfiguration::color_space`], and the rest of this section is a
concept primer on how it works.

### HDR output in a nutshell

By default a surface is standard dynamic range (SDR) with the sRGB gamut: the
value `1.0` is the brightest white, anything above it clips, and only colors
within sRGB are expressible. Other [`SurfaceColorSpace`]s opt into a **wider
gamut** (for example [`DisplayP3`](SurfaceColorSpace::DisplayP3), still SDR
but with more saturated colors than sRGB), **high dynamic range** (values
above `1.0` drive brighter-than-white output), or both (for example
[`Bt2100Pq`](SurfaceColorSpace::Bt2100Pq), aka HDR10), on platforms that
support it.

Three ideas carry most of the weight:

* **Reference white and headroom.** Brightness is measured in *nits*
  (cd/m²). On HDR-capable monitors, SDR reference white (plain white, `(1.0, 1.0, 1.0)` in the
  extended color spaces) sits *below* the display's peak output on purpose, so
  highlights have room above it. That gap is the display's *headroom*.
* **The transfer function is a round-trip.** Your shader applies an
  encoding transfer function (the OETF) to turn the light it computed into a
  stored signal, and the display applies the inverse decoding transfer
  function (the EOTF) to turn it back into light. Choosing a color space
  chooses which transfer functions both ends use.
* **Who applies the encoding transfer function.** wgpu applies it for you
  **only** when you render to an `*Srgb` texture view format, where the GPU
  runs the sRGB OETF when a value is stored to a texture. For every other
  color space (linear extended sRGB, encoded extended sRGB or P3, PQ, HLG)
  **the values your shader writes to the surface texture must already be
  encoded by you**, along with any gamut conversion; in a typical renderer
  this happens in a final tone-mapping or post-processing pass. wgpu hands
  the signal to the compositor unchanged; getting this wrong produces a
  wrong image with no error.

wgpu does **not** tonemap or gamut-map for you. It gives you the surface
and, through [`DisplayHdrInfo`], the display's advisory capabilities;
*choosing* and *applying* a tone curve is your application's job.

### The practical path

1. **Query capabilities.** Call `Surface::get_capabilities`. To use HDR or
   wide-gamut output, read [`SurfaceCapabilities::format_capabilities`] (each
   format and the [`SurfaceColorSpaces`] it supports), **not**
   [`SurfaceCapabilities::formats`]: the latter lists only formats usable
   with [`Auto`](SurfaceColorSpace::Auto), which never selects HDR.
   [`SurfaceCapabilities::color_spaces`] is a convenience lookup for one
   format.
2. **Optionally query the display.** Call `Surface::display_hdr_info` for the
   current [`DisplayHdrInfo`] (peak and SDR-white nits, EDR headroom,
   primaries, and a coarse dynamic-range/gamut bucket). Use it to pick a
   tone-map target ([`DisplayHdrInfo::tone_map_headroom`]); *whether* HDR is
   worthwhile is the capability question from step 1, not this live value.
   Every field is advisory and optional; `None` means "cannot tell here",
   never "SDR".
3. **Choose a format and color space.** Intersect what you want with what
   step 1 advertises, in your own preference order (for example HDR10, then
   linear extended sRGB, then encoded extended sRGB, then SDR
   [`Srgb`](SurfaceColorSpace::Srgb)). Keep an SDR fallback for when nothing
   HDR is advertised, such as when OS HDR is off.
4. **Configure the surface.** Set [`SurfaceConfiguration::color_space`] and
   `format`. [`Auto`](SurfaceColorSpace::Auto) (the default) reproduces
   wgpu's historical behavior and never picks HDR; any other value must be in
   that format's advertised set or configuration fails validation.
5. **Encode what you write to the surface texture.** For an `*Srgb` format,
   output linear and the hardware encodes for you. Otherwise the values your
   shader writes to the surface texture must already carry the encoding the
   chosen color space expects (sRGB, extended sRGB, PQ, or HLG) **and** any
   gamut conversion (for example outputting in the BT.2020 gamut for HDR10);
   in a typical renderer you do this in a final tone-mapping or
   post-processing pass. See the table below.
6. **Present** as usual. If OS HDR is toggled mid-run, you'll see it on the
   next `Surface::display_hdr_info` poll; re-query `Surface::get_capabilities`
   and re-run the steps above.

The standalone [HDR surface example] implements every step, including the
encoding transfer function for each color space.

### What to output from your fragment shader

What the values your shader writes to the surface texture must contain for
each color space, and whether wgpu applies the transfer function for you:

| Color space | Typical format | You write | wgpu encodes? |
| ----------- | -------------- | --------- | ------------- |
| `Srgb`, `*Srgb` format | `{Rgba,Bgra}8UnormSrgb` | linear | **yes** (hardware sRGB OETF on store) |
| `Srgb`, non-srgb format | `{Rgba,Bgra}8Unorm` | sRGB-encoded | no; apply the sRGB OETF yourself or use `*Srgb` instead |
| `ExtendedSrgbLinear` (scRGB) | `Rgba16Float` | linear, `1.0` = SDR white | no, but no encoding is necessary |
| `ExtendedSrgb` | `Rgba16Float` | extended sRGB-encoded | no; apply the extended sRGB OETF yourself |
| `DisplayP3` | `Bgra8Unorm` | sRGB-encoded, P3 primaries | no; apply the sRGB OETF (after gamut-mapping to P3) |
| `ExtendedDisplayP3` | `Rgba16Float` | extended sRGB-encoded, P3 primaries | no; apply the extended sRGB OETF (after gamut-mapping to P3) |
| `Bt2100Pq` (HDR10) | `Rgb10a2Unorm` | PQ-encoded, BT.2020 primaries | no; apply the PQ OETF (after gamut-mapping to BT.2020) |
| `Bt2100Hlg` | `Rgb10a2Unorm` | HLG-encoded, BT.2020 primaries | no; apply the HLG OETF (after gamut-mapping to BT.2020) |

In short, wgpu applies the transfer function for you only when you render to
an `*Srgb` format. In every other case the values your shader writes to the
surface texture must already carry both the transfer function and any gamut
conversion. The [HDR surface example] implements every encoder in WGSL.

### Glossary

* **Chromaticity** --- a color's hue and saturation independent of its
  brightness, given as an `(x, y)` coordinate on the CIE 1931 diagram.
* **Primaries / gamut** --- the chromaticities of the red, green, and blue a
  color space addresses, and so the range of colors it can express. [BT.709]
  is the sRGB gamut, [Display P3] is wider, and [BT.2020] is wider still.
* **White point** --- the chromaticity of `R = G = B` (what "white" looks
  like). Every color space here uses [D65], standard daylight.
* **Transfer function (OETF / EOTF)** --- how stored values map to light. The
  *OETF* is the encoding transfer function your application applies; the
  *EOTF* is the inverse decoding transfer function the display applies.
* **SDR / HDR** --- standard dynamic range clips at `1.0` (reference white);
  high dynamic range lets values above `1.0` drive brighter-than-white
  output.
* **Nits and reference white** --- a *nit* (cd/m²) is a unit of brightness;
  *reference white* (also called *paper white*, especially on Windows) is the
  brightness of SDR plain white, set below the panel's peak so highlights have
  room above it.
* **Headroom (EDR)** --- how much brighter than current SDR white the display
  can go right now, as a multiplier (`1.0` means none). Dynamic; see
  [`DisplayHdrInfo::tone_map_headroom`].
* **PQ / HLG** --- the two HDR transfer functions: [PQ] (SMPTE ST 2084,
  HDR10) encodes absolute luminance, [HLG] (BT.2100) encodes relative
  luminance.
* **scRGB / extended-range sRGB** --- sRGB extended past 0.0..=1.0 for
  HDR: [scRGB] is *linear*
  ([`ExtendedSrgbLinear`](SurfaceColorSpace::ExtendedSrgbLinear)), while
  [`ExtendedSrgb`](SurfaceColorSpace::ExtendedSrgb) is the same range but
  sRGB-*encoded* (gamma), the web's HDR path.

[HDR surface example]: https://github.com/gfx-rs/wgpu/tree/v30/examples/standalone/03_hdr_surface
[BT.709]: https://www.itu.int/rec/R-REC-BT.709
[BT.2020]: https://www.itu.int/rec/R-REC-BT.2020
[Display P3]: https://en.wikipedia.org/wiki/DCI-P3#Display_P3
[D65]: https://en.wikipedia.org/wiki/Standard_illuminant#D65_values
[PQ]: https://en.wikipedia.org/wiki/Perceptual_quantizer
[HLG]: https://www.itu.int/rec/R-REC-BT.2100
[scRGB]: https://en.wikipedia.org/wiki/ScRGB


## Modules

### [`wgpu`](wgpu.md)

*1 module, 3 macros*

### [`api`](api.md)

*1 type alias*

### [`api::adapter`](api/adapter.md)

*1 struct, 1 type alias*

### [`api::adapter::Adapter`](api/adapter/Adapter.md)

*1 function*

### [`api::bind_group`](api/bind_group.md)

*1 enum, 4 structs*

### [`api::bind_group_layout`](api/bind_group_layout.md)

*2 structs*

### [`api::blas`](api/blas.md)

*2 enums, 7 type aliases, 9 structs*

### [`api::blas::Blas`](api/blas/Blas.md)

*2 functions*

### [`api::blas::TlasInstance`](api/blas/TlasInstance.md)

*2 functions*

### [`api::buffer`](api/buffer.md)

*1 enum, 1 type alias, 6 structs*

### [`api::buffer::Buffer`](api/buffer/Buffer.md)

*6 functions*

### [`api::buffer::BufferSlice`](api/buffer/BufferSlice.md)

*4 functions*

### [`api::buffer::BufferViewMut`](api/buffer/BufferViewMut.md)

*2 functions*

### [`api::command_buffer`](api/command_buffer.md)

*1 struct*

### [`api::command_buffer::CommandBuffer`](api/command_buffer/CommandBuffer.md)

*1 function*

### [`api::command_encoder`](api/command_encoder.md)

*1 struct, 3 type aliases*

### [`api::command_encoder::CommandEncoder`](api/command_encoder/CommandEncoder.md)

*11 functions*

### [`api::common_pipeline`](api/common_pipeline.md)

*2 structs*

### [`api::compute_pass`](api/compute_pass.md)

*3 structs*

### [`api::compute_pass::ComputePass`](api/compute_pass/ComputePass.md)

*4 functions*

### [`api::compute_pipeline`](api/compute_pipeline.md)

*2 structs*

### [`api::compute_pipeline::ComputePipeline`](api/compute_pipeline/ComputePipeline.md)

*1 function*

### [`api::device`](api/device.md)

*1 trait, 2 enums, 2 type aliases, 3 structs*

### [`api::device::Device`](api/device/Device.md)

*21 functions*

### [`api::device::ErrorScopeGuard`](api/device/ErrorScopeGuard.md)

*1 function*

### [`api::external_texture`](api/external_texture.md)

*1 struct, 1 type alias*

### [`api::instance`](api/instance.md)

*2 structs*

### [`api::instance::Instance`](api/instance/Instance.md)

*6 functions*

### [`api::pipeline_cache`](api/pipeline_cache.md)

*1 struct*

### [`api::pipeline_cache::PipelineCache`](api/pipeline_cache/PipelineCache.md)

*1 function*

### [`api::pipeline_layout`](api/pipeline_layout.md)

*2 structs*

### [`api::query_set`](api/query_set.md)

*1 struct, 1 type alias*

### [`api::queue`](api/queue.md)

*1 type alias, 3 structs*

### [`api::queue::Queue`](api/queue/Queue.md)

*6 functions*

### [`api::render_bundle`](api/render_bundle.md)

*1 struct, 1 type alias*

### [`api::render_bundle_encoder`](api/render_bundle_encoder.md)

*2 structs*

### [`api::render_bundle_encoder::RenderBundleEncoder`](api/render_bundle_encoder/RenderBundleEncoder.md)

*5 functions*

### [`api::render_pass`](api/render_pass.md)

*5 structs*

### [`api::render_pass::RenderPass`](api/render_pass/RenderPass.md)

*14 functions*

### [`api::render_pipeline`](api/render_pipeline.md)

*8 structs*

### [`api::render_pipeline::RenderPipeline`](api/render_pipeline/RenderPipeline.md)

*1 function*

### [`api::sampler`](api/sampler.md)

*1 struct, 1 type alias*

### [`api::shader_module`](api/shader_module.md)

*1 type alias, 2 enums, 5 structs*

### [`api::surface`](api/surface.md)

*1 type alias, 2 enums, 2 structs, 2 traits*

### [`api::surface::Surface`](api/surface/Surface.md)

*2 functions*

### [`api::surface_texture`](api/surface_texture.md)

*1 enum, 1 struct*

### [`api::texture`](api/texture.md)

*1 struct, 1 type alias*

### [`api::texture::Texture`](api/texture/Texture.md)

*1 function*

### [`api::texture_view`](api/texture_view.md)

*1 struct, 1 type alias*

### [`api::tlas`](api/tlas.md)

*1 struct, 1 type alias*

### [`util`](util.md)

*1 function, 1 struct, 1 trait*

### [`util::DownloadBuffer`](util/DownloadBuffer.md)

*1 function*

### [`util::belt`](util/belt.md)

*1 struct*

### [`util::belt::StagingBelt`](util/belt/StagingBelt.md)

*6 functions*

### [`util::device`](util/device.md)

*1 struct, 1 trait*

### [`util::encoder`](util/encoder.md)

*1 trait*

### [`util::init`](util/init.md)

*4 functions*

### [`util::spirv`](util/spirv.md)

*1 function*

### [`util::texture_blitter`](util/texture_blitter.md)

*2 structs*

### [`util::texture_blitter::TextureBlitter`](util/texture_blitter/TextureBlitter.md)

*1 function*

