**bevy_ecs > system > combinator**

# Module: system::combinator

## Contents

**Structs**

- [`CombinatorSystem`](#combinatorsystem) - A [`System`] defined by combining two other systems.
- [`IntoPipeSystem`](#intopipesystem) - An [`IntoSystem`] creating an instance of [`PipeSystem`].
- [`PipeSystem`](#pipesystem) - A [`System`] created by piping the output of the first system into the input of the second.

**Traits**

- [`Combine`](#combine) - Customizes the behavior of a [`CombinatorSystem`].
- [`PipeSystemName`](#pipesystemname) - A function for determining the name of a [`PipeSystem`]

---

## bevy_ecs::system::combinator::CombinatorSystem

*Struct*

A [`System`] defined by combining two other systems.
The behavior of this combinator is specified by implementing the [`Combine`] trait.
For a full usage example, see the docs for [`Combine`].

**Generic Parameters:**
- Func
- A
- B

**Methods:**

- `fn new(a: A, b: B, name: DebugName) -> Self` - Creates a new system that combines two inner systems.

**Traits:** ReadOnlySystem

**Trait Implementations:**

- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn flags(self: &Self) -> super::SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, input: SystemIn<Self>, world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, world: & mut World)`
  - `fn queue_deferred(self: & mut Self, world: crate::world::DeferredWorld)`
  - `fn initialize(self: & mut Self, world: & mut World) -> SystemAccess`
  - `fn check_change_tick(self: & mut Self, check: CheckChangeTicks)`
  - `fn default_system_sets(self: &Self) -> Vec<InternedSystemSet>`
  - `fn get_last_run(self: &Self) -> Tick`
  - `fn set_last_run(self: & mut Self, last_run: Tick)`
- **Clone**
  - `fn clone(self: &Self) -> Self` - Clone the combined system. The cloned instance must be `.initialize()`d before it can run.



## bevy_ecs::system::combinator::Combine

*Trait*

Customizes the behavior of a [`CombinatorSystem`].

# Examples

```
use bevy_ecs::prelude::*;
use bevy_ecs::system::{CombinatorSystem, Combine, RunSystemError};

// A system combinator that performs an exclusive-or (XOR)
// operation on the output of two systems.
pub type Xor<A, B> = CombinatorSystem<XorMarker, A, B>;

// This struct is used to customize the behavior of our combinator.
pub struct XorMarker;

impl<A, B> Combine<A, B> for XorMarker
where
    A: System<In = (), Out = bool>,
    B: System<In = (), Out = bool>,
{
    type In = ();
    type Out = bool;

    fn combine<T>(
        _input: Self::In,
        data: &mut T,
        a: impl FnOnce(A::In, &mut T) -> Result<A::Out, RunSystemError>,
        b: impl FnOnce(B::In, &mut T) -> Result<B::Out, RunSystemError>,
    ) -> Result<Self::Out, RunSystemError> {
        Ok(a((), data).unwrap_or(false) ^ b((), data).unwrap_or(false))
    }
}

# #[derive(Resource, PartialEq, Eq)] struct A(u32);
# #[derive(Resource, PartialEq, Eq)] struct B(u32);
# #[derive(Resource, Default)] struct RanFlag(bool);
# let mut world = World::new();
# world.init_resource::<RanFlag>();
#
# let mut app = Schedule::default();
app.add_systems(my_system.run_if(Xor::new(
    IntoSystem::into_system(resource_equals(A(1))),
    IntoSystem::into_system(resource_equals(B(1))),
    // The name of the combined system.
    "a ^ b".into(),
)));
# fn my_system(mut flag: ResMut<RanFlag>) { flag.0 = true; }
#
# world.insert_resource(A(0));
# world.insert_resource(B(0));
# app.run(&mut world);
# // Neither condition passes, so the system does not run.
# assert!(!world.resource::<RanFlag>().0);
#
# world.insert_resource(A(1));
# app.run(&mut world);
# // Only the first condition passes, so the system runs.
# assert!(world.resource::<RanFlag>().0);
# world.resource_mut::<RanFlag>().0 = false;
#
# world.insert_resource(B(1));
# app.run(&mut world);
# // Both conditions pass, so the system does not run.
# assert!(!world.resource::<RanFlag>().0);
#
# world.insert_resource(A(0));
# app.run(&mut world);
# // Only the second condition passes, so the system runs.
# assert!(world.resource::<RanFlag>().0);
# world.resource_mut::<RanFlag>().0 = false;
```

**Methods:**

- `In`: The [input](System::In) type for a [`CombinatorSystem`].
- `Out`: The [output](System::Out) type for a [`CombinatorSystem`].
- `combine`: When used in a [`CombinatorSystem`], this function customizes how



## bevy_ecs::system::combinator::IntoPipeSystem

*Struct*

An [`IntoSystem`] creating an instance of [`PipeSystem`].

This `struct` is created by [`IntoSystem::pipe()`].
See its documentation for more.

**Generic Parameters:**
- A
- B
- N

**Methods:**

- `fn new(a: A, b: B) -> Self` - Creates a new [`IntoSystem`] that pipes two inner systems.
- `fn with_name_fn<impl FnOnce(DebugName, DebugName) -> DebugName>(self: Self, name: impl Trait) -> IntoPipeSystem<A, B, impl Trait>` - Set the name of the output [`PipeSystem`] to the output of a function.
- `fn with_name<impl Into<DebugName>>(self: Self, name: impl Trait) -> IntoPipeSystem<A, B, impl Trait>` - Set the name of the output [`PipeSystem`] to the given string.
- `fn with_first_name(self: Self) -> IntoPipeSystem<A, B, impl Trait>` - Set the name of the output [`PipeSystem`] to the name of the first system.
- `fn with_second_name(self: Self) -> IntoPipeSystem<A, B, impl Trait>` - Set the name of the output [`PipeSystem`] to the name of the second system.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IntoSystem**
  - `fn into_system(this: Self) -> <Self as >::System`



## bevy_ecs::system::combinator::PipeSystem

*Struct*

A [`System`] created by piping the output of the first system into the input of the second.

This `struct` is created by [`IntoSystem::pipe()`].
See its documentation for more.

This can be repeated indefinitely, but system pipes cannot branch: the output is consumed by the receiving system.

Given two systems `A` and `B`, A may be piped into `B` as `A.pipe(B)` if the output type of `A` is
equal to the input type of `B`.

Note that for [`FunctionSystem`](crate::system::FunctionSystem)s the output is the return value
of the function and the input is the first [`SystemParam`](crate::system::SystemParam) if it is
tagged with [`In`](crate::system::In) or `()` if the function has no designated input parameter.

# Examples

```
use std::num::ParseIntError;

use bevy_ecs::prelude::*;

fn main() {
    let mut world = World::default();
    world.insert_resource(Message("42".to_string()));

    // pipe the `parse_message_system`'s output into the `filter_system`s input
    let mut piped_system = IntoSystem::into_system(parse_message_system.pipe(filter_system));
    piped_system.initialize(&mut world);
    assert_eq!(piped_system.run((), &mut world).unwrap(), Some(42));
}

#[derive(Resource)]
struct Message(String);

fn parse_message_system(message: Res<Message>) -> Result<usize, ParseIntError> {
    message.0.parse::<usize>()
}

fn filter_system(In(result): In<Result<usize, ParseIntError>>) -> Option<usize> {
    result.ok().filter(|&n| n < 100)
}
```

**Generic Parameters:**
- A
- B

**Methods:**

- `fn new(a: A, b: B, name: DebugName) -> Self` - Creates a new system that pipes two inner systems.

**Traits:** ReadOnlySystem

**Trait Implementations:**

- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn flags(self: &Self) -> super::SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, input: SystemIn<Self>, world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, world: & mut World)`
  - `fn queue_deferred(self: & mut Self, world: crate::world::DeferredWorld)`
  - `fn initialize(self: & mut Self, world: & mut World) -> SystemAccess`
  - `fn check_change_tick(self: & mut Self, check: CheckChangeTicks)`
  - `fn default_system_sets(self: &Self) -> Vec<InternedSystemSet>`
  - `fn get_last_run(self: &Self) -> Tick`
  - `fn set_last_run(self: & mut Self, last_run: Tick)`



## bevy_ecs::system::combinator::PipeSystemName

*Trait*

A function for determining the name of a [`PipeSystem`]
from the names of its inner systems.

This is a trait so that a [`IntoPipeSystem`] with a name function
can still be a ZST for use in [`World::run_system_cached`].

**Methods:**

- `name`: Determines the name of the [`PipeSystem`].



