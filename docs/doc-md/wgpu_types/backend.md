**wgpu_types > backend**

# Module: backend

## Contents

**Structs**

- [`BackendOptions`](#backendoptions) - Options that are passed to a given backend.
- [`Backends`](#backends) - Represents the backends that wgpu will use.
- [`Dx12AgilitySDK`](#dx12agilitysdk) - Configuration for loading a specific [DirectX 12 Agility SDK] runtime.
- [`Dx12BackendOptions`](#dx12backendoptions) - Configuration for the DX12 backend.
- [`ForceShaderModelToken`](#forceshadermodeltoken) - Used to force wgpu to expose certain features on passthrough shaders even when
- [`GlBackendOptions`](#glbackendoptions) - Configuration for the OpenGL/OpenGLES backend.
- [`NoopBackendOptions`](#noopbackendoptions) - Configuration for the noop backend.

**Enums**

- [`Backend`](#backend) - Backends supported by wgpu.
- [`Dx12AgilitySDKLoadFailure`](#dx12agilitysdkloadfailure) - Behavior when the Agility SDK fails to load.
- [`Dx12Compiler`](#dx12compiler) - Selects which DX12 shader compiler to use.
- [`Dx12SwapchainKind`](#dx12swapchainkind) - Selects which kind of swapchain to use on DX12.
- [`Dx12UseFrameLatencyWaitableObject`](#dx12useframelatencywaitableobject) - Whether and how to use a waitable handle obtained from `GetFrameLatencyWaitableObject`.
- [`DxcShaderModel`](#dxcshadermodel) - DXC shader model.
- [`GlDebugFns`](#gldebugfns) - Controls whether OpenGL debug functions are enabled.
- [`GlFenceBehavior`](#glfencebehavior) - Dictate the behavior of fences in OpenGL.
- [`Gles3MinorVersion`](#gles3minorversion) - Selects which OpenGL ES 3 minor version to request.

---

## wgpu_types::backend::Backend

*Enum*

Backends supported by wgpu.

See also [`Backends`].

**Variants:**
- `Noop` - Dummy backend, which may be used for testing.
- `Vulkan` - Vulkan API (Windows, Linux, Android, MacOS via `vulkan-portability`/MoltenVK)
- `Metal` - Metal API (Apple platforms)
- `Dx12` - Direct3D-12 (Windows)
- `Gl` - OpenGL 3.3+ (Windows), OpenGL ES 3.0+ (Linux, Android, MacOS via Angle), and WebGL2
- `BrowserWebGpu` - WebGPU in the browser

**Methods:**

- `fn to_str(self: Self) -> &'static str` - Returns the string name of the backend.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## wgpu_types::backend::BackendOptions

*Struct*

Options that are passed to a given backend.

Part of [`InstanceDescriptor`].

**Fields:**
- `gl: GlBackendOptions` - Options for the OpenGL/OpenGLES backend, [`Backend::Gl`].
- `dx12: Dx12BackendOptions` - Options for the DX12 backend, [`Backend::Dx12`].
- `noop: NoopBackendOptions` - Options for the noop backend, [`Backend::Noop`].

**Methods:**

- `fn from_env_or_default() -> Self` - Choose backend options by calling `from_env` on every field.
- `fn with_env(self: Self) -> Self` - Takes the given options, modifies them based on the environment variables, and returns the result.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::backend::Backends

*Struct*

Represents the backends that wgpu will use.

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> $crate::iter::Iter<Backends>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<Backends>` - Yield a set of contained named flags values.
- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn from_env() -> Option<Self>` - Gets a set of backends from the environment variable `WGPU_BACKEND`.
- `fn with_env(self: &Self) -> Self` - Takes the given options, modifies them based on the `WGPU_BACKEND` environment variable, and returns the result.
- `fn from_comma_list(string: &str) -> Self` - Generates a set of backends from a comma separated list of case-insensitive backend names.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> Backends`
  - `fn all_named() -> Backends`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **BitOr**
  - `fn bitor(self: Self, other: Backends) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(backend: Backend) -> Self`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Default**
  - `fn default() -> Self`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.



## wgpu_types::backend::Dx12AgilitySDK

*Struct*

Configuration for loading a specific [DirectX 12 Agility SDK] runtime.

The Agility SDK allows applications to ship a newer version of the D3D12 runtime
(`D3D12Core.dll`) alongside the application, enabling access to the latest D3D12
features without waiting for the OS to update its built-in runtime. This is the
standard way for games and applications to adopt new D3D12 functionality on older
Windows versions.

Downloads and release notes are available at the [DirectX 12 Agility SDK] page.

wgpu loads the Agility SDK via the [Independent Devices API], which allows
specifying the SDK path and version at runtime without requiring exported constants
or developer mode. The [`sdk_version`](Self::sdk_version) must match the version of
the `D3D12Core.dll` in the provided path exactly, or loading will fail, irrespective of
the OS's built-in runtime version.

If the shipped SDK is older than the system runtime, the system runtime will be used.
This allows applications to ship a minimum SDK version while still benefiting from SDK updates on the user's system.

If the Agility SDK fails to load (version mismatch, missing DLL, unsupported OS,
etc.), the behavior is controlled by [`on_load_failure`](Self::on_load_failure).
By default, wgpu logs a warning and falls back to the system-installed D3D12 runtime.
Set it to [`Error`](Dx12AgilitySDKLoadFailure::Error) to fail instance creation instead
(useful in CI/testing).

## OS requirements

The Independent Devices API requires a Windows update from August/September 2023
or newer:

- [Windows 11 21H2+ (KB5029332)][win11-21h2]
- [Windows 10 22H2+ (KB5029331)][win10-22h2]
- [Windows Server 2022+ (KB5030216)][server-2022]

On older OS builds the Agility SDK will not load and wgpu will log a warning and
fall back to the system runtime (or error, per [`on_load_failure`](Self::on_load_failure)).

[DirectX 12 Agility SDK]: https://devblogs.microsoft.com/directx/directx12agility/
[Independent Devices API]: https://devblogs.microsoft.com/directx/d3d12-independent-devices/
[win11-21h2]: https://support.microsoft.com/en-us/topic/august-22-2023-kb5029332-os-build-22000-2360-preview-8f8aec64-77b4-4225-9a0f-f0153204ae28
[win10-22h2]: https://support.microsoft.com/en-gb/topic/august-22-2023-kb5029331-os-build-19045-3393-preview-9f6c1dbd-0ee6-469b-af24-f9d0bf35ca18
[server-2022]: https://support.microsoft.com/en-au/topic/september-12-2023-kb5030216-os-build-20348-1970-34d4aff3-fd05-4270-b288-4ab6379c7f81

**Fields:**
- `sdk_version: u32` - The Agility SDK version number (e.g., 614 for SDK version 1.614.0).
- `sdk_path: alloc::string::String` - Path to the directory containing the Agility SDK's `D3D12Core.dll`.
- `on_load_failure: Dx12AgilitySDKLoadFailure` - What to do if the Agility SDK fails to load.

**Methods:**

- `fn from_env() -> Option<Self>` - Read Agility SDK configuration from environment variables.
- `fn with_env(self: Self) -> Self` - Takes the given configuration, overrides fields with environment variables if present,

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::backend::Dx12AgilitySDKLoadFailure

*Enum*

Behavior when the Agility SDK fails to load.

See [`Dx12AgilitySDK`] for details on the Agility SDK.

**Variants:**
- `Fallback` - Log a warning and fall back to the system-installed D3D12 runtime.
- `Error` - Fail instance creation entirely if the Agility SDK cannot be loaded.

**Methods:**

- `fn from_env() -> Option<Self>` - Read the load failure behavior from the environment variable
- `fn with_env(self: Self) -> Self` - Takes the given setting, modifies it based on the

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::backend::Dx12BackendOptions

*Struct*

Configuration for the DX12 backend.

Part of [`BackendOptions`].

**Fields:**
- `shader_compiler: Dx12Compiler` - Which DX12 shader compiler to use.
- `presentation_system: Dx12SwapchainKind` - Presentation system to use.
- `latency_waitable_object: Dx12UseFrameLatencyWaitableObject` - Whether to wait for the latency waitable object before acquiring the next swapchain image.
- `force_shader_model: ForceShaderModelToken` - For use with passthrough shaders. Expose features as if this shader model is present, even if you do not
- `agility_sdk: Option<Dx12AgilitySDK>` - Optional Agility SDK configuration for using the Independent Devices API.

**Methods:**

- `fn from_env_or_default() -> Self` - Choose DX12 backend options by calling `from_env` on every field.
- `fn with_env(self: Self) -> Self` - Takes the given options, modifies them based on the environment variables, and returns the result.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_types::backend::Dx12Compiler

*Enum*

Selects which DX12 shader compiler to use.

**Variants:**
- `Fxc` - The Fxc compiler (default) is old, slow and unmaintained.
- `DynamicDxc{ dxc_path: alloc::string::String }` - The Dxc compiler is new, fast and maintained.
- `StaticDxc` - The statically-linked variant of Dxc.
- `Auto` - Use statically-linked DXC if available. Otherwise check for dynamically linked DXC on the PATH. Finally, fallback to FXC.

**Methods:**

- `fn default_dynamic_dxc() -> Self` - Helper function to construct a `DynamicDxc` variant with default paths.
- `fn from_env() -> Option<Self>` - Choose which DX12 shader compiler to use from the environment variable `WGPU_DX12_COMPILER`.
- `fn with_env(self: Self) -> Self` - Takes the given compiler, modifies it based on the `WGPU_DX12_COMPILER` environment variable, and returns the result.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromStr**
  - `fn from_str(value: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::backend::Dx12SwapchainKind

*Enum*

Selects which kind of swapchain to use on DX12.

**Variants:**
- `DxgiFromHwnd` - Use a DXGI swapchain made directly from the window's HWND.
- `DxgiFromVisual` - Use a DXGI swapchain made from a DirectComposition visual made automatically from the window's HWND.

**Methods:**

- `fn from_env() -> Option<Self>` - Choose which presentation system to use from the environment variable `WGPU_DX12_PRESENTATION_SYSTEM`.
- `fn with_env(self: Self) -> Self` - Takes the given presentation system, modifies it based on the `WGPU_DX12_PRESENTATION_SYSTEM` environment variable, and returns the result.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::backend::Dx12UseFrameLatencyWaitableObject

*Enum*

Whether and how to use a waitable handle obtained from `GetFrameLatencyWaitableObject`.

**Variants:**
- `None` - Do not obtain a waitable handle and do not wait for it. The swapchain will
- `Wait` - Obtain a waitable handle and wait for it before acquiring the next swapchain image.
- `DontWait` - Create the swapchain with the `DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT` flag and

**Methods:**

- `fn from_env() -> Option<Self>` - Choose whether to use a frame latency waitable object from the environment variable `WGPU_DX12_USE_FRAME_LATENCY_WAITABLE_OBJECT`.
- `fn with_env(self: Self) -> Self` - Takes the given setting, modifies it based on the `WGPU_DX12_USE_FRAME_LATENCY_WAITABLE_OBJECT` environment variable, and returns the result.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_types::backend::DxcShaderModel

*Enum*

DXC shader model.

**Variants:**
- `V6_0`
- `V6_1`
- `V6_2`
- `V6_3`
- `V6_4`
- `V6_5`
- `V6_6`
- `V6_7`
- `V6_8`
- `V6_9`

**Methods:**

- `fn from_dxc_version(major: u32, minor: u32) -> Self` - Get the shader model supported by a certain DXC version.
- `fn from_parts(major: u32, minor: u32) -> Self` - Parse a DxcShaderModel from its version components.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::backend::ForceShaderModelToken

*Struct*

Used to force wgpu to expose certain features on passthrough shaders even when
those features aren't present on runtime-compiled shaders

**Methods:**

- `fn with_shader_model(sm: DxcShaderModel) -> Self` - Creates an unsafe token, opting you in to seeing features that you may not necessarily use
- `fn get(self: &Self) -> Option<DxcShaderModel>` - Returns the shader model version, if any, in this token.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## wgpu_types::backend::GlBackendOptions

*Struct*

Configuration for the OpenGL/OpenGLES backend.

Part of [`BackendOptions`].

**Fields:**
- `gles_minor_version: Gles3MinorVersion` - Which OpenGL ES 3 minor version to request, if using OpenGL ES.
- `fence_behavior: GlFenceBehavior` - Behavior of OpenGL fences. Affects how `on_completed_work_done` and `device.poll` behave.
- `debug_fns: GlDebugFns` - Controls whether debug functions (`glPushDebugGroup`, `glPopDebugGroup`,

**Methods:**

- `fn from_env_or_default() -> Self` - Choose OpenGL backend options by calling `from_env` on every field.
- `fn with_env(self: Self) -> Self` - Takes the given options, modifies them based on the environment variables, and returns the result.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::backend::GlDebugFns

*Enum*

Controls whether OpenGL debug functions are enabled.

Debug functions include `glPushDebugGroup`, `glPopDebugGroup`, `glObjectLabel`, etc.
These are useful for debugging but can cause crashes on some buggy drivers.

**Variants:**
- `Auto` - Automatically decide whether to enable debug functions.
- `ForceEnabled` - Force enable debug functions if supported by the driver.
- `Disabled` - Disable debug functions entirely.

**Methods:**

- `fn from_env() -> Option<Self>` - Choose debug functions setting from the environment variable `WGPU_GL_DEBUG_FNS`.
- `fn with_env(self: Self) -> Self` - Takes the given setting, modifies it based on the `WGPU_GL_DEBUG_FNS` environment variable, and returns the result.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## wgpu_types::backend::GlFenceBehavior

*Enum*

Dictate the behavior of fences in OpenGL.

**Variants:**
- `Normal` - Fences in OpenGL behave normally. If you don't know what to pick, this is what you want.
- `AutoFinish` - Fences in OpenGL are short-circuited to always return `true` immediately.

**Methods:**

- `fn is_auto_finish(self: &Self) -> bool` - Returns true if the fence behavior is `AutoFinish`.
- `fn is_normal(self: &Self) -> bool` - Returns true if the fence behavior is `Normal`.
- `fn from_env() -> Option<Self>` - Choose which minor OpenGL ES version to use from the environment variable `WGPU_GL_FENCE_BEHAVIOR`.
- `fn with_env(self: Self) -> Self` - Takes the given compiler, modifies it based on the `WGPU_GL_FENCE_BEHAVIOR` environment variable, and returns the result.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## wgpu_types::backend::Gles3MinorVersion

*Enum*

Selects which OpenGL ES 3 minor version to request.

When using ANGLE as an OpenGL ES/EGL implementation, explicitly requesting `Version1` can provide a non-conformant ES 3.1 on APIs like D3D11.

**Variants:**
- `Automatic` - No explicit minor version is requested, the driver automatically picks the highest available.
- `Version0` - Request an ES 3.0 context.
- `Version1` - Request an ES 3.1 context.
- `Version2` - Request an ES 3.2 context.

**Methods:**

- `fn from_env() -> Option<Self>` - Choose which minor OpenGL ES version to use from the environment variable `WGPU_GLES_MINOR_VERSION`.
- `fn with_env(self: Self) -> Self` - Takes the given compiler, modifies it based on the `WGPU_GLES_MINOR_VERSION` environment variable, and returns the result.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::backend::NoopBackendOptions

*Struct*

Configuration for the noop backend.

Part of [`BackendOptions`].

**Fields:**
- `enable: bool` - Whether to allow the noop backend to be used.
- `limits: Option<crate::Limits>` - Specify the reported limits values. If `None`, reports maximally permissive limits.
- `features: Option<crate::Features>` - Specify the reported feature support. If `None`, reports support for all features.
- `device_type: Option<crate::DeviceType>` - Specify the reported device type. If `None`, uses [`crate::DeviceType::Other`].
- `subgroup_min_size: Option<u32>` - Specify the reported minimum subgroup size.
- `subgroup_max_size: Option<u32>` - Specify the reported maximum subgroup size.

**Methods:**

- `fn enabled() -> Self` - Enable the noop backend.
- `fn from_env_or_default() -> Self` - Choose whether the noop backend is enabled from the environment.
- `fn with_env(self: Self) -> Self` - Takes the given options, modifies them based on the environment variables, and returns the

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



