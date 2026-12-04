**bevy_ecs > query > builder > QueryBuilder**

# Module: query::builder::QueryBuilder

## Contents

**Functions**

- [`and`](#and) - Takes a function over mutable access to a [`QueryBuilder`], calls that function
- [`new`](#new) - Creates a new builder with the accesses required for `D` and `F`
- [`or`](#or) - Takes a function over mutable access to a [`QueryBuilder`], calls that function
- [`transmute_filtered`](#transmute_filtered) - Transmute the existing builder adding required accesses.

---

## bevy_ecs::query::builder::QueryBuilder::and

*Function*

Takes a function over mutable access to a [`QueryBuilder`], calls that function
on an empty builder and then adds all accesses from that builder to self.

Primarily used when inside a [`Self::or`] closure to group several terms.

```rust
fn and<impl FnOnce(&mut QueryBuilder)>(self: & mut Self, f: impl Trait) -> & mut Self
```



## bevy_ecs::query::builder::QueryBuilder::new

*Function*

Creates a new builder with the accesses required for `D` and `F`

```rust
fn new(world: &'w  mut World) -> Self
```



## bevy_ecs::query::builder::QueryBuilder::or

*Function*

Takes a function over mutable access to a [`QueryBuilder`], calls that function
on an empty builder, all accesses added to that builder will become terms in an or expression.

```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct A;
#
# #[derive(Component)]
# struct B;
#
# let mut world = World::new();
#
QueryBuilder::<Entity>::new(&mut world).or(|builder| {
    builder.with::<A>();
    builder.with::<B>();
});
// is equivalent to
QueryBuilder::<Entity>::new(&mut world).filter::<Or<(With<A>, With<B>)>>();
```

```rust
fn or<impl FnOnce(&mut QueryBuilder)>(self: & mut Self, f: impl Trait) -> & mut Self
```



## bevy_ecs::query::builder::QueryBuilder::transmute_filtered

*Function*

Transmute the existing builder adding required accesses.
This will maintain all existing accesses.

```rust
fn transmute_filtered<NewD, NewF>(self: & mut Self) -> & mut QueryBuilder<'w, NewD, NewF>
```



