**bevy_render > view > window**

# Module: view::window

## Contents

**Modules**

- [`screenshot`](#screenshot)

**Structs**

- [`ExtractedWindow`](#extractedwindow)
- [`SurfaceData`](#surfacedata)
- [`WindowRenderPlugin`](#windowrenderplugin)

**Functions**

- [`create_surfaces`](#create_surfaces) - Creates window surfaces.
- [`need_surface_configuration`](#need_surface_configuration)
- [`prepare_windows`](#prepare_windows) - (re)configures window surfaces, and obtains a swapchain texture for rendering.

---

## bevy_render::view::window::ExtractedWindow

*Struct*

**Fields:**
- `physical_width: u32`
- `physical_height: u32`
- `present_mode: bevy_window::PresentMode`
- `desired_maximum_frame_latency: Option<core::num::NonZero<u32>>`
- `swap_chain_texture_view: Option<crate::TextureView>` - Note: this will not always be the swap chain texture view. When taking a screenshot,
- `swap_chain_texture: Option<crate::SurfaceTexture>`
- `swap_chain_texture_format: Option<wgpu::TextureFormat>`
- `swap_chain_texture_view_format: Option<wgpu::TextureFormat>` - This is an srgb view of [`ExtractedWindow::swap_chain_texture_format`]
- `size_changed: bool`
- `present_mode_changed: bool`
- `alpha_mode: bevy_window::CompositeAlphaMode`
- `needs_initial_present: bool` - Whether this window needs an initial buffer commit.

**Methods:**

- `fn present(self: & mut Self, queue: &RenderQueue)`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::view::window::SurfaceData

*Struct*

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::view::window::WindowRenderPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_render::view::window::create_surfaces

*Function*

Creates window surfaces.

```rust
fn create_surfaces(commands: Commands, windows: Query<(Entity, & mut ExtractedWindow, &bevy_window::RawHandleWrapper, Option<& mut SurfaceData>)>, render_instance: Res<crate::RenderInstance>, render_adapter: Res<crate::RenderAdapter>, render_device: Res<crate::RenderDevice>)
```



## bevy_render::view::window::need_surface_configuration

*Function*

```rust
fn need_surface_configuration(windows: Query<(&ExtractedWindow, Has<SurfaceData>)>) -> bool
```



## bevy_render::view::window::prepare_windows

*Function*

(re)configures window surfaces, and obtains a swapchain texture for rendering.

NOTE: `get_current_texture` in `prepare_windows` can take a long time if the GPU workload is
the performance bottleneck. This can be seen in profiles as multiple prepare-set systems all
taking an unusually long time to complete, and all finishing at about the same time as the
`prepare_windows` system. Improvements in bevy are planned to avoid this happening when it
should not but it will still happen as it is easy for a user to create a large GPU workload
relative to the GPU performance and/or CPU workload.
This can be caused by many reasons, but several of them are:
- GPU workload is more than your current GPU can manage
- Error / performance bug in your custom shaders
- wgpu was unable to detect a proper GPU hardware-accelerated device given the chosen
  [`Backends`](crate::settings::Backends), [`WgpuLimits`](crate::settings::WgpuLimits),
  and/or [`WgpuFeatures`](crate::settings::WgpuFeatures). For example, on Windows currently
  `DirectX 11` is not supported by wgpu 0.12 and so if your GPU/drivers do not support Vulkan,
  it may be that a software renderer called "Microsoft Basic Render Driver" using `DirectX 12`
  will be chosen and performance will be very poor. This is visible in a log message that is
  output during renderer initialization.
  Another alternative is to try to use [`ANGLE`](https://github.com/gfx-rs/wgpu#angle) and
  [`Backends::GL`](crate::settings::Backends::GL) with the `gles` feature enabled if your
  GPU/drivers support `OpenGL 4.3` / `OpenGL ES 3.0` or later.

```rust
fn prepare_windows(windows: Query<(crate::sync_world::MainEntity, & mut ExtractedWindow, Option<&SurfaceData>)>, render_device: Res<crate::RenderDevice>, sorted_cameras: Res<crate::camera::SortedCameras>)
```



## Module: screenshot



