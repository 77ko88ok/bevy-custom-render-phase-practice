**bevy_ecs > world > filtered_resource > FilteredResources**

# Module: world::filtered_resource::FilteredResources

## Contents

**Functions**

- [`get`](#get) - Gets a reference to the resource of the given type if it exists and the `FilteredResources` has access to it.

---

## bevy_ecs::world::filtered_resource::FilteredResources::get

*Function*

Gets a reference to the resource of the given type if it exists and the `FilteredResources` has access to it.

```rust
fn get<R>(self: &Self) -> Result<Ref<'w, R>, ResourceFetchError>
```



