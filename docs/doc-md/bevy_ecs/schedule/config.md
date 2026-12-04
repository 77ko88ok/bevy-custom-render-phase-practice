**bevy_ecs > schedule > config**

# Module: schedule::config

## Contents

**Structs**

- [`ScheduleConfig`](#scheduleconfig) - Stores configuration for a single generic node (a system or a system set)

**Enums**

- [`ScheduleConfigs`](#scheduleconfigs) - Single or nested configurations for [`Schedulable`]s.

**Traits**

- [`IntoScheduleConfigs`](#intoscheduleconfigs) - Types that can convert into a [`ScheduleConfigs`].
- [`Schedulable`](#schedulable) - Stores data to differentiate different schedulable structs.

---

## bevy_ecs::schedule::config::IntoScheduleConfigs

*Trait*

Types that can convert into a [`ScheduleConfigs`].

This trait is implemented for "systems" (functions whose arguments all implement
[`SystemParam`](crate::system::SystemParam)), or tuples thereof.
It is a common entry point for system configurations.

# Usage notes

This trait should only be used as a bound for trait implementations or as an
argument to a function. If system configs need to be returned from a
function or stored somewhere, use [`ScheduleConfigs`] instead of this trait.

# Examples

```
# use bevy_ecs::{schedule::IntoScheduleConfigs, system::ScheduleSystem};
# struct AppMock;
# struct Update;
# impl AppMock {
#     pub fn add_systems<M>(
#         &mut self,
#         schedule: Update,
#         systems: impl IntoScheduleConfigs<ScheduleSystem, M>,
#    ) -> &mut Self { self }
# }
# let mut app = AppMock;

fn handle_input() {}

fn update_camera() {}
fn update_character() {}

app.add_systems(
    Update,
    (
        handle_input,
        (update_camera, update_character).after(handle_input)
    )
);
```

**Methods:**

- `into_configs`: Convert into a [`ScheduleConfigs`].
- `in_set`: Add these systems to the provided `set`.
- `before`: Runs before all systems in `set`. If `self` has any systems that produce [`Commands`](crate::system::Commands)
- `after`: Run after all systems in `set`. If `set` has any systems that produce [`Commands`](crate::system::Commands)
- `before_ignore_deferred`: Run before all systems in `set`.
- `after_ignore_deferred`: Run after all systems in `set`.
- `before_weak`: Run before the systems in `set` that `self` actually conflicts with, leaving the rest
- `after_weak`: Run after the systems in `set` that `self` actually conflicts with, leaving the rest
- `distributive_run_if`: Add a run condition to each contained system.
- `run_if`: Run the systems only if the [`SystemCondition`] is `true`.
- `ambiguous_with`: Suppress warnings and errors that would result from these systems having ambiguities
- `ambiguous_with_all`: Suppress warnings and errors that would result from these systems having ambiguities
- `chain`: Treat this collection as a sequence of systems.
- `chain_ignore_deferred`: Treat this collection as a sequence of systems.
- `chain_weak`: Treat this collection as a sequence, but only order successive systems that actually



## bevy_ecs::schedule::config::Schedulable

*Trait*

Stores data to differentiate different schedulable structs.

**Methods:**

- `Metadata`: Additional data used to configure independent scheduling. Stored in [`ScheduleConfig`].
- `GroupMetadata`: Additional data used to configure a schedulable group. Stored in [`ScheduleConfigs`].
- `into_config`: Initializes a configuration from this node.



## bevy_ecs::schedule::config::ScheduleConfig

*Struct*

Stores configuration for a single generic node (a system or a system set)

The configuration includes the node itself, scheduling metadata
(hierarchy: in which sets is the node contained,
dependencies: before/after which other nodes should this node run)
and the run conditions associated with this node.

**Generic Parameters:**
- T



## bevy_ecs::schedule::config::ScheduleConfigs

*Enum*

Single or nested configurations for [`Schedulable`]s.

**Generic Parameters:**
- T

**Variants:**
- `ScheduleConfig(ScheduleConfig<T>)` - Configuration for a single [`Schedulable`].
- `Configs{ configs: alloc::vec::Vec<ScheduleConfigs<T>>, collective_conditions: alloc::vec::Vec<crate::BoxedCondition>, metadata: <T as >::GroupMetadata }` - Configuration for a tuple of nested `Configs` instances.

**Methods:**

- `fn in_set_inner(self: & mut Self, set: InternedSystemSet)` - Adds a new boxed system set to the systems.
- `fn run_if_dyn(self: & mut Self, condition: BoxedCondition)` - Adds a new boxed run condition to the systems.

**Trait Implementations:**

- **IntoScheduleConfigs**
  - `fn into_configs(self: Self) -> Self`
  - `fn in_set<impl SystemSet>(self: Self, set: impl Trait) -> Self`
  - `fn before<M, impl IntoSystemSet<M>>(self: Self, set: impl Trait) -> Self`
  - `fn after<M, impl IntoSystemSet<M>>(self: Self, set: impl Trait) -> Self`
  - `fn before_ignore_deferred<M, impl IntoSystemSet<M>>(self: Self, set: impl Trait) -> Self`
  - `fn after_ignore_deferred<M, impl IntoSystemSet<M>>(self: Self, set: impl Trait) -> Self`
  - `fn before_weak<M, impl IntoSystemSet<M>>(self: Self, set: impl Trait) -> Self`
  - `fn after_weak<M, impl IntoSystemSet<M>>(self: Self, set: impl Trait) -> Self`
  - `fn distributive_run_if<M, impl SystemCondition<M> + Clone>(self: Self, condition: impl Trait) -> ScheduleConfigs<T>`
  - `fn run_if<M, impl SystemCondition<M>>(self: Self, condition: impl Trait) -> ScheduleConfigs<T>`
  - `fn ambiguous_with<M, impl IntoSystemSet<M>>(self: Self, set: impl Trait) -> Self`
  - `fn ambiguous_with_all(self: Self) -> Self`
  - `fn chain(self: Self) -> Self`
  - `fn chain_ignore_deferred(self: Self) -> Self`
  - `fn chain_weak(self: Self) -> Self`



