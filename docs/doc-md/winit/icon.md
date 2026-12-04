**winit > icon**

# Module: icon

## Contents

**Structs**

- [`Icon`](#icon) - An icon used for the window titlebar, taskbar, etc.

**Enums**

- [`BadIcon`](#badicon) - An error produced when using [`Icon::from_rgba`] with invalid arguments.

---

## winit::icon::BadIcon

*Enum*

An error produced when using [`Icon::from_rgba`] with invalid arguments.

**Variants:**
- `ByteCountNotDivisibleBy4{ byte_count: usize }` - Produced when the length of the `rgba` argument isn't divisible by 4, thus `rgba` can't be
- `DimensionsVsPixelCount{ width: u32, height: u32, width_x_height: usize, pixel_count: usize }` - Produced when the number of pixels (`rgba.len() / 4`) isn't equal to `width * height`.
- `OsError(io::Error)` - Produced when underlying OS functionality failed to create the icon

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::icon::Icon

*Struct*

An icon used for the window titlebar, taskbar, etc.

**Methods:**

- `fn from_rgba(rgba: Vec<u8>, width: u32, height: u32) -> Result<Self, BadIcon>` - Creates an icon from 32bpp RGBA data.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **IconExtWindows**
  - `fn from_path<P>(path: P, size: Option<PhysicalSize<u32>>) -> Result<Self, BadIcon>`
  - `fn from_resource(ordinal: u16, size: Option<PhysicalSize<u32>>) -> Result<Self, BadIcon>`
  - `fn from_resource_name(name: &str, size: Option<PhysicalSize<u32>>) -> Result<Self, BadIcon>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



