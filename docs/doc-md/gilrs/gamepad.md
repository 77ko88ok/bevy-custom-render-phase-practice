**gilrs > gamepad**

# Module: gamepad

## Contents

**Structs**

- [`ConnectedGamepadsIterator`](#connectedgamepadsiterator) - Iterator over all connected gamepads.
- [`Gamepad`](#gamepad) - Represents handle to game controller.
- [`GamepadId`](#gamepadid) - Gamepad ID.
- [`Gilrs`](#gilrs) - Main object responsible of managing gamepads.
- [`GilrsBuilder`](#gilrsbuilder) - Allow to create `Gilrs ` with customized behaviour.

**Enums**

- [`Error`](#error) - Error type which can be returned when creating `Gilrs`.
- [`MappingSource`](#mappingsource) - Source of gamepad mappings.

---

## gilrs::gamepad::ConnectedGamepadsIterator

*Struct*

Iterator over all connected gamepads.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<(GamepadId, Gamepad<'a>)>`



## gilrs::gamepad::Error

*Enum*

Error type which can be returned when creating `Gilrs`.

**Variants:**
- `NotImplemented(Gilrs)` - Gilrs does not support the current platform, but you can use dummy context from this error if
- `InvalidAxisToBtn` - Either `pressed ≤ released` or one of values is outside [0.0, 1.0] range.
- `Other(Box<dyn error::Error>)` - Platform specific error.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn error::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::gamepad::Gamepad

*Struct*

Represents handle to game controller.

Using this struct you can access cached gamepad state, information about gamepad such as name
or UUID and manage force feedback effects.

**Generic Parameters:**
- 'a

**Methods:**

- `fn name(self: &Self) -> &str` - Returns the mapping name if it exists otherwise returns the os provided name.
- `fn map_name(self: &Self) -> Option<&str>` - if `mapping_source()` is `SdlMappings` returns the name of the mapping used by the gamepad.
- `fn os_name(self: &Self) -> &str` - Returns the name of the gamepad supplied by the OS.
- `fn uuid(self: &Self) -> [u8; 16]` - Returns gamepad's UUID.
- `fn vendor_id(self: &Self) -> Option<u16>` - Returns the vendor ID, as assigned by the USB-IF, when available.
- `fn product_id(self: &Self) -> Option<u16>` - Returns the product ID, as assigned by the vendor, when available.
- `fn state(self: &Self) -> &GamepadState` - Returns cached gamepad state.
- `fn is_connected(self: &Self) -> bool` - Returns true if gamepad is connected.
- `fn is_pressed(self: &Self, btn: Button) -> bool` - Examines cached gamepad state to check if given button is pressed. Panics if `btn` is
- `fn value(self: &Self, axis: Axis) -> f32` - Examines cached gamepad state to check axis's value. Panics if `axis` is `Unknown`.
- `fn button_data(self: &Self, btn: Button) -> Option<&ButtonData>` - Returns button state and when it changed.
- `fn axis_data(self: &Self, axis: Axis) -> Option<&AxisData>` - Returns axis state and when it changed.
- `fn power_info(self: &Self) -> PowerInfo` - Returns device's power supply state. See [`PowerInfo`](enum.PowerInfo.html) for details.
- `fn mapping_source(self: &Self) -> MappingSource` - Returns source of gamepad mapping. Can be used to filter gamepads which do not provide
- `fn is_ff_supported(self: &Self) -> bool` - Returns true if force feedback is supported by device.
- `fn set_listener_position<Vec3>(self: &Self, position: Vec3) -> Result<(), FfError>` - Change gamepad position used by force feedback effects.
- `fn axis_or_btn_name(self: &Self, ec: Code) -> Option<AxisOrBtn>` - Returns `AxisOrBtn` mapped to `Code`.
- `fn button_code(self: &Self, btn: Button) -> Option<Code>` - Returns `Code` associated with `btn`.
- `fn axis_code(self: &Self, axis: Axis) -> Option<Code>` - Returns `Code` associated with `axis`.
- `fn deadzone(self: &Self, axis: Code) -> Option<f32>` - Returns area in which axis events should be ignored.
- `fn id(self: &Self) -> GamepadId` - Returns ID of gamepad.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::gamepad::GamepadId

*Struct*

Gamepad ID.

It's not possible to create an instance of this type directly, but you can obtain one from a Gamepad
handle or any event. ID is valid for the entire lifetime of the `Gilrs` context.

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## gilrs::gamepad::Gilrs

*Struct*

Main object responsible of managing gamepads.

In order to get gamepad handle, use `gamepad()`, or `connected_gamepad()`. The main difference
between these two is that `gamepad()` will also return handle to gamepad that is currently
disconnected. However, both functions will return `None` if gamepad with given id has never
existed.

# Event loop

All interesting actions like button was pressed or new controller was connected are represented
by struct [`Event`](struct.Event.html). Use `next_event()` function to retrieve event from
queue.

```
use gilrs::{Gilrs, Event, EventType, Button};

let mut gilrs = Gilrs::new().unwrap();

// Event loop
loop {
    while let Some(event) = gilrs.next_event() {
        match event {
            Event { id, event: EventType::ButtonPressed(Button::South, _), .. } => {
                println!("Player {}: jump!", id)
            }
            Event { id, event: EventType::Disconnected, .. } => {
                println!("We lost player {}", id)
            }
            _ => (),
        };
    }
    # break;
}
```

# Cached gamepad state

`Gilrs` also menage cached gamepad state. Updating state is done automatically, unless it's
 disabled by `GilrsBuilder::set_update_state(false)`. However, if you are using custom filters,
you still have to update state manually – to do this call `update()` method.

To access state you can use `Gamepad::state()` function. Gamepad also implement some state
related functions directly, see [`Gamepad`](struct.Gamepad.html) for more.

## Counter

`Gilrs` has additional functionality, referred here as *counter*. The idea behind it is simple,
each time you end iteration of update loop, you call `Gilrs::inc()` which will increase
internal counter by one. When state of one if elements changes, value of counter is saved. When
checking state of one of elements you can tell exactly when this event happened. Timestamps are
not good solution here because they can tell you when *system* observed event, not when you
processed it. On the other hand, they are good when you want to implement key repeat or software
debouncing.

```
use gilrs::{Gilrs, Button};

let mut gilrs = Gilrs::new().unwrap();
let mut player_one = None;

loop {
    while let Some(ev) = gilrs.next_event() {
        if player_one.is_none() {
            player_one = Some(ev.id);
        }

        // Do other things with event
    }

    if let Some(id) = player_one {
        let gamepad = gilrs.gamepad(id);

        if gamepad.is_pressed(Button::DPadLeft) {
            // go left
        }

        match gamepad.button_data(Button::South) {
            Some(d) if d.is_pressed() && d.counter() == gilrs.counter() => {
                // jump only if button was observed to be pressed in this iteration
            }
            _ => ()
        }
    }

    // Increase counter
    gilrs.inc();
#   break;
}


**Methods:**

- `fn new() -> Result<Self, Error>` - Creates new `Gilrs` with default settings. See [`GilrsBuilder`](struct.GilrsBuilder.html)
- `fn next_event(self: & mut Self) -> Option<Event>` - Returns next pending event. If there is no pending event, `None` is
- `fn next_event_blocking(self: & mut Self, timeout: Option<Duration>) -> Option<Event>` - Same as [Gilrs::next_event], but blocks the thread it is run in. Useful
- `fn update(self: & mut Self, event: &Event)` - Updates internal state according to `event`.
- `fn inc(self: & mut Self)` - Increases internal counter by one. Counter data is stored with state and can be used to
- `fn counter(self: &Self) -> u64` - Returns counter. Counter data is stored with state and can be used to determine when last
- `fn reset_counter(self: & mut Self)` - Sets counter to 0.
- `fn gamepad(self: &Self, id: GamepadId) -> Gamepad` - Returns handle to gamepad with given ID. Unlike `connected_gamepad()`, this function will
- `fn connected_gamepad(self: &Self, id: GamepadId) -> Option<Gamepad>` - Returns a reference to connected gamepad or `None`.
- `fn gamepads(self: &Self) -> ConnectedGamepadsIterator` - Returns iterator over all connected gamepads and their ids.
- `fn insert_event(self: & mut Self, ev: Event)` - Adds `ev` at the end of internal event queue. It can later be retrieved with `next_event()`.
- `fn set_mapping<'b, O>(self: & mut Self, gamepad_id: usize, mapping: &MappingData, name: O) -> Result<String, MappingError>` - Sets gamepad's mapping and returns SDL2 representation of them. Returned mappings may not be
- `fn set_mapping_strict<'b, O>(self: & mut Self, gamepad_id: usize, mapping: &MappingData, name: O) -> Result<String, MappingError>` - Similar to [`set_mapping()`](#method.set_mapping) but returned string should be compatible

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::gamepad::GilrsBuilder

*Struct*

Allow to create `Gilrs ` with customized behaviour.

**Methods:**

- `fn new() -> Self` - Create builder with default settings. Use `build()` to create `Gilrs`.
- `fn with_default_filters(self: Self, default_filters: bool) -> Self` - If `true`, use [`axis_dpad_to_button`](ev/filter/fn.axis_dpad_to_button.html),
- `fn with_force_feedback(self: Self, enable_ff: bool) -> Self` - If `true`, enables force feedback support. Defaults to `true`.
- `fn add_mappings(self: Self, mappings: &str) -> Self` - Adds SDL mappings.
- `fn add_env_mappings(self: Self, env_mappings: bool) -> Self` - If true, will add SDL mappings from `SDL_GAMECONTROLLERCONFIG` environment variable.
- `fn add_included_mappings(self: Self, included_mappings: bool) -> Self` - If true, will add SDL mappings included from
- `fn set_axis_to_btn(self: Self, pressed: f32, released: f32) -> Self` - Sets values on which `ButtonPressed` and `ButtonReleased` events will be emitted. `build()`
- `fn set_update_state(self: Self, enabled: bool) -> Self` - Disable or enable automatic state updates. You should use this if you use custom filters;
- `fn build(self: Self) -> Result<Gilrs, Error>` - Creates `Gilrs`.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## gilrs::gamepad::MappingSource

*Enum*

Source of gamepad mappings.

**Variants:**
- `SdlMappings` - Gamepad uses SDL mappings.
- `Driver` - Gamepad does not use any mappings but driver should provide unified controller layout.
- `None` - Gamepad does not use any mappings and most gamepad events will probably be `Button::Unknown`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



