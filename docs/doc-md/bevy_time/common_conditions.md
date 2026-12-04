**bevy_time > common_conditions**

# Module: common_conditions

## Contents

**Functions**

- [`on_real_timer`](#on_real_timer) - Run condition that is active on a regular time interval,
- [`on_timer`](#on_timer) - Run condition that is active on a regular time interval, using [`Time`] to advance
- [`once_after_delay`](#once_after_delay) - Run condition that is active *once* after the specified delay,
- [`once_after_real_delay`](#once_after_real_delay) - Run condition that is active *once* after the specified delay,
- [`paused`](#paused) - Run condition that is active when the [`Time<Virtual>`] clock is paused.
- [`repeating_after_delay`](#repeating_after_delay) - Run condition that is active *indefinitely* after the specified delay,
- [`repeating_after_real_delay`](#repeating_after_real_delay) - Run condition that is active *indefinitely* after the specified delay,

---

## bevy_time::common_conditions::on_real_timer

*Function*

Run condition that is active on a regular time interval,
using [`Time<Real>`] to advance the timer.
The timer ticks are not scaled.

```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup, Update};
# use bevy_ecs::schedule::IntoScheduleConfigs;
# use core::time::Duration;
# use bevy_time::common_conditions::on_real_timer;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Update,
            tick.run_if(on_real_timer(Duration::from_secs(1))),
        )
        .run();
}
fn tick() {
    // ran once a second
}
```

Note that this does **not** guarantee that systems will run at exactly the
specified interval. If delta time is larger than the specified `duration` then
the system will only run once even though the timer may have completed multiple
times. This condition should only be used with large time durations (relative to
delta time).

For more accurate timers, use the [`Timer`] class directly (see
[`Timer::times_finished_this_tick`] to address the problem mentioned above), or
use fixed timesteps that allow systems to run multiple times per frame.

```rust
fn on_real_timer(duration: core::time::Duration) -> impl Trait
```



## bevy_time::common_conditions::on_timer

*Function*

Run condition that is active on a regular time interval, using [`Time`] to advance
the timer. The timer ticks at the rate of [`Time::relative_speed`].

```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup, Update};
# use bevy_ecs::schedule::IntoScheduleConfigs;
# use core::time::Duration;
# use bevy_time::common_conditions::on_timer;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Update,
            tick.run_if(on_timer(Duration::from_secs(1))),
        )
    .run();
}
fn tick() {
    // ran once a second
}
```

Note that this does **not** guarantee that systems will run at exactly the
specified interval. If delta time is larger than the specified `duration` then
the system will only run once even though the timer may have completed multiple
times. This condition should only be used with large time durations (relative to
delta time).

For more accurate timers, use the [`Timer`] class directly (see
[`Timer::times_finished_this_tick`] to address the problem mentioned above), or
use fixed timesteps that allow systems to run multiple times per frame.

```rust
fn on_timer(duration: core::time::Duration) -> impl Trait
```



## bevy_time::common_conditions::once_after_delay

*Function*

Run condition that is active *once* after the specified delay,
using [`Time`] to advance the timer.
The timer ticks at the rate of [`Time::relative_speed`].

```rust,no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup, Update};
# use bevy_ecs::schedule::IntoScheduleConfigs;
# use core::time::Duration;
# use bevy_time::common_conditions::once_after_delay;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Update,
            tick.run_if(once_after_delay(Duration::from_secs(1))),
        )
    .run();
}
fn tick() {
    // ran once, after a second
}
```

```rust
fn once_after_delay(duration: core::time::Duration) -> impl Trait
```



## bevy_time::common_conditions::once_after_real_delay

*Function*

Run condition that is active *once* after the specified delay,
using [`Time<Real>`] to advance the timer.
The timer ticks are not scaled.

```rust,no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup, Update};
# use bevy_ecs::schedule::IntoScheduleConfigs;
# use core::time::Duration;
# use bevy_time::common_conditions::once_after_delay;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Update,
            tick.run_if(once_after_delay(Duration::from_secs(1))),
        )
    .run();
}
fn tick() {
    // ran once, after a second
}
```

```rust
fn once_after_real_delay(duration: core::time::Duration) -> impl Trait
```



## bevy_time::common_conditions::paused

*Function*

Run condition that is active when the [`Time<Virtual>`] clock is paused.
Use [`bevy_ecs::schedule::common_conditions::not`] to make it active when
it's not paused.

```rust,no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup, Update};
# use bevy_ecs::schedule::{common_conditions::not, IntoScheduleConfigs};
# use bevy_time::common_conditions::paused;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Update,
            (
                is_paused.run_if(paused),
                not_paused.run_if(not(paused)),
            )
        )
    .run();
}
fn is_paused() {
    // ran when time is paused
}

fn not_paused() {
    // ran when time is not paused
}
```

```rust
fn paused(time: bevy_ecs::system::Res<crate::Time<crate::Virtual>>) -> bool
```



## bevy_time::common_conditions::repeating_after_delay

*Function*

Run condition that is active *indefinitely* after the specified delay,
using [`Time`] to advance the timer.
The timer ticks at the rate of [`Time::relative_speed`].

```rust,no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup, Update};
# use bevy_ecs::schedule::IntoScheduleConfigs;
# use core::time::Duration;
# use bevy_time::common_conditions::repeating_after_delay;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Update,
            tick.run_if(repeating_after_delay(Duration::from_secs(1))),
        )
    .run();
}
fn tick() {
    // ran every frame, after a second
}
```

```rust
fn repeating_after_delay(duration: core::time::Duration) -> impl Trait
```



## bevy_time::common_conditions::repeating_after_real_delay

*Function*

Run condition that is active *indefinitely* after the specified delay,
using [`Time<Real>`] to advance the timer.
The timer ticks are not scaled.

```rust,no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, PluginGroup, Update};
# use bevy_ecs::schedule::IntoScheduleConfigs;
# use core::time::Duration;
# use bevy_time::common_conditions::repeating_after_real_delay;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Update,
            tick.run_if(repeating_after_real_delay(Duration::from_secs(1))),
        )
    .run();
}
fn tick() {
    // ran every frame, after a second
}
```

```rust
fn repeating_after_real_delay(duration: core::time::Duration) -> impl Trait
```



