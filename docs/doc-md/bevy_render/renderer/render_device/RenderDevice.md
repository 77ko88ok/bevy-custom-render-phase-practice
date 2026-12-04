**bevy_render > renderer > render_device > RenderDevice**

# Module: renderer::render_device::RenderDevice

## Contents

**Functions**

- [`create_bind_group`](#create_bind_group) - Creates a new [`BindGroup`](wgpu::BindGroup).
- [`create_bind_group_layout`](#create_bind_group_layout) - Creates a [`BindGroupLayout`](wgpu::BindGroupLayout).
- [`create_compute_pipeline`](#create_compute_pipeline) - Creates a [`ComputePipeline`].
- [`create_render_pipeline`](#create_render_pipeline) - Creates a [`RenderPipeline`].
- [`create_sampler`](#create_sampler) - Creates a new [`Sampler`].
- [`create_texture`](#create_texture) - Creates a new [`Texture`].
- [`features`](#features) - List all [`Features`](wgpu::Features) that may be used with this device.
- [`limits`](#limits) - List all [`Limits`](wgpu::Limits) that were requested of this device.

---

## bevy_render::renderer::render_device::RenderDevice::create_bind_group

*Function*

Creates a new [`BindGroup`](wgpu::BindGroup).

```rust
fn create_bind_group<'a, impl Into<wgpu::Label<'a>>>(self: &Self, label: impl Trait, layout: &'a BindGroupLayout, entries: &'a [BindGroupEntry<'a>]) -> BindGroup
```



## bevy_render::renderer::render_device::RenderDevice::create_bind_group_layout

*Function*

Creates a [`BindGroupLayout`](wgpu::BindGroupLayout).

```rust
fn create_bind_group_layout<'a, impl Into<wgpu::Label<'a>>>(self: &Self, label: impl Trait, entries: &'a [BindGroupLayoutEntry]) -> BindGroupLayout
```



## bevy_render::renderer::render_device::RenderDevice::create_compute_pipeline

*Function*

Creates a [`ComputePipeline`].

```rust
fn create_compute_pipeline(self: &Self, desc: &wgpu::ComputePipelineDescriptor) -> ComputePipeline
```



## bevy_render::renderer::render_device::RenderDevice::create_render_pipeline

*Function*

Creates a [`RenderPipeline`].

```rust
fn create_render_pipeline(self: &Self, desc: &RawRenderPipelineDescriptor) -> RenderPipeline
```



## bevy_render::renderer::render_device::RenderDevice::create_sampler

*Function*

Creates a new [`Sampler`].

`desc` specifies the behavior of the sampler.

```rust
fn create_sampler(self: &Self, desc: &wgpu::SamplerDescriptor) -> Sampler
```



## bevy_render::renderer::render_device::RenderDevice::create_texture

*Function*

Creates a new [`Texture`].

`desc` specifies the general format of the texture.

```rust
fn create_texture(self: &Self, desc: &wgpu::TextureDescriptor) -> Texture
```



## bevy_render::renderer::render_device::RenderDevice::features

*Function*

List all [`Features`](wgpu::Features) that may be used with this device.

Functions may panic if you use unsupported features.

```rust
fn features(self: &Self) -> wgpu::Features
```



## bevy_render::renderer::render_device::RenderDevice::limits

*Function*

List all [`Limits`](wgpu::Limits) that were requested of this device.

If any of these limits are exceeded, functions may panic.

```rust
fn limits(self: &Self) -> wgpu::Limits
```



