**raw_window_handle > haiku**

# Module: haiku

## Contents

**Structs**

- [`HaikuDisplayHandle`](#haikudisplayhandle) - Raw display handle for Haiku.
- [`HaikuWindowHandle`](#haikuwindowhandle) - Raw window handle for Haiku.

---

## raw_window_handle::haiku::HaikuDisplayHandle

*Struct*

Raw display handle for Haiku.

**Methods:**

- `fn new() -> Self` - Create a new empty display handle.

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



## raw_window_handle::haiku::HaikuWindowHandle

*Struct*

Raw window handle for Haiku.

**Fields:**
- `b_window: core::ptr::NonNull<core::ffi::c_void>` - A pointer to a BWindow object
- `b_direct_window: Option<core::ptr::NonNull<core::ffi::c_void>>` - A pointer to a BDirectWindow object that might be null

**Methods:**

- `fn new(b_window: NonNull<c_void>) -> Self` - Create a new handle to a window.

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



