**bevy_render > view**

# Module: view

## Contents

**Modules**

- [`composition`](#composition) - Resolution of per-camera [`CompositingSpace`] requests.
- [`visibility`](#visibility)
- [`window`](#window)

**Structs**

- [`ColorGrading`](#colorgrading) - Configures filmic color grading parameters to adjust the image appearance.
- [`ColorGradingGlobal`](#colorgradingglobal) - Filmic color grading values applied to the image as a whole (as opposed to
- [`ColorGradingSection`](#colorgradingsection) - A section of color grading values that can be selectively applied to
- [`ColorGradingUniform`](#colorgradinguniform) - The [`ColorGrading`] structure, packed into the most efficient form for the
- [`ExtractedView`](#extractedview) - Describes a view in the render world.
- [`NoIndirectDrawing`](#noindirectdrawing) - Add this component to a camera to disable *indirect mode*.
- [`PostProcessBindGroupCache`](#postprocessbindgroupcache) - Caches the bind groups for each main textures used when making a post processing effect
- [`PostProcessBindGroupCacheBuilder`](#postprocessbindgroupcachebuilder) - Used to create a [`PostProcessBindGroupCache`]
- [`PostProcessWrite`](#postprocesswrite)
- [`RenderShadowLodOrigin`](#rendershadowlodorigin) - A resource, part of the render world, that stores the resolved origin for
- [`RetainedViewEntity`](#retainedviewentity) - An identifier for a view that is stable across frames.
- [`ViewDepthStencilTexture`](#viewdepthstenciltexture)
- [`ViewPlugin`](#viewplugin)
- [`ViewTarget`](#viewtarget)
- [`ViewTargetAttachments`](#viewtargetattachments) - Contains [`OutputColorAttachment`] used for each target present on any view in the current
- [`ViewUniform`](#viewuniform)
- [`ViewUniformOffset`](#viewuniformoffset)
- [`ViewUniforms`](#viewuniforms)

**Enums**

- [`DebandDither`](#debanddither) - Enables a debanding shader that applies dithering to mitigate color banding in the final image for a given [`Camera`] entity.
- [`Msaa`](#msaa) - Component for configuring the number of samples for [Multi-Sample Anti-Aliasing](https://en.wikipedia.org/wiki/Multisample_anti-aliasing)
- [`Tonemapping`](#tonemapping) - Optionally enables a tonemapping shader that attempts to map linear input stimulus into a perceptually uniform image for a given [`Camera`] entity.

**Functions**

- [`cleanup_view_targets_for_resize`](#cleanup_view_targets_for_resize)
- [`clear_view_attachments`](#clear_view_attachments) - Clears the view target [`OutputColorAttachment`]s.
- [`prepare_view_attachments`](#prepare_view_attachments) - Prepares the view target [`OutputColorAttachment`] for each view in the current frame.
- [`prepare_view_targets`](#prepare_view_targets)
- [`prepare_view_uniforms`](#prepare_view_uniforms)
- [`texture_format_from_code`](#texture_format_from_code) - Decode a 5-bit code back into a [`TextureFormat`].
- [`texture_format_to_code`](#texture_format_to_code) - Encode a [`TextureFormat`] as a 5-bit code for use in pipeline key bitfields.

**Traits**

- [`CreatePostProcessBindGroup`](#createpostprocessbindgroup)

**Constants**

- [`COLOR_TARGET_FORMAT_MASK_BITS`](#color_target_format_mask_bits) - Mask bits (5-bit) for use in pipeline key bitfields.

---

## bevy_render::view::COLOR_TARGET_FORMAT_MASK_BITS

*Constant*: `u32`

Mask bits (5-bit) for use in pipeline key bitfields.



## bevy_render::view::ColorGrading

*Struct*

Configures filmic color grading parameters to adjust the image appearance.

Color grading is applied just before tonemapping for a given [`Camera`]
entity, with the sole exception of the `post_saturation` value in
[`ColorGradingGlobal`], which is applied after tonemapping.

**Fields:**
- `global: ColorGradingGlobal` - Filmic color grading values applied to the image as a whole (as opposed
- `shadows: ColorGradingSection` - Color grading values that are applied to the darker parts of the image.
- `midtones: ColorGradingSection` - Color grading values that are applied to the parts of the image with
- `highlights: ColorGradingSection` - Color grading values that are applied to the lighter parts of the image.

**Methods:**

- `fn with_identical_sections(global: ColorGradingGlobal, section: ColorGradingSection) -> ColorGrading` - Creates a new [`ColorGrading`] instance in which shadows, midtones, and
- `fn all_sections(self: &Self) -> impl Trait` - Returns an iterator that visits the shadows, midtones, and highlights
- `fn all_sections_mut(self: & mut Self) -> impl Trait` - Applies the given mutating function to the shadows, midtones, and

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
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



## bevy_render::view::ColorGradingGlobal

*Struct*

Filmic color grading values applied to the image as a whole (as opposed to
individual sections, like shadows and highlights).

**Fields:**
- `exposure: f32` - Exposure value (EV) offset, measured in stops.
- `temperature: f32` - An adjustment made to the [CIE 1931] chromaticity *x* value.
- `tint: f32` - An adjustment made to the [CIE 1931] chromaticity *y* value.
- `hue: f32` - An adjustment to the [hue], in radians.
- `post_saturation: f32` - Saturation adjustment applied after tonemapping.
- `midtones_range: core::ops::Range<f32>` - The luminance (brightness) ranges that are considered part of the

**Trait Implementations:**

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
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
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
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_render::view::ColorGradingSection

*Struct*

A section of color grading values that can be selectively applied to
shadows, midtones, and highlights.

**Fields:**
- `saturation: f32` - Values below 1.0 desaturate, with a value of 0.0 resulting in a grayscale image
- `contrast: f32` - Adjusts the range of colors.
- `gamma: f32` - A nonlinear luminance adjustment, mainly affecting the high end of the
- `gain: f32` - A linear luminance adjustment, mainly affecting the middle part of the
- `lift: f32` - A fixed luminance adjustment, mainly affecting the lower part of the

**Traits:** Copy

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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_render::view::ColorGradingUniform

*Struct*

The [`ColorGrading`] structure, packed into the most efficient form for the
GPU.

**Fields:**
- `balance: bevy_math::Mat3`
- `saturation: bevy_math::Vec3`
- `contrast: bevy_math::Vec3`
- `gamma: bevy_math::Vec3`
- `gain: bevy_math::Vec3`
- `lift: bevy_math::Vec3`
- `midtone_range: bevy_math::Vec2`
- `exposure: f32`
- `hue: f32`
- `post_saturation: f32`

**Traits:** Copy, ShaderSize

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`
- **From**
  - `fn from(component: ColorGrading) -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`



## bevy_render::view::CreatePostProcessBindGroup

*Trait*



## bevy_render::view::DebandDither

*Enum*

Enables a debanding shader that applies dithering to mitigate color banding in the final image for a given [`Camera`] entity.

**Variants:**
- `Disabled`
- `Enabled`

**Traits:** SyncComponent, Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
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
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **ExtractComponent**
  - `fn extract_component(item: bevy_ecs::query::QueryItem<<Self as >::QueryData>) -> ::core::option::Option<<Self as >::Out>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_render::view::ExtractedView

*Struct*

Describes a view in the render world.

Each entity in the main world can potentially extract to multiple views,
each of which have a [`RetainedViewEntity::subview_index`].
For instance, point lights with shadows extract to 6 subviews,
one for each side of the shadow cubemap.
[`Camera3d`](bevy_camera::Camera3d) extracts into a [`ExtractedView`]
and [`ExtractedCamera`] component.

**Fields:**
- `retained_view_entity: RetainedViewEntity` - The entity in the main world corresponding to this render world view.
- `clip_from_view: bevy_math::Mat4` - Typically a column-major right-handed projection matrix, one of either:
- `world_from_view: bevy_transform::components::GlobalTransform`
- `clip_from_world: Option<bevy_math::Mat4>`
- `target_format: wgpu::TextureFormat` - The [`TextureFormat`] this view will render to. Note that this may diverge from
- `viewport: bevy_math::UVec4`
- `color_grading: ColorGrading`
- `invert_culling: bool` - Whether to switch culling mode so that materials that request backface

**Methods:**

- `fn rangefinder3d(self: &Self) -> ViewRangefinder3d` - Creates a 3D rangefinder for a view

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::view::Msaa

*Enum*

Component for configuring the number of samples for [Multi-Sample Anti-Aliasing](https://en.wikipedia.org/wiki/Multisample_anti-aliasing)
for a [`Camera`].

Defaults to 4 samples. A higher number of samples results in smoother edges.

Some advanced rendering features may require that MSAA is disabled.

Note that the web currently only supports 1 or 4 samples.

**Variants:**
- `Off`
- `Sample2`
- `Sample4`
- `Sample8`

**Methods:**

- `fn samples(self: &Self) -> u32`
- `fn from_samples(samples: u32) -> Self`

**Traits:** Eq, SyncComponent, Copy

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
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
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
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
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **ExtractComponent**
  - `fn extract_component(item: bevy_ecs::query::QueryItem<<Self as >::QueryData>) -> ::core::option::Option<<Self as >::Out>`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::view::NoIndirectDrawing

*Struct*

Add this component to a camera to disable *indirect mode*.

Indirect mode, automatically enabled on supported hardware, allows Bevy to
offload transform and cull operations to the GPU, reducing CPU overhead.
Doing this, however, reduces the amount of control that your app has over
instancing decisions. In certain circumstances, you may want to disable
indirect drawing so that your app can manually instance meshes as it sees
fit. See the `custom_shader_instancing` example.

The vast majority of applications will not need to use this component, as it
generally reduces rendering performance.

Note: This component should only be added when initially spawning a camera. Adding
or removing after spawn can result in unspecified behavior.

**Unit Struct**

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::view::PostProcessBindGroupCache

*Struct*

Caches the bind groups for each main textures used when making a post processing effect

**Methods:**

- `fn new<F>(view_target: &ViewTarget, create_bind_group: F) -> Self` - Creates the bind group for both main textures used in post processing effects
- `fn should_update(self: &Self, view_target: &ViewTarget) -> bool` - Determines if the bind groups need to be updated based on the main textures id
- `fn update<F>(self: & mut Self, view_target: &ViewTarget, builder: PostProcessBindGroupCacheBuilder<F>)` - Updates the bind group associated with each main textures
- `fn get_current_bind_group(self: &Self, texture: &TextureView) -> &BindGroup` - Gets the bind group associated with the current main texture



## bevy_render::view::PostProcessBindGroupCacheBuilder

*Struct*

Used to create a [`PostProcessBindGroupCache`]

**Generic Parameters:**
- F

**Methods:**

- `fn new(create_bind_group: F) -> Self` - Initializes the [`PostProcessBindGroupCacheBuilder`]
- `fn generate_bind_groups(self: &Self, view_target: &ViewTarget) -> PostProcessBindGroupCache` - Generates the bind group cache based on the `Self::create_bind_group` closure



## bevy_render::view::PostProcessWrite

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `source: &'a crate::TextureView`
- `source_texture: &'a crate::Texture`
- `destination: &'a crate::TextureView`
- `destination_texture: &'a crate::Texture`



## bevy_render::view::RenderShadowLodOrigin

*Struct*

A resource, part of the render world, that stores the resolved origin for
LOD selection for shadow maps of point and spot lights.

**Tuple Struct**: `(bevy_math::Vec3)`

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::view::RetainedViewEntity

*Struct*

An identifier for a view that is stable across frames.

We can't use [`Entity`] for this because render world entities aren't
stable, and we can't use just [`MainEntity`] because some main world views
extract to multiple render world views. For example, a directional light
extracts to one render world view per cascade, and a point light extracts to
one render world view per cubemap face. So we pair the main entity with an
*auxiliary entity* and a *subview index*, which *together* uniquely identify
a view in the render world in a way that's stable from frame to frame.

**Fields:**
- `main_entity: crate::sync_world::MainEntity` - The main entity that this view corresponds to.
- `auxiliary_entity: Option<crate::sync_world::MainEntity>` - Another entity associated with the view entity.
- `subview_index: u32` - The index of the view corresponding to the entity.

**Methods:**

- `fn new(main_entity: MainEntity, auxiliary_entity: Option<MainEntity>, subview_index: u32) -> Self` - Creates a new [`RetainedViewEntity`] from the given main world entity,

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_render::view::Tonemapping

*Enum*

Optionally enables a tonemapping shader that attempts to map linear input stimulus into a perceptually uniform image for a given [`Camera`] entity.

The tonemapping pass lives in `bevy_core_pipeline`. The type is defined in
`bevy_render` so render-world code can read it.

**Variants:**
- `None` - Bypass tonemapping. No color grading, exposure, or dither applies.
- `Linear` - Identity tone curve. [`ColorGrading`], exposure, and [`DebandDither`]
- `Reinhard` - Suffers from lots hue shifting, brights don't desaturate naturally.
- `ReinhardLuminance` - Suffers from hue shifting. Brights don't desaturate much at all across the spectrum.
- `AcesFitted` - Same base implementation that Godot 4.0 uses for Tonemap ACES.
- `AgX` - By Troy Sobotka
- `SomewhatBoringDisplayTransform` - By Tomasz Stachowiak
- `TonyMcMapface` - Current Bevy default.
- `BlenderFilmic` - Default Filmic Display Transform from blender.
- `KhronosPbrNeutral` - Despite its name, it is not considered to be neutral.

**Methods:**

- `fn is_enabled(self: &Self) -> bool`

**Traits:** SyncComponent, Eq, Copy

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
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
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **ExtractComponent**
  - `fn extract_component(item: bevy_ecs::query::QueryItem<<Self as >::QueryData>) -> ::core::option::Option<<Self as >::Out>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::view::ViewDepthStencilTexture

*Struct*

**Fields:**
- `attachment: crate::DepthStencilAttachment`

**Methods:**

- `fn new(texture: CachedTexture, depth_clear_value: Option<f32>, stencil_clear_value: Option<u32>) -> Self`
- `fn texture(self: &Self) -> &Texture`
- `fn get_attachment(self: &Self, store: StoreOp) -> RenderPassDepthStencilAttachment`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::view::ViewPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



## bevy_render::view::ViewTarget

*Struct*

**Methods:**

- `fn get_color_attachment(self: &Self) -> RenderPassColorAttachment` - Retrieve this target's main texture's color attachment.
- `fn get_unsampled_color_attachment(self: &Self) -> RenderPassColorAttachment` - Retrieve this target's "unsampled" main texture's color attachment.
- `fn main_texture(self: &Self) -> &Texture` - The "main" unsampled texture.
- `fn main_texture_other(self: &Self) -> &Texture` - The _other_ "main" unsampled texture.
- `fn main_texture_view(self: &Self) -> &TextureView` - The "main" unsampled texture.
- `fn main_texture_other_view(self: &Self) -> &TextureView` - The _other_ "main" unsampled texture view.
- `fn sampled_main_texture(self: &Self) -> Option<&Texture>` - The "main" sampled texture.
- `fn sampled_main_texture_view(self: &Self) -> Option<&TextureView>` - The "main" sampled texture view.
- `fn main_texture_format(self: &Self) -> TextureFormat` - Currently bevy's main texture format can be:
- `fn out_texture(self: &Self) -> Option<&TextureView>` - The final texture this view will render to.
- `fn out_texture_color_attachment(self: &Self, clear_color: Option<LinearRgba>) -> Option<RenderPassColorAttachment>` - The final texture this view will render to, as a color attachment.
- `fn needs_present(self: &Self) -> bool` - Whether the final texture this view will render to needs to be presented.
- `fn out_texture_view_format(self: &Self) -> Option<TextureFormat>` - The format of the final texture this view will render to, if any.
- `fn post_process_write(self: &Self) -> PostProcessWrite` - This will start a new "post process write", which assumes that the caller

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::view::ViewTargetAttachments

*Struct*

Contains [`OutputColorAttachment`] used for each target present on any view in the current
frame, after being prepared by [`prepare_view_attachments`]. Users that want to override
the default output color attachment for a specific target can do so by adding a
[`OutputColorAttachment`] to this resource before [`prepare_view_targets`] is called.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::view::ViewUniform

*Struct*

**Fields:**
- `clip_from_world: bevy_math::Mat4`
- `unjittered_clip_from_world: bevy_math::Mat4`
- `world_from_clip: bevy_math::Mat4`
- `world_from_view: bevy_math::Mat4`
- `view_from_world: bevy_math::Mat4`
- `clip_from_view: bevy_math::Mat4` - Typically a column-major right-handed projection matrix, one of either:
- `view_from_clip: bevy_math::Mat4`
- `world_position: bevy_math::Vec3`
- `exposure: f32`
- `viewport: bevy_math::Vec4`
- `main_pass_viewport: bevy_math::Vec4`
- `frustum: [bevy_math::Vec4; 6]` - 6 world-space half spaces (normal: vec3, distance: f32) ordered left, right, top, bottom, near, far.
- `lod_view_world_position: bevy_math::Vec3` - The world-space position of the camera used to resolve visibility
- `color_grading: ColorGradingUniform`
- `mip_bias: f32`
- `frame_count: u32`

**Traits:** ShaderSize

**Trait Implementations:**

- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut encase::private::Writer<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut encase::private::Reader<B>)`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut encase::private::Reader<B>) -> Self`



## bevy_render::view::ViewUniformOffset

*Struct*

**Fields:**
- `offset: u32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::view::ViewUniforms

*Struct*

**Fields:**
- `uniforms: crate::DynamicUniformBuffer<ViewUniform>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`



## bevy_render::view::cleanup_view_targets_for_resize

*Function*

```rust
fn cleanup_view_targets_for_resize(commands: Commands, windows: Query<(crate::sync_world::MainEntity, &ExtractedWindow)>, cameras: Query<(Entity, &crate::ExtractedCamera), With<ViewTarget>>)
```



## bevy_render::view::clear_view_attachments

*Function*

Clears the view target [`OutputColorAttachment`]s.

```rust
fn clear_view_attachments(view_target_attachments: ResMut<ViewTargetAttachments>)
```



## Module: composition

Resolution of per-camera [`CompositingSpace`] requests.

Cameras that render to the same target share main textures when their
settings match, and composite over each other in that texture. Later
passes need to know how the texture is encoded, so the whole stack has to
agree on one compositing space. This module picks that space each frame
and stores it in each view's [`ResolvedCompositingSpace`].



## bevy_render::view::prepare_view_attachments

*Function*

Prepares the view target [`OutputColorAttachment`] for each view in the current frame.

```rust
fn prepare_view_attachments(images: Res<crate::render_asset::RenderAssets<crate::GpuImage>>, manual_texture_views: Res<crate::ManualTextureViews>, cameras: Query<&crate::ExtractedCamera>, view_target_attachments: ResMut<ViewTargetAttachments>, windows: Query<(crate::sync_world::MainEntity, &ExtractedWindow)>)
```



## bevy_render::view::prepare_view_targets

*Function*

```rust
fn prepare_view_targets(commands: Commands, clear_color_global: Res<bevy_camera::ClearColor>, render_device: Res<crate::RenderDevice>, texture_cache: ResMut<crate::TextureCache>, cameras: Query<(Entity, &crate::ExtractedCamera, &ExtractedView, &bevy_camera::CameraMainTextureUsages, &Msaa, Option<&ResolvedCompositingSpace>)>, view_target_attachments: Res<ViewTargetAttachments>, main_texture_atomics: Local<bevy_platform::collections::HashMap<(Option<bevy_camera::NormalizedRenderTarget>, wgpu::TextureUsages, wgpu::TextureFormat, Msaa), alloc::sync::Weak<core::AtomicUsize>>>)
```



## bevy_render::view::prepare_view_uniforms

*Function*

```rust
fn prepare_view_uniforms(commands: Commands, render_device: Res<crate::RenderDevice>, render_queue: Res<crate::RenderQueue>, view_uniforms: ResMut<ViewUniforms>, views: Query<(Entity, Option<&crate::ExtractedCamera>, &ExtractedView, Option<&bevy_camera::primitives::Frustum>, Option<&crate::TemporalJitter>, Option<&crate::MipBias>, Option<&bevy_camera::MainPassResolutionOverride>)>, frame_count: Res<bevy_diagnostic::FrameCount>, shadow_lod_origin: Option<Res<RenderShadowLodOrigin>>)
```



## bevy_render::view::texture_format_from_code

*Function*

Decode a 5-bit code back into a [`TextureFormat`].

Inverse of [`texture_format_to_code`].

```rust
fn texture_format_from_code(code: u8) -> Option<wgpu::TextureFormat>
```



## bevy_render::view::texture_format_to_code

*Function*

Encode a [`TextureFormat`] as a 5-bit code for use in pipeline key bitfields.

Covers all WebGPU renderable and blendable texture formats. Some of them need optional features.
See <https://gpuweb.github.io/gpuweb/#plain-color-formats>.

```rust
fn texture_format_to_code(format: wgpu::TextureFormat) -> Option<u8>
```



## Module: visibility



## Module: window



