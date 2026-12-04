**bevy_ecs > system**

# Module: system

## Contents

**Functions**

- [`assert_is_read_only_system`](#assert_is_read_only_system) - Ensure that a given function is a [read-only system](ReadOnlySystem).
- [`assert_is_system`](#assert_is_system) - Ensure that a given function is a [system](System).
- [`assert_system_does_not_conflict`](#assert_system_does_not_conflict) - Ensures that the provided system doesn't conflict with itself.

**Traits**

- [`IntoSystem`](#intosystem) - Conversion trait to turn something into a [`System`].

---

## bevy_ecs::system::IntoSystem

*Trait*

Conversion trait to turn something into a [`System`].

Use this to get a system from a function. Also note that every system implements this trait as
well.

# Usage notes

This trait should only be used as a bound for trait implementations or as an
argument to a function. If a system needs to be returned from a function or
stored somewhere, use [`System`] instead of this trait.

# Examples

```
use bevy_ecs::prelude::*;

fn my_system_function(a_usize_local: Local<usize>) {}

let system = IntoSystem::into_system(my_system_function);
```

**Methods:**

- `System`: The type of [`System`] that this instance converts into.
- `into_system`: Turns this value into its corresponding [`System`].
- `pipe`: Pass the output of this system `A` into a second system `B`, creating a new compound system.
- `map`: Pass the output of this system into the passed function `f`, creating a new system that
- `with_input`: Passes a mutable reference to `value` as input to the system each run,
- `with_input_from`: Passes a mutable reference to a value of type `T` created via
- `system_type_id`: Get the [`TypeId`] of the [`System`] produced after calling [`into_system`](`IntoSystem::into_system`).



## bevy_ecs::system::assert_is_read_only_system

*Function*

Ensure that a given function is a [read-only system](ReadOnlySystem).

This should be used when writing doc examples,
to confirm that systems used in an example are
valid systems.

# Examples

The following example will fail to compile
since the system accesses a component mutably.

```compile_fail
# use bevy_ecs::{prelude::*, system::assert_is_read_only_system};
#
# #[derive(Component)]
# struct Transform;
#
fn my_system(query: Query<&mut Transform>) {
    // ...
}

assert_is_read_only_system(my_system);
```

```rust
fn assert_is_read_only_system<In, Out, Marker, S>(system: S)
```



## bevy_ecs::system::assert_is_system

*Function*

Ensure that a given function is a [system](System).

This should be used when writing doc examples,
to confirm that systems used in an example are
valid systems.

# Examples

The following example will panic when run since the
system's parameters mutably access the same component
multiple times.

```should_panic
# use bevy_ecs::{prelude::*, system::assert_is_system};
#
# #[derive(Component)]
# struct Transform;
#
fn my_system(query1: Query<&mut Transform>, query2: Query<&mut Transform>) {
    // ...
}

assert_is_system(my_system);
```

```rust
fn assert_is_system<In, Out, Marker, impl IntoSystem<In, Out, Marker>>(system: impl Trait)
```



## bevy_ecs::system::assert_system_does_not_conflict

*Function*

Ensures that the provided system doesn't conflict with itself.

This function will panic if the provided system conflict with itself.

Note: this will run the system on an empty world.

```rust
fn assert_system_does_not_conflict<Out, Params, S>(sys: S)
```



