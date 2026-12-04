**bevy_render > gpu_component_array_buffer**

# Module: gpu_component_array_buffer

## Contents

**Structs**

- [`GpuComponentArray`](#gpucomponentarray) - A resource, part of the main world, that stores the [`ShaderBuffer`] for a
- [`GpuComponentArrayBufferPlugin`](#gpucomponentarraybufferplugin)

**Traits**

- [`GpuComponentArrayBuffer`](#gpucomponentarraybuffer) - A lightweight mechanism to expose component data that may differ between

---

## bevy_render::gpu_component_array_buffer::GpuComponentArray

*Struct*

A resource, part of the main world, that stores the [`ShaderBuffer`] for a
[`GpuComponentArrayBuffer`] and maintains the mapping between entities and
entries within it.

**Generic Parameters:**
- C

**Fields:**
- `buffer: bevy_asset::Handle<crate::storage::ShaderBuffer>`

**Methods:**

- `fn new(shader_buffer_assets: & mut Assets<ShaderBuffer>) -> Self` - Creates a new [`GpuComponentArray`] and the [`ShaderBuffer`] it writes

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::gpu_component_array_buffer::GpuComponentArrayBuffer

*Trait*

A lightweight mechanism to expose component data that may differ between
mesh instances to the GPU in the form of a [`ShaderBuffer`].

**Methods:**

- `QueryData`: The query to perform to update the component data.
- `QueryFilter`: An optional filter to apply to the query.
- `Out`: The packed GPU data.
- `extract_component`: Packs the component into a form suitable for the GPU.
- `label`: Override this function to supply a custom debugging label for the
- `buffer_usage`: Override this function to provide a custom set of allowed buffer usages



## bevy_render::gpu_component_array_buffer::GpuComponentArrayBufferPlugin

*Struct*

**Generic Parameters:**
- C

**Tuple Struct**: `()`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



