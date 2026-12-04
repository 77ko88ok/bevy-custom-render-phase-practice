**bevy_gizmos > config > GizmoConfigStore**

# Module: config::GizmoConfigStore

## Contents

**Functions**

- [`config`](#config) - Returns [`GizmoConfig`] and [`GizmoConfigGroup`] associated with [`GizmoConfigGroup`] `T`
- [`config_mut`](#config_mut) - Returns mutable [`GizmoConfig`] and [`GizmoConfigGroup`] associated with [`GizmoConfigGroup`] `T`
- [`get_config`](#get_config) - Returns Some([`GizmoConfig`] and [`GizmoConfigGroup`] associated with [`GizmoConfigGroup`] `T` if they exist,
- [`get_config_mut`](#get_config_mut) - Returns mutable Some([`GizmoConfig`] and [`GizmoConfigGroup`]) associated with [`GizmoConfigGroup`] `T` if they exist,

---

## bevy_gizmos::config::GizmoConfigStore::config

*Function*

Returns [`GizmoConfig`] and [`GizmoConfigGroup`] associated with [`GizmoConfigGroup`] `T`

# Panics
If the config does not exist for [`GizmoConfigGroup`] `T`

For a non-panicking version, see [`get_config`].

[`get_config`]: Self::get_config

```rust
fn config<T>(self: &Self) -> (&GizmoConfig, &T)
```



## bevy_gizmos::config::GizmoConfigStore::config_mut

*Function*

Returns mutable [`GizmoConfig`] and [`GizmoConfigGroup`] associated with [`GizmoConfigGroup`] `T`

# Panics
If the config does not exist for [`GizmoConfigGroup`] `T`

For a non-panicking version, see [`get_config_mut`].

[`get_config_mut`]: Self::get_config_mut

```rust
fn config_mut<T>(self: & mut Self) -> (& mut GizmoConfig, & mut T)
```



## bevy_gizmos::config::GizmoConfigStore::get_config

*Function*

Returns Some([`GizmoConfig`] and [`GizmoConfigGroup`] associated with [`GizmoConfigGroup`] `T` if they exist,
else None.

If the configs will always be present, use [`config`].

[`config`]: Self::config

```rust
fn get_config<T>(self: &Self) -> Option<(&GizmoConfig, &T)>
```



## bevy_gizmos::config::GizmoConfigStore::get_config_mut

*Function*

Returns mutable Some([`GizmoConfig`] and [`GizmoConfigGroup`]) associated with [`GizmoConfigGroup`] `T` if they exist,
else None

If the configs will always be present, use [`config_mut`].

[`config_mut`]: Self::config_mut

```rust
fn get_config_mut<T>(self: & mut Self) -> Option<(& mut GizmoConfig, & mut T)>
```



