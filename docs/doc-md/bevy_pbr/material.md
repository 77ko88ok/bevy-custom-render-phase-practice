**bevy_pbr > material**

# Module: material

## Contents

**Structs**

- [`DefaultOpaqueRendererMethod`](#defaultopaquerenderermethod) - Default render method used for opaque materials.
- [`DeferredAlphaMaskDrawFunction`](#deferredalphamaskdrawfunction)
- [`DeferredFragmentShader`](#deferredfragmentshader)
- [`DeferredOpaqueDrawFunction`](#deferredopaquedrawfunction)
- [`DeferredVertexShader`](#deferredvertexshader)
- [`EntitiesNeedingSpecialization`](#entitiesneedingspecialization) - Temporarily stores entities that were determined to either need their
- [`MainPassAlphaMaskDrawFunction`](#mainpassalphamaskdrawfunction)
- [`MainPassOpaqueDrawFunction`](#mainpassopaquedrawfunction)
- [`MainPassTransmissiveDrawFunction`](#mainpasstransmissivedrawfunction)
- [`MainPassTransparentDrawFunction`](#mainpasstransparentdrawfunction)
- [`MaterialExtractionSystems`](#materialextractionsystems) - A [`SystemSet`] that contains all `extract_mesh_materials` systems.
- [`MaterialFragmentShader`](#materialfragmentshader)
- [`MaterialPipeline`](#materialpipeline) - Render pipeline data for a given [`Material`].
- [`MaterialPipelineKey`](#materialpipelinekey) - A key uniquely identifying a specialized [`MaterialPipeline`].
- [`MaterialPipelineSpecializer`](#materialpipelinespecializer)
- [`MaterialPlugin`](#materialplugin) - Adds the necessary ECS resources and render logic to enable rendering entities using the given [`Material`]
- [`MaterialShaders`](#materialshaders) - A resource that caches resolved shader handles for a specific material type.
- [`MaterialVertexShader`](#materialvertexshader)
- [`MaterialsPlugin`](#materialsplugin)
- [`MeshletDeferredFragmentShader`](#meshletdeferredfragmentshader)
- [`MeshletFragmentShader`](#meshletfragmentshader)
- [`MeshletPrepassFragmentShader`](#meshletprepassfragmentshader)
- [`PendingMeshMaterialQueues`](#pendingmeshmaterialqueues) - Holds all entities with mesh materials that couldn't be specialized and/or
- [`PreparedMaterial`](#preparedmaterial) - Data prepared for a [`Material`] instance.
- [`PrepassAlphaMaskDrawFunction`](#prepassalphamaskdrawfunction)
- [`PrepassFragmentShader`](#prepassfragmentshader)
- [`PrepassOpaqueDepthOnlyDrawFunction`](#prepassopaquedepthonlydrawfunction)
- [`PrepassOpaqueDrawFunction`](#prepassopaquedrawfunction)
- [`PrepassVertexShader`](#prepassvertexshader)
- [`RenderMaterialInstance`](#rendermaterialinstance) - The material associated with a single mesh instance in the main world.
- [`RenderMaterialInstances`](#rendermaterialinstances) - Stores all extracted instances of all [`Material`]s in the render world.
- [`SetMaterialBindGroup`](#setmaterialbindgroup) - Sets the bind group for a given [`Material`] at the configured `I` index.
- [`ShadowsDepthOnlyDrawFunction`](#shadowsdepthonlydrawfunction)
- [`ShadowsDrawFunction`](#shadowsdrawfunction)
- [`SpecializedMaterialPipelineCache`](#specializedmaterialpipelinecache) - Stores the [`SpecializedMaterialViewPipelineCache`] for each view.
- [`SpecializedMaterialViewPipelineCache`](#specializedmaterialviewpipelinecache) - Stores the cached render pipeline ID for each entity in a single view, as

**Functions**

- [`alpha_mode_pipeline_key`](#alpha_mode_pipeline_key)
- [`base_specialize`](#base_specialize)
- [`check_entities_needing_specialization`](#check_entities_needing_specialization) - Finds 3D entities that have changed in such a way as to potentially require
- [`extract_entities_needs_specialization`](#extract_entities_needs_specialization)
- [`extract_entities_that_need_specializations_removed`](#extract_entities_that_need_specializations_removed) - A system that adds entities that were judged to need their specializations
- [`get_mesh_instance_world_from_local`](#get_mesh_instance_world_from_local) - Returns the world-from-local transform for the given mesh instance.
- [`init_material_pipeline`](#init_material_pipeline)
- [`late_sweep_material_instances`](#late_sweep_material_instances) - Removes mesh materials from [`RenderMaterialInstances`] when their
- [`queue_material_meshes`](#queue_material_meshes) - For each view, iterates over all the meshes visible from that view and adds
- [`tonemapping_pipeline_key`](#tonemapping_pipeline_key)

**Traits**

- [`Material`](#material) - Materials are used alongside [`MaterialPlugin`], [`Mesh3d`], and [`MeshMaterial3d`]

**Constants**

- [`MATERIAL_BIND_GROUP_INDEX`](#material_bind_group_index)

**Type Aliases**

- [`DrawMaterial`](#drawmaterial)

---

## bevy_pbr::material::DefaultOpaqueRendererMethod

*Struct*

Default render method used for opaque materials.

**Tuple Struct**: `()`

**Methods:**

- `fn forward() -> Self`
- `fn deferred() -> Self`
- `fn set_to_forward(self: & mut Self)`
- `fn set_to_deferred(self: & mut Self)`

**Traits:** Resource

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ExtractResource**
  - `fn extract_resource(source: &<Self as >::Source) -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_pbr::material::DeferredAlphaMaskDrawFunction

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_pbr::material::DeferredFragmentShader

*Struct*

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



## bevy_pbr::material::DeferredOpaqueDrawFunction

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **DrawFunctionLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::DrawFunctionLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::material::DeferredVertexShader

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_pbr::material::DrawMaterial

*Type Alias*: `(SetItemPipeline, SetMeshViewBindGroup<0>, SetMeshViewBindingArrayBindGroup<1>, SetMeshBindGroup<2>, SetMaterialBindGroup<MATERIAL_BIND_GROUP_INDEX>, DrawMesh)`



## bevy_pbr::material::EntitiesNeedingSpecialization

*Struct*

Temporarily stores entities that were determined to either need their
specialized pipelines updated or to have their specialized pipelines
removed.

**Generic Parameters:**
- M

**Fields:**
- `changed: Vec<Entity>` - Entities that need to have their pipelines updated.
- `removed: Vec<Entity>` - Entities that need to have their pipelines removed, *unless* they also

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_pbr::material::MATERIAL_BIND_GROUP_INDEX

*Constant*: `usize`



## bevy_pbr::material::MainPassAlphaMaskDrawFunction

*Struct*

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



## bevy_pbr::material::MainPassOpaqueDrawFunction

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_pbr::material::MainPassTransmissiveDrawFunction

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_pbr::material::MainPassTransparentDrawFunction

*Struct*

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



## bevy_pbr::material::Material

*Trait*

Materials are used alongside [`MaterialPlugin`], [`Mesh3d`], and [`MeshMaterial3d`]
to spawn entities that are rendered with a specific [`Material`] type. They serve as an easy to use high level
way to render [`Mesh3d`] entities with custom shader logic.

Materials must implement [`AsBindGroup`] to define how data will be transferred to the GPU and bound in shaders.
[`AsBindGroup`] can be derived, which makes generating bindings straightforward. See the [`AsBindGroup`] docs for details.

# Example

Here is a simple [`Material`] implementation. The [`AsBindGroup`] derive has many features. To see what else is available,
check out the [`AsBindGroup`] documentation.

```
# use bevy_pbr::{Material, MeshMaterial3d};
# use bevy_ecs::prelude::*;
# use bevy_image::Image;
# use bevy_reflect::TypePath;
# use bevy_mesh::{Mesh, Mesh3d};
# use bevy_render::render_resource::AsBindGroup;
# use bevy_shader::ShaderRef;
# use bevy_color::LinearRgba;
# use bevy_color::palettes::basic::RED;
# use bevy_asset::{Handle, AssetServer, Assets, Asset};
# use bevy_shape::Capsule3d;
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

// All functions on `Material` have default impls. You only need to implement the
// functions that are relevant for your material.
impl Material for CustomMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/custom_material.wesl".into()
    }
}

// Spawn an entity with a mesh using `CustomMaterial`.
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CustomMaterial>>,
    asset_server: Res<AssetServer>
) {
    commands.spawn((
        Mesh3d(meshes.add(Capsule3d::default())),
        MeshMaterial3d(materials.add(CustomMaterial {
            color: RED.into(),
            color_texture: asset_server.load("some_image.png"),
        })),
    ));
}
```

In WGSL shaders, the material's binding would look like this:

```wgsl
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> color: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var color_texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var color_sampler: sampler;
```

**Methods:**

- `vertex_shader`: Returns this material's vertex shader. If [`ShaderRef::Default`] is returned, the default mesh vertex shader
- `fragment_shader`: Returns this material's fragment shader. If [`ShaderRef::Default`] is returned, the default mesh fragment shader
- `alpha_mode`: Returns this material's [`AlphaMode`]. Defaults to [`AlphaMode::Opaque`].
- `opaque_render_method`: Returns if this material should be rendered by the deferred or forward renderer.
- `depth_bias`: Add a bias to the view depth of the mesh which can be used to force a specific render order.
- `reads_view_transmission_texture`: Returns whether the material would like to read from [`ViewTransmissionTexture`].
- `enable_prepass`: Controls if the prepass is enabled for the Material.
- `enable_shadows`: Controls if shadows are enabled for the Material.
- `enable_oit`: Controls whether order independent transparency is enabled for the Material.
- `prepass_vertex_shader`: Returns this material's prepass vertex shader. If [`ShaderRef::Default`] is returned, the default prepass vertex shader
- `prepass_fragment_shader`: Returns this material's prepass fragment shader. If [`ShaderRef::Default`] is returned, the default prepass fragment shader
- `deferred_vertex_shader`: Returns this material's deferred vertex shader. If [`ShaderRef::Default`] is returned, the default deferred vertex shader
- `deferred_fragment_shader`: Returns this material's deferred fragment shader. If [`ShaderRef::Default`] is returned, the default deferred fragment shader
- `specialize`: Customizes the default [`RenderPipelineDescriptor`] for a specific entity using the entity's



## bevy_pbr::material::MaterialExtractionSystems

*Struct*

A [`SystemSet`] that contains all `extract_mesh_materials` systems.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_pbr::material::MaterialFragmentShader

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ShaderLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::ShaderLabel>`



## bevy_pbr::material::MaterialPipeline

*Struct*

Render pipeline data for a given [`Material`].

**Fields:**
- `mesh_pipeline: MeshPipeline`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::material::MaterialPipelineKey

*Struct*

A key uniquely identifying a specialized [`MaterialPipeline`].

**Generic Parameters:**
- M

**Fields:**
- `mesh_key: MeshPipelineKey`
- `bind_group_data: <M as >::Data`



## bevy_pbr::material::MaterialPipelineSpecializer

*Struct*

**Trait Implementations:**

- **SpecializedMeshPipeline**
  - `fn specialize(self: &Self, key: <Self as >::Key, layout: &MeshVertexBufferLayoutRef) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError>`



## bevy_pbr::material::MaterialPlugin

*Struct*

Adds the necessary ECS resources and render logic to enable rendering entities using the given [`Material`]
asset type.

**Generic Parameters:**
- M

**Fields:**
- `debug_flags: bevy_render::RenderDebugFlags` - Debugging flags that can optionally be set when constructing the renderer.
- `_marker: core::marker::PhantomData<M>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_pbr::material::MaterialShaders

*Struct*

A resource that caches resolved shader handles for a specific material type.

**Generic Parameters:**
- M

**Methods:**

- `fn with_shader_cache(shaders: SmallVec<[(InternedShaderLabel, Handle<Shader>); 6]>) -> Self`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::material::MaterialVertexShader

*Struct*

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



## bevy_pbr::material::MaterialsPlugin

*Struct*

**Fields:**
- `debug_flags: bevy_render::RenderDebugFlags` - Debugging flags that can optionally be set when constructing the renderer.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::material::MeshletDeferredFragmentShader

*Struct*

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



## bevy_pbr::material::MeshletFragmentShader

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **ShaderLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::ShaderLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::material::MeshletPrepassFragmentShader

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_pbr::material::PendingMeshMaterialQueues

*Struct*

Holds all entities with mesh materials that couldn't be specialized and/or
queued because their materials hadn't loaded yet.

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



## bevy_pbr::material::PreparedMaterial

*Struct*

Data prepared for a [`Material`] instance.

**Fields:**
- `binding: bevy_render::material_bind_groups::MaterialBindingId`
- `properties: alloc::sync::Arc<bevy_material::MaterialProperties>`



## bevy_pbr::material::PrepassAlphaMaskDrawFunction

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_pbr::material::PrepassFragmentShader

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **ShaderLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::ShaderLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::material::PrepassOpaqueDepthOnlyDrawFunction

*Struct*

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



## bevy_pbr::material::PrepassOpaqueDrawFunction

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **DrawFunctionLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::DrawFunctionLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_pbr::material::PrepassVertexShader

*Struct*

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



## bevy_pbr::material::RenderMaterialInstance

*Struct*

The material associated with a single mesh instance in the main world.

Note that this uses an [`UntypedAssetId`] and isn't generic over the
material type, for simplicity.

**Fields:**
- `asset_id: bevy_asset::UntypedAssetId` - The material asset.
- `last_change_tick: bevy_ecs::change_detection::Tick` - The [`RenderMaterialInstances::current_change_tick`] at which this



## bevy_pbr::material::RenderMaterialInstances

*Struct*

Stores all extracted instances of all [`Material`]s in the render world.

**Fields:**
- `instances: bevy_render::sync_world::MainEntityHashMap<RenderMaterialInstance>` - Maps from each entity in the main world to the
- `current_change_tick: bevy_ecs::change_detection::Tick` - A monotonically-increasing counter, which we use to sweep

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::material::SetMaterialBindGroup

*Struct*

Sets the bind group for a given [`Material`] at the configured `I` index.

**Generic Parameters:**
- const I

**Unit Struct**

**Trait Implementations:**

- **RenderCommand**
  - `fn render<'w>(item: &P, _view: (), _item_query: Option<()>, (materials, material_instances, material_bind_group_allocator): SystemParamItem<'w, <Self as >::Param>, pass: & mut TrackedRenderPass<'w>) -> RenderCommandResult`



## bevy_pbr::material::ShadowsDepthOnlyDrawFunction

*Struct*

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DrawFunctionLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_material::labels::DrawFunctionLabel>`



## bevy_pbr::material::ShadowsDrawFunction

*Struct*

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



## bevy_pbr::material::SpecializedMaterialPipelineCache

*Struct*

Stores the [`SpecializedMaterialViewPipelineCache`] for each view.

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::material::SpecializedMaterialViewPipelineCache

*Struct*

Stores the cached render pipeline ID for each entity in a single view, as
well as the last time it was changed.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`



## bevy_pbr::material::alpha_mode_pipeline_key

*Function*

```rust
fn alpha_mode_pipeline_key(alpha_mode: bevy_material::AlphaMode, msaa: &bevy_render::Msaa) -> MeshPipelineKey
```



## bevy_pbr::material::base_specialize

*Function*

```rust
fn base_specialize(world: & mut World, key: bevy_material::ErasedMaterialPipelineKey, layout: &bevy_mesh::MeshVertexBufferLayoutRef, properties: &alloc::sync::Arc<bevy_material::MaterialProperties>) -> Result<CachedRenderPipelineId, SpecializedMeshPipelineError>
```



## bevy_pbr::material::check_entities_needing_specialization

*Function*

Finds 3D entities that have changed in such a way as to potentially require
specialization and adds them to the [`EntitiesNeedingSpecialization`] list.

```rust
fn check_entities_needing_specialization<M>(needs_specialization: Query<Entity, (Or<(Changed<bevy_mesh::Mesh3d>, bevy_asset::prelude::AssetChanged<bevy_mesh::Mesh3d>, Changed<MeshMaterial3d<M>>, bevy_asset::prelude::AssetChanged<MeshMaterial3d<M>>)>, With<MeshMaterial3d<M>>)>, par_local: Local<bevy_utils::Parallel<Vec<Entity>>>, entities_needing_specialization: ResMut<EntitiesNeedingSpecialization<M>>, removed_mesh_3d_components: RemovedComponents<bevy_mesh::Mesh3d>, removed_mesh_material_3d_components: RemovedComponents<MeshMaterial3d<M>>)
```



## bevy_pbr::material::extract_entities_needs_specialization

*Function*

```rust
fn extract_entities_needs_specialization<M>(entities_needing_specialization: bevy_render::Extract<Res<EntitiesNeedingSpecialization<M>>>, dirty_specializations: ResMut<bevy_render::camera::DirtySpecializations>)
```



## bevy_pbr::material::extract_entities_that_need_specializations_removed

*Function*

A system that adds entities that were judged to need their specializations
removed to the appropriate table in [`DirtySpecializations`].

```rust
fn extract_entities_that_need_specializations_removed<M>(entities_needing_specialization: bevy_render::Extract<Res<EntitiesNeedingSpecialization<M>>>, dirty_specializations: ResMut<bevy_render::camera::DirtySpecializations>)
```



## bevy_pbr::material::get_mesh_instance_world_from_local

*Function*

Returns the world-from-local transform for the given mesh instance.

```rust
fn get_mesh_instance_world_from_local(entity: bevy_render::sync_world::MainEntity, current_uniform_index: InputUniformIndex, render_mesh_instances: &RenderMeshInstances, maybe_batched_instance_buffers: Option<&bevy_render::batching::gpu_preprocessing::BatchedInstanceBuffers<MeshUniform, MeshInputUniform>>) -> bevy_math::Affine3
```



## bevy_pbr::material::init_material_pipeline

*Function*

```rust
fn init_material_pipeline(commands: Commands, mesh_pipeline: Res<MeshPipeline>)
```



## bevy_pbr::material::late_sweep_material_instances

*Function*

Removes mesh materials from [`RenderMaterialInstances`] when their
[`ViewVisibility`] components are removed.

This runs after all invocations of `early_sweep_material_instances` and is
responsible for bumping [`RenderMaterialInstances::current_change_tick`] in
preparation for a new frame.

```rust
fn late_sweep_material_instances(material_instances: ResMut<RenderMaterialInstances>, removed_meshes_query: bevy_render::Extract<RemovedComponents<bevy_mesh::Mesh3d>>)
```



## bevy_pbr::material::queue_material_meshes

*Function*

For each view, iterates over all the meshes visible from that view and adds
them to [`BinnedRenderPhase`]s or [`SortedRenderPhase`]s as appropriate.

```rust
fn queue_material_meshes(render_materials: Res<bevy_render::erased_render_asset::ErasedRenderAssets<PreparedMaterial>>, render_mesh_instances: Res<RenderMeshInstances>, render_material_instances: Res<RenderMaterialInstances>, mesh_assets: Res<bevy_render::render_asset::RenderAssets<bevy_render::mesh::RenderMesh>>, mesh_allocator: Res<bevy_render::mesh::allocator::MeshAllocator>, gpu_preprocessing_support: Res<bevy_render::batching::gpu_preprocessing::GpuPreprocessingSupport>, maybe_batched_instance_buffers: Option<Res<bevy_render::batching::gpu_preprocessing::BatchedInstanceBuffers<MeshUniform, MeshInputUniform>>>, opaque_render_phases: ResMut<ViewBinnedRenderPhases<bevy_core_pipeline::Opaque3d>>, alpha_mask_render_phases: ResMut<ViewBinnedRenderPhases<bevy_core_pipeline::AlphaMask3d>>, transmissive_render_phases: ResMut<ViewSortedRenderPhases<Transmissive3d>>, transparent_render_phases: ResMut<ViewSortedRenderPhases<bevy_core_pipeline::Transparent3d>>, pending_mesh_material_queues: ResMut<PendingMeshMaterialQueues>, views: Query<(&bevy_render::ExtractedView, &bevy_render::view::RenderVisibleEntities, Has<ScreenSpaceTransmission>)>, specialized_material_pipeline_cache: ResMut<SpecializedMaterialPipelineCache>, dirty_specializations: Res<bevy_render::camera::DirtySpecializations>, mesh_instances_queued_this_iteration_scratch_space: Local<bevy_render::sync_world::MainEntityHashSet>)
```



## bevy_pbr::material::tonemapping_pipeline_key

*Function*

```rust
fn tonemapping_pipeline_key(tonemapping: bevy_core_pipeline::tonemapping::Tonemapping) -> MeshPipelineKey
```



