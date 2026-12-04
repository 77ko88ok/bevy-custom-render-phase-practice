**bevy_time > time > Time**

# Module: time::Time

## Contents

**Functions**

- [`advance_by`](#advance_by) - Advance this clock by adding a `delta` duration to it.
- [`advance_to`](#advance_to) - Advance this clock to a specific `elapsed` time.
- [`delta`](#delta) - Returns how much time has advanced since the last [`update`](#method.update), as a
- [`delta_secs`](#delta_secs) - Returns how much time has advanced since the last [`update`](#method.update), as [`f32`]
- [`delta_secs_f64`](#delta_secs_f64) - Returns how much time has advanced since the last [`update`](#method.update), as [`f64`]
- [`effective_speed`](#effective_speed) - Returns the speed the clock advanced relative to your system clock in
- [`elapsed`](#elapsed) - Returns how much time has advanced since [`startup`](#method.startup), as [`Duration`].
- [`elapsed_secs`](#elapsed_secs) - Returns how much time has advanced since [`startup`](#method.startup), as [`f32`] seconds.
- [`elapsed_secs_f64`](#elapsed_secs_f64) - Returns how much time has advanced since [`startup`](#method.startup), as [`f64`] seconds.
- [`elapsed_secs_wrapped`](#elapsed_secs_wrapped) - Returns how much time has advanced since [`startup`](#method.startup) modulo
- [`first_update`](#first_update) - Returns the [`Instant`] when [`Self::update`] was first called, if it
- [`last_update`](#last_update) - Returns the [`Instant`] when [`Self::update`] was last called, if it
- [`max_delta`](#max_delta) - Returns the maximum amount of time that can be added to this clock by a
- [`new_with`](#new_with) - Create a new clock from context with [`Self::delta`] and [`Self::elapsed`] starting from
- [`overstep`](#overstep) - Returns the amount of overstep time accumulated toward new steps, as
- [`pause`](#pause) - Stops the clock, preventing it from advancing until resumed.
- [`relative_speed`](#relative_speed) - Returns the speed the clock advances relative to your system clock, as [`f32`].
- [`set_max_delta`](#set_max_delta) - Sets the maximum amount of time that can be added to this clock by a
- [`set_relative_speed`](#set_relative_speed) - Sets the speed the clock advances relative to your system clock, given as an [`f32`].
- [`set_timestep`](#set_timestep) - Sets the amount of virtual time that must pass before the fixed timestep
- [`set_wrap_period`](#set_wrap_period) - Sets the modulus used to calculate [`elapsed_wrapped`](#method.elapsed_wrapped).
- [`startup`](#startup) - Returns the [`Instant`] the clock was created.
- [`timestep`](#timestep) - Returns the amount of virtual time that must pass before the fixed
- [`toggle`](#toggle) - Stops the clock if it is running, otherwise resumes the clock.
- [`unpause`](#unpause) - Resumes the clock.
- [`update`](#update) - Updates the internal time measurements.
- [`was_paused`](#was_paused) - Returns `true` if the clock was paused at the start of this update.

---

## bevy_time::time::Time::advance_by

*Function*

Advance this clock by adding a `delta` duration to it.

The added duration will be returned by [`Self::delta`] and
[`Self::elapsed`] will be increased by the duration. Adding
[`Duration::ZERO`] is allowed and will set [`Self::delta`] to zero.

```rust
fn advance_by(self: & mut Self, delta: Duration)
```



## bevy_time::time::Time::advance_to

*Function*

Advance this clock to a specific `elapsed` time.

[`Self::delta()`] will return the amount of time the clock was advanced
and [`Self::elapsed()`] will be the `elapsed` value passed in. Cannot be
used to move time backwards.

# Panics

Panics if `elapsed` is less than `Self::elapsed()`.

```rust
fn advance_to(self: & mut Self, elapsed: Duration)
```



## bevy_time::time::Time::delta

*Function*

Returns how much time has advanced since the last [`update`](#method.update), as a
[`Duration`].

```rust
fn delta(self: &Self) -> Duration
```



## bevy_time::time::Time::delta_secs

*Function*

Returns how much time has advanced since the last [`update`](#method.update), as [`f32`]
seconds.

```rust
fn delta_secs(self: &Self) -> f32
```



## bevy_time::time::Time::delta_secs_f64

*Function*

Returns how much time has advanced since the last [`update`](#method.update), as [`f64`]
seconds.

```rust
fn delta_secs_f64(self: &Self) -> f64
```



## bevy_time::time::Time::effective_speed

*Function*

Returns the speed the clock advanced relative to your system clock in
this update, as [`f32`].

Returns `0.0` if the game was paused. Otherwise returns the multiplier
actually applied to the `raw_delta` this update. This will usually equal
[`relative_speed()`](Self::relative_speed), but if the delta was clamped by
[`max_delta()`](Self::max_delta), it will be less than [`relative_speed()`](Self::relative_speed).

```rust
fn effective_speed(self: &Self) -> f32
```



## bevy_time::time::Time::elapsed

*Function*

Returns how much time has advanced since [`startup`](#method.startup), as [`Duration`].

```rust
fn elapsed(self: &Self) -> Duration
```



## bevy_time::time::Time::elapsed_secs

*Function*

Returns how much time has advanced since [`startup`](#method.startup), as [`f32`] seconds.

**Note:** This is a monotonically increasing value. Its precision will degrade over time.
If you need an `f32` but that precision loss is unacceptable,
use [`elapsed_secs_wrapped`](#method.elapsed_secs_wrapped).

```rust
fn elapsed_secs(self: &Self) -> f32
```



## bevy_time::time::Time::elapsed_secs_f64

*Function*

Returns how much time has advanced since [`startup`](#method.startup), as [`f64`] seconds.

```rust
fn elapsed_secs_f64(self: &Self) -> f64
```



## bevy_time::time::Time::elapsed_secs_wrapped

*Function*

Returns how much time has advanced since [`startup`](#method.startup) modulo
the [`wrap_period`](#method.wrap_period), as [`f32`] seconds.

This method is intended for applications (e.g. shaders) that require an [`f32`] value but
suffer from the gradual precision loss of [`elapsed_secs`](#method.elapsed_secs).

```rust
fn elapsed_secs_wrapped(self: &Self) -> f32
```



## bevy_time::time::Time::first_update

*Function*

Returns the [`Instant`] when [`Self::update`] was first called, if it
exists.

This usually represents when the first app update started.

```rust
fn first_update(self: &Self) -> Option<Instant>
```



## bevy_time::time::Time::last_update

*Function*

Returns the [`Instant`] when [`Self::update`] was last called, if it
exists.

This usually represents when the current app update started.

```rust
fn last_update(self: &Self) -> Option<Instant>
```



## bevy_time::time::Time::max_delta

*Function*

Returns the maximum amount of time that can be added to this clock by a
single update, as [`Duration`].

This is the maximum value [`Self::delta()`] will return and also to
maximum time [`Self::elapsed()`] will be increased by in a single
update.

This ensures that even if no updates happen for an extended amount of time,
the clock will not have a sudden, huge advance all at once. This also indirectly
limits the maximum number of fixed update steps that can run in a single update.

The default value is 250 milliseconds.

```rust
fn max_delta(self: &Self) -> Duration
```



## bevy_time::time::Time::new_with

*Function*

Create a new clock from context with [`Self::delta`] and [`Self::elapsed`] starting from
zero.

```rust
fn new_with(context: T) -> Self
```



## bevy_time::time::Time::overstep

*Function*

Returns the amount of overstep time accumulated toward new steps, as
[`Duration`].

```rust
fn overstep(self: &Self) -> Duration
```



## bevy_time::time::Time::pause

*Function*

Stops the clock, preventing it from advancing until resumed.

```rust
fn pause(self: & mut Self)
```



## bevy_time::time::Time::relative_speed

*Function*

Returns the speed the clock advances relative to your system clock, as [`f32`].
This is known as "time scaling" or "time dilation" in other engines.

```rust
fn relative_speed(self: &Self) -> f32
```



## bevy_time::time::Time::set_max_delta

*Function*

Sets the maximum amount of time that can be added to this clock by a
single update, as [`Duration`].

This is the maximum value [`Self::delta()`] will return and also to
maximum time [`Self::elapsed()`] will be increased by in a single
update.

This is used to ensure that even if the game freezes for a few seconds,
or is suspended for hours or even days, the virtual clock doesn't
suddenly jump forward for that full amount, which would likely cause
gameplay bugs or having to suddenly simulate all the intervening time.

If no updates happen for an extended amount of time, this limit prevents
having a sudden, huge advance all at once. This also indirectly limits
the maximum number of fixed update steps that can run in a single
update.

The default value is 250 milliseconds. If you want to disable this
feature, set the value to [`Duration::MAX`].

# Panics

Panics if `max_delta` is zero.

```rust
fn set_max_delta(self: & mut Self, max_delta: Duration)
```



## bevy_time::time::Time::set_relative_speed

*Function*

Sets the speed the clock advances relative to your system clock, given as an [`f32`].

For example, setting this to `2.0` will make the clock advance twice as fast as your system
clock.

# Panics

Panics if `ratio` is negative or not finite.

```rust
fn set_relative_speed(self: & mut Self, ratio: f32)
```



## bevy_time::time::Time::set_timestep

*Function*

Sets the amount of virtual time that must pass before the fixed timestep
schedule is run again, as [`Duration`].

Takes effect immediately on the next run of the schedule, respecting
what is currently in [`Self::overstep`].

# Panics

Panics if `timestep` is zero.

```rust
fn set_timestep(self: & mut Self, timestep: Duration)
```



## bevy_time::time::Time::set_wrap_period

*Function*

Sets the modulus used to calculate [`elapsed_wrapped`](#method.elapsed_wrapped).

**Note:** This will not take effect until the next update.

# Panics

Panics if `wrap_period` is a zero-length duration.

```rust
fn set_wrap_period(self: & mut Self, wrap_period: Duration)
```



## bevy_time::time::Time::startup

*Function*

Returns the [`Instant`] the clock was created.

This usually represents when the app was started.

```rust
fn startup(self: &Self) -> Instant
```



## bevy_time::time::Time::timestep

*Function*

Returns the amount of virtual time that must pass before the fixed
timestep schedule is run again.

```rust
fn timestep(self: &Self) -> Duration
```



## bevy_time::time::Time::toggle

*Function*

Stops the clock if it is running, otherwise resumes the clock.

```rust
fn toggle(self: & mut Self)
```



## bevy_time::time::Time::unpause

*Function*

Resumes the clock.

```rust
fn unpause(self: & mut Self)
```



## bevy_time::time::Time::update

*Function*

Updates the internal time measurements.

Calling this method as part of your app will most likely result in
inaccurate timekeeping, as the [`Time`] resource is ordinarily managed
by the [`TimePlugin`](crate::TimePlugin).

```rust
fn update(self: & mut Self)
```



## bevy_time::time::Time::was_paused

*Function*

Returns `true` if the clock was paused at the start of this update.

```rust
fn was_paused(self: &Self) -> bool
```



