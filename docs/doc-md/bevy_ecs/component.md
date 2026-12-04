**bevy_ecs > component**

# Module: component

## Contents

**Structs**

- [`ComponentIdFor`](#componentidfor) - A [`SystemParam`] that provides access to the [`ComponentId`] for a specific component type.
- [`Immutable`](#immutable) - Parameter indicating a [`Component`] is immutable.
- [`Mutable`](#mutable) - Parameter indicating a [`Component`] is mutable.

**Enums**

- [`StorageType`](#storagetype) - The storage used for a specific component type.

**Traits**

- [`Component`](#component) - A data type that can be used to store data for an [entity].
- [`ComponentMutability`](#componentmutability) - The mutability option for a [`Component`]. This can either be:

---

## bevy_ecs::component::Component

*Trait*

A data type that can be used to store data for an [entity].

`Component` is a [derivable trait]: this means that a data type can implement it by applying a `#[derive(Component)]` attribute to it.
However, components must always satisfy the `Send + Sync + 'static` trait bounds.

[entity]: crate::entity
[derivable trait]: https://doc.rust-lang.org/book/appendix-03-derivable-traits.html

# Examples

Components can take many forms: they are usually structs, but can also be of every other kind of data type, like enums or zero sized types.
The following examples show how components are laid out in code.

```
# use bevy_ecs::component::Component;
# struct Color;
#
// A component can contain data...
#[derive(Component)]
struct LicensePlate(String);

// ... but it can also be a zero-sized marker.
#[derive(Component)]
struct Car;

// Components can also be structs with named fields...
#[derive(Component)]
struct VehiclePerformance {
    acceleration: f32,
    top_speed: f32,
    handling: f32,
}

// ... or enums.
#[derive(Component)]
enum WheelCount {
    Two,
    Three,
    Four,
}
```

# Component and data access

Components can be marked as immutable by adding the `#[component(immutable)]`
attribute when using the derive macro.
See the documentation for [`ComponentMutability`] for more details around this
feature.

See the [`entity`] module level documentation to learn how to add or remove components from an entity.

See the documentation for [`Query`] to learn how to access component data from a system.

[`entity`]: crate::entity#usage
[`Query`]: crate::system::Query
[`ComponentMutability`]: crate::component::ComponentMutability

# Choosing a storage type

Components can be stored in the world using different strategies with their own performance implications.
By default, components are added to the [`Table`] storage, which is optimized for query iteration.

Alternatively, components can be added to the [`SparseSet`] storage, which is optimized for component insertion and removal.
This is achieved by adding an additional `#[component(storage = "SparseSet")]` attribute to the derive one:

```
# use bevy_ecs::component::Component;
#
#[derive(Component)]
#[component(storage = "SparseSet")]
struct ComponentA;
```

[`Table`]: crate::storage::Table
[`SparseSet`]: crate::storage::SparseSet

# Required Components

Components can specify Required Components. If some [`Component`] `A` requires [`Component`] `B`,  then when `A` is inserted,
`B` will _also_ be initialized and inserted (if it was not manually specified).

The [`Default`] constructor will be used to initialize the component, by default:

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
#[require(B)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

# let mut world = World::default();
// This will implicitly also insert B with the Default constructor
let id = world.spawn(A).id();
assert_eq!(&B(0), world.entity(id).get::<B>().unwrap());

// This will _not_ implicitly insert B, because it was already provided
world.spawn((A, B(11)));
```

Components can have more than one required component:

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
#[require(B, C)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
#[require(C)]
struct B(usize);

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct C(u32);

# let mut world = World::default();
// This will implicitly also insert B and C with their Default constructors
let id = world.spawn(A).id();
assert_eq!(&B(0), world.entity(id).get::<B>().unwrap());
assert_eq!(&C(0), world.entity(id).get::<C>().unwrap());
```

You can define inline component values that take the following forms:
```
# use bevy_ecs::prelude::*;
#[derive(Component)]
#[require(
    B(1), // tuple structs
    C { // named-field structs
        x: 1,
        ..Default::default()
    },
    D::One, // enum variants
    E::ONE, // associated consts
    F::new(1) // constructors
)]
struct A;

#[derive(Component, PartialEq, Eq, Debug)]
struct B(u8);

#[derive(Component, PartialEq, Eq, Debug, Default)]
struct C {
    x: u8,
    y: u8,
}

#[derive(Component, PartialEq, Eq, Debug)]
enum D {
   Zero,
   One,
}

#[derive(Component, PartialEq, Eq, Debug)]
struct E(u8);

impl E {
    pub const ONE: Self = Self(1);
}

#[derive(Component, PartialEq, Eq, Debug)]
struct F(u8);

impl F {
    fn new(value: u8) -> Self {
        Self(value)
    }
}

# let mut world = World::default();
let id = world.spawn(A).id();
assert_eq!(&B(1), world.entity(id).get::<B>().unwrap());
assert_eq!(&C { x: 1, y: 0 }, world.entity(id).get::<C>().unwrap());
assert_eq!(&D::One, world.entity(id).get::<D>().unwrap());
assert_eq!(&E(1), world.entity(id).get::<E>().unwrap());
assert_eq!(&F(1), world.entity(id).get::<F>().unwrap());
````


You can also define arbitrary expressions by using `=`

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
#[require(C = init_c())]
struct A;

#[derive(Component, PartialEq, Eq, Debug)]
#[require(C = C(20))]
struct B;

#[derive(Component, PartialEq, Eq, Debug)]
struct C(usize);

fn init_c() -> C {
    C(10)
}

# let mut world = World::default();
// This will implicitly also insert C with the init_c() constructor
let id = world.spawn(A).id();
assert_eq!(&C(10), world.entity(id).get::<C>().unwrap());

// This will implicitly also insert C with the `|| C(20)` constructor closure
let id = world.spawn(B).id();
assert_eq!(&C(20), world.entity(id).get::<C>().unwrap());
```

Required components are _recursive_. This means, if a Required Component has required components,
those components will _also_ be inserted if they are missing:

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
#[require(B)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
#[require(C)]
struct B(usize);

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct C(u32);

# let mut world = World::default();
// This will implicitly also insert B and C with their Default constructors
let id = world.spawn(A).id();
assert_eq!(&B(0), world.entity(id).get::<B>().unwrap());
assert_eq!(&C(0), world.entity(id).get::<C>().unwrap());
```

Note that cycles in the "component require tree" will result in stack overflows when attempting to
insert a component.

This "multiple inheritance" pattern does mean that it is possible to have duplicate `require`s for a given type
at different levels of the inheritance tree:

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct X(usize);

#[derive(Component, Default)]
#[require(X(1))]
struct Y;

#[derive(Component)]
#[require(
    Y,
    X(2),
)]
struct Z;

# let mut world = World::default();
// In this case, the x2 constructor is used for X
let id = world.spawn(Z).id();
assert_eq!(2, world.entity(id).get::<X>().unwrap().0);
```

In general, this shouldn't happen often, but when it does the algorithm for choosing the constructor from the tree is simple and predictable:
1. A constructor from a direct `#[require()]`, if one exists, is selected with priority.
2. Otherwise, perform a Depth First Search on the tree of requirements and select the first one found.

From a user perspective, just think about this as the following:
1. Specifying a required component constructor for Foo directly on a spawned component Bar will result in that constructor being used (and overriding existing constructors lower in the inheritance tree). This is the classic "inheritance override" behavior people expect.
2. For cases where "multiple inheritance" results in constructor clashes, Components should be listed in "importance order". List a component earlier in the requirement list to initialize its inheritance tree earlier.

## Registering required components at runtime

In most cases, required components should be registered using the `require` attribute as shown above.
However, in some cases, it may be useful to register required components at runtime.

This can be done through [`World::register_required_components`] or  [`World::register_required_components_with`]
for the [`Default`] and custom constructors respectively:

```
# use bevy_ecs::prelude::*;
#[derive(Component)]
struct A;

#[derive(Component, Default, PartialEq, Eq, Debug)]
struct B(usize);

#[derive(Component, PartialEq, Eq, Debug)]
struct C(u32);

# let mut world = World::default();
// Register B as required by A and C as required by B.
world.register_required_components::<A, B>();
world.register_required_components_with::<B, C>(|| C(2));

// This will implicitly also insert B with its Default constructor
// and C with the custom constructor defined by B.
let id = world.spawn(A).id();
assert_eq!(&B(0), world.entity(id).get::<B>().unwrap());
assert_eq!(&C(2), world.entity(id).get::<C>().unwrap());
```

Similar rules as before apply to duplicate `require`s for a given type at different levels
of the inheritance tree. `A` requiring `C` directly would take precedence over indirectly
requiring it through `A` requiring `B` and `B` requiring `C`.

Unlike with the `require` attribute, directly requiring the same component multiple times
for the same component will result in a panic. This is done to prevent conflicting constructors
and confusing ordering dependencies.

Note that requirements must currently be registered before the requiring component is inserted
into the world for the first time. Registering requirements after this will lead to a panic.

# Relationships between Entities

Sometimes it is useful to define relationships between entities.  A common example is the
parent / child relationship. Since Components are how data is stored for Entities, one might
naturally think to create a Component which has a field of type [`Entity`].

To facilitate this pattern, Bevy provides the [`Relationship`](`crate::relationship::Relationship`)
trait. You can derive the [`Relationship`](`crate::relationship::Relationship`) and
[`RelationshipTarget`](`crate::relationship::RelationshipTarget`) traits in addition to the
Component trait in order to implement data driven relationships between entities, see the trait
docs for more details.

In addition, Bevy provides canonical implementations of the parent / child relationship via the
[`ChildOf`](crate::hierarchy::ChildOf) [`Relationship`](crate::relationship::Relationship) and
the [`Children`](crate::hierarchy::Children)
[`RelationshipTarget`](crate::relationship::RelationshipTarget).

# Adding component's hooks

See [`ComponentHooks`] for a detailed explanation of component's hooks.

Alternatively to the example shown in [`ComponentHooks`]' documentation, hooks can be configured using following attributes:
- `#[component(on_add = on_add_function)]`
- `#[component(on_insert = on_insert_function)]`
- `#[component(on_discard = on_discard_function)]`
- `#[component(on_remove = on_remove_function)]`

```
# use bevy_ecs::component::Component;
# use bevy_ecs::lifecycle::HookContext;
# use bevy_ecs::world::DeferredWorld;
# use bevy_ecs::entity::Entity;
# use bevy_ecs::component::ComponentId;
# use core::panic::Location;
#
#[derive(Component)]
#[component(on_add = my_on_add_hook)]
#[component(on_insert = my_on_insert_hook)]
// Another possible way of configuring hooks:
// #[component(on_add = my_on_add_hook, on_insert = my_on_insert_hook)]
//
// We don't have a discard or remove hook, so we can leave them out:
// #[component(on_discard = my_on_discard_hook, on_remove = my_on_remove_hook)]
struct ComponentA;

fn my_on_add_hook(world: DeferredWorld, context: HookContext) {
    // ...
}

// You can also destructure items directly in the signature
fn my_on_insert_hook(world: DeferredWorld, HookContext { caller, .. }: HookContext) {
    // ...
}
```

This also supports function calls that yield closures

```
# use bevy_ecs::component::Component;
# use bevy_ecs::lifecycle::HookContext;
# use bevy_ecs::world::DeferredWorld;
#
#[derive(Component)]
#[component(on_add = my_msg_hook("hello"))]
#[component(on_despawn = my_msg_hook("yoink"))]
struct ComponentA;

// a hook closure generating function
fn my_msg_hook(message: &'static str) -> impl Fn(DeferredWorld, HookContext) {
    move |_world, _ctx| {
        println!("{message}");
    }
}

```

A hook's function path can be elided if it is `Self::on_add`, `Self::on_insert` etc.
```
# use bevy_ecs::lifecycle::HookContext;
# use bevy_ecs::prelude::*;
# use bevy_ecs::world::DeferredWorld;
#
#[derive(Component, Debug)]
#[component(on_add)]
struct DoubleOnSpawn(usize);

impl DoubleOnSpawn {
    fn on_add(mut world: DeferredWorld, context: HookContext) {
        let mut entity = world.get_mut::<Self>(context.entity).unwrap();
        entity.0 *= 2;
    }
}
#
# let mut world = World::new();
# let entity = world.spawn(DoubleOnSpawn(2));
# assert_eq!(entity.get::<DoubleOnSpawn>().unwrap().0, 4);
```

# Setting the clone behavior

You can specify how the [`Component`] is cloned when deriving it.

Your options are the functions and variants of [`ComponentCloneBehavior`]
See [Clone Behaviors section of `EntityCloner`](crate::entity::EntityCloner#clone-behaviors) to understand how this affects handler priority.
```
# use bevy_ecs::prelude::*;

#[derive(Component)]
#[component(clone_behavior = Ignore)]
struct MyComponent;

```

# Implementing the trait for foreign types

As a consequence of the [orphan rule], it is not possible to separate into two different crates the implementation of `Component` from the definition of a type.
This means that it is not possible to directly have a type defined in a third party library as a component.
This important limitation can be easily worked around using the [newtype pattern]:
this makes it possible to locally define and implement `Component` for a tuple struct that wraps the foreign type.
The following example gives a demonstration of this pattern.

```
// `Component` is defined in the `bevy_ecs` crate.
use bevy_ecs::component::Component;

// `Duration` is defined in the `std` crate.
use std::time::Duration;

// It is not possible to implement `Component` for `Duration` from this position, as they are
// both foreign items, defined in an external crate. However, nothing prevents to define a new
// `Cooldown` type that wraps `Duration`. As `Cooldown` is defined in a local crate, it is
// possible to implement `Component` for it.
#[derive(Component)]
struct Cooldown(Duration);
```

[orphan rule]: https://doc.rust-lang.org/book/ch10-02-traits.html#implementing-a-trait-on-a-type
[newtype pattern]: https://doc.rust-lang.org/book/ch19-03-advanced-traits.html#using-the-newtype-pattern-to-implement-external-traits-on-external-types

# `!Sync` Components
A `!Sync` type cannot implement `Component`. However, it is possible to wrap a `Send` but not `Sync`
type in [`SyncCell`] or the currently unstable [`Exclusive`] to make it `Sync`. This forces only
having mutable access (`&mut T` only, never `&T`), but makes it safe to reference across multiple
threads.

This will fail to compile since `RefCell` is `!Sync`.
```compile_fail
# use std::cell::RefCell;
# use bevy_ecs::component::Component;
#[derive(Component)]
struct NotSync {
   counter: RefCell<usize>,
}
```

This will compile since the `RefCell` is wrapped with `SyncCell`.
```
# use std::cell::RefCell;
# use bevy_ecs::component::Component;
use bevy_platform::cell::SyncCell;

// This will compile.
#[derive(Component)]
struct ActuallySync {
   counter: SyncCell<RefCell<usize>>,
}
```

# Summary ticks
You can request that Bevy track a *summary tick* for a component like so:
```
# use bevy_ecs::prelude::*;

#[derive(Component)]
#[component(summary_tick)]
struct MyComponent;

```

A summary tick allows systems that use [contiguous iteration] to skip entire
tables if none of the components that those systems care about have changed.
The downside is that performance of updating those components decreases, as
the summary tick must be updated. Summary ticks are only valid for
components with table storage; components that have sparse set storage may
not use summary ticks.

[`SyncCell`]: bevy_platform::cell::SyncCell
[`Exclusive`]: https://doc.rust-lang.org/nightly/std/sync/struct.Exclusive.html
[`ComponentHooks`]: crate::lifecycle::ComponentHooks
[contiguous iteration]: crate::system::Query::contiguous_iter

**Methods:**

- `STORAGE_TYPE`: A constant indicating the storage type used for this component.
- `Mutability`: A marker type to assist Bevy with determining if this component is
- `on_add`: Gets the `on_add` [`ComponentHook`] for this [`Component`] if one is defined.
- `on_insert`: Gets the `on_insert` [`ComponentHook`] for this [`Component`] if one is defined.
- `on_discard`: Gets the `on_discard` [`ComponentHook`] for this [`Component`] if one is defined.
- `on_remove`: Gets the `on_remove` [`ComponentHook`] for this [`Component`] if one is defined.
- `on_despawn`: Gets the `on_despawn` [`ComponentHook`] for this [`Component`] if one is defined.
- `register_required_components`: Registers required components.
- `clone_behavior`: Called when registering this component, allowing to override clone function (or disable cloning altogether) for this component.
- `map_entities`: Maps the entities on this component using the given [`EntityMapper`]. This is used to remap entities in contexts like scenes and entity cloning.
- `relationship_accessor`: Returns [`ComponentRelationshipAccessor`] required for working with relationships in dynamic contexts.
- `HAS_SUMMARY_TICK`: Set this constant to true if the component should track a summary



## bevy_ecs::component::ComponentIdFor

*Struct*

A [`SystemParam`] that provides access to the [`ComponentId`] for a specific component type.

# Example
```
# use bevy_ecs::{system::Local, component::{Component, ComponentId, ComponentIdFor}};
#[derive(Component)]
struct Player;
fn my_system(component_id: ComponentIdFor<Player>) {
    let component_id: ComponentId = component_id.get();
    // ...
}
```

**Generic Parameters:**
- 's
- T

**Tuple Struct**: `()`

**Methods:**

- `fn get(self: &Self) -> ComponentId` - Gets the [`ComponentId`] for the type `T`.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::component::ComponentMutability

*Trait*

The mutability option for a [`Component`]. This can either be:
* [`Mutable`]
* [`Immutable`]

This is controlled through either [`Component::Mutability`] or `#[component(immutable)]`
when using the derive macro.

Immutable components are guaranteed to never have an exclusive reference,
`&mut ...`, created while inserted onto an entity.
In all other ways, they are identical to mutable components.
This restriction allows hooks to observe all changes made to an immutable
component, effectively turning the `Insert` and `Discard` hooks into a
`OnMutate` hook.
This is not practical for mutable components, as the runtime cost of invoking
a hook for every exclusive reference created would be far too high.

# Examples

```rust
# use bevy_ecs::component::Component;
#
#[derive(Component)]
#[component(immutable)]
struct ImmutableFoo;
```

**Methods:**

- `MUTABLE`: Boolean to indicate if this mutability setting implies a mutable or immutable



## bevy_ecs::component::Immutable

*Struct*

Parameter indicating a [`Component`] is immutable.

See [`ComponentMutability`] for details.

**Unit Struct**

**Traits:** ComponentMutability



## bevy_ecs::component::Mutable

*Struct*

Parameter indicating a [`Component`] is mutable.

See [`ComponentMutability`] for details.

**Unit Struct**

**Traits:** ComponentMutability



## bevy_ecs::component::StorageType

*Enum*

The storage used for a specific component type.

# Examples
The [`StorageType`] for a component is configured via the derive attribute

```
# use bevy_ecs::{prelude::*, component::*};
#[derive(Component)]
#[component(storage = "SparseSet")]
struct A;
```

**Variants:**
- `Table` - Provides fast and cache-friendly iteration, but slower addition and removal of components.
- `SparseSet` - Provides fast addition and removal of components, but slower iteration.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



