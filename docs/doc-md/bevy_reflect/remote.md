**bevy_reflect > remote**

# Module: remote

## Contents

**Traits**

- [`ReflectRemote`](#reflectremote) - Marks a type as a [reflectable] wrapper for a remote type.

---

## bevy_reflect::remote::ReflectRemote

*Trait*

Marks a type as a [reflectable] wrapper for a remote type.

This allows types from external libraries (remote types) to be included in reflection.

The [`#[reflect_remote]`](crate::reflect_remote) attribute macro generates a
`#[repr(transparent)]` wrapper and an implementation of this trait. Its conversion methods
use the wrapper's transparent representation.

Manual implementations may use different representation and conversion behavior. The
associated `Remote` type identifies the remote type represented by this wrapper.

# Example

```
use bevy_reflect_derive::{reflect_remote, Reflect};

mod some_lib {
  pub struct TheirType {
    pub value: u32
  }
}

#[reflect_remote(some_lib::TheirType)]
struct MyType {
  pub value: u32
}

#[derive(Reflect)]
struct MyStruct {
  #[reflect(remote = MyType)]
  data: some_lib::TheirType,
}
```

[reflectable]: Reflect

**Methods:**

- `Remote`: The remote type this type represents via reflection.
- `as_remote`: Converts a reference of this wrapper to a reference of its remote type.
- `as_remote_mut`: Converts a mutable reference of this wrapper to a mutable reference of its remote type.
- `into_remote`: Converts this wrapper into its remote type.
- `as_wrapper`: Converts a reference of the remote type to a reference of this wrapper.
- `as_wrapper_mut`: Converts a mutable reference of the remote type to a mutable reference of this wrapper.
- `into_wrapper`: Converts the remote type into this wrapper.



