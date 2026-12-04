**bevy_ecs > schedule > schedule > Schedules**

# Module: schedule::schedule::Schedules

## Contents

**Functions**

- [`add_systems`](#add_systems) - Adds one or more systems to the [`Schedule`] matching the provided [`ScheduleLabel`].

---

## bevy_ecs::schedule::schedule::Schedules::add_systems

*Function*

Adds one or more systems to the [`Schedule`] matching the provided [`ScheduleLabel`].

```rust
fn add_systems<M, impl ScheduleLabel, impl IntoScheduleConfigs<ScheduleSystem, M>>(self: & mut Self, schedule: impl Trait, systems: impl Trait) -> & mut Self
```



