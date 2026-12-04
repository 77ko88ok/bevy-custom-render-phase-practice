**bevy_render > render_resource > gpu_array_buffer**

# Module: render_resource::gpu_array_buffer

## Contents

**Structs**

- [`GpuArrayBufferIndex`](#gpuarraybufferindex) - An index into a [`GpuArrayBuffer`] for a given element.

**Enums**

- [`GpuArrayBuffer`](#gpuarraybuffer) - Stores an array of elements to be transferred to the GPU and made accessible to shaders as a read-only array.

**Traits**

- [`GpuArrayBufferable`](#gpuarraybufferable) - Trait for types able to go in a [`GpuArrayBuffer`].

---

## bevy_render::render_resource::gpu_array_buffer::GpuArrayBuffer

*Enum*

Stores an array of elements to be transferred to the GPU and made accessible to shaders as a read-only array.

On platforms that support storage buffers, this is equivalent to
[`BufferVec<T>`]. Otherwise, this falls back to a dynamic offset
uniform buffer with the largest array of T that fits within a uniform buffer
binding (within reasonable limits).

Other options for storing GPU-accessible data are:
* [`BufferVec`]
* [`DynamicStorageBuffer`](crate::render_resource::DynamicStorageBuffer)
* [`DynamicUniformBuffer`](crate::render_resource::DynamicUniformBuffer)
* [`RawBufferVec`](crate::render_resource::RawBufferVec)
* [`StorageBuffer`](crate::render_resource::StorageBuffer)
* [`Texture`](crate::render_resource::Texture)
* [`UniformBuffer`](crate::render_resource::UniformBuffer)

**Generic Parameters:**
- T

**Variants:**
- `Uniform(crate::render_resource::batched_uniform_buffer::BatchedUniformBuffer<T>)`
- `Storage(super::BufferVec<T>)`

**Methods:**

- `fn new(limits: &Limits) -> Self`
- `fn clear(self: & mut Self)`
- `fn push(self: & mut Self, value: T) -> GpuArrayBufferIndex<T>`
- `fn write_buffer(self: & mut Self, device: &RenderDevice, queue: &RenderQueue)`
- `fn binding_layout(limits: &Limits) -> BindGroupLayoutEntryBuilder`
- `fn binding(self: &Self) -> Option<BindingResource>`
- `fn batch_size(limits: &Limits) -> Option<u32>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::render_resource::gpu_array_buffer::GpuArrayBufferIndex

*Struct*

An index into a [`GpuArrayBuffer`] for a given element.

**Generic Parameters:**
- T

**Fields:**
- `index: u32` - The index to use in a shader into the array.
- `dynamic_offset: Option<nonmax::NonMaxU32>` - The dynamic offset to use when setting the bind group in a pass.
- `element_type: core::marker::PhantomData<T>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::render_resource::gpu_array_buffer::GpuArrayBufferable

*Trait*

Trait for types able to go in a [`GpuArrayBuffer`].



