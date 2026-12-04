**gilrs > mapping**

# Module: mapping

## Contents

**Structs**

- [`MappingData`](#mappingdata) - Stores data used to map gamepad buttons and axes.

**Enums**

- [`MappingError`](#mappingerror) - The error type for functions related to gamepad mapping.

---

## gilrs::mapping::MappingData

*Struct*

Stores data used to map gamepad buttons and axes.

After you add all mappings, use
[`Gamepad::set_mapping(…)`](struct.Gamepad.html#method.set_mapping) to change mapping of
existing gamepad.

See `examples/mapping.rs` for more detailed example.

**Methods:**

- `fn new() -> Self` - Creates new `Mapping`.
- `fn button(self: &Self, idx: Button) -> Option<ev::Code>` - Returns `EvCode` associated with button index.
- `fn axis(self: &Self, idx: Axis) -> Option<ev::Code>` - Returns `EvCode` associated with axis index.
- `fn insert_btn(self: & mut Self, from: ev::Code, to: Button) -> Option<ev::Code>` - Inserts new button mapping.
- `fn insert_axis(self: & mut Self, from: ev::Code, to: Axis) -> Option<ev::Code>` - Inserts new axis mapping.
- `fn remove_button(self: & mut Self, idx: Button) -> Option<ev::Code>` - Removes button and returns associated `NativEvCode`.
- `fn remove_axis(self: & mut Self, idx: Axis) -> Option<ev::Code>` - Removes axis and returns associated `NativEvCode`.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gilrs::mapping::MappingError

*Enum*

The error type for functions related to gamepad mapping.

**Variants:**
- `InvalidCode(ev::Code)` - Gamepad does not have element referenced by `EvCode`.
- `InvalidName` - Name contains comma (',').
- `NotImplemented` - This function is not implemented for current platform.
- `NotConnected` - Gamepad is not connected.
- `DuplicatedEntry` - Same gamepad element is referenced by axis and button.
- `UnknownElement` - `Mapping` with `Button::Unknown` or `Axis::Unknown`.
- `NotSdl2Compatible` - `Mapping` have button or axis that are not present in SDL2.

**Traits:** Eq, Copy, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> FmtResult`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



