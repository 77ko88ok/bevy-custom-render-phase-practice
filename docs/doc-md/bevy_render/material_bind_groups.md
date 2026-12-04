**bevy_render > material_bind_groups**

# Module: material_bind_groups

## Contents

**Structs**

- [`FallbackBindlessResources`](#fallbackbindlessresources) - Dummy instances of various resources that we fill unused slots in binding
- [`FallbackBuffer`](#fallbackbuffer) - A dummy buffer that substitutes for a shader buffer if that shader buffer
- [`MaterialBindGroupAllocators`](#materialbindgroupallocators) - A resource that places materials into bind groups and tracks their
- [`MaterialBindGroupBindlessAllocator`](#materialbindgroupbindlessallocator) - The allocator that places bindless materials into bind groups and tracks
- [`MaterialBindGroupIndex`](#materialbindgroupindex) - The index of each material bind group.
- [`MaterialBindGroupNonBindlessAllocator`](#materialbindgroupnonbindlessallocator) - The allocator that stores bind groups for non-bindless materials.
- [`MaterialBindGroupPlugin`](#materialbindgroupplugin) - A [`Plugin`] that provides the material bind group allocator.
- [`MaterialBindGroupSlot`](#materialbindgroupslot) - The index of the slot containing material data within each material bind
- [`MaterialBindingId`](#materialbindingid) - The location of a material (either bindless or non-bindless) within the
- [`MaterialBindlessSlab`](#materialbindlessslab) - A single bind group and the bookkeeping necessary to allocate into it.
- [`MaterialSlab`](#materialslab) - The public interface to a slab, which represents a single bind group.
- [`RenderMaterialBindings`](#rendermaterialbindings) - A resource that maps each untyped material ID to its binding.

**Enums**

- [`MaterialBindGroupAllocator`](#materialbindgroupallocator) - The allocator that manages a specific material.

**Functions**

- [`material_uses_bindless_resources`](#material_uses_bindless_resources) - Returns true if the material will *actually* use bindless resources or false
- [`prepare_material_bind_groups`](#prepare_material_bind_groups) - Creates and/or recreates any bind groups that contain materials that were
- [`write_material_bind_group_buffers`](#write_material_bind_group_buffers) - Uploads the contents of all buffers that the [`MaterialBindGroupAllocator`]

---

## bevy_render::material_bind_groups::FallbackBindlessResources

*Struct*

Dummy instances of various resources that we fill unused slots in binding
arrays with.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::material_bind_groups::FallbackBuffer

*Struct*

A dummy buffer that substitutes for a shader buffer if that shader buffer
points to an invalid buffer.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::material_bind_groups::MaterialBindGroupAllocator

*Enum*

The allocator that manages a specific material.

**Variants:**
- `Bindless(Box<MaterialBindGroupBindlessAllocator>)` - The allocator used when the material is bindless.
- `NonBindless(Box<MaterialBindGroupNonBindlessAllocator>)` - The allocator used when the material is non-bindless.

**Methods:**

- `fn new(render_device: &RenderDevice, label: &'static str, bindless_descriptor: Option<BindlessDescriptor>, bind_group_layout: BindGroupLayoutDescriptor, slab_capacity: Option<BindlessSlabResourceLimit>) -> MaterialBindGroupAllocator` - Creates a new [`MaterialBindGroupAllocator`] managing the data for a
- `fn get(self: &Self, group: MaterialBindGroupIndex) -> Option<MaterialSlab>` - Returns the slab with the given index, if one exists.
- `fn allocate_unprepared(self: & mut Self, unprepared_bind_group: & mut BindGroupBuilder, bind_group_layout: &BindGroupLayoutDescriptor) -> MaterialBindingId` - Allocates the resources within a [`BindGroupBuilder`] and returns the
- `fn allocate_prepared(self: & mut Self, prepared_bind_group: PreparedBindGroup, bind_group_layout: BindGroupLayoutDescriptor) -> MaterialBindingId` - Places a pre-prepared bind group into a slab.
- `fn free(self: & mut Self, material_binding_id: MaterialBindingId)` - Deallocates the material with the given binding ID.
- `fn try_update_data(self: & mut Self, existing_binding_id: MaterialBindingId, unprepared_bind_group: & mut BindGroupBuilder) -> bool` - Attempts to replace the given `existing_binding_id` with a new material,
- `fn prepare_bind_groups(self: & mut Self, render_device: &RenderDevice, pipeline_cache: &PipelineCache, fallback_bindless_resources: &FallbackBindlessResources, fallback_image: &FallbackImage, fallback_buffer: &FallbackBuffer, shader_buffer_assets: &RenderAssets<GpuShaderBuffer>, changed_shader_buffers: &RenderChangedShaderBuffers)` - Recreates any bind groups corresponding to slabs that have been modified
- `fn write_buffers(self: & mut Self, render_device: &RenderDevice, render_queue: &RenderQueue)` - Uploads the contents of all buffers that this
- `fn slab_count(self: &Self) -> usize` - Get number of allocated slabs for bindless material, returns 0 if it is
- `fn slabs_size(self: &Self) -> usize` - Get total size of slabs allocated for bindless material, returns 0 if it is
- `fn allocations(self: &Self) -> u64` - Get number of bindless material allocations in slabs, returns 0 if it is



## bevy_render::material_bind_groups::MaterialBindGroupAllocators

*Struct*

A resource that places materials into bind groups and tracks their
resources.

Internally, Bevy has separate allocators for bindless and non-bindless
materials. This resource provides a common interface to the specific
allocator in use.

**Tuple Struct**: `()`

**Methods:**

- `fn add<M>(self: & mut Self, render_device: &RenderDevice)` - Adds a new [`MaterialBindGroupAllocator`] to this resource to manage

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::material_bind_groups::MaterialBindGroupBindlessAllocator

*Struct*

The allocator that places bindless materials into bind groups and tracks
their resources.



## bevy_render::material_bind_groups::MaterialBindGroupIndex

*Struct*

The index of each material bind group.

In bindless mode, each bind group contains multiple materials. In
non-bindless mode, each bind group contains only one material.

**Tuple Struct**: `(u32)`

**Traits:** Copy, Zeroable, Eq, Pod

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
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
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **From**
  - `fn from(value: u32) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_render::material_bind_groups::MaterialBindGroupNonBindlessAllocator

*Struct*

The allocator that stores bind groups for non-bindless materials.



## bevy_render::material_bind_groups::MaterialBindGroupPlugin

*Struct*

A [`Plugin`] that provides the material bind group allocator.

The material bind group allocator is infrastructure for bindless resources.
It packs multiple materials into a small number of bind groups, allowing
Bevy to render large parts of the scene with a small number of drawcalls.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_render::material_bind_groups::MaterialBindGroupSlot

*Struct*

The index of the slot containing material data within each material bind
group.

In bindless mode, this slot is needed to locate the material data in each
bind group, since multiple materials are packed into a single slab. In
non-bindless mode, this slot is always 0.

**Tuple Struct**: `(u32)`

**Traits:** Copy, Zeroable, Pod

**Trait Implementations:**

- **From**
  - `fn from(value: u32) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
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
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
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



## bevy_render::material_bind_groups::MaterialBindingId

*Struct*

The location of a material (either bindless or non-bindless) within the
slabs.

**Fields:**
- `group: MaterialBindGroupIndex` - The index of the bind group (slab) where the GPU data is located.
- `slot: MaterialBindGroupSlot` - The slot within that bind group.

**Traits:** Copy, Zeroable, Pod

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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_render::material_bind_groups::MaterialBindlessSlab

*Struct*

A single bind group and the bookkeeping necessary to allocate into it.



## bevy_render::material_bind_groups::MaterialSlab

*Struct*

The public interface to a slab, which represents a single bind group.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn bind_group(self: &Self) -> Option<&'a BindGroup>` - Returns the [`BindGroup`] corresponding to this slab, if it's been



## bevy_render::material_bind_groups::RenderMaterialBindings

*Struct*

A resource that maps each untyped material ID to its binding.

This duplicates information in `RenderAssets<M>`, but it doesn't have the
`M` type parameter, so it can be used in untyped contexts like
`collect_meshes_for_gpu_building`.

**Methods:**

- `fn prepare_material<M>(self: & mut Self, material: &M, material_id: AssetId<M>, material_param: & mut SystemParamItem<<M as >::Param>, material_layout: &BindGroupLayoutDescriptor, bind_group_allocators: & mut MaterialBindGroupAllocators, render_device: &RenderDevice, pipeline_cache: &PipelineCache, fallback_buffer: &FallbackBuffer, shader_buffer_assets: &RenderAssets<GpuShaderBuffer>) -> Result<MaterialBindingId, PrepareAssetError<M>>` - Prepares a material asset for the render world.
- `fn unload_material<M>(self: & mut Self, source_asset: AssetId<M>, bind_group_allocators: & mut MaterialBindGroupAllocators)` - Removes a material asset from the render world.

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



## bevy_render::material_bind_groups::material_uses_bindless_resources

*Function*

Returns true if the material will *actually* use bindless resources or false
if it won't.

This takes the platform support (or lack thereof) for bindless resources
into account.

```rust
fn material_uses_bindless_resources<M>(render_device: &crate::RenderDevice) -> bool
```



## bevy_render::material_bind_groups::prepare_material_bind_groups

*Function*

Creates and/or recreates any bind groups that contain materials that were
modified this frame.

```rust
fn prepare_material_bind_groups(allocators: bevy_ecs::ResMut<MaterialBindGroupAllocators>, render_device: bevy_ecs::Res<crate::RenderDevice>, pipeline_cache: bevy_ecs::Res<crate::PipelineCache>, fallback_image: bevy_ecs::Res<crate::texture::FallbackImage>, fallback_buffer: bevy_ecs::Res<FallbackBuffer>, fallback_resources: bevy_ecs::Res<FallbackBindlessResources>, shader_buffer_assets: bevy_ecs::Res<crate::render_asset::RenderAssets<crate::GpuShaderBuffer>>, changed_shader_buffers: bevy_ecs::Res<crate::RenderChangedShaderBuffers>)
```



## bevy_render::material_bind_groups::write_material_bind_group_buffers

*Function*

Uploads the contents of all buffers that the [`MaterialBindGroupAllocator`]
manages to the GPU.

Non-bindless allocators don't currently manage any buffers, so this method
only has an effect for bindless allocators.

```rust
fn write_material_bind_group_buffers(allocators: bevy_ecs::ResMut<MaterialBindGroupAllocators>, render_device: bevy_ecs::Res<crate::RenderDevice>, render_queue: bevy_ecs::Res<crate::RenderQueue>)
```



