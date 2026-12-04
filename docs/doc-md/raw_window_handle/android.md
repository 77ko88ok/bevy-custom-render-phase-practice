**raw_window_handle > android**

# Module: android

## Contents

**Structs**

- [`AndroidDisplayHandle`](#androiddisplayhandle) - Raw display handle for Android.
- [`AndroidNdkWindowHandle`](#androidndkwindowhandle) - Raw window handle for Android NDK.

---

## raw_window_handle::android::AndroidDisplayHandle

*Struct*

Raw display handle for Android.

**Methods:**

- `fn new() -> Self` - Create a new empty display handle.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## raw_window_handle::android::AndroidNdkWindowHandle

*Struct*

Raw window handle for Android NDK.

**Fields:**
- `a_native_window: core::ptr::NonNull<core::ffi::c_void>` - A pointer to an `ANativeWindow`.

**Methods:**

- `fn new(a_native_window: NonNull<c_void>) -> Self` - Create a new handle to an `ANativeWindow`.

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



