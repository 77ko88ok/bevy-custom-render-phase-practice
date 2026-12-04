**raw_window_handle > appkit**

# Module: appkit

## Contents

**Structs**

- [`AppKitDisplayHandle`](#appkitdisplayhandle) - Raw display handle for AppKit.
- [`AppKitWindowHandle`](#appkitwindowhandle) - Raw window handle for AppKit.

---

## raw_window_handle::appkit::AppKitDisplayHandle

*Struct*

Raw display handle for AppKit.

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



## raw_window_handle::appkit::AppKitWindowHandle

*Struct*

Raw window handle for AppKit.

Note that `NSView` can only be accessed from the main thread of the
application. This struct is `!Send` and `!Sync` to help with ensuring
that.

# Example

Getting the view from a [`WindowHandle`][crate::WindowHandle].

```no_run
# fn inner() {
#![cfg(target_os = "macos")]
# #[cfg(requires_objc2)]
use objc2_app_kit::NSView;
# #[cfg(requires_objc2)]
use objc2_foundation::is_main_thread;
# #[cfg(requires_objc2)]
use objc2::rc::Id;
use raw_window_handle::{WindowHandle, RawWindowHandle};

let handle: WindowHandle<'_>; // Get the window handle from somewhere else
# handle = unimplemented!();
match handle.as_raw() {
    # #[cfg(requires_objc2)]
    RawWindowHandle::AppKit(handle) => {
        assert!(is_main_thread(), "can only access AppKit handles on the main thread");
        let ns_view = handle.ns_view.as_ptr();
        // SAFETY: The pointer came from `WindowHandle`, which ensures
        // that the `AppKitWindowHandle` contains a valid pointer to an
        // `NSView`.
        // Unwrap is fine, since the pointer came from `NonNull`.
        let ns_view: Id<NSView> = unsafe { Id::retain(ns_view.cast()) }.unwrap();
        // Do something with the NSView here, like getting the `NSWindow`
        let ns_window = ns_view.window().expect("view was not installed in a window");
    }
    handle => unreachable!("unknown handle {handle:?} for platform"),
}
# }
```

**Fields:**
- `ns_view: core::ptr::NonNull<core::ffi::c_void>` - A pointer to an `NSView` object.

**Methods:**

- `fn new(ns_view: NonNull<c_void>) -> Self` - Create a new handle to a view.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



