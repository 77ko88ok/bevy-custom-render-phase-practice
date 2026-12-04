**raw_window_handle > redox**

# Module: redox

## Contents

**Structs**

- [`OrbitalDisplayHandle`](#orbitaldisplayhandle) - Raw display handle for the Redox operating system.
- [`OrbitalWindowHandle`](#orbitalwindowhandle) - Raw window handle for the Redox operating system.

---

## raw_window_handle::redox::OrbitalDisplayHandle

*Struct*

Raw display handle for the Redox operating system.

**Methods:**

- `fn new() -> Self` - Create a new empty display handle.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## raw_window_handle::redox::OrbitalWindowHandle

*Struct*

Raw window handle for the Redox operating system.

**Fields:**
- `window: core::ptr::NonNull<core::ffi::c_void>` - A pointer to an orbclient window.

**Methods:**

- `fn new(window: NonNull<c_void>) -> Self` - Create a new handle to a window.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



