**bevy_app > schedule_runner**

# Module: schedule_runner

## Contents

**Structs**

- [`ScheduleRunnerPlugin`](#schedulerunnerplugin) - Configures an [`App`] to run its [`Schedule`](bevy_ecs::schedule::Schedule) according to a given

**Enums**

- [`RunMode`](#runmode) - Determines the method used to run an [`App`]'s [`Schedule`](bevy_ecs::schedule::Schedule).

---

## bevy_app::schedule_runner::RunMode

*Enum*

Determines the method used to run an [`App`]'s [`Schedule`](bevy_ecs::schedule::Schedule).

It is used in the [`ScheduleRunnerPlugin`].

**Variants:**
- `Loop{ wait: Option<core::time::Duration> }` - Indicates that the [`App`]'s schedule should run repeatedly.
- `Once` - Indicates that the [`App`]'s schedule should run only once.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_app::schedule_runner::ScheduleRunnerPlugin

*Struct*

Configures an [`App`] to run its [`Schedule`](bevy_ecs::schedule::Schedule) according to a given
[`RunMode`].

[`ScheduleRunnerPlugin`] is included in the
[`MinimalPlugins`](https://docs.rs/bevy/latest/bevy/struct.MinimalPlugins.html) plugin group.

[`ScheduleRunnerPlugin`] is *not* included in the
[`DefaultPlugins`](https://docs.rs/bevy/latest/bevy/struct.DefaultPlugins.html) plugin group
which assumes that the [`Schedule`](bevy_ecs::schedule::Schedule) will be executed by other means:
typically, the `winit` event loop
(see [`WinitPlugin`](https://docs.rs/bevy/latest/bevy/winit/struct.WinitPlugin.html))
executes the schedule making [`ScheduleRunnerPlugin`] unnecessary.

**Fields:**
- `run_mode: RunMode` - Determines whether the [`Schedule`](bevy_ecs::schedule::Schedule) is run once or repeatedly.

**Methods:**

- `fn run_once() -> Self` - See [`RunMode::Once`].
- `fn run_loop(wait_duration: Duration) -> Self` - See [`RunMode::Loop`].

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



