**bevy_ecs > system > builder**

# Module: system::builder

## Contents

**Structs**

- [`BuilderSystem`](#buildersystem) - A [`System`] created from a [`SystemParamBuilder`] whose state is not
- [`DynParamBuilder`](#dynparambuilder) - A [`SystemParamBuilder`] for a [`DynSystemParam`].
- [`FilteredResourcesMutParamBuilder`](#filteredresourcesmutparambuilder) - A [`SystemParamBuilder`] for a [`FilteredResourcesMut`].
- [`FilteredResourcesParamBuilder`](#filteredresourcesparambuilder) - A [`SystemParamBuilder`] for a [`FilteredResources`].
- [`IfBuilder`](#ifbuilder) - A [`SystemParamBuilder`] for a [`If`].
- [`IntoBuilderSystem`](#intobuildersystem) - An [`IntoSystem`] creating an instance of [`BuilderSystem`]
- [`LocalBuilder`](#localbuilder) - A [`SystemParamBuilder`] for a [`Local`].
- [`OptionBuilder`](#optionbuilder) - A [`SystemParamBuilder`] for an [`Option`].
- [`ParamBuilder`](#parambuilder) - A [`SystemParamBuilder`] for any [`SystemParam`] that uses its default initialization.
- [`ParamSetBuilder`](#paramsetbuilder) - A [`SystemParamBuilder`] for a [`ParamSet`].
- [`QueryParamBuilder`](#queryparambuilder) - A [`SystemParamBuilder`] for a [`Query`].
- [`ResultBuilder`](#resultbuilder) - A [`SystemParamBuilder`] for a [`Result`] of [`SystemParamValidationError`].

**Traits**

- [`SystemParamBuilder`](#systemparambuilder) - A builder that can create a [`SystemParam`].

---

## bevy_ecs::system::builder::BuilderSystem

*Struct*

A [`System`] created from a [`SystemParamBuilder`] whose state is not
initialized until the first run.

**Generic Parameters:**
- Marker
- In
- Out
- Func
- Builder

**Methods:**

- `fn new(builder: Builder, func: Func) -> Self` - Returns a new `BuilderSystem` given a system param builder and a system function

**Traits:** ReadOnlySystem

**Trait Implementations:**

- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn flags(self: &Self) -> SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, input: super::SystemIn<Self>, world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, world: & mut World)`
  - `fn queue_deferred(self: & mut Self, world: DeferredWorld)`
  - `fn initialize(self: & mut Self, world: & mut World) -> SystemAccess`
  - `fn check_change_tick(self: & mut Self, check: CheckChangeTicks)`
  - `fn get_last_run(self: &Self) -> Tick`
  - `fn set_last_run(self: & mut Self, last_run: Tick)`



## bevy_ecs::system::builder::DynParamBuilder

*Struct*

A [`SystemParamBuilder`] for a [`DynSystemParam`].
See the [`DynSystemParam`] docs for examples.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn new<T, impl SystemParamBuilder<T> + 'a>(builder: impl Trait) -> Self` - Creates a new [`DynParamBuilder`] by wrapping a [`SystemParamBuilder`] of any type.

**Trait Implementations:**

- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <DynSystemParam<'w, 's> as SystemParam>::State`



## bevy_ecs::system::builder::FilteredResourcesMutParamBuilder

*Struct*

A [`SystemParamBuilder`] for a [`FilteredResourcesMut`].
See the [`FilteredResourcesMut`] docs for examples.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new(f: T) -> Self` - Creates a [`SystemParamBuilder`] for a [`FilteredResourcesMut`] that accepts a callback to configure the [`FilteredResourcesMutBuilder`].
- `fn new_box<impl FnOnce(&mut FilteredResourcesMutBuilder) + 'a>(f: impl Trait) -> Self` - Creates a [`SystemParamBuilder`] for a [`FilteredResourcesMut`] that accepts a callback to configure the [`FilteredResourcesMutBuilder`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <FilteredResourcesMut<'w, 's> as SystemParam>::State`



## bevy_ecs::system::builder::FilteredResourcesParamBuilder

*Struct*

A [`SystemParamBuilder`] for a [`FilteredResources`].
See the [`FilteredResources`] docs for examples.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new(f: T) -> Self` - Creates a [`SystemParamBuilder`] for a [`FilteredResources`] that accepts a callback to configure the [`FilteredResourcesBuilder`].
- `fn new_box<impl FnOnce(&mut FilteredResourcesBuilder) + 'a>(f: impl Trait) -> Self` - Creates a [`SystemParamBuilder`] for a [`FilteredResources`] that accepts a callback to configure the [`FilteredResourcesBuilder`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <FilteredResources<'w, 's> as SystemParam>::State`



## bevy_ecs::system::builder::IfBuilder

*Struct*

A [`SystemParamBuilder`] for a [`If`].

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <If<P> as SystemParam>::State`



## bevy_ecs::system::builder::IntoBuilderSystem

*Struct*

An [`IntoSystem`] creating an instance of [`BuilderSystem`]

**Generic Parameters:**
- Marker
- In
- Out
- Func
- Builder

**Methods:**

- `fn new(builder: Builder, func: Func) -> Self` - Returns a new [`IntoBuilderSystem`] given a system param builder and system function

**Trait Implementations:**

- **IntoSystem**
  - `fn into_system(this: Self) -> <Self as >::System`



## bevy_ecs::system::builder::LocalBuilder

*Struct*

A [`SystemParamBuilder`] for a [`Local`].
The provided value will be used as the initial value of the `Local`.

## Example

```
# use bevy_ecs::{
#     prelude::*,
#     system::{SystemParam, LocalBuilder, RunSystemOnce},
# };
#
# let mut world = World::new();
let system = (LocalBuilder(100),)
    .build_state(&mut world)
    .build_system(|local: Local<usize>| {
        assert_eq!(*local, 100);
    });
# world.run_system_once(system);
```

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **SystemParamBuilder**
  - `fn build(self: Self, _world: & mut World) -> <Local<'s, T> as SystemParam>::State`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::system::builder::OptionBuilder

*Struct*

A [`SystemParamBuilder`] for an [`Option`].

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <Option<P> as SystemParam>::State`



## bevy_ecs::system::builder::ParamBuilder

*Struct*

A [`SystemParamBuilder`] for any [`SystemParam`] that uses its default initialization.

## Example

```
# use bevy_ecs::{
#     prelude::*,
#     system::{SystemParam, ParamBuilder},
# };
#
# #[derive(Component)]
# struct A;
#
# #[derive(Resource)]
# struct R;
#
# #[derive(SystemParam)]
# struct MyParam;
#
# let mut world = World::new();
# world.insert_resource(R);
#
fn my_system(res: Res<R>, param: MyParam, query: Query<&A>) {
    // ...
}

let system = (
    // A plain ParamBuilder can build any parameter type.
    ParamBuilder,
    // The `of::<P>()` method returns a `ParamBuilder`
    // typed as `impl SystemParamBuilder<P>`.
    ParamBuilder::of::<MyParam>(),
    // The other factory methods return typed builders
    // for common parameter types.
    ParamBuilder::query::<&A>(),
)
    .build_state(&mut world)
    .build_system(my_system);
```

**Unit Struct**

**Methods:**

- `fn of<T>() -> impl Trait` - Creates a [`SystemParamBuilder`] for any [`SystemParam`] that uses its default initialization.
- `fn resource<'w, T>() -> impl Trait` - Helper method for reading a [`Resource`] as a param, equivalent to `of::<Res<T>>()`
- `fn resource_mut<'w, T>() -> impl Trait` - Helper method for mutably accessing a [`Resource`] as a param, equivalent to `of::<ResMut<T>>()`
- `fn local<'s, T>() -> impl Trait` - Helper method for adding a [`Local`] as a param, equivalent to `of::<Local<T>>()`
- `fn query<'w, 's, D>() -> impl Trait` - Helper method for adding a [`Query`] as a param, equivalent to `of::<Query<D>>()`
- `fn query_filtered<'w, 's, D, F>() -> impl Trait` - Helper method for adding a filtered [`Query`] as a param, equivalent to `of::<Query<D, F>>()`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <P as >::State`



## bevy_ecs::system::builder::ParamSetBuilder

*Struct*

A [`SystemParamBuilder`] for a [`ParamSet`].

To build a [`ParamSet`] with a tuple of system parameters, pass a tuple of matching [`SystemParamBuilder`]s.
To build a [`ParamSet`] with a [`Vec`] of system parameters, pass a `Vec` of matching [`SystemParamBuilder`]s.

# Examples

```
# use bevy_ecs::{prelude::*, system::*};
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
# let mut world = World::new();
#
let system = (ParamSetBuilder((
    QueryParamBuilder::new(|builder| {
        builder.with::<Enemy>();
    }),
    QueryParamBuilder::new(|builder| {
        builder.with::<Ally>();
    }),
    ParamBuilder,
)),)
    .build_state(&mut world)
    .build_system(buildable_system_with_tuple);
# world.run_system_once(system);

fn buildable_system_with_tuple(
    mut set: ParamSet<(Query<&mut Health>, Query<&mut Health>, &World)>,
) {
    // The first parameter is built from the first builder,
    // so this will iterate over enemies.
    for mut health in set.p0().iter_mut() {}
    // And the second parameter is built from the second builder,
    // so this will iterate over allies.
    for mut health in set.p1().iter_mut() {}
    // Parameters that don't need special building can use `ParamBuilder`.
    let entities = set.p2().entities();
}

let system = (ParamSetBuilder(vec![
    QueryParamBuilder::new_box(|builder| {
        builder.with::<Enemy>();
    }),
    QueryParamBuilder::new_box(|builder| {
        builder.with::<Ally>();
    }),
]),)
    .build_state(&mut world)
    .build_system(buildable_system_with_vec);
# world.run_system_once(system);

fn buildable_system_with_vec(mut set: ParamSet<Vec<Query<&mut Health>>>) {
    // As with tuples, the first parameter is built from the first builder,
    // so this will iterate over enemies.
    for mut health in set.get_mut(0).iter_mut() {}
    // And the second parameter is built from the second builder,
    // so this will iterate over allies.
    for mut health in set.get_mut(1).iter_mut() {}
    // You can iterate over the parameters either by index,
    // or using the `for_each` method.
    set.for_each(|mut query| for mut health in query.iter_mut() {});
}
```

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <(P0) as SystemParam>::State`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <(P0, P1, P2, P3) as SystemParam>::State`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <(P0, P1, P2, P3, P4, P5, P6) as SystemParam>::State`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <(P0, P1) as SystemParam>::State`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <(P0, P1, P2, P3, P4) as SystemParam>::State`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <(P0, P1, P2, P3, P4, P5, P6, P7) as SystemParam>::State`
- **Default**
  - `fn default() -> Self`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <(P0, P1, P2) as SystemParam>::State`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <(P0, P1, P2, P3, P4, P5) as SystemParam>::State`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <Vec<P> as SystemParam>::State`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::system::builder::QueryParamBuilder

*Struct*

A [`SystemParamBuilder`] for a [`Query`].
This takes a closure accepting an `&mut` [`QueryBuilder`] and uses the builder to construct the query's state.
This can be used to add additional filters,
or to configure the components available to [`FilteredEntityRef`](crate::world::FilteredEntityRef) or [`FilteredEntityMut`](crate::world::FilteredEntityMut).

## Example

```
# use bevy_ecs::{
#     prelude::*,
#     system::{SystemParam, QueryParamBuilder},
# };
#
# #[derive(Component)]
# struct Player;
#
# let mut world = World::new();
let system = (QueryParamBuilder::new(|builder| {
    builder.with::<Player>();
}),)
    .build_state(&mut world)
    .build_system(|query: Query<()>| {
        for _ in &query {
            // This only includes entities with a `Player` component.
        }
    });

// When collecting multiple builders into a `Vec`,
// use `new_box()` to erase the closure type.
let system = (vec![
    QueryParamBuilder::new_box(|builder| {
        builder.with::<Player>();
    }),
    QueryParamBuilder::new_box(|builder| {
        builder.without::<Player>();
    }),
],)
    .build_state(&mut world)
    .build_system(|query: Vec<Query<()>>| {});
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new_box<impl FnOnce(&mut QueryBuilder<D, F>) + 'a>(f: impl Trait) -> Self` - Creates a [`SystemParamBuilder`] for a [`Query`] that accepts a callback to configure the [`QueryBuilder`].
- `fn new<D, F>(f: T) -> Self` - Creates a [`SystemParamBuilder`] for a [`Query`] that accepts a callback to configure the [`QueryBuilder`].

**Trait Implementations:**

- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> QueryState<D, F>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::system::builder::ResultBuilder

*Struct*

A [`SystemParamBuilder`] for a [`Result`] of [`SystemParamValidationError`].

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemParamBuilder**
  - `fn build(self: Self, world: & mut World) -> <Result<P, SystemParamValidationError> as SystemParam>::State`



## bevy_ecs::system::builder::SystemParamBuilder

*Trait*

A builder that can create a [`SystemParam`].

```
# use bevy_ecs::{
#     prelude::*,
#     system::{SystemParam, ParamBuilder},
# };
# #[derive(Resource)]
# struct R;
#
# #[derive(SystemParam)]
# struct MyParam;
#
fn some_system(param: MyParam) {}

fn build_system(builder: impl SystemParamBuilder<MyParam> + 'static) {
    // To build a system, create a tuple of `SystemParamBuilder`s
    // with a builder for each parameter.
    // Note that the builder for a system must be a tuple,
    // even if there is only one parameter.
#   let _system: bevy_ecs::system::IntoBuilderSystem<fn(MyParam), (), (), _, _> =
    (builder,)
        .build_system(some_system);
}

fn build_system_direct(builder: impl SystemParamBuilder<MyParam>) {
    let mut world = World::new();
    // You can also construct a system in two steps, first by
    // constructing a [`SystemState`] with `build_state` and
    // second by constructing the final system with `build_system`.
    // This can be useful in cases that require type inference
    // for function parameters (like closures!), since normal
    // `build_system` requires explicitly specifying all parameter
    // types. See `build_closure_system_infer/explicit` below for more
    // info.
    (builder,)
        .build_state(&mut world)
        .build_system(some_system);
}

fn build_closure_system_infer(builder: impl SystemParamBuilder<MyParam>) {
    let mut world = World::new();
    // Closures can be used in addition to named functions.
    // If a closure is used, the parameter types must all be inferred
    // from the builders, so you cannot use plain `ParamBuilder`.
    (builder, ParamBuilder::resource())
        .build_state(&mut world)
        .build_system(|param, res| {
            let param: MyParam = param;
            let res: Res<R> = res;
        });
}

fn build_closure_system_explicit(builder: impl SystemParamBuilder<MyParam>) {
    let mut world = World::new();
    // Alternately, you can provide all types in the closure
    // parameter list and call `build_system()` normally.
    (builder, ParamBuilder::resource())
        .build_state(&mut world) // this line can be optionally omitted, since all the parameter types are explicit!
        .build_system(|param: MyParam, res: Res<R>| {});
}
```

See the documentation for individual builders for more examples.

# List of Builders

[`ParamBuilder`] can be used for parameters that don't require any special building.
Using a `ParamBuilder` will build the system parameter the same way it would be initialized in an ordinary system.

`ParamBuilder` also provides factory methods that return a `ParamBuilder` typed as `impl SystemParamBuilder<P>`
for common system parameters that can be used to guide closure parameter inference.

[`QueryParamBuilder`] can build a [`Query`] to add additional filters,
or to configure the components available to [`FilteredEntityRef`](crate::world::FilteredEntityRef) or [`FilteredEntityMut`](crate::world::FilteredEntityMut).
You can also use a [`QueryState`] to build a [`Query`].

[`LocalBuilder`] can build a [`Local`] to supply the initial value for the `Local`.

[`FilteredResourcesParamBuilder`] can build a [`FilteredResources`],
and [`FilteredResourcesMutParamBuilder`] can build a [`FilteredResourcesMut`],
to configure the resources that can be accessed.

[`DynParamBuilder`] can build a [`DynSystemParam`] to determine the type of the inner parameter,
and to supply any `SystemParamBuilder` it needs.

Tuples of builders can build tuples of parameters, one builder for each element.
Note that since systems require a tuple as a parameter, the outer builder for a system will always be a tuple.

A [`Vec`] of builders can build a `Vec` of parameters, one builder for each element.

A [`ParamSetBuilder`] can build a [`ParamSet`].
This can wrap either a tuple or a `Vec`, one builder for each element.

A custom system param created with `#[derive(SystemParam)]` can be buildable if it includes a `#[system_param(builder)]` attribute.
See [the documentation for `SystemParam` derives](SystemParam#builders).

# Safety

The implementor must ensure that the state returned
from [`SystemParamBuilder::build`] is valid for `P`.
Note that the exact safety requirements depend on the implementation of [`SystemParam`],
so if `Self` is not a local type then you must call [`SystemParam::init_state`]
or another [`SystemParamBuilder::build`].

**Methods:**

- `build`: Registers any [`World`] access used by this [`SystemParam`]
- `build_state`: Create a [`SystemState`] from a [`SystemParamBuilder`].
- `build_system`: Create a [`System`] from a [`SystemParamBuilder`] directly.



