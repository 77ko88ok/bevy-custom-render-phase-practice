**bevy_ecs > schedule > schedule > ScheduleGraph**

# Module: schedule::schedule::ScheduleGraph

## Contents

**Functions**

- [`build_schedule`](#build_schedule) - Builds an execution-optimized [`SystemSchedule`] from the current state

---

## bevy_ecs::schedule::schedule::ScheduleGraph::build_schedule

*Function*

Builds an execution-optimized [`SystemSchedule`] from the current state
of the graph. Also returns any warnings that were generated during the
build process.

This method also
- checks for dependency or hierarchy cycles
- checks for system access conflicts and reports ambiguities

```rust
fn build_schedule(self: & mut Self, world: & mut World, ignored_ambiguities: &BTreeSet<ComponentId>) -> Result<(SystemSchedule, ScheduleBuildMetadata), ScheduleBuildError>
```



