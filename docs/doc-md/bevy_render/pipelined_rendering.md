**bevy_render > pipelined_rendering**

# Module: pipelined_rendering

## Contents

**Structs**

- [`PipelinedRenderingPlugin`](#pipelinedrenderingplugin) - The [`PipelinedRenderingPlugin`] can be added to your application to enable pipelined rendering.
- [`RenderAppChannels`](#renderappchannels) - Channels used by the main app to send and receive the render app.
- [`RenderExtractApp`](#renderextractapp) - A Label for the sub app that runs the parts of pipelined rendering that need to run on the main thread.

---

## bevy_render::pipelined_rendering::PipelinedRenderingPlugin

*Struct*

The [`PipelinedRenderingPlugin`] can be added to your application to enable pipelined rendering.

This moves rendering into a different thread, so that the Nth frame's rendering can
be run at the same time as the N + 1 frame's simulation.

```text
|--------------------|--------------------|--------------------|--------------------|
| simulation thread  | frame 1 simulation | frame 2 simulation | frame 3 simulation |
|--------------------|--------------------|--------------------|--------------------|
| rendering thread   |                    | frame 1 rendering  | frame 2 rendering  |
|--------------------|--------------------|--------------------|--------------------|
```

The plugin is dependent on the [`RenderApp`] added by [`crate::RenderPlugin`] and so must
be added after that plugin. If it is not added after, the plugin will do nothing.

A single frame of execution looks something like below

```text
|---------------------------------------------------------------------------|
|      |         | RenderExtractApp schedule | winit events | main schedule |
| sync | extract |----------------------------------------------------------|
|      |         | extract commands | rendering schedule                    |
|---------------------------------------------------------------------------|
```

- `sync` is the step where the entity-entity mapping between the main and render world is updated.
  This is run on the main app's thread. For more information checkout [`SyncWorldPlugin`].
- `extract` is the step where data is copied from the main world to the render world.
  This is run on the main app's thread.
- On the render thread, we first apply the `extract commands`. This is not run during extract, so the
  main schedule can start sooner.
- Then the `rendering schedule` is run. See [`RenderSystems`](crate::RenderSystems) for the standard steps in this process.
- In parallel to the rendering thread the [`RenderExtractApp`] schedule runs. By
  default, this schedule is empty. But it is useful if you need something to run before I/O processing.
- Next all the `winit events` are processed.
- And finally the `main app schedule` is run.
- Once both the `main app schedule` and the `render schedule` are finished running, `extract` is run again.

[`SyncWorldPlugin`]: bevy_extract::sync_world::SyncWorldPlugin

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
  - `fn cleanup(self: &Self, app: & mut App)`



## bevy_render::pipelined_rendering::RenderAppChannels

*Struct*

Channels used by the main app to send and receive the render app.

**Methods:**

- `fn new(app_to_render_sender: Sender<SubApp>, render_to_app_receiver: Receiver<SubApp>, main_thread_executor: MainThreadExecutor) -> Self` - Create a `RenderAppChannels` from a [`async_channel::Receiver`] and [`async_channel::Sender`].
- `fn send_blocking(self: & mut Self, render_app: SubApp)` - Send the `render_app` to the rendering thread.
- `fn recv(self: & mut Self) -> Option<SubApp>` - Receive the `render_app` from the rendering thread.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_render::pipelined_rendering::RenderExtractApp

*Struct*

A Label for the sub app that runs the parts of pipelined rendering that need to run on the main thread.

The Main schedule of this app can be used to run logic after the render schedule starts, but
before I/O processing. This can be useful for something like frame pacing.

**Unit Struct**

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AppLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_app::AppLabel>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



