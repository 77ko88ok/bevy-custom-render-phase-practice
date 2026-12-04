**bevy_render > render_resource > bind_group_entries**

# Module: render_resource::bind_group_entries

## Contents

**Structs**

- [`BindGroupEntries`](#bindgroupentries) - Helper for constructing bindgroups.
- [`DynamicBindGroupEntries`](#dynamicbindgroupentries)

**Traits**

- [`IntoBinding`](#intobinding)
- [`IntoBindingArray`](#intobindingarray)
- [`IntoIndexedBindingArray`](#intoindexedbindingarray)

---

## bevy_render::render_resource::bind_group_entries::BindGroupEntries

*Struct*

Helper for constructing bindgroups.

Allows constructing the descriptor's entries as:
```ignore (render_device cannot be easily accessed)
render_device.create_bind_group(
    "my_bind_group",
    &my_layout,
    &BindGroupEntries::with_indices((
        (2, &my_sampler),
        (3, my_uniform),
    )),
);
```

instead of

```ignore (render_device cannot be easily accessed)
render_device.create_bind_group(
    "my_bind_group",
    &my_layout,
    &[
        BindGroupEntry {
            binding: 2,
            resource: BindingResource::Sampler(&my_sampler),
        },
        BindGroupEntry {
            binding: 3,
            resource: my_uniform,
        },
    ],
);
```

or

```ignore (render_device cannot be easily accessed)
render_device.create_bind_group(
    "my_bind_group",
    &my_layout,
    &BindGroupEntries::sequential((
        &my_sampler,
        my_uniform,
    )),
);
```

instead of

```ignore (render_device cannot be easily accessed)
render_device.create_bind_group(
    "my_bind_group",
    &my_layout,
    &[
        BindGroupEntry {
            binding: 0,
            resource: BindingResource::Sampler(&my_sampler),
        },
        BindGroupEntry {
            binding: 1,
            resource: my_uniform,
        },
    ],
);
```

or

```ignore (render_device cannot be easily accessed)
render_device.create_bind_group(
    "my_bind_group",
    &my_layout,
    &BindGroupEntries::single(my_uniform),
);
```

instead of

```ignore (render_device cannot be easily accessed)
render_device.create_bind_group(
    "my_bind_group",
    &my_layout,
    &[
        BindGroupEntry {
            binding: 0,
            resource: my_uniform,
        },
    ],
);
```

**Generic Parameters:**
- 'b
- const N

**Methods:**

- `fn single<impl IntoBinding<'b>>(resource: impl Trait) -> [BindGroupEntry<'b>; 1]`
- `fn sequential<impl IntoBindingArray<'b, N>>(resources: impl Trait) -> Self`
- `fn with_indices<impl IntoIndexedBindingArray<'b, N>>(indexed_resources: impl Trait) -> Self`

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &[BindGroupEntry<'b>]`



## bevy_render::render_resource::bind_group_entries::DynamicBindGroupEntries

*Struct*

**Generic Parameters:**
- 'b

**Fields:**
- `entries: Vec<wgpu::BindGroupEntry<'b>>`

**Methods:**

- `fn sequential<const N, impl IntoBindingArray<'b, N>>(entries: impl Trait) -> Self`
- `fn extend_sequential<const N, impl IntoBindingArray<'b, N>>(self: Self, entries: impl Trait) -> Self`
- `fn new_with_indices<const N, impl IntoIndexedBindingArray<'b, N>>(entries: impl Trait) -> Self`
- `fn new() -> Self`
- `fn extend_with_indices<const N, impl IntoIndexedBindingArray<'b, N>>(self: Self, entries: impl Trait) -> Self`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &[BindGroupEntry<'b>]`



## bevy_render::render_resource::bind_group_entries::IntoBinding

*Trait*

**Methods:**

- `into_binding`



## bevy_render::render_resource::bind_group_entries::IntoBindingArray

*Trait*

**Methods:**

- `into_array`



## bevy_render::render_resource::bind_group_entries::IntoIndexedBindingArray

*Trait*

**Methods:**

- `into_array`



