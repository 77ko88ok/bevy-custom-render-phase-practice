**bevy_ecs > change_detection > maybe_location > MaybeLocation**

# Module: change_detection::maybe_location::MaybeLocation

## Contents

**Functions**

- [`into_option`](#into_option) - Converts an `MaybeLocation` to an [`Option`] to allow run-time branching.
- [`new`](#new) - Constructs a new `MaybeLocation` that wraps the given value.
- [`new_with`](#new_with) - Constructs a new `MaybeLocation` that wraps the result of the given closure.
- [`new_with_flattened`](#new_with_flattened) - Constructs a new `MaybeLocation` that wraps the result of the given closure.

---

## bevy_ecs::change_detection::maybe_location::MaybeLocation::into_option

*Function*

Converts an `MaybeLocation` to an [`Option`] to allow run-time branching.
If the `track_location` feature is enabled, this always returns `Some`.
If it is disabled, this always returns `None`.

```rust
fn into_option(self: Self) -> Option<T>
```



## bevy_ecs::change_detection::maybe_location::MaybeLocation::new

*Function*

Constructs a new `MaybeLocation` that wraps the given value.

This may only accept `Copy` types,
since it needs to drop the value if the `track_location` feature is disabled,
and non-`Copy` types cannot be dropped in `const` context.
Use [`new_with`][Self::new_with] if you need to construct a non-`Copy` value.

# See also
- [`new_with`][Self::new_with] to initialize using a closure.
- [`new_with_flattened`][Self::new_with_flattened] to initialize using a closure that returns an `Option<MaybeLocation<T>>`.

```rust
fn new(_value: T) -> Self
```



## bevy_ecs::change_detection::maybe_location::MaybeLocation::new_with

*Function*

Constructs a new `MaybeLocation` that wraps the result of the given closure.

# See also
- [`new`][Self::new] to initialize using a value.
- [`new_with_flattened`][Self::new_with_flattened] to initialize using a closure that returns an `Option<MaybeLocation<T>>`.

```rust
fn new_with<impl FnOnce() -> T>(_f: impl Trait) -> Self
```



## bevy_ecs::change_detection::maybe_location::MaybeLocation::new_with_flattened

*Function*

Constructs a new `MaybeLocation` that wraps the result of the given closure.
If the closure returns `Some`, it unwraps the inner value.

# See also
- [`new`][Self::new] to initialize using a value.
- [`new_with`][Self::new_with] to initialize using a closure.

```rust
fn new_with_flattened<impl FnOnce() -> Option<MaybeLocation<T>>>(_f: impl Trait) -> Self
```



