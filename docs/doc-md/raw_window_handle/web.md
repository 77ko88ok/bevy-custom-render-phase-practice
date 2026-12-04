**raw_window_handle > web**

# Module: web

## Contents

**Structs**

- [`WebCanvasWindowHandle`](#webcanvaswindowhandle) - Raw window handle for a Web canvas registered via [`wasm-bindgen`].
- [`WebDisplayHandle`](#webdisplayhandle) - Raw display handle for the Web.
- [`WebOffscreenCanvasWindowHandle`](#weboffscreencanvaswindowhandle) - Raw window handle for a Web offscreen canvas registered via
- [`WebWindowHandle`](#webwindowhandle) - Raw window handle for the Web.

---

## raw_window_handle::web::WebCanvasWindowHandle

*Struct*

Raw window handle for a Web canvas registered via [`wasm-bindgen`].

[`wasm-bindgen`]: https://crates.io/crates/wasm-bindgen

**Fields:**
- `obj: core::ptr::NonNull<core::ffi::c_void>` - A pointer to the [`JsValue`] of an [`HtmlCanvasElement`].

**Methods:**

- `fn new(obj: NonNull<c_void>) -> Self` - Create a new handle from a pointer to [`HtmlCanvasElement`].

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



## raw_window_handle::web::WebDisplayHandle

*Struct*

Raw display handle for the Web.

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



## raw_window_handle::web::WebOffscreenCanvasWindowHandle

*Struct*

Raw window handle for a Web offscreen canvas registered via
[`wasm-bindgen`].

[`wasm-bindgen`]: https://crates.io/crates/wasm-bindgen

**Fields:**
- `obj: core::ptr::NonNull<core::ffi::c_void>` - A pointer to the [`JsValue`] of an [`OffscreenCanvas`].

**Methods:**

- `fn new(obj: NonNull<c_void>) -> Self` - Create a new handle from a pointer to an [`OffscreenCanvas`].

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



## raw_window_handle::web::WebWindowHandle

*Struct*

Raw window handle for the Web.

**Fields:**
- `id: u32` - An ID value inserted into the [data attributes] of the canvas element as '`raw-handle`'.

**Methods:**

- `fn new(id: u32) -> Self` - Create a new handle to a canvas element.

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



