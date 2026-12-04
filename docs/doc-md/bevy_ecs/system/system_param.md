**bevy_ecs > system > system_param**

# Module: system::system_param

## Contents

**Modules**

- [`lifetimeless`](#lifetimeless) - Contains type aliases for built-in [`SystemParam`]s with `'static` lifetimes.

**Structs**

- [`Deferred`](#deferred) - A [`SystemParam`] that stores a buffer which gets applied to the [`World`] during
- [`DynSystemParam`](#dynsystemparam) - A [`SystemParam`] with a type that can be configured at runtime.
- [`DynSystemParamState`](#dynsystemparamstate) - The [`SystemParam::State`] for a [`DynSystemParam`].
- [`If`](#if) - A [`SystemParam`] that wraps another parameter and causes its system to skip instead of failing when the parameter is invalid.
- [`Local`](#local) - A [`SystemParam`] that provides a system-private value of `T` that persists across system calls.
- [`NonSendMarker`](#nonsendmarker) - A dummy type that is [`!Send`](Send), to force systems to run on the main thread.
- [`ParamSet`](#paramset) - A collection of potentially conflicting [`SystemParam`]s allowed by disjoint access.
- [`StaticSystemParam`](#staticsystemparam) - A helper for using system parameters in generic contexts
- [`SystemChangeTick`](#systemchangetick) - A [`SystemParam`] that reads the previous and current change ticks of the system.
- [`SystemParamValidationError`](#systemparamvalidationerror) - An error that occurs when a system parameter is not valid,

**Traits**

- [`ReadOnlySystemParam`](#readonlysystemparam) - A [`SystemParam`] that only reads a given [`World`].
- [`SystemBuffer`](#systembuffer) - Types that can be used with [`Deferred<T>`] in systems.
- [`SystemParam`](#systemparam) - A parameter that can be used in a [`System`](super::System).

**Type Aliases**

- [`SystemParamItem`](#systemparamitem) - Shorthand way of accessing the associated type [`SystemParam::Item`] for a given [`SystemParam`].

---

## bevy_ecs::system::system_param::Deferred

*Struct*

A [`SystemParam`] that stores a buffer which gets applied to the [`World`] during
[`ApplyDeferred`](crate::schedule::ApplyDeferred).
This is used internally by [`Commands`] to defer `World` mutations.

[`Commands`]: crate::system::Commands

# Examples

By using this type to defer mutations, you can avoid mutable `World` access within
a system, which allows it to run in parallel with more systems.

Note that deferring mutations is *not* free, and should only be used if
the gains in parallelization outweigh the time it takes to apply deferred mutations.
In general, [`Deferred`] should only be used for mutations that are infrequent,
or which otherwise take up a small portion of a system's run-time.

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::world::DeferredWorld;
// Tracks whether or not there is a threat the player should be aware of.
#[derive(Resource, Default)]
pub struct Alarm(bool);

#[derive(Component)]
pub struct Settlement {
    // ...
}

// A threat from inside the settlement.
#[derive(Component)]
pub struct Criminal;

// A threat from outside the settlement.
#[derive(Component)]
pub struct Monster;

# impl Criminal { pub fn is_threat(&self, _: &Settlement) -> bool { true } }

use bevy_ecs::system::{Deferred, SystemBuffer, SystemMeta};

// Uses deferred mutations to allow signaling the alarm from multiple systems in parallel.
#[derive(Resource, Default)]
struct AlarmFlag(bool);

impl AlarmFlag {
    /// Sounds the alarm the next time buffers are applied via ApplyDeferred.
    pub fn flag(&mut self) {
        self.0 = true;
    }
}

impl SystemBuffer for AlarmFlag {
    // When `AlarmFlag` is used in a system, this function will get
    // called the next time buffers are applied via ApplyDeferred.
    fn queue(&mut self, system_meta: &SystemMeta, mut world: DeferredWorld) {
        if self.0 {
            world.resource_mut::<Alarm>().0 = true;
            self.0 = false;
        }
    }
}

// Sound the alarm if there are any criminals who pose a threat.
fn alert_criminal(
    settlement: Single<&Settlement>,
    criminals: Query<&Criminal>,
    mut alarm: Deferred<AlarmFlag>
) {
    for criminal in &criminals {
        // Only sound the alarm if the criminal is a threat.
        // For this example, assume that this check is expensive to run.
        // Since the majority of this system's run-time is dominated
        // by calling `is_threat()`, we defer sounding the alarm to
        // allow this system to run in parallel with other alarm systems.
        if criminal.is_threat(*settlement) {
            alarm.flag();
        }
    }
}

// Sound the alarm if there is a monster.
fn alert_monster(
    monsters: Query<&Monster>,
    mut alarm: ResMut<Alarm>
) {
    if monsters.iter().next().is_some() {
        // Since this system does nothing except for sounding the alarm,
        // it would be pointless to defer it, so we sound the alarm directly.
        alarm.0 = true;
    }
}

let mut world = World::new();
world.init_resource::<Alarm>();
world.spawn(Settlement {
    // ...
});

let mut schedule = Schedule::default();
// These two systems have no conflicts and will run in parallel.
schedule.add_systems((alert_criminal, alert_monster));

// There are no criminals or monsters, so the alarm is not sounded.
schedule.run(&mut world);
assert_eq!(world.resource::<Alarm>().0, false);

// Spawn a monster, which will cause the alarm to be sounded.
let m_id = world.spawn(Monster).id();
schedule.run(&mut world);
assert_eq!(world.resource::<Alarm>().0, true);

// Remove the monster and reset the alarm.
world.entity_mut(m_id).despawn();
world.resource_mut::<Alarm>().0 = false;

// Spawn a criminal, which will cause the alarm to be sounded.
world.spawn(Criminal);
schedule.run(&mut world);
assert_eq!(world.resource::<Alarm>().0, true);
```

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn reborrow(self: & mut Self) -> Deferred<T>` - Returns a [`Deferred<T>`] with a smaller lifetime.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(_state: &<Self as >::State, system_meta: & mut SystemMeta, _system_access: & mut SystemAccess, _world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, _system_meta: &SystemMeta, _world: UnsafeWorldCell<'w>, _change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_ecs::system::system_param::DynSystemParam

*Struct*

A [`SystemParam`] with a type that can be configured at runtime.

To be useful, this must be configured using a [`DynParamBuilder`](crate::system::DynParamBuilder) to build the system using a [`SystemParamBuilder`](crate::prelude::SystemParamBuilder).

# Examples

```
# use bevy_ecs::{prelude::*, system::*};
#
# #[derive(Default, Resource)]
# struct A;
#
# #[derive(Default, Resource)]
# struct B;
#
# let mut world = World::new();
# world.init_resource::<A>();
# world.init_resource::<B>();
#
// If the inner parameter doesn't require any special building, use `ParamBuilder`.
// Either specify the type parameter on `DynParamBuilder::new()` ...
let system = (DynParamBuilder::new::<Res<A>>(ParamBuilder),)
    .build_state(&mut world)
    .build_system(expects_res_a);
# world.run_system_once(system);

// ... or use a factory method on `ParamBuilder` that returns a specific type.
let system = (DynParamBuilder::new(ParamBuilder::resource::<A>()),)
    .build_state(&mut world)
    .build_system(expects_res_a);
# world.run_system_once(system);

fn expects_res_a(mut param: DynSystemParam) {
    // Use the `downcast` methods to retrieve the inner parameter.
    // They will return `None` if the type does not match.
    assert!(param.is::<Res<A>>());
    assert!(!param.is::<Res<B>>());
    assert!(param.downcast_mut::<Res<B>>().is_none());
    let res = param.downcast_mut::<Res<A>>().unwrap();
    // The type parameter can be left out if it can be determined from use.
    let res: Res<A> = param.downcast().unwrap();
}

let system = (
    // If the inner parameter also requires building,
    // pass the appropriate `SystemParamBuilder`.
    DynParamBuilder::new(LocalBuilder(10usize)),
    // `DynSystemParam` is just an ordinary `SystemParam`,
    // and can be combined with other parameters as usual!
    ParamBuilder::query(),
)
    .build_state(&mut world)
    .build_system(|param: DynSystemParam, query: Query<()>| {
        let local: Local<usize> = param.downcast::<Local<usize>>().unwrap();
        assert_eq!(*local, 10);
    });
# world.run_system_once(system);
```

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn is<T>(self: &Self) -> bool` - Returns `true` if the inner system param is the same as `T`.
- `fn downcast<T>(self: Self) -> Option<T>` - Returns the inner system param if it is the correct type.
- `fn downcast_mut<'a, T>(self: &'a  mut Self) -> Option<T>` - Returns the inner system parameter if it is the correct type.
- `fn downcast_mut_inner<'a, T>(self: &'a  mut Self) -> Option<T>` - Returns the inner system parameter if it is the correct type.

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'world, 'state>(state: &'state  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'world>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`



## bevy_ecs::system::system_param::DynSystemParamState

*Struct*

The [`SystemParam::State`] for a [`DynSystemParam`].

**Tuple Struct**: `()`



## bevy_ecs::system::system_param::If

*Struct*

A [`SystemParam`] that wraps another parameter and causes its system to skip instead of failing when the parameter is invalid.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct SomeResource;
// This system will fail if `SomeResource` is not present.
fn fails_on_missing_resource(res: Res<SomeResource>) {}

// This system will skip without error if `SomeResource` is not present.
fn skips_on_missing_resource(res: If<Res<SomeResource>>) {
    // The inner parameter is available using `Deref`
    let some_resource: &SomeResource = &res;
}
# bevy_ecs::system::assert_is_system(skips_on_missing_resource);
```

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Methods:**

- `fn into_inner(self: Self) -> T` - Returns the inner `T`.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'world, 'state>(state: &'state  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'world>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_ecs::system::system_param::Local

*Struct*

A [`SystemParam`] that provides a system-private value of `T` that persists across system calls.

The initial value is created by calling `T`'s [`FromWorld::from_world`] (or [`Default::default`] if `T: Default`).

A local may only be accessed by the system itself and is therefore not visible to other systems.
If two or more systems specify the same local type each will have their own unique local.
If multiple [`SystemParam`]s within the same system each specify the same local type
each will get their own distinct data storage.

The supplied lifetime parameter is the [`SystemParam`]s `'s` lifetime.

# Examples

```
# use bevy_ecs::prelude::*;
# let world = &mut World::default();
fn counter(mut count: Local<u32>) -> u32 {
    *count += 1;
    *count
}
let mut counter_system = IntoSystem::into_system(counter);
counter_system.initialize(world);

// Counter is initialized to u32's default value of 0, and increases to 1 on first run.
assert_eq!(counter_system.run((), world).unwrap(), 1);
// Counter gets the same value and increases to 2 on its second call.
assert_eq!(counter_system.run((), world).unwrap(), 2);
```

A simple way to set a different default value for a local is by wrapping the value with an Option.

```
# use bevy_ecs::prelude::*;
# let world = &mut World::default();
fn counter_from_10(mut count: Local<Option<u32>>) -> u32 {
    let count = count.get_or_insert(10);
    *count += 1;
    *count
}
let mut counter_system = IntoSystem::into_system(counter_from_10);
counter_system.initialize(world);

// Counter is initialized at 10, and increases to 11 on first run.
assert_eq!(counter_system.run((), world).unwrap(), 11);
// Counter is only increased by 1 on subsequent runs.
assert_eq!(counter_system.run((), world).unwrap(), 12);
```

A system can have multiple `Local` values with the same type, each with distinct values.

```
# use bevy_ecs::prelude::*;
# let world = &mut World::default();
fn double_counter(mut count: Local<u32>, mut double_count: Local<u32>) -> (u32, u32) {
    *count += 1;
    *double_count += 2;
    (*count, *double_count)
}
let mut counter_system = IntoSystem::into_system(double_counter);
counter_system.initialize(world);

assert_eq!(counter_system.run((), world).unwrap(), (1, 2));
assert_eq!(counter_system.run((), world).unwrap(), (2, 4));
```

This example shows that two systems using the same type for their own `Local` get distinct locals.

```
# use bevy_ecs::prelude::*;
# let world = &mut World::default();
fn write_to_local(mut local: Local<usize>) {
    *local = 42;
}
fn read_from_local(local: Local<usize>) -> usize {
    *local
}
let mut write_system = IntoSystem::into_system(write_to_local);
let mut read_system = IntoSystem::into_system(read_from_local);
write_system.initialize(world);
read_system.initialize(world);

assert_eq!(read_system.run((), world).unwrap(), 0);
write_system.run((), world);
// The read local is still 0 due to the locals not being shared.
assert_eq!(read_system.run((), world).unwrap(), 0);
```

You can use a `Local` to avoid reallocating memory every system call.

```
# use bevy_ecs::prelude::*;
fn some_system(mut vec: Local<Vec<u32>>) {
    // Do your regular system logic, using the vec, as normal.

    // At end of function, clear the vec's contents so its empty for next system call.
    // If it's possible the capacity could get too large, you may want to check and resize that as well.
    vec.clear();
}
```

N.B. A [`Local`]s value cannot be read or written to outside of the containing system.
To add configuration to a system, convert a capturing closure into the system instead:

```
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::assert_is_system;
struct Config(u32);
#[derive(Resource)]
struct MyU32Wrapper(u32);
fn reset_to_system(value: Config) -> impl FnMut(ResMut<MyU32Wrapper>) {
    move |mut val| val.0 = value.0
}

// .add_systems(reset_to_system(my_config))
# assert_is_system(reset_to_system(Config(10)));
```

**Generic Parameters:**
- 's
- T

**Tuple Struct**: `()`

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(_state: &<Self as >::State, _system_meta: & mut SystemMeta, _system_access: & mut SystemAccess, _world: & mut World)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, _system_meta: &SystemMeta, _world: UnsafeWorldCell<'w>, _change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::system::system_param::NonSendMarker

*Struct*

A dummy type that is [`!Send`](Send), to force systems to run on the main thread.

**Tuple Struct**: `()`

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn init_access(_state: &<Self as >::State, system_meta: & mut SystemMeta, _system_access: & mut SystemAccess, _world: & mut World)`
  - `fn get_param<'world, 'state>(_state: &'state  mut <Self as >::State, _system_meta: &SystemMeta, _world: UnsafeWorldCell<'world>, _change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`



## bevy_ecs::system::system_param::ParamSet

*Struct*

A collection of potentially conflicting [`SystemParam`]s allowed by disjoint access.

Allows systems to safely access and interact with up to 8 mutually exclusive [`SystemParam`]s, such as
two queries that reference the same mutable data or an event reader and writer of the same type.

Each individual [`SystemParam`] can be accessed by using the functions `p0()`, `p1()`, ..., `p7()`,
according to the order they are defined in the `ParamSet`. This ensures that there's either
only one mutable reference to a parameter at a time or any number of immutable references.

# Examples

The following system mutably accesses the same component two times,
which is not allowed due to rust's mutability rules.

```should_panic
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Health;
#
# #[derive(Component)]
# struct Enemy;
#
# #[derive(Component)]
# struct Ally;
#
// This will panic at runtime when the system gets initialized.
fn bad_system(
    mut enemies: Query<&mut Health, With<Enemy>>,
    mut allies: Query<&mut Health, With<Ally>>,
) {
    // ...
}
#
# let mut bad_system_system = IntoSystem::into_system(bad_system);
# let mut world = World::new();
# bad_system_system.initialize(&mut world);
# bad_system_system.run((), &mut world);
```

Conflicting `SystemParam`s like these can be placed in a `ParamSet`,
which leverages the borrow checker to ensure that only one of the contained parameters are accessed at a given time.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct Health;
#
# #[derive(Component)]
# struct Enemy;
#
# #[derive(Component)]
# struct Ally;
#
// Given the following system
fn fancy_system(
    mut set: ParamSet<(
        Query<&mut Health, With<Enemy>>,
        Query<&mut Health, With<Ally>>,
    )>
) {
    // This will access the first `SystemParam`.
    for mut health in set.p0().iter_mut() {
        // Do your fancy stuff here...
    }

    // The second `SystemParam`.
    // This would fail to compile if the previous parameter was still borrowed.
    for mut health in set.p1().iter_mut() {
        // Do even fancier stuff here...
    }
}
# bevy_ecs::system::assert_is_system(fancy_system);
```

Of course, `ParamSet`s can be used with any kind of `SystemParam`, not just [queries](Query).

```
# use bevy_ecs::prelude::*;
#
# #[derive(Message)]
# struct MyMessage;
# impl MyMessage {
#   pub fn new() -> Self { Self }
# }
fn message_system(
    mut set: ParamSet<(
        // PROBLEM: `MessageReader` and `MessageWriter` cannot be used together normally,
        // because they both need access to the same message queue.
        // SOLUTION: `ParamSet` allows these conflicting parameters to be used safely
        // by ensuring only one is accessed at a time.
        // Note that a better solution here is to use `MessageMutator`,
        // which both reads and writes messages with a single parameter.
        MessageReader<MyMessage>,
        MessageWriter<MyMessage>,
        // PROBLEM: `&World` needs read access to everything, which conflicts with
        // any mutable access in the same system.
        // SOLUTION: `ParamSet` ensures `&World` is only accessed when we're not
        // using the other mutable parameters.
        &World,
    )>,
) {
    for message in set.p0().read() {
        // ...
        # let _message = message;
    }
    set.p1().write(MyMessage::new());

    let entities = set.p2().entities();
    // ...
    # let _entities = entities;
}
# bevy_ecs::system::assert_is_system(message_system);
```

**Generic Parameters:**
- 'w
- 's
- T

**Methods:**

- `fn p0<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P0>` - Gets exclusive access to the parameter at index
- `fn p1<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P1>` - Gets exclusive access to the parameter at index
- `fn p2<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P2>` - Gets exclusive access to the parameter at index
- `fn p0<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P0>` - Gets exclusive access to the parameter at index
- `fn p1<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P1>` - Gets exclusive access to the parameter at index
- `fn p2<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P2>` - Gets exclusive access to the parameter at index
- `fn p3<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P3>` - Gets exclusive access to the parameter at index
- `fn p4<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P4>` - Gets exclusive access to the parameter at index
- `fn p5<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P5>` - Gets exclusive access to the parameter at index
- `fn p0<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P0>` - Gets exclusive access to the parameter at index
- `fn p0<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P0>` - Gets exclusive access to the parameter at index
- `fn p1<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P1>` - Gets exclusive access to the parameter at index
- `fn p0<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P0>` - Gets exclusive access to the parameter at index
- `fn p1<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P1>` - Gets exclusive access to the parameter at index
- `fn p2<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P2>` - Gets exclusive access to the parameter at index
- `fn p3<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P3>` - Gets exclusive access to the parameter at index
- `fn p0<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P0>` - Gets exclusive access to the parameter at index
- `fn p1<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P1>` - Gets exclusive access to the parameter at index
- `fn p2<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P2>` - Gets exclusive access to the parameter at index
- `fn p3<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P3>` - Gets exclusive access to the parameter at index
- `fn p4<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P4>` - Gets exclusive access to the parameter at index
- `fn p0<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P0>` - Gets exclusive access to the parameter at index
- `fn p1<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P1>` - Gets exclusive access to the parameter at index
- `fn p2<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P2>` - Gets exclusive access to the parameter at index
- `fn p3<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P3>` - Gets exclusive access to the parameter at index
- `fn p4<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P4>` - Gets exclusive access to the parameter at index
- `fn p5<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P5>` - Gets exclusive access to the parameter at index
- `fn p6<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P6>` - Gets exclusive access to the parameter at index
- `fn p0<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P0>` - Gets exclusive access to the parameter at index
- `fn p1<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P1>` - Gets exclusive access to the parameter at index
- `fn p2<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P2>` - Gets exclusive access to the parameter at index
- `fn p3<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P3>` - Gets exclusive access to the parameter at index
- `fn p4<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P4>` - Gets exclusive access to the parameter at index
- `fn p5<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P5>` - Gets exclusive access to the parameter at index
- `fn p6<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P6>` - Gets exclusive access to the parameter at index
- `fn p7<'a>(self: &'a  mut Self) -> SystemParamItem<'a, 'a, P7>` - Gets exclusive access to the parameter at index
- `fn get_mut(self: & mut Self, index: usize) -> <T as >::Item` - Accesses the parameter at the given index.
- `fn for_each<impl FnMut(T::Item<'_, '_>)>(self: & mut Self, f: impl Trait)` - Calls a closure for each parameter in the set.

**Traits:** ReadOnlySystemParam, ReadOnlySystemParam, ReadOnlySystemParam, ReadOnlySystemParam, ReadOnlySystemParam, ReadOnlySystemParam, ReadOnlySystemParam, ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'world, 'state>(state: &'state  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'world>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`



## bevy_ecs::system::system_param::ReadOnlySystemParam

*Trait*

A [`SystemParam`] that only reads a given [`World`].

# Safety
This must only be implemented for [`SystemParam`] impls that exclusively read the World passed in to [`SystemParam::get_param`]



## bevy_ecs::system::system_param::StaticSystemParam

*Struct*

A helper for using system parameters in generic contexts

This type is a [`SystemParam`] adapter which always has
`Self::Item == Self` (ignoring lifetimes for brevity),
no matter the argument [`SystemParam`] (`P`) (other than
that `P` must be `'static`)

This makes it useful for having arbitrary [`SystemParam`] type arguments
to function systems, or for generic types using the [`derive@SystemParam`]
derive:

```
# use bevy_ecs::prelude::*;
use bevy_ecs::system::{SystemParam, StaticSystemParam};
#[derive(SystemParam)]
struct GenericParam<'w,'s, T: SystemParam + 'static> {
    field: StaticSystemParam<'w, 's, T>,
}
fn do_thing_generically<T: SystemParam + 'static>(t: StaticSystemParam<T>) {}

fn check_always_is_system<T: SystemParam + 'static>(){
    bevy_ecs::system::assert_is_system(do_thing_generically::<T>);
}
```
Note that in a real case you'd generally want
additional bounds on `P`, for your use of the parameter
to have a reason to be generic.

For example, using this would allow a type to be generic over
whether a resource is accessed mutably or not, with
impls being bounded on [`P: Deref<Target=MyType>`](Deref), and
[`P: DerefMut<Target=MyType>`](DerefMut) depending on whether the
method requires mutable access or not.

The method which doesn't use this type will not compile:
```compile_fail
# use bevy_ecs::prelude::*;
# use bevy_ecs::system::{SystemParam, StaticSystemParam};

fn do_thing_generically<T: SystemParam + 'static>(t: T) {}

#[derive(SystemParam)]
struct GenericParam<'w, 's, T: SystemParam> {
    field: T,
    // Use the lifetimes in this type, or they will be unbound.
    phantom: std::marker::PhantomData<&'w &'s ()>
}
# fn check_always_is_system<T: SystemParam + 'static>(){
#    bevy_ecs::system::assert_is_system(do_thing_generically::<T>);
# }
```

**Generic Parameters:**
- 'w
- 's
- P

**Tuple Struct**: `()`

**Methods:**

- `fn into_inner(self: Self) -> SystemParamItem<'w, 's, P>` - Get the value of the parameter

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'world, 'state>(state: &'state  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'world>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_ecs::system::system_param::SystemBuffer

*Trait*

Types that can be used with [`Deferred<T>`] in systems.
This allows storing system-local data which is used to defer [`World`] mutations.

Types that implement `SystemBuffer` should take care to perform as many
computations up-front as possible. Buffers cannot be applied in parallel,
so you should try to minimize the time spent in [`SystemBuffer::apply`].

**Methods:**

- `apply`: Applies any deferred mutations to the [`World`].
- `queue`: Queues any deferred mutations to be applied at the next [`ApplyDeferred`](crate::prelude::ApplyDeferred).



## bevy_ecs::system::system_param::SystemChangeTick

*Struct*

A [`SystemParam`] that reads the previous and current change ticks of the system.

A system's change ticks are updated each time it runs:
- `last_run` copies the previous value of `change_tick`
- `this_run` copies the current value of [`World::read_change_tick`]

Component change ticks that are more recent than `last_run` will be detected by the system.
Those can be read by calling [`last_changed`](crate::change_detection::DetectChanges::last_changed)
on a [`Mut<T>`](crate::change_detection::Mut) or [`ResMut<T>`](ResMut).

**Methods:**

- `fn this_run(self: &Self) -> Tick` - Returns the current [`World`] change tick seen by the system.
- `fn last_run(self: &Self) -> Tick` - Returns the [`World`] change tick seen by the system the previous time it ran.

**Traits:** Copy, ReadOnlySystemParam

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SystemParam**
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn init_access(_state: &<Self as >::State, _system_meta: & mut SystemMeta, _system_access: & mut SystemAccess, _world: & mut World)`
  - `fn get_param<'w, 's>(_state: &'s  mut <Self as >::State, system_meta: &SystemMeta, _world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::system::system_param::SystemParam

*Trait*

A parameter that can be used in a [`System`](super::System).

# Derive

This trait can be derived with the [`derive@super::SystemParam`] macro.
This macro only works if each field on the derived struct implements [`SystemParam`].
Note: There are additional requirements on the field types.
See the *Generic `SystemParam`s* section for details and workarounds of the probable
cause if this derive causes an error to be emitted.

Derived `SystemParam` structs may have two lifetimes: `'w` for data stored in the [`World`],
and `'s` for data stored in the parameter's state.

The following list shows the most common [`SystemParam`]s and which lifetime they require

```
# use bevy_ecs::prelude::*;
# #[derive(Component)]
# struct SomeComponent;
# #[derive(Resource)]
# struct SomeResource;
# #[derive(Message)]
# struct SomeMessage;
# #[derive(Resource)]
# struct SomeOtherResource;
# use bevy_ecs::system::SystemParam;
# #[derive(SystemParam)]
# struct ParamsExample<'w, 's> {
#    query:
Query<'w, 's, Entity>,
#    query2:
Query<'w, 's, &'static SomeComponent>,
#    res:
Res<'w, SomeResource>,
#    res_mut:
ResMut<'w, SomeOtherResource>,
#    local:
Local<'s, u8>,
#    commands:
Commands<'w, 's>,
#    message_reader:
MessageReader<'w, 's, SomeMessage>,
#    message_writer:
MessageWriter<'w, SomeMessage>
# }
```
## `PhantomData`

[`PhantomData`] is a special type of `SystemParam` that does nothing.
This is useful for constraining generic types or lifetimes.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct SomeResource;
use std::marker::PhantomData;
use bevy_ecs::system::SystemParam;

#[derive(SystemParam)]
struct MyParam<'w, Marker: 'static> {
    foo: Res<'w, SomeResource>,
    marker: PhantomData<Marker>,
}

fn my_system<T: 'static>(param: MyParam<T>) {
    // Access the resource through `param.foo`
}

# bevy_ecs::system::assert_is_system(my_system::<()>);
```

# Generic `SystemParam`s

When using the derive macro, you may see an error in the form of:

```text
expected ... [ParamType]
found associated type `<[ParamType] as SystemParam>::Item<'_, '_>`
```
where `[ParamType]` is the type of one of your fields.
To solve this error, you can wrap the field of type `[ParamType]` with [`StaticSystemParam`]
(i.e. `StaticSystemParam<[ParamType]>`).

## Details

The derive macro requires that the [`SystemParam`] implementation of
each field `F`'s [`Item`](`SystemParam::Item`)'s is itself `F`
(ignoring lifetimes for simplicity).
This assumption is due to type inference reasons, so that the derived [`SystemParam`] can be
used as an argument to a function system.
If the compiler cannot validate this property for `[ParamType]`, it will error in the form shown above.

This will most commonly occur when working with `SystemParam`s generically, as the requirement
has not been proven to the compiler.

## Custom Validation Messages

When using the derive macro, any [`SystemParamValidationError`]s will be propagated from the sub-parameters.
If you want to override the error message, add a `#[system_param(validation_message = "New message")]` attribute to the parameter.

```
# use bevy_ecs::prelude::*;
# #[derive(Resource)]
# struct SomeResource;
# use bevy_ecs::system::SystemParam;
#
#[derive(SystemParam)]
struct MyParam<'w> {
    #[system_param(validation_message = "Custom Message")]
    foo: Res<'w, SomeResource>,
}

let mut world = World::new();
let err = world.run_system_cached(|param: MyParam| {}).unwrap_err();
let expected = "Parameter `MyParam::foo` failed validation: Custom Message";
# #[cfg(feature="Trace")] // Without debug_utils/debug enabled MyParam::foo is stripped and breaks the assert
assert!(err.to_string().contains(expected));
```

## Builders

If you want to use a [`SystemParamBuilder`](crate::system::SystemParamBuilder) with a derived [`SystemParam`] implementation,
add a `#[system_param(builder)]` attribute to the struct.
This will generate a builder struct whose name is the param struct suffixed with `Builder`.
The builder will not be `pub`, so you may want to expose a method that returns an `impl SystemParamBuilder<T>`.

```
mod custom_param {
#     use bevy_ecs::{
#         prelude::*,
#         system::{LocalBuilder, QueryParamBuilder, SystemParam},
#     };
#
    #[derive(SystemParam)]
    #[system_param(builder)]
    pub struct CustomParam<'w, 's> {
        query: Query<'w, 's, ()>,
        local: Local<'s, usize>,
    }

    impl<'w, 's> CustomParam<'w, 's> {
        pub fn builder(
            local: usize,
            query: impl FnOnce(&mut QueryBuilder<()>),
        ) -> impl SystemParamBuilder<Self> {
            CustomParamBuilder {
                local: LocalBuilder(local),
                query: QueryParamBuilder::new(query),
            }
        }
    }
}

use custom_param::CustomParam;

# use bevy_ecs::prelude::*;
# #[derive(Component)]
# struct A;
#
# let mut world = World::new();
#
let system = (CustomParam::builder(100, |builder| {
    builder.with::<A>();
}),)
    .build_state(&mut world)
    .build_system(|param: CustomParam| {});
```

# Safety

The implementor must ensure the following is true.
- [`SystemParam::init_access`] correctly registers all [`World`] accesses used
  by [`SystemParam::get_param`] with the provided [`system_meta`](SystemMeta).
- None of the world accesses may conflict with any prior accesses registered
  on `system_meta`.

**Methods:**

- `State`: Used to store data which persists across invocations of a system.
- `Item`: The item type returned when constructing this system param.
- `init_state`: Creates a new instance of this param's [`State`](SystemParam::State).
- `init_access`: Registers any [`World`] access used by this [`SystemParam`].
- `apply`: Applies any deferred mutations stored in this [`SystemParam`]'s state.
- `queue`: Queues any deferred mutations to be applied at the next [`ApplyDeferred`](crate::prelude::ApplyDeferred).
- `get_param`: Creates a parameter to be passed into a [`SystemParamFunction`](super::SystemParamFunction).



## bevy_ecs::system::system_param::SystemParamItem

*Type Alias*: `<P as SystemParam>::Item`

Shorthand way of accessing the associated type [`SystemParam::Item`] for a given [`SystemParam`].



## bevy_ecs::system::system_param::SystemParamValidationError

*Struct*

An error that occurs when a system parameter is not valid,
used by system executors to determine what to do with a system.

Returned as an error from [`SystemParam::get_param`],
and handled using the unified error handling mechanisms defined in [`bevy_ecs::error`].

**Fields:**
- `skipped: bool` - Whether the system should be skipped.
- `message: alloc::borrow::Cow<'static, str>` - A message describing the validation error.
- `param: bevy_utils::prelude::DebugName` - A string identifying the invalid parameter.
- `field: alloc::borrow::Cow<'static, str>` - A string identifying the field within a parameter using `#[derive(SystemParam)]`.

**Methods:**

- `fn skipped<T, impl Into<Cow<'static, str>>>(message: impl Trait) -> Self` - Constructs a `SystemParamValidationError` that skips the system.
- `fn invalid<T, impl Into<Cow<'static, str>>>(message: impl Trait) -> Self` - Constructs a `SystemParamValidationError` for an invalid parameter that should be treated as an error.
- `fn new<T, impl Into<Cow<'static, str>>, impl Into<Cow<'static, str>>>(skipped: bool, message: impl Trait, field: impl Trait) -> Self` - Constructs a `SystemParamValidationError` for an invalid parameter.

**Traits:** Eq, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> Result<(), core::fmt::Error>`



## Module: lifetimeless

Contains type aliases for built-in [`SystemParam`]s with `'static` lifetimes.
This makes it more convenient to refer to these types in contexts where
explicit lifetime annotations are required.

Note that this is entirely safe and tracks lifetimes correctly.
This purely exists for convenience.

You can't instantiate a static `SystemParam`, you'll always end up with
`Res<'w, T>`, `ResMut<'w, T>` or `&'w T` bound to the lifetime of the provided
`&'w World`.

[`SystemParam`]: super::SystemParam



