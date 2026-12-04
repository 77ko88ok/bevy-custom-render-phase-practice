**bevy_pbr > ssr**

# Module: ssr

## Contents

**Structs**

- [`ScreenSpaceReflections`](#screenspacereflections) - Add this component to a camera to enable *screen-space reflections* (SSR).
- [`ScreenSpaceReflectionsBuffer`](#screenspacereflectionsbuffer) - A GPU buffer that stores the screen space reflection settings for each view.
- [`ScreenSpaceReflectionsPipeline`](#screenspacereflectionspipeline) - Information relating to the render pipeline for the screen space reflections
- [`ScreenSpaceReflectionsPipelineId`](#screenspacereflectionspipelineid) - Identifies which screen space reflections render pipeline a view needs.
- [`ScreenSpaceReflectionsPipelineKey`](#screenspacereflectionspipelinekey) - Identifies a specific configuration of the SSR pipeline shader.
- [`ScreenSpaceReflectionsPlugin`](#screenspacereflectionsplugin) - Enables screen-space reflections for a camera.
- [`ScreenSpaceReflectionsUniform`](#screenspacereflectionsuniform) - A version of [`ScreenSpaceReflections`] for upload to the GPU.
- [`ViewScreenSpaceReflectionsUniformOffset`](#viewscreenspacereflectionsuniformoffset) - A component that stores the offset within the

**Functions**

- [`init_screen_space_reflections_pipeline`](#init_screen_space_reflections_pipeline)
- [`prepare_ssr_pipelines`](#prepare_ssr_pipelines) - Sets up screen space reflection pipelines for each applicable view.
- [`prepare_ssr_settings`](#prepare_ssr_settings) - Gathers up screen space reflection settings for each applicable view and
- [`screen_space_reflections`](#screen_space_reflections)

---

## bevy_pbr::ssr::ScreenSpaceReflections

*Struct*

Add this component to a camera to enable *screen-space reflections* (SSR).

Screen-space reflections currently require deferred rendering in order to
appear. Therefore, they also need the [`DepthPrepass`] and [`DeferredPrepass`]
components, which are inserted automatically,
but deferred rendering itself is not automatically enabled.

Enable the `bluenoise_texture` feature to improve the quality of noise on rough reflections.

As with all screen-space techniques, SSR can only reflect objects on screen.
When objects leave the camera, they will disappear from reflections.
An alternative that doesn't suffer from this problem is the combination of
a [`LightProbe`](bevy_light::LightProbe) and [`EnvironmentMapLight`](bevy_light::EnvironmentMapLight).
The advantage of SSR is that it can reflect all objects, not just static ones.

SSR is an approximation technique and produces artifacts in some situations.
Hand-tuning the settings in this component will likely be useful.

Screen-space reflections are presently unsupported on WebGL 2 because of a
bug whereby Naga doesn't generate correct GLSL when sampling depth buffers,
which is required for screen-space raymarching.

**Fields:**
- `min_perceptual_roughness: core::ops::Range<f32>` - The perceptual roughness range over which SSR begins to fade in.
- `max_perceptual_roughness: core::ops::Range<f32>` - The perceptual roughness range over which SSR begins to fade out.
- `thickness: f32` - When marching the depth buffer, we only have 2.5D information and don't
- `linear_steps: u32` - The number of steps to be taken at regular intervals to find an initial
- `linear_march_exponent: f32` - Exponent to be applied in the linear part of the march.
- `edge_fadeout: core::ops::Range<f32>` - The range over which SSR begins to fade out at the edges of the screen,
- `bisection_steps: u32` - Number of steps in a bisection (binary search) to perform once the
- `use_secant: bool` - Approximate the root position using the secant method—by solving for

**Traits:** SyncComponent

**Trait Implementations:**

- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **ExtractComponent**
  - `fn extract_component(settings: QueryItem<<Self as >::QueryData>) -> Option<<Self as >::Out>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_pbr::ssr::ScreenSpaceReflectionsBuffer

*Struct*

A GPU buffer that stores the screen space reflection settings for each view.

**Tuple Struct**: `(bevy_render::DynamicUniformBuffer<ScreenSpaceReflectionsUniform>)`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::ssr::ScreenSpaceReflectionsPipeline

*Struct*

Information relating to the render pipeline for the screen space reflections
shader.

**Traits:** Resource

**Trait Implementations:**

- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::ssr::ScreenSpaceReflectionsPipelineId

*Struct*

Identifies which screen space reflections render pipeline a view needs.

**Tuple Struct**: `(bevy_render::CachedRenderPipelineId)`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_pbr::ssr::ScreenSpaceReflectionsPipelineKey

*Struct*

Identifies a specific configuration of the SSR pipeline shader.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::ssr::ScreenSpaceReflectionsPlugin

*Struct*

Enables screen-space reflections for a camera.

Screen-space reflections are currently only supported with deferred rendering.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_pbr::ssr::ScreenSpaceReflectionsUniform

*Struct*

A version of [`ScreenSpaceReflections`] for upload to the GPU.

For more information on these fields, see the corresponding documentation in
[`ScreenSpaceReflections`].

**Traits:** Copy, ShaderSize

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **From**
  - `fn from(settings: ScreenSpaceReflections) -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`



## bevy_pbr::ssr::ViewScreenSpaceReflectionsUniformOffset

*Struct*

A component that stores the offset within the
[`ScreenSpaceReflectionsBuffer`] for each view.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_pbr::ssr::init_screen_space_reflections_pipeline

*Function*

```rust
fn init_screen_space_reflections_pipeline(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, render_adapter: bevy_ecs::Res<bevy_render::RenderAdapter>, mesh_view_layouts: bevy_ecs::Res<crate::MeshPipelineViewLayouts>, fullscreen_shader: bevy_ecs::Res<bevy_core_pipeline::FullscreenShader>, asset_server: bevy_ecs::Res<bevy_asset::AssetServer>)
```



## bevy_pbr::ssr::prepare_ssr_pipelines

*Function*

Sets up screen space reflection pipelines for each applicable view.

```rust
fn prepare_ssr_pipelines(commands: bevy_ecs::Commands, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, view_key_cache: bevy_ecs::Res<crate::ViewKeyCache>, pipelines: bevy_ecs::ResMut<bevy_render::SpecializedRenderPipelines<ScreenSpaceReflectionsPipeline>>, ssr_pipeline: bevy_ecs::Res<ScreenSpaceReflectionsPipeline>, views: bevy_ecs::Query<(bevy_ecs::entity::Entity, &bevy_render::ExtractedView), (bevy_ecs::With<ScreenSpaceReflectionsUniform>, bevy_ecs::With<bevy_core_pipeline::DepthPrepass>, bevy_ecs::With<bevy_core_pipeline::DeferredPrepass>)>)
```



## bevy_pbr::ssr::prepare_ssr_settings

*Function*

Gathers up screen space reflection settings for each applicable view and
writes them into a GPU buffer.

```rust
fn prepare_ssr_settings(commands: bevy_ecs::Commands, views: bevy_ecs::Query<(bevy_ecs::entity::Entity, &ScreenSpaceReflectionsUniform), bevy_ecs::With<bevy_render::ExtractedView>>, ssr_settings_buffer: bevy_ecs::ResMut<ScreenSpaceReflectionsBuffer>, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, render_queue: bevy_ecs::Res<bevy_render::RenderQueue>)
```



## bevy_pbr::ssr::screen_space_reflections

*Function*

```rust
fn screen_space_reflections(view: bevy_render::ViewQuery<(&bevy_render::ViewTarget, &crate::MeshViewBindGroup, &ScreenSpaceReflectionsPipelineId)>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, ssr_pipeline: bevy_ecs::Res<ScreenSpaceReflectionsPipeline>, bluenoise: bevy_ecs::Res<crate::Bluenoise>, render_images: bevy_ecs::Res<bevy_render::render_asset::RenderAssets<bevy_render::texture::GpuImage>>, ctx: bevy_render::RenderContext)
```



