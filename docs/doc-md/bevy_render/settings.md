**bevy_render > settings**

# Module: settings

## Contents

**Structs**

- [`RenderResources`](#renderresources)
- [`WgpuSettings`](#wgpusettings) - Provides configuration for renderer initialization. Use [`RenderDevice::features`](RenderDevice::features),

**Enums**

- [`RenderCreation`](#rendercreation) - An enum describing how the renderer will initialize resources. This is used when creating the [`RenderPlugin`](crate::RenderPlugin).
- [`WgpuSettingsPriority`](#wgpusettingspriority) - Configures the priority used when automatically configuring the features/limits of `wgpu`.

**Functions**

- [`settings_priority_from_env`](#settings_priority_from_env) - Get a features/limits priority from the environment variable `WGPU_SETTINGS_PRIO`

---

## bevy_render::settings::RenderCreation

*Enum*

An enum describing how the renderer will initialize resources. This is used when creating the [`RenderPlugin`](crate::RenderPlugin).

**Variants:**
- `Manual(Box<RenderResources>)` - Allows renderer resource initialization to happen outside of the rendering plugin.
- `Automatic(Box<WgpuSettings>)` - Lets the rendering plugin create resources itself.

**Methods:**

- `fn manual(device: RenderDevice, queue: RenderQueue, adapter_info: RenderAdapterInfo, adapter: RenderAdapter, instance: RenderInstance) -> Self` - Function to create a [`RenderCreation::Manual`] variant.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(value: RenderResources) -> Self`
- **From**
  - `fn from(value: WgpuSettings) -> Self`



## bevy_render::settings::RenderResources

*Struct*

**Tuple Struct**: `(crate::RenderDevice, crate::RenderQueue, crate::RenderAdapterInfo, crate::RenderAdapter, crate::RenderInstance)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::settings::WgpuSettings

*Struct*

Provides configuration for renderer initialization. Use [`RenderDevice::features`](RenderDevice::features),
[`RenderDevice::limits`](RenderDevice::limits), and the [`RenderAdapterInfo`]
resource to get runtime information about the actual adapter, backend, features, and limits.
NOTE: [`Backends::DX12`](Backends::DX12), [`Backends::METAL`](Backends::METAL), and
[`Backends::VULKAN`](Backends::VULKAN) are enabled by default for non-web and the best choice
is automatically selected. Web using the `webgl` feature uses [`Backends::GL`](Backends::GL).
NOTE: If you want to use [`Backends::GL`](Backends::GL) in a native app on `Windows` and/or `macOS`, you must
use [`ANGLE`](https://github.com/gfx-rs/wgpu#angle) and enable the `gles` feature. This is
because wgpu requires EGL to create a GL context without a window and only ANGLE supports that.

**Fields:**
- `device_label: Option<alloc::borrow::Cow<'static, str>>`
- `backends: Option<Backends>`
- `power_preference: PowerPreference`
- `priority: WgpuSettingsPriority`
- `features: WgpuFeatures` - The features to ensure are enabled regardless of what the adapter/backend supports.
- `disabled_features: Option<WgpuFeatures>` - The features to ensure are disabled regardless of what the adapter/backend supports
- `limits: WgpuLimits` - The imposed limits.
- `constrained_limits: Option<WgpuLimits>` - The constraints on limits allowed regardless of what the adapter/backend supports
- `dx12_shader_compiler: Dx12Compiler` - The shader compiler to use for the DX12 backend.
- `gles3_minor_version: Gles3MinorVersion` - Allows you to choose which minor version of GLES3 to use (3.0, 3.1, 3.2, or automatic)
- `instance_flags: InstanceFlags` - These are for controlling WGPU's debug information to eg. enable validation and shader debug info in release builds.
- `memory_hints: MemoryHints` - This hints to the WGPU device about the preferred memory allocation strategy.
- `instance_memory_budget_thresholds: wgpu::MemoryBudgetThresholds` - The thresholds for device memory budget.
- `force_fallback_adapter: bool` - If true, will force wgpu to use a software renderer, if available.
- `adapter_name: Option<String>` - The name of the adapter to use.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_render::settings::WgpuSettingsPriority

*Enum*

Configures the priority used when automatically configuring the features/limits of `wgpu`.

**Variants:**
- `WebGPU` - WebGPU default features and limits
- `Functionality` - The maximum supported features and limits of the adapter and backend
- `WebGL2` - WebGPU default limits plus additional constraints in order to be compatible with WebGL2

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::settings::settings_priority_from_env

*Function*

Get a features/limits priority from the environment variable `WGPU_SETTINGS_PRIO`

```rust
fn settings_priority_from_env() -> Option<WgpuSettingsPriority>
```



