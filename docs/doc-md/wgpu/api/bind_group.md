**wgpu > api > bind_group**

# Module: api::bind_group

## Contents

**Structs**

- [`BindGroup`](#bindgroup) - Handle to a binding group.
- [`BindGroupDescriptor`](#bindgroupdescriptor) - Describes a group of bindings and the resources to be bound.
- [`BindGroupEntry`](#bindgroupentry) - An element of a [`BindGroupDescriptor`], consisting of a bindable resource
- [`BufferBinding`](#bufferbinding) - Describes the segment of a buffer to bind.

**Enums**

- [`BindingResource`](#bindingresource) - Resource to be bound by a [`BindGroup`] for use with a pipeline.

---

## wgpu::api::bind_group::BindGroup

*Struct*

Handle to a binding group.

A `BindGroup` represents the set of resources bound to the bindings described by a
[`BindGroupLayout`]. It can be created with [`Device::create_bind_group`]. A `BindGroup` can
be bound to a particular [`RenderPass`] with [`RenderPass::set_bind_group`], or to a
[`ComputePass`] with [`ComputePass::set_bind_group`].

Corresponds to [WebGPU `GPUBindGroup`](https://gpuweb.github.io/gpuweb/#gpubindgroup).

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## wgpu::api::bind_group::BindGroupDescriptor

*Struct*

Describes a group of bindings and the resources to be bound.

For use with [`Device::create_bind_group`].

Corresponds to [WebGPU `GPUBindGroupDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpubindgroupdescriptor).

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the bind group. This will show up in graphics debuggers for easy identification.
- `layout: &'a BindGroupLayout` - The [`BindGroupLayout`] that corresponds to this bind group.
- `entries: &'a [BindGroupEntry<'a>]` - The resources to bind to this bind group.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::bind_group::BindGroupEntry

*Struct*

An element of a [`BindGroupDescriptor`], consisting of a bindable resource
and the slot to bind it to.

Corresponds to [WebGPU `GPUBindGroupEntry`](
https://gpuweb.github.io/gpuweb/#dictdef-gpubindgroupentry).

**Generic Parameters:**
- 'a

**Fields:**
- `binding: u32` - Slot for which binding provides resource. Corresponds to an entry of the same
- `resource: BindingResource<'a>` - Resource to attach to the binding

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::bind_group::BindingResource

*Enum*

Resource to be bound by a [`BindGroup`] for use with a pipeline.

The pipeline’s [`BindGroupLayout`] must contain a matching [`BindingType`].

Corresponds to [WebGPU `GPUBindingResource`](
https://gpuweb.github.io/gpuweb/#typedefdef-gpubindingresource).

**Generic Parameters:**
- 'a

**Variants:**
- `Buffer(BufferBinding<'a>)` - Binding is backed by a buffer.
- `BufferArray(&'a [BufferBinding<'a>])` - Binding is backed by an array of buffers.
- `Sampler(&'a Sampler)` - Binding is a sampler.
- `SamplerArray(&'a [&'a Sampler])` - Binding is backed by an array of samplers.
- `TextureView(&'a TextureView)` - Binding is backed by a texture.
- `TextureViewArray(&'a [&'a TextureView])` - Binding is backed by an array of textures.
- `AccelerationStructure(&'a Tlas)` - Binding is backed by a top level acceleration structure
- `AccelerationStructureArray(&'a [&'a Tlas])` - Binding is backed by an array of top level acceleration structures.
- `ExternalTexture(&'a ExternalTexture)` - Binding is backed by an external texture.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(value: BufferSlice<'a>) -> Result<Self, <Self as >::Error>` - Convert a [`BufferSlice`] to an equivalent [`BindingResource::Buffer`],
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::bind_group::BufferBinding

*Struct*

Describes the segment of a buffer to bind.

Corresponds to [WebGPU `GPUBufferBinding`](
https://gpuweb.github.io/gpuweb/#dictdef-gpubufferbinding).

**Generic Parameters:**
- 'a

**Fields:**
- `buffer: &'a Buffer` - The buffer to bind.
- `offset: BufferAddress` - Base offset of the buffer, in bytes.
- `size: Option<BufferSize>` - Size of the binding in bytes, or `None` for using the rest of the buffer.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryFrom**
  - `fn try_from(value: BufferSlice<'a>) -> Result<Self, <Self as >::Error>` - Convert a [`BufferSlice`] to an equivalent [`BufferBinding`],
- **Clone**
  - `fn clone(self: &Self) -> Self`



