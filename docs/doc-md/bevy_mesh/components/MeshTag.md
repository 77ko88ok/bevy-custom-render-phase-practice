**bevy_mesh > components > MeshTag**

# Module: components::MeshTag

## Contents

**Functions**

- [`type_is`](#type_is) - Returns true if the type ID is present and equal to the ID of the given
- [`with_type`](#with_type) - Creates a new [`MeshTag`] with the given value and type.

---

## bevy_mesh::components::MeshTag::type_is

*Function*

Returns true if the type ID is present and equal to the ID of the given
type.

`GpuComponentArrayBuffer` uses this to emit diagnostics if the component
array buffer logic overwrites a tag that might have been used for
application-specific purposes or for storing other components backed by
array buffers.

In debug mode, this always returns true.

```rust
fn type_is<T>(self: &Self) -> bool
```



## bevy_mesh::components::MeshTag::with_type

*Function*

Creates a new [`MeshTag`] with the given value and type.

In debug mode, the type is stored on the [`MeshTag`] component and used
for detecting accidental tag overwriting.

```rust
fn with_type<T>(value: u32) -> MeshTag
```



