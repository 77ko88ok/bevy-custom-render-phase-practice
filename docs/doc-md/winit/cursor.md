**winit > cursor**

# Module: cursor

## Contents

**Structs**

- [`CustomCursor`](#customcursor) - Use a custom image as a cursor (mouse pointer).
- [`CustomCursorSource`](#customcursorsource) - Source for [`CustomCursor`].

**Enums**

- [`BadImage`](#badimage) - An error produced when using [`CustomCursor::from_rgba`] with invalid arguments.
- [`Cursor`](#cursor) - See [`Window::set_cursor()`][crate::window::Window::set_cursor] for more details.

**Constants**

- [`MAX_CURSOR_SIZE`](#max_cursor_size) - The maximum width and height for a cursor when using [`CustomCursor::from_rgba`].

---

## winit::cursor::BadImage

*Enum*

An error produced when using [`CustomCursor::from_rgba`] with invalid arguments.

**Variants:**
- `TooLarge{ width: u16, height: u16 }` - Produced when the image dimensions are larger than [`MAX_CURSOR_SIZE`]. This doesn't
- `ByteCountNotDivisibleBy4{ byte_count: usize }` - Produced when the length of the `rgba` argument isn't divisible by 4, thus `rgba` can't be
- `DimensionsVsPixelCount{ width: u16, height: u16, width_x_height: u64, pixel_count: u64 }` - Produced when the number of pixels (`rgba.len() / 4`) isn't equal to `width * height`.
- `HotspotOutOfBounds{ width: u16, height: u16, hotspot_x: u16, hotspot_y: u16 }` - Produced when the hotspot is outside the image bounds

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::cursor::Cursor

*Enum*

See [`Window::set_cursor()`][crate::window::Window::set_cursor] for more details.

**Variants:**
- `Icon(cursor_icon::CursorIcon)`
- `Custom(CustomCursor)`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(custom: CustomCursor) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(icon: CursorIcon) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::cursor::CustomCursor

*Struct*

Use a custom image as a cursor (mouse pointer).

Is guaranteed to be cheap to clone.

## Platform-specific

**Web**: Some browsers have limits on cursor sizes usually at 128x128.

# Example

```no_run
# use winit::event_loop::ActiveEventLoop;
# use winit::window::Window;
# fn scope(event_loop: &ActiveEventLoop, window: &Window) {
use winit::window::CustomCursor;

let w = 10;
let h = 10;
let rgba = vec![255; (w * h * 4) as usize];

#[cfg(not(target_family = "wasm"))]
let source = CustomCursor::from_rgba(rgba, w, h, w / 2, h / 2).unwrap();

#[cfg(target_family = "wasm")]
let source = {
    use winit::platform::web::CustomCursorExtWebSys;
    CustomCursor::from_url(String::from("http://localhost:3000/cursor.png"), 0, 0)
};

let custom_cursor = event_loop.create_custom_cursor(source);

window.set_cursor(custom_cursor.clone());
# }
```

**Methods:**

- `fn from_rgba<impl Into<Vec<u8>>>(rgba: impl Trait, width: u16, height: u16, hotspot_x: u16, hotspot_y: u16) -> Result<CustomCursorSource, BadImage>` - Creates a new cursor from an rgba buffer.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::cursor::CustomCursorSource

*Struct*

Source for [`CustomCursor`].

See [`CustomCursor`] for more details.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::cursor::MAX_CURSOR_SIZE

*Constant*: `u16`

The maximum width and height for a cursor when using [`CustomCursor::from_rgba`].



