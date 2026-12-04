**bevy_app > main_schedule**

# Module: main_schedule

## Contents

**Structs**

- [`AnimationSystems`](#animationsystems) - Animation system set. This exists in [`PostUpdate`].
- [`First`](#first) - Runs first in the schedule.
- [`FixedFirst`](#fixedfirst) - Runs first in the [`FixedMain`] schedule.
- [`FixedLast`](#fixedlast) - The schedule that runs last in [`FixedMain`]
- [`FixedMain`](#fixedmain) - The schedule that contains systems which only run after a fixed period of time has elapsed.
- [`FixedMainScheduleOrder`](#fixedmainscheduleorder) - Defines the schedules to be run for the [`FixedMain`] schedule, including
- [`FixedPostUpdate`](#fixedpostupdate) - The schedule that runs after the [`FixedUpdate`] schedule, for reacting
- [`FixedPreUpdate`](#fixedpreupdate) - The schedule that contains logic that must run before [`FixedUpdate`].
- [`FixedUpdate`](#fixedupdate) - The schedule that contains most gameplay logic, which runs at a fixed rate rather than every render frame.
- [`Last`](#last) - Runs last in the schedule.
- [`Main`](#main) - The schedule that contains the app logic that is evaluated each tick of [`App::update()`].
- [`MainScheduleOrder`](#mainscheduleorder) - Defines the schedules to be run for the [`Main`] schedule, including
- [`MainSchedulePlugin`](#mainscheduleplugin) - Initializes the [`Main`] schedule, sub schedules, and resources for a given [`App`].
- [`PostStartup`](#poststartup) - The schedule that runs once after [`Startup`].
- [`PostUpdate`](#postupdate) - The schedule that contains logic that must run after [`Update`]. For example, synchronizing "local transforms" in a hierarchy
- [`PreStartup`](#prestartup) - The schedule that runs before [`Startup`].
- [`PreUpdate`](#preupdate) - The schedule that contains logic that must run before [`Update`]. For example, a system that reads raw keyboard
- [`RunFixedMainLoop`](#runfixedmainloop) - Runs the [`FixedMain`] schedule in a loop according until all relevant elapsed time has been "consumed".
- [`SpawnScene`](#spawnscene) - The schedule that contains scene spawning.
- [`Startup`](#startup) - The schedule that runs once when the app starts.
- [`TransformGizmoRenderStep`](#transformgizmorenderstep) - A System set that runs all systems needed to render the transform gizmo to the screen, used in the `bevy_gizmos_render` crate
- [`Update`](#update) - The schedule that contains any app logic that must run once per render frame.

**Enums**

- [`RunFixedMainLoopSystems`](#runfixedmainloopsystems) - Set enum for the systems that want to run inside [`RunFixedMainLoop`],
- [`SceneSpawnerSystems`](#scenespawnersystems) - Set enum for the systems relating to scene spawning.

---

## bevy_app::main_schedule::AnimationSystems

*Struct*

Animation system set. This exists in [`PostUpdate`].

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_app::main_schedule::First

*Struct*

Runs first in the schedule.

See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_app::main_schedule::FixedFirst

*Struct*

Runs first in the [`FixedMain`] schedule.

See the [`FixedMain`] schedule for details on how fixed updates work.
See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_app::main_schedule::FixedLast

*Struct*

The schedule that runs last in [`FixedMain`]

See the [`FixedMain`] schedule for details on how fixed updates work.
See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_app::main_schedule::FixedMain

*Struct*

The schedule that contains systems which only run after a fixed period of time has elapsed.

This is run by the [`RunFixedMainLoop`] schedule. If you need to order your variable timestep systems
before or after the fixed update logic, use the [`RunFixedMainLoopSystems`] system set.

Frequency of execution is configured by inserting `Time<Fixed>` resource, 64 Hz by default.
See [this example](https://github.com/bevyengine/bevy/blob/latest/examples/time/time.rs).

See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Methods:**

- `fn run_fixed_main(world: & mut World)` - A system that runs the fixed timestep's "main schedule"

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`



## bevy_app::main_schedule::FixedMainScheduleOrder

*Struct*

Defines the schedules to be run for the [`FixedMain`] schedule, including
their order.

**Fields:**
- `labels: alloc::vec::Vec<bevy_ecs::InternedScheduleLabel>` - The labels to run for the [`FixedMain`] schedule (in the order they will be run).

**Methods:**

- `fn insert_after<impl ScheduleLabel, impl ScheduleLabel>(self: & mut Self, after: impl Trait, schedule: impl Trait)` - Adds the given `schedule` after the `after` schedule
- `fn insert_before<impl ScheduleLabel, impl ScheduleLabel>(self: & mut Self, before: impl Trait, schedule: impl Trait)` - Adds the given `schedule` before the `before` schedule

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_app::main_schedule::FixedPostUpdate

*Struct*

The schedule that runs after the [`FixedUpdate`] schedule, for reacting
to changes made in the main update logic.

See the [`FixedMain`] schedule for details on how fixed updates work.
See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_app::main_schedule::FixedPreUpdate

*Struct*

The schedule that contains logic that must run before [`FixedUpdate`].

See the [`FixedMain`] schedule for details on how fixed updates work.
See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`



## bevy_app::main_schedule::FixedUpdate

*Struct*

The schedule that contains most gameplay logic, which runs at a fixed rate rather than every render frame.
For logic that should run once per render frame, use the [`Update`] schedule instead.

Examples of systems that should run at a fixed rate include (but are not limited to):
- Physics
- AI
- Networking
- Game rules

See the [`Update`] schedule for examples of systems that *should not* use this schedule.
See the [`FixedMain`] schedule for details on how fixed updates work.
See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`



## bevy_app::main_schedule::Last

*Struct*

Runs last in the schedule.

See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_app::main_schedule::Main

*Struct*

The schedule that contains the app logic that is evaluated each tick of [`App::update()`].

By default, it will run the following schedules in the given order:

On the first run of the schedule (and only on the first run), it will run:
* [`StateTransition`] [^1]
     * This means that [`OnEnter(MyState::Foo)`] will be called *before* [`PreStartup`]
       if `MyState` was added to the app with `MyState::Foo` as the initial state,
       as well as [`OnEnter(MyComputedState)`] if it `compute`s to `Some(Self)` in `MyState::Foo`.
     * If you want to run systems before any state transitions, regardless of which state is the starting state,
       for example, for registering required components, you can add your own custom startup schedule
       before [`StateTransition`]. See [`MainScheduleOrder::insert_startup_before`] for more details.
* [`PreStartup`]
* [`Startup`]
* [`PostStartup`]

Then it will run:
* [`First`]
* [`PreUpdate`]
* [`StateTransition`] [^1]
* [`RunFixedMainLoop`]
    * This will run [`FixedMain`] zero to many times, based on how much time has elapsed.
* [`Update`]
* [`SpawnScene`]
* [`PostUpdate`]
* [`Last`]

# Rendering

Note rendering is not executed in the main schedule by default.
Instead, rendering is performed in a separate [`SubApp`]
which exchanges data with the main app in between the main schedule runs.

See [`RenderPlugin`] and [`PipelinedRenderingPlugin`] for more details.

[^1]: [`StateTransition`] is inserted only if you have `bevy_state` feature enabled. It is enabled in `default` features.

[`StateTransition`]: https://docs.rs/bevy/latest/bevy/prelude/struct.StateTransition.html
[`OnEnter(MyState::Foo)`]: https://docs.rs/bevy/latest/bevy/prelude/struct.OnEnter.html
[`OnEnter(MyComputedState)`]: https://docs.rs/bevy/latest/bevy/prelude/struct.OnEnter.html
[`RenderPlugin`]: https://docs.rs/bevy/latest/bevy/render/struct.RenderPlugin.html
[`PipelinedRenderingPlugin`]: https://docs.rs/bevy/latest/bevy/render/pipelined_rendering/struct.PipelinedRenderingPlugin.html
[`SubApp`]: crate::SubApp

**Unit Struct**

**Methods:**

- `fn run_main(world: & mut World, run_at_least_once: Local<bool>)` - A system that runs the "main schedule"

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`



## bevy_app::main_schedule::MainScheduleOrder

*Struct*

Defines the schedules to be run for the [`Main`] schedule, including
their order.

**Fields:**
- `labels: alloc::vec::Vec<bevy_ecs::InternedScheduleLabel>` - The labels to run for the main phase of the [`Main`] schedule (in the order they will be run).
- `startup_labels: alloc::vec::Vec<bevy_ecs::InternedScheduleLabel>` - The labels to run for the startup phase of the [`Main`] schedule (in the order they will be run).

**Methods:**

- `fn insert_after<impl ScheduleLabel, impl ScheduleLabel>(self: & mut Self, after: impl Trait, schedule: impl Trait)` - Adds the given `schedule` after the `after` schedule in the main list of schedules.
- `fn insert_before<impl ScheduleLabel, impl ScheduleLabel>(self: & mut Self, before: impl Trait, schedule: impl Trait)` - Adds the given `schedule` before the `before` schedule in the main list of schedules.
- `fn insert_startup_after<impl ScheduleLabel, impl ScheduleLabel>(self: & mut Self, after: impl Trait, schedule: impl Trait)` - Adds the given `schedule` after the `after` schedule in the list of startup schedules.
- `fn insert_startup_before<impl ScheduleLabel, impl ScheduleLabel>(self: & mut Self, before: impl Trait, schedule: impl Trait)` - Adds the given `schedule` before the `before` schedule in the list of startup schedules.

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



## bevy_app::main_schedule::MainSchedulePlugin

*Struct*

Initializes the [`Main`] schedule, sub schedules, and resources for a given [`App`].

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_app::main_schedule::PostStartup

*Struct*

The schedule that runs once after [`Startup`].

See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_app::main_schedule::PostUpdate

*Struct*

The schedule that contains logic that must run after [`Update`]. For example, synchronizing "local transforms" in a hierarchy
to "global" absolute transforms. This enables the [`PostUpdate`] transform-sync system to react to "local transform" changes in
[`Update`] without the [`Update`] systems needing to know about (or add scheduler dependencies for) the "global transform sync system".

[`PostUpdate`] exists to do "engine/plugin response work" to things that happened in [`Update`].
[`PostUpdate`] abstracts out "implementation details" from users defining systems in [`Update`].

See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`



## bevy_app::main_schedule::PreStartup

*Struct*

The schedule that runs before [`Startup`].

See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_app::main_schedule::PreUpdate

*Struct*

The schedule that contains logic that must run before [`Update`]. For example, a system that reads raw keyboard
input OS events into a `Messages` resource. This enables systems in [`Update`] to consume the messages from the `Messages`
resource without actually knowing about (or taking a direct scheduler dependency on) the "os-level keyboard event system".

[`PreUpdate`] exists to do "engine/plugin preparation work" that ensures the APIs consumed in [`Update`] are "ready".
[`PreUpdate`] abstracts out "pre work implementation details".

See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`



## bevy_app::main_schedule::RunFixedMainLoop

*Struct*

Runs the [`FixedMain`] schedule in a loop according until all relevant elapsed time has been "consumed".

If you need to order your variable timestep systems before or after
the fixed update logic, use the [`RunFixedMainLoopSystems`] system set.

Note that in contrast to most other Bevy schedules, systems added directly to
[`RunFixedMainLoop`] will *not* be parallelized between each other.

See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_app::main_schedule::RunFixedMainLoopSystems

*Enum*

Set enum for the systems that want to run inside [`RunFixedMainLoop`],
but before or after the fixed update logic. Systems in this set
will run exactly once per frame, regardless of the number of fixed updates.
They will also run under a variable timestep.

This is useful for handling things that need to run every frame, but
also need to be read by the fixed update logic. See the individual variants
for examples of what kind of systems should be placed in each.

Note that in contrast to most other Bevy schedules, systems added directly to
[`RunFixedMainLoop`] will *not* be parallelized between each other.

**Variants:**
- `BeforeFixedMainLoop` - Runs before the fixed update logic.
- `FixedMainLoop` - Contains the fixed update logic.
- `AfterFixedMainLoop` - Runs after the fixed update logic.

**Traits:** Copy, Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_app::main_schedule::SceneSpawnerSystems

*Enum*

Set enum for the systems relating to scene spawning.

**Variants:**
- `WorldInstanceSpawn` - Bevy's original scene system.
- `SceneSpawn` - Bevy's next-generation scene system

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_app::main_schedule::SpawnScene

*Struct*

The schedule that contains scene spawning.

This runs after [`Update`] and before [`PostUpdate`]. See the [`Main`] schedule for more details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`



## bevy_app::main_schedule::Startup

*Struct*

The schedule that runs once when the app starts.

See the [`Main`] schedule for some details about how schedules are run.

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
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_app::main_schedule::TransformGizmoRenderStep

*Struct*

A System set that runs all systems needed to render the transform gizmo to the screen, used in the `bevy_gizmos_render` crate
This is defined here since it is used by many other
bevy crates to specify system orderings.
This is used for Bevy's Transform Gizmo and any other gizmo that render similar to it.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_app::main_schedule::Update

*Struct*

The schedule that contains any app logic that must run once per render frame.
For most gameplay logic, consider using [`FixedUpdate`] instead.

Examples of systems that should run once per render frame include (but are not limited to):
- UI
- Input handling
- Audio control

See the [`FixedUpdate`] schedule for examples of systems that *should not* use this schedule.
See the [`Main`] schedule for some details about how schedules are run.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`



