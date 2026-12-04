**bevy_app > sub_app**

# Module: sub_app

## Contents

**Structs**

- [`SubApp`](#subapp) - A secondary application with its own [`World`]. These can run independently of each other.
- [`SubApps`](#subapps) - The collection of sub-apps that belong to an [`App`].

---

## bevy_app::sub_app::SubApp

*Struct*

A secondary application with its own [`World`]. These can run independently of each other.

These are useful for situations where certain processes (e.g. a render thread) need to be kept
separate from the main application.

# Example

```
# use bevy_app::{App, SubApp, Main};
# use bevy_derive::AppLabel;
# use bevy_ecs::prelude::*;
# use bevy_ecs::schedule::ScheduleLabel;

#[derive(Resource, Default)]
struct Val(pub i32);

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, AppLabel, Default)]
struct ExampleApp;

// Create an app with a certain resource.
let mut app = App::new();
app.insert_resource(Val(10));

// Create a sub-app with the same resource and a single schedule.
let mut sub_app = SubApp::new();
sub_app.update_schedule = Some(Main.intern());
sub_app.insert_resource(Val(100));

// Setup an extract function to copy the resource's value in the main world.
sub_app.set_extract(|main_world, sub_world| {
    sub_world.resource_mut::<Val>().0 = main_world.resource::<Val>().0;
});

// Schedule a system that will verify extraction is working.
sub_app.add_systems(Main, |counter: Res<Val>| {
    // The value will be copied during extraction, so we should see 10 instead of 100.
    assert_eq!(counter.0, 10);
});

// Add the sub-app to the main app.
app.insert_sub_app(ExampleApp, sub_app);

// Update the application once (using the default runner).
app.run();
```

**Fields:**
- `update_schedule: Option<bevy_ecs::InternedScheduleLabel>` - The schedule that will be run by [`update`](Self::update).

**Methods:**

- `fn new() -> Self` - Returns a default, empty [`SubApp`].
- `fn world(self: &Self) -> &World` - Returns a reference to the [`World`].
- `fn world_mut(self: & mut Self) -> & mut World` - Returns a mutable reference to the [`World`].
- `fn run_default_schedule(self: & mut Self)` - Runs the default schedule.
- `fn update(self: & mut Self)` - Runs the default schedule and updates internal component trackers.
- `fn extract(self: & mut Self, world: & mut World)` - Extracts data from `world` into the app's world using the registered extract method.
- `fn set_extract<F>(self: & mut Self, extract: F) -> & mut Self` - Sets the method that will be called by [`extract`](Self::extract).
- `fn take_extract(self: & mut Self) -> Option<alloc::boxed::Box<dyn FnMut>>` - Take the function that will be called by [`extract`](Self::extract) out of the app, if any was set,
- `fn insert_resource<R>(self: & mut Self, resource: R) -> & mut Self` - See [`App::insert_resource`].
- `fn init_resource<R>(self: & mut Self) -> & mut Self` - See [`App::init_resource`].
- `fn add_systems<M, impl ScheduleLabel, impl IntoScheduleConfigs<ScheduleSystem, M>>(self: & mut Self, schedule: impl Trait, systems: impl Trait) -> & mut Self` - See [`App::add_systems`].
- `fn remove_systems_in_set<M, impl ScheduleLabel, impl IntoSystemSet<M>>(self: & mut Self, schedule: impl Trait, set: impl Trait, policy: ScheduleCleanupPolicy) -> Result<usize, ScheduleError>` - See [`App::remove_systems_in_set`]
- `fn register_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> SystemId<I, O>` - See [`App::register_system`].
- `fn register_tracked_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> bevy_ecs::system::SystemHandle<I, O>` - See [`App::register_tracked_system`].
- `fn configure_sets<M, impl ScheduleLabel, impl IntoScheduleConfigs<InternedSystemSet, M>>(self: & mut Self, schedule: impl Trait, sets: impl Trait) -> & mut Self` - See [`App::configure_sets`].
- `fn add_schedule(self: & mut Self, schedule: Schedule) -> & mut Self` - See [`App::add_schedule`].
- `fn init_schedule<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> & mut Self` - See [`App::init_schedule`].
- `fn get_schedule<impl ScheduleLabel>(self: &Self, label: impl Trait) -> Option<&Schedule>` - See [`App::get_schedule`].
- `fn get_schedule_mut<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> Option<& mut Schedule>` - See [`App::get_schedule_mut`].
- `fn edit_schedule<impl ScheduleLabel, impl FnMut(&mut Schedule)>(self: & mut Self, label: impl Trait, f: impl Trait) -> & mut Self` - See [`App::edit_schedule`].
- `fn configure_schedules(self: & mut Self, schedule_build_settings: ScheduleBuildSettings) -> & mut Self` - See [`App::configure_schedules`].
- `fn allow_ambiguous_component<T>(self: & mut Self) -> & mut Self` - See [`App::allow_ambiguous_component`].
- `fn allow_ambiguous_resource<T>(self: & mut Self) -> & mut Self` - See [`App::allow_ambiguous_resource`].
- `fn ignore_ambiguity<M1, M2, S1, S2, impl ScheduleLabel>(self: & mut Self, schedule: impl Trait, a: S1, b: S2) -> & mut Self` - See [`App::ignore_ambiguity`].
- `fn add_observer<M, impl IntoObserver<M>>(self: & mut Self, observer: impl Trait) -> & mut Self` - See [`App::add_observer`].
- `fn add_message<T>(self: & mut Self) -> & mut Self` - See [`App::add_message`].
- `fn add_plugins<M, impl Plugins<M>>(self: & mut Self, plugins: impl Trait) -> & mut Self` - See [`App::add_plugins`].
- `fn is_plugin_added<T>(self: &Self) -> bool` - See [`App::is_plugin_added`].
- `fn get_added_plugins<T>(self: &Self) -> Vec<&T>` - See [`App::get_added_plugins`].
- `fn plugins_state(self: & mut Self) -> PluginsState` - Return the state of plugins.
- `fn finish(self: & mut Self)` - Runs [`Plugin::finish`] for each plugin.
- `fn cleanup(self: & mut Self)` - Runs [`Plugin::cleanup`] for each plugin.
- `fn register_type<T>(self: & mut Self) -> & mut Self` - See [`App::register_type`].
- `fn register_type_data<T, D>(self: & mut Self) -> & mut Self` - See [`App::register_type_data`].
- `fn register_type_conversion<T, U, F>(self: & mut Self, function: F) -> & mut Self` - See [`App::register_type_conversion`].
- `fn register_into_type_conversion<T, U>(self: & mut Self) -> & mut Self` - See [`App::register_into_type_conversion`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> Self` - As part of default initialization, we schedule a [`message_update_system`] in [`First`].



## bevy_app::sub_app::SubApps

*Struct*

The collection of sub-apps that belong to an [`App`].

**Fields:**
- `main: SubApp` - The primary sub-app that contains the "main" world.
- `sub_apps: bevy_platform::collections::HashMap<crate::InternedAppLabel, SubApp>` - Other, labeled sub-apps.

**Methods:**

- `fn update(self: & mut Self)` - Calls [`update`](SubApp::update) for the main sub-app, and then calls
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over the sub-apps (starting with the main one).
- `fn iter_mut(self: & mut Self) -> impl Trait` - Returns a mutable iterator over the sub-apps (starting with the main one).
- `fn update_subapp_by_label<impl AppLabel>(self: & mut Self, label: impl Trait)` - Extract data from the main world into the [`SubApp`] with the given label and perform an update if it exists.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



