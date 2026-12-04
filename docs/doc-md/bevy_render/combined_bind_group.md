**bevy_render > combined_bind_group**

# Module: combined_bind_group

## Contents

**Structs**

- [`CombinedBindGroupData`](#combinedbindgroupdata) - The [`AsBindGroup::Data`] used for combining two [`AsBindGroup`] implementations

**Functions**

- [`bind_group_data`](#bind_group_data) - Combines [`AsBindGroup::bind_group_data`] implementations from base `B` and extension `E`
- [`bind_group_layout_entries`](#bind_group_layout_entries) - Combines [`AsBindGroup::bind_group_layout_entries`] implementations from base `B` and extension `E` by deduplicatinig identical bindings
- [`bindless_descriptor`](#bindless_descriptor) - Combines [`AsBindGroup::bindless_descriptor`] implementations from base `B` and extension `E` by merging their contents together
- [`bindless_slot_count`](#bindless_slot_count) - Combines [`AsBindGroup::bindless_slot_count`] implementations from base `B` and extension `E` by choosing the smallest count
- [`build_bind_group`](#build_bind_group) - Combines [`AsBindGroup::build_bind_group`] implementations from base `B` and extension `E` by concatenating their bindings
- [`combine_bind_group_layout_entries`](#combine_bind_group_layout_entries) - Combines two sets of [`BindGroupLayoutEntry`]s, deduplicating identical bindings
- [`combine_bindless_descriptors`](#combine_bindless_descriptors) - Combines two [`BindlessDescriptor`]s by merging their contents together

---

## bevy_render::combined_bind_group::CombinedBindGroupData

*Struct*

The [`AsBindGroup::Data`] used for combining two [`AsBindGroup`] implementations

**Generic Parameters:**
- B
- E

**Fields:**
- `base: B`
- `extension: E`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_render::combined_bind_group::bind_group_data

*Function*

Combines [`AsBindGroup::bind_group_data`] implementations from base `B` and extension `E`

```rust
fn bind_group_data<B, E>(base: &B, extension: &E) -> CombinedBindGroupData<<B as >::Data, <E as >::Data>
```



## bevy_render::combined_bind_group::bind_group_layout_entries

*Function*

Combines [`AsBindGroup::bind_group_layout_entries`] implementations from base `B` and extension `E` by deduplicatinig identical bindings

```rust
fn bind_group_layout_entries<B, E>(render_device: &crate::renderer::RenderDevice, force_no_bindless: bool) -> Vec<wgpu::BindGroupLayoutEntry>
```



## bevy_render::combined_bind_group::bindless_descriptor

*Function*

Combines [`AsBindGroup::bindless_descriptor`] implementations from base `B` and extension `E` by merging their contents together

```rust
fn bindless_descriptor<B, E>() -> Option<crate::BindlessDescriptor>
```



## bevy_render::combined_bind_group::bindless_slot_count

*Function*

Combines [`AsBindGroup::bindless_slot_count`] implementations from base `B` and extension `E` by choosing the smallest count

```rust
fn bindless_slot_count<B, E>() -> Option<crate::BindlessSlabResourceLimit>
```



## bevy_render::combined_bind_group::build_bind_group

*Function*

Combines [`AsBindGroup::build_bind_group`] implementations from base `B` and extension `E` by concatenating their bindings

```rust
fn build_bind_group<B, E>(base: &B, extension: &E, layout: &crate::BindGroupLayout, render_device: &crate::renderer::RenderDevice, (base_param, extended_param): & mut bevy_ecs::system::SystemParamItem<(<B as >::Param, <E as >::Param)>, force_no_bindless: bool, output: & mut crate::BindGroupBuilder) -> Result<(), crate::AsBindGroupError>
```



## bevy_render::combined_bind_group::combine_bind_group_layout_entries

*Function*

Combines two sets of [`BindGroupLayoutEntry`]s, deduplicating identical bindings

```rust
fn combine_bind_group_layout_entries(base_entries: Vec<wgpu::BindGroupLayoutEntry>, extension_entries: Vec<wgpu::BindGroupLayoutEntry>) -> Vec<wgpu::BindGroupLayoutEntry>
```



## bevy_render::combined_bind_group::combine_bindless_descriptors

*Function*

Combines two [`BindlessDescriptor`]s by merging their contents together

```rust
fn combine_bindless_descriptors(base_bindless_descriptor: crate::BindlessDescriptor, extended_bindless_descriptor: crate::BindlessDescriptor) -> crate::BindlessDescriptor
```



