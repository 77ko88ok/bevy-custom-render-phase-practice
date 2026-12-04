**winit > window**

# Module: window

## Contents

**Structs**

- [`ActivationToken`](#activationtoken) - An opaque token used to activate the [`Window`].
- [`Window`](#window) - Represents a window.
- [`WindowAttributes`](#windowattributes) - Attributes used when creating a window.
- [`WindowButtons`](#windowbuttons)
- [`WindowId`](#windowid) - Identifier of a window. Unique for each window.

**Enums**

- [`CursorGrabMode`](#cursorgrabmode) - The behavior of cursor grabbing.
- [`Fullscreen`](#fullscreen) - Fullscreen modes.
- [`ImePurpose`](#imepurpose) - Generic IME purposes for use in [`Window::set_ime_purpose`].
- [`ResizeDirection`](#resizedirection) - Defines the orientation that a window resize will be performed.
- [`Theme`](#theme) - The theme variant to use.
- [`UserAttentionType`](#userattentiontype) - ## Platform-specific
- [`WindowLevel`](#windowlevel) - A window level groups windows with respect to their z-position.

---

## winit::window::ActivationToken

*Struct*

An opaque token used to activate the [`Window`].

[`Window`]: crate::window::Window

**Methods:**

- `fn from_raw(token: String) -> Self` - Make an [`ActivationToken`] from a string.
- `fn into_raw(self: Self) -> String` - Convert the token to its string representation to later pass via IPC.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::window::CursorGrabMode

*Enum*

The behavior of cursor grabbing.

Use this enum with [`Window::set_cursor_grab`] to grab the cursor.

**Variants:**
- `None` - No grabbing of the cursor is performed.
- `Confined` - The cursor is confined to the window area.
- `Locked` - The cursor is locked inside the window area to the certain position.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## winit::window::Fullscreen

*Enum*

Fullscreen modes.

**Variants:**
- `Exclusive(crate::monitor::VideoModeHandle)`
- `Borderless(Option<crate::monitor::MonitorHandle>)` - Providing `None` to `Borderless` will fullscreen on the current monitor.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::window::ImePurpose

*Enum*

Generic IME purposes for use in [`Window::set_ime_purpose`].

The purpose may improve UX by optimizing the IME for the specific use case,
if winit can express the purpose to the platform and the platform reacts accordingly.

## Platform-specific

- **iOS / Android / Web / Windows / X11 / macOS / Orbital:** Unsupported.

**Variants:**
- `Normal` - No special hints for the IME (default).
- `Password` - The IME is used for password input.
- `Terminal` - The IME is used to input into a terminal.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## winit::window::ResizeDirection

*Enum*

Defines the orientation that a window resize will be performed.

**Variants:**
- `East`
- `North`
- `NorthEast`
- `NorthWest`
- `South`
- `SouthEast`
- `SouthWest`
- `West`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## winit::window::Theme

*Enum*

The theme variant to use.

**Variants:**
- `Light` - Use the light variant.
- `Dark` - Use the dark variant.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## winit::window::UserAttentionType

*Enum*

## Platform-specific

- **X11:** Sets the WM's `XUrgencyHint`. No distinction between [`Critical`] and
  [`Informational`].

[`Critical`]: Self::Critical
[`Informational`]: Self::Informational

**Variants:**
- `Critical` - ## Platform-specific
- `Informational` - ## Platform-specific

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::window::Window

*Struct*

Represents a window.

The window is closed when dropped.

## Threading

This is `Send + Sync`, meaning that it can be freely used from other
threads.

However, some platforms (macOS, Web and iOS) only allow user interface
interactions on the main thread, so on those platforms, if you use the
window from a thread other than the main, the code is scheduled to run on
the main thread, and your thread may be blocked until that completes.

## Platform-specific

**Web:** The [`Window`], which is represented by a `HTMLElementCanvas`, can
not be closed by dropping the [`Window`].

**Methods:**

- `fn set_title(self: &Self, title: &str)` - Modifies the title of the window.
- `fn set_transparent(self: &Self, transparent: bool)` - Change the window transparency state.
- `fn set_blur(self: &Self, blur: bool)` - Change the window blur state.
- `fn set_visible(self: &Self, visible: bool)` - Modifies the window's visibility.
- `fn is_visible(self: &Self) -> Option<bool>` - Gets the window's current visibility state.
- `fn set_resizable(self: &Self, resizable: bool)` - Sets whether the window is resizable or not.
- `fn is_resizable(self: &Self) -> bool` - Gets the window's current resizable state.
- `fn set_enabled_buttons(self: &Self, buttons: WindowButtons)` - Sets the enabled window buttons.
- `fn enabled_buttons(self: &Self) -> WindowButtons` - Gets the enabled window buttons.
- `fn set_minimized(self: &Self, minimized: bool)` - Sets the window to minimized or back
- `fn is_minimized(self: &Self) -> Option<bool>` - Gets the window's current minimized state.
- `fn set_maximized(self: &Self, maximized: bool)` - Sets the window to maximized or back.
- `fn is_maximized(self: &Self) -> bool` - Gets the window's current maximized state.
- `fn set_fullscreen(self: &Self, fullscreen: Option<Fullscreen>)` - Sets the window to fullscreen or back.
- `fn fullscreen(self: &Self) -> Option<Fullscreen>` - Gets the window's current fullscreen state.
- `fn set_decorations(self: &Self, decorations: bool)` - Turn window decorations on or off.
- `fn is_decorated(self: &Self) -> bool` - Gets the window's current decorations state.
- `fn set_window_level(self: &Self, level: WindowLevel)` - Change the window level.
- `fn set_window_icon(self: &Self, window_icon: Option<Icon>)` - Sets the window icon.
- `fn set_ime_cursor_area<P, S>(self: &Self, position: P, size: S)` - Set the IME cursor editing area, where the `position` is the top left corner of that area
- `fn set_ime_allowed(self: &Self, allowed: bool)` - Sets whether the window should get IME events
- `fn set_ime_purpose(self: &Self, purpose: ImePurpose)` - Sets the IME purpose for the window using [`ImePurpose`].
- `fn focus_window(self: &Self)` - Brings the window to the front and sets input focus. Has no effect if the window is
- `fn has_focus(self: &Self) -> bool` - Gets whether the window has keyboard focus.
- `fn request_user_attention(self: &Self, request_type: Option<UserAttentionType>)` - Requests user attention to the window, this has no effect if the application
- `fn set_theme(self: &Self, theme: Option<Theme>)` - Set or override the window theme.
- `fn theme(self: &Self) -> Option<Theme>` - Returns the current window theme.
- `fn set_content_protected(self: &Self, protected: bool)` - Prevents the window contents from being captured by other apps.
- `fn title(self: &Self) -> String` - Gets the current title of the window.
- `fn inner_position(self: &Self) -> Result<PhysicalPosition<i32>, NotSupportedError>` - Returns the position of the top-left hand corner of the window's client area relative to the
- `fn outer_position(self: &Self) -> Result<PhysicalPosition<i32>, NotSupportedError>` - Returns the position of the top-left hand corner of the window relative to the
- `fn set_outer_position<P>(self: &Self, position: P)` - Modifies the position of the window.
- `fn inner_size(self: &Self) -> PhysicalSize<u32>` - Returns the physical size of the window's client area.
- `fn request_inner_size<S>(self: &Self, size: S) -> Option<PhysicalSize<u32>>` - Request the new size for the window.
- `fn outer_size(self: &Self) -> PhysicalSize<u32>` - Returns the physical size of the entire window.
- `fn set_min_inner_size<S>(self: &Self, min_size: Option<S>)` - Sets a minimum dimension size for the window.
- `fn set_max_inner_size<S>(self: &Self, max_size: Option<S>)` - Sets a maximum dimension size for the window.
- `fn resize_increments(self: &Self) -> Option<PhysicalSize<u32>>` - Returns window resize increments if any were set.
- `fn set_resize_increments<S>(self: &Self, increments: Option<S>)` - Sets window resize increments.
- `fn set_cursor<impl Into<Cursor>>(self: &Self, cursor: impl Trait)` - Modifies the cursor icon of the window.
- `fn set_cursor_icon(self: &Self, icon: CursorIcon)` - Deprecated! Use [`Window::set_cursor()`] instead.
- `fn set_cursor_position<P>(self: &Self, position: P) -> Result<(), ExternalError>` - Changes the position of the cursor in window coordinates.
- `fn set_cursor_grab(self: &Self, mode: CursorGrabMode) -> Result<(), ExternalError>` - Set grabbing [mode][CursorGrabMode] on the cursor preventing it from leaving the window.
- `fn set_cursor_visible(self: &Self, visible: bool)` - Modifies the cursor's visibility.
- `fn drag_window(self: &Self) -> Result<(), ExternalError>` - Moves the window with the left mouse button until the button is released.
- `fn drag_resize_window(self: &Self, direction: ResizeDirection) -> Result<(), ExternalError>` - Resizes the window with the left mouse button until the button is released.
- `fn show_window_menu<impl Into<Position>>(self: &Self, position: impl Trait)` - Show [window menu] at a specified position .
- `fn set_cursor_hittest(self: &Self, hittest: bool) -> Result<(), ExternalError>` - Modifies whether the window catches cursor events.
- `fn default_attributes() -> WindowAttributes` - Create a new [`WindowAttributes`] which allows modifying the window's attributes before
- `fn id(self: &Self) -> WindowId` - Returns an identifier unique to the window.
- `fn scale_factor(self: &Self) -> f64` - Returns the scale factor that can be used to map logical pixels to physical pixels, and
- `fn request_redraw(self: &Self)` - Queues a [`WindowEvent::RedrawRequested`] event to be emitted that aligns with the windowing
- `fn pre_present_notify(self: &Self)` - Notify the windowing system before presenting to the window.
- `fn reset_dead_keys(self: &Self)` - Reset the dead key state of the keyboard.
- `fn current_monitor(self: &Self) -> Option<MonitorHandle>` - Returns the monitor on which the window currently resides.
- `fn available_monitors(self: &Self) -> impl Trait` - Returns the list of all the monitors available on the system.
- `fn primary_monitor(self: &Self) -> Option<MonitorHandle>` - Returns the primary monitor of the system.

**Trait Implementations:**

- **HasDisplayHandle**
  - `fn display_handle(self: &Self) -> Result<rwh_06::DisplayHandle, rwh_06::HandleError>`
- **WindowExtWindows**
  - `fn set_enable(self: &Self, enabled: bool)`
  - `fn set_taskbar_icon(self: &Self, taskbar_icon: Option<Icon>)`
  - `fn set_skip_taskbar(self: &Self, skip: bool)`
  - `fn set_undecorated_shadow(self: &Self, shadow: bool)`
  - `fn set_system_backdrop(self: &Self, backdrop_type: BackdropType)`
  - `fn set_border_color(self: &Self, color: Option<Color>)`
  - `fn set_title_background_color(self: &Self, color: Option<Color>)`
  - `fn set_title_text_color(self: &Self, color: Color)`
  - `fn set_corner_preference(self: &Self, preference: CornerPreference)`
  - `fn window_handle_any_thread(self: &Self) -> Result<rwh_06::WindowHandle, rwh_06::HandleError>`
- **Debug**
  - `fn fmt(self: &Self, fmtr: & mut fmt::Formatter) -> fmt::Result`
- **HasWindowHandle**
  - `fn window_handle(self: &Self) -> Result<rwh_06::WindowHandle, rwh_06::HandleError>`
- **Drop**
  - `fn drop(self: & mut Self)` - This will close the [`Window`].



## winit::window::WindowAttributes

*Struct*

Attributes used when creating a window.

**Fields:**
- `inner_size: Option<crate::dpi::Size>`
- `min_inner_size: Option<crate::dpi::Size>`
- `max_inner_size: Option<crate::dpi::Size>`
- `position: Option<crate::dpi::Position>`
- `resizable: bool`
- `enabled_buttons: WindowButtons`
- `title: String`
- `maximized: bool`
- `visible: bool`
- `transparent: bool`
- `blur: bool`
- `decorations: bool`
- `window_icon: Option<Icon>`
- `preferred_theme: Option<Theme>`
- `resize_increments: Option<crate::dpi::Size>`
- `content_protected: bool`
- `window_level: WindowLevel`
- `active: bool`
- `cursor: Cursor`
- `fullscreen: Option<Fullscreen>`

**Methods:**

- `fn parent_window(self: &Self) -> Option<&rwh_06::RawWindowHandle>` - Get the parent window stored on the attributes.
- `fn with_inner_size<S>(self: Self, size: S) -> Self` - Requests the window to be of specific dimensions.
- `fn with_min_inner_size<S>(self: Self, min_size: S) -> Self` - Sets the minimum dimensions a window can have.
- `fn with_max_inner_size<S>(self: Self, max_size: S) -> Self` - Sets the maximum dimensions a window can have.
- `fn with_position<P>(self: Self, position: P) -> Self` - Sets a desired initial position for the window.
- `fn with_resizable(self: Self, resizable: bool) -> Self` - Sets whether the window is resizable or not.
- `fn with_enabled_buttons(self: Self, buttons: WindowButtons) -> Self` - Sets the enabled window buttons.
- `fn with_title<T>(self: Self, title: T) -> Self` - Sets the initial title of the window in the title bar.
- `fn with_fullscreen(self: Self, fullscreen: Option<Fullscreen>) -> Self` - Sets whether the window should be put into fullscreen upon creation.
- `fn with_maximized(self: Self, maximized: bool) -> Self` - Request that the window is maximized upon creation.
- `fn with_visible(self: Self, visible: bool) -> Self` - Sets whether the window will be initially visible or hidden.
- `fn with_transparent(self: Self, transparent: bool) -> Self` - Sets whether the background of the window should be transparent.
- `fn with_blur(self: Self, blur: bool) -> Self` - Sets whether the background of the window should be blurred by the system.
- `fn transparent(self: &Self) -> bool` - Get whether the window will support transparency.
- `fn with_decorations(self: Self, decorations: bool) -> Self` - Sets whether the window should have a border, a title bar, etc.
- `fn with_window_level(self: Self, level: WindowLevel) -> Self` - Sets the window level.
- `fn with_window_icon(self: Self, window_icon: Option<Icon>) -> Self` - Sets the window icon.
- `fn with_theme(self: Self, theme: Option<Theme>) -> Self` - Sets a specific theme for the window.
- `fn with_resize_increments<S>(self: Self, resize_increments: S) -> Self` - Build window with resize increments hint.
- `fn with_content_protected(self: Self, protected: bool) -> Self` - Prevents the window contents from being captured by other apps.
- `fn with_active(self: Self, active: bool) -> Self` - Whether the window will be initially focused or not.
- `fn with_cursor<impl Into<Cursor>>(self: Self, cursor: impl Trait) -> Self` - Modifies the cursor icon of the window.
- `fn with_parent_window(self: Self, parent_window: Option<rwh_06::RawWindowHandle>) -> Self` - Build window with parent window.
- `fn new() -> Self` - Initializes new attributes with default values.

**Trait Implementations:**

- **WindowAttributesExtWindows**
  - `fn with_owner_window(self: Self, parent: HWND) -> Self`
  - `fn with_menu(self: Self, menu: HMENU) -> Self`
  - `fn with_taskbar_icon(self: Self, taskbar_icon: Option<Icon>) -> Self`
  - `fn with_no_redirection_bitmap(self: Self, flag: bool) -> Self`
  - `fn with_drag_and_drop(self: Self, flag: bool) -> Self`
  - `fn with_skip_taskbar(self: Self, skip: bool) -> Self`
  - `fn with_class_name<S>(self: Self, class_name: S) -> Self`
  - `fn with_undecorated_shadow(self: Self, shadow: bool) -> Self`
  - `fn with_system_backdrop(self: Self, backdrop_type: BackdropType) -> Self`
  - `fn with_clip_children(self: Self, flag: bool) -> Self`
  - `fn with_border_color(self: Self, color: Option<Color>) -> Self`
  - `fn with_title_background_color(self: Self, color: Option<Color>) -> Self`
  - `fn with_title_text_color(self: Self, color: Color) -> Self`
  - `fn with_corner_preference(self: Self, corners: CornerPreference) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> WindowAttributes`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::window::WindowButtons

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<WindowButtons>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<WindowButtons>` - Yield a set of contained named flags values.

**Traits:** Eq, PublicFlags, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> WindowButtons`
  - `fn all_named() -> WindowButtons`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: WindowButtons) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## winit::window::WindowId

*Struct*

Identifier of a window. Unique for each window.

Can be obtained with [`window.id()`][`Window::id`].

Whenever you receive an event specific to a window, this event contains a `WindowId` which you
can then compare to the ids of your windows.

**Tuple Struct**: `()`

**Methods:**

- `fn dummy() -> Self` - Returns a dummy id, useful for unit testing.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, fmtr: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(raw_id: u64) -> Self`



## winit::window::WindowLevel

*Enum*

A window level groups windows with respect to their z-position.

The relative ordering between windows in different window levels is fixed.
The z-order of a window within the same window level may change dynamically on user interaction.

## Platform-specific

- **iOS / Android / Web / Wayland:** Unsupported.

**Variants:**
- `AlwaysOnBottom` - The window will always be below normal windows.
- `Normal` - The default.
- `AlwaysOnTop` - The window will always be on top of normal windows.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



