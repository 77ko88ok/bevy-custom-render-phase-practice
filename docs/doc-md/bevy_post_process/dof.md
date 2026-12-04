**bevy_post_process > dof**

# Module: dof

## Contents

**Structs**

- [`AuxiliaryDepthOfFieldTexture`](#auxiliarydepthoffieldtexture) - The extra texture used as the second render target for the hexagonal bokeh
- [`DepthOfField`](#depthoffield) - A component that enables a [depth of field] postprocessing effect when attached to a [`Camera3d`],
- [`DepthOfFieldGlobalBindGroup`](#depthoffieldglobalbindgroup) - The bind group shared among all invocations of the depth of field shader,
- [`DepthOfFieldGlobalBindGroupLayout`](#depthoffieldglobalbindgrouplayout) - The layout for the bind group shared among all invocations of the depth of
- [`DepthOfFieldPipeline`](#depthoffieldpipeline) - Information needed to specialize the pipeline corresponding to a pass of the
- [`DepthOfFieldPipelineKey`](#depthoffieldpipelinekey) - A key that uniquely identifies depth of field pipelines.
- [`DepthOfFieldPlugin`](#depthoffieldplugin) - A plugin that adds support for the depth of field effect to Bevy.
- [`DepthOfFieldUniform`](#depthoffielduniform) - Data about the depth of field effect that's uploaded to the GPU.
- [`ViewDepthOfFieldBindGroupLayouts`](#viewdepthoffieldbindgrouplayouts) - Bind group layouts for depth of field specific to a single view.

**Enums**

- [`DepthOfFieldMode`](#depthoffieldmode) - Controls the appearance of the effect.
- [`DepthOfFieldPipelines`](#depthoffieldpipelines)

**Functions**

- [`calculate_focal_length`](#calculate_focal_length) - Given the sensor height and the FOV, returns the focal length.
- [`configure_depth_of_field_view_targets`](#configure_depth_of_field_view_targets) - Configures depth textures so that the depth of field shader can read from
- [`init_dof_global_bind_group_layout`](#init_dof_global_bind_group_layout)
- [`prepare_auxiliary_depth_of_field_textures`](#prepare_auxiliary_depth_of_field_textures) - Creates the second render target texture that the first pass of the bokeh
- [`prepare_depth_of_field_global_bind_group`](#prepare_depth_of_field_global_bind_group) - Creates depth of field bind group 1, which is shared among all instances of
- [`prepare_depth_of_field_pipelines`](#prepare_depth_of_field_pipelines) - Specializes the depth of field pipelines specific to a view.
- [`prepare_depth_of_field_view_bind_group_layouts`](#prepare_depth_of_field_view_bind_group_layouts) - Creates the bind group layouts for the depth of field effect that are

---

## bevy_post_process::dof::AuxiliaryDepthOfFieldTexture

*Struct*

The extra texture used as the second render target for the hexagonal bokeh
blur.

This is the same size and format as the main view target texture. It'll only
be present if bokeh is being used.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_post_process::dof::DepthOfField

*Struct*

A component that enables a [depth of field] postprocessing effect when attached to a [`Camera3d`],
simulating the focus of a camera lens.

[depth of field]: https://en.wikipedia.org/wiki/Depth_of_field

**Fields:**
- `mode: DepthOfFieldMode` - The appearance of the effect.
- `focal_distance: f32` - The distance in meters to the location in focus.
- `sensor_height: f32` - The height of the [image sensor format] in meters.
- `aperture_f_stops: f32` - Along with the focal length, controls how much objects not in focus are
- `max_circle_of_confusion_diameter: f32` - The maximum diameter, in pixels, that we allow a circle of confusion to be.
- `max_depth: f32` - Objects are never considered to be farther away than this distance as

**Methods:**

- `fn from_physical_camera(camera: &PhysicalCameraParameters) -> DepthOfField` - Initializes [`DepthOfField`] from a set of

**Traits:** SyncComponent, Copy

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Default**
  - `fn default() -> Self`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`



## bevy_post_process::dof::DepthOfFieldGlobalBindGroup

*Struct*

The bind group shared among all invocations of the depth of field shader,
regardless of view.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_post_process::dof::DepthOfFieldGlobalBindGroupLayout

*Struct*

The layout for the bind group shared among all invocations of the depth of
field shader.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_post_process::dof::DepthOfFieldMode

*Enum*

Controls the appearance of the effect.

**Variants:**
- `Bokeh` - A more accurate simulation, in which circles of confusion generate
- `Gaussian` - A faster simulation, in which out-of-focus areas are simply blurred.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`



## bevy_post_process::dof::DepthOfFieldPipeline

*Struct*

Information needed to specialize the pipeline corresponding to a pass of the
depth of field shader.

**Trait Implementations:**

- **SpecializedRenderPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key) -> RenderPipelineDescriptor`



## bevy_post_process::dof::DepthOfFieldPipelineKey

*Struct*

A key that uniquely identifies depth of field pipelines.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_post_process::dof::DepthOfFieldPipelines

*Enum*

**Variants:**
- `Gaussian{ horizontal: bevy_render::CachedRenderPipelineId, vertical: bevy_render::CachedRenderPipelineId }`
- `Bokeh{ pass_0: bevy_render::CachedRenderPipelineId, pass_1: bevy_render::CachedRenderPipelineId }`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_post_process::dof::DepthOfFieldPlugin

*Struct*

A plugin that adds support for the depth of field effect to Bevy.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_post_process::dof::DepthOfFieldUniform

*Struct*

Data about the depth of field effect that's uploaded to the GPU.

**Traits:** ShaderSize, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`



## bevy_post_process::dof::ViewDepthOfFieldBindGroupLayouts

*Struct*

Bind group layouts for depth of field specific to a single view.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_post_process::dof::calculate_focal_length

*Function*

Given the sensor height and the FOV, returns the focal length.

See <https://photo.stackexchange.com/a/97218>.

```rust
fn calculate_focal_length(sensor_height: f32, fov: f32) -> f32
```



## bevy_post_process::dof::configure_depth_of_field_view_targets

*Function*

Configures depth textures so that the depth of field shader can read from
them.

By default, the depth buffers that Bevy creates aren't able to be bound as
textures. The depth of field shader, however, needs to read from them. So we
need to set the appropriate flag to tell Bevy to make samplable depth
buffers.

```rust
fn configure_depth_of_field_view_targets(view_targets: bevy_ecs::Query<& mut bevy_camera::Camera3d, bevy_ecs::query::With<DepthOfField>>)
```



## bevy_post_process::dof::init_dof_global_bind_group_layout

*Function*

```rust
fn init_dof_global_bind_group_layout(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::RenderDevice>)
```



## bevy_post_process::dof::prepare_auxiliary_depth_of_field_textures

*Function*

Creates the second render target texture that the first pass of the bokeh
effect needs.

```rust
fn prepare_auxiliary_depth_of_field_textures(commands: bevy_ecs::Commands, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, texture_cache: bevy_ecs::ResMut<bevy_render::TextureCache>, view_targets: bevy_ecs::Query<(bevy_ecs::entity::Entity, &bevy_render::ViewTarget, &DepthOfField)>)
```



## bevy_post_process::dof::prepare_depth_of_field_global_bind_group

*Function*

Creates depth of field bind group 1, which is shared among all instances of
the depth of field shader.

```rust
fn prepare_depth_of_field_global_bind_group(global_bind_group_layout: bevy_ecs::Res<DepthOfFieldGlobalBindGroupLayout>, dof_bind_group: bevy_ecs::ResMut<DepthOfFieldGlobalBindGroup>, depth_of_field_uniforms: bevy_ecs::Res<bevy_render::ComponentUniforms<DepthOfFieldUniform>>, render_device: bevy_ecs::Res<bevy_render::RenderDevice>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>)
```



## bevy_post_process::dof::prepare_depth_of_field_pipelines

*Function*

Specializes the depth of field pipelines specific to a view.

```rust
fn prepare_depth_of_field_pipelines(commands: bevy_ecs::Commands, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, pipelines: bevy_ecs::ResMut<bevy_render::SpecializedRenderPipelines<DepthOfFieldPipeline>>, global_bind_group_layout: bevy_ecs::Res<DepthOfFieldGlobalBindGroupLayout>, view_targets: bevy_ecs::Query<(bevy_ecs::entity::Entity, &bevy_render::ExtractedView, &DepthOfField, &ViewDepthOfFieldBindGroupLayouts, &bevy_render::Msaa), bevy_ecs::query::With<bevy_render::camera::ExtractedCamera>>, fullscreen_shader: bevy_ecs::Res<bevy_core_pipeline::FullscreenShader>, asset_server: bevy_ecs::Res<bevy_asset::AssetServer>)
```



## bevy_post_process::dof::prepare_depth_of_field_view_bind_group_layouts

*Function*

Creates the bind group layouts for the depth of field effect that are
specific to each view.

```rust
fn prepare_depth_of_field_view_bind_group_layouts(commands: bevy_ecs::Commands, view_targets: bevy_ecs::Query<(bevy_ecs::entity::Entity, &DepthOfField, &bevy_render::Msaa)>)
```



