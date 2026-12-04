**bevy_ecs > system > system**

# Module: system::system

## Contents

**Structs**

- [`SystemStateFlags`](#systemstateflags) - Bitflags representing system states and requirements.

**Enums**

- [`RunSystemError`](#runsystemerror) - Running system failed.

**Traits**

- [`ReadOnlySystem`](#readonlysystem) - [`System`] types that do not modify the [`World`] when run.
- [`RunSystemOnce`](#runsystemonce) - Trait used to run a system immediately on a [`World`].
- [`System`](#system) - An ECS system that can be added to a [`Schedule`](crate::schedule::Schedule)

**Type Aliases**

- [`BoxedReadOnlySystem`](#boxedreadonlysystem) - A convenience type alias for a boxed [`ReadOnlySystem`] trait object.
- [`BoxedSystem`](#boxedsystem) - A convenience type alias for a boxed [`System`] trait object.

---

## bevy_ecs::system::system::BoxedReadOnlySystem

*Type Alias*: `alloc::boxed::Box<dyn ReadOnlySystem>`

A convenience type alias for a boxed [`ReadOnlySystem`] trait object.



## bevy_ecs::system::system::BoxedSystem

*Type Alias*: `alloc::boxed::Box<dyn System>`

A convenience type alias for a boxed [`System`] trait object.



## bevy_ecs::system::system::ReadOnlySystem

*Trait*

[`System`] types that do not modify the [`World`] when run.
This is implemented for any systems whose parameters all implement [`ReadOnlySystemParam`].

Note that systems which perform [deferred](System::apply_deferred) mutations (such as with [`Commands`])
may implement this trait.

[`ReadOnlySystemParam`]: crate::system::ReadOnlySystemParam
[`Commands`]: crate::system::Commands

# Safety

This must only be implemented for system types which do not mutate the `World`
when [`System::run_unsafe`] is called.

**Methods:**

- `run_readonly`: Runs this system with the given input in the world.



## bevy_ecs::system::system::RunSystemError

*Enum*

Running system failed.

**Variants:**
- `Skipped(super::SystemParamValidationError)` - System could not be run due to parameters that failed validation.
- `Failed(crate::error::BevyError)` - System returned an error or failed required parameter validation.

**Trait Implementations:**

- **From**
  - `fn from(value: E) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_ecs::system::system::RunSystemOnce

*Trait*

Trait used to run a system immediately on a [`World`].

# Warning
This function is not an efficient method of running systems and it's meant to be used as a utility
for testing and/or diagnostics.

Systems called through [`run_system_once`](RunSystemOnce::run_system_once) do not hold onto any state,
as they are created and destroyed every time [`run_system_once`](RunSystemOnce::run_system_once) is called.
Practically, this means that [`Local`](crate::system::Local) variables are
reset on every run and change detection does not work.

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::RunSystemOnce;
#[derive(Resource, Default)]
struct Counter(u8);

fn increment(mut counter: Local<Counter>) {
   counter.0 += 1;
   println!("{}", counter.0);
}

let mut world = World::default();
world.run_system_once(increment); // prints 1
world.run_system_once(increment); // still prints 1
```

If you do need systems to hold onto state between runs, use [`World::run_system_cached`](World::run_system_cached)
or [`World::run_system`](World::run_system).

# Usage
Typically, to test a system, or to extract specific diagnostics information from a world,
you'd need a [`Schedule`](crate::schedule::Schedule) to run the system. This can create redundant boilerplate code
when writing tests or trying to quickly iterate on debug specific systems.

For these situations, this function can be useful because it allows you to execute a system
immediately with some custom input and retrieve its output without requiring the necessary boilerplate.

# Examples

## Immediate Command Execution

This usage is helpful when trying to test systems or functions that operate on [`Commands`](crate::system::Commands):
```
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::RunSystemOnce;
let mut world = World::default();
let entity = world.run_system_once(|mut commands: Commands| {
    commands.spawn_empty().id()
}).unwrap();
# assert!(world.get_entity(entity).is_ok());
```

## Immediate Queries

This usage is helpful when trying to run an arbitrary query on a world for testing or debugging purposes:
```
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::RunSystemOnce;

#[derive(Component)]
struct T(usize);

let mut world = World::default();
world.spawn(T(0));
world.spawn(T(1));
world.spawn(T(1));
let count = world.run_system_once(|query: Query<&T>| {
    query.iter().filter(|t| t.0 == 1).count()
}).unwrap();

# assert_eq!(count, 2);
```

Note that instead of closures you can also pass in regular functions as systems:

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::RunSystemOnce;

#[derive(Component)]
struct T(usize);

fn count(query: Query<&T>) -> usize {
    query.iter().filter(|t| t.0 == 1).count()
}

let mut world = World::default();
world.spawn(T(0));
world.spawn(T(1));
world.spawn(T(1));
let count = world.run_system_once(count).unwrap();

# assert_eq!(count, 2);
```

**Methods:**

- `run_system_once`: Tries to run a system and apply its deferred parameters.
- `run_system_once_with`: Tries to run a system with given input and apply deferred parameters.



## bevy_ecs::system::system::System

*Trait*

An ECS system that can be added to a [`Schedule`](crate::schedule::Schedule)

Systems are functions with all arguments implementing
[`SystemParam`](crate::system::SystemParam).

Systems are added to an application using `App::add_systems(Update, my_system)`
or similar methods, and will generally run once per pass of the main loop.

Systems are executed in parallel, in opportunistic order; data access is managed automatically.
It's possible to specify explicit execution order between specific systems,
see [`IntoScheduleConfigs`](crate::schedule::IntoScheduleConfigs).

**Methods:**

- `In`: The system's input.
- `Out`: The system's output.
- `name`: Returns the system's name.
- `system_type`: Returns the [`TypeId`] of the underlying system type.
- `flags`: Returns the [`SystemStateFlags`] of the system.
- `is_send`: Returns true if the system is [`Send`].
- `has_deferred`: Returns true if system has deferred buffers.
- `run_unsafe`: Runs the system with the given input in the world. Unlike [`System::run`], this function
- `run`: Runs the system with the given input in the world.
- `run_without_applying_deferred`: Runs the system with the given input in the world.
- `apply_deferred`: Applies any [`Deferred`](crate::system::Deferred) system parameters (or other system buffers) of this system to the world.
- `queue_deferred`: Enqueues any [`Deferred`](crate::system::Deferred) system parameters (or other system buffers)
- `initialize`: Initialize the system.
- `check_change_tick`: Checks any [`Tick`]s stored on this system and wraps their value if they get too old.
- `default_system_sets`: Returns the system's default [system sets](crate::schedule::SystemSet).
- `get_last_run`: Gets the tick indicating the last time this system ran.
- `set_last_run`: Overwrites the tick indicating the last time this system ran.



## bevy_ecs::system::system::SystemStateFlags

*Struct*

Bitflags representing system states and requirements.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<SystemStateFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<SystemStateFlags>` - Yield a set of contained named flags values.

**Traits:** Eq, Copy, PublicFlags

**Trait Implementations:**

- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> SystemStateFlags`
  - `fn all_named() -> SystemStateFlags`
- **BitOr**
  - `fn bitor(self: Self, other: SystemStateFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Clone**
  - `fn clone(self: &Self) -> Self`



