**bevy_render > storage**

# Module: storage

## Contents

**Structs**

- [`GpuShaderBuffer`](#gpushaderbuffer) - A storage buffer that is prepared as a [`RenderAsset`] and uploaded to the GPU.
- [`RenderChangedShaderBuffers`](#renderchangedshaderbuffers) - A render-world resource that stores the IDs of [`ShaderBuffer`]s that have
- [`ShaderBuffer`](#shaderbuffer) - A storage buffer that is prepared as a [`RenderAsset`] and uploaded to the GPU.
- [`StoragePlugin`](#storageplugin) - Adds a [`ShaderBuffer`] as an asset that is extracted and uploaded to the

**Enums**

- [`ShaderBufferData`](#shaderbufferdata) - Optional data used to initialize a [`ShaderBuffer`].

---

## bevy_render::storage::GpuShaderBuffer

*Struct*

A storage buffer that is prepared as a [`RenderAsset`] and uploaded to the GPU.

**Fields:**
- `buffer: crate::Buffer` - The raw GPU buffer.
- `label: alloc::borrow::Cow<'static, str>` - A debugging label to identify the buffer.
- `buffer_usage: crate::BufferUsages` - The allowable render usages of the buffer.
- `had_data: bool` - Whether the buffer contains data that must be preserved.

**Trait Implementations:**

- **RenderAsset**
  - `fn asset_usage(source_asset: &<Self as >::SourceAsset) -> RenderAssetUsages`
  - `fn take_gpu_data(source: & mut <Self as >::SourceAsset, previous_gpu_asset: Option<&Self>) -> Result<<Self as >::SourceAsset, AssetExtractionError>`
  - `fn prepare_asset(source_asset: <Self as >::SourceAsset, asset_id: AssetId<<Self as >::SourceAsset>, (render_device, render_queue, changed_shader_buffers): & mut SystemParamItem<<Self as >::Param>, previous_asset: Option<&Self>) -> Result<Self, PrepareAssetError<<Self as >::SourceAsset>>`



## bevy_render::storage::RenderChangedShaderBuffers

*Struct*

A render-world resource that stores the IDs of [`ShaderBuffer`]s that have
been updated to point at a different buffer.

The raw underlying buffer that a [`ShaderBuffer`] points to may change from
frame to frame. This will happen, for example, if the buffer represents a
CPU-managed vector that might grow. When this happens, the material bind
group allocator must invalidate any cached bind groups that referred to the
old buffer. This resource tracks those modified buffers to enable this
invalidation to happen.

Note that a [`ShaderBuffer`] will only be in this set if the *identity* of
the buffer that it wraps changed. If only the *contents* of the buffer
changed since last frame, then bind groups don't need to be updated, and the
shader buffer won't be present in this set.

**Tuple Struct**: `(bevy_platform::collections::HashSet<bevy_asset::AssetId<ShaderBuffer>>)`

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



## bevy_render::storage::ShaderBuffer

*Struct*

A storage buffer that is prepared as a [`RenderAsset`] and uploaded to the GPU.

This buffer primarily exists in order to be embedded into a material that
implements the [`bevy_render_macros::AsBindGroup`] trait. Compared to
embedding a raw [`Buffer`], [`ShaderBuffer`] has the advantage that the
buffer can be resized without regenerating the materials that embed it.

**Fields:**
- `data: ShaderBufferData` - Optional data used to initialize the buffer, as well as the buffer's size.
- `label: alloc::borrow::Cow<'static, str>` - A label that can be used to identify this buffer in a debugger.
- `buffer_usage: crate::BufferUsages` - How this buffer can legally be used.
- `asset_usage: bevy_asset::RenderAssetUsages` - The asset usage of the storage buffer.
- `copy_on_resize: bool` - Whether this buffer should be copied on the GPU when resized.

**Methods:**

- `fn new<T>(data: Vec<T>, asset_usage: RenderAssetUsages) -> Self` - Creates a new initialized storage buffer with the given data and asset usage, with alignment `align_of::<T>()`.
- `fn with_size(size: u64, asset_usage: RenderAssetUsages) -> Self` - Creates a new uninitialized storage buffer with the given size and asset usage.
- `fn clear(self: & mut Self)` - Clear [`Self::data`] if it is [`ShaderBufferData::Initialized`] with its capacity and buffer size reserved.
- `fn extend_from_slice<T>(self: & mut Self, values: &[T])` - Extends the data with a slice of [`bytemuck::NoUninit`].
- `fn extend<T, impl IntoIterator<Item = T>>(self: & mut Self, values: impl Trait)` - Extends the data with an iterator of [`bytemuck::NoUninit`].
- `fn cast_slice<T>(self: &Self) -> Option<&[T]>` - Casts and returns a slice of `T` of [`ShaderBufferData::Initialized`],
- `fn cast_slice_mut<T>(self: & mut Self) -> Option<& mut [T]>` - Casts and returns a mutable slice of `T` of [`ShaderBufferData::Initialized`],
- `fn resize(self: & mut Self, new_size: wgpu_types::BufferAddress)` - Resizes the CPU data and buffer to the new size.
- `fn resize_buffer(self: & mut Self, new_size: wgpu_types::BufferAddress)` - Resizes the GPU buffer to the new size.
- `fn buffer_size(self: &Self) -> wgpu_types::BufferAddress` - Returns the size of the buffer in bytes.

**Traits:** Asset

**Trait Implementations:**

- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: Vec<T>) -> Self` - Creates a new initialized storage buffer with the given data, with alignment `align_of::<T>()`.
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn to_dynamic(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>, bevy_reflect::ReflectCloneError>`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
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
- **Default**
  - `fn default() -> Self`



## bevy_render::storage::ShaderBufferData

*Enum*

Optional data used to initialize a [`ShaderBuffer`].

This also includes the buffer's size in bytes.
The buffer size must be a multiple of 4 as required by wgpu.
Zero size is allowed but can't be used as binding resource.

**Variants:**
- `Uninitialized(wgpu_types::BufferAddress)` - The buffer will be uninitialized when created and has the given size in
- `Initialized{ data: bevy_platform::collections::AlignedVec, buffer_size: wgpu_types::BufferAddress }` - The buffer will be initialized with the given data.

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Default**
  - `fn default() -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn to_dynamic(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>, bevy_reflect::ReflectCloneError>`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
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



## bevy_render::storage::StoragePlugin

*Struct*

Adds a [`ShaderBuffer`] as an asset that is extracted and uploaded to the
GPU.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



