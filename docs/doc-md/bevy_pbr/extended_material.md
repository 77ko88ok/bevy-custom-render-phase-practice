**bevy_pbr > extended_material**

# Module: extended_material

## Contents

**Structs**

- [`ExtendedMaterial`](#extendedmaterial) - A material that extends a base [`Material`] with additional shaders and data.
- [`MaterialExtensionKey`](#materialextensionkey)
- [`MaterialExtensionPipeline`](#materialextensionpipeline)

**Traits**

- [`MaterialExtension`](#materialextension) - A subset of the `Material` trait for defining extensions to a base `Material`, such as the builtin `StandardMaterial`.

**Type Aliases**

- [`MaterialExtensionBindGroupData`](#materialextensionbindgroupdata)

---

## bevy_pbr::extended_material::ExtendedMaterial

*Struct*

A material that extends a base [`Material`] with additional shaders and data.

The data from both materials will be combined and made available to the shader
so that shader functions built for the base material (and referencing the base material
bindings) will work as expected, and custom alterations based on custom data can also be used.

If the extension `E` returns a non-default result from `vertex_shader()` it will be used in place of the base
material's vertex shader.

If the extension `E` returns a non-default result from `fragment_shader()` it will be used in place of the base
fragment shader.

When used with `StandardMaterial` as the base, all the standard material fields are
present, so the `pbr_fragment` shader functions can be called from the extension shader (see
the `extended_material` example).

**Generic Parameters:**
- B
- E

**Fields:**
- `base: B`
- `extension: E`

**Traits:** Asset

**Trait Implementations:**

- **AsBindGroup**
  - `fn bindless_slot_count() -> Option<BindlessSlabResourceLimit>`
  - `fn bindless_supported(render_device: &RenderDevice) -> bool`
  - `fn label() -> &'static str`
  - `fn bind_group_data(self: &Self) -> <Self as >::Data`
  - `fn build_bind_group(self: &Self, layout: &BindGroupLayout, render_device: &RenderDevice, param: & mut SystemParamItem<<Self as >::Param>, force_no_bindless: bool, output: & mut BindGroupBuilder) -> Result<(), AsBindGroupError>`
  - `fn bind_group_layout_entries(render_device: &RenderDevice, force_no_bindless: bool) -> Vec<BindGroupLayoutEntry>`
  - `fn bindless_descriptor() -> Option<BindlessDescriptor>`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Material**
  - `fn vertex_shader() -> ShaderRef`
  - `fn fragment_shader() -> ShaderRef`
  - `fn alpha_mode(self: &Self) -> AlphaMode`
  - `fn opaque_render_method(self: &Self) -> OpaqueRendererMethod`
  - `fn depth_bias(self: &Self) -> f32`
  - `fn reads_view_transmission_texture(self: &Self) -> bool`
  - `fn enable_prepass() -> bool`
  - `fn enable_shadows() -> bool`
  - `fn enable_oit() -> bool`
  - `fn prepass_vertex_shader() -> ShaderRef`
  - `fn prepass_fragment_shader() -> ShaderRef`
  - `fn deferred_vertex_shader() -> ShaderRef`
  - `fn deferred_fragment_shader() -> ShaderRef`
  - `fn specialize(pipeline: &MaterialPipeline, descriptor: & mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, key: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError>`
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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_pbr::extended_material::MaterialExtension

*Trait*

A subset of the `Material` trait for defining extensions to a base `Material`, such as the builtin `StandardMaterial`.

A user type implementing the trait should be used as the `E` generic param in an `ExtendedMaterial` struct.

**Methods:**

- `vertex_shader`: Returns this material's vertex shader. If [`ShaderRef::Default`] is returned, the base material mesh vertex shader
- `fragment_shader`: Returns this material's fragment shader. If [`ShaderRef::Default`] is returned, the base material mesh fragment shader
- `alpha_mode`
- `enable_prepass`: Controls if the prepass is enabled for the Material.
- `enable_shadows`: Controls if shadows are enabled for the Material.
- `enable_oit`: Controls whether order independent transparency is enabled for the Material.
- `prepass_vertex_shader`: Returns this material's prepass vertex shader. If [`ShaderRef::Default`] is returned, the base material prepass vertex shader
- `prepass_fragment_shader`: Returns this material's prepass fragment shader. If [`ShaderRef::Default`] is returned, the base material prepass fragment shader
- `deferred_vertex_shader`: Returns this material's deferred vertex shader. If [`ShaderRef::Default`] is returned, the base material deferred vertex shader
- `deferred_fragment_shader`: Returns this material's prepass fragment shader. If [`ShaderRef::Default`] is returned, the base material deferred fragment shader
- `specialize`: Customizes the default [`RenderPipelineDescriptor`] for a specific entity using the entity's



## bevy_pbr::extended_material::MaterialExtensionBindGroupData

*Type Alias*: `cbg::CombinedBindGroupData<B, E>`



## bevy_pbr::extended_material::MaterialExtensionKey

*Struct*

**Generic Parameters:**
- E

**Fields:**
- `mesh_key: crate::MeshPipelineKey`
- `bind_group_data: <E as >::Data`



## bevy_pbr::extended_material::MaterialExtensionPipeline

*Struct*

**Fields:**
- `mesh_pipeline: crate::MeshPipeline`



