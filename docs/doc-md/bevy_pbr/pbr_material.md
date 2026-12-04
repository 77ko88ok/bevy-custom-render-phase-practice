**bevy_pbr > pbr_material**

# Module: pbr_material

## Contents

**Structs**

- [`StandardMaterial`](#standardmaterial) - A material with "standard" properties used in PBR lighting.
- [`StandardMaterialFlags`](#standardmaterialflags) - Bitflags info about the material a shader is currently rendering.
- [`StandardMaterialKey`](#standardmaterialkey) - The pipeline key for `StandardMaterial`, packed into 64 bits.
- [`StandardMaterialUniform`](#standardmaterialuniform) - The GPU representation of the uniform data of a [`StandardMaterial`].

---

## bevy_pbr::pbr_material::StandardMaterial

*Struct*

A material with "standard" properties used in PBR lighting.
Standard property values with pictures here:
<https://google.github.io/filament/notes/material_properties.html>.

May be created directly from a [`Color`] or an [`Image`].

The `StandardMaterial` can be extended with more data and custom
shaders using [`ExtendedMaterial`]. Examples of how to do this can
be found in the Bevy examples.

**Fields:**
- `base_color: bevy_color::Color` - The color of the surface of the material before lighting.
- `base_color_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`StandardMaterial::base_color_texture`].
- `base_color_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - The texture component of the material's color before lighting.
- `emissive: bevy_color::LinearRgba` - Color the material "emits" to the camera.
- `emissive_exposure_weight: f32` - The weight in which the camera exposure influences the emissive color.
- `emissive_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`StandardMaterial::emissive_texture`].
- `emissive_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - The emissive map, multiplies pixels with [`emissive`]
- `perceptual_roughness: f32` - Linear perceptual roughness, clamped to `[0.089, 1.0]` in the shader.
- `metallic: f32` - How "metallic" the material appears, within `[0.0, 1.0]`.
- `metallic_roughness_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`StandardMaterial::metallic_roughness_texture`].
- `metallic_roughness_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - Metallic and roughness maps, stored as a single texture.
- `reflectance: f32` - Specular intensity for non-metals on a linear scale of `[0.0, 1.0]`.
- `specular_tint: bevy_color::Color` - A color with which to modulate the [`StandardMaterial::reflectance`] for
- `diffuse_transmission: f32` - The amount of light transmitted _diffusely_ through the material (i.e. “translucency”).
- `specular_transmission: f32` - The amount of light transmitted _specularly_ through the material (i.e. via refraction).
- `thickness: f32` - Thickness of the volume beneath the material surface.
- `ior: f32` - The [index of refraction](https://en.wikipedia.org/wiki/Refractive_index) of the material.
- `attenuation_distance: f32` - How far, on average, light travels through the volume beneath the material's
- `attenuation_color: bevy_color::Color` - The resulting (non-absorbed) color after white light travels through the attenuation distance.
- `normal_map_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`StandardMaterial::normal_map_texture`].
- `normal_map_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - Used to fake the lighting of bumps and dents on a material.
- `flip_normal_map_y: bool` - Normal map textures authored for DirectX have their y-component flipped. Set this to flip
- `occlusion_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`StandardMaterial::occlusion_texture`].
- `occlusion_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - Specifies the level of exposure to ambient light.
- `clearcoat: f32` - An extra thin translucent layer on top of the main PBR layer. This is
- `clearcoat_perceptual_roughness: f32` - The roughness of the clearcoat material. This is specified in exactly
- `anisotropy_strength: f32` - Increases the roughness along a specific direction, so that the specular
- `anisotropy_rotation: f32` - The direction of increased roughness, in radians relative to the mesh
- `double_sided: bool` - Support two-sided lighting by automatically flipping the normals for "back" faces
- `cull_mode: Option<Face>` - Whether to cull the "front", "back" or neither side of a mesh.
- `unlit: bool` - Whether to apply only the base color to this material.
- `fog_enabled: bool` - Whether to enable fog for this material.
- `alpha_mode: bevy_material::AlphaMode` - How to apply the alpha channel of the `base_color_texture`.
- `depth_bias: f32` - Adjust rendered depth.
- `depth_map: Option<bevy_asset::Handle<bevy_image::Image>>` - The depth map used for [parallax mapping].
- `parallax_depth_scale: f32` - How deep the offset introduced by the depth map should be.
- `parallax_mapping_method: ParallaxMappingMethod` - Which parallax mapping method to use.
- `max_parallax_layer_count: f32` - In how many layers to split the depth maps for parallax mapping.
- `lightmap_exposure: f32` - The exposure (brightness) level of the lightmap, if present.
- `opaque_render_method: bevy_material::OpaqueRendererMethod` - Render method used for opaque materials. (Where `alpha_mode` is [`AlphaMode::Opaque`] or [`AlphaMode::Mask`])
- `deferred_lighting_pass_id: u8` - Used for selecting the deferred lighting pass for deferred materials.
- `uv_transform: bevy_math::Affine2` - The transform applied to the UVs corresponding to `ATTRIBUTE_UV_0` on the mesh before sampling. Default is identity.

**Methods:**

- `fn flip(self: & mut Self, horizontal: bool, vertical: bool)` - Flip the texture coordinates of the material.
- `fn flipped(self: Self, horizontal: bool, vertical: bool) -> Self` - Consumes the material and returns a material with flipped texture coordinates
- `fn from_color<impl Into<Color>>(color: impl Trait) -> Self` - Creates a new material from a given color

**Traits:** Asset

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Default**
  - `fn default() -> Self`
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
- **Material**
  - `fn fragment_shader() -> ShaderRef`
  - `fn alpha_mode(self: &Self) -> AlphaMode`
  - `fn opaque_render_method(self: &Self) -> OpaqueRendererMethod`
  - `fn depth_bias(self: &Self) -> f32`
  - `fn reads_view_transmission_texture(self: &Self) -> bool`
  - `fn prepass_fragment_shader() -> ShaderRef`
  - `fn deferred_fragment_shader() -> ShaderRef`
  - `fn specialize(_pipeline: &MaterialPipeline, descriptor: & mut RenderPipelineDescriptor, _layout: &MeshVertexBufferLayoutRef, key: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(color: Color) -> Self`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(texture: Handle<Image>) -> Self`
- **AsBindGroupShaderType**
  - `fn as_bind_group_shader_type(self: &Self, images: &RenderAssets<GpuImage>) -> StandardMaterialUniform`
- **AsBindGroup**
  - `fn bindless_slot_count() -> ::core::option::Option<bevy_render::render_resource::BindlessSlabResourceLimit>`
  - `fn bindless_supported(render_device: &bevy_render::renderer::RenderDevice) -> bool`
  - `fn label() -> &'static str`
  - `fn build_bind_group(self: &Self, layout: &bevy_render::render_resource::BindGroupLayout, render_device: &bevy_render::renderer::RenderDevice, (images, fallback_image, storage_buffers): & mut bevy_ecs::system::SystemParamItem<<Self as >::Param>, force_no_bindless: bool, output: & mut bevy_render::render_resource::BindGroupBuilder) -> ::core::result::Result<(), bevy_render::render_resource::AsBindGroupError>`
  - `fn bind_group_data(self: &Self) -> <Self as >::Data`
  - `fn bind_group_layout_entries(render_device: &bevy_render::renderer::RenderDevice, force_no_bindless: bool) -> ::std::vec::Vec<bevy_render::render_resource::BindGroupLayoutEntry>`
  - `fn bindless_descriptor() -> ::core::option::Option<bevy_render::render_resource::BindlessDescriptor>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_pbr::pbr_material::StandardMaterialFlags

*Struct*

Bitflags info about the material a shader is currently rendering.
This is accessible in the shader in the [`StandardMaterialUniform`]

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<StandardMaterialFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<StandardMaterialFlags>` - Yield a set of contained named flags values.

**Traits:** PublicFlags

**Trait Implementations:**

- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> StandardMaterialFlags`
  - `fn all_named() -> StandardMaterialFlags`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: StandardMaterialFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## bevy_pbr::pbr_material::StandardMaterialKey

*Struct*

The pipeline key for `StandardMaterial`, packed into 64 bits.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u64` - Get the underlying bits value.
- `fn from_bits(bits: u64) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u64) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u64) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<StandardMaterialKey>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<StandardMaterialKey>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **From**
  - `fn from(material: &StandardMaterial) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Flags**
  - `fn bits(self: &Self) -> u64`
  - `fn from_bits_retain(bits: u64) -> StandardMaterialKey`
  - `fn all_named() -> StandardMaterialKey`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: StandardMaterialKey) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.



## bevy_pbr::pbr_material::StandardMaterialUniform

*Struct*

The GPU representation of the uniform data of a [`StandardMaterial`].

**Fields:**
- `base_color: bevy_math::Vec4` - Doubles as diffuse albedo for non-metallic, specular for metallic and a mix for everything
- `emissive: bevy_math::Vec4`
- `attenuation_color: bevy_math::Vec4` - Color white light takes after traveling through the attenuation distance underneath the material surface
- `uv_transform: bevy_math::Mat3` - The transform applied to the UVs corresponding to `ATTRIBUTE_UV_0` on the mesh before sampling. Default is identity.
- `reflectance: bevy_math::Vec3` - Specular intensity for non-metals on a linear scale of [0.0, 1.0]
- `roughness: f32` - Linear perceptual roughness, clamped to [0.089, 1.0] in the shader
- `metallic: f32` - From [0.0, 1.0], dielectric to pure metallic
- `diffuse_transmission: f32` - Amount of diffuse light transmitted through the material
- `specular_transmission: f32` - Amount of specular light transmitted through the material
- `thickness: f32` - Thickness of the volume underneath the material surface
- `ior: f32` - Index of Refraction
- `attenuation_distance: f32` - How far light travels through the volume underneath the material surface before being absorbed
- `clearcoat: f32`
- `clearcoat_perceptual_roughness: f32`
- `anisotropy_strength: f32`
- `anisotropy_rotation: bevy_math::Vec2`
- `flags: u32` - The [`StandardMaterialFlags`] accessible in the `wgsl` shader.
- `alpha_cutoff: f32` - When the alpha mode mask flag is set, any base color alpha above this cutoff means fully opaque,
- `parallax_depth_scale: f32` - The depth of the [`StandardMaterial::depth_map`] to apply.
- `max_parallax_layer_count: f32` - In how many layers to split the depth maps for Steep parallax mapping.
- `lightmap_exposure: f32` - The exposure (brightness) level of the lightmap, if present.
- `max_relief_mapping_search_steps: u32` - Using [`ParallaxMappingMethod::Relief`], how many additional
- `deferred_lighting_pass_id: u32` - ID for specifying which deferred lighting pass should be used for rendering this material, if any.

**Traits:** ShaderSize

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Default**
  - `fn default() -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`



