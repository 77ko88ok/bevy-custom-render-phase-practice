**wgpu_core > hub**

# Module: hub

## Contents

**Structs**

- [`Hub`](#hub) - All the resources tracked by a [`crate::global::Global`].
- [`HubReport`](#hubreport)

---

## wgpu_core::hub::Hub

*Struct*

All the resources tracked by a [`crate::global::Global`].

## Locking

Each field in `Hub` is a [`Registry`] holding all the values of a
particular type of resource, all protected by a single RwLock.
So for example, to access any [`Buffer`], you must acquire a read
lock on the `Hub`s entire buffers registry. The lock guard
gives you access to the `Registry`'s [`Storage`], which you can
then index with the buffer's id. (Yes, this design causes
contention; see [#2272].)

But most `wgpu` operations require access to several different
kinds of resource, so you often need to hold locks on several
different fields of your [`Hub`] simultaneously.

Inside the `Registry` there are `Arc<T>` where `T` is a Resource
Lock of `Registry` happens only when accessing to get the specific resource

[`Storage`]: crate::storage::Storage

**Methods:**

- `fn generate_report(self: &Self) -> HubReport`

**Traits:** Send, Sync



## wgpu_core::hub::HubReport

*Struct*

**Fields:**
- `adapters: crate::RegistryReport`
- `devices: crate::RegistryReport`
- `queues: crate::RegistryReport`
- `pipeline_layouts: crate::RegistryReport`
- `shader_modules: crate::RegistryReport`
- `bind_group_layouts: crate::RegistryReport`
- `bind_groups: crate::RegistryReport`
- `command_encoders: crate::RegistryReport`
- `command_buffers: crate::RegistryReport`
- `render_bundles: crate::RegistryReport`
- `render_pipelines: crate::RegistryReport`
- `compute_pipelines: crate::RegistryReport`
- `pipeline_caches: crate::RegistryReport`
- `query_sets: crate::RegistryReport`
- `buffers: crate::RegistryReport`
- `textures: crate::RegistryReport`
- `texture_views: crate::RegistryReport`
- `external_textures: crate::RegistryReport`
- `samplers: crate::RegistryReport`
- `render_passes: crate::RegistryReport`
- `compute_passes: crate::RegistryReport`
- `render_bundle_encoders: crate::RegistryReport`

**Methods:**

- `fn is_empty(self: &Self) -> bool`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



