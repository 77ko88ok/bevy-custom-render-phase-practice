**windows_core > com_object > ComObject**

# Module: com_object::ComObject

## Contents

**Functions**

- [`as_interface`](#as_interface) - Gets a borrowed reference to an interface that is implemented by `T`.
- [`to_interface`](#to_interface) - Gets an owned (counted) reference to an interface that is implemented by this [`ComObject`].

---

## windows_core::com_object::ComObject::as_interface

*Function*

Gets a borrowed reference to an interface that is implemented by `T`.

The returned reference does not have an additional reference count.
You can AddRef it by calling [`InterfaceRef::to_owned`].

```rust
fn as_interface<I>(self: &Self) -> InterfaceRef<I>
```



## windows_core::com_object::ComObject::to_interface

*Function*

Gets an owned (counted) reference to an interface that is implemented by this [`ComObject`].

```rust
fn to_interface<I>(self: &Self) -> I
```



