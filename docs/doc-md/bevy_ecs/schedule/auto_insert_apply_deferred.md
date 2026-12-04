**bevy_ecs > schedule > auto_insert_apply_deferred**

# Module: schedule::auto_insert_apply_deferred

## Contents

**Structs**

- [`AutoInsertApplyDeferredPass`](#autoinsertapplydeferredpass) - A [`ScheduleBuildPass`] that inserts [`ApplyDeferred`] systems into the schedule graph
- [`IgnoreDeferred`](#ignoredeferred) - If added to a dependency edge, the edge will not be considered for auto sync point insertions.

---

## bevy_ecs::schedule::auto_insert_apply_deferred::AutoInsertApplyDeferredPass

*Struct*

A [`ScheduleBuildPass`] that inserts [`ApplyDeferred`] systems into the schedule graph
when there are [`Deferred`](crate::prelude::Deferred)
in one system and there are ordering dependencies on that system. [`Commands`](crate::system::Commands) is one
such deferred buffer.

This pass is typically automatically added to the schedule. You can disable this by setting
[`ScheduleBuildSettings::auto_insert_apply_deferred`](crate::schedule::ScheduleBuildSettings::auto_insert_apply_deferred)
to `false`. You may want to disable this if you only want to sync deferred params at the end of the schedule,
or want to manually insert all your sync points.

**Trait Implementations:**

- **ScheduleBuildPass**
  - `fn add_dependency(self: & mut Self, from: NodeId, to: NodeId, options: Option<&<Self as >::EdgeOptions>)`
  - `fn build(self: & mut Self, _world: & mut World, graph: & mut ScheduleGraph, dependency_flattened: FlattenedDependencies) -> Result<(), ScheduleBuildError>`
  - `fn collapse_set(self: & mut Self, set: SystemSetKey, systems: &IndexSet<SystemKey, FixedHasher>, dependency_flattening: &DiGraph<NodeId>) -> impl Trait`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::schedule::auto_insert_apply_deferred::IgnoreDeferred

*Struct*

If added to a dependency edge, the edge will not be considered for auto sync point insertions.

**Unit Struct**



