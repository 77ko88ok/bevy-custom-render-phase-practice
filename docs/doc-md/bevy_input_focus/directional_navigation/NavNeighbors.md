**bevy_input_focus > directional_navigation > NavNeighbors**

# Module: directional_navigation::NavNeighbors

## Contents

**Functions**

- [`block`](#block) - Prevent navigation to a given [`CompassOctant`].
- [`get`](#get) - Get the neighbor for a given [`CompassOctant`].
- [`set`](#set) - Set the neighbor for a given [`CompassOctant`].

---

## bevy_input_focus::directional_navigation::NavNeighbors::block

*Function*

Prevent navigation to a given [`CompassOctant`].

Note that navigation in this direction specifically will
be blocked. For example, blocking [`CompassOctant::North`]
will not affect the neighbor towards [`CompassOctant::NorthWest`].

```rust
fn block(self: & mut Self, octant: CompassOctant)
```



## bevy_input_focus::directional_navigation::NavNeighbors::get

*Function*

Get the neighbor for a given [`CompassOctant`].

```rust
fn get(self: &Self, octant: CompassOctant) -> NavNeighbor
```



## bevy_input_focus::directional_navigation::NavNeighbors::set

*Function*

Set the neighbor for a given [`CompassOctant`].

```rust
fn set(self: & mut Self, octant: CompassOctant, entity: Entity)
```



