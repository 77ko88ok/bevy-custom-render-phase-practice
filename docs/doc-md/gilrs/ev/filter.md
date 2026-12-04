**gilrs > ev > filter**

# Module: ev::filter

## Contents

**Structs**

- [`Jitter`](#jitter) - Discard axis events that changed less than `threshold`.
- [`Repeat`](#repeat) - Repeats pressed keys.

**Functions**

- [`axis_dpad_to_button`](#axis_dpad_to_button) - Maps axis dpad events to button dpad events.
- [`deadzone`](#deadzone) - Drops events in dead zone and remaps value to keep it in standard range.

**Traits**

- [`Filter`](#filter) - Allow filtering events.
- [`FilterFn`](#filterfn) - Actual filter implementation.

---

## gilrs::ev::filter::Filter

*Trait*

Allow filtering events.

See module level documentation for more info.

**Methods:**

- `filter_ev`



## gilrs::ev::filter::FilterFn

*Trait*

Actual filter implementation.

See module level documentation for more info.

**Methods:**

- `filter`



## gilrs::ev::filter::Jitter

*Struct*

Discard axis events that changed less than `threshold`.

**Fields:**
- `threshold: f32`

**Methods:**

- `fn new() -> Self` - Creates new `Jitter` filter with threshold set to 0.01.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FilterFn**
  - `fn filter(self: &Self, ev: Option<Event>, gilrs: & mut Gilrs) -> Option<Event>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## gilrs::ev::filter::Repeat

*Struct*

Repeats pressed keys.

**Fields:**
- `after: std::time::Duration`
- `every: std::time::Duration`

**Methods:**

- `fn new() -> Self` - Creates new `Repeat` filter with `after` set to 500ms and `every` set to 30ms.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FilterFn**
  - `fn filter(self: &Self, ev: Option<Event>, gilrs: & mut Gilrs) -> Option<Event>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gilrs::ev::filter::axis_dpad_to_button

*Function*

Maps axis dpad events to button dpad events.

This filter will do nothing if gamepad has dpad buttons (to prevent double events for same
element) and if standard `NativeEvCode` for dpads is used by some other buttons. It will always
try to map if SDL mappings contains mappings for all four hats.

```rust
fn axis_dpad_to_button(ev: Option<crate::ev::Event>, gilrs: & mut crate::gamepad::Gilrs) -> Option<crate::ev::Event>
```



## gilrs::ev::filter::deadzone

*Function*

Drops events in dead zone and remaps value to keep it in standard range.

```rust
fn deadzone(ev: Option<crate::ev::Event>, gilrs: & mut crate::gamepad::Gilrs) -> Option<crate::ev::Event>
```



