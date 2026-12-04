**bevy_input_focus > directional_navigation > DirectionalNavigationMap**

# Module: directional_navigation::DirectionalNavigationMap

## Contents

**Functions**

- [`add_edge`](#add_edge) - Adds an edge between two entities in the navigation map.
- [`add_looping_edges`](#add_looping_edges) - Add symmetrical edges between each consecutive pair of entities in the provided slice, looping back to the first entity at the end.
- [`add_symmetrical_edge`](#add_symmetrical_edge) - Adds a symmetrical edge between two entities in the navigation map.
- [`block_symmetrical_edge`](#block_symmetrical_edge) - Adds a symmetrical blocking edge between two entities in the navigation map.
- [`remove`](#remove) - Removes an entity from the navigation map, including all connections to and from it.
- [`remove_multiple`](#remove_multiple) - Removes a collection of entities from the navigation map.

---

## bevy_input_focus::directional_navigation::DirectionalNavigationMap::add_edge

*Function*

Adds an edge between two entities in the navigation map.
Any existing edge from A in the provided direction will be overwritten.

The reverse edge will not be added, so navigation will only be possible in one direction.
If you want to add a symmetrical edge, use [`add_symmetrical_edge`](Self::add_symmetrical_edge) instead.

```rust
fn add_edge(self: & mut Self, a: Entity, b: Entity, direction: CompassOctant)
```



## bevy_input_focus::directional_navigation::DirectionalNavigationMap::add_looping_edges

*Function*

Add symmetrical edges between each consecutive pair of entities in the provided slice, looping back to the first entity at the end.

This is useful for creating a circular navigation path between a set of entities, such as a menu.

```rust
fn add_looping_edges(self: & mut Self, entities: &[Entity], direction: CompassOctant)
```



## bevy_input_focus::directional_navigation::DirectionalNavigationMap::add_symmetrical_edge

*Function*

Adds a symmetrical edge between two entities in the navigation map.
The A -> B path will use the provided direction, while B -> A will use the [`CompassOctant::opposite`] variant.

Any existing connections between the two entities will be overwritten.

```rust
fn add_symmetrical_edge(self: & mut Self, a: Entity, b: Entity, direction: CompassOctant)
```



## bevy_input_focus::directional_navigation::DirectionalNavigationMap::block_symmetrical_edge

*Function*

Adds a symmetrical blocking edge between two entities in the navigation map.
The blocked A -> B path will use the provided direction, while B -> A will use the [`CompassOctant::opposite`] variant.

Any existing connections between the two entities will be overwritten.

```rust
fn block_symmetrical_edge(self: & mut Self, a: Entity, b: Entity, direction: CompassOctant)
```



## bevy_input_focus::directional_navigation::DirectionalNavigationMap::remove

*Function*

Removes an entity from the navigation map, including all connections to and from it.

Note that this is an O(n) operation, where n is the number of entities in the map,
as we must iterate over each entity to check for connections to the removed entity.

If you are removing multiple entities, consider using [`remove_multiple`](Self::remove_multiple) instead.

```rust
fn remove(self: & mut Self, entity: Entity)
```



## bevy_input_focus::directional_navigation::DirectionalNavigationMap::remove_multiple

*Function*

Removes a collection of entities from the navigation map.

While this is still an O(n) operation, where n is the number of entities in the map,
it is more efficient than calling [`remove`](Self::remove) multiple times,
as we can check for connections to all removed entities in a single pass.

An [`EntityHashSet`] must be provided as it is noticeably faster than the standard hasher or a [`Vec`](`alloc::vec::Vec`).

```rust
fn remove_multiple(self: & mut Self, entities: EntityHashSet)
```



