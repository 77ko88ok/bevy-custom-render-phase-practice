**bevy_app > app**

# Module: app

## Contents

**Structs**

- [`App`](#app) - [`App`] is the primary API for writing user applications. It automates the setup of a
- [`OnAppExitSystems`](#onappexitsystems) - A [`SystemSet`] for systems that should run before app exit (but

**Enums**

- [`AppExit`](#appexit) - A [`Message`] that indicates the [`App`] should exit. If one or more of these are present at the end of an update,

**Traits**

- [`AppLabel`](#applabel) - A strongly-typed class of labels used to uniquely identify an [`App`].

**Type Aliases**

- [`InternedAppLabel`](#internedapplabel) - A shorthand for `Interned<dyn AppLabel>`.

---

## bevy_app::app::App

*Struct*

[`App`] is the primary API for writing user applications. It automates the setup of a
[standard lifecycle](Main) and provides interface glue for [plugins](`Plugin`).

A single [`App`] can contain multiple [`SubApp`] instances, but [`App`] methods only affect
the "main" one. To access a particular [`SubApp`], use [`get_sub_app`](App::get_sub_app)
or [`get_sub_app_mut`](App::get_sub_app_mut).


# Examples

Here is a simple "Hello World" Bevy app:

```
# use bevy_app::prelude::*;
# use bevy_ecs::prelude::*;
#
fn main() {
   App::new()
       .add_systems(Update, hello_world_system)
       .run();
}

fn hello_world_system() {
   println!("hello world");
}
```

**Methods:**

- `fn new() -> App` - Creates a new [`App`] with some default structure to enable core engine features.
- `fn empty() -> App` - Creates a new empty [`App`] with minimal default configuration.
- `fn update(self: & mut Self)` - Runs the default schedules of all sub-apps (starting with the "main" app) once.
- `fn run(self: & mut Self) -> AppExit` - Runs the [`App`] by calling its [runner](Self::set_runner).
- `fn set_runner<impl FnOnce(App) -> AppExit + 'static>(self: & mut Self, f: impl Trait) -> & mut Self` - Sets the function that will be called when the app is run.
- `fn plugins_state(self: & mut Self) -> PluginsState` - Returns the state of all plugins. This is usually called by the event loop, but can be
- `fn finish(self: & mut Self)` - Runs [`Plugin::finish`] for each plugin. This is usually called by the event loop once all
- `fn cleanup(self: & mut Self)` - Runs [`Plugin::cleanup`] for each plugin. This is usually called by the event loop after
- `fn add_systems<M, impl ScheduleLabel, impl IntoScheduleConfigs<ScheduleSystem, M>>(self: & mut Self, schedule: impl Trait, systems: impl Trait) -> & mut Self` - Adds one or more systems to the given schedule in this app's [`Schedules`].
- `fn remove_systems_in_set<M, impl ScheduleLabel, impl IntoSystemSet<M>>(self: & mut Self, schedule: impl Trait, set: impl Trait, policy: ScheduleCleanupPolicy) -> Result<usize, ScheduleError>` - Removes all systems in a [`SystemSet`]. This will cause the schedule to be rebuilt when
- `fn register_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> SystemId<I, O>` - Registers a system and returns a [`SystemId`] so it can later be called by [`World::run_system`].
- `fn register_tracked_system<I, O, M, impl IntoSystem<I, O, M> + 'static>(self: & mut Self, system: impl Trait) -> bevy_ecs::system::SystemHandle<I, O>` - Registers a system and returns a tracked [`SystemHandle`] so it can later
- `fn configure_sets<M, impl ScheduleLabel, impl IntoScheduleConfigs<InternedSystemSet, M>>(self: & mut Self, schedule: impl Trait, sets: impl Trait) -> & mut Self` - Configures a collection of system sets in the provided schedule, adding any sets that do not exist.
- `fn add_message<M>(self: & mut Self) -> & mut Self` - Initializes [`Message`] handling for `T` by inserting a message queue resource ([`Messages::<T>`]).
- `fn insert_resource<R>(self: & mut Self, resource: R) -> & mut Self` - Inserts the [`Resource`] into the app, overwriting any existing resource of the same type.
- `fn init_resource<R>(self: & mut Self) -> & mut Self` - Inserts the [`Resource`], initialized with its default value, into the app,
- `fn insert_non_send<R>(self: & mut Self, resource: R) -> & mut Self` - Inserts the [`!Send`](Send) data into the app, overwriting any existing data
- `fn init_non_send<R>(self: & mut Self) -> & mut Self` - Inserts the [`!Send`](Send) data into the app if there is no existing instance of `R`.
- `fn is_plugin_added<T>(self: &Self) -> bool` - Returns `true` if the [`Plugin`] has already been added.
- `fn get_added_plugins<T>(self: &Self) -> Vec<&T>` - Returns a vector of references to all plugins of type `T` that have been added.
- `fn add_plugins<M, impl Plugins<M>>(self: & mut Self, plugins: impl Trait) -> & mut Self` - Installs a [`Plugin`] collection.
- `fn register_type<T>(self: & mut Self) -> & mut Self` - Registers the type `T` in the [`AppTypeRegistry`] resource,
- `fn register_type_data<T, D>(self: & mut Self) -> & mut Self` - Associates type data `D` with type `T` in the [`AppTypeRegistry`] resource.
- `fn register_type_conversion<T, U, F>(self: & mut Self, function: F) -> & mut Self` - Registers a fallible conversion from type T to U with the reflection
- `fn register_into_type_conversion<T, U>(self: & mut Self) -> & mut Self` - Given types T and U, where `U: From<T>`, registers that conversion with
- `fn register_required_components<T, R>(self: & mut Self) -> & mut Self` - Registers the given component `R` as a [required component] for `T`.
- `fn register_required_components_with<T, R, impl Fn() -> R + 'static>(self: & mut Self, constructor: impl Trait) -> & mut Self` - Registers the given component `R` as a [required component] for `T`.
- `fn try_register_required_components<T, R>(self: & mut Self) -> Result<(), RequiredComponentsError>` - Tries to register the given component `R` as a [required component] for `T`.
- `fn try_register_required_components_with<T, R, impl Fn() -> R + 'static>(self: & mut Self, constructor: impl Trait) -> Result<(), RequiredComponentsError>` - Tries to register the given component `R` as a [required component] for `T`.
- `fn register_disabling_component<C>(self: & mut Self)` - Registers a component type as "disabling",
- `fn world(self: &Self) -> &World` - Returns a reference to the main [`SubApp`]'s [`World`]. This is the same as calling
- `fn world_mut(self: & mut Self) -> & mut World` - Returns a mutable reference to the main [`SubApp`]'s [`World`]. This is the same as calling
- `fn main(self: &Self) -> &SubApp` - Returns a reference to the main [`SubApp`].
- `fn main_mut(self: & mut Self) -> & mut SubApp` - Returns a mutable reference to the main [`SubApp`].
- `fn sub_apps(self: &Self) -> &SubApps` - Returns a reference to the [`SubApps`] collection.
- `fn sub_apps_mut(self: & mut Self) -> & mut SubApps` - Returns a mutable reference to the [`SubApps`] collection.
- `fn sub_app<impl AppLabel>(self: &Self, label: impl Trait) -> &SubApp` - Returns a reference to the [`SubApp`] with the given label.
- `fn sub_app_mut<impl AppLabel>(self: & mut Self, label: impl Trait) -> & mut SubApp` - Returns a reference to the [`SubApp`] with the given label.
- `fn get_sub_app<impl AppLabel>(self: &Self, label: impl Trait) -> Option<&SubApp>` - Returns a reference to the [`SubApp`] with the given label, if it exists.
- `fn get_sub_app_mut<impl AppLabel>(self: & mut Self, label: impl Trait) -> Option<& mut SubApp>` - Returns a mutable reference to the [`SubApp`] with the given label, if it exists.
- `fn insert_sub_app<impl AppLabel>(self: & mut Self, label: impl Trait, sub_app: SubApp)` - Inserts a [`SubApp`] with the given label.
- `fn remove_sub_app<impl AppLabel>(self: & mut Self, label: impl Trait) -> Option<SubApp>` - Removes the [`SubApp`] with the given label, if it exists.
- `fn update_sub_app_by_label<impl AppLabel>(self: & mut Self, label: impl Trait)` - Extract data from the main world into the [`SubApp`] with the given label and perform an update if it exists.
- `fn add_schedule(self: & mut Self, schedule: Schedule) -> & mut Self` - Inserts a new `schedule` under the provided `label`, overwriting any existing
- `fn init_schedule<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> & mut Self` - Initializes an empty `schedule` under the provided `label`, if it does not exist.
- `fn get_schedule<impl ScheduleLabel>(self: &Self, label: impl Trait) -> Option<&Schedule>` - Returns a reference to the [`Schedule`] with the provided `label` if it exists.
- `fn get_schedule_mut<impl ScheduleLabel>(self: & mut Self, label: impl Trait) -> Option<& mut Schedule>` - Returns a mutable reference to the [`Schedule`] with the provided `label` if it exists.
- `fn edit_schedule<impl ScheduleLabel, impl FnMut(&mut Schedule)>(self: & mut Self, label: impl Trait, f: impl Trait) -> & mut Self` - Runs function `f` with the [`Schedule`] associated with `label`.
- `fn configure_schedules(self: & mut Self, schedule_build_settings: ScheduleBuildSettings) -> & mut Self` - Applies the provided [`ScheduleBuildSettings`] to all schedules.
- `fn allow_ambiguous_component<T>(self: & mut Self) -> & mut Self` - When doing [ambiguity checking](ScheduleBuildSettings) this
- `fn allow_ambiguous_resource<T>(self: & mut Self) -> & mut Self` - When doing [ambiguity checking](ScheduleBuildSettings) this
- `fn ignore_ambiguity<M1, M2, S1, S2, impl ScheduleLabel>(self: & mut Self, schedule: impl Trait, a: S1, b: S2) -> & mut Self` - Suppress warnings and errors that would result from systems in these sets having ambiguities
- `fn should_exit(self: &Self) -> Option<AppExit>` - Attempts to determine if an [`AppExit`] was raised since the last update.
- `fn add_observer<M, impl IntoObserver<M>>(self: & mut Self, observer: impl Trait) -> & mut Self` - Spawns an [`Observer`] entity, which will watch for and respond to the given event.
- `fn get_error_handler(self: &Self) -> Option<ErrorHandler>` - Gets the error handler to set for new supapps.
- `fn set_error_handler(self: & mut Self, handler: ErrorHandler) -> & mut Self` - Set the [fallback error handler] for the all subapps (including the main one and future ones)

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_app::app::AppExit

*Enum*

A [`Message`] that indicates the [`App`] should exit. If one or more of these are present at the end of an update,
the [runner](App::set_runner) will end and ([maybe](App::run)) return control to the caller.

This message can be used to detect when an exit is requested. Make sure that systems listening
for this message run before the current update ends.

# Portability
This type is roughly meant to map to a standard definition of a process exit code (0 means success, not 0 means error). Due to portability concerns
(see [`ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html) and [`process::exit`](https://doc.rust-lang.org/std/process/fn.exit.html#))
we only allow error codes between 1 and [255](u8::MAX).

**Variants:**
- `Success` - [`App`] exited without any problems.
- `Error(core::num::NonZero<u8>)` - The [`App`] experienced an unhandleable error.

**Methods:**

- `fn error() -> Self` - Creates a [`AppExit::Error`] with an error code of 1.
- `fn is_success(self: &Self) -> bool` - Returns `true` if `self` is a [`AppExit::Success`].
- `fn is_error(self: &Self) -> bool` - Returns `true` if `self` is a [`AppExit::Error`].
- `fn from_code(code: u8) -> Self` - Creates a [`AppExit`] from a code.

**Traits:** Eq, Message

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **From**
  - `fn from(value: u8) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Termination**
  - `fn report(self: Self) -> ExitCode`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_app::app::AppLabel

*Trait*

A strongly-typed class of labels used to uniquely identify an [`App`].
An [`AppLabel`] should not be an enum.

**Methods:**

- `dyn_clone`:  Clones this `
- `intern`: Returns an [`Interned`] value corresponding to `self`.



## bevy_app::app::InternedAppLabel

*Type Alias*: `bevy_ecs::intern::Interned<dyn AppLabel>`

A shorthand for `Interned<dyn AppLabel>`.



## bevy_app::app::OnAppExitSystems

*Struct*

A [`SystemSet`] for systems that should run before app exit (but
after an [`AppExit`] message has been sent).

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



