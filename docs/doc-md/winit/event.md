**winit > event**

# Module: event

## Contents

**Structs**

- [`DeviceId`](#deviceid) - Identifier of an input device.
- [`InnerSizeWriter`](#innersizewriter) - Handle to synchronously change the size of the window from the
- [`KeyEvent`](#keyevent) - Describes a keyboard input targeting a window.
- [`Modifiers`](#modifiers) - Describes keyboard modifiers event.
- [`RawKeyEvent`](#rawkeyevent) - Describes a keyboard input as a raw device event.
- [`Touch`](#touch) - Represents a touch event

**Enums**

- [`DeviceEvent`](#deviceevent) - Represents raw hardware events that are not associated with any particular window.
- [`ElementState`](#elementstate) - Describes the input state of a key.
- [`Event`](#event) - Describes a generic event.
- [`Force`](#force) - Describes the force of a touch event
- [`Ime`](#ime) - Describes [input method](https://en.wikipedia.org/wiki/Input_method) events.
- [`MouseButton`](#mousebutton) - Describes a button of a mouse controller.
- [`MouseScrollDelta`](#mousescrolldelta) - Describes a difference in the mouse scroll wheel state.
- [`StartCause`](#startcause) - Describes the reason the event loop is resuming.
- [`TouchPhase`](#touchphase) - Describes touch-screen input state.
- [`WindowEvent`](#windowevent) - Describes an event from a [`Window`].

**Type Aliases**

- [`AxisId`](#axisid) - Identifier for a specific analog axis on some device.
- [`ButtonId`](#buttonid) - Identifier for a specific button on some device.

---

## winit::event::AxisId

*Type Alias*: `u32`

Identifier for a specific analog axis on some device.



## winit::event::ButtonId

*Type Alias*: `u32`

Identifier for a specific button on some device.



## winit::event::DeviceEvent

*Enum*

Represents raw hardware events that are not associated with any particular window.

Useful for interactions that diverge significantly from a conventional 2D GUI, such as 3D camera
or first-person game controls. Many physical actions, such as mouse movement, can produce both
device and window events. Because window events typically arise from virtual devices
(corresponding to GUI cursors and keyboard focus) the device IDs may not match.

Note that these events are delivered regardless of input focus.

**Variants:**
- `Added`
- `Removed`
- `MouseMotion{ delta: (f64, f64) }` - Change in physical position of a pointing device.
- `MouseWheel{ delta: MouseScrollDelta }` - Physical scroll event
- `Motion{ axis: AxisId, value: f64 }` - Motion on some analog axis. This event will be reported for all arbitrary input devices
- `Button{ button: ButtonId, state: ElementState }`
- `Key(RawKeyEvent)`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::event::DeviceId

*Struct*

Identifier of an input device.

Whenever you receive an event arising from a particular input device, this event contains a
`DeviceId` which identifies its origin. Note that devices may be virtual (representing an
on-screen cursor and keyboard focus) or physical. Virtual devices typically aggregate inputs
from multiple physical devices.

**Tuple Struct**: `()`

**Methods:**

- `fn dummy() -> Self` - Returns a dummy id, useful for unit testing.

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
- **DeviceIdExtWindows**
  - `fn persistent_identifier(self: &Self) -> Option<String>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## winit::event::ElementState

*Enum*

Describes the input state of a key.

**Variants:**
- `Pressed`
- `Released`

**Methods:**

- `fn is_pressed(self: Self) -> bool` - True if `self == Pressed`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::event::Event

*Enum*

Describes a generic event.

See the module-level docs for more information on the event loop manages each event.

**Generic Parameters:**
- T

**Variants:**
- `NewEvents(StartCause)` - See [`ApplicationHandler::new_events`] for details.
- `WindowEvent{ window_id: crate::window::WindowId, event: WindowEvent }` - See [`ApplicationHandler::window_event`] for details.
- `DeviceEvent{ device_id: DeviceId, event: DeviceEvent }` - See [`ApplicationHandler::device_event`] for details.
- `UserEvent(T)` - See [`ApplicationHandler::user_event`] for details.
- `Suspended` - See [`ApplicationHandler::suspended`] for details.
- `Resumed` - See [`ApplicationHandler::resumed`] for details.
- `AboutToWait` - See [`ApplicationHandler::about_to_wait`] for details.
- `LoopExiting` - See [`ApplicationHandler::exiting`] for details.
- `MemoryWarning` - See [`ApplicationHandler::memory_warning`] for details.

**Methods:**

- `fn map_nonuser_event<U>(self: Self) -> Result<Event<U>, Event<T>>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::event::Force

*Enum*

Describes the force of a touch event

**Variants:**
- `Calibrated{ force: f64, max_possible_force: f64, altitude_angle: Option<f64> }` - On iOS, the force is calibrated so that the same number corresponds to
- `Normalized(f64)` - If the platform reports the force as normalized, we have no way of

**Methods:**

- `fn normalized(self: &Self) -> f64` - Returns the force normalized to the range between 0.0 and 1.0 inclusive.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::event::Ime

*Enum*

Describes [input method](https://en.wikipedia.org/wiki/Input_method) events.

This is also called a "composition event".

Most keypresses using a latin-like keyboard layout simply generate a
[`WindowEvent::KeyboardInput`]. However, one couldn't possibly have a key for every single
unicode character that the user might want to type
- so the solution operating systems employ is to allow the user to type these using _a sequence
  of keypresses_ instead.

A prominent example of this is accents - many keyboard layouts allow you to first click the
"accent key", and then the character you want to apply the accent to. In this case, some
platforms will generate the following event sequence:

```ignore
// Press "`" key
Ime::Preedit("`", Some((0, 0)))
// Press "E" key
Ime::Preedit("", None) // Synthetic event generated by winit to clear preedit.
Ime::Commit("é")
```

Additionally, certain input devices are configured to display a candidate box that allow the
user to select the desired character interactively. (To properly position this box, you must use
[`Window::set_ime_cursor_area`].)

An example of a keyboard layout which uses candidate boxes is pinyin. On a latin keyboard the
following event sequence could be obtained:

```ignore
// Press "A" key
Ime::Preedit("a", Some((1, 1)))
// Press "B" key
Ime::Preedit("a b", Some((3, 3)))
// Press left arrow key
Ime::Preedit("a b", Some((1, 1)))
// Press space key
Ime::Preedit("啊b", Some((3, 3)))
// Press space key
Ime::Preedit("", None) // Synthetic event generated by winit to clear preedit.
Ime::Commit("啊不")
```

**Variants:**
- `Enabled` - Notifies when the IME was enabled.
- `Preedit(String, Option<(usize, usize)>)` - Notifies when a new composing text should be set at the cursor position.
- `Commit(String)` - Notifies when text should be inserted into the editor widget.
- `Disabled` - Notifies when the IME was disabled.

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## winit::event::InnerSizeWriter

*Struct*

Handle to synchronously change the size of the window from the
[`WindowEvent`].

**Methods:**

- `fn request_inner_size(self: & mut Self, new_inner_size: PhysicalSize<u32>) -> Result<(), ExternalError>` - Try to request inner size which will be set synchronously on the window.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::event::KeyEvent

*Struct*

Describes a keyboard input targeting a window.

**Fields:**
- `physical_key: keyboard::PhysicalKey` - Represents the position of a key independent of the currently active layout.
- `logical_key: keyboard::Key` - This value is affected by all modifiers except <kbd>Ctrl</kbd>.
- `text: Option<smol_str::SmolStr>` - Contains the text produced by this keypress.
- `location: keyboard::KeyLocation` - Contains the location of this key on the keyboard.
- `state: ElementState` - Whether the key is being pressed or released.
- `repeat: bool` - Whether or not this key is a key repeat event.

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **KeyEventExtModifierSupplement**
  - `fn text_with_all_modifiers(self: &Self) -> Option<&str>`
  - `fn key_without_modifiers(self: &Self) -> Key`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::event::Modifiers

*Struct*

Describes keyboard modifiers event.

**Methods:**

- `fn state(self: &Self) -> ModifiersState` - The state of the modifiers.
- `fn lshift_state(self: &Self) -> ModifiersKeyState` - The state of the left shift key.
- `fn rshift_state(self: &Self) -> ModifiersKeyState` - The state of the right shift key.
- `fn lalt_state(self: &Self) -> ModifiersKeyState` - The state of the left alt key.
- `fn ralt_state(self: &Self) -> ModifiersKeyState` - The state of the right alt key.
- `fn lcontrol_state(self: &Self) -> ModifiersKeyState` - The state of the left control key.
- `fn rcontrol_state(self: &Self) -> ModifiersKeyState` - The state of the right control key.
- `fn lsuper_state(self: &Self) -> ModifiersKeyState` - The state of the left super key.
- `fn rsuper_state(self: &Self) -> ModifiersKeyState` - The state of the right super key.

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
- **From**
  - `fn from(value: ModifiersState) -> Self`



## winit::event::MouseButton

*Enum*

Describes a button of a mouse controller.

## Platform-specific

**macOS:** `Back` and `Forward` might not work with all hardware.
**Orbital:** `Back` and `Forward` are unsupported due to orbital not supporting them.

**Variants:**
- `Left`
- `Right`
- `Middle`
- `Back`
- `Forward`
- `Other(u16)`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::event::MouseScrollDelta

*Enum*

Describes a difference in the mouse scroll wheel state.

**Variants:**
- `LineDelta(f32, f32)` - Amount in lines or rows to scroll in the horizontal
- `PixelDelta(crate::dpi::PhysicalPosition<f64>)` - Amount in pixels to scroll in the horizontal and

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## winit::event::RawKeyEvent

*Struct*

Describes a keyboard input as a raw device event.

Note that holding down a key may produce repeated `RawKeyEvent`s. The
operating system doesn't provide information whether such an event is a
repeat or the initial keypress. An application may emulate this by, for
example keeping a Map/Set of pressed keys and determining whether a keypress
corresponds to an already pressed key.

**Fields:**
- `physical_key: keyboard::PhysicalKey`
- `state: ElementState`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## winit::event::StartCause

*Enum*

Describes the reason the event loop is resuming.

**Variants:**
- `ResumeTimeReached{ start: std::time::Instant, requested_resume: std::time::Instant }` - Sent if the time specified by [`ControlFlow::WaitUntil`] has been reached. Contains the
- `WaitCancelled{ start: std::time::Instant, requested_resume: Option<std::time::Instant> }` - Sent if the OS has new events to send to the window, after a wait was requested. Contains
- `Poll` - Sent if the event loop is being resumed after the loop's control flow was set to
- `Init` - Sent once, immediately after `run` is called. Indicates that the loop was just initialized.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## winit::event::Touch

*Struct*

Represents a touch event

Every time the user touches the screen, a new [`TouchPhase::Started`] event with an unique
identifier for the finger is generated. When the finger is lifted, an [`TouchPhase::Ended`]
event is generated with the same finger id.

After a `Started` event has been emitted, there may be zero or more `Move`
events when the finger is moved or the touch pressure changes.

The finger id may be reused by the system after an `Ended` event. The user
should assume that a new `Started` event received with the same id has nothing
to do with the old finger and is a new finger.

A [`TouchPhase::Cancelled`] event is emitted when the system has canceled tracking this
touch, such as when the window loses focus, or on iOS if the user moves the
device against their face.

## Platform-specific

- **Web:** Doesn't take into account CSS [`border`], [`padding`], or [`transform`].
- **macOS:** Unsupported.

[`border`]: https://developer.mozilla.org/en-US/docs/Web/CSS/border
[`padding`]: https://developer.mozilla.org/en-US/docs/Web/CSS/padding
[`transform`]: https://developer.mozilla.org/en-US/docs/Web/CSS/transform

**Fields:**
- `device_id: DeviceId`
- `phase: TouchPhase`
- `location: crate::dpi::PhysicalPosition<f64>`
- `force: Option<Force>` - Describes how hard the screen was pressed. May be `None` if the platform
- `id: u64` - Unique identifier of a finger.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## winit::event::TouchPhase

*Enum*

Describes touch-screen input state.

**Variants:**
- `Started`
- `Moved`
- `Ended`
- `Cancelled`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::event::WindowEvent

*Enum*

Describes an event from a [`Window`].

**Variants:**
- `ActivationTokenDone{ serial: crate::event_loop::AsyncRequestSerial, token: crate::window::ActivationToken }` - The activation token was delivered back and now could be used.
- `Resized(crate::dpi::PhysicalSize<u32>)` - The size of the window has changed. Contains the client area's new dimensions.
- `Moved(crate::dpi::PhysicalPosition<i32>)` - The position of the window has changed. Contains the window's new position.
- `CloseRequested` - The window has been requested to close.
- `Destroyed` - The window has been destroyed.
- `DroppedFile(std::path::PathBuf)` - A file has been dropped into the window.
- `HoveredFile(std::path::PathBuf)` - A file is being hovered over the window.
- `HoveredFileCancelled` - A file was hovered, but has exited the window.
- `Focused(bool)` - The window gained or lost focus.
- `KeyboardInput{ device_id: DeviceId, event: KeyEvent, is_synthetic: bool }` - An event from the keyboard has been received.
- `ModifiersChanged(Modifiers)` - The keyboard modifiers have changed.
- `Ime(Ime)` - An event from an input method.
- `CursorMoved{ device_id: DeviceId, position: crate::dpi::PhysicalPosition<f64> }` - The cursor has moved on the window.
- `CursorEntered{ device_id: DeviceId }` - The cursor has entered the window.
- `CursorLeft{ device_id: DeviceId }` - The cursor has left the window.
- `MouseWheel{ device_id: DeviceId, delta: MouseScrollDelta, phase: TouchPhase }` - A mouse wheel movement or touchpad scroll occurred.
- `MouseInput{ device_id: DeviceId, state: ElementState, button: MouseButton }` - An mouse button press has been received.
- `PinchGesture{ device_id: DeviceId, delta: f64, phase: TouchPhase }` - Two-finger pinch gesture, often used for magnification.
- `PanGesture{ device_id: DeviceId, delta: crate::dpi::PhysicalPosition<f32>, phase: TouchPhase }` - N-finger pan gesture
- `DoubleTapGesture{ device_id: DeviceId }` - Double tap gesture.
- `RotationGesture{ device_id: DeviceId, delta: f32, phase: TouchPhase }` - Two-finger rotation gesture.
- `TouchpadPressure{ device_id: DeviceId, pressure: f32, stage: i64 }` - Touchpad pressure event.
- `AxisMotion{ device_id: DeviceId, axis: AxisId, value: f64 }` - Motion on some analog axis. May report data redundant to other, more specific events.
- `Touch(Touch)` - Touch event has been received
- `ScaleFactorChanged{ scale_factor: f64, inner_size_writer: InnerSizeWriter }` - The window's scale factor has changed.
- `ThemeChanged(crate::window::Theme)` - The system window theme has changed.
- `Occluded(bool)` - The window has been occluded (completely hidden from view).
- `RedrawRequested` - Emitted when a window should be redrawn.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



