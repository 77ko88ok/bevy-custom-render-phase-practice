**bevy_app > app > App**

# Module: app::App

## Contents

**Functions**

- [`add_message`](#add_message) - Initializes [`Message`] handling for `T` by inserting a message queue resource ([`Messages::<T>`]).
- [`add_observer`](#add_observer) - Spawns an [`Observer`] entity, which will watch for and respond to the given event.
- [`add_plugins`](#add_plugins) - Installs a [`Plugin`] collection.
- [`add_schedule`](#add_schedule) - Inserts a new `schedule` under the provided `label`, overwriting any existing
- [`add_systems`](#add_systems) - Adds one or more systems to the given schedule in this app's [`Schedules`].
- [`allow_ambiguous_component`](#allow_ambiguous_component) - When doing [ambiguity checking](ScheduleBuildSettings) this
- [`allow_ambiguous_resource`](#allow_ambiguous_resource) - When doing [ambiguity checking](ScheduleBuildSettings) this
- [`configure_schedules`](#configure_schedules) - Applies the provided [`ScheduleBuildSettings`] to all schedules.
- [`configure_sets`](#configure_sets) - Configures a collection of system sets in the provided schedule, adding any sets that do not exist.
- [`edit_schedule`](#edit_schedule) - Runs function `f` with the [`Schedule`] associated with `label`.
- [`finish`](#finish) - Runs [`Plugin::finish`] for each plugin. This is usually called by the event loop once all
- [`get_added_plugins`](#get_added_plugins) - Returns a vector of references to all plugins of type `T` that have been added.
- [`get_schedule`](#get_schedule) - Returns a reference to the [`Schedule`] with the provided `label` if it exists.
- [`get_schedule_mut`](#get_schedule_mut) - Returns a mutable reference to the [`Schedule`] with the provided `label` if it exists.
- [`get_sub_app`](#get_sub_app) - Returns a reference to the [`SubApp`] with the given label, if it exists.
- [`get_sub_app_mut`](#get_sub_app_mut) - Returns a mutable reference to the [`SubApp`] with the given label, if it exists.
- [`ignore_ambiguity`](#ignore_ambiguity) - Suppress warnings and errors that would result from systems in these sets having ambiguities
- [`init_non_send`](#init_non_send) - Inserts the [`!Send`](Send) data into the app if there is no existing instance of `R`.
- [`init_resource`](#init_resource) - Inserts the [`Resource`], initialized with its default value, into the app,
- [`init_schedule`](#init_schedule) - Initializes an empty `schedule` under the provided `label`, if it does not exist.
- [`insert_resource`](#insert_resource) - Inserts the [`Resource`] into the app, overwriting any existing resource of the same type.
- [`is_plugin_added`](#is_plugin_added) - Returns `true` if the [`Plugin`] has already been added.
- [`register_into_type_conversion`](#register_into_type_conversion) - Given types T and U, where `U: From<T>`, registers that conversion with
- [`register_required_components`](#register_required_components) - Registers the given component `R` as a [required component] for `T`.
- [`register_required_components_with`](#register_required_components_with) - Registers the given component `R` as a [required component] for `T`.
- [`register_system`](#register_system) - Registers a system and returns a [`SystemId`] so it can later be called by [`World::run_system`].
- [`register_tracked_system`](#register_tracked_system) - Registers a system and returns a tracked [`SystemHandle`] so it can later
- [`register_type`](#register_type) - Registers the type `T` in the [`AppTypeRegistry`] resource,
- [`register_type_conversion`](#register_type_conversion) - Registers a fallible conversion from type T to U with the reflection
- [`register_type_data`](#register_type_data) - Associates type data `D` with type `T` in the [`AppTypeRegistry`] resource.
- [`remove_systems_in_set`](#remove_systems_in_set) - Removes all systems in a [`SystemSet`]. This will cause the schedule to be rebuilt when
- [`run`](#run) - Runs the [`App`] by calling its [runner](Self::set_runner).
- [`set_runner`](#set_runner) - Sets the function that will be called when the app is run.
- [`try_register_required_components`](#try_register_required_components) - Tries to register the given component `R` as a [required component] for `T`.
- [`try_register_required_components_with`](#try_register_required_components_with) - Tries to register the given component `R` as a [required component] for `T`.
- [`update`](#update) - Runs the default schedules of all sub-apps (starting with the "main" app) once.

---

## bevy_app::app::App::add_message

*Function*

Initializes [`Message`] handling for `T` by inserting a message queue resource ([`Messages::<T>`]).

See [`Messages`] for information on how to define messages.

# Examples

```
# use bevy_app::prelude::*;
# use bevy_ecs::prelude::*;
#
# #[derive(Message)]
# struct MyMessage;
# let mut app = App::new();
#
app.add_message::<MyMessage>();
```

```rust
fn add_message<M>(self: & mut Self) -> & mut Self
```



## bevy_app::app::App::add_observer

*Function*

Spawns an [`Observer`] entity, which will watch for and respond to the given event.

`observer` can be any system whose first parameter is [`On`].

# Examples

```rust
# use bevy_app::prelude::*;
# use bevy_ecs::prelude::*;
# use bevy_utils::default;
#
# let mut app = App::new();
#
# #[derive(Event)]
# struct Party {
#   friends_allowed: bool,
# };
#
# #[derive(EntityEvent)]
# struct Invite {
#    entity: Entity,
# }
#
# #[derive(Component)]
# struct Friend;
#

app.add_observer(|event: On<Party>, friends: Query<Entity, With<Friend>>, mut commands: Commands| {
    if event.friends_allowed {
        for entity in friends.iter() {
            commands.trigger(Invite { entity } );
        }
    }
});
```

```rust
fn add_observer<M, impl IntoObserver<M>>(self: & mut Self, observer: impl Trait) -> & mut Self
```



## bevy_app::app::App::add_plugins

*Function*

Installs a [`Plugin`] collection.

Bevy prioritizes modularity as a core principle. **All** engine features are implemented
as plugins, even the complex ones like rendering.

[`Plugin`]s can be grouped into a set by using a [`PluginGroup`].

There are built-in [`PluginGroup`]s that provide core engine functionality.
The [`PluginGroup`]s available by default are `DefaultPlugins` and `MinimalPlugins`.

To customize the plugins in the group (reorder, disable a plugin, add a new plugin
before / after another plugin), call [`build()`](super::PluginGroup::build) on the group,
which will convert it to a [`PluginGroupBuilder`](crate::PluginGroupBuilder).

You can also specify a group of [`Plugin`]s by using a tuple over [`Plugin`]s and
[`PluginGroup`]s. See [`Plugins`] for more details.

## Examples
```
# use bevy_app::{prelude::*, PluginGroupBuilder, NoopPluginGroup as MinimalPlugins};
#
# // Dummies created to avoid using `bevy_log`,
# // which pulls in too many dependencies and breaks rust-analyzer
# pub struct LogPlugin;
# impl Plugin for LogPlugin {
#     fn build(&self, app: &mut App) {}
# }
App::new()
    .add_plugins(MinimalPlugins);
App::new()
    .add_plugins((MinimalPlugins, LogPlugin));
```

# Panics

Panics if one of the plugins had already been added to the application.

[`PluginGroup`]:super::PluginGroup

```rust
fn add_plugins<M, impl Plugins<M>>(self: & mut Self, plugins: impl Trait) -> & mut Self
```



## bevy_app::app::App::add_schedule

*Function*

Inserts a new `schedule` under the provided `label`, overwriting any existing
schedule with the same label.

```rust
fn add_schedule(self: & mut Self, schedule: Schedule) -> & mut Self
```



## bevy_app::app::App::add_systems

*Function*

Adds one or more systems to the given schedule in this app's [`Schedules`].

# Examples

```
# use bevy_app::prelude::*;
# use bevy_ecs::prelude::*;
#
# let mut app = App::new();
# fn system_a() {}
# fn system_b() {}
# fn system_c() {}
# fn should_run() -> bool { true }
#
app.add_systems(Update, (system_a, system_b, system_c));
app.add_systems(Update, (system_a, system_b).run_if(should_run));
```

```rust
fn add_systems<M, impl ScheduleLabel, impl IntoScheduleConfigs<ScheduleSystem, M>>(self: & mut Self, schedule: impl Trait, systems: impl Trait) -> & mut Self
```



## bevy_app::app::App::allow_ambiguous_component

*Function*

When doing [ambiguity checking](ScheduleBuildSettings) this
ignores systems that are ambiguous on [`Component`] T.

This settings only applies to the main world. To apply this to other worlds call the
[corresponding method](World::allow_ambiguous_component) on World

## Example

```
# use bevy_app::prelude::*;
# use bevy_ecs::prelude::*;
# use bevy_ecs::schedule::{LogLevel, ScheduleBuildSettings};
# use bevy_utils::default;

#[derive(Component)]
struct A;

// these systems are ambiguous on A
fn system_1(_: Query<&mut A>) {}
fn system_2(_: Query<&A>) {}

let mut app = App::new();
app.configure_schedules(ScheduleBuildSettings {
  ambiguity_detection: LogLevel::Error,
  ..default()
});

app.add_systems(Update, ( system_1, system_2 ));
app.allow_ambiguous_component::<A>();

// running the app does not error.
app.update();
```

```rust
fn allow_ambiguous_component<T>(self: & mut Self) -> & mut Self
```



## bevy_app::app::App::allow_ambiguous_resource

*Function*

When doing [ambiguity checking](ScheduleBuildSettings) this
ignores systems that are ambiguous on [`Resource`] T.

This settings only applies to the main world. To apply this to other worlds call the
[corresponding method](World::allow_ambiguous_resource) on World

## Example

```
# use bevy_app::prelude::*;
# use bevy_ecs::prelude::*;
# use bevy_ecs::schedule::{LogLevel, ScheduleBuildSettings};
# use bevy_utils::default;

#[derive(Resource)]
struct R;

// these systems are ambiguous on R
fn system_1(_: ResMut<R>) {}
fn system_2(_: Res<R>) {}

let mut app = App::new();
app.configure_schedules(ScheduleBuildSettings {
  ambiguity_detection: LogLevel::Error,
  ..default()
});
app.insert_resource(R);

app.add_systems(Update, ( system_1, system_2 ));
app.allow_ambiguous_resource::<R>();

// running the app does not error.
app.update();
```

```rust
fn allow_ambiguous_resource<T>(self: & mut Self) -> & mut Self
```



## bevy_app::app::App::configure_schedules

*Function*

Applies the provided [`ScheduleBuildSettings`] to all schedules.

This mutates all currently present schedules, but does not apply to any custom schedules
that might be added in the future.

```rust
fn configure_schedules(self: & mut Self, schedule_build_settings: ScheduleBuildSettings) -> & mut Self
```



## bevy_app::app::App::configure_sets

*Function*

Configures a collection of system sets in the provided schedule, adding any sets that do not exist.

```rust
fn configure_sets<M, impl ScheduleLabel, impl IntoScheduleConfigs<InternedSystemSet, M>>(self: & mut Self, schedule: impl Trait, sets: impl Trait) -> & mut Self
```



## bevy_app::app::App::edit_schedule

*Function*

Runs function `f` with the [`Schedule`] associated with `label`.

**Note:** This will create the schedule if it does not already exist.

```rust
fn edit_schedule<impl ScheduleLabel, impl FnMut(&mut Schedule)>(self: & mut Self, label: impl Trait, f: impl Trait) -> & mut Self
```



## bevy_app::app::App::finish

*Function*

Runs [`Plugin::finish`] for each plugin. This is usually called by the event loop once all
plugins are ready, but can be useful for situations where you want to use [`App::update`].

```rust
fn finish(self: & mut Self)
```



## bevy_app::app::App::get_added_plugins

*Function*

Returns a vector of references to all plugins of type `T` that have been added.

This can be used to read the settings of any existing plugins.
This vector will be empty if no plugins of that type have been added.
If multiple copies of the same plugin are added to the [`App`], they will be listed in insertion order in this vector.

```
# use bevy_app::prelude::*;
# #[derive(Default)]
# struct ImagePlugin {
#    default_sampler: bool,
# }
# impl Plugin for ImagePlugin {
#    fn build(&self, app: &mut App) {}
# }
# let mut app = App::new();
# app.add_plugins(ImagePlugin::default());
let default_sampler = app.get_added_plugins::<ImagePlugin>()[0].default_sampler;
```

```rust
fn get_added_plugins<T>(self: &Self) -> Vec<&T>
```



## bevy_app::app::App::get_schedule

*Function*

Returns a reference to the [`Schedule`] with the provided `label` if it exists.

```rust
fn get_schedule<impl ScheduleLabel>(self: &Self, label: impl Trait) -> Option<&Schedule>
```



## bevy_app::app::App::get_schedule_mut

*Function*

Returns a mutable reference to the [`Schedule`] with the provided `label` if it exists.

```rust
fn get_schedule_mut<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> Option<& mut Schedule>
```



## bevy_app::app::App::get_sub_app

*Function*

Returns a reference to the [`SubApp`] with the given label, if it exists.

```rust
fn get_sub_app<impl AppLabel>(self: &Self, label: impl Trait) -> Option<&SubApp>
```



## bevy_app::app::App::get_sub_app_mut

*Function*

Returns a mutable reference to the [`SubApp`] with the given label, if it exists.

```rust
fn get_sub_app_mut<impl AppLabel>(self: & mut Self, label: impl Trait) -> Option<& mut SubApp>
```



## bevy_app::app::App::ignore_ambiguity

*Function*

Suppress warnings and errors that would result from systems in these sets having ambiguities
(conflicting access but indeterminate order) with systems in `set`.

When possible, do this directly in the `.add_systems(Update, a.ambiguous_with(b))` call.
However, sometimes two independent plugins `A` and `B` are reported as ambiguous, which you
can only suppress as the consumer of both.

```rust
fn ignore_ambiguity<M1, M2, S1, S2, impl ScheduleLabel>(self: & mut Self, schedule: impl Trait, a: S1, b: S2) -> & mut Self
```



## bevy_app::app::App::init_non_send

*Function*

Inserts the [`!Send`](Send) data into the app if there is no existing instance of `R`.

`R` must implement [`FromWorld`].
If `R` implements [`Default`], [`FromWorld`] will be automatically implemented and
initialize the [`Resource`] with [`Default::default`].

```rust
fn init_non_send<R>(self: & mut Self) -> & mut Self
```



## bevy_app::app::App::init_resource

*Function*

Inserts the [`Resource`], initialized with its default value, into the app,
if there is no existing instance of `R`.

`R` must implement [`FromWorld`].
If `R` implements [`Default`], [`FromWorld`] will be automatically implemented and
initialize the [`Resource`] with [`Default::default`].

# Examples

```
# use bevy_app::prelude::*;
# use bevy_ecs::prelude::*;
#
#[derive(Resource)]
struct MyCounter {
    counter: usize,
}

impl Default for MyCounter {
    fn default() -> MyCounter {
        MyCounter {
            counter: 100
        }
    }
}

App::new()
    .init_resource::<MyCounter>();
```

```rust
fn init_resource<R>(self: & mut Self) -> & mut Self
```



## bevy_app::app::App::init_schedule

*Function*

Initializes an empty `schedule` under the provided `label`, if it does not exist.

See [`add_schedule`](Self::add_schedule) to insert an existing schedule.

```rust
fn init_schedule<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> & mut Self
```



## bevy_app::app::App::insert_resource

*Function*

Inserts the [`Resource`] into the app, overwriting any existing resource of the same type.

There is also an [`init_resource`](Self::init_resource) for resources that have
[`Default`] or [`FromWorld`] implementations.

# Examples

```
# use bevy_app::prelude::*;
# use bevy_ecs::prelude::*;
#
#[derive(Resource)]
struct MyCounter {
    counter: usize,
}

App::new()
   .insert_resource(MyCounter { counter: 0 });
```

```rust
fn insert_resource<R>(self: & mut Self, resource: R) -> & mut Self
```



## bevy_app::app::App::is_plugin_added

*Function*

Returns `true` if the [`Plugin`] has already been added.

```rust
fn is_plugin_added<T>(self: &Self) -> bool
```



## bevy_app::app::App::register_into_type_conversion

*Function*

Given types T and U, where `U: From<T>`, registers that conversion with
the reflection system.

# Example
```
use bevy_app::App;

App::new()
    .register_type::<u8>()
    .register_type::<u32>()
    .register_into_type_conversion::<u8, u32>();
```

See [`bevy_reflect::TypeRegistry::register_into_type_conversion`].

```rust
fn register_into_type_conversion<T, U>(self: & mut Self) -> & mut Self
```



## bevy_app::app::App::register_required_components

*Function*

Registers the given component `R` as a [required component] for `T`.

When `T` is added to an entity, `R` and its own required components will also be added
if `R` was not already provided. The [`Default`] `constructor` will be used for the creation of `R`.
If a custom constructor is desired, use [`App::register_required_components_with`] instead.

For the non-panicking version, see [`App::try_register_required_components`].

Note that requirements must currently be registered before `T` is inserted into the world
for the first time. Commonly, this is done in plugins. This limitation may be fixed in the future.

[required component]: Component#required-components

# Panics

Panics if `R` is already a directly required component for `T`, or if `T` has ever been added
on an entity before the registration.

Indirect requirements through other components are allowed. In those cases, any existing requirements
will only be overwritten if the new requirement is more specific.

# Example

```
# use bevy_app::{App, NoopPluginGroup as MinimalPlugins, Startup};
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct C(u32);

# let mut app = App::new();
# app.add_plugins(MinimalPlugins).add_systems(Startup, setup);
// Register B as required by A and C as required by B.
app.register_required_components::<A, B>();
app.register_required_components::<B, C>();

fn setup(mut commands: Commands) {
    // This will implicitly also insert B and C with their Default constructors.
    commands.spawn(A);
}

fn validate(query: Option<Single<(&A, &B, &C)>>) {
    let (a, b, c) = query.unwrap().into_inner();
    assert_eq!(b, &B(0));
    assert_eq!(c, &C(0));
}
# app.update();
```

```rust
fn register_required_components<T, R>(self: & mut Self) -> & mut Self
```



## bevy_app::app::App::register_required_components_with

*Function*

Registers the given component `R` as a [required component] for `T`.

When `T` is added to an entity, `R` and its own required components will also be added
if `R` was not already provided. The given `constructor` will be used for the creation of `R`.
If a [`Default`] constructor is desired, use [`App::register_required_components`] instead.

For the non-panicking version, see [`App::try_register_required_components_with`].

Note that requirements must currently be registered before `T` is inserted into the world
for the first time. Commonly, this is done in plugins. This limitation may be fixed in the future.

[required component]: Component#required-components

# Panics

Panics if `R` is already a directly required component for `T`, or if `T` has ever been added
on an entity before the registration.

Indirect requirements through other components are allowed. In those cases, any existing requirements
will only be overwritten if the new requirement is more specific.

# Example

```
# use bevy_app::{App, NoopPluginGroup as MinimalPlugins, Startup};
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct C(u32);

# let mut app = App::new();
# app.add_plugins(MinimalPlugins).add_systems(Startup, setup);
// Register B and C as required by A and C as required by B.
// A requiring C directly will overwrite the indirect requirement through B.
app.register_required_components::<A, B>();
app.register_required_components_with::<B, C>(|| C(1));
app.register_required_components_with::<A, C>(|| C(2));

fn setup(mut commands: Commands) {
    // This will implicitly also insert B with its Default constructor and C
    // with the custom constructor defined by A.
    commands.spawn(A);
}

fn validate(query: Option<Single<(&A, &B, &C)>>) {
    let (a, b, c) = query.unwrap().into_inner();
    assert_eq!(b, &B(0));
    assert_eq!(c, &C(2));
}
# app.update();
```

```rust
fn register_required_components_with<T, R, impl Fn() -> R + 'static>(self: & mut Self, constructor: impl Trait) -> & mut Self
```



## bevy_app::app::App::register_system

*Function*

Registers a system and returns a [`SystemId`] so it can later be called by [`World::run_system`].

It's possible to register the same systems more than once, they'll be stored separately.

This is different from adding systems to a [`Schedule`] with [`App::add_systems`],
because the [`SystemId`] that is returned can be used anywhere in the [`World`] to run the associated system.
This allows for running systems in a push-based fashion.
Using a [`Schedule`] is still preferred for most cases
due to its better performance and ability to run non-conflicting systems simultaneously.

```rust
fn register_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> SystemId<I, O>
```



## bevy_app::app::App::register_tracked_system

*Function*

Registers a system and returns a tracked [`SystemHandle`] so it can later
be called by [`World::run_system`]. The system entity will be automatically
queued for despawn when the last clone of the returned handle is dropped.

See [`World::register_tracked_system`] for more details.

[`SystemHandle`]: bevy_ecs::system::SystemHandle

```rust
fn register_tracked_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> bevy_ecs::system::SystemHandle<I, O>
```



## bevy_app::app::App::register_type

*Function*

Registers the type `T` in the [`AppTypeRegistry`] resource,
adding reflect data as specified in the [`Reflect`] derive:
```ignore (No serde "derive" feature)
#[derive(Component, Serialize, Deserialize, Reflect)]
#[reflect(Component, Serialize, Deserialize)] // will register ReflectComponent, ReflectSerialize, ReflectDeserialize
```

See [`bevy_reflect::TypeRegistry::register`] for more information.

```rust
fn register_type<T>(self: & mut Self) -> & mut Self
```



## bevy_app::app::App::register_type_conversion

*Function*

Registers a fallible conversion from type T to U with the reflection
system.

The supplied closure is expected to produce a value of type U, given an
instance of type T. If the conversion fails, the closure should return
the input value, wrapped in an `Err` variant.

# Example
```
use bevy_app::App;

App::new()
    .register_type::<i32>()
    .register_type::<String>()
    .register_type_conversion::<i32, String, _>(|n| Ok(n.to_string()));
```

See [`bevy_reflect::TypeRegistry::register_type_conversion`].

```rust
fn register_type_conversion<T, U, F>(self: & mut Self, function: F) -> & mut Self
```



## bevy_app::app::App::register_type_data

*Function*

Associates type data `D` with type `T` in the [`AppTypeRegistry`] resource.

Most of the time [`register_type`](Self::register_type) can be used instead to register a
type you derived [`Reflect`] for. However, in cases where you want to
add a piece of type data that was not included in the list of `#[reflect(...)]` type data in
the derive, or where the type is generic and cannot register e.g. `ReflectSerialize`
unconditionally without knowing the specific type parameters, this method can be used to
insert additional type data.

# Example
```
use bevy_app::App;
use bevy_reflect::{ReflectSerialize, ReflectDeserialize};

App::new()
    .register_type::<Option<String>>()
    .register_type_data::<Option<String>, ReflectSerialize>()
    .register_type_data::<Option<String>, ReflectDeserialize>();
```

See [`bevy_reflect::TypeRegistry::register_type_data`].

```rust
fn register_type_data<T, D>(self: & mut Self) -> & mut Self
```



## bevy_app::app::App::remove_systems_in_set

*Function*

Removes all systems in a [`SystemSet`]. This will cause the schedule to be rebuilt when
the schedule is run again and can be slow. A [`ScheduleError`] is returned if the schedule needs to be
[`Schedule::initialize`]'d or the `set` is not found.

Note that this can remove all systems of a type if you pass
the system to this function as systems implicitly create a set based
on the system type.

## Example
```
# use bevy_app::prelude::*;
# use bevy_ecs::schedule::ScheduleCleanupPolicy;
#
# let mut app = App::new();
# fn system_a() {}
# fn system_b() {}
#
// add the system
app.add_systems(Update, system_a);

// remove the system
app.remove_systems_in_set(Update, system_a, ScheduleCleanupPolicy::RemoveSystemsOnly);
```

```rust
fn remove_systems_in_set<M, impl ScheduleLabel, impl IntoSystemSet<M>>(self: & mut Self, schedule: impl Trait, set: impl Trait, policy: ScheduleCleanupPolicy) -> Result<usize, ScheduleError>
```



## bevy_app::app::App::run

*Function*

Runs the [`App`] by calling its [runner](Self::set_runner).

This will (re)build the [`App`] first. For general usage, see the example on the item
level documentation.

# Caveats

Calls to [`App::run()`] will never return on iOS and Web.

Headless apps can generally expect this method to return control to the caller when
it completes, but that is not the case for windowed apps. Windowed apps are typically
driven by an event loop and some platforms expect the program to terminate when the
event loop ends.

By default, *Bevy* uses the `winit` crate for window creation.

# Panics

Panics if not all plugins have been built.

```rust
fn run(self: & mut Self) -> AppExit
```



## bevy_app::app::App::set_runner

*Function*

Sets the function that will be called when the app is run.

The runner function `f` is called only once by [`App::run`]. If the
presence of a main loop in the app is desired, it is the responsibility of the runner
function to provide it.

The runner function is usually not set manually, but by Bevy integrated plugins
(e.g. `WinitPlugin`).

# Examples

```
# use bevy_app::prelude::*;
#
fn my_runner(mut app: App) -> AppExit {
    loop {
        println!("In main loop");
        app.update();
        if let Some(exit) = app.should_exit() {
            return exit;
        }
    }
}

App::new()
    .set_runner(my_runner);
```

```rust
fn set_runner<impl FnOnce(App) -> AppExit + 'static>(self: & mut Self, f: impl Trait) -> & mut Self
```



## bevy_app::app::App::try_register_required_components

*Function*

Tries to register the given component `R` as a [required component] for `T`.

When `T` is added to an entity, `R` and its own required components will also be added
if `R` was not already provided. The [`Default`] `constructor` will be used for the creation of `R`.
If a custom constructor is desired, use [`App::register_required_components_with`] instead.

For the panicking version, see [`App::register_required_components`].

Note that requirements must currently be registered before `T` is inserted into the world
for the first time. Commonly, this is done in plugins. This limitation may be fixed in the future.

[required component]: Component#required-components

# Errors

Returns a [`RequiredComponentsError`] if `R` is already a directly required component for `T`, or if `T` has ever been added
on an entity before the registration.

Indirect requirements through other components are allowed. In those cases, any existing requirements
will only be overwritten if the new requirement is more specific.

# Example

```
# use bevy_app::{App, NoopPluginGroup as MinimalPlugins, Startup};
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct C(u32);

# let mut app = App::new();
# app.add_plugins(MinimalPlugins).add_systems(Startup, setup);
// Register B as required by A and C as required by B.
app.register_required_components::<A, B>();
app.register_required_components::<B, C>();

// Duplicate registration! This will fail.
assert!(app.try_register_required_components::<A, B>().is_err());

fn setup(mut commands: Commands) {
    // This will implicitly also insert B and C with their Default constructors.
    commands.spawn(A);
}

fn validate(query: Option<Single<(&A, &B, &C)>>) {
    let (a, b, c) = query.unwrap().into_inner();
    assert_eq!(b, &B(0));
    assert_eq!(c, &C(0));
}
# app.update();
```

```rust
fn try_register_required_components<T, R>(self: & mut Self) -> Result<(), RequiredComponentsError>
```



## bevy_app::app::App::try_register_required_components_with

*Function*

Tries to register the given component `R` as a [required component] for `T`.

When `T` is added to an entity, `R` and its own required components will also be added
if `R` was not already provided. The given `constructor` will be used for the creation of `R`.
If a [`Default`] constructor is desired, use [`App::register_required_components`] instead.

For the panicking version, see [`App::register_required_components_with`].

Note that requirements must currently be registered before `T` is inserted into the world
for the first time. Commonly, this is done in plugins. This limitation may be fixed in the future.

[required component]: Component#required-components

# Errors

Returns a [`RequiredComponentsError`] if `R` is already a directly required component for `T`, or if `T` has ever been added
on an entity before the registration.

Indirect requirements through other components are allowed. In those cases, any existing requirements
will only be overwritten if the new requirement is more specific.

# Example

```
# use bevy_app::{App, NoopPluginGroup as MinimalPlugins, Startup};
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct C(u32);

# let mut app = App::new();
# app.add_plugins(MinimalPlugins).add_systems(Startup, setup);
// Register B and C as required by A and C as required by B.
// A requiring C directly will overwrite the indirect requirement through B.
app.register_required_components::<A, B>();
app.register_required_components_with::<B, C>(|| C(1));
app.register_required_components_with::<A, C>(|| C(2));

// Duplicate registration! Even if the constructors were different, this would fail.
assert!(app.try_register_required_components_with::<B, C>(|| C(1)).is_err());

fn setup(mut commands: Commands) {
    // This will implicitly also insert B with its Default constructor and C
    // with the custom constructor defined by A.
    commands.spawn(A);
}

fn validate(query: Option<Single<(&A, &B, &C)>>) {
    let (a, b, c) = query.unwrap().into_inner();
    assert_eq!(b, &B(0));
    assert_eq!(c, &C(2));
}
# app.update();
```

```rust
fn try_register_required_components_with<T, R, impl Fn() -> R + 'static>(self: & mut Self, constructor: impl Trait) -> Result<(), RequiredComponentsError>
```



## bevy_app::app::App::update

*Function*

Runs the default schedules of all sub-apps (starting with the "main" app) once.

```rust
fn update(self: & mut Self)
```



