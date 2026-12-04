**bevy_ecs > schedule > schedule > Schedule**

# Module: schedule::schedule::Schedule

## Contents

**Functions**

- [`add_systems`](#add_systems) - Add a collection of systems to the schedule.
- [`check_change_ticks`](#check_change_ticks) - Iterates the change ticks of all systems in the schedule and clamps any older than
- [`configure_sets`](#configure_sets) - Configures a collection of system sets in this schedule, adding them if they does not exist.
- [`initialize`](#initialize) - Initializes any newly-added systems and conditions, rebuilds the executable schedule,
- [`label`](#label) - Returns the [`InternedScheduleLabel`] for this `Schedule`,
- [`new`](#new) - Constructs an empty `Schedule`.
- [`run`](#run) - Runs all systems in this schedule on the `world`, using its current execution strategy.

---

## bevy_ecs::schedule::schedule::Schedule::add_systems

*Function*

Add a collection of systems to the schedule.

```rust
fn add_systems<M, impl IntoScheduleConfigs<ScheduleSystem, M>>(self: & mut Self, systems: impl Trait) -> & mut Self
```



## bevy_ecs::schedule::schedule::Schedule::check_change_ticks

*Function*

Iterates the change ticks of all systems in the schedule and clamps any older than
[`MAX_CHANGE_AGE`](crate::change_detection::MAX_CHANGE_AGE).
This prevents overflow and thus prevents false positives.

```rust
fn check_change_ticks(self: & mut Self, check: CheckChangeTicks)
```



## bevy_ecs::schedule::schedule::Schedule::configure_sets

*Function*

Configures a collection of system sets in this schedule, adding them if they does not exist.

```rust
fn configure_sets<M, impl IntoScheduleConfigs<InternedSystemSet, M>>(self: & mut Self, sets: impl Trait) -> & mut Self
```



## bevy_ecs::schedule::schedule::Schedule::initialize

*Function*

Initializes any newly-added systems and conditions, rebuilds the executable schedule,
and re-initializes the executor.

Moves all systems and run conditions out of the [`ScheduleGraph`]. If the schedule is built
successfully, returns [`Some`] with the metadata. If the schedule has previously been built
successfully, returns [`None`].

```rust
fn initialize(self: & mut Self, world: & mut World) -> Result<Option<ScheduleBuildMetadata>, ScheduleBuildError>
```



## bevy_ecs::schedule::schedule::Schedule::label

*Function*

Returns the [`InternedScheduleLabel`] for this `Schedule`,
corresponding to the [`ScheduleLabel`] this schedule was created with.

```rust
fn label(self: &Self) -> InternedScheduleLabel
```



## bevy_ecs::schedule::schedule::Schedule::new

*Function*

Constructs an empty `Schedule`.

```rust
fn new<impl ScheduleLabel>(label: impl Trait) -> Self
```



## bevy_ecs::schedule::schedule::Schedule::run

*Function*

Runs all systems in this schedule on the `world`, using its current execution strategy.

```rust
fn run(self: & mut Self, world: & mut World)
```



