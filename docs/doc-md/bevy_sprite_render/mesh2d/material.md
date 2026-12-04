**bevy_sprite_render > mesh2d > material**

# Module: mesh2d::material

## Contents

**Structs**

- [`EntitiesNeedingSpecialization`](#entitiesneedingspecialization) - Temporarily stores entities that were determined to either need their
- [`Material2dBindGroupId`](#material2dbindgroupid) - The bind group ID that a single 2D material has been assigned to.
- [`Material2dFragmentShader`](#material2dfragmentshader) - Identifies the fragment shader for a 2D material.
- [`Material2dKey`](#material2dkey)
- [`Material2dPipeline`](#material2dpipeline) - Render pipeline data for a given [`Material2d`]
- [`Material2dPipelineSpecializer`](#material2dpipelinespecializer) - A type that implements [`SpecializedMeshPipeline`], allowing pipelines to be
- [`Material2dPlugin`](#material2dplugin) - Adds the necessary ECS resources and render logic to enable rendering entities using the given [`Material2d`]
- [`Material2dShaders`](#material2dshaders) - A resource that caches resolved shader handles for a specific material type.
- [`Material2dVertexShader`](#material2dvertexshader) - Identifies the vertex shader for a 2D material.
- [`Materials2dPlugin`](#materials2dplugin) - A [`Plugin`] that supplies generic infrastructure for 2D materials.
- [`MeshMaterial2d`](#meshmaterial2d) - A [material](Material2d) used for rendering a [`Mesh2d`].
- [`MeshMaterial2dTemplate`](#meshmaterial2dtemplate)
- [`Pass2dAlphaMaskDrawFunction`](#pass2dalphamaskdrawfunction) - The draw function that draws binned alpha masked 2D meshes.
- [`Pass2dOpaqueDrawFunction`](#pass2dopaquedrawfunction) - The draw function that draws binned opaque 2D meshes.
- [`Pass2dTransparentDrawFunction`](#pass2dtransparentdrawfunction) - The draw function that draws sorted 2D meshes with alpha-blended
- [`PendingMeshMaterial2dQueues`](#pendingmeshmaterial2dqueues) - Holds all entities with 2D mesh materials that couldn't be specialized
- [`PreparedMaterial2d`](#preparedmaterial2d) - Data prepared for a [`Material2d`] instance.
- [`RenderMaterial2dInstances`](#rendermaterial2dinstances) - A resource, part of the render world, that maps each renderable main-world
- [`SetMaterial2dBindGroup`](#setmaterial2dbindgroup)
- [`Specialization2dWorkItem`](#specialization2dworkitem) - An internal type that [`specialize_material2d_meshes`] uses to store
- [`SpecializeMaterial2dMeshesSystemParam`](#specializematerial2dmeshessystemparam) - The system parameter that [`specialize_material2d_meshes`] uses.
- [`SpecializedMaterial2dPipelineCache`](#specializedmaterial2dpipelinecache) - Stores the [`SpecializedMaterial2dViewPipelineCache`] for each view.
- [`SpecializedMaterial2dViewPipelineCache`](#specializedmaterial2dviewpipelinecache) - Stores the cached render pipeline ID for each entity in a single view, as

**Enums**

- [`AlphaMode2d`](#alphamode2d) - Sets how a 2d material's base color alpha channel is used for transparency.

**Functions**

- [`alpha_mode_pipeline_key_2d`](#alpha_mode_pipeline_key_2d) - Returns the 2D pipeline key for the given transparent alpha mode.
- [`base_specialize`](#base_specialize) - Creates a [`Material2dPipelineSpecializer`] and uses it to specialize a
- [`check_entities_needing_specialization`](#check_entities_needing_specialization) - Finds 2D entities that have changed in such a way as to potentially require
- [`extract_entities_needs_specialization`](#extract_entities_needs_specialization)
- [`extract_entities_that_need_specializations_removed`](#extract_entities_that_need_specializations_removed) - A system that adds entities that were judged to need their specializations
- [`extract_mesh_materials_2d`](#extract_mesh_materials_2d)
- [`init_material_2d_pipeline`](#init_material_2d_pipeline)
- [`mark_2d_meshes_as_changed_if_their_materials_changed`](#mark_2d_meshes_as_changed_if_their_materials_changed) - A system that ensures that [`super::mesh::extract_2d_meshes`] re-extracts
- [`prepare_pending_mesh_material2d_queues`](#prepare_pending_mesh_material2d_queues) - Prepares the [`PendingMeshMaterial2dQueues`] for a new frame by swapping
- [`queue_material2d_meshes`](#queue_material2d_meshes) - Iterates over all 2D mesh instances that have changed, adding and removing
- [`specialize_material2d_meshes`](#specialize_material2d_meshes) - Specializes and compiles pipelines for 2D materials that haven't been seen
- [`tonemapping_pipeline_key`](#tonemapping_pipeline_key)

**Traits**

- [`Material2d`](#material2d) - Materials are used alongside [`Material2dPlugin`], [`Mesh2d`], and [`MeshMaterial2d`]

**Constants**

- [`MATERIAL_2D_BIND_GROUP_INDEX`](#material_2d_bind_group_index)

---

## bevy_sprite_render::mesh2d::material::AlphaMode2d

*Enum*

Sets how a 2d material's base color alpha channel is used for transparency.
Currently, this only works with [`Mesh2d`]. Sprites are always transparent.

This is very similar to [`AlphaMode`] but this only applies to 2d meshes.
We use a separate type because 2d doesn't support all the transparency modes that 3d does.

**Variants:**
- `Opaque` - Base color alpha values are overridden to be fully opaque (1.0).
- `Mask(f32)` - Reduce transparency to fully opaque or fully transparent
- `Blend` - The base color alpha value defines the opacity of the color.

**Traits:** Copy

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Default**
  - `fn default() -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_sprite_render::mesh2d::material::EntitiesNeedingSpecialization

*Struct*

Temporarily stores entities that were determined to either need their
specialized pipelines updated or to have their specialized pipelines
removed.

**Generic Parameters:**
- M

**Fields:**
- `changed: Vec<Entity>` - Entities that need to have their pipelines updated.
- `removed: Vec<Entity>` - Entities that need to have their pipelines removed.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_sprite_render::mesh2d::material::MATERIAL_2D_BIND_GROUP_INDEX

*Constant*: `usize`



## bevy_sprite_render::mesh2d::material::Material2d

*Trait*

Materials are used alongside [`Material2dPlugin`], [`Mesh2d`], and [`MeshMaterial2d`]
to spawn entities that are rendered with a specific [`Material2d`] type. They serve as an easy to use high level
way to render [`Mesh2d`] entities with custom shader logic.

Materials must implement [`AsBindGroup`] to define how data will be transferred to the GPU and bound in shaders.
[`AsBindGroup`] can be derived, which makes generating bindings straightforward. See the [`AsBindGroup`] docs for details.

# Example

Here is a simple [`Material2d`] implementation. The [`AsBindGroup`] derive has many features. To see what else is available,
check out the [`AsBindGroup`] documentation.

```
# use bevy_sprite_render::{Material2d, MeshMaterial2d};
# use bevy_ecs::prelude::*;
# use bevy_image::Image;
# use bevy_reflect::TypePath;
# use bevy_mesh::{Mesh, Mesh2d};
# use bevy_render::render_resource::AsBindGroup;
# use bevy_shader::ShaderRef;
# use bevy_color::LinearRgba;
# use bevy_color::palettes::basic::RED;
# use bevy_asset::{Handle, AssetServer, Assets, Asset};
# use bevy_shape::Circle;
#
#[derive(AsBindGroup, Debug, Clone, Asset, TypePath)]
pub struct CustomMaterial {
    // Uniform bindings must implement `ShaderType`, which will be used to convert the value to
    // its shader-compatible equivalent. Most core math types already implement `ShaderType`.
    #[uniform(0)]
    color: LinearRgba,
    // Images can be bound as textures in shaders. If the Image's sampler is also needed, just
    // add the sampler attribute with a different binding index.
    #[texture(1)]
    #[sampler(2)]
    color_texture: Handle<Image>,
}

// All functions on `Material2d` have default impls. You only need to implement the
// functions that are relevant for your material.
impl Material2d for CustomMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/custom_material.wesl".into()
    }
}

// Spawn an entity with a mesh using `CustomMaterial`.
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CustomMaterial>>,
    asset_server: Res<AssetServer>,
) {
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(50.0))),
        MeshMaterial2d(materials.add(CustomMaterial {
            color: RED.into(),
            color_texture: asset_server.load("some_image.png"),
        })),
    ));
}
```

In WGSL shaders, the material's binding would look like this:

```wgsl
struct CustomMaterial {
    color: vec4<f32>,
}

@group(2) @binding(0) var<uniform> material: CustomMaterial;
@group(2) @binding(1) var color_texture: texture_2d<f32>;
@group(2) @binding(2) var color_sampler: sampler;
```

**Methods:**

- `vertex_shader`: Returns this material's vertex shader. If [`ShaderRef::Default`] is returned, the default mesh vertex shader
- `fragment_shader`: Returns this material's fragment shader. If [`ShaderRef::Default`] is returned, the default mesh fragment shader
- `depth_bias`: Add a bias to the view depth of the mesh which can be used to force a specific render order.
- `alpha_mode`
- `specialize`: Customizes the default [`RenderPipelineDescriptor`].



## bevy_sprite_render::mesh2d::material::Material2dBindGroupId

*Struct*

The bind group ID that a single 2D material has been assigned to.

**Tuple Struct**: `(Option<bevy_render::BindGroupId>)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_sprite_render::mesh2d::material::Material2dFragmentShader

*Struct*

Identifies the fragment shader for a 2D material.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ShaderLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::ShaderLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_sprite_render::mesh2d::material::Material2dKey

*Struct*

**Generic Parameters:**
- M

**Fields:**
- `mesh_key: crate::Mesh2dPipelineKey`
- `bind_group_data: <M as >::Data`

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_sprite_render::mesh2d::material::Material2dPipeline

*Struct*

Render pipeline data for a given [`Material2d`]

**Fields:**
- `mesh2d_pipeline: crate::Mesh2dPipeline`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_sprite_render::mesh2d::material::Material2dPipelineSpecializer

*Struct*

A type that implements [`SpecializedMeshPipeline`], allowing pipelines to be
specialized for a single material.

**Trait Implementations:**

- **SpecializedMeshPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key, layout: &MeshVertexBufferLayoutRef) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError>`



## bevy_sprite_render::mesh2d::material::Material2dPlugin

*Struct*

Adds the necessary ECS resources and render logic to enable rendering entities using the given [`Material2d`]
asset type (which includes [`Material2d`] types).

**Generic Parameters:**
- M

**Tuple Struct**: `()`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::mesh2d::material::Material2dShaders

*Struct*

A resource that caches resolved shader handles for a specific material type.

**Generic Parameters:**
- M

**Methods:**

- `fn with_shader_cache(shaders: SmallVec<[(InternedShaderLabel, Handle<Shader>); 6]>) -> Material2dShaders<M>` - Creates a [`Material2dShaders`] from the given vertex and fragment

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::mesh2d::material::Material2dVertexShader

*Struct*

Identifies the vertex shader for a 2D material.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ShaderLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::ShaderLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_sprite_render::mesh2d::material::Materials2dPlugin

*Struct*

A [`Plugin`] that supplies generic infrastructure for 2D materials.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_sprite_render::mesh2d::material::MeshMaterial2d

*Struct*

A [material](Material2d) used for rendering a [`Mesh2d`].

See [`Material2d`] for general information about 2D materials and how to implement your own materials.

# Example

```
# use bevy_sprite_render::{ColorMaterial, MeshMaterial2d};
# use bevy_ecs::prelude::*;
# use bevy_mesh::{Mesh, Mesh2d};
# use bevy_color::palettes::basic::RED;
# use bevy_asset::Assets;
# use bevy_shape::Circle;
#
// Spawn an entity with a mesh using `ColorMaterial`.
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(50.0))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(RED))),
    ));
}
```

[`MeshMaterial2d`]: crate::MeshMaterial2d

**Generic Parameters:**
- M

**Tuple Struct**: `(bevy_asset::Handle<M>)`

**Traits:** Eq, FromTemplate

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **ErasedRenderAsset**
  - `fn prepare_asset(material: <Self as >::SourceAsset, material_id: AssetId<<Self as >::SourceAsset>, (render_device, pipeline_cache, fallback_buffer, shader_buffer_assets, bind_group_allocators, render_material_bindings, opaque_draw_functions, alpha_mask_draw_functions, transparent_draw_functions, material_shaders, material_param): & mut SystemParamItem<<Self as >::Param>) -> Result<<Self as >::ErasedAsset, PrepareAssetError<<Self as >::SourceAsset>>`
  - `fn unload_asset(source_asset: AssetId<<Self as >::SourceAsset>, (_, _, _, _, bind_group_allocators, render_material_bindings): & mut SystemParamItem<<Self as >::Param>)`
- **From**
  - `fn from(value: Handle<M>) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **AsAssetId**
  - `fn as_asset_id(self: &Self) -> AssetId<<Self as >::Asset>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_sprite_render::mesh2d::material::MeshMaterial2dTemplate

*Struct*

**Generic Parameters:**
- M

**Tuple Struct**: `(<bevy_asset::Handle<M> as bevy_ecs::template::FromTemplate>::Template)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Template**
  - `fn build_template(self: &Self, context: & mut bevy_ecs::template::TemplateContext) -> bevy_ecs::error::Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`



## bevy_sprite_render::mesh2d::material::Pass2dAlphaMaskDrawFunction

*Struct*

The draw function that draws binned alpha masked 2D meshes.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DrawFunctionLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::DrawFunctionLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_sprite_render::mesh2d::material::Pass2dOpaqueDrawFunction

*Struct*

The draw function that draws binned opaque 2D meshes.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DrawFunctionLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::DrawFunctionLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_sprite_render::mesh2d::material::Pass2dTransparentDrawFunction

*Struct*

The draw function that draws sorted 2D meshes with alpha-blended
transparency.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DrawFunctionLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::DrawFunctionLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_sprite_render::mesh2d::material::PendingMeshMaterial2dQueues

*Struct*

Holds all entities with 2D mesh materials that couldn't be specialized
and/or queued because their materials hadn't loaded yet.

See the [`PendingQueues`] documentation for more information.

**Tuple Struct**: `(bevy_render::camera::PendingQueues)`

**Traits:** Resource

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



## bevy_sprite_render::mesh2d::material::PreparedMaterial2d

*Struct*

Data prepared for a [`Material2d`] instance.

**Fields:**
- `binding: bevy_render::material_bind_groups::MaterialBindingId` - Where the material is stored in the bind group allocator.
- `properties: alloc::sync::Arc<bevy_material::MaterialProperties>` - Common properties for the material.



## bevy_sprite_render::mesh2d::material::RenderMaterial2dInstances

*Struct*

A resource, part of the render world, that maps each renderable main-world
entity to its material's asset ID.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_sprite_render::mesh2d::material::SetMaterial2dBindGroup

*Struct*

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(item: &P, _view: (), _item_query: Option<()>, (materials, material_instances, material_bind_group_allocators): SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_sprite_render::mesh2d::material::Specialization2dWorkItem

*Struct*

An internal type that [`specialize_material2d_meshes`] uses to store
specialization jobs.



## bevy_sprite_render::mesh2d::material::SpecializeMaterial2dMeshesSystemParam

*Struct*

The system parameter that [`specialize_material2d_meshes`] uses.

This has to be declared separately because [`specialize_material2d_meshes`]
takes the [`World`] directly.

**Generic Parameters:**
- 'w
- 's

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_sprite_render::mesh2d::material::SpecializedMaterial2dPipelineCache

*Struct*

Stores the [`SpecializedMaterial2dViewPipelineCache`] for each view.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_sprite_render::mesh2d::material::SpecializedMaterial2dViewPipelineCache

*Struct*

Stores the cached render pipeline ID for each entity in a single view, as
well as the last time it was changed.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_sprite_render::mesh2d::material::alpha_mode_pipeline_key_2d

*Function*

Returns the 2D pipeline key for the given transparent alpha mode.

If the alpha mode is opaque, or if the alpha mode isn't supported by the 2D
pipeline, returns [`Mesh2dPipelineKey::NONE`].

```rust
fn alpha_mode_pipeline_key_2d(alpha_mode: bevy_material::AlphaMode) -> crate::Mesh2dPipelineKey
```



## bevy_sprite_render::mesh2d::material::base_specialize

*Function*

Creates a [`Material2dPipelineSpecializer`] and uses it to specialize a
single 2D material.

```rust
fn base_specialize(world: & mut World, key: bevy_material::key::ErasedMaterialPipelineKey, layout: &bevy_mesh::MeshVertexBufferLayoutRef, properties: &alloc::sync::Arc<bevy_material::MaterialProperties>) -> Result<bevy_render::CachedRenderPipelineId, bevy_render::SpecializedMeshPipelineError>
```



## bevy_sprite_render::mesh2d::material::check_entities_needing_specialization

*Function*

Finds 2D entities that have changed in such a way as to potentially require
specialization and adds them to the [`EntitiesNeedingSpecialization`] list.

```rust
fn check_entities_needing_specialization<M>(needs_specialization: Query<Entity, (Or<(Changed<bevy_mesh::Mesh2d>, bevy_asset::prelude::AssetChanged<bevy_mesh::Mesh2d>, Changed<MeshMaterial2d<M>>, bevy_asset::prelude::AssetChanged<MeshMaterial2d<M>>)>, With<MeshMaterial2d<M>>)>, par_local: Local<bevy_utils::Parallel<Vec<Entity>>>, entities_needing_specialization: ResMut<EntitiesNeedingSpecialization<M>>, removed_mesh_2d_components: RemovedComponents<bevy_mesh::Mesh2d>, removed_mesh_material_2d_components: RemovedComponents<MeshMaterial2d<M>>)
```



## bevy_sprite_render::mesh2d::material::extract_entities_needs_specialization

*Function*

```rust
fn extract_entities_needs_specialization<M>(entities_needing_specialization: bevy_render::Extract<Res<EntitiesNeedingSpecialization<M>>>, dirty_specializations: ResMut<bevy_render::camera::DirtySpecializations>)
```



## bevy_sprite_render::mesh2d::material::extract_entities_that_need_specializations_removed

*Function*

A system that adds entities that were judged to need their specializations
removed to the appropriate table in [`DirtySpecializations`].

```rust
fn extract_entities_that_need_specializations_removed<M>(entities_needing_specialization: bevy_render::Extract<Res<EntitiesNeedingSpecialization<M>>>, dirty_specializations: ResMut<bevy_render::camera::DirtySpecializations>)
```



## bevy_sprite_render::mesh2d::material::extract_mesh_materials_2d

*Function*

```rust
fn extract_mesh_materials_2d<M>(material_instances: ResMut<RenderMaterial2dInstances>, changed_meshes_query: bevy_render::Extract<Query<(Entity, &bevy_camera::visibility::ViewVisibility, &MeshMaterial2d<M>), Or<(Changed<bevy_camera::visibility::ViewVisibility>, Changed<MeshMaterial2d<M>>)>>>, removed_materials_query: bevy_render::Extract<RemovedComponents<MeshMaterial2d<M>>>)
```



## bevy_sprite_render::mesh2d::material::init_material_2d_pipeline

*Function*

```rust
fn init_material_2d_pipeline(commands: Commands, mesh_2d_pipeline: Res<crate::Mesh2dPipeline>)
```



## bevy_sprite_render::mesh2d::material::mark_2d_meshes_as_changed_if_their_materials_changed

*Function*

A system that ensures that [`super::mesh::extract_2d_meshes`] re-extracts
meshes whose materials changed.

As [`super::mesh::extract_2d_meshes`] only considers meshes that were newly
extracted, and it writes information from the [`RenderMaterial2dInstances`]
into the [`RenderMesh2dInstances`] resource, we must tell
[`super::mesh::extract_2d_meshes`] to re-extract a mesh if its material
changed. Otherwise, the material binding information in the
[`RenderMesh2dInstances`] might not be updated properly.  The easiest way to
ensure that [`super::mesh::extract_2d_meshes`] re-extracts a mesh is to mark
its [`Mesh2d`] as changed, so that's what this system does.

```rust
fn mark_2d_meshes_as_changed_if_their_materials_changed<M>(queries: ParamSet<(Query<& mut bevy_mesh::Mesh2d, Or<(Changed<MeshMaterial2d<M>>, bevy_asset::prelude::AssetChanged<MeshMaterial2d<M>>)>>, Query<& mut bevy_mesh::Mesh2d>)>, removed_materials_query: RemovedComponents<MeshMaterial2d<M>>)
```



## bevy_sprite_render::mesh2d::material::prepare_pending_mesh_material2d_queues

*Function*

Prepares the [`PendingMeshMaterial2dQueues`] for a new frame by swapping
the current and previous frame queues for each view.

```rust
fn prepare_pending_mesh_material2d_queues(pending_mesh_material2d_queues: ResMut<PendingMeshMaterial2dQueues>, views: Query<&bevy_render::view::ExtractedView>)
```



## bevy_sprite_render::mesh2d::material::queue_material2d_meshes

*Function*

Iterates over all 2D mesh instances that have changed, adding and removing
them from render batches and bins as appropriate.

```rust
fn queue_material2d_meshes((render_meshes, render_materials): (Res<bevy_render::RenderAssets<bevy_render::mesh::RenderMesh>>, Res<bevy_render::erased_render_asset::ErasedRenderAssets<PreparedMaterial2d>>), render_mesh_instances: ResMut<crate::RenderMesh2dInstances>, render_material_instances: Res<RenderMaterial2dInstances>, transparent_render_phases: ResMut<bevy_render::ViewSortedRenderPhases<bevy_core_pipeline::Transparent2d>>, opaque_render_phases: ResMut<bevy_render::ViewBinnedRenderPhases<bevy_core_pipeline::Opaque2d>>, alpha_mask_render_phases: ResMut<bevy_render::ViewBinnedRenderPhases<bevy_core_pipeline::AlphaMask2d>>, views: Query<(&bevy_render::view::ExtractedView, &bevy_render::view::RenderVisibleEntities)>, dirty_specializations: Res<bevy_render::camera::DirtySpecializations>, pending_mesh_material2d_queues: ResMut<PendingMeshMaterial2dQueues>, specialized_material_pipeline_cache: ResMut<SpecializedMaterial2dPipelineCache>, mesh_instances_queued_this_iteration_scratch_space: Local<bevy_render::sync_world::MainEntityHashSet>)
```



## bevy_sprite_render::mesh2d::material::specialize_material2d_meshes

*Function*

Specializes and compiles pipelines for 2D materials that haven't been seen
yet.

```rust
fn specialize_material2d_meshes(world: & mut World, state: & mut bevy_ecs::system::SystemState<SpecializeMaterial2dMeshesSystemParam>, work_items: Local<Vec<Specialization2dWorkItem>>, all_views: Local<bevy_platform::collections::HashSet<bevy_render::view::RetainedViewEntity, bevy_platform::hash::FixedHasher>>)
```



## bevy_sprite_render::mesh2d::material::tonemapping_pipeline_key

*Function*

```rust
fn tonemapping_pipeline_key(tonemapping: bevy_core_pipeline::tonemapping::Tonemapping) -> crate::Mesh2dPipelineKey
```



