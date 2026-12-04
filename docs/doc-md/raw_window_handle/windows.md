**raw_window_handle > windows**

# Module: windows

## Contents

**Structs**

- [`Win32WindowHandle`](#win32windowhandle) - Raw window handle for Win32.
- [`WinRtWindowHandle`](#winrtwindowhandle) - Raw window handle for WinRT.
- [`WindowsDisplayHandle`](#windowsdisplayhandle) - Raw display handle for Windows.

---

## raw_window_handle::windows::Win32WindowHandle

*Struct*

Raw window handle for Win32.

**Fields:**
- `hwnd: core::num::NonZeroIsize` - A Win32 `HWND` handle.
- `hinstance: Option<core::num::NonZeroIsize>` - The `GWLP_HINSTANCE` associated with this type's `HWND`.

**Methods:**

- `fn new(hwnd: NonZeroIsize) -> Self` - Create a new handle to a window.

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



## raw_window_handle::windows::WinRtWindowHandle

*Struct*

Raw window handle for WinRT.

**Fields:**
- `core_window: core::ptr::NonNull<core::ffi::c_void>` - A WinRT `CoreWindow` handle.

**Methods:**

- `fn new(core_window: NonNull<c_void>) -> Self` - Create a new handle to a window.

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



## raw_window_handle::windows::WindowsDisplayHandle

*Struct*

Raw display handle for Windows.

It can be used regardless of Windows window backend.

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



