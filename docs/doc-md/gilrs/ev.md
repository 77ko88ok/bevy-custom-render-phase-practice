**gilrs > ev**

# Module: ev

## Contents

**Modules**

- [`filter`](#filter) - Alter events in various ways.
- [`state`](#state)

**Structs**

- [`Code`](#code) - Platform specific event code.
- [`Event`](#event) - Holds information about gamepad event.

**Enums**

- [`Axis`](#axis) - Gamepad's elements which state can be represented by value from -1.0 to 1.0.
- [`AxisOrBtn`](#axisorbtn) - Represents `Axis` or `Button`.
- [`Button`](#button) - Gamepad's elements which state can be represented by value from 0.0 to 1.0.
- [`EventType`](#eventtype) - Gamepad event.

---

## gilrs::ev::Axis

*Enum*

Gamepad's elements which state can be represented by value from -1.0 to 1.0.

![Controller layout](https://gilrs-project.gitlab.io/gilrs/img/controller.svg)

**Variants:**
- `LeftStickX`
- `LeftStickY`
- `LeftZ`
- `RightStickX`
- `RightStickY`
- `RightZ`
- `DPadX`
- `DPadY`
- `Unknown`

**Methods:**

- `fn is_stick(self: Self) -> bool` - Returns true if axis is `LeftStickX`, `LeftStickY`, `RightStickX` or `RightStickY`.
- `fn second_axis(self: Self) -> Option<Self>` - Returns the other axis from same element of gamepad, if any.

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



## gilrs::ev::AxisOrBtn

*Enum*

Represents `Axis` or `Button`.

**Variants:**
- `Axis(Axis)`
- `Btn(Button)`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::ev::Button

*Enum*

Gamepad's elements which state can be represented by value from 0.0 to 1.0.

![Controller layout](https://gilrs-project.gitlab.io/gilrs/img/controller.svg)

**Variants:**
- `South`
- `East`
- `North`
- `West`
- `C`
- `Z`
- `LeftTrigger`
- `LeftTrigger2`
- `RightTrigger`
- `RightTrigger2`
- `Select`
- `Start`
- `Mode`
- `LeftThumb`
- `RightThumb`
- `DPadUp`
- `DPadDown`
- `DPadLeft`
- `DPadRight`
- `Unknown`

**Methods:**

- `fn is_action(self: Self) -> bool`
- `fn is_trigger(self: Self) -> bool`
- `fn is_menu(self: Self) -> bool`
- `fn is_stick(self: Self) -> bool`
- `fn is_dpad(self: Self) -> bool`
- `fn to_nec(self: Self) -> Option<Code>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::ev::Code

*Struct*

Platform specific event code.

This type represents single gamepads's element like specific axis or button.
It can't be directly created, but you can get it from events or using
`Gamepad`'s methods [`button_code`](crate::Gamepad::button_code) and
[`axis_code`](crate::Gamepad::axis_code). If `serde-serialize` feature is
enabled, `Code` can be serialized and deserialized, but keep in mind that
layout **is** platform-specific. So it's not possible to serialize `Code` on
Linux and deserialize it on Windows. This also apply to `Display` implementation.

**Tuple Struct**: `()`

**Methods:**

- `fn into_u32(self: &Self) -> u32` - Return platform-specific event code packed into a single `u32`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> FmtResult`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::ev::Event

*Struct*

Holds information about gamepad event.

**Fields:**
- `id: crate::gamepad::GamepadId` - Id of gamepad.
- `event: EventType` - Event's data.
- `time: std::time::SystemTime` - Time when event was emitted.

**Methods:**

- `fn new(id: GamepadId, event: EventType) -> Self` - Creates new event with current time.
- `fn drop(self: Self) -> Event` - Returns `Event` with `EventType::Dropped`.
- `fn is_dropped(self: &Self) -> bool` - Returns true if event is `Dropped` and should be ignored.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Filter**
  - `fn filter_ev<F>(self: &Self, filter: &F, gilrs: & mut Gilrs) -> Option<Event>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::ev::EventType

*Enum*

Gamepad event.

**Variants:**
- `ButtonPressed(Button, Code)` - Some button on gamepad has been pressed.
- `ButtonRepeated(Button, Code)` - This event can be generated by [`ev::Repeat`](filter/struct.Repeat.html) event filter.
- `ButtonReleased(Button, Code)` - Previously pressed button has been released.
- `ButtonChanged(Button, f32, Code)` - Value of button has changed. Value can be in range \[0.0, 1.0\].
- `AxisChanged(Axis, f32, Code)` - Value of axis has changed. Value can be in range \[-1.0, 1.0\].
- `Connected` - Gamepad has been connected. If gamepad's UUID doesn't match one of disconnected gamepads,
- `Disconnected` - Gamepad has been disconnected. Disconnected gamepad will not generate any new events.
- `Dropped` - There was an `Event`, but it was dropped by one of filters. You should ignore it.
- `ForceFeedbackEffectCompleted` - A force feedback effect has ran for its duration and stopped.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: filter

Alter events in various ways.

This modules contains "event filters" that can change, drop or create new events. To use them,
import `Filter` trait and call `filter()` function on `Option<Event>`. Because `filter` also
returns `Option<Event>` you can combine multiple filters by using `filter()` function on
returned event.

Filters in this modules have public fields that can be used to configure their behaviour. You
can also create them with default values using `new()` method. If filter is not configurable,
it is implemented as function (for example `deadzone()`).

# Example

```
use gilrs::{GilrsBuilder, Filter};
use gilrs::ev::filter::{Jitter, Repeat, deadzone};

let mut gilrs = GilrsBuilder::new().with_default_filters(false).build().unwrap();
let jitter = Jitter { threshold: 0.02 };
let repeat = Repeat::new();

// Event loop
loop {
    while let Some(event) = gilrs
        .next_event()
        .filter_ev(&jitter, &mut gilrs)
        .filter_ev(&deadzone, &mut gilrs)
        .filter_ev(&repeat, &mut gilrs)
    {
        gilrs.update(&event);
        println!("{:?}", event);
    }
    # break;
}
```
# Implementing custom filters

If you want to implement your own filters, you will have to implement `FilterFn` trait.
**Do not return `None` if you got `Some(event)`**. If you want to discard an event, uses
`EventType::Dropped`. Returning `None` means that there are no more events to process and
will end `while let` loop.

## Example

Example implementations of filter that will drop all events with `Unknown` axis or button.

```
use gilrs::ev::filter::FilterFn;
use gilrs::{Gilrs, Event, EventType, Button, Axis, Filter};

struct UnknownSlayer;

impl FilterFn for UnknownSlayer {
    fn filter(&self, ev: Option<Event>, _gilrs: &mut Gilrs) -> Option<Event> {
        match ev {
            Some(Event { event: EventType::ButtonPressed(Button::Unknown, ..), id, .. })
            | Some(Event { event: EventType::ButtonReleased(Button::Unknown, ..), id, .. })
            | Some(Event { event: EventType::AxisChanged(Axis::Unknown, ..), id, .. })
            => Some(Event::new(id, EventType::Dropped)),
            _ => ev,
        }
    }
}
```

`FilterFn` is also implemented for all `Fn(Option<Event>, &Gilrs) -> Option<Event>`, so above
example could be simplified to passing closure to `filter()` function.



## Module: state



