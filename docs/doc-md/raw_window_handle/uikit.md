**raw_window_handle > uikit**

# Module: uikit

## Contents

**Structs**

- [`UiKitDisplayHandle`](#uikitdisplayhandle) - Raw display handle for UIKit.
- [`UiKitWindowHandle`](#uikitwindowhandle) - Raw window handle for UIKit.

---

## raw_window_handle::uikit::UiKitDisplayHandle

*Struct*

Raw display handle for UIKit.

**Methods:**

- `fn new() -> Self` - Create a new empty display handle.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## raw_window_handle::uikit::UiKitWindowHandle

*Struct*

Raw window handle for UIKit.

Note that `UIView` can only be accessed from the main thread of the
application. This struct is `!Send` and `!Sync` to help with ensuring
that.

# Example

Getting the view from a [`WindowHandle`][crate::WindowHandle].

```no_run
# fn inner() {
#![cfg(any(target_os = "ios", target_os = "tvos", target_os = "watchos", target_os = "xros"))]
# #[cfg(requires_objc2)]
use objc2_foundation::is_main_thread;
# #[cfg(requires_objc2)]
use objc2::rc::Id;
# #[cfg(requires_objc2)]
use objc2_ui_kit::UIView;
use raw_window_handle::{WindowHandle, RawWindowHandle};

let handle: WindowHandle<'_>; // Get the window handle from somewhere else
# handle = unimplemented!();
match handle.as_raw() {
    # #[cfg(requires_objc2)]
    RawWindowHandle::UIKit(handle) => {
        assert!(is_main_thread(), "can only access UIKit handles on the main thread");
        let ui_view = handle.ui_view.as_ptr();
        // SAFETY: The pointer came from `WindowHandle`, which ensures
        // that the `UiKitWindowHandle` contains a valid pointer to an
        // `UIView`.
        // Unwrap is fine, since the pointer came from `NonNull`.
        let ui_view: Id<UIView> = unsafe { Id::retain(ui_view.cast()) }.unwrap();
        // Do something with the UIView here.
    }
    handle => unreachable!("unknown handle {handle:?} for platform"),
}
# }
```

**Fields:**
- `ui_view: core::ptr::NonNull<core::ffi::c_void>` - A pointer to an `UIView` object.
- `ui_view_controller: Option<core::ptr::NonNull<core::ffi::c_void>>` - A pointer to an `UIViewController` object, if the view has one.

**Methods:**

- `fn new(ui_view: NonNull<c_void>) -> Self` - Create a new handle to a view.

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



