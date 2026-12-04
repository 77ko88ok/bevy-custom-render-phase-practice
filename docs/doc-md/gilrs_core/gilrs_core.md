**gilrs_core**

# Module: gilrs_core

## Contents

**Modules**

- [`native_ev_codes`](#native_ev_codes) - Provides the most common mappings of physical location of gamepad elements to their EvCodes.
- [`utils`](#utils)

**Structs**

- [`AxisInfo`](#axisinfo) - Holds information about expected axis range and deadzone.
- [`EvCode`](#evcode) - Platform specific representation of axis or button.
- [`Event`](#event) - Holds information about gamepad event.
- [`FfDevice`](#ffdevice) - Allow control of gamepad's force feedback.
- [`Gamepad`](#gamepad) - Provides information about gamepad.
- [`Gilrs`](#gilrs) - Struct used to manage gamepads and retrieve events.

**Enums**

- [`Error`](#error) - Error type which can be returned when creating `Gilrs`.
- [`EventType`](#eventtype) - Gamepad event.
- [`PowerInfo`](#powerinfo) - State of device's power supply.

**Constants**

- [`IS_Y_AXIS_REVERSED`](#is_y_axis_reversed) - True, if Y axis of sticks commonly points downwards.

---

## gilrs_core::AxisInfo

*Struct*

Holds information about expected axis range and deadzone.

**Fields:**
- `min: i32`
- `max: i32`
- `deadzone: Option<u32>`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gilrs_core::Error

*Enum*

Error type which can be returned when creating `Gilrs`.

**Variants:**
- `NotImplemented(Gilrs)` - Gilrs does not support current platform, but you can use dummy context from this error if
- `Other(Box<dyn error::Error>)` - Platform specific error.

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> Option<&dyn error::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs_core::EvCode

*Struct*

Platform specific representation of axis or button.

**Tuple Struct**: `()`

**Methods:**

- `fn into_u32(self: Self) -> u32` - Return platform-specific event code packed into a single `u32`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## gilrs_core::Event

*Struct*

Holds information about gamepad event.

**Fields:**
- `id: usize` - Id of gamepad.
- `event: EventType` - Event's data.
- `time: std::time::SystemTime` - Time when event was emitted.

**Methods:**

- `fn new(id: usize, event: EventType) -> Self` - Creates new event with current time.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gilrs_core::EventType

*Enum*

Gamepad event.

**Variants:**
- `ButtonPressed(EvCode)`
- `ButtonReleased(EvCode)`
- `AxisValueChanged(i32, EvCode)`
- `Connected`
- `Disconnected`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs_core::FfDevice

*Struct*

Allow control of gamepad's force feedback.

**Methods:**

- `fn set_ff_state(self: & mut Self, strong: u16, weak: u16, min_duration: Duration)` - Sets magnitude for strong and weak ff motors.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs_core::Gamepad

*Struct*

Provides information about gamepad.

**Methods:**

- `fn name(self: &Self) -> &str` - Returns name of gamepad.
- `fn is_connected(self: &Self) -> bool` - Returns true if gamepad is connected.
- `fn uuid(self: &Self) -> [u8; 16]` - Returns UUID that represents gamepad model.
- `fn vendor_id(self: &Self) -> Option<u16>` - Returns the vendor ID, as assigned by the USB-IF, when available.
- `fn product_id(self: &Self) -> Option<u16>` - Returns the product ID, as assigned by the vendor, when available.
- `fn power_info(self: &Self) -> PowerInfo` - Returns device's power supply state.
- `fn is_ff_supported(self: &Self) -> bool` - Returns true if force feedback is supported by device,
- `fn ff_device(self: &Self) -> Option<FfDevice>` - Creates `FfDevice` corresponding to this gamepad.
- `fn buttons(self: &Self) -> &[EvCode]` - Returns slice with EvCodes that may appear in button related events.
- `fn axes(self: &Self) -> &[EvCode]` - Returns slice with EvCodes that may appear in axis related events.
- `fn axis_info(self: &Self, nec: EvCode) -> Option<&AxisInfo>` - Returns information about a specific axis. `None` may be returned if a device doesn't have an axis

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs_core::Gilrs

*Struct*

Struct used to manage gamepads and retrieve events.

**Methods:**

- `fn new() -> Result<Self, Error>`
- `fn next_event(self: & mut Self) -> Option<Event>` - Returns oldest event or `None` if all events were processed.
- `fn next_event_blocking(self: & mut Self, timeout: Option<Duration>) -> Option<Event>` - Returns oldest event, waiting for new event if necessary.
- `fn gamepad(self: &Self, id: usize) -> Option<&Gamepad>` - Borrows `Gamepad` or return `None` if index is invalid. Returned gamepad may be disconnected.
- `fn last_gamepad_hint(self: &Self) -> usize` - Returns id greater than id of last connected gamepad. The returned value is only hint

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs_core::IS_Y_AXIS_REVERSED

*Constant*: `bool`

True, if Y axis of sticks commonly points downwards.



## gilrs_core::PowerInfo

*Enum*

State of device's power supply.

Battery level is reported as integer between 0 and 100.

## Example

```
use gilrs_core::PowerInfo;
# let gilrs = gilrs_core::Gilrs::new().unwrap();

match gilrs.gamepad(0).map(|g| g.power_info()) {
    Some(PowerInfo::Discharging(lvl)) if lvl <= 10 => println!("Low battery level, you should \
                                                          plug your gamepad"),
    _ => (),
};
```

**Variants:**
- `Unknown` - Failed to determine power status.
- `Wired` - Device doesn't have battery.
- `Discharging(u8)` - Device is running on the battery.
- `Charging(u8)` - Battery is charging.
- `Charged` - Battery is charged.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: native_ev_codes

Provides the most common mappings of physical location of gamepad elements to their EvCodes.
Some (or most) gamepads may use different mappings.



## Module: utils



