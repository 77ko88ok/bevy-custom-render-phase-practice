**bevy_render > render_resource > bindless**

# Module: render_resource::bindless

## Contents

**Structs**

- [`BindingNumber`](#bindingnumber) - The index of the actual binding in the bind group.
- [`BindlessBufferDescriptor`](#bindlessbufferdescriptor) - Describes a bindless buffer.
- [`BindlessDescriptor`](#bindlessdescriptor) - Information about the bindless resources in this object.
- [`BindlessIndex`](#bindlessindex) - The index in the bindless index table.
- [`BindlessIndexTableDescriptor`](#bindlessindextabledescriptor) - Describes the layout of the bindless index table, which maps bindless

**Enums**

- [`BindlessResourceType`](#bindlessresourcetype) - The type of potentially-bindless resource.
- [`BindlessSlabResourceLimit`](#bindlessslabresourcelimit) - The maximum number of resources that can be stored in a slab.

**Functions**

- [`create_bindless_bind_group_layout_entries`](#create_bindless_bind_group_layout_entries) - Creates the bind group layout entries common to all shaders that use

**Statics**

- [`BINDING_NUMBERS`](#binding_numbers) - The binding numbers for the built-in binding arrays of each bindless

**Constants**

- [`AUTO_BINDLESS_SLAB_RESOURCE_LIMIT`](#auto_bindless_slab_resource_limit) - The default value for the number of resources that can be stored in a slab

---

## bevy_render::render_resource::bindless::AUTO_BINDLESS_SLAB_RESOURCE_LIMIT

*Constant*: `u32`

The default value for the number of resources that can be stored in a slab
on this platform.

See the documentation for [`BindlessSlabResourceLimit`] for more
information.



## bevy_render::render_resource::bindless::BINDING_NUMBERS

*Static*

The binding numbers for the built-in binding arrays of each bindless
resource type.

In the case of materials, the material allocator manages these binding
arrays.

`bindless.wesl` contains declarations of these arrays for use in your
shaders. If you change these, make sure to update that file as well.

```rust
static BINDING_NUMBERS: [(BindlessResourceType, BindingNumber); 9]
```



## bevy_render::render_resource::bindless::BindingNumber

*Struct*

The index of the actual binding in the bind group.

This is the value specified in WGSL as `@binding`.

**Tuple Struct**: `(u32)`

**Traits:** Eq, Copy

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(value: u32) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::render_resource::bindless::BindlessBufferDescriptor

*Struct*

Describes a bindless buffer.

Unlike samplers and textures, each buffer in a bind group gets its own
unique bind group entry. That is, there isn't any `bindless_buffers` binding
array to go along with `bindless_textures_2d`,
`bindless_samplers_filtering`, etc. Therefore, this descriptor contains two
indices: the *binding number* and the *bindless index*. The binding number
is the `@binding` number used in the shader, while the bindless index is the
index of the buffer in the bindless index table (which is itself
conventionally bound to binding number 0).

When declaring the buffer in a derived implementation
[`crate::render_resource::AsBindGroup`] with syntax like
`#[uniform(BINDLESS_INDEX, StandardMaterialUniform,
bindless(BINDING_NUMBER)]`, the bindless index is `BINDLESS_INDEX`, and the
binding number is `BINDING_NUMBER`. Note the order.

**Fields:**
- `binding_number: BindingNumber` - The actual binding number of the buffer.
- `bindless_index: BindlessIndex` - The index of the buffer in the bindless index table.
- `size: Option<usize>` - The size of the buffer in bytes, if known.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_resource::bindless::BindlessDescriptor

*Struct*

Information about the bindless resources in this object.

The material bind group allocator uses this descriptor in order to create
and maintain bind groups. The fields within this bindless descriptor are
[`Cow`]s in order to support both the common case in which the fields are
simply `static` constants and the more unusual case in which the fields are
dynamically generated efficiently. An example of the latter case is
`ExtendedMaterial`, which needs to assemble a bindless descriptor from those
of the base material and the material extension at runtime.

This structure will only be present if this object is bindless.

**Fields:**
- `resources: alloc::borrow::Cow<'static, [BindlessResourceType]>` - The bindless resource types that this object uses, in order of bindless
- `buffers: alloc::borrow::Cow<'static, [BindlessBufferDescriptor]>` - The [`BindlessBufferDescriptor`] for each bindless buffer that this
- `index_tables: alloc::borrow::Cow<'static, [BindlessIndexTableDescriptor]>` - The [`BindlessIndexTableDescriptor`]s describing each bindless index



## bevy_render::render_resource::bindless::BindlessIndex

*Struct*

The index in the bindless index table.

This table is conventionally bound to binding number 0.

**Tuple Struct**: `(u32)`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(value: u32) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::render_resource::bindless::BindlessIndexTableDescriptor

*Struct*

Describes the layout of the bindless index table, which maps bindless
indices to indices within the binding arrays.

**Fields:**
- `indices: core::ops::Range<BindlessIndex>` - The range of bindless indices that this descriptor covers.
- `binding_number: BindingNumber` - The binding at which the index table itself will be bound.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::render_resource::bindless::BindlessResourceType

*Enum*

The type of potentially-bindless resource.

**Variants:**
- `None` - No bindless resource.
- `Buffer` - A storage buffer.
- `ShaderBuffer` - A handle to a [`ShaderBuffer`](bevy_render::storage::ShaderBuffer).
- `SamplerFiltering` - A filtering sampler.
- `SamplerNonFiltering` - A non-filtering sampler (nearest neighbor).
- `SamplerComparison` - A comparison sampler (typically used for shadow maps).
- `Texture1d` - A 1D texture.
- `Texture2d` - A 2D texture.
- `Texture2dArray` - A 2D texture array.
- `Texture3d` - A 3D texture.
- `TextureCube` - A cubemap texture.
- `TextureCubeArray` - A cubemap texture array.
- `DataBuffer` - Multiple instances of plain old data concatenated into a single buffer.

**Methods:**

- `fn binding_number(self: &Self) -> Option<&'static BindingNumber>` - Returns the binding number for the common array of this resource type.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(texture_view_dimension: TextureViewDimension) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(sampler_binding_type: SamplerBindingType) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_resource::bindless::BindlessSlabResourceLimit

*Enum*

The maximum number of resources that can be stored in a slab.

This limit primarily exists in order to work around `wgpu` performance
problems involving large numbers of bindless resources. Also, some
platforms, such as Metal, currently enforce limits on the number of
resources in use.

This corresponds to `LIMIT` in the `#[bindless(LIMIT)]` attribute when
deriving [`crate::render_resource::AsBindGroup`].

**Variants:**
- `Auto` - Allows the renderer to choose a reasonable value for the resource limit
- `Custom(u32)` - A custom value for the resource limit.

**Methods:**

- `fn resolve(self: &Self) -> u32` - Determines the actual bindless slab resource limit on this platform.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_render::render_resource::bindless::create_bindless_bind_group_layout_entries

*Function*

Creates the bind group layout entries common to all shaders that use
bindless bind groups.

`used_resource_types` limits which binding arrays are created,
reducing argument buffer slot usage on constrained platforms.

```rust
fn create_bindless_bind_group_layout_entries(bindless_index_table_length: u32, bindless_slab_resource_limit: u32, bindless_index_table_binding_number: BindingNumber, used_resource_types: &[BindlessResourceType]) -> Vec<wgpu::BindGroupLayoutEntry>
```



