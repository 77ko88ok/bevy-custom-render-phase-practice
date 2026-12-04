**winit > platform > windows**

# Module: platform::windows

## Contents

**Structs**

- [`AnyThread`](#anythread) - A wrapper around a [`Window`] that ignores thread-specific window handle limitations.
- [`Color`](#color) - Describes a color used by Windows

**Enums**

- [`BackdropType`](#backdroptype) - Describes a system-drawn backdrop material of a window.
- [`CornerPreference`](#cornerpreference) - Describes how the corners of a window should look like.

**Traits**

- [`DeviceIdExtWindows`](#deviceidextwindows) - Additional methods on `DeviceId` that are specific to Windows.
- [`EventLoopBuilderExtWindows`](#eventloopbuilderextwindows) - Additional methods on `EventLoop` that are specific to Windows.
- [`IconExtWindows`](#iconextwindows) - Additional methods on `Icon` that are specific to Windows.
- [`MonitorHandleExtWindows`](#monitorhandleextwindows) - Additional methods on `MonitorHandle` that are specific to Windows.
- [`WindowAttributesExtWindows`](#windowattributesextwindows) - Additional methods on `WindowAttributes` that are specific to Windows.
- [`WindowBorrowExtWindows`](#windowborrowextwindows) - Additional methods for anything that dereference to [`Window`].
- [`WindowExtWindows`](#windowextwindows) - Additional methods on `Window` that are specific to Windows.

**Type Aliases**

- [`HMENU`](#hmenu) - Menu Handle type used by Win32 API
- [`HMONITOR`](#hmonitor) - Monitor Handle type used by Win32 API
- [`HWND`](#hwnd) - Window Handle type used by Win32 API

---

## winit::platform::windows::AnyThread

*Struct*

A wrapper around a [`Window`] that ignores thread-specific window handle limitations.

See [`WindowBorrowExtWindows::any_thread`] for more information.

**Generic Parameters:**
- W

**Tuple Struct**: `()`

**Methods:**

- `fn get_ref(self: &Self) -> &Window` - Get a reference to the inner window.
- `fn inner(self: &Self) -> &W` - Get a reference to the inner object.
- `fn into_inner(self: Self) -> W` - Unwrap and get the inner window.

**Trait Implementations:**

- **HasWindowHandle**
  - `fn window_handle(self: &Self) -> Result<rwh_06::WindowHandle, rwh_06::HandleError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Window`
- **Borrow**
  - `fn borrow(self: &Self) -> &Window`



## winit::platform::windows::BackdropType

*Enum*

Describes a system-drawn backdrop material of a window.

For a detailed explanation, see [`DWM_SYSTEMBACKDROP_TYPE docs`].

[`DWM_SYSTEMBACKDROP_TYPE docs`]: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type

**Variants:**
- `Auto` - Corresponds to `DWMSBT_AUTO`.
- `None` - Corresponds to `DWMSBT_NONE`.
- `MainWindow` - Corresponds to `DWMSBT_MAINWINDOW`.
- `TransientWindow` - Corresponds to `DWMSBT_TRANSIENTWINDOW`.
- `TabbedWindow` - Corresponds to `DWMSBT_TABBEDWINDOW`.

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
- **Default**
  - `fn default() -> Self`



## winit::platform::windows::Color

*Struct*

Describes a color used by Windows

**Tuple Struct**: `()`

**Methods:**

- `fn from_rgb(r: u8, g: u8, b: u8) -> Self` - Create a new color from the given RGB values

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::platform::windows::CornerPreference

*Enum*

Describes how the corners of a window should look like.

For a detailed explanation, see [`DWM_WINDOW_CORNER_PREFERENCE docs`].

[`DWM_WINDOW_CORNER_PREFERENCE docs`]: https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_window_corner_preference

**Variants:**
- `Default` - Corresponds to `DWMWCP_DEFAULT`.
- `DoNotRound` - Corresponds to `DWMWCP_DONOTROUND`.
- `Round` - Corresponds to `DWMWCP_ROUND`.
- `RoundSmall` - Corresponds to `DWMWCP_ROUNDSMALL`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## winit::platform::windows::DeviceIdExtWindows

*Trait*

Additional methods on `DeviceId` that are specific to Windows.

**Methods:**

- `persistent_identifier`: Returns an identifier that persistently refers to this specific device.



## winit::platform::windows::EventLoopBuilderExtWindows

*Trait*

Additional methods on `EventLoop` that are specific to Windows.

**Methods:**

- `with_any_thread`: Whether to allow the event loop to be created off of the main thread.
- `with_dpi_aware`: Whether to enable process-wide DPI awareness.
- `with_msg_hook`: A callback to be executed before dispatching a win32 message to the window procedure.



## winit::platform::windows::HMENU

*Type Alias*: `isize`

Menu Handle type used by Win32 API



## winit::platform::windows::HMONITOR

*Type Alias*: `isize`

Monitor Handle type used by Win32 API



## winit::platform::windows::HWND

*Type Alias*: `isize`

Window Handle type used by Win32 API



## winit::platform::windows::IconExtWindows

*Trait*

Additional methods on `Icon` that are specific to Windows.

Windows icons can be created from files, or from the [`embedded resources`](https://learn.microsoft.com/en-us/windows/win32/menurc/about-resource-files).

The `ICON` resource definition statement use the following syntax:
```rc
nameID ICON filename
```
`nameID` is a unique name or a 16-bit unsigned integer value identifying the resource,
`filename` is the name of the file that contains the resource.

More information about the `ICON` resource can be found at [`Microsoft Learn`](https://learn.microsoft.com/en-us/windows/win32/menurc/icon-resource) portal.

**Methods:**

- `from_path`: Create an icon from a file path.
- `from_resource`: Create an icon from a resource embedded in this executable or library by its ordinal id.
- `from_resource_name`: Create an icon from a resource embedded in this executable or library by its name.



## winit::platform::windows::MonitorHandleExtWindows

*Trait*

Additional methods on `MonitorHandle` that are specific to Windows.

**Methods:**

- `native_id`: Returns the name of the monitor adapter specific to the Win32 API.
- `hmonitor`: Returns the handle of the monitor - `HMONITOR`.



## winit::platform::windows::WindowAttributesExtWindows

*Trait*

Additional methods on `WindowAttributes` that are specific to Windows.

**Methods:**

- `with_owner_window`: Set an owner to the window to be created. Can be used to create a dialog box, for example.
- `with_menu`: Sets a menu on the window to be created.
- `with_taskbar_icon`: This sets `ICON_BIG`. A good ceiling here is 256x256.
- `with_no_redirection_bitmap`: This sets `WS_EX_NOREDIRECTIONBITMAP`.
- `with_drag_and_drop`: Enables or disables drag and drop support (enabled by default). Will interfere with other
- `with_skip_taskbar`: Whether show or hide the window icon in the taskbar.
- `with_class_name`: Customize the window class name.
- `with_undecorated_shadow`: Shows or hides the background drop shadow for undecorated windows.
- `with_system_backdrop`: Sets system-drawn backdrop type.
- `with_clip_children`: This sets or removes `WS_CLIPCHILDREN` style.
- `with_border_color`: Sets the color of the window border.
- `with_title_background_color`: Sets the background color of the title bar.
- `with_title_text_color`: Sets the color of the window title.
- `with_corner_preference`: Sets the preferred style of the window corners.



## winit::platform::windows::WindowBorrowExtWindows

*Trait*

Additional methods for anything that dereference to [`Window`].

[`Window`]: crate::window::Window

**Methods:**

- `any_thread`: Create an object that allows accessing the inner window handle in a thread-unsafe way.



## winit::platform::windows::WindowExtWindows

*Trait*

Additional methods on `Window` that are specific to Windows.

**Methods:**

- `set_enable`: Enables or disables mouse and keyboard input to the specified window.
- `set_taskbar_icon`: This sets `ICON_BIG`. A good ceiling here is 256x256.
- `set_skip_taskbar`: Whether to show or hide the window icon in the taskbar.
- `set_undecorated_shadow`: Shows or hides the background drop shadow for undecorated windows.
- `set_system_backdrop`: Sets system-drawn backdrop type.
- `set_border_color`: Sets the color of the window border.
- `set_title_background_color`: Sets the background color of the title bar.
- `set_title_text_color`: Sets the color of the window title.
- `set_corner_preference`: Sets the preferred style of the window corners.
- `window_handle_any_thread`: Get the raw window handle for this [`Window`] without checking for thread affinity.



