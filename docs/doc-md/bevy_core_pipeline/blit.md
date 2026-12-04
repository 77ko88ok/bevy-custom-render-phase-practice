**bevy_core_pipeline > blit**

# Module: blit

## Contents

**Structs**

- [`BlitPipeline`](#blitpipeline)
- [`BlitPipelineKey`](#blitpipelinekey)
- [`BlitPlugin`](#blitplugin) - Adds support for specialized "blit pipelines", which can be used to write one texture to another.

**Functions**

- [`init_blit_pipeline`](#init_blit_pipeline)

---

## bevy_core_pipeline::blit::BlitPipeline

*Struct*

**Fields:**
- `layout: BindGroupLayoutDescriptor`
- `sampler: Sampler`
- `fullscreen_shader: crate::FullscreenShader`
- `fragment_shader: bevy_asset::Handle<bevy_shader::Shader>`

**Methods:**

- `fn create_bind_group(self: &Self, render_device: &RenderDevice, src_texture: &TextureView, pipeline_cache: &PipelineCache) -> BindGroup`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`



## bevy_core_pipeline::blit::BlitPipelineKey

*Struct*

**Fields:**
- `target_format: TextureFormat`
- `blend_state: Option<BlendState>`
- `samples: u32`
- `source_space: Option<bevy_camera::CompositingSpace>` - Color space of the source texture. When `Some(Srgb)` or `Some(Oklab)`, the blit converts

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_core_pipeline::blit::BlitPlugin

*Struct*

Adds support for specialized "blit pipelines", which can be used to write one texture to another.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_core_pipeline::blit::init_blit_pipeline

*Function*

```rust
fn init_blit_pipeline(commands: Commands, render_device: Res<bevy_render::renderer::RenderDevice>, fullscreen_shader: Res<crate::FullscreenShader>, asset_server: Res<bevy_asset::AssetServer>)
```



