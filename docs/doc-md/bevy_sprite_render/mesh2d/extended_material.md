**bevy_sprite_render > mesh2d > extended_material**

# Module: mesh2d::extended_material

## Contents

**Structs**

- [`ExtendedMaterial2d`](#extendedmaterial2d) - A material that extends a base [`Material2d`] with additional shaders and data

**Traits**

- [`MaterialExtension2d`](#materialextension2d) - A copy of the [`Material2d`] trait with methods returning `Option`,

---

## bevy_sprite_render::mesh2d::extended_material::ExtendedMaterial2d

*Struct*

A material that extends a base [`Material2d`] with additional shaders and data

The data from both materials will be combined and made available to the shader
so that functions built for the base material and for the extension will work as expected

Material extensions should make sure that the bindings don't overlap with the base material when implementing [`AsBindGroup`]

See [`MaterialExtension2d`]

**Generic Parameters:**
- B
- E

**Fields:**
- `base: B`
- `extension: E`

**Traits:** Asset

**Trait Implementations:**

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
- **AsBindGroup**
  - `fn bindless_slot_count() -> Option<BindlessSlabResourceLimit>`
  - `fn bindless_supported(render_device: &RenderDevice) -> bool`
  - `fn label() -> &'static str`
  - `fn bind_group_data(self: &Self) -> <Self as >::Data`
  - `fn build_bind_group(self: &Self, layout: &BindGroupLayout, render_device: &RenderDevice, param: & mut SystemParamItem<<Self as >::Param>, force_no_bindless: bool, output: & mut BindGroupBuilder) -> Result<(), AsBindGroupError>`
  - `fn bind_group_layout_entries(render_device: &RenderDevice, force_no_bindless: bool) -> Vec<BindGroupLayoutEntry>`
  - `fn bindless_descriptor() -> Option<BindlessDescriptor>`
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
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Material2d**
  - `fn vertex_shader() -> ShaderRef`
  - `fn fragment_shader() -> ShaderRef`
  - `fn depth_bias(self: &Self) -> f32`
  - `fn alpha_mode(self: &Self) -> AlphaMode2d`
  - `fn specialize(pipeline: &Material2dPipeline, descriptor: & mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, key: Material2dKey<Self>) -> Result<(), SpecializedMeshPipelineError>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::mesh2d::extended_material::MaterialExtension2d

*Trait*

A copy of the [`Material2d`] trait with methods returning `Option`,
which can be used to override the base material in an [`ExtendedMaterial2d`]

**Methods:**

- `vertex_shader`: The vertex shader to override the base material's vertex shader with, if any
- `fragment_shader`: The fragment shader to override the base material's fragment shader with, if any
- `depth_bias`: The depth bias to override the base material's depth bias with, if any
- `alpha_mode`: The alpha mode to override the base material's alpha mode with, if any
- `specialize`: Apply specialization to the render pipeline after the base material's [`specialize`](Material2d::specialize) method was ran



