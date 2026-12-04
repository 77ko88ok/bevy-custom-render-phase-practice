**bevy_ecs > world > filtered_resource > FilteredResourcesMut**

# Module: world::filtered_resource::FilteredResourcesMut

## Contents

**Functions**

- [`get`](#get) - Gets a reference to the resource of the given type if it exists and the `FilteredResources` has access to it.
- [`get_mut`](#get_mut) - Gets a mutable reference to the resource of the given type if it exists and the `FilteredResources` has access to it.

---

## bevy_ecs::world::filtered_resource::FilteredResourcesMut::get

*Function*

Gets a reference to the resource of the given type if it exists and the `FilteredResources` has access to it.

```rust
fn get<R>(self: &Self) -> Result<Ref<R>, ResourceFetchError>
```



## bevy_ecs::world::filtered_resource::FilteredResourcesMut::get_mut

*Function*

Gets a mutable reference to the resource of the given type if it exists and the `FilteredResources` has access to it.

```rust
fn get_mut<R>(self: & mut Self) -> Result<Mut<R>, ResourceFetchError>
```



