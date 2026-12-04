**bevy_ecs > system > function_system**

# Module: system::function_system

## Contents

**Structs**

- [`FunctionSystem`](#functionsystem) - The [`System`] counter part of an ordinary function.
- [`SystemMeta`](#systemmeta) - The metadata of a [`System`].
- [`SystemState`](#systemstate) - Holds on to persistent state required to drive [`SystemParam`] for a [`System`].

**Traits**

- [`IntoResult`](#intoresult) - A type that may be converted to the output of a [`System`].
- [`SystemParamFunction`](#systemparamfunction) - A trait implemented for all functions that can be used as [`System`]s.

---

## bevy_ecs::system::function_system::FunctionSystem

*Struct*

The [`System`] counter part of an ordinary function.

You get this by calling [`IntoSystem::into_system`]  on a function that only accepts
[`SystemParam`]s. The output of the system becomes the functions return type, while the input
becomes the functions first parameter or `()` if no such parameter exists.

[`FunctionSystem`] must be `.initialized` before they can be run.

The [`Clone`] implementation for [`FunctionSystem`] returns a new instance which
is NOT initialized. The cloned system must also be `.initialized` before it can be run.

**Generic Parameters:**
- Marker
- In
- Out
- F

**Methods:**

- `fn with_name<impl Into<Cow<'static, str>>>(self: Self, new_name: impl Trait) -> Self` - Return this system with a new name.

**Traits:** ReadOnlySystem

**Trait Implementations:**

- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn flags(self: &Self) -> SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, input: SystemIn<Self>, world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, world: & mut World)`
  - `fn queue_deferred(self: & mut Self, world: DeferredWorld)`
  - `fn initialize(self: & mut Self, world: & mut World) -> SystemAccess`
  - `fn check_change_tick(self: & mut Self, check: CheckChangeTicks)`
  - `fn default_system_sets(self: &Self) -> Vec<InternedSystemSet>`
  - `fn get_last_run(self: &Self) -> Tick`
  - `fn set_last_run(self: & mut Self, last_run: Tick)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::system::function_system::IntoResult

*Trait*

A type that may be converted to the output of a [`System`].
This is used to allow systems to return either a plain value or a [`Result`].

**Methods:**

- `into_result`: Converts this type into the system output type.



## bevy_ecs::system::function_system::SystemMeta

*Struct*

The metadata of a [`System`].

**Methods:**

- `fn name(self: &Self) -> &DebugName` - Returns the system's name
- `fn flags(self: &Self) -> SystemStateFlags` - Returns the system's state flags
- `fn set_name<impl Into<Cow<'static, str>>>(self: & mut Self, new_name: impl Trait)` - Sets the name of this system.
- `fn get_last_run(self: &Self) -> Tick` - Gets the last time this system was run.
- `fn set_last_run(self: & mut Self, last_run: Tick)` - Sets the last time this system was run.
- `fn is_send(self: &Self) -> bool` - Returns true if the system is [`Send`].
- `fn set_non_send(self: & mut Self)` - Sets the system to be not [`Send`].
- `fn has_deferred(self: &Self) -> bool` - Returns true if the system has deferred [`SystemParam`]'s
- `fn set_has_deferred(self: & mut Self)` - Marks the system as having deferred buffers like [`Commands`](`super::Commands`)

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::system::function_system::SystemParamFunction

*Trait*

A trait implemented for all functions that can be used as [`System`]s.

This trait can be useful for making your own systems which accept other systems,
sometimes called higher order systems.

This should be used in combination with [`ParamSet`] when calling other systems
within your system.
Using [`ParamSet`] in this case avoids [`SystemParam`] collisions.

# Example

To create something like [`PipeSystem`], but in entirely safe code.

```
use std::num::ParseIntError;

use bevy_ecs::prelude::*;
use bevy_ecs::system::StaticSystemInput;

/// Pipe creates a new system which calls `a`, then calls `b` with the output of `a`
pub fn pipe<A, B, AMarker, BMarker>(
    mut a: A,
    mut b: B,
) -> impl FnMut(StaticSystemInput<A::In>, ParamSet<(A::Param, B::Param)>) -> B::Out
where
    // We need A and B to be systems, add those bounds
    A: SystemParamFunction<AMarker>,
    B: SystemParamFunction<BMarker>,
    for<'a> B::In: SystemInput<Inner<'a> = A::Out>,
{
    // The type of `params` is inferred based on the return of this function above
    move |StaticSystemInput(a_in), mut params| {
        let shared = a.run(a_in, params.p0());
        b.run(shared, params.p1())
    }
}

// Usage example for `pipe`:
fn main() {
    let mut world = World::default();
    world.insert_resource(Message("42".to_string()));

    // pipe the `parse_message_system`'s output into the `filter_system`s input.
    // Type annotations should only needed when using `StaticSystemInput` as input
    // AND the input type isn't constrained by nearby code.
    let mut piped_system = IntoSystem::<(), Option<usize>, _>::into_system(pipe(parse_message, filter));
    piped_system.initialize(&mut world);
    assert_eq!(piped_system.run((), &mut world).unwrap(), Some(42));
}

#[derive(Resource)]
struct Message(String);

fn parse_message(message: Res<Message>) -> Result<usize, ParseIntError> {
    message.0.parse::<usize>()
}

fn filter(In(result): In<Result<usize, ParseIntError>>) -> Option<usize> {
    result.ok().filter(|&n| n < 100)
}
```
[`PipeSystem`]: crate::system::PipeSystem
[`ParamSet`]: crate::system::ParamSet

**Methods:**

- `In`: The input type of this system. See [`System::In`].
- `Out`: The return type of this system. See [`System::Out`].
- `Param`: The [`SystemParam`]/s used by this system to access the [`World`].
- `run`: Executes this system once. See [`System::run`] or [`System::run_unsafe`].



## bevy_ecs::system::function_system::SystemState

*Struct*

Holds on to persistent state required to drive [`SystemParam`] for a [`System`].

This is a powerful and convenient tool for working with exclusive world access,
allowing you to fetch data from the [`World`] as if you were running a [`System`].
However, simply calling `world::run_system(my_system)` using a [`World::run_system`](World::run_system)
can be significantly simpler and ensures that change detection and command flushing work as expected.

Borrow-checking is handled for you, allowing you to mutably access multiple compatible system parameters at once,
and arbitrary system parameters (like [`MessageWriter`](crate::message::MessageWriter)) can be conveniently fetched.

For an alternative approach to split mutable access to the world, see [`World::resource_scope`].

# Warning

[`SystemState`] values created can be cached to improve performance,
and *must* be cached and reused in order for system parameters that rely on local state to work correctly.
These include:
- [`Added`](crate::query::Added), [`Changed`](crate::query::Changed) and [`Spawned`](crate::query::Spawned) query filters
- [`Local`](crate::system::Local) variables that hold state
- [`MessageReader`](crate::message::MessageReader) system parameters, which rely on a [`Local`](crate::system::Local) to track which messages have been seen

Note that this is automatically handled for you when using a [`World::run_system`](World::run_system).

# Example

Basic usage:
```
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::SystemState;
#
# #[derive(Message)]
# struct MyMessage;
# #[derive(Resource)]
# struct MyResource(u32);
#
# #[derive(Component)]
# struct MyComponent;
#
// Work directly on the `World`
let mut world = World::new();
world.init_resource::<Messages<MyMessage>>();

// Construct a `SystemState` struct, passing in a tuple of `SystemParam`
// as if you were writing an ordinary system.
let mut system_state: SystemState<(
    MessageWriter<MyMessage>,
    Option<ResMut<MyResource>>,
    Query<&MyComponent>,
)> = SystemState::new(&mut world);

// Use system_state.get_mut(&mut world) and unpack your system parameters into variables!
// system_state.get(&world) provides read-only versions of your system parameters instead.
let (message_writer, maybe_resource, query) = system_state.get_mut(&mut world).unwrap();

// If you are using `Commands`, you can choose when you want to apply them to the world.
// You need to manually call `.apply(world)` on the `SystemState` to apply them.
```
Caching:
```
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::SystemState;
# use bevy_ecs::message::Messages;
#
# #[derive(Message)]
# struct MyMessage;
#[derive(Resource)]
struct CachedSystemState {
    message_state: SystemState<MessageReader<'static, 'static, MyMessage>>,
}

// Create and store a system state once
let mut world = World::new();
world.init_resource::<Messages<MyMessage>>();
let initial_state: SystemState<MessageReader<MyMessage>> = SystemState::new(&mut world);

// The system state is cached in a resource
world.insert_resource(CachedSystemState {
    message_state: initial_state,
});

// Later, fetch the cached system state, saving on overhead
world.resource_scope(|world, mut cached_state: Mut<CachedSystemState>| {
    let mut message_reader = cached_state.message_state.get_mut(world).unwrap();

    for message in message_reader.read() {
        println!("Hello World!");
    }
});
```
Exclusive System:
```
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::SystemState;
#
# #[derive(Message)]
# struct MyMessage;
#
fn exclusive_system(world: &mut World, system_state: &mut SystemState<MessageReader<MyMessage>>) {
    let mut message_reader = system_state.get_mut(world).unwrap();

    for message in message_reader.read() {
        println!("Hello World!");
    }
}
```

**Generic Parameters:**
- Param

**Methods:**

- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system<InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, (), Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn build_system_with_input<InnerIn, In, InnerOut, Out, Marker, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn new(world: & mut World) -> Self` - Creates a new [`SystemState`] with default state.
- `fn build_any_system<Marker, In, Out, F>(self: Self, func: F) -> FunctionSystem<Marker, In, Out, F>` - Create a [`FunctionSystem`] from a [`SystemState`].
- `fn meta(self: &Self) -> &SystemMeta` - Gets the metadata for this instance.
- `fn meta_mut(self: & mut Self) -> & mut SystemMeta` - Gets the metadata for this instance.
- `fn get<'w, 's>(self: &'s  mut Self, world: &'w World) -> Result<SystemParamItem<'w, 's, Param>, SystemParamValidationError>` - Retrieve the [`SystemParam`] values. This can only be called when all parameters are read-only.
- `fn get_mut<'w, 's>(self: &'s  mut Self, world: &'w  mut World) -> Result<SystemParamItem<'w, 's, Param>, SystemParamValidationError>` - Retrieve the mutable [`SystemParam`] values.
- `fn apply(self: & mut Self, world: & mut World)` - Applies all state queued up for [`SystemParam`] values. For example, this will apply commands queued up
- `fn matches_world(self: &Self, world_id: WorldId) -> bool` - Returns `true` if `world_id` matches the [`World`] that was used to call [`SystemState::new`].
- `fn get_unchecked<'w, 's>(self: &'s  mut Self, world: UnsafeWorldCell<'w>) -> Result<SystemParamItem<'w, 's, Param>, SystemParamValidationError>` - Retrieve the [`SystemParam`] values.
- `fn param_state(self: &Self) -> &<Param as >::State` - Returns a reference to the current system param states.
- `fn param_state_mut(self: & mut Self) -> & mut <Param as >::State` - Returns a mutable reference to the current system param states.

**Trait Implementations:**

- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`



