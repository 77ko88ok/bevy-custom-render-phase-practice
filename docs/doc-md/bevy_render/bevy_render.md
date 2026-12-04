**bevy_render**

# Module: bevy_render

## Contents

**Modules**

- [`batching`](#batching)
- [`camera`](#camera)
- [`combined_bind_group`](#combined_bind_group) - Utilities for combining [`AsBindGroup`] implementations
- [`diagnostic`](#diagnostic) - Infrastructure for recording render diagnostics.
- [`erased_render_asset`](#erased_render_asset)
- [`error_handler`](#error_handler)
- [`extract_component`](#extract_component)
- [`extract_plugin`](#extract_plugin)
- [`extract_resource`](#extract_resource)
- [`globals`](#globals)
- [`gpu_component_array_buffer`](#gpu_component_array_buffer) - Lightweight storage of per-mesh-instance data.
- [`gpu_readback`](#gpu_readback)
- [`material_bind_groups`](#material_bind_groups) - Material bind group management for bindless resources.
- [`mesh`](#mesh)
- [`occlusion_culling`](#occlusion_culling) - GPU occlusion culling.
- [`pipelined_rendering`](#pipelined_rendering)
- [`prelude`](#prelude) - The render prelude.
- [`render_asset`](#render_asset)
- [`render_phase`](#render_phase) - The modular rendering abstraction responsible for queuing, preparing, sorting and drawing
- [`render_resource`](#render_resource)
- [`renderer`](#renderer)
- [`settings`](#settings)
- [`slab_allocator`](#slab_allocator) - A general-purpose allocator that manages a set of GPU buffer slabs.
- [`storage`](#storage) - [`ShaderBuffer`], an asset that encapsulates arbitrary data that will be
- [`sync_component`](#sync_component)
- [`sync_world`](#sync_world)
- [`texture`](#texture)
- [`uniform`](#uniform)
- [`view`](#view)

**Macros**

- [`impl_atomic_pod`](#impl_atomic_pod) - A macro that generates a *blob* type that allows a POD type to be updated in

**Structs**

- [`Render`](#render) - The main render schedule.
- [`RenderApp`](#renderapp) - A label for the rendering sub-app.
- [`RenderDebugFlags`](#renderdebugflags) - Debugging flags that can optionally be set when constructing the renderer.
- [`RenderPlugin`](#renderplugin) - Contains the default Bevy rendering backend based on wgpu.
- [`RenderScheduleOrder`](#renderscheduleorder) - Defines the schedules to be run for the rendering, including their order.
- [`RenderStartup`](#renderstartup) - The startup schedule of the [`RenderApp`].

**Enums**

- [`RenderSystems`](#rendersystems) - The systems sets of the default [`App`] rendering schedule.

**Functions**

- [`get_adreno_model`](#get_adreno_model) - If the [`RenderAdapterInfo`] is a Qualcomm Adreno, returns its model number.
- [`get_mali_driver_version`](#get_mali_driver_version) - Get the Mali driver version if the adapter is a Mali GPU.
- [`get_pixel10_driver_version`](#get_pixel10_driver_version)
- [`init_gpu_resource`](#init_gpu_resource) - Constructs a `T` resource with `from_world` and inserts it.
- [`storage_buffers_are_unsupported`](#storage_buffers_are_unsupported) - Returns true if storage buffers are unsupported on this platform or false

**Traits**

- [`GpuResourceAppExt`](#gpuresourceappext) - Convenience methods for render-recovery-aware resource initialization.

---

## bevy_render::GpuResourceAppExt

*Trait*

Convenience methods for render-recovery-aware resource initialization.

**Methods:**

- `init_gpu_resource`: Causes the provided GPU resource to be re-initialized during [`RenderStartup`].



## bevy_render::Render

*Struct*

The main render schedule.

See also [`RenderGraph`] for more details.

**Unit Struct**

**Methods:**

- `fn base_schedule() -> Schedule` - Sets up the base structure of the rendering [`Schedule`].

**Traits:** Eq

**Trait Implementations:**

- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::RenderApp

*Struct*

A label for the rendering sub-app.

**Unit Struct**

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AppLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_app::AppLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::RenderDebugFlags

*Struct*

Debugging flags that can optionally be set when constructing the renderer.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<RenderDebugFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<RenderDebugFlags>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy

**Trait Implementations:**

- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> RenderDebugFlags`
  - `fn all_named() -> RenderDebugFlags`
- **BitOr**
  - `fn bitor(self: Self, other: RenderDebugFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.



## bevy_render::RenderPlugin

*Struct*

Contains the default Bevy rendering backend based on wgpu.

Rendering is done in a [`SubApp`], which exchanges data with the main app
between main schedule iterations.

Rendering can be executed between iterations of the main schedule,
or it can be executed in parallel with main schedule when
[`PipelinedRenderingPlugin`](pipelined_rendering::PipelinedRenderingPlugin) is enabled.

**Fields:**
- `render_creation: crate::RenderCreation`
- `synchronous_pipeline_compilation: bool` - If `true`, disables asynchronous pipeline compilation.
- `debug_flags: RenderDebugFlags` - Debugging flags that can optionally be set when constructing the renderer.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)` - Initializes the renderer, sets up the [`RenderSystems`] and creates the rendering sub-app.
  - `fn ready(self: &Self, app: &App) -> bool`
  - `fn finish(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_render::RenderScheduleOrder

*Struct*

Defines the schedules to be run for the rendering, including their order.

This is the same approach as [`MainScheduleOrder`](`bevy_app::MainScheduleOrder`).

**Fields:**
- `labels: Vec<bevy_ecs::InternedScheduleLabel>` - The labels to run for the rendering schedule (in the order they will be run).

**Methods:**

- `fn insert_after<impl ScheduleLabel, impl ScheduleLabel>(self: & mut Self, after: impl Trait, schedule: impl Trait)` - Adds the given `schedule` after the `after` schedule
- `fn insert_before<impl ScheduleLabel, impl ScheduleLabel>(self: & mut Self, before: impl Trait, schedule: impl Trait)` - Adds the given `schedule` before the `before` schedule

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## bevy_render::RenderStartup

*Struct*

The startup schedule of the [`RenderApp`].
This can potentially run multiple times, and not on a fresh render world.
Every time a new [`RenderDevice`](renderer::RenderDevice) is acquired,
this schedule runs to initialize any gpu resources needed for rendering on it.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_render::RenderSystems

*Enum*

The systems sets of the default [`App`] rendering schedule.

These can be useful for ordering, but you almost never want to add your systems to these sets.

**Variants:**
- `ExtractCommands` - This is used for applying the commands from the [`ExtractSchedule`]
- `PrepareAssets` - Prepare assets that have been created/modified/removed this frame.
- `PrepareMeshes` - Prepares extracted meshes.
- `CreateViews` - Create any additional views such as those used for shadow mapping.
- `Specialize` - Specialize material meshes and shadow views.
- `PrepareViews` - Prepare any additional views such as those used for shadow mapping.
- `Queue` - Queue drawable entities as phase items in render phases ready for
- `QueueMeshes` - A sub-set within [`Queue`](RenderSystems::Queue) where mesh entity queue systems are executed. Ensures `prepare_assets::<RenderMesh>` is completed.
- `QueueSweep` - A sub-set within [`Queue`](RenderSystems::Queue) where meshes that have
- `PhaseSort` - Sort the [`SortedRenderPhase`](render_phase::SortedRenderPhase)s and
- `Prepare` - Prepare render resources from extracted data for the GPU based on their sorted order.
- `PrepareResources` - A sub-set within [`Prepare`](RenderSystems::Prepare) for initializing buffers, textures and uniforms for use in bind groups.
- `PrepareResourcesBatchPhases` - A sub-set within [`Prepare`](RenderSystems::Prepare) that creates batches for render phases.
- `PrepareResourcesWritePhaseBuffers` - A sub-set within [`Prepare`](RenderSystems::Prepare) that writes batches
- `PrepareResourcesCollectPhaseBuffers` - A sub-set within [`Prepare`](RenderSystems::Prepare) to collect phase buffers after
- `PrepareResourcesFlush` - Flush buffers after [`PrepareResources`](RenderSystems::PrepareResources), but before [`PrepareBindGroups`](RenderSystems::PrepareBindGroups).
- `PrepareBindGroups` - A sub-set within [`Prepare`](RenderSystems::Prepare) for constructing bind groups, or other data that relies on render resources prepared in [`PrepareResources`](RenderSystems::PrepareResources).
- `Render` - Actual rendering happens here.
- `Cleanup` - Cleanup render resources here.
- `PostCleanup` - Final cleanup occurs: any entities with

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: batching



## Module: camera



## Module: combined_bind_group

Utilities for combining [`AsBindGroup`] implementations



## Module: diagnostic

Infrastructure for recording render diagnostics.

For more info, see [`RenderDiagnosticsPlugin`].



## Module: erased_render_asset



## Module: error_handler



## Module: extract_component



## Module: extract_plugin



## Module: extract_resource



## bevy_render::get_adreno_model

*Function*

If the [`RenderAdapterInfo`] is a Qualcomm Adreno, returns its model number.

This lets us work around hardware bugs.

```rust
fn get_adreno_model(adapter_info: &crate::RenderAdapterInfo) -> Option<u32>
```



## bevy_render::get_mali_driver_version

*Function*

Get the Mali driver version if the adapter is a Mali GPU.

```rust
fn get_mali_driver_version(adapter_info: &crate::RenderAdapterInfo) -> Option<u32>
```



## bevy_render::get_pixel10_driver_version

*Function*

```rust
fn get_pixel10_driver_version(adapter_info: &crate::RenderAdapterInfo) -> Option<u32>
```



## Module: globals



## Module: gpu_component_array_buffer

Lightweight storage of per-mesh-instance data.



## Module: gpu_readback



## bevy_render::impl_atomic_pod

*Declarative Macro*

A macro that generates a *blob* type that allows a POD type to be updated in
shared memory.

An example of use of this macro:

```
# use bevy_render::impl_atomic_pod;
# use bevy_render::render_resource::AtomicPod;
# use bytemuck::{Pod, Zeroable};
# use std::mem::offset_of;
#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
struct Foo {
    a: u32,
    b: u32,
}
impl_atomic_pod!(
    Foo,
    FooBlob,
    field(a: u32, a, set_a),
    field(b: u32, b, set_b),
);
```

The first argument to this macro is the name of the type that you wish to be
updatable in shared memory. The second argument is the name of a "blob"
type: conventionally, it matches the name of the type with `Blob` appended.

Afterward follow optional *field getter and setter* declarations. These
declarations direct the [`crate::impl_atomic_pod`] macro to create
convenience accessor and mutation methods that allow fields of the blob
value to be accessed and mutated. The first argument of `field` is the name
of the field, a `:`, and the type of the field. The second argument is the
name that this macro should assign the accessor method, and the third,
optional, argument is the name that this macro should give the mutator
method.

This macro generates (1) the `struct` corresponding to the blob type; (2)
the implementation of `AtomicPod` for the POD type; (3) the unsafe
implementation of `AtomicPodBlob`; (4) an inherent implementation of
`AtomicPodBlob` that contains accessor and mutator methods as directed.

The POD type must have a size that's a multiple of 4 bytes, as must the
types of any fields that are named in `field` declarations.

```rust
macro_rules! impl_atomic_pod {
    (
        $pod_ty: ty,
        $blob_ty: ident
        $(, field($field_name: ident : $field_ty: ty, $getter: ident $(, $($setter: ident)?)?))*
        $(,)?
    ) => { ... };
}
```



## bevy_render::init_gpu_resource

*Function*

Constructs a `T` resource with `from_world` and inserts it.

```rust
fn init_gpu_resource<R>(world: & mut World)
```



## Module: material_bind_groups

Material bind group management for bindless resources.

In bindless mode, Bevy's renderer groups materials into bind groups. This
allocator manages each bind group, assigning slots to materials as
appropriate.



## Module: mesh



## Module: occlusion_culling

GPU occlusion culling.

See [`OcclusionCulling`] for a detailed description of occlusion culling in
Bevy.



## Module: pipelined_rendering



## Module: prelude

The render prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: render_asset



## Module: render_phase

The modular rendering abstraction responsible for queuing, preparing, sorting and drawing
entities as part of separate render phases.

In Bevy each view (camera, or shadow-casting light, etc.) has one or multiple render phases
(e.g. opaque, transparent, shadow, etc).
They are used to queue entities for rendering.
Multiple phases might be required due to different sorting/batching behaviors
(e.g. opaque: front to back, transparent: back to front) or because one phase depends on
the rendered texture of the previous phase (e.g. for screen-space reflections).

To draw an entity, a corresponding [`PhaseItem`] has to be added to one or multiple of these
render phases for each view that it is visible in.
This must be done in the [`RenderSystems::Queue`].
After that the render phase sorts them in the [`RenderSystems::PhaseSort`].
Finally the items are rendered using a single [`TrackedRenderPass`], during
the [`RenderSystems::Render`].

Therefore each phase item is assigned a [`Draw`] function.
These set up the state of the [`TrackedRenderPass`] (i.e. select the
[`RenderPipeline`](crate::render_resource::RenderPipeline), configure the
[`BindGroup`](crate::render_resource::BindGroup)s, etc.) and then issue a draw call,
for the corresponding item.

The [`Draw`] function trait can either be implemented directly or such a function can be
created by composing multiple [`RenderCommand`]s.



## Module: render_resource



## Module: renderer



## Module: settings



## Module: slab_allocator

A general-purpose allocator that manages a set of GPU buffer slabs.



## Module: storage

[`ShaderBuffer`], an asset that encapsulates arbitrary data that will be
extracted and uploaded to the GPU for use in shaders.



## bevy_render::storage_buffers_are_unsupported

*Function*

Returns true if storage buffers are unsupported on this platform or false
if they are supported.

```rust
fn storage_buffers_are_unsupported(limits: &crate::WgpuLimits) -> bool
```



## Module: sync_component



## Module: sync_world



## Module: texture



## Module: uniform



## Module: view



