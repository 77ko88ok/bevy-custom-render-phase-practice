**bevy_render > renderer**

# Module: renderer

## Contents

**Structs**

- [`RenderAdapter`](#renderadapter) - The handle to the physical device being used for rendering.
- [`RenderAdapterInfo`](#renderadapterinfo) - The [`AdapterInfo`] of the adapter in use by the renderer.
- [`RenderGraph`](#rendergraph) - Schedule label for the root render graph schedule. This schedule runs once per frame
- [`RenderInstance`](#renderinstance) - The GPU instance is used to initialize the [`RenderQueue`] and [`RenderDevice`].
- [`RenderQueue`](#renderqueue) - This queue is used to enqueue tasks for the GPU to execute asynchronously.

**Enums**

- [`RenderGraphSystems`](#rendergraphsystems) - System sets for the root [`RenderGraph`] schedule.

**Functions**

- [`initialize_renderer`](#initialize_renderer) - Initializes the renderer by retrieving and preparing the GPU instance, device and queue
- [`render_system`](#render_system) - The main render system that drives the rendering process. This system runs the [`RenderGraph`]

---

## bevy_render::renderer::RenderAdapter

*Struct*

The handle to the physical device being used for rendering.
See [`Adapter`] for more info.

**Tuple Struct**: `()`

**Methods:**

- `fn new(t: Adapter) -> Self` - Constructs a new instance of `WgpuWrapper` which will wrap the specified value.
- `fn into_inner(self: Self) -> Adapter` - Unwraps the value.

**Traits:** Sync, Send, Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::renderer::RenderAdapterInfo

*Struct*

The [`AdapterInfo`] of the adapter in use by the renderer.

**Tuple Struct**: `()`

**Methods:**

- `fn new(t: AdapterInfo) -> Self` - Constructs a new instance of `WgpuWrapper` which will wrap the specified value.
- `fn into_inner(self: Self) -> AdapterInfo` - Unwraps the value.

**Traits:** Resource, Sync, Send

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::renderer::RenderGraph

*Struct*

Schedule label for the root render graph schedule. This schedule runs once per frame
in the [`render_system`] system and is responsible for driving the entire rendering process.

The default bevy render graph is executed as follows:
```ignore
RenderApp (App)
  Render (Schedule)
    RenderSystems::Render (SystemSet)
      render_system (System)
        RenderGraph (Schedule)
          camera_driver (System)
            Core2d (Schedule)
            Core3d (Schedule)
            CUSTOM_PIPELINE (Schedule)
```

**Unit Struct**

**Methods:**

- `fn base_schedule() -> Schedule`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::renderer::RenderGraphSystems

*Enum*

System sets for the root [`RenderGraph`] schedule.

**Variants:**
- `Begin` - Runs before rendering. Used for per-frame setup.
- `Render` - The main rendering phase.
- `Submit` - Submits pending command buffers generated during [`RenderGraphSystems::Render`]
- `Finish` - Runs after rendering and submit. Used for per-frame finalization.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::renderer::RenderInstance

*Struct*

The GPU instance is used to initialize the [`RenderQueue`] and [`RenderDevice`].

**Tuple Struct**: `()`

**Methods:**

- `fn new(t: Instance) -> Self` - Constructs a new instance of `WgpuWrapper` which will wrap the specified value.
- `fn into_inner(self: Self) -> Instance` - Unwraps the value.

**Traits:** Send, Resource, Sync

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::renderer::RenderQueue

*Struct*

This queue is used to enqueue tasks for the GPU to execute asynchronously.

**Tuple Struct**: `()`

**Methods:**

- `fn new(t: Queue) -> Self` - Constructs a new instance of `WgpuWrapper` which will wrap the specified value.
- `fn into_inner(self: Self) -> Queue` - Unwraps the value.

**Traits:** Resource, Sync, Send

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::renderer::initialize_renderer

*Function*

Initializes the renderer by retrieving and preparing the GPU instance, device and queue
for the specified backend.

```rust
fn initialize_renderer(backends: wgpu::Backends, primary_window: Option<bevy_window::RawHandleWrapperHolder>, options: &crate::WgpuSettings) -> crate::RenderResources
```



## bevy_render::renderer::render_system

*Function*

The main render system that drives the rendering process. This system runs the [`RenderGraph`]
schedule, runs any finalization commands like screenshot captures and GPU readbacks, and
calls present on swap chains that need to be presented.

```rust
fn render_system(world: & mut World, present_state: & mut bevy_ecs::system::SystemState<(Query<(&crate::ViewTarget, &bevy_render::camera::ExtractedCamera)>, Query<(crate::sync_world::MainEntity, & mut crate::ExtractedWindow)>, Res<RenderQueue>)>, screenshot_state: & mut bevy_ecs::system::SystemState<Query<(crate::sync_world::MainEntity, &'_ crate::ExtractedWindow)>>)
```



