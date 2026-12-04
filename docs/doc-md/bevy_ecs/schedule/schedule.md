**bevy_ecs > schedule > schedule**

# Module: schedule::schedule

## Contents

**Structs**

- [`Schedule`](#schedule) - A collection of systems, and the metadata and executor needed to run them
- [`ScheduleBuildMetadata`](#schedulebuildmetadata) - Metadata about the schedule build process.
- [`ScheduleBuildSettings`](#schedulebuildsettings) - Specifies miscellaneous settings for schedule construction.
- [`ScheduleBuilt`](#schedulebuilt) - An event triggered when a schedule is successfully built.
- [`ScheduleGraph`](#schedulegraph) - Metadata for a [`Schedule`].
- [`ScheduleNotInitialized`](#schedulenotinitialized) - Error to denote that [`Schedule::initialize`] or [`Schedule::run`] has not yet been called for
- [`Schedules`](#schedules) - Resource that stores [`Schedule`]s mapped to [`ScheduleLabel`]s excluding the current running [`Schedule`].

**Enums**

- [`Chain`](#chain) - Chain systems into dependencies
- [`LogLevel`](#loglevel) - Specifies how schedule construction should respond to detecting a certain kind of issue.
- [`ScheduleCleanupPolicy`](#schedulecleanuppolicy) - Policy to use when removing systems.

---

## bevy_ecs::schedule::schedule::Chain

*Enum*

Chain systems into dependencies

**Variants:**
- `Unchained` - Systems are independent. Nodes are allowed to run in any order.
- `Chained(bevy_utils::TypeIdHashMap<alloc::boxed::Box<dyn Any>>)` - Systems are chained. `before -> after` ordering constraints

**Methods:**

- `fn set_chained(self: & mut Self)` - Specify that the systems must be chained.
- `fn set_chained_with_config<T>(self: & mut Self, config: T)` - Specify that the systems must be chained, and add the specified configuration for

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ecs::schedule::schedule::LogLevel

*Enum*

Specifies how schedule construction should respond to detecting a certain kind of issue.

**Variants:**
- `Ignore` - Occurrences are completely ignored.
- `Warn` - Occurrences are logged only.
- `Error` - Occurrences are logged and result in errors.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::schedule::schedule::Schedule

*Struct*

A collection of systems, and the metadata and executor needed to run them
in a certain order under certain conditions.

# Schedule labels

Each schedule has a [`ScheduleLabel`] value. This value is used to uniquely identify the
schedule when added to a [`World`]’s [`Schedules`], and may be used to specify which schedule
a system should be added to.

# Example

Here is an example of a `Schedule` running a "Hello world" system:

```
# use bevy_ecs::prelude::*;
fn hello_world() { println!("Hello world!") }

fn main() {
    let mut world = World::new();
    let mut schedule = Schedule::default();
    schedule.add_systems(hello_world);

    schedule.run(&mut world);
}
```

A schedule can also run several systems in an ordered way:

```
# use bevy_ecs::prelude::*;
fn system_one() { println!("System 1 works!") }
fn system_two() { println!("System 2 works!") }
fn system_three() { println!("System 3 works!") }

fn main() {
    let mut world = World::new();
    let mut schedule = Schedule::default();
    schedule.add_systems((
        system_two,
        system_one.before(system_two),
        system_three.after(system_two),
    ));

    schedule.run(&mut world);
}
```

Schedules are often inserted into a [`World`] and identified by their [`ScheduleLabel`] only:

```
# use bevy_ecs::prelude::*;
use bevy_ecs::schedule::ScheduleLabel;

// Declare a new schedule label.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash, Default)]
struct Update;

// This system shall be part of the schedule.
fn an_update_system() {
    println!("Hello world!");
}

fn main() {
    let mut world = World::new();

    // Add a system to the schedule with that label (creating it automatically).
    world.get_resource_or_init::<Schedules>().add_systems(Update, an_update_system);

    // Run the schedule, and therefore run the system.
    world.run_schedule(Update);
}
```

**Methods:**

- `fn new<impl ScheduleLabel>(label: impl Trait) -> Self` - Constructs an empty `Schedule`.
- `fn is_changed(self: &Self) -> bool` - Returns whether this schedule has been changed since the last time it was built.
- `fn label(self: &Self) -> InternedScheduleLabel` - Returns the [`InternedScheduleLabel`] for this `Schedule`,
- `fn add_systems<M, impl IntoScheduleConfigs<ScheduleSystem, M>>(self: & mut Self, systems: impl Trait) -> & mut Self` - Add a collection of systems to the schedule.
- `fn remove_systems_in_set<M, impl IntoSystemSet<M>>(self: & mut Self, set: impl Trait, world: & mut World, policy: ScheduleCleanupPolicy) -> Result<usize, ScheduleError>` - Removes all systems in a [`SystemSet`]. This will cause the schedule to be rebuilt when
- `fn ignore_ambiguity<M1, M2, S1, S2>(self: & mut Self, a: S1, b: S2) -> & mut Self` - Suppress warnings and errors that would result from systems in these sets having ambiguities
- `fn configure_sets<M, impl IntoScheduleConfigs<InternedSystemSet, M>>(self: & mut Self, sets: impl Trait) -> & mut Self` - Configures a collection of system sets in this schedule, adding them if they does not exist.
- `fn add_build_pass<T>(self: & mut Self, pass: T) -> & mut Self` - Add a custom build pass to the schedule.
- `fn remove_build_pass<T>(self: & mut Self)` - Remove a custom build pass.
- `fn set_build_settings(self: & mut Self, settings: ScheduleBuildSettings) -> & mut Self` - Changes miscellaneous build settings.
- `fn get_build_settings(self: &Self) -> ScheduleBuildSettings` - Returns the schedule's current `ScheduleBuildSettings`.
- `fn set_executor<impl SystemExecutor + 'static>(self: & mut Self, executor: impl Trait) -> & mut Self` - Replaces the schedule's executor.
- `fn set_apply_final_deferred(self: & mut Self, apply_final_deferred: bool) -> & mut Self` - Set whether the schedule applies deferred system buffers on final time or not. This is a catch-all
- `fn run(self: & mut Self, world: & mut World)` - Runs all systems in this schedule on the `world`, using its current execution strategy.
- `fn initialize(self: & mut Self, world: & mut World) -> Result<Option<ScheduleBuildMetadata>, ScheduleBuildError>` - Initializes any newly-added systems and conditions, rebuilds the executable schedule,
- `fn graph(self: &Self) -> &ScheduleGraph` - Returns the [`ScheduleGraph`].
- `fn graph_mut(self: & mut Self) -> & mut ScheduleGraph` - Returns a mutable reference to the [`ScheduleGraph`].
- `fn check_change_ticks(self: & mut Self, check: CheckChangeTicks)` - Iterates the change ticks of all systems in the schedule and clamps any older than
- `fn apply_deferred(self: & mut Self, world: & mut World)` - Directly applies any accumulated [`Deferred`](crate::system::Deferred) system parameters (like [`Commands`](crate::prelude::Commands)) to the `world`.
- `fn systems(self: &Self) -> Result<impl Trait, ScheduleNotInitialized>` - Returns an iterator over all systems in this schedule.
- `fn systems_with_access(self: &Self) -> Result<impl Trait, ScheduleNotInitialized>` - Returns an iterator over all systems with access in this schedule.
- `fn systems_len(self: &Self) -> usize` - Returns the number of systems in this schedule.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self` - Creates a schedule with a default label. Only use in situations where



## bevy_ecs::schedule::schedule::ScheduleBuildMetadata

*Struct*

Metadata about the schedule build process.

**Fields:**
- `warnings: alloc::vec::Vec<ScheduleBuildWarning>` - Warnings about the schedule graph detected by the build process.
- `edges_added_by_build_passes: bevy_platform::HashSet<(SystemKey, SystemKey)>` - Edges added by [`ScheduleBuildPass`]es.



## bevy_ecs::schedule::schedule::ScheduleBuildSettings

*Struct*

Specifies miscellaneous settings for schedule construction.

**Fields:**
- `ambiguity_detection: LogLevel` - Determines whether the presence of ambiguities (systems with conflicting access but indeterminate order)
- `hierarchy_detection: LogLevel` - Determines whether the presence of redundant edges in the hierarchy of system sets is only
- `auto_insert_apply_deferred: bool` - Auto insert [`ApplyDeferred`] systems into the schedule,
- `use_shortnames: bool` - If set to true, node names will be shortened instead of the fully qualified type path.
- `report_sets: bool` - If set to true, report all system sets the conflicting systems are part of.

**Methods:**

- `fn new() -> Self` - Default build settings.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::schedule::schedule::ScheduleBuilt

*Struct*

An event triggered when a schedule is successfully built.

Note: When this event is triggered, the corresponding [`Schedule`] is not present in the world.
So, observers will need to cache whatever data they need from this and access it later once the
schedule is not running.

**Fields:**
- `label: InternedScheduleLabel` - The schedule that was built.
- `build_metadata: ScheduleBuildMetadata` - The metadata for the build process of this schedule.

**Traits:** Event



## bevy_ecs::schedule::schedule::ScheduleCleanupPolicy

*Enum*

Policy to use when removing systems.

**Variants:**
- `RemoveSetAndSystems` - Remove the referenced set and any systems in the set.
- `RemoveSystemsOnly` - Remove only the systems in the set. The set
- `RemoveSetAndSystemsAllowBreakages` - Remove the set and any systems in the set.
- `RemoveSystemsOnlyAllowBreakages` - Remove only the systems in the set.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::schedule::schedule::ScheduleGraph

*Struct*

Metadata for a [`Schedule`].

The order isn't optimized; calling `ScheduleGraph::build_schedule` will return a
`SystemSchedule` where the order is optimized for execution.

**Fields:**
- `systems: Systems` - Container of systems in the schedule.
- `system_sets: SystemSets` - Container of system sets in the schedule.
- `ambiguous_with_all: bevy_platform::HashSet<NodeId>` - Nodes that are allowed to have ambiguous ordering relationship with any other systems.

**Methods:**

- `fn new() -> Self` - Creates an empty [`ScheduleGraph`] with default settings.
- `fn hierarchy(self: &Self) -> &Dag<NodeId>` - Returns the [`Dag`] of the hierarchy.
- `fn dependency(self: &Self) -> &Dag<NodeId>` - Returns the [`Dag`] of the dependencies in the schedule.
- `fn conflicting_systems(self: &Self) -> &ConflictingSystems` - Returns the list of systems that conflict with each other, i.e. have ambiguities in their access.
- `fn systems_in_set(self: &Self, system_set: InternedSystemSet) -> Result<&IndexSet<SystemKey, FixedHasher>, ScheduleError>` - Returns a `Vec` containing all [`SystemKey`]s in a [`SystemSet`].
- `fn remove_systems_in_set<M, impl IntoSystemSet<M>>(self: & mut Self, system_set: impl Trait, policy: ScheduleCleanupPolicy) -> Result<usize, ScheduleError>` - Remove all systems in a set and any dependencies on those systems and set.
- `fn initialize(self: & mut Self, world: & mut World)` - Initializes any newly-added systems and conditions by calling
- `fn build_schedule(self: & mut Self, world: & mut World, ignored_ambiguities: &BTreeSet<ComponentId>) -> Result<(SystemSchedule, ScheduleBuildMetadata), ScheduleBuildError>` - Builds an execution-optimized [`SystemSchedule`] from the current state
- `fn get_node_name(self: &Self, id: &NodeId) -> String` - Returns the name of the node with the given [`NodeId`]. Resolves

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ecs::schedule::schedule::ScheduleNotInitialized

*Struct*

Error to denote that [`Schedule::initialize`] or [`Schedule::run`] has not yet been called for
this schedule.

**Unit Struct**

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::schedule::schedule::Schedules

*Struct*

Resource that stores [`Schedule`]s mapped to [`ScheduleLabel`]s excluding the current running [`Schedule`].

**Fields:**
- `ignored_scheduling_ambiguities: alloc::collections::BTreeSet<crate::ComponentId>` - List of [`ComponentId`]s to ignore when reporting system order ambiguity conflicts

**Methods:**

- `fn new() -> Self` - Constructs an empty `Schedules` with zero initial capacity.
- `fn insert(self: & mut Self, schedule: Schedule) -> Option<Schedule>` - Inserts a labeled schedule into the map.
- `fn reinsert(self: & mut Self, schedule: Schedule) -> Option<Schedule>` - Inserts a labeled schedule into the map.
- `fn remove<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> Option<Schedule>` - Removes the schedule corresponding to the `label` from the map, returning it if it existed.
- `fn remove_temporarily<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> Option<Schedule>` - Removes the schedule corresponding to the `label` from the map, returning it if it existed, tracks.
- `fn remove_entry<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> Option<(InternedScheduleLabel, Schedule)>` - Removes the (schedule, label) pair corresponding to the `label` from the map, returning it if it existed.
- `fn get_temporarily_removed(self: &Self) -> HashSet<InternedScheduleLabel>` - Gets a set of temporarily removed schedules
- `fn get_empty_labels(self: &Self) -> HashSet<InternedScheduleLabel>` - Gets a set of empty schedule labels
- `fn contains<impl ScheduleLabel>(self: &Self, label: impl Trait) -> bool` - Does a schedule with the provided label already exist?
- `fn get<impl ScheduleLabel>(self: &Self, label: impl Trait) -> Option<&Schedule>` - Returns a reference to the schedule associated with `label`, if it exists.
- `fn get_mut<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> Option<& mut Schedule>` - Returns a mutable reference to the schedule associated with `label`, if it exists.
- `fn entry<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> & mut Schedule` - Returns a mutable reference to the schedules associated with `label`, creating one if it doesn't already exist.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over all schedules. Iteration order is undefined.
- `fn iter_mut(self: & mut Self) -> impl Trait` - Returns an iterator over mutable references to all schedules. Iteration order is undefined.
- `fn configure_schedules(self: & mut Self, schedule_build_settings: ScheduleBuildSettings)` - Applies the provided [`ScheduleBuildSettings`] to all schedules.
- `fn allow_ambiguous_component<T>(self: & mut Self, world: & mut World)` - Ignore system order ambiguities caused by conflicts on [`Component`]s of type `T`.
- `fn allow_ambiguous_resource<T>(self: & mut Self, world: & mut World)` - Ignore system order ambiguities caused by conflicts on [`Resource`]s of type `T`.
- `fn iter_ignored_ambiguities(self: &Self) -> impl Trait` - Iterate through the [`ComponentId`]'s that will be ignored.
- `fn print_ignored_ambiguities(self: &Self, components: &Components)` - Prints the names of the components and resources with [`info`]
- `fn add_systems<M, impl ScheduleLabel, impl IntoScheduleConfigs<ScheduleSystem, M>>(self: & mut Self, schedule: impl Trait, systems: impl Trait) -> & mut Self` - Adds one or more systems to the [`Schedule`] matching the provided [`ScheduleLabel`].
- `fn remove_systems_in_set<M, impl ScheduleLabel, impl IntoSystemSet<M>>(self: & mut Self, schedule: impl Trait, set: impl Trait, world: & mut World, policy: ScheduleCleanupPolicy) -> Result<usize, ScheduleError>` - Removes all systems in a [`SystemSet`]. This will cause the schedule to be rebuilt when
- `fn configure_sets<M, impl ScheduleLabel, impl IntoScheduleConfigs<InternedSystemSet, M>>(self: & mut Self, schedule: impl Trait, sets: impl Trait) -> & mut Self` - Configures a collection of system sets in the provided schedule, adding any sets that do not exist.
- `fn ignore_ambiguity<M1, M2, S1, S2, impl ScheduleLabel>(self: & mut Self, schedule: impl Trait, a: S1, b: S2) -> & mut Self` - Suppress warnings and errors that would result from systems in these sets having ambiguities

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



