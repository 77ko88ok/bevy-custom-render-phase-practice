**bevy_ecs > schedule > set**

# Module: schedule::set

## Contents

**Structs**

- [`AnonymousSet`](#anonymousset) - A [`SystemSet`] implicitly created when using
- [`SystemTypeSet`](#systemtypeset) - A [`SystemSet`] grouping instances of the same function.

**Traits**

- [`IntoSystemSet`](#intosystemset) - Types that can be converted into a [`SystemSet`].
- [`ScheduleLabel`](#schedulelabel) - A strongly-typed class of labels used to identify a [`Schedule`].
- [`SystemSet`](#systemset) - System sets are tag-like labels that can be used to group systems together.

**Type Aliases**

- [`InternedScheduleLabel`](#internedschedulelabel) - A shorthand for `Interned<dyn ScheduleLabel>`.
- [`InternedSystemSet`](#internedsystemset) - A shorthand for `Interned<dyn SystemSet>`.

---

## bevy_ecs::schedule::set::AnonymousSet

*Struct*

A [`SystemSet`] implicitly created when using
[`Schedule::add_systems`](super::Schedule::add_systems) or
[`Schedule::configure_sets`](super::Schedule::configure_sets).

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SystemSet**
  - `fn is_anonymous(self: &Self) -> bool`
  - `fn dyn_clone(self: &Self) -> Box<dyn SystemSet>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::schedule::set::InternedScheduleLabel

*Type Alias*: `crate::intern::Interned<dyn ScheduleLabel>`

A shorthand for `Interned<dyn ScheduleLabel>`.



## bevy_ecs::schedule::set::InternedSystemSet

*Type Alias*: `crate::intern::Interned<dyn SystemSet>`

A shorthand for `Interned<dyn SystemSet>`.



## bevy_ecs::schedule::set::IntoSystemSet

*Trait*

Types that can be converted into a [`SystemSet`].

# Usage notes

This trait should only be used as a bound for trait implementations or as an
argument to a function. If a system set needs to be returned from a function
or stored somewhere, use [`SystemSet`] instead of this trait.

**Methods:**

- `Set`: The type of [`SystemSet`] this instance converts into.
- `into_system_set`: Converts this instance to its associated [`SystemSet`] type.



## bevy_ecs::schedule::set::ScheduleLabel

*Trait*

A strongly-typed class of labels used to identify a [`Schedule`].

Each schedule in a [`World`] has a unique schedule label value, and
schedules can be automatically created from labels via [`Schedules::add_systems()`].

# Defining new schedule labels

By default, you should use Bevy's premade schedule labels which implement this trait.
If you are using [`bevy_ecs`] directly or if you need to run a group of systems outside
the existing schedules, you may define your own schedule labels by using
`#[derive(ScheduleLabel)]`.

```
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::ScheduleLabel;

// Declare a new schedule label.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash, Default)]
struct Update;

let mut world = World::new();

// Add a system to the schedule with that label (creating it automatically).
fn a_system_function() {}
world.get_resource_or_init::<Schedules>().add_systems(Update, a_system_function);

// Run the schedule, and therefore run the system.
world.run_schedule(Update);
```

[`Schedule`]: crate::schedule::Schedule
[`Schedules::add_systems()`]: crate::schedule::Schedules::add_systems
[`World`]: crate::world::World

**Methods:**

- `dyn_clone`:  Clones this `
- `intern`: Returns an [`Interned`] value corresponding to `self`.



## bevy_ecs::schedule::set::SystemSet

*Trait*

System sets are tag-like labels that can be used to group systems together.

This allows you to share configuration (like run conditions) across multiple systems,
and order systems or system sets relative to conceptual groups of systems.
To control the behavior of a system set as a whole, use [`Schedule::configure_sets`](crate::prelude::Schedule::configure_sets),
or the method of the same name on `App`.

Systems can belong to any number of system sets, reflecting multiple roles or facets that they might have.
For example, you may want to annotate a system as "consumes input" and "applies forces",
and ensure that your systems are ordered correctly for both of those sets.

System sets can belong to any number of other system sets,
allowing you to create nested hierarchies of system sets to group systems together.
Configuration applied to system sets will flow down to their members (including other system sets),
allowing you to set and modify the configuration in a single place.

Systems sets are also useful for exposing a consistent public API for dependencies
to hook into across versions of your crate,
allowing them to add systems to a specific set, or order relative to that set,
without leaking implementation details of the exact systems involved.

## Defining new system sets

To create a new system set, use the `#[derive(SystemSet)]` macro.
Unit structs are a good choice for one-off sets.

```rust
# use bevy_ecs::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
struct PhysicsSystems;
```

When you want to define several related system sets,
consider creating an enum system set.
Each variant will be treated as a separate system set.

```rust
# use bevy_ecs::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum CombatSystems {
   TargetSelection,
   DamageCalculation,
   Cleanup,
}
```

By convention, the listed order of the system set in the enum
corresponds to the order in which the systems are run.
Ordering must be explicitly added to ensure that this is the case,
but following this convention will help avoid confusion.

### Adding systems to system sets

To add systems to a system set, call [`in_set`](crate::prelude::IntoScheduleConfigs::in_set) on the system function
while adding it to your app or schedule.

Like usual, these methods can be chained with other configuration methods like [`before`](crate::prelude::IntoScheduleConfigs::before),
or repeated to add systems to multiple sets.

```rust
use bevy_ecs::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum CombatSystems {
   TargetSelection,
   DamageCalculation,
   Cleanup,
}

fn target_selection() {}

fn enemy_damage_calculation() {}

fn player_damage_calculation() {}

let mut schedule = Schedule::default();
// Configuring the sets to run in order.
schedule.configure_sets((CombatSystems::TargetSelection, CombatSystems::DamageCalculation, CombatSystems::Cleanup).chain());

// Adding a single system to a set.
schedule.add_systems(target_selection.in_set(CombatSystems::TargetSelection));

// Adding multiple systems to a set.
schedule.add_systems((player_damage_calculation, enemy_damage_calculation).in_set(CombatSystems::DamageCalculation));
```

**Methods:**

- `system_type`: Returns `Some` if this system set is a [`SystemTypeSet`].
- `is_anonymous`: Returns `true` if this system set is an [`AnonymousSet`].
- `dyn_clone`:  Clones this `
- `intern`: Returns an [`Interned`] value corresponding to `self`.



## bevy_ecs::schedule::set::SystemTypeSet

*Struct*

A [`SystemSet`] grouping instances of the same function.

This kind of set is automatically populated and thus has some special rules:
- You cannot manually add members.
- You cannot configure them.
- You cannot order something relative to one if it has more than one member.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, _other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **SystemSet**
  - `fn system_type(self: &Self) -> Option<TypeId>`
  - `fn dyn_clone(self: &Self) -> Box<dyn SystemSet>`
- **Hash**
  - `fn hash<H>(self: &Self, _state: & mut H)`



