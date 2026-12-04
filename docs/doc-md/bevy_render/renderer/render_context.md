**bevy_render > renderer > render_context**

# Module: renderer::render_context

## Contents

**Structs**

- [`CurrentView`](#currentview) - The entity corresponding to the current view being rendered.
- [`FlushCommands`](#flushcommands) - A system parameter that can be used to explicitly flush pending command buffers to the render queue.
- [`PendingCommandBuffers`](#pendingcommandbuffers) - A resource that holds command buffers and encoders that are pending submission to the render queue.
- [`RenderContext`](#rendercontext) - A system parameter that provides access to a command encoder and render device for issuing
- [`RenderContextState`](#rendercontextstate) - A resource that holds the current render context state, including command encoder and command buffers.
- [`ViewQuery`](#viewquery) - A query that fetches components for the entity corresponding to the current view being rendered,
- [`ViewQueryState`](#viewquerystate)

---

## bevy_render::renderer::render_context::CurrentView

*Struct*

The entity corresponding to the current view being rendered.

**Tuple Struct**: `(Entity)`

**Traits:** Copy, Resource, Eq

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::renderer::render_context::FlushCommands

*Struct*

A system parameter that can be used to explicitly flush pending command buffers to the render queue.
This is typically not necessary, as command buffers are automatically flushed at the end of each
render system. However, in some cases it may be useful to flush command buffers earlier.

**Generic Parameters:**
- 'w

**Methods:**

- `fn flush(self: & mut Self)` - Flushes all pending command buffers to the render queue.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_render::renderer::render_context::PendingCommandBuffers

*Struct*

A resource that holds command buffers and encoders that are pending submission to the render queue.

**Tuple Struct**: `()`

**Methods:**

- `fn push<impl IntoIterator<Item = CommandBuffer>>(self: & mut Self, buffers: impl Trait)`
- `fn push_encoder<impl Into<Cow<'static, str>>>(self: & mut Self, encoder: CommandEncoder, name: impl Trait)`
- `fn finish(self: & mut Self) -> impl Trait`
- `fn is_empty(self: &Self) -> bool`
- `fn len(self: &Self) -> usize`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::renderer::render_context::RenderContext

*Struct*

A system parameter that provides access to a command encoder and render device for issuing
rendering commands inside any system running beneath the root [`super::RenderGraph`] schedule in the
[`super::render_system`] system.

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn render_device(self: &Self) -> &RenderDevice` - Returns the render device associated with this render context.
- `fn diagnostic_recorder(self: &Self) -> Option<Res<'w, DiagnosticsRecorder>>` - Returns the diagnostics recorder, if available.
- `fn command_encoder(self: & mut Self) -> & mut CommandEncoder` - Returns the current command encoder, creating one if it does not already exist.
- `fn begin_tracked_render_pass<'a>(self: &'a  mut Self, descriptor: RenderPassDescriptor) -> TrackedRenderPass<'a>` - Begins a tracked render pass with the given descriptor.
- `fn add_command_buffer(self: & mut Self, command_buffer: CommandBuffer)` - Adds a finished command buffer to be submitted later.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_render::renderer::render_context::RenderContextState

*Struct*

A resource that holds the current render context state, including command encoder and command buffers.
This is used internally by the [`RenderContext`] system parameter. Implements [`SystemBuffer`] to
append command buffers and unfinished encoders in topological system order. Pending encoders are
finished in parallel immediately before submission.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **SystemBuffer**
  - `fn queue(self: & mut Self, _system_meta: &SystemMeta, world: DeferredWorld)`



## bevy_render::renderer::render_context::ViewQuery

*Struct*

A query that fetches components for the entity corresponding to the current view being rendered,
as defined by the [`CurrentView`] resource, equivalent to `query.get(current_view.entity())`.

**Generic Parameters:**
- 'w
- 's
- D
- F

**Methods:**

- `fn entity(self: &Self) -> Entity`
- `fn into_inner(self: Self) -> <D as >::Item`

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, _system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, _change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`



## bevy_render::renderer::render_context::ViewQueryState

*Struct*

**Generic Parameters:**
- D
- F



