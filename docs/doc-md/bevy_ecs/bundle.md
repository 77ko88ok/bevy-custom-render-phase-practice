**bevy_ecs > bundle**

# Module: bundle

## Contents

**Traits**

- [`Bundle`](#bundle) - The `Bundle` trait enables insertion and removal of [`Component`]s from an entity.
- [`BundleFromComponents`](#bundlefromcomponents) - Creates a [`Bundle`] by taking it from internal storage.
- [`DynamicBundle`](#dynamicbundle) - The parts from [`Bundle`] that don't require statically knowing the components of the bundle.
- [`NoBundleEffect`](#nobundleeffect) - A trait implemented for [`DynamicBundle::Effect`] implementations that do nothing. This is used as a type constraint for

---

## bevy_ecs::bundle::Bundle

*Trait*

The `Bundle` trait enables insertion and removal of [`Component`]s from an entity.

Implementers of the `Bundle` trait are called 'bundles'.

Each bundle represents a static set of [`Component`] types.
Currently, bundles can only contain one of each [`Component`], and will
panic once initialized if this is not met.

## Insertion

The primary use for bundles is to add a useful collection of components to an entity.

Adding a value of bundle to an entity will add the components from the set it
represents to the entity.
The values of these components are taken from the bundle.
If an entity already had one of these components, the entity's original component value
will be overwritten.

Importantly, bundles are only their constituent set of components.
You **should not** use bundles as a unit of behavior.
The behavior of your app can only be considered in terms of components, as systems,
which drive the behavior of a `bevy` application, operate on combinations of
components.

This rule is also important because multiple bundles may contain the same component type,
calculated in different ways &mdash; adding both of these bundles to one entity
would create incoherent behavior.
This would be unexpected if bundles were treated as an abstraction boundary, as
the abstraction would be unmaintainable for these cases.

For this reason, there is intentionally no [`Query`] to match whether an entity
contains the components of a bundle.
Queries should instead only select the components they logically operate on.

## Removal

Bundles are also used when removing components from an entity.

Removing a bundle from an entity will remove any of its components attached
to the entity from the entity.
That is, if the entity does not have all the components of the bundle, those
which are present will be removed.

# Implementers

Every type which implements [`Component`] also implements `Bundle`, since
[`Component`] types can be added to or removed from an entity.

Additionally, [Tuples](`tuple`) of bundles are also [`Bundle`] (with up to 15 bundles).
These bundles contain the items of the 'inner' bundles.
This is a convenient shorthand which is primarily used when spawning entities.

[`unit`], otherwise known as [`()`](`unit`), is a [`Bundle`] containing no components (since it
can also be considered as the empty tuple).
This can be useful for spawning large numbers of empty entities using
[`World::spawn_batch`](crate::world::World::spawn_batch).

Tuple bundles can be nested, which can be used to create an anonymous bundle with more than
15 items.
However, in most cases where this is required, the derive macro [`derive@Bundle`] should be
used instead.
The derived `Bundle` implementation contains the items of its fields, which all must
implement `Bundle`.
As explained above, this includes any [`Component`] type, and other derived bundles.

If you want to add `PhantomData` to your `Bundle` you have to mark it with `#[bundle(ignore)]`.
```
# use std::marker::PhantomData;
use bevy_ecs::{component::Component, bundle::Bundle};

#[derive(Component)]
struct XPosition(i32);
#[derive(Component)]
struct YPosition(i32);

#[derive(Bundle)]
struct PositionBundle {
    // A bundle can contain components
    x: XPosition,
    y: YPosition,
}

// You have to implement `Default` for ignored field types in bundle structs.
#[derive(Default)]
struct Other(f32);

#[derive(Bundle)]
struct NamedPointBundle<T: Send + Sync + 'static> {
    // Or other bundles
    a: PositionBundle,
    // In addition to more components
    z: PointName,

    // when you need to use `PhantomData` you have to mark it as ignored
    #[bundle(ignore)]
    _phantom_data: PhantomData<T>
}

#[derive(Component)]
struct PointName(String);
```

# Safety

Manual implementations of this trait are unsupported.
That is, there is no safe way to implement this trait, and you must not do so.
If you want a type to implement [`Bundle`], you must use [`derive@Bundle`](derive@Bundle).

[`Component`]: crate::component::Component
[`Query`]: crate::system::Query

**Methods:**

- `get_component_ids`: Returns an iterator over this [`Bundle`]'s component ids. This will be [`None`] if the component has not been registered.



## bevy_ecs::bundle::BundleFromComponents

*Trait*

Creates a [`Bundle`] by taking it from internal storage.

# Safety

Manual implementations of this trait are unsupported.
That is, there is no safe way to implement this trait, and you must not do so.
If you want a type to implement [`Bundle`], you must use [`derive@Bundle`](derive@Bundle).

[`Query`]: crate::system::Query



## bevy_ecs::bundle::DynamicBundle

*Trait*

The parts from [`Bundle`] that don't require statically knowing the components of the bundle.

**Methods:**

- `Effect`: An operation on the entity that happens _after_ inserting this bundle.
- `get_components`: Moves the components out of the bundle.
- `apply_effect`: Applies the after-effects of spawning this bundle.



## bevy_ecs::bundle::NoBundleEffect

*Trait*

A trait implemented for [`DynamicBundle::Effect`] implementations that do nothing. This is used as a type constraint for
[`Bundle`] APIs that do not / cannot run [`DynamicBundle::Effect`], such as "batch spawn" APIs.



