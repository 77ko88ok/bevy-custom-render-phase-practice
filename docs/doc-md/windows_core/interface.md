**windows_core > interface**

# Module: interface

## Contents

**Structs**

- [`InterfaceRef`](#interfaceref) - This has the same memory representation as `IFoo`, but represents a borrowed interface pointer.

**Traits**

- [`Interface`](#interface) - Provides low-level access to an interface vtable.

---

## windows_core::interface::Interface

*Trait*

Provides low-level access to an interface vtable.

This trait is automatically implemented by the generated bindings and should not be
implemented manually.

# Safety

**Methods:**

- `IID`: The `GUID` associated with the interface.
- `as_raw`: Returns the raw COM interface pointer. The resulting pointer continues to be owned by the `Interface` implementation.
- `into_raw`: Returns the raw COM interface pointer and releases ownership. It the caller's responsibility to release the COM interface pointer.
- `from_raw`: Creates an `Interface` by taking ownership of the `raw` COM interface pointer.
- `from_raw_borrowed`: Creates an `Interface` that is valid so long as the `raw` COM interface pointer is valid.
- `cast`: Attempts to cast the current interface to another interface using `QueryInterface`.
- `cast_to_any`: This casts the given COM interface to [`&dyn Any`].
- `is_object`: Returns `true` if the given COM interface refers to an implementation of `T`.
- `cast_object_ref`: This casts the given COM interface to [`&dyn Any`]. It returns a reference to the "outer"
- `cast_object`: This casts the given COM interface to [`&dyn Any`]. It returns a reference to the "outer"
- `downgrade`: Attempts to create a [`Weak`] reference to this object.
- `query`: Call `QueryInterface` on this interface
- `to_ref`: Creates an `InterfaceRef` for this reference. The `InterfaceRef` tracks lifetimes statically,



## windows_core::interface::InterfaceRef

*Struct*

This has the same memory representation as `IFoo`, but represents a borrowed interface pointer.

This type has no `Drop` impl; it does not AddRef/Release the given interface. However, because
it has a lifetime parameter, it always represents a non-null pointer to an interface.

**Generic Parameters:**
- 'a
- I

**Tuple Struct**: `()`

**Methods:**

- `fn from_raw(ptr: NonNull<c_void>) -> Self` - Creates an `InterfaceRef` from a raw pointer. _This is extremely dangerous, since there
- `fn from_interface(interface: &I) -> Self` - Creates an `InterfaceRef` from an interface reference. This safely associates the lifetime
- `fn to_owned(self: Self) -> I` - Calls AddRef on the underlying COM interface and returns an "owned" (counted) reference.

**Traits:** Copy, Param

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &I`
- **From**
  - `fn from(interface: &'a I) -> Self`



