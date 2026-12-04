**bevy_ecs > change_detection > params > ContiguousMut**

# Module: change_detection::params::ContiguousMut

## Contents

**Functions**

- [`bypass_change_detection`](#bypass_change_detection) - Manually bypasses change detection, allowing you to mutate the underlying values without updating the change tick,
- [`bypass_change_detection_split`](#bypass_change_detection_split) - Splits [`ContiguousMut`] into it's inner data types. It may be useful, when you want to
- [`from_parts`](#from_parts) - Reverse of [`ContiguousMut::split`] and [`ContiguousMut::bypass_change_detection_split`],
- [`split`](#split) - Splits [`ContiguousMut`] into it's inner data types. It may be useful, when you want to

---

## bevy_ecs::change_detection::params::ContiguousMut::bypass_change_detection

*Function*

Manually bypasses change detection, allowing you to mutate the underlying values without updating the change tick,
which may be useful to reduce amount of work to be done.

# Warning
This is a risky operation, that can have unexpected consequences on any system relying on this code.
However, it can be an essential escape hatch when, for example,
you are trying to synchronize representations using change detection and need to avoid infinite recursion.

```rust
fn bypass_change_detection(self: & mut Self) -> & mut [T]
```



## bevy_ecs::change_detection::params::ContiguousMut::bypass_change_detection_split

*Function*

Splits [`ContiguousMut`] into it's inner data types. It may be useful, when you want to
have an iterator over component values and check ticks simultaneously (using
[`ContiguousComponentTicksMut::is_changed_iter`] and
[`ContiguousComponentTicksMut::is_added_iter`]).

Variant of [`Self::bypass_change_detection_split`] which **does not** bypass change detection: [`Self::split`].

Reverse of [`Self::bypass_change_detection_split`] is [`Self::from_parts`].

# Warning
**Bypasses change detection**, call [`Self::split`] if you don't want to bypass it.

See [`Self::bypass_change_detection`] for further explanations.

```rust
fn bypass_change_detection_split(this: Self) -> (&'w  mut [T], ContiguousComponentTicksMut<'w>)
```



## bevy_ecs::change_detection::params::ContiguousMut::from_parts

*Function*

Reverse of [`ContiguousMut::split`] and [`ContiguousMut::bypass_change_detection_split`],
constructing a [`ContiguousMut`] using components' values and ticks.

Returns [`None`] if lengths of `value` and `ticks` do not match, which doesn't happen if
`ticks` and `value` come from the same [`Self::split`] or [`Self::bypass_change_detection_split`] call.

```rust
fn from_parts(value: &'w  mut [T], ticks: ContiguousComponentTicksMut<'w>) -> Option<Self>
```



## bevy_ecs::change_detection::params::ContiguousMut::split

*Function*

Splits [`ContiguousMut`] into it's inner data types. It may be useful, when you want to
have an iterator over component values and check ticks simultaneously (using
[`ContiguousComponentTicksMut::is_changed_iter`] and
[`ContiguousComponentTicksMut::is_added_iter`]).

Variant of [`Self::split`] which bypasses change detection: [`Self::bypass_change_detection_split`].

Reverse of [`Self::split`] is [`Self::from_parts`].

# Warning
This version updates changed ticks **before** returning, hence
[`ContiguousComponentTicksMut::is_changed_iter`] will be useless (the iterator will be filled with
[`prim@true`]s).

```rust
fn split(this: Self) -> (&'w  mut [T], ContiguousComponentTicksMut<'w>)
```



