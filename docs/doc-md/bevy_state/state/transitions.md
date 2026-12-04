**bevy_state > state > transitions**

# Module: state::transitions

## Contents

**Structs**

- [`EnterSchedules`](#enterschedules) - System set that runs enter schedule(s) for state `S`.
- [`ExitSchedules`](#exitschedules) - System set that runs exit schedule(s) for state `S`.
- [`OnEnter`](#onenter) - The label of a [`Schedule`] that **only** runs whenever [`State<S>`] enters the provided state.
- [`OnExit`](#onexit) - The label of a [`Schedule`] that **only** runs whenever [`State<S>`] exits the provided state.
- [`OnTransition`](#ontransition) - The label of a [`Schedule`] that **only** runs whenever [`State<S>`]
- [`StateTransition`](#statetransition) - Runs [state transitions](States).
- [`StateTransitionEvent`](#statetransitionevent) - A [`Message`] sent when any state transition of `S` happens.
- [`TransitionSchedules`](#transitionschedules) - System set that runs transition schedule(s) for state `S`.

**Enums**

- [`StateTransitionSystems`](#statetransitionsystems) - Applies state transitions and runs transitions schedules in order.

**Functions**

- [`last_transition`](#last_transition) - Returns the latest state transition event of type `S`, if any are available.
- [`setup_state_transitions_in_world`](#setup_state_transitions_in_world) - Sets up the schedules and systems for handling state transitions

---

## bevy_state::state::transitions::EnterSchedules

*Struct*

System set that runs enter schedule(s) for state `S`.

**Generic Parameters:**
- S

**Tuple Struct**: `()`

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_state::state::transitions::ExitSchedules

*Struct*

System set that runs exit schedule(s) for state `S`.

**Generic Parameters:**
- S

**Tuple Struct**: `()`

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_state::state::transitions::OnEnter

*Struct*

The label of a [`Schedule`] that **only** runs whenever [`State<S>`] enters the provided state.

This schedule ignores identity transitions.

**Generic Parameters:**
- S

**Tuple Struct**: `(S)`

**Traits:** Eq

**Trait Implementations:**

- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_state::state::transitions::OnExit

*Struct*

The label of a [`Schedule`] that **only** runs whenever [`State<S>`] exits the provided state.

This schedule ignores identity transitions.

**Generic Parameters:**
- S

**Tuple Struct**: `(S)`

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_state::state::transitions::OnTransition

*Struct*

The label of a [`Schedule`] that **only** runs whenever [`State<S>`]
exits AND enters the provided `exited` and `entered` states.

Systems added to this schedule are always ran *after* [`OnExit`], and *before* [`OnEnter`].

This schedule will run on identity transitions.

**Generic Parameters:**
- S

**Fields:**
- `exited: S` - The state being exited.
- `entered: S` - The state being entered.

**Traits:** Eq

**Trait Implementations:**

- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_state::state::transitions::StateTransition

*Struct*

Runs [state transitions](States).

By default, it will be triggered once before [`PreStartup`] and then each frame after [`PreUpdate`], but
you can manually trigger it at arbitrary times by creating an exclusive
system to run the schedule.

```rust
use bevy_state::prelude::*;
use bevy_ecs::prelude::*;

fn run_state_transitions(world: &mut World) {
    let _ = world.try_run_schedule(StateTransition);
}
```

This schedule is split up into four phases, as described in [`StateTransitionSystems`].

[`PreStartup`]: https://docs.rs/bevy/latest/bevy/prelude/struct.PreStartup.html
[`PreUpdate`]: https://docs.rs/bevy/latest/bevy/prelude/struct.PreUpdate.html

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_state::state::transitions::StateTransitionEvent

*Struct*

A [`Message`] sent when any state transition of `S` happens.
This includes identity transitions, where `exited` and `entered` have the same value.

If you know exactly what state you want to respond to ahead of time, consider [`OnEnter`], [`OnTransition`], or [`OnExit`]

**Generic Parameters:**
- S

**Fields:**
- `exited: Option<S>` - The state being exited.
- `entered: Option<S>` - The state being entered.
- `allow_same_state_transitions: bool` - Allow running state transition events when `exited` and `entered` are the same

**Traits:** Message, Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_state::state::transitions::StateTransitionSystems

*Enum*

Applies state transitions and runs transitions schedules in order.

These system sets are run sequentially, in the order of the enum variants.

**Variants:**
- `DependentTransitions` - States apply their transitions from [`NextState`](super::NextState)
- `ExitSchedules` - Exit schedules are executed in leaf to root order
- `TransitionSchedules` - Transition schedules are executed in arbitrary order.
- `EnterSchedules` - Enter schedules are executed in root to leaf order.

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_state::state::transitions::TransitionSchedules

*Struct*

System set that runs transition schedule(s) for state `S`.

**Generic Parameters:**
- S

**Tuple Struct**: `()`

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_state::state::transitions::last_transition

*Function*

Returns the latest state transition event of type `S`, if any are available.

```rust
fn last_transition<S>(reader: bevy_ecs::MessageReader<StateTransitionEvent<S>>) -> Option<StateTransitionEvent<S>>
```



## bevy_state::state::transitions::setup_state_transitions_in_world

*Function*

Sets up the schedules and systems for handling state transitions
within a [`World`].

Runs automatically when using `App` to insert states, but needs to
be added manually in other situations.

```rust
fn setup_state_transitions_in_world(world: & mut bevy_ecs::world::World)
```



