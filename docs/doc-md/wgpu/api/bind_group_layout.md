**wgpu > api > bind_group_layout**

# Module: api::bind_group_layout

## Contents

**Structs**

- [`BindGroupLayout`](#bindgrouplayout) - Handle to a binding group layout.
- [`BindGroupLayoutDescriptor`](#bindgrouplayoutdescriptor) - Describes a [`BindGroupLayout`].

---

## wgpu::api::bind_group_layout::BindGroupLayout

*Struct*

Handle to a binding group layout.

A `BindGroupLayout` is a handle to the GPU-side layout of a binding group. It can be used to
create a [`BindGroupDescriptor`] object, which in turn can be used to create a [`BindGroup`]
object with [`Device::create_bind_group`]. A series of `BindGroupLayout`s can also be used to
create a [`PipelineLayoutDescriptor`], which can be used to create a [`PipelineLayout`].

It can be created with [`Device::create_bind_group_layout`].

Corresponds to [WebGPU `GPUBindGroupLayout`](
https://gpuweb.github.io/gpuweb/#gpubindgrouplayout).

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`



## wgpu::api::bind_group_layout::BindGroupLayoutDescriptor

*Struct*

Describes a [`BindGroupLayout`].

For use with [`Device::create_bind_group_layout`].

Corresponds to [WebGPU `GPUBindGroupLayoutDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpubindgrouplayoutdescriptor).

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the bind group layout. This will show up in graphics debuggers for easy identification.
- `entries: &'a [BindGroupLayoutEntry]` - Array of entries in this BindGroupLayout

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



