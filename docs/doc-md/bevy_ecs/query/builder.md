**bevy_ecs > query > builder**

# Module: query::builder

## Contents

**Structs**

- [`QueryBuilder`](#querybuilder) - Builder struct to create [`QueryState`] instances at runtime.

---

## bevy_ecs::query::builder::QueryBuilder

*Struct*

Builder struct to create [`QueryState`] instances at runtime.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct A;
#
# #[derive(Component)]
# struct B;
#
# #[derive(Component)]
# struct C;
#
let mut world = World::new();
let entity_a = world.spawn((A, B)).id();
let entity_b = world.spawn((A, C)).id();

// Instantiate the builder using the type signature of the iterator you will consume
let mut query = QueryBuilder::<(Entity, &B)>::new(&mut world)
// Add additional terms through builder methods
    .with::<A>()
    .without::<C>()
    .build();

// Consume the QueryState
let (entity, b) = query.single(&world).unwrap();
```

**Generic Parameters:**
- 'w
- D
- F

**Methods:**

- `fn new(world: &'w  mut World) -> Self` - Creates a new builder with the accesses required for `D` and `F`
- `fn world(self: &Self) -> &World` - Returns a reference to the world passed to [`Self::new`].
- `fn world_mut(self: & mut Self) -> & mut World` - Returns a mutable reference to the world passed to [`Self::new`].
- `fn extend_access(self: & mut Self, access: FilteredAccess)` - Adds access to self's underlying [`FilteredAccess`] respecting [`Self::or`] and [`Self::and`]
- `fn data<T>(self: & mut Self) -> & mut Self` - Adds accesses required for `T` to self.
- `fn filter<T>(self: & mut Self) -> & mut Self` - Adds filter from `T` to self.
- `fn with<T>(self: & mut Self) -> & mut Self` - Adds [`With<T>`] to the [`FilteredAccess`] of self.
- `fn with_id(self: & mut Self, id: ComponentId) -> & mut Self` - Adds [`With<T>`] to the [`FilteredAccess`] of self from a runtime [`ComponentId`].
- `fn without<T>(self: & mut Self) -> & mut Self` - Adds [`Without<T>`] to the [`FilteredAccess`] of self.
- `fn without_id(self: & mut Self, id: ComponentId) -> & mut Self` - Adds [`Without<T>`] to the [`FilteredAccess`] of self from a runtime [`ComponentId`].
- `fn ref_id(self: & mut Self, id: ComponentId) -> & mut Self` - Adds `&T` to the [`FilteredAccess`] of self.
- `fn mut_id(self: & mut Self, id: ComponentId) -> & mut Self` - Adds `&mut T` to the [`FilteredAccess`] of self.
- `fn optional<impl FnOnce(&mut QueryBuilder)>(self: & mut Self, f: impl Trait) -> & mut Self` - Takes a function over mutable access to a [`QueryBuilder`], calls that function
- `fn and<impl FnOnce(&mut QueryBuilder)>(self: & mut Self, f: impl Trait) -> & mut Self` - Takes a function over mutable access to a [`QueryBuilder`], calls that function
- `fn or<impl FnOnce(&mut QueryBuilder)>(self: & mut Self, f: impl Trait) -> & mut Self` - Takes a function over mutable access to a [`QueryBuilder`], calls that function
- `fn access(self: &Self) -> &FilteredAccess` - Returns a reference to the [`FilteredAccess`] that will be provided to the built [`Query`].
- `fn transmute<NewD>(self: & mut Self) -> & mut QueryBuilder<'w, NewD>` - Transmute the existing builder adding required accesses.
- `fn transmute_filtered<NewD, NewF>(self: & mut Self) -> & mut QueryBuilder<'w, NewD, NewF>` - Transmute the existing builder adding required accesses.
- `fn build(self: & mut Self) -> QueryState<D, F>` - Create a [`QueryState`] with the accesses of the builder.



