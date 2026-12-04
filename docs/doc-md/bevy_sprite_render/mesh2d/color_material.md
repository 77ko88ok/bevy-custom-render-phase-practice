**bevy_sprite_render > mesh2d > color_material**

# Module: mesh2d::color_material

## Contents

**Structs**

- [`ColorMaterial`](#colormaterial) - A [2d material](Material2d) that renders [2d meshes](crate::Mesh2d) with a texture tinted by a uniform color
- [`ColorMaterialFlags`](#colormaterialflags)
- [`ColorMaterialPlugin`](#colormaterialplugin)
- [`ColorMaterialUniform`](#colormaterialuniform) - The GPU representation of the uniform data of a [`ColorMaterial`].

---

## bevy_sprite_render::mesh2d::color_material::ColorMaterial

*Struct*

A [2d material](Material2d) that renders [2d meshes](crate::Mesh2d) with a texture tinted by a uniform color

**Fields:**
- `color: bevy_color::Color`
- `alpha_mode: crate::AlphaMode2d`
- `uv_transform: bevy_math::Affine2`
- `texture: Option<bevy_asset::Handle<bevy_image::Image>>`

**Methods:**

- `fn from_color<impl Into<Color>>(color: impl Trait) -> Self` - Creates a new material from a given color

**Traits:** Asset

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
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **From**
  - `fn from(color: Color) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Material2d**
  - `fn fragment_shader() -> ShaderRef`
  - `fn alpha_mode(self: &Self) -> AlphaMode2d`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **AsBindGroup**
  - `fn bindless_slot_count() -> ::core::option::Option<bevy_render::render_resource::BindlessSlabResourceLimit>`
  - `fn bindless_supported(render_device: &bevy_render::renderer::RenderDevice) -> bool`
  - `fn label() -> &'static str`
  - `fn build_bind_group(self: &Self, layout: &bevy_render::render_resource::BindGroupLayout, render_device: &bevy_render::renderer::RenderDevice, (images, fallback_image, storage_buffers): & mut bevy_ecs::system::SystemParamItem<<Self as >::Param>, force_no_bindless: bool, output: & mut bevy_render::render_resource::BindGroupBuilder) -> ::core::result::Result<(), bevy_render::render_resource::AsBindGroupError>`
  - `fn bind_group_data(self: &Self) -> <Self as >::Data`
  - `fn bind_group_layout_entries(render_device: &bevy_render::renderer::RenderDevice, force_no_bindless: bool) -> ::std::vec::Vec<bevy_render::render_resource::BindGroupLayoutEntry>`
  - `fn bindless_descriptor() -> ::core::option::Option<bevy_render::render_resource::BindlessDescriptor>`
- **From**
  - `fn from(texture: Handle<Image>) -> Self`
- **AsBindGroupShaderType**
  - `fn as_bind_group_shader_type(self: &Self, _images: &RenderAssets<GpuImage>) -> ColorMaterialUniform`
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
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::mesh2d::color_material::ColorMaterialFlags

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> $crate::iter::Iter<ColorMaterialFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<ColorMaterialFlags>` - Yield a set of contained named flags values.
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

**Traits:** PublicFlags

**Trait Implementations:**

- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **BitOr**
  - `fn bitor(self: Self, other: ColorMaterialFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> ColorMaterialFlags`
  - `fn all_named() -> ColorMaterialFlags`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.



## bevy_sprite_render::mesh2d::color_material::ColorMaterialPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_sprite_render::mesh2d::color_material::ColorMaterialUniform

*Struct*

The GPU representation of the uniform data of a [`ColorMaterial`].

**Fields:**
- `color: bevy_math::Vec4`
- `uv_transform: bevy_math::Mat3`
- `flags: u32`
- `alpha_cutoff: f32`

**Traits:** ShaderSize

**Trait Implementations:**

- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **Default**
  - `fn default() -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`



