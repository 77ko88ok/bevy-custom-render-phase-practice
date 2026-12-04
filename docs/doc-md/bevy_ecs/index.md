# bevy_ecs

# Bevy ECS

[![License](https://img.shields.io/badge/license-MIT%2FApache-blue.svg)](https://github.com/bevyengine/bevy#license)
[![Crates.io](https://img.shields.io/crates/v/bevy_ecs.svg)](https://crates.io/crates/bevy_ecs)
[![Downloads](https://img.shields.io/crates/d/bevy_ecs.svg)](https://crates.io/crates/bevy_ecs)
[![Docs](https://docs.rs/bevy_ecs/badge.svg)](https://docs.rs/bevy_ecs/latest/bevy_ecs/)
[![Discord](https://img.shields.io/discord/691052431525675048.svg?label=&logo=discord&logoColor=ffffff&color=7389D8&labelColor=6A7EC2)](https://discord.gg/bevy)

## What is Bevy ECS?

Bevy ECS is an Entity Component System custom-built for the [Bevy][bevy] game engine.
It aims to be simple to use, ergonomic, fast, massively parallel, opinionated, and featureful.
It was created specifically for Bevy's needs, but it can easily be used as a standalone crate in other projects.

## ECS

All app logic in Bevy uses the Entity Component System paradigm, which is often shortened to ECS. ECS is a software pattern that involves breaking your program up into Entities, Components, and Systems. Entities are unique "things" that are assigned groups of Components, which are then processed using Systems.

For example, one entity might have a `Position` and `Velocity` component, whereas another entity might have a `Position` and `UI` component. You might have a movement system that runs on all entities with a Position and Velocity component.

The ECS pattern encourages clean, decoupled designs by forcing you to break up your app data and logic into its core components. It also helps make your code faster by optimizing memory access patterns and making parallelism easier.

## Concepts

Bevy ECS is Bevy's implementation of the ECS pattern. Unlike other Rust ECS implementations, which often require complex lifetimes, traits, builder patterns, or macros, Bevy ECS uses normal Rust data types for all of these concepts:

### Components

Components are normal Rust structs. They are data stored in a `World` and specific instances of Components correlate to Entities.

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct Position { x: f32, y: f32 }
```

### Worlds

Entities, Components, and Resources are stored in a `World`. Worlds, much like `std::collections`'s `HashSet` and `Vec`, expose operations to insert, read, write, and remove the data they store.

```rust
use bevy_ecs::world::World;

let world = World::default();
```

### Entities

Entities are unique identifiers that correlate to zero or more Components.

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct Position { x: f32, y: f32 }
#[derive(Component)]
struct Velocity { x: f32, y: f32 }

let mut world = World::new();

let entity = world
    .spawn((Position { x: 0.0, y: 0.0 }, Velocity { x: 1.0, y: 0.0 }))
    .id();

let entity_ref = world.entity(entity);
let position = entity_ref.get::<Position>().unwrap();
let velocity = entity_ref.get::<Velocity>().unwrap();
```

### Systems

Systems are normal Rust functions. Thanks to the Rust type system, Bevy ECS can use function parameter types to determine what data needs to be sent to the system. It also uses this "data access" information to determine what Systems can run in parallel with each other.

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct Position { x: f32, y: f32 }

fn print_position(query: Query<(Entity, &Position)>) {
    for (entity, position) in &query {
        println!("Entity {} is at position: x {}, y {}", entity, position.x, position.y);
    }
}
```

### Resources

Apps often require unique resources, such as asset collections, renderers, audio servers, time, etc. Bevy ECS makes this pattern a first class citizen. `Resource` is a special kind of component that does not belong to any entity. Instead, it is identified uniquely by its type:

```rust
use bevy_ecs::prelude::*;

#[derive(Resource, Default)]
struct Time {
    seconds: f32,
}

let mut world = World::new();

world.insert_resource(Time::default());

let time = world.get_resource::<Time>().unwrap();

// You can also access resources from Systems
fn print_time(time: Res<Time>) {
    println!("{}", time.seconds);
}
```

### Schedules

Schedules run a set of Systems according to some execution strategy.
Systems can be added to any number of System Sets, which are used to control their scheduling metadata.

The built in "parallel executor" considers dependencies between systems and (by default) run as many of them in parallel as possible. This maximizes performance, while keeping the system execution safe. To control the system ordering, define explicit dependencies between systems and their sets.

## Using Bevy ECS

Bevy ECS should feel very natural for those familiar with Rust syntax:

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct Position { x: f32, y: f32 }
#[derive(Component)]
struct Velocity { x: f32, y: f32 }

// This system moves each entity with a Position and Velocity component
fn movement(mut query: Query<(&mut Position, &Velocity)>) {
    for (mut position, velocity) in &mut query {
        position.x += velocity.x;
        position.y += velocity.y;
    }
}

fn main() {
    // Create a new empty World to hold our Entities and Components
    let mut world = World::new();

    // Spawn an entity with Position and Velocity components
    world.spawn((
        Position { x: 0.0, y: 0.0 },
        Velocity { x: 1.0, y: 0.0 },
    ));

    // Create a new Schedule, which defines an execution strategy for Systems
    let mut schedule = Schedule::default();

    // Add our system to the schedule
    schedule.add_systems(movement);

    // Run the schedule once. If your app has a "loop", you would run this once per loop
    schedule.run(&mut world);
}
```

## Features

### Query Filters

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct Position { x: f32, y: f32 }
#[derive(Component)]
struct Player;
#[derive(Component)]
struct Alive;

// Gets the Position component of all Entities with Player component and without the Alive
// component.
fn system(query: Query<&Position, (With<Player>, Without<Alive>)>) {
    for position in &query {
    }
}
```

### Change Detection

Bevy ECS tracks _all_ changes to Components and Resources.

Queries can filter for changed Components:

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct Position { x: f32, y: f32 }
#[derive(Component)]
struct Velocity { x: f32, y: f32 }

// Gets the Position component of all Entities whose Velocity has changed since the last run of the System
fn system_changed(query: Query<&Position, Changed<Velocity>>) {
    for position in &query {
    }
}

// Gets the Position component of all Entities that had a Velocity component added since the last run of the System
fn system_added(query: Query<&Position, Added<Velocity>>) {
    for position in &query {
    }
}
```

Resources also expose change state:

```rust
use bevy_ecs::prelude::*;

#[derive(Resource)]
struct Time(f32);

// Prints "time changed!" if the Time resource has changed since the last run of the System
fn system(time: Res<Time>) {
    if time.is_changed() {
        println!("time changed!");
    }
}
```

### Component Storage

Bevy ECS supports multiple component storage types.

Components can be stored in:

* **Tables**: Fast and cache friendly iteration, but slower adding and removing of components. This is the default storage type.
* **Sparse Sets**: Fast adding and removing of components, but slower iteration.

Component storage types are configurable, and they default to table storage if the storage is not manually defined.

```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct TableStoredComponent;

#[derive(Component)]
#[component(storage = "SparseSet")]
struct SparseStoredComponent;
```

### Component Bundles

Define sets of Components that should be added together.

```rust
use bevy_ecs::prelude::*;

#[derive(Default, Component)]
struct Player;
#[derive(Default, Component)]
struct Position { x: f32, y: f32 }
#[derive(Default, Component)]
struct Velocity { x: f32, y: f32 }

#[derive(Bundle, Default)]
struct PlayerBundle {
    player: Player,
    position: Position,
    velocity: Velocity,
}

let mut world = World::new();

// Spawn a new entity and insert the default PlayerBundle
world.spawn(PlayerBundle::default());

// Bundles play well with Rust's struct update syntax
world.spawn(PlayerBundle {
    position: Position { x: 1.0, y: 1.0 },
    ..Default::default()
});
```

### Messages

Messages offer a communication channel between one or more systems.
They can be sent using the `MessageWriter` system parameter and received with `MessageReader`.

```rust
use bevy_ecs::prelude::*;

#[derive(Message)]
struct Message(String);

fn writer(mut writer: MessageWriter<Message>) {
    writer.write(Message("Hello!".to_string()));
}

fn reader(mut reader: MessageReader<Message>) {
    for Message(message) in reader.read() {
        println!("{}", message);
    }
}
```

### Observers

Observers are systems that watch for a "trigger" of a specific `Event`:

```rust
use bevy_ecs::prelude::*;

#[derive(Event)]
struct Speak {
    message: String
}

let mut world = World::new();

world.add_observer(|event: On<Speak>| {
    println!("{}", event.message);
});

world.trigger(Speak {
    message: "Hello!".to_string(),
});
```

These differ from `MessageReader` and `MessageWriter` in that they are "reactive".
Rather than happening at a specific point in a schedule, they happen _immediately_ whenever a trigger happens.
Triggers can trigger other triggers, and they all will be evaluated at the same time!

If the event is an `EntityEvent`, it can also be triggered to target specific entities:

```rust
use bevy_ecs::prelude::*;

#[derive(EntityEvent)]
struct Explode {
    entity: Entity,
}

let mut world = World::new();
let entity = world.spawn_empty().id();

world.add_observer(|explode: On<Explode>, mut commands: Commands| {
    println!("Entity {} goes BOOM!", explode.entity);
    commands.entity(explode.entity).despawn();
});

world.trigger(Explode { entity });
```

[bevy]: https://bevy.org/

## Modules

### [`bevy_ecs`](bevy_ecs.md)

*29 modules, 6 macros*

### [`archetype`](archetype.md)

*1 type alias, 8 structs*

### [`archetype::Archetype`](archetype/Archetype.md)

*2 functions*

### [`archetype::ArchetypeId`](archetype/ArchetypeId.md)

*1 function*

### [`batching`](batching.md)

*1 struct*

### [`bundle`](bundle.md)

*4 traits*

### [`bundle::info`](bundle/info.md)

*1 enum, 3 structs*

### [`bundle::info::BundleInfo`](bundle/info/BundleInfo.md)

*4 functions*

### [`bundle::writer`](bundle/writer.md)

*2 structs*

### [`bundle::writer::BundleScratch`](bundle/writer/BundleScratch.md)

*1 function*

### [`bundle::writer::BundleWriter`](bundle/writer/BundleWriter.md)

*4 functions*

### [`change_detection`](change_detection.md)

*2 constants*

### [`change_detection::maybe_location`](change_detection/maybe_location.md)

*1 struct*

### [`change_detection::maybe_location::MaybeLocation`](change_detection/maybe_location/MaybeLocation.md)

*4 functions*

### [`change_detection::params`](change_detection/params.md)

*11 structs*

### [`change_detection::params::ContiguousComponentTicksMut`](change_detection/params/ContiguousComponentTicksMut.md)

*2 functions*

### [`change_detection::params::ContiguousComponentTicksRef`](change_detection/params/ContiguousComponentTicksRef.md)

*2 functions*

### [`change_detection::params::ContiguousMut`](change_detection/params/ContiguousMut.md)

*4 functions*

### [`change_detection::params::ContiguousRef`](change_detection/params/ContiguousRef.md)

*1 function*

### [`change_detection::params::Mut`](change_detection/params/Mut.md)

*2 functions*

### [`change_detection::params::MutUntyped`](change_detection/params/MutUntyped.md)

*1 function*

### [`change_detection::params::NonSendMut`](change_detection/params/NonSendMut.md)

*1 function*

### [`change_detection::params::Res`](change_detection/params/Res.md)

*1 function*

### [`change_detection::params::ResMut`](change_detection/params/ResMut.md)

*1 function*

### [`change_detection::tick`](change_detection/tick.md)

*5 structs*

### [`change_detection::tick::Tick`](change_detection/tick/Tick.md)

*1 function*

### [`change_detection::traits`](change_detection/traits.md)

*2 traits*

### [`component`](component.md)

*1 enum, 2 traits, 3 structs*

### [`component::clone`](component/clone.md)

*1 enum, 1 type alias, 3 functions*

### [`component::clone::ComponentCloneBehavior`](component/clone/ComponentCloneBehavior.md)

*3 functions*

### [`component::constants`](component/constants.md)

*6 constants*

### [`component::info`](component/info.md)

*4 structs*

### [`component::info::Components`](component/info/Components.md)

*6 functions*

### [`component::private`](component/private.md)

*1 trait*

### [`component::register`](component/register.md)

*4 structs*

### [`component::register::ComponentsQueuedRegistrator`](component/register/ComponentsQueuedRegistrator.md)

*1 function*

### [`component::register::ComponentsRegistrator`](component/register/ComponentsRegistrator.md)

*4 functions*

### [`component::required`](component/required.md)

*1 enum, 4 structs*

### [`entity`](entity.md)

*2 enums, 7 modules, 9 structs*

### [`entity::Entities`](entity/Entities.md)

*4 functions*

### [`entity::Entity`](entity/Entity.md)

*5 functions*

### [`entity::EntityAllocator`](entity/EntityAllocator.md)

*3 functions*

### [`entity::EntityGeneration`](entity/EntityGeneration.md)

*2 functions*

### [`entity::EntityIndex`](entity/EntityIndex.md)

*1 function*

### [`entity::clone_entities`](entity/clone_entities.md)

*6 structs*

### [`entity::clone_entities::ComponentCloneCtx`](entity/clone_entities/ComponentCloneCtx.md)

*1 function*

### [`entity::clone_entities::EntityCloner`](entity/clone_entities/EntityCloner.md)

*4 functions*

### [`entity::clone_entities::EntityClonerBuilder`](entity/clone_entities/EntityClonerBuilder.md)

*9 functions*

### [`entity::clone_entities::private`](entity/clone_entities/private.md)

*1 enum, 2 structs, 2 traits*

### [`entity::entity_set`](entity/entity_set.md)

*1 struct, 5 traits*

### [`entity::hash`](entity/hash.md)

*2 structs*

### [`entity::hash_map`](entity/hash_map.md)

*1 type alias, 3 structs*

### [`entity::hash_map::EntityEquivalentHashMap`](entity/hash_map/EntityEquivalentHashMap.md)

*2 functions*

### [`entity::hash_set`](entity/hash_set.md)

*1 type alias, 5 structs*

### [`entity::hash_set::EntityEquivalentHashSet`](entity/hash_set/EntityEquivalentHashSet.md)

*3 functions*

### [`entity::index_map`](entity/index_map.md)

*1 type alias, 8 structs*

### [`entity::index_map::EntityEquivalentIndexMap`](entity/index_map/EntityEquivalentIndexMap.md)

*5 functions*

### [`entity::index_set`](entity/index_set.md)

*1 type alias, 5 structs*

### [`entity::index_set::EntityEquivalentIndexSet`](entity/index_set/EntityEquivalentIndexSet.md)

*2 functions*

### [`entity::map_entities`](entity/map_entities.md)

*1 struct, 2 traits*

### [`entity::remote_allocator`](entity/remote_allocator.md)

*1 struct*

### [`entity::unique_array`](entity/unique_array.md)

*1 struct, 2 type aliases*

### [`entity::unique_slice`](entity/unique_slice.md)

*24 type aliases, 3 structs, 7 functions*

### [`entity::unique_slice::UniqueEntityEquivalentSlice`](entity/unique_slice/UniqueEntityEquivalentSlice.md)

*22 functions*

### [`entity::unique_vec`](entity/unique_vec.md)

*1 struct, 4 type aliases*

### [`entity::unique_vec::UniqueEntityEquivalentVec`](entity/unique_vec/UniqueEntityEquivalentVec.md)

*2 functions*

### [`entity_disabling`](entity_disabling.md)

*2 structs*

### [`error`](error.md)

*1 type alias*

### [`error::bevy_error`](error/bevy_error.md)

*1 enum, 1 function, 1 struct, 2 traits*

### [`error::bevy_error::BevyError`](error/bevy_error/BevyError.md)

*2 functions*

### [`error::command_handling`](error/command_handling.md)

*2 traits*

### [`error::handler`](error/handler.md)

*1 enum, 1 struct, 1 type alias, 8 functions*

### [`event`](event.md)

*1 struct, 4 traits*

### [`event::EventKey`](event/EventKey.md)

*1 function*

### [`event::trigger`](event/trigger.md)

*1 function, 1 trait, 1 type alias, 4 structs*

### [`hierarchy`](hierarchy.md)

*2 type aliases, 3 structs*

### [`hierarchy::Children`](hierarchy/Children.md)

*5 functions*

### [`intern`](intern.md)

*1 trait, 2 structs*

### [`label`](label.md)

*2 traits*

### [`lifecycle`](lifecycle.md)

*16 structs, 3 type aliases, 5 constants*

### [`lifecycle::ComponentHooks`](lifecycle/ComponentHooks.md)

*5 functions*

### [`lifecycle::RemovedComponents`](lifecycle/RemovedComponents.md)

*3 functions*

### [`message`](message.md)

*1 struct, 1 trait*

### [`message::iterators`](message/iterators.md)

*3 structs*

### [`message::iterators::MessageParIter`](message/iterators/MessageParIter.md)

*1 function*

### [`message::message_cursor`](message/message_cursor.md)

*1 struct*

### [`message::message_mutator`](message/message_mutator.md)

*1 struct*

### [`message::message_mutator::MessageMutator`](message/message_mutator/MessageMutator.md)

*5 functions*

### [`message::message_reader`](message/message_reader.md)

*2 structs*

### [`message::message_reader::MessageReader`](message/message_reader/MessageReader.md)

*6 functions*

### [`message::message_registry`](message/message_registry.md)

*1 enum, 1 struct*

### [`message::message_writer`](message/message_writer.md)

*1 struct*

### [`message::messages`](message/messages.md)

*2 structs*

### [`message::messages::Messages`](message/messages/Messages.md)

*2 functions*

### [`message::mut_iterators`](message/mut_iterators.md)

*3 structs*

### [`message::mut_iterators::MessageMutParIter`](message/mut_iterators/MessageMutParIter.md)

*1 function*

### [`message::update`](message/update.md)

*3 functions*

### [`name`](name.md)

*4 structs*

### [`never`](never.md)

*1 type alias*

### [`observer::centralized_storage`](observer/centralized_storage.md)

*1 type alias, 3 structs*

### [`observer::condition`](observer/condition.md)

*1 struct*

### [`observer::distributed_storage`](observer/distributed_storage.md)

*3 structs, 3 traits*

### [`observer::distributed_storage::Observer`](observer/distributed_storage/Observer.md)

*4 functions*

### [`observer::runner`](observer/runner.md)

*1 type alias*

### [`observer::system_param`](observer/system_param.md)

*2 structs*

### [`observer::system_param::On`](observer/system_param/On.md)

*1 function*

### [`query::access`](query/access.md)

*3 enums, 7 structs*

### [`query::access::Access`](query/access/Access.md)

*4 functions*

### [`query::access::AccessFilters`](query/access/AccessFilters.md)

*1 function*

### [`query::access::FilteredAccess`](query/access/FilteredAccess.md)

*1 function*

### [`query::access_iter`](query/access_iter.md)

*1 function, 1 struct, 3 enums*

### [`query::access_iter::EcsAccessType`](query/access_iter/EcsAccessType.md)

*1 function*

### [`query::builder`](query/builder.md)

*1 struct*

### [`query::builder::QueryBuilder`](query/builder/QueryBuilder.md)

*4 functions*

### [`query::error`](query/error.md)

*1 struct, 2 enums*

### [`query::fetch`](query/fetch.md)

*2 type aliases, 6 structs, 7 traits*

### [`query::filter`](query/filter.md)

*2 traits, 7 structs*

### [`query::iter`](query/iter.md)

*9 structs*

### [`query::iter::QueryCombinationIter`](query/iter/QueryCombinationIter.md)

*1 function*

### [`query::iter::QueryIter`](query/iter/QueryIter.md)

*9 functions*

### [`query::iter::QueryManyIter`](query/iter/QueryManyIter.md)

*3 functions*

### [`query::iter::QueryManyUniqueIter`](query/iter/QueryManyUniqueIter.md)

*2 functions*

### [`query::iter::QuerySortedIter`](query/iter/QuerySortedIter.md)

*1 function*

### [`query::par_iter`](query/par_iter.md)

*4 structs*

### [`query::par_iter::QueryContiguousParIter`](query/par_iter/QueryContiguousParIter.md)

*1 function*

### [`query::state`](query/state.md)

*1 struct*

### [`query::state::QueryState`](query/state/QueryState.md)

*27 functions*

### [`query::world_query`](query/world_query.md)

*1 trait*

### [`reflect`](reflect.md)

*1 function, 1 struct*

### [`reflect::bundle`](reflect/bundle.md)

*2 structs*

### [`reflect::bundle::ReflectBundle`](reflect/bundle/ReflectBundle.md)

*5 functions*

### [`reflect::component`](reflect/component.md)

*2 structs*

### [`reflect::component::ReflectComponent`](reflect/component/ReflectComponent.md)

*13 functions*

### [`reflect::entity_commands`](reflect/entity_commands.md)

*1 trait*

### [`reflect::event`](reflect/event.md)

*2 structs*

### [`reflect::event::ReflectEvent`](reflect/event/ReflectEvent.md)

*4 functions*

### [`reflect::from_world`](reflect/from_world.md)

*2 structs*

### [`reflect::from_world::ReflectFromWorld`](reflect/from_world/ReflectFromWorld.md)

*1 function*

### [`reflect::map_entities`](reflect/map_entities.md)

*1 struct*

### [`reflect::message`](reflect/message.md)

*2 structs*

### [`reflect::message::ReflectMessage`](reflect/message/ReflectMessage.md)

*2 functions*

### [`reflect::resource`](reflect/resource.md)

*1 struct*

### [`relationship`](relationship.md)

*1 function, 1 struct, 1 type alias, 2 traits, 3 enums*

### [`relationship::related_methods`](relationship/related_methods.md)

*2 structs*

### [`relationship::relationship_query`](relationship/relationship_query.md)

*3 structs*

### [`relationship::relationship_source_collection`](relationship/relationship_source_collection.md)

*2 traits*

### [`resource`](resource.md)

*1 trait, 2 structs*

### [`schedule`](schedule.md)

*2 modules*

### [`schedule::auto_insert_apply_deferred`](schedule/auto_insert_apply_deferred.md)

*2 structs*

### [`schedule::condition`](schedule/condition.md)

*1 module, 1 trait, 12 type aliases*

### [`schedule::condition::common_conditions`](schedule/condition/common_conditions.md)

*17 functions*

### [`schedule::config`](schedule/config.md)

*1 enum, 1 struct, 2 traits*

### [`schedule::error`](schedule/error.md)

*3 enums*

### [`schedule::executor`](schedule/executor.md)

*1 function, 1 trait, 2 structs*

### [`schedule::executor::multi_threaded`](schedule/executor/multi_threaded.md)

*2 structs*

### [`schedule::executor::single_threaded`](schedule/executor/single_threaded.md)

*1 struct*

### [`schedule::graph`](schedule/graph.md)

*1 struct*

### [`schedule::graph::dag`](schedule/graph/dag.md)

*6 structs*

### [`schedule::graph::dag::Dag`](schedule/graph/dag/Dag.md)

*3 functions*

### [`schedule::graph::dag::DagAnalysis`](schedule/graph/dag/DagAnalysis.md)

*1 function*

### [`schedule::graph::graph_map`](schedule/graph/graph_map.md)

*1 struct, 1 trait, 2 enums, 2 type aliases*

### [`schedule::node`](schedule/node.md)

*1 enum, 11 structs*

### [`schedule::node::SystemSets`](schedule/node/SystemSets.md)

*2 functions*

### [`schedule::node::Systems`](schedule/node/Systems.md)

*1 function*

### [`schedule::pass`](schedule/pass.md)

*1 struct, 1 trait*

### [`schedule::schedule`](schedule/schedule.md)

*3 enums, 7 structs*

### [`schedule::schedule::Schedule`](schedule/schedule/Schedule.md)

*7 functions*

### [`schedule::schedule::ScheduleGraph`](schedule/schedule/ScheduleGraph.md)

*1 function*

### [`schedule::schedule::Schedules`](schedule/schedule/Schedules.md)

*1 function*

### [`schedule::set`](schedule/set.md)

*2 structs, 2 type aliases, 3 traits*

### [`schedule::stepping`](schedule/stepping.md)

*2 structs*

### [`spawn`](spawn.md)

*2 traits, 7 structs*

### [`storage`](storage.md)

*1 struct*

### [`storage::non_send`](storage/non_send.md)

*2 structs*

### [`storage::sparse_set`](storage/sparse_set.md)

*1 trait, 3 structs*

### [`storage::table`](storage/table.md)

*4 structs*

### [`storage::table::TableId`](storage/table/TableId.md)

*2 functions*

### [`storage::table::Tables`](storage/table/Tables.md)

*1 function*

### [`storage::table::column`](storage/table/column.md)

*1 struct*

### [`system`](system.md)

*1 trait, 3 functions*

### [`system::access`](system/access.md)

*1 enum*

### [`system::adapter_system`](system/adapter_system.md)

*1 trait, 2 structs*

### [`system::builder`](system/builder.md)

*1 trait, 12 structs*

### [`system::combinator`](system/combinator.md)

*2 traits, 3 structs*

### [`system::combinator::IntoPipeSystem`](system/combinator/IntoPipeSystem.md)

*4 functions*

### [`system::commands`](system/commands.md)

*2 modules, 3 structs*

### [`system::commands::Commands`](system/commands/Commands.md)

*19 functions*

### [`system::commands::EntityCommands`](system/commands/EntityCommands.md)

*22 functions*

### [`system::commands::command`](system/commands/command.md)

*1 trait, 17 functions*

### [`system::commands::entity_command`](system/commands/entity_command.md)

*1 enum, 1 trait, 16 functions*

### [`system::commands::parallel_scope`](system/commands/parallel_scope.md)

*1 struct*

### [`system::function_system`](system/function_system.md)

*2 traits, 3 structs*

### [`system::function_system::SystemState`](system/function_system/SystemState.md)

*6 functions*

### [`system::input`](system/input.md)

*1 type alias, 2 traits, 4 structs*

### [`system::observer_system`](system/observer_system.md)

*2 traits*

### [`system::query`](system/query.md)

*4 structs*

### [`system::query::Query`](system/query/Query.md)

*41 functions*

### [`system::query::QueryLens`](system/query/QueryLens.md)

*1 function*

### [`system::schedule_system`](system/schedule_system.md)

*1 type alias, 2 structs*

### [`system::system`](system/system.md)

*1 enum, 1 struct, 2 type aliases, 3 traits*

### [`system::system_name`](system/system_name.md)

*1 struct*

### [`system::system_param`](system/system_param.md)

*1 module, 1 type alias, 10 structs, 3 traits*

### [`system::system_param::lifetimeless`](system/system_param/lifetimeless.md)

*6 type aliases*

### [`system::system_registry`](system/system_registry.md)

*2 functions, 3 enums, 8 structs*

### [`system::system_registry::SystemHandleTemplate`](system/system_registry/SystemHandleTemplate.md)

*1 function*

### [`template`](template.md)

*1 function, 2 enums, 4 traits, 7 structs*

### [`traversal`](traversal.md)

*1 trait*

### [`world`](world.md)

*1 struct, 1 trait, 3 modules*

### [`world::World`](world/World.md)

*83 functions*

### [`world::command_queue`](world/command_queue.md)

*1 struct*

### [`world::deferred_world`](world/deferred_world.md)

*1 struct*

### [`world::deferred_world::DeferredWorld`](world/deferred_world/DeferredWorld.md)

*7 functions*

### [`world::entity_access::component_fetch`](world/entity_access/component_fetch.md)

*1 trait*

### [`world::entity_access::entity_mut`](world/entity_access/entity_mut.md)

*1 struct*

### [`world::entity_access::entity_mut::EntityMut`](world/entity_access/entity_mut/EntityMut.md)

*15 functions*

### [`world::entity_access::entity_ref`](world/entity_access/entity_ref.md)

*1 struct*

### [`world::entity_access::entity_ref::EntityRef`](world/entity_access/entity_ref/EntityRef.md)

*7 functions*

### [`world::entity_access::entry`](world/entity_access/entry.md)

*1 enum, 2 structs*

### [`world::entity_access::entry::OccupiedComponentEntry`](world/entity_access/entry/OccupiedComponentEntry.md)

*2 functions*

### [`world::entity_access::except`](world/entity_access/except.md)

*2 structs*

### [`world::entity_access::except::EntityMutExcept`](world/entity_access/except/EntityMutExcept.md)

*5 functions*

### [`world::entity_access::except::EntityRefExcept`](world/entity_access/except/EntityRefExcept.md)

*5 functions*

### [`world::entity_access::filtered`](world/entity_access/filtered.md)

*1 enum, 3 structs*

### [`world::entity_access::filtered::FilteredEntityMut`](world/entity_access/filtered/FilteredEntityMut.md)

*8 functions*

### [`world::entity_access::filtered::FilteredEntityRef`](world/entity_access/filtered/FilteredEntityRef.md)

*5 functions*

### [`world::entity_access::world_mut`](world/entity_access/world_mut.md)

*1 struct*

### [`world::entity_access::world_mut::EntityWorldMut`](world/entity_access/world_mut/EntityWorldMut.md)

*46 functions*

### [`world::entity_fetch`](world/entity_fetch.md)

*1 struct, 1 trait*

### [`world::error`](world/error.md)

*3 enums, 3 structs*

### [`world::filtered_resource`](world/filtered_resource.md)

*4 structs*

### [`world::filtered_resource::FilteredResources`](world/filtered_resource/FilteredResources.md)

*1 function*

### [`world::filtered_resource::FilteredResourcesMut`](world/filtered_resource/FilteredResourcesMut.md)

*2 functions*

### [`world::identifier`](world/identifier.md)

*1 struct*

### [`world::reflect`](world/reflect.md)

*1 enum*

### [`world::spawn_batch`](world/spawn_batch.md)

*1 struct*

### [`world::unsafe_world_cell`](world/unsafe_world_cell.md)

*1 enum, 2 structs*

### [`world::unsafe_world_cell::UnsafeEntityCell`](world/unsafe_world_cell/UnsafeEntityCell.md)

*8 functions*

### [`world::unsafe_world_cell::UnsafeWorldCell`](world/unsafe_world_cell/UnsafeWorldCell.md)

*9 functions*

