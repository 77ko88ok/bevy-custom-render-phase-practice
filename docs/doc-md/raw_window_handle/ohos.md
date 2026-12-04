**raw_window_handle > ohos**

# Module: ohos

## Contents

**Structs**

- [`OhosDisplayHandle`](#ohosdisplayhandle) - Raw display handle for OpenHarmony.
- [`OhosNdkWindowHandle`](#ohosndkwindowhandle) - Raw window handle for Ohos NDK.

---

## raw_window_handle::ohos::OhosDisplayHandle

*Struct*

Raw display handle for OpenHarmony.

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



## raw_window_handle::ohos::OhosNdkWindowHandle

*Struct*

Raw window handle for Ohos NDK.

**Fields:**
- `native_window: core::ptr::NonNull<core::ffi::c_void>`

**Methods:**

- `fn new(native_window: NonNull<c_void>) -> Self` - Create a new handle to an [`OHNativeWindow`] on OpenHarmony.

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



