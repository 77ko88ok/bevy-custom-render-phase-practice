**bevy_pbr > decal > forward**

# Module: decal::forward

## Contents

**Structs**

- [`ForwardDecal`](#forwarddecal) - A decal that renders via a 1x1 quad mesh, smoothly alpha-blending with the underlying
- [`ForwardDecalMaterialExt`](#forwarddecalmaterialext) - Material extension for a [`ForwardDecal`].
- [`ForwardDecalMaterialExtUniform`](#forwarddecalmaterialextuniform)
- [`ForwardDecalPlugin`](#forwarddecalplugin) - Plugin to render [`ForwardDecal`]s.

**Type Aliases**

- [`ForwardDecalMaterial`](#forwarddecalmaterial) - Type alias for an extended material with a [`ForwardDecalMaterialExt`] extension.

---

## bevy_pbr::decal::forward::ForwardDecal

*Struct*

A decal that renders via a 1x1 quad mesh, smoothly alpha-blending with the underlying
geometry towards the edges.

Because forward decals are meshes, you can use arbitrary materials to control their appearance.

# Usage Notes

* Spawn this component on an entity with a [`crate::MeshMaterial3d`] component holding a [`ForwardDecalMaterial`].
* Any camera rendering a forward decal must have the [`bevy_core_pipeline::prepass::DepthPrepass`] component.
* Looking at forward decals at a steep angle can cause distortion. This can be mitigated by padding your decal's
  texture with extra transparent pixels on the edges.
* On Wasm, requires using WebGPU and disabling `Msaa` on your camera.

**Unit Struct**

**Trait Implementations:**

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
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn on_add() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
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
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`



## bevy_pbr::decal::forward::ForwardDecalMaterial

*Type Alias*: `crate::ExtendedMaterial<B, ForwardDecalMaterialExt>`

Type alias for an extended material with a [`ForwardDecalMaterialExt`] extension.

Make sure to register the [`MaterialPlugin`] for this material in your app setup.

[`StandardMaterial`] comes with out of the box support for forward decals.



## bevy_pbr::decal::forward::ForwardDecalMaterialExt

*Struct*

Material extension for a [`ForwardDecal`].

In addition to wrapping your material type with this extension, your shader must use
the `bevy_pbr::decal::forward::get_forward_decal_info` function.

The `FORWARD_DECAL` shader define will be made available to your shader so that you can gate
the forward decal code behind an ifdef.

**Fields:**
- `depth_fade_factor: f32` - Controls the distance threshold for decal blending with surfaces.

**Traits:** Asset

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MaterialExtension**
  - `fn enable_oit() -> bool`
  - `fn enable_prepass() -> bool`
  - `fn enable_shadows() -> bool`
  - `fn specialize(_pipeline: &MaterialExtensionPipeline, descriptor: & mut RenderPipelineDescriptor, _layout: &MeshVertexBufferLayoutRef, _key: MaterialExtensionKey<Self>) -> Result<(), SpecializedMeshPipelineError>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsBindGroupShaderType**
  - `fn as_bind_group_shader_type(self: &Self, _images: &RenderAssets<GpuImage>) -> ForwardDecalMaterialExtUniform`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **AsBindGroup**
  - `fn label() -> &'static str`
  - `fn build_bind_group(self: &Self, layout: &bevy_render::render_resource::BindGroupLayout, render_device: &bevy_render::renderer::RenderDevice, (images, fallback_image, storage_buffers): & mut bevy_ecs::system::SystemParamItem<<Self as >::Param>, force_no_bindless: bool, output: & mut bevy_render::render_resource::BindGroupBuilder) -> ::core::result::Result<(), bevy_render::render_resource::AsBindGroupError>`
  - `fn bind_group_data(self: &Self) -> <Self as >::Data`
  - `fn bind_group_layout_entries(render_device: &bevy_render::renderer::RenderDevice, force_no_bindless: bool) -> ::std::vec::Vec<bevy_render::render_resource::BindGroupLayoutEntry>`
  - `fn bindless_descriptor() -> ::core::option::Option<bevy_render::render_resource::BindlessDescriptor>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_pbr::decal::forward::ForwardDecalMaterialExtUniform

*Struct*

**Fields:**
- `inv_depth_fade_factor: f32`

**Traits:** ShaderSize

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`



## bevy_pbr::decal::forward::ForwardDecalPlugin

*Struct*

Plugin to render [`ForwardDecal`]s.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



