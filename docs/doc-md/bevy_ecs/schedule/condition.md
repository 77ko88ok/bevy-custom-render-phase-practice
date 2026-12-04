**bevy_ecs > schedule > condition**

# Module: schedule::condition

## Contents

**Modules**

- [`common_conditions`](#common_conditions) - A collection of [run conditions](SystemCondition) that may be useful in any bevy app.

**Traits**

- [`SystemCondition`](#systemcondition) - A system that determines if one or more scheduled systems should run.

**Type Aliases**

- [`AndEager`](#andeager) - Combines the outputs of two systems using the `&` operator (eagerly evaluated).
- [`AndThen`](#andthen) - Combines the outputs of two systems using the `&&` operator (short-circuiting).
- [`BoxedCondition`](#boxedcondition) - A type-erased run condition stored in a [`Box`].
- [`NandEager`](#nandeager) - Combines and inverts the outputs of two systems using the `&` and `!` operators (eagerly evaluated).
- [`NandThen`](#nandthen) - Combines and inverts the outputs of two systems using the `&&` and `!` operators (short-circuiting).
- [`NorEager`](#noreager) - Combines and inverts the outputs of two systems using the `|` and `!` operators (eagerly evaluated).
- [`NorElse`](#norelse) - Combines and inverts the outputs of two systems using the `||` and `!` operators (short-circuiting).
- [`NotSystem`](#notsystem) - Invokes [`Not`] with the output of another system.
- [`OrEager`](#oreager) - Combines the outputs of two systems using the `|` operator (short-circuiting).
- [`OrElse`](#orelse) - Combines the outputs of two systems using the `||` operator (short-circuiting).
- [`Xnor`](#xnor) - Combines and inverts the outputs of two systems using the `^` and `!` operators (eagerly evaluated).
- [`Xor`](#xor) - Combines the outputs of two systems using the `^` operator (eagerly evaluated).

---

## bevy_ecs::schedule::condition::AndEager

*Type Alias*: `crate::system::CombinatorSystem<AndEagerMarker, A, B>`

Combines the outputs of two systems using the `&` operator (eagerly evaluated).



## bevy_ecs::schedule::condition::AndThen

*Type Alias*: `crate::system::CombinatorSystem<AndThenMarker, A, B>`

Combines the outputs of two systems using the `&&` operator (short-circuiting).



## bevy_ecs::schedule::condition::BoxedCondition

*Type Alias*: `alloc::boxed::Box<dyn ReadOnlySystem>`

A type-erased run condition stored in a [`Box`].



## bevy_ecs::schedule::condition::NandEager

*Type Alias*: `crate::system::CombinatorSystem<NandEagerMarker, A, B>`

Combines and inverts the outputs of two systems using the `&` and `!` operators (eagerly evaluated).



## bevy_ecs::schedule::condition::NandThen

*Type Alias*: `crate::system::CombinatorSystem<NandThenMarker, A, B>`

Combines and inverts the outputs of two systems using the `&&` and `!` operators (short-circuiting).



## bevy_ecs::schedule::condition::NorEager

*Type Alias*: `crate::system::CombinatorSystem<NorEagerMarker, A, B>`

Combines and inverts the outputs of two systems using the `|` and `!` operators (eagerly evaluated).



## bevy_ecs::schedule::condition::NorElse

*Type Alias*: `crate::system::CombinatorSystem<NorElseMarker, A, B>`

Combines and inverts the outputs of two systems using the `||` and `!` operators (short-circuiting).



## bevy_ecs::schedule::condition::NotSystem

*Type Alias*: `crate::system::AdapterSystem<NotMarker, S>`

Invokes [`Not`] with the output of another system.

See [`common_conditions::not`] for examples.



## bevy_ecs::schedule::condition::OrEager

*Type Alias*: `crate::system::CombinatorSystem<OrEagerMarker, A, B>`

Combines the outputs of two systems using the `|` operator (short-circuiting).



## bevy_ecs::schedule::condition::OrElse

*Type Alias*: `crate::system::CombinatorSystem<OrElseMarker, A, B>`

Combines the outputs of two systems using the `||` operator (short-circuiting).



## bevy_ecs::schedule::condition::SystemCondition

*Trait*

A system that determines if one or more scheduled systems should run.

Implemented for functions and closures that convert into [`System<Out=bool>`](System)
with [read-only](crate::system::ReadOnlySystemParam) parameters.

# Marker type parameter

`SystemCondition` trait has `Marker` type parameter, which has no special meaning,
but exists to work around the limitation of Rust's trait system.

Type parameter in return type can be set to `<()>` by calling [`IntoSystem::into_system`],
but usually have to be specified when passing a condition to a function.

```
# use bevy_ecs::schedule::SystemCondition;
# use bevy_ecs::system::IntoSystem;
fn not_condition<Marker>(a: impl SystemCondition<Marker>) -> impl SystemCondition<()> {
   IntoSystem::into_system(a.map(|x| !x))
}
```

# Examples
A condition that returns true every other time it's called.
```
# use bevy_ecs::prelude::*;
fn every_other_time() -> impl SystemCondition<()> {
    IntoSystem::into_system(|mut flag: Local<bool>| {
        *flag = !*flag;
        *flag
    })
}

# #[derive(Resource)] struct DidRun(bool);
# fn my_system(mut did_run: ResMut<DidRun>) { did_run.0 = true; }
# let mut schedule = Schedule::default();
schedule.add_systems(my_system.run_if(every_other_time()));
# let mut world = World::new();
# world.insert_resource(DidRun(false));
# schedule.run(&mut world);
# assert!(world.resource::<DidRun>().0);
# world.insert_resource(DidRun(false));
# schedule.run(&mut world);
# assert!(!world.resource::<DidRun>().0);
```

A condition that takes a bool as an input and returns it unchanged.

```
# use bevy_ecs::prelude::*;
fn identity() -> impl SystemCondition<(), In<bool>> {
    IntoSystem::into_system(|In(x): In<bool>| x)
}

# fn always_true() -> bool { true }
# let mut schedule = Schedule::default();
# #[derive(Resource)] struct DidRun(bool);
# fn my_system(mut did_run: ResMut<DidRun>) { did_run.0 = true; }
schedule.add_systems(my_system.run_if(always_true.pipe(identity())));
# let mut world = World::new();
# world.insert_resource(DidRun(false));
# schedule.run(&mut world);
# assert!(world.resource::<DidRun>().0);

**Methods:**

- `and_then`: Returns a new run condition that only returns `true`
- `and_eager`: Returns a new run condition that only returns `true`
- `nand_then`: Returns a new run condition that only returns `false`
- `nand_eager`: Returns a new run condition that only returns `false`
- `nor_else`: Returns a new run condition that only returns `true`
- `nor_eager`: Returns a new run condition that only returns `true`
- `or_else`: Returns a new run condition that returns `true`
- `or_eager`: Returns a new run condition that returns `true`
- `xnor`: Returns a new run condition that only returns `true`
- `xor`: Returns a new run condition that only returns `true`



## bevy_ecs::schedule::condition::Xnor

*Type Alias*: `crate::system::CombinatorSystem<XnorMarker, A, B>`

Combines and inverts the outputs of two systems using the `^` and `!` operators (eagerly evaluated).



## bevy_ecs::schedule::condition::Xor

*Type Alias*: `crate::system::CombinatorSystem<XorMarker, A, B>`

Combines the outputs of two systems using the `^` operator (eagerly evaluated).



## Module: common_conditions

A collection of [run conditions](SystemCondition) that may be useful in any bevy app.



