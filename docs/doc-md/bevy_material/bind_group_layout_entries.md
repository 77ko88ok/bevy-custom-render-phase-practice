**bevy_material > bind_group_layout_entries**

# Module: bind_group_layout_entries

## Contents

**Modules**

- [`binding_types`](#binding_types)

**Structs**

- [`BindGroupLayoutEntries`](#bindgrouplayoutentries)
- [`BindGroupLayoutEntryBuilder`](#bindgrouplayoutentrybuilder) - Helper for constructing bind group layouts.
- [`DynamicBindGroupLayoutEntries`](#dynamicbindgrouplayoutentries)

**Traits**

- [`IntoBindGroupLayoutEntryBuilder`](#intobindgrouplayoutentrybuilder)
- [`IntoBindGroupLayoutEntryBuilderArray`](#intobindgrouplayoutentrybuilderarray)
- [`IntoIndexedBindGroupLayoutEntryBuilderArray`](#intoindexedbindgrouplayoutentrybuilderarray)

---

## bevy_material::bind_group_layout_entries::BindGroupLayoutEntries

*Struct*

**Generic Parameters:**
- const N

**Methods:**

- `fn sequential<impl IntoBindGroupLayoutEntryBuilderArray<N>>(default_visibility: ShaderStages, entries_ext: impl Trait) -> Self`
- `fn with_indices<impl IntoIndexedBindGroupLayoutEntryBuilderArray<N>>(default_visibility: ShaderStages, indexed_entries: impl Trait) -> Self`
- `fn single<impl IntoBindGroupLayoutEntryBuilder>(visibility: ShaderStages, resource: impl Trait) -> [BindGroupLayoutEntry; 1]`

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &[BindGroupLayoutEntry]`



## bevy_material::bind_group_layout_entries::BindGroupLayoutEntryBuilder

*Struct*

Helper for constructing bind group layouts.

Allows constructing the layout's entries as:
```ignore (render_device cannot be easily accessed)
let layout = render_device.create_bind_group_layout(
    "my_bind_group_layout",
    &BindGroupLayoutEntries::with_indices(
        // The layout entries will only be visible in the fragment stage
        ShaderStages::FRAGMENT,
        (
            // Screen texture
            (2, texture_2d(TextureSampleType::Float { filterable: true })),
            // Sampler
            (3, sampler(SamplerBindingType::Filtering)),
        ),
    ),
);
```

instead of

```ignore (render_device cannot be easily accessed)
let layout = render_device.create_bind_group_layout(
    "my_bind_group_layout",
    &[
        // Screen texture
        BindGroupLayoutEntry {
            binding: 2,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        },
        // Sampler
        BindGroupLayoutEntry {
            binding: 3,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Sampler(SamplerBindingType::Filtering),
            count: None,
        },
    ],
);
```

or

```ignore (render_device cannot be easily accessed)
render_device.create_bind_group_layout(
    "my_bind_group_layout",
    &BindGroupLayoutEntries::sequential(
        ShaderStages::FRAGMENT,
        (
            // Screen texture
            texture_2d(TextureSampleType::Float { filterable: true }),
            // Sampler
            sampler(SamplerBindingType::Filtering),
        ),
    ),
);
```

instead of

```ignore (render_device cannot be easily accessed)
let layout = render_device.create_bind_group_layout(
    "my_bind_group_layout",
    &[
        // Screen texture
        BindGroupLayoutEntry {
            binding: 0,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        },
        // Sampler
        BindGroupLayoutEntry {
            binding: 1,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Sampler(SamplerBindingType::Filtering),
            count: None,
        },
    ],
);
```

or

```ignore (render_device cannot be easily accessed)
render_device.create_bind_group_layout(
    "my_bind_group_layout",
    &BindGroupLayoutEntries::single(
        ShaderStages::FRAGMENT,
        texture_2d(TextureSampleType::Float { filterable: true }),
    ),
);
```

instead of

```ignore (render_device cannot be easily accessed)
let layout = render_device.create_bind_group_layout(
    "my_bind_group_layout",
    &[
        BindGroupLayoutEntry {
            binding: 0,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        },
    ],
);
```

**Methods:**

- `fn visibility(self: Self, visibility: ShaderStages) -> Self`
- `fn count(self: Self, count: NonZero<u32>) -> Self`
- `fn build(self: &Self, binding: u32, default_visibility: ShaderStages) -> BindGroupLayoutEntry`

**Traits:** Copy

**Trait Implementations:**

- **IntoBindGroupLayoutEntryBuilder**
  - `fn into_bind_group_layout_entry_builder(self: Self) -> BindGroupLayoutEntryBuilder`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_material::bind_group_layout_entries::DynamicBindGroupLayoutEntries

*Struct*

**Methods:**

- `fn sequential<const N, impl IntoBindGroupLayoutEntryBuilderArray<N>>(default_visibility: ShaderStages, entries: impl Trait) -> Self`
- `fn extend_sequential<const N, impl IntoBindGroupLayoutEntryBuilderArray<N>>(self: Self, entries: impl Trait) -> Self`
- `fn new_with_indices<const N, impl IntoIndexedBindGroupLayoutEntryBuilderArray<N>>(default_visibility: ShaderStages, entries: impl Trait) -> Self`
- `fn new(default_visibility: ShaderStages) -> Self`
- `fn extend_with_indices<const N, impl IntoIndexedBindGroupLayoutEntryBuilderArray<N>>(self: Self, entries: impl Trait) -> Self`

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &[BindGroupLayoutEntry]`



## bevy_material::bind_group_layout_entries::IntoBindGroupLayoutEntryBuilder

*Trait*

**Methods:**

- `into_bind_group_layout_entry_builder`



## bevy_material::bind_group_layout_entries::IntoBindGroupLayoutEntryBuilderArray

*Trait*

**Methods:**

- `into_array`



## bevy_material::bind_group_layout_entries::IntoIndexedBindGroupLayoutEntryBuilderArray

*Trait*

**Methods:**

- `into_array`



## Module: binding_types



