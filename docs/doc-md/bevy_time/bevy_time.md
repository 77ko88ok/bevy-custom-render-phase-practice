**bevy_time**

# Module: bevy_time

## Contents

**Modules**

- [`common_conditions`](#common_conditions) - Common run conditions
- [`prelude`](#prelude) - The time prelude.

**Structs**

- [`TimePlugin`](#timeplugin) - Adds time functionality to Apps.
- [`TimeReceiver`](#timereceiver) - Channel resource used to receive time from the render world.
- [`TimeSender`](#timesender) - Channel resource used to send time from the render world.
- [`TimeSystems`](#timesystems) - Updates the elapsed time. Any system that interacts with [`Time`] component should run after

**Enums**

- [`TimeUpdateStrategy`](#timeupdatestrategy) - Configuration resource used to determine how the time system should run.

**Functions**

- [`create_time_channels`](#create_time_channels) - Creates channels used for sending time between the render world and the main world.
- [`time_system`](#time_system) - The system used to update the [`Time`] used by app logic. If there is a render world the time is

---

## bevy_time::TimePlugin

*Struct*

Adds time functionality to Apps.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_time::TimeReceiver

*Struct*

Channel resource used to receive time from the render world.

**Tuple Struct**: `(crossbeam_channel::Receiver<bevy_platform::time::Instant>)`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_time::TimeSender

*Struct*

Channel resource used to send time from the render world.

**Tuple Struct**: `(crossbeam_channel::Sender<bevy_platform::time::Instant>)`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_time::TimeSystems

*Struct*

Updates the elapsed time. Any system that interacts with [`Time`] component should run after
this.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_time::TimeUpdateStrategy

*Enum*

Configuration resource used to determine how the time system should run.

For most cases, [`TimeUpdateStrategy::Automatic`] is fine. When writing tests, dealing with
networking or similar, you may prefer to set the next [`Time`] value manually.

**Variants:**
- `Automatic` - [`Time`] will be automatically updated each frame using an [`Instant`] sent from the render world.
- `ManualInstant(bevy_platform::time::Instant)` - [`Time`] will be updated to the specified [`Instant`] value each frame.
- `ManualDuration(core::time::Duration)` - [`Time`] will be incremented by the specified [`Duration`] each frame.
- `FixedTimesteps(u32)` - [`Time`] will be incremented by the fixed timestep each frame, multiplied by the specified factor `n`.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## Module: common_conditions

Common run conditions



## bevy_time::create_time_channels

*Function*

Creates channels used for sending time between the render world and the main world.

```rust
fn create_time_channels() -> (TimeSender, TimeReceiver)
```



## Module: prelude

The time prelude.

This includes the most common types in this crate, re-exported for your convenience.



## bevy_time::time_system

*Function*

The system used to update the [`Time`] used by app logic. If there is a render world the time is
sent from there to this system through channels. Otherwise the time is updated in this system.

```rust
fn time_system(real_time: ResMut<Time<Real>>, virtual_time: ResMut<Time<Virtual>>, fixed_time: Res<Time<Fixed>>, time: ResMut<Time>, update_strategy: Res<TimeUpdateStrategy>, time_recv: Option<Res<TimeReceiver>>, has_received_time: Local<bool>)
```



