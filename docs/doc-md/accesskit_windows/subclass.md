**accesskit_windows > subclass**

# Module: subclass

## Contents

**Structs**

- [`SubclassingAdapter`](#subclassingadapter) - Uses [Win32 subclassing] to handle `WM_GETOBJECT` messages on a window

---

## accesskit_windows::subclass::SubclassingAdapter

*Struct*

Uses [Win32 subclassing] to handle `WM_GETOBJECT` messages on a window
that provides no other way of adding custom message handlers.

[Win32 subclassing]: https://docs.microsoft.com/en-us/windows/win32/controls/subclassing-overview

**Tuple Struct**: `()`

**Methods:**

- `fn new<impl 'static + ActivationHandler, impl 'static + ActionHandler + Send>(hwnd: HWND, activation_handler: impl Trait, action_handler: impl Trait) -> Self` - Creates a new Windows platform adapter using window subclassing.
- `fn update_if_active<impl FnOnce() -> TreeUpdate>(self: & mut Self, update_factory: impl Trait) -> Option<QueuedEvents>` - If and only if the tree has been initialized, call the provided function

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



