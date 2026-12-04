**bevy_time > stopwatch > Stopwatch**

# Module: stopwatch::Stopwatch

## Contents

**Functions**

- [`elapsed`](#elapsed) - Returns the elapsed time since the last [`reset`](Stopwatch::reset)
- [`elapsed_secs`](#elapsed_secs) - Returns the elapsed time since the last [`reset`](Stopwatch::reset)
- [`elapsed_secs_f64`](#elapsed_secs_f64) - Returns the elapsed time since the last [`reset`](Stopwatch::reset)
- [`is_paused`](#is_paused) - Returns `true` if the stopwatch is paused.
- [`pause`](#pause) - Pauses the stopwatch. Any call to [`tick`](Stopwatch::tick) while
- [`reset`](#reset) - Resets the stopwatch. The reset doesn't affect the paused state of the stopwatch.
- [`tick`](#tick) - Advance the stopwatch by `delta` seconds.
- [`unpause`](#unpause) - Unpauses the stopwatch. Resume the effect of ticking on elapsed time.

---

## bevy_time::stopwatch::Stopwatch::elapsed

*Function*

Returns the elapsed time since the last [`reset`](Stopwatch::reset)
of the stopwatch.

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut stopwatch = Stopwatch::new();
stopwatch.tick(Duration::from_secs(1));
assert_eq!(stopwatch.elapsed(), Duration::from_secs(1));
```

# See Also

[`elapsed_secs`](Stopwatch::elapsed_secs) - if an `f32` value is desirable instead.
[`elapsed_secs_f64`](Stopwatch::elapsed_secs_f64) - if an `f64` is desirable instead.

```rust
fn elapsed(self: &Self) -> Duration
```



## bevy_time::stopwatch::Stopwatch::elapsed_secs

*Function*

Returns the elapsed time since the last [`reset`](Stopwatch::reset)
of the stopwatch, in seconds.

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut stopwatch = Stopwatch::new();
stopwatch.tick(Duration::from_secs(1));
assert_eq!(stopwatch.elapsed_secs(), 1.0);
```

# See Also

[`elapsed`](Stopwatch::elapsed) - if a `Duration` is desirable instead.
[`elapsed_secs_f64`](Stopwatch::elapsed_secs_f64) - if an `f64` is desirable instead.

```rust
fn elapsed_secs(self: &Self) -> f32
```



## bevy_time::stopwatch::Stopwatch::elapsed_secs_f64

*Function*

Returns the elapsed time since the last [`reset`](Stopwatch::reset)
of the stopwatch, in seconds, as `f64`.

# See Also

[`elapsed`](Stopwatch::elapsed) - if a `Duration` is desirable instead.
[`elapsed_secs`](Stopwatch::elapsed_secs) - if an `f32` is desirable instead.

```rust
fn elapsed_secs_f64(self: &Self) -> f64
```



## bevy_time::stopwatch::Stopwatch::is_paused

*Function*

Returns `true` if the stopwatch is paused.

# Examples
```
# use bevy_time::*;
let mut stopwatch = Stopwatch::new();
assert!(!stopwatch.is_paused());
stopwatch.pause();
assert!(stopwatch.is_paused());
stopwatch.unpause();
assert!(!stopwatch.is_paused());
```

```rust
fn is_paused(self: &Self) -> bool
```



## bevy_time::stopwatch::Stopwatch::pause

*Function*

Pauses the stopwatch. Any call to [`tick`](Stopwatch::tick) while
paused will not have any effect on the elapsed time.

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut stopwatch = Stopwatch::new();
stopwatch.pause();
stopwatch.tick(Duration::from_secs_f32(1.5));
assert!(stopwatch.is_paused());
assert_eq!(stopwatch.elapsed_secs(), 0.0);
```

```rust
fn pause(self: & mut Self)
```



## bevy_time::stopwatch::Stopwatch::reset

*Function*

Resets the stopwatch. The reset doesn't affect the paused state of the stopwatch.

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut stopwatch = Stopwatch::new();
stopwatch.tick(Duration::from_secs_f32(1.5));
stopwatch.reset();
assert_eq!(stopwatch.elapsed_secs(), 0.0);
```

```rust
fn reset(self: & mut Self)
```



## bevy_time::stopwatch::Stopwatch::tick

*Function*

Advance the stopwatch by `delta` seconds.
If the stopwatch is paused, ticking will not have any effect
on elapsed time.

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut stopwatch = Stopwatch::new();
stopwatch.tick(Duration::from_secs_f32(1.5));
assert_eq!(stopwatch.elapsed_secs(), 1.5);
```

```rust
fn tick(self: & mut Self, delta: Duration) -> &Self
```



## bevy_time::stopwatch::Stopwatch::unpause

*Function*

Unpauses the stopwatch. Resume the effect of ticking on elapsed time.

# Examples
```
# use bevy_time::*;
use std::time::Duration;
let mut stopwatch = Stopwatch::new();
stopwatch.pause();
stopwatch.tick(Duration::from_secs_f32(1.0));
stopwatch.unpause();
stopwatch.tick(Duration::from_secs_f32(1.0));
assert!(!stopwatch.is_paused());
assert_eq!(stopwatch.elapsed_secs(), 1.0);
```

```rust
fn unpause(self: & mut Self)
```



