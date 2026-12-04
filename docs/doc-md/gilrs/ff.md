**gilrs > ff**

# Module: ff

## Contents

**Structs**

- [`Effect`](#effect) - Handle to force feedback effect.
- [`EffectBuilder`](#effectbuilder) - Creates new [`Effect`](struct.Effect.html).

**Enums**

- [`Error`](#error) - Basic error type in force feedback module.

---

## gilrs::ff::Effect

*Struct*

Handle to force feedback effect.

`Effect` represents force feedback effect that can be played on one or more gamepads. It uses a
form of reference counting, so it can be cheaply cloned. To create new `Effect` use
[`EffectBuilder`](struct.EffectBuilder.html).

All methods on can return `Error::SendFailed` although it shouldn't normally happen.

**Methods:**

- `fn play(self: &Self) -> Result<(), Error>` - Plays effect on all associated gamepads.
- `fn stop(self: &Self) -> Result<(), Error>`
- `fn set_gamepads(self: &Self, ids: &[GamepadId], gilrs: &Gilrs) -> Result<(), Error>` - Changes gamepads that are associated with effect. Effect will be only played on gamepads
- `fn add_gamepad(self: &Self, gamepad: &Gamepad) -> Result<(), Error>` - Adds gamepad to the list of gamepads associated with effect.
- `fn set_repeat(self: &Self, repeat: Repeat) -> Result<(), Error>` - Changes what should happen to effect when it ends.
- `fn set_distance_model(self: &Self, model: DistanceModel) -> Result<(), Error>` - Changes distance model associated with effect.
- `fn set_position<Vec3f>(self: &Self, position: Vec3f) -> Result<(), Error>` - Changes position of the source of effect.
- `fn set_gain(self: &Self, gain: f32) -> Result<(), Error>` - Changes gain of the effect. `gain` will be clamped to \[0.0, f32::MAX\].

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Effect) -> bool`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## gilrs::ff::EffectBuilder

*Struct*

Creates new [`Effect`](struct.Effect.html).

**Methods:**

- `fn new() -> Self` - Creates new builder with following defaults: no gamepads, no base effects, repeat set to
- `fn add_effect(self: & mut Self, effect: BaseEffect) -> & mut Self` - Adds new [`BaseEffect`](struct.BaseEffect.html).
- `fn gamepads(self: & mut Self, ids: &[GamepadId]) -> & mut Self` - Changes gamepads that are associated with effect. Effect will be only played on gamepads
- `fn add_gamepad(self: & mut Self, gamepad: &Gamepad) -> & mut Self` - Adds gamepad to the list of gamepads associated with effect.
- `fn repeat(self: & mut Self, repeat: Repeat) -> & mut Self` - Changes what should happen to effect when it ends.
- `fn distance_model(self: & mut Self, model: DistanceModel) -> & mut Self` - Changes distance model associated with effect.
- `fn position<Vec3f>(self: & mut Self, position: Vec3f) -> & mut Self` - Changes position of the source of effect.
- `fn gain(self: & mut Self, gain: f32) -> & mut Self` - Changes gain of the effect. `gain` will be clamped to \[0.0, f32::MAX\].
- `fn finish(self: & mut Self, gilrs: & mut Gilrs) -> Result<Effect, Error>` - Validates all parameters and creates new effect.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## gilrs::ff::Error

*Enum*

Basic error type in force feedback module.

**Variants:**
- `FfNotSupported(crate::gamepad::GamepadId)` - Force feedback is not supported by device with this ID
- `Disconnected(crate::gamepad::GamepadId)` - Device is not connected
- `InvalidDistanceModel(DistanceModelError)` - Distance model is invalid.
- `SendFailed` - The other end of channel was dropped.
- `Other` - Unexpected error has occurred

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn StdError>`
- **From**
  - `fn from(f: DistanceModelError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(_: SendError<T>) -> Self`



