**bevy_ui_render > pipeline**

# Module: pipeline

## Contents

**Structs**

- [`UiPipeline`](#uipipeline)
- [`UiPipelineKey`](#uipipelinekey)

**Functions**

- [`init_ui_pipeline`](#init_ui_pipeline)

---

## bevy_ui_render::pipeline::UiPipeline

*Struct*

**Fields:**
- `view_layout: BindGroupLayoutDescriptor`
- `image_layout: BindGroupLayoutDescriptor`
- `shader: bevy_asset::Handle<bevy_shader::Shader>`

**Traits:** Resource

**Trait Implementations:**

- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ui_render::pipeline::UiPipelineKey

*Struct*

**Fields:**
- `target_format: TextureFormat`
- `anti_alias: bool`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ui_render::pipeline::init_ui_pipeline

*Function*

```rust
fn init_ui_pipeline(commands: Commands, asset_server: Res<bevy_asset::AssetServer>)
```



