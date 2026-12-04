**bevy_ecs > schedule > condition > common_conditions**

# Module: schedule::condition::common_conditions

## Contents

**Functions**

- [`any_component_removed`](#any_component_removed) - A [`SystemCondition`]-satisfying system that returns `true`
- [`any_match_filter`](#any_match_filter) - A [`SystemCondition`]-satisfying system that returns `true`
- [`any_with_component`](#any_with_component) - A [`SystemCondition`]-satisfying system that returns `true`
- [`condition_changed`](#condition_changed) - Generates a [`SystemCondition`] that returns true when the passed one changes.
- [`condition_changed_to`](#condition_changed_to) - Generates a [`SystemCondition`] that returns true when the result of
- [`not`](#not) - Generates a [`SystemCondition`] that inverses the result of passed one.
- [`on_message`](#on_message) - A [`SystemCondition`]-satisfying system that returns `true`
- [`resource_added`](#resource_added) - A [`SystemCondition`]-satisfying system that returns `true`
- [`resource_changed`](#resource_changed) - A [`SystemCondition`]-satisfying system that returns `true`
- [`resource_changed_or_removed`](#resource_changed_or_removed) - A [`SystemCondition`]-satisfying system that returns `true`
- [`resource_equals`](#resource_equals) - Generates a [`SystemCondition`]-satisfying closure that returns `true`
- [`resource_exists`](#resource_exists) - A [`SystemCondition`]-satisfying system that returns `true`
- [`resource_exists_and`](#resource_exists_and) - Generates a [`SystemCondition`]-satisfying closure that returns `true`
- [`resource_exists_and_changed`](#resource_exists_and_changed) - A [`SystemCondition`]-satisfying system that returns `true`
- [`resource_exists_and_equals`](#resource_exists_and_equals) - Generates a [`SystemCondition`]-satisfying closure that returns `true`
- [`resource_removed`](#resource_removed) - A [`SystemCondition`]-satisfying system that returns `true`
- [`run_once`](#run_once) - A [`SystemCondition`]-satisfying system that returns `true`

---

## bevy_ecs::schedule::condition::common_conditions::any_component_removed

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if there are any entity with a component of the given type removed.

```rust
fn any_component_removed<T>(removals: crate::lifecycle::RemovedComponents<T>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::any_match_filter

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if there are any entities that match the given [`QueryFilter`].

For a simple `With<T>` filter, this is equivalent to [`any_with_component::<T>()`].

To skip a system with a [`Query`] parameter if the query is empty,
you may instead use [`Populated`](crate::prelude::Populated), if the query may match multiple entities,
or [`Single`](crate::prelude::Single), if it will only match one.

```rust
fn any_match_filter<F>(query: crate::Query<(), F>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::any_with_component

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if there are any entities with the given component type.

This is equivalent to [`any_match_filter::<With<T>>()`]

To skip a system with a [`Query`] parameter if the query is empty,
you may instead use [`Populated`](crate::prelude::Populated), if the query may match multiple entities,
or [`Single`](crate::prelude::Single), if it will only match one.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
schedule.add_systems(
    my_system.run_if(any_with_component::<MyComponent>),
);

#[derive(Component)]
struct MyComponent;

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// No entities exist yet with a `MyComponent` component so `my_system` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 0);

world.spawn(MyComponent);

// An entities with `MyComponent` now exists so `my_system` will run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
```

```rust
fn any_with_component<T>(query: crate::Query<(), crate::With<T>>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::condition_changed

*Function*

Generates a [`SystemCondition`] that returns true when the passed one changes.

The first time this is called, the passed condition is assumed to have been previously false.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
schedule.add_systems(
    my_system.run_if(condition_changed(resource_exists::<MyResource>)),
);

#[derive(Resource)]
struct MyResource;

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// `MyResource` is initially there, the inner condition is true, the system runs once
world.insert_resource(MyResource);
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);

// We remove `MyResource`, the inner condition is now false, the system runs one more time.
world.remove_resource::<MyResource>();
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 2);
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 2);
```

```rust
fn condition_changed<Marker, CIn, C>(condition: C) -> impl Trait
```



## bevy_ecs::schedule::condition::common_conditions::condition_changed_to

*Function*

Generates a [`SystemCondition`] that returns true when the result of
the passed one went from false to true since the last time this was called.

The first time this is called, the passed condition is assumed to have been previously false.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
schedule.add_systems(
    my_system.run_if(condition_changed_to(true, resource_exists::<MyResource>)),
);

#[derive(Resource)]
struct MyResource;

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// `MyResource` is initially there, the inner condition is true, the system runs once
world.insert_resource(MyResource);
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);

// We remove `MyResource`, the inner condition is now false, the system doesn't run.
world.remove_resource::<MyResource>();
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);

// We reinsert `MyResource` again, so the system will run one more time
world.insert_resource(MyResource);
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 2);
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 2);
```

```rust
fn condition_changed_to<Marker, CIn, C>(to: bool, condition: C) -> impl Trait
```



## bevy_ecs::schedule::condition::common_conditions::not

*Function*

Generates a [`SystemCondition`] that inverses the result of passed one.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
schedule.add_systems(
    // `not` will inverse any condition you pass in.
    // Since the condition we choose always returns true
    // this system will never run
    my_system.run_if(not(always)),
);

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

fn always() -> bool {
    true
}

schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 0);
```

```rust
fn not<Marker, TOut, T>(condition: T) -> super::NotSystem<<T as >::System>
```



## bevy_ecs::schedule::condition::common_conditions::on_message

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if there are any new messages of the given type since it was last called.

To skip a system based on messages that it reads, use [`PopulatedMessageReader`](crate::prelude::PopulatedMessageReader) instead.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
# world.init_resource::<Messages<MyMessage>>();
# schedule.add_systems(bevy_ecs::message::message_update_system.before(my_system));

schedule.add_systems(
    my_system.run_if(on_message::<MyMessage>),
);

#[derive(Message)]
struct MyMessage;

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// No new `MyMessage` messages have been pushed so `my_system` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 0);

world.resource_mut::<Messages<MyMessage>>().write(MyMessage);

// A `MyMessage` message has been pushed so `my_system` will run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
```

```rust
fn on_message<M>(reader: crate::MessageReader<M>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::resource_added

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if the resource of the given type has been added since the condition was last checked.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
schedule.add_systems(
    // `resource_added` will only return true if the
    // given resource was just added
    my_system.run_if(resource_added::<Counter>),
);

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

world.init_resource::<Counter>();

// `Counter` was just added so `my_system` will run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);

// `Counter` was not just added so `my_system` will not run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
```

```rust
fn resource_added<T>(res: Option<crate::Res<T>>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::resource_changed

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if the resource of the given type has been added or mutably dereferenced
since the condition was last checked.

**Note** that simply *mutably dereferencing* a resource is considered a change ([`DerefMut`](std::ops::DerefMut)).
Bevy does not compare resources to their previous values.

# Panics

The condition will panic if the resource does not exist.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
schedule.add_systems(
    // `resource_changed` will only return true if the
    // given resource was just changed (or added)
    my_system.run_if(
        resource_changed::<Counter>
        // By default detecting changes will also trigger if the resource was
        // just added, this won't work with my example so I will add a second
        // condition to make sure the resource wasn't just added
        .and_then(not(resource_added::<Counter>))
    ),
);

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// `Counter` hasn't been changed so `my_system` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 0);

world.resource_mut::<Counter>().0 = 50;

// `Counter` was just changed so `my_system` will run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 51);
```

```rust
fn resource_changed<T>(res: crate::Res<T>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::resource_changed_or_removed

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if the resource of the given type has been added, removed or mutably dereferenced since the condition
was last checked.

**Note** that simply *mutably dereferencing* a resource is considered a change ([`DerefMut`](std::ops::DerefMut)).
Bevy does not compare resources to their previous values.

The condition will return `false` if the resource does not exist.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
schedule.add_systems(
    // `resource_changed_or_removed` will only return true if the
    // given resource was just changed or removed (or added)
    my_system.run_if(
        resource_changed_or_removed::<Counter>
        // By default detecting changes will also trigger if the resource was
        // just added, this won't work with my example so I will add a second
        // condition to make sure the resource wasn't just added
        .and_then(not(resource_added::<Counter>))
    ),
);

#[derive(Resource, Default)]
struct MyResource;

// If `Counter` exists, increment it, otherwise insert `MyResource`
fn my_system(mut commands: Commands, mut counter: Option<ResMut<Counter>>) {
    if let Some(mut counter) = counter {
        counter.0 += 1;
    } else {
        commands.init_resource::<MyResource>();
    }
}

// `Counter` hasn't been changed so `my_system` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 0);

world.resource_mut::<Counter>().0 = 50;

// `Counter` was just changed so `my_system` will run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 51);

world.remove_resource::<Counter>();

// `Counter` was just removed so `my_system` will run
schedule.run(&mut world);
assert_eq!(world.contains_resource::<MyResource>(), true);
```

```rust
fn resource_changed_or_removed<T>(res: Option<crate::Res<T>>, existed: crate::Local<bool>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::resource_equals

*Function*

Generates a [`SystemCondition`]-satisfying closure that returns `true`
if the resource is equal to `value`.

# Panics

The condition will panic if the resource does not exist.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default, PartialEq)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
schedule.add_systems(
    // `resource_equals` will only return true if the given resource equals the given value
    my_system.run_if(resource_equals(Counter(0))),
);

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// `Counter` is `0` so `my_system` can run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);

// `Counter` is no longer `0` so `my_system` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
```

```rust
fn resource_equals<T>(value: T) -> impl Trait
```



## bevy_ecs::schedule::condition::common_conditions::resource_exists

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if the resource exists.

To skip a system with a [`Res`] or [`ResMut`](crate::prelude::ResMut) parameter if the resource does not exist,
you may instead wrap the parameter in [`If`](crate::prelude::If), like `If<Res<T>>` or `If<ResMut<T>>`.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
schedule.add_systems(
    // `resource_exists` will only return true if the given resource exists in the world
    my_system.run_if(resource_exists::<Counter>),
);

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// `Counter` hasn't been added so `my_system` won't run
schedule.run(&mut world);
world.init_resource::<Counter>();

// `Counter` has now been added so `my_system` can run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
```

```rust
fn resource_exists<T>(res: Option<crate::Res<T>>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::resource_exists_and

*Function*

Generates a [`SystemCondition`]-satisfying closure that returns `true`
if the resource exists and satisfies a closure.

The condition will return `false` if the resource does not exist.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, PartialEq)]
# struct Counter(i16);
# #[derive(Resource)]
# struct ShouldRun(String);
# let mut schedule = Schedule::default();
# let mut world = World::new();
schedule.add_systems(
    // `resource_exists_and` will only return true
    // if the given resource exists and satisfies the given condition
    increment.run_if(resource_exists_and(|should_run: &ShouldRun| should_run.0.is_ascii())),
);

fn increment(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

world.insert_resource(Counter(0));

// `ShouldRun` hasn't been added, so `increment` can't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 0);
world.insert_resource(ShouldRun(String::from("bevy")));

// `ShouldRun` exists and satisfies the run conditions, so `increment` can run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
world.get_resource_mut::<ShouldRun>().unwrap().0 = String::from("bevy ❤");

// `ShouldRun` exists but has non-ASCII characters and thus
// does not satisfy the run conditions, so `increment` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
```

```rust
fn resource_exists_and<T, impl Fn(&T) -> bool>(condition: impl Trait) -> impl Trait
```



## bevy_ecs::schedule::condition::common_conditions::resource_exists_and_changed

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if the resource of the given type has been added or mutably dereferenced since the condition
was last checked.

**Note** that simply *mutably dereferencing* a resource is considered a change ([`DerefMut`](std::ops::DerefMut)).
Bevy does not compare resources to their previous values.

The condition will return `false` if the resource does not exist.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
schedule.add_systems(
    // `resource_exists_and_changed` will only return true if the
    // given resource exists and was just changed (or added)
    my_system.run_if(
        resource_exists_and_changed::<Counter>
        // By default detecting changes will also trigger if the resource was
        // just added, this won't work with my example so I will add a second
        // condition to make sure the resource wasn't just added
        .and_then(not(resource_added::<Counter>))
    ),
);

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// `Counter` doesn't exist so `my_system` won't run
schedule.run(&mut world);
world.init_resource::<Counter>();

// `Counter` hasn't been changed so `my_system` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 0);

world.resource_mut::<Counter>().0 = 50;

// `Counter` was just changed so `my_system` will run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 51);
```

```rust
fn resource_exists_and_changed<T>(res: Option<crate::Res<T>>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::resource_exists_and_equals

*Function*

Generates a [`SystemCondition`]-satisfying closure that returns `true`
if the resource exists and is equal to `value`.

The condition will return `false` if the resource does not exist.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default, PartialEq)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
schedule.add_systems(
    // `resource_exists_and_equals` will only return true
    // if the given resource exists and equals the given value
    my_system.run_if(resource_exists_and_equals(Counter(0))),
);

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// `Counter` hasn't been added so `my_system` can't run
schedule.run(&mut world);
world.init_resource::<Counter>();

// `Counter` is `0` so `my_system` can run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);

// `Counter` is no longer `0` so `my_system` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
```

```rust
fn resource_exists_and_equals<T>(value: T) -> impl Trait
```



## bevy_ecs::schedule::condition::common_conditions::resource_removed

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
if the resource of the given type has been removed since the condition was last checked.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
schedule.add_systems(
    // `resource_removed` will only return true if the
    // given resource was just removed
    my_system.run_if(resource_removed::<MyResource>),
);

#[derive(Resource, Default)]
struct MyResource;

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

world.init_resource::<MyResource>();

// `MyResource` hasn't just been removed so `my_system` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 0);

world.remove_resource::<MyResource>();

// `MyResource` was just removed so `my_system` will run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
```

```rust
fn resource_removed<T>(res: Option<crate::Res<T>>, existed: crate::Local<bool>) -> bool
```



## bevy_ecs::schedule::condition::common_conditions::run_once

*Function*

A [`SystemCondition`]-satisfying system that returns `true`
on the first time the condition is run and false every time after.

# Example

```
# use bevy_ecs::prelude::*;
# #[derive(Resource, Default)]
# struct Counter(u8);
# let mut schedule = Schedule::default();
# let mut world = World::new();
# world.init_resource::<Counter>();
schedule.add_systems(
    // `run_once` will only return true the first time it's evaluated
    my_system.run_if(run_once),
);

fn my_system(mut counter: ResMut<Counter>) {
    counter.0 += 1;
}

// This is the first time the condition will be evaluated so `my_system` will run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);

// This is the seconds time the condition will be evaluated so `my_system` won't run
schedule.run(&mut world);
assert_eq!(world.resource::<Counter>().0, 1);
```

```rust
fn run_once(has_run: crate::Local<bool>) -> bool
```



