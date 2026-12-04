**bevy_time > timer > Timer**

# Module: timer::Timer

## Contents

**Functions**

- [`elapsed`](#elapsed) - Returns the time elapsed on the timer. Guaranteed to be between 0.0 and `duration`.
- [`from_seconds`](#from_seconds) - Creates a new timer with a given duration in seconds.
- [`just_finished`](#just_finished) - Returns `true` only on the tick the timer reached its duration.
- [`pause`](#pause) - Pauses the Timer. Disables the ticking of the timer.
- [`tick`](#tick) - Advance the timer by `delta` seconds.
- [`times_finished_this_tick`](#times_finished_this_tick) - Returns the number of times a repeating timer

---

## bevy_time::timer::Timer::elapsed

*Function*

Returns the time elapsed on the timer. Guaranteed to be between 0.0 and `duration`.
Will only equal `duration` when the timer is finished and non repeating.

See also [`Stopwatch::elapsed`](Stopwatch::elapsed).

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut timer = Timer::from_seconds(1.0, TimerMode::Once);
timer.tick(Duration::from_secs_f32(0.5));
assert_eq!(timer.elapsed(), Duration::from_secs_f32(0.5));
```

```rust
fn elapsed(self: &Self) -> Duration
```



## bevy_time::timer::Timer::from_seconds

*Function*

Creates a new timer with a given duration in seconds.

# Example
```
# use bevy_time::*;
let mut timer = Timer::from_seconds(1.0, TimerMode::Once);
```

```rust
fn from_seconds(duration: f32, mode: TimerMode) -> Self
```



## bevy_time::timer::Timer::just_finished

*Function*

Returns `true` only on the tick the timer reached its duration.

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut timer = Timer::from_seconds(1.0, TimerMode::Once);
timer.tick(Duration::from_secs_f32(1.5));
assert!(timer.just_finished());
timer.tick(Duration::from_secs_f32(0.5));
assert!(!timer.just_finished());
```

```rust
fn just_finished(self: &Self) -> bool
```



## bevy_time::timer::Timer::pause

*Function*

Pauses the Timer. Disables the ticking of the timer.

See also [`Stopwatch::pause`](Stopwatch::pause).

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut timer = Timer::from_seconds(1.0, TimerMode::Once);
timer.pause();
timer.tick(Duration::from_secs_f32(0.5));
assert_eq!(timer.elapsed_secs(), 0.0);
```

```rust
fn pause(self: & mut Self)
```



## bevy_time::timer::Timer::tick

*Function*

Advance the timer by `delta` seconds.
Non repeating timer will clamp at duration.
Repeating timer will wrap around.
Will not affect paused timers.

See also [`Stopwatch::tick`](Stopwatch::tick).

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut timer = Timer::from_seconds(1.0, TimerMode::Once);
let mut repeating = Timer::from_seconds(1.0, TimerMode::Repeating);
timer.tick(Duration::from_secs_f32(1.5));
repeating.tick(Duration::from_secs_f32(1.5));
assert_eq!(timer.elapsed_secs(), 1.0);
assert_eq!(repeating.elapsed_secs(), 0.5);
```

```rust
fn tick(self: & mut Self, delta: Duration) -> &Self
```



## bevy_time::timer::Timer::times_finished_this_tick

*Function*

Returns the number of times a repeating timer
finished during the last [`tick`](Timer<T>::tick) call.

For non repeating-timers, this method will only ever
return 0 or 1.

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut timer = Timer::from_seconds(1.0, TimerMode::Repeating);
timer.tick(Duration::from_secs_f32(6.0));
assert_eq!(timer.times_finished_this_tick(), 6);
timer.tick(Duration::from_secs_f32(2.0));
assert_eq!(timer.times_finished_this_tick(), 2);
timer.tick(Duration::from_secs_f32(0.5));
assert_eq!(timer.times_finished_this_tick(), 0);
```

```rust
fn times_finished_this_tick(self: &Self) -> u32
```



