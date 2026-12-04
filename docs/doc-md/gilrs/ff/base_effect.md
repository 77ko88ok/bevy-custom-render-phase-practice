**gilrs > ff > base_effect**

# Module: ff::base_effect

## Contents

**Structs**

- [`BaseEffect`](#baseeffect) - Basic building block used to create more complex force feedback effects.
- [`Envelope`](#envelope) - Envelope shaped attenuation(time) function.
- [`Replay`](#replay) - Defines scheduling of the basic force feedback effect.

**Enums**

- [`BaseEffectType`](#baseeffecttype) - Kind of [`BaseEffect`](struct.BaseEffect.html).

---

## gilrs::ff::base_effect::BaseEffect

*Struct*

Basic building block used to create more complex force feedback effects.

For each base effect you can specify it's type, for how long should it be played and it's
strength during playback.

**Fields:**
- `kind: BaseEffectType` - Type of base effect.
- `scheduling: Replay` - Defines playback duration and delays between each repetition.
- `envelope: Envelope` - Basic attenuation function.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::ff::base_effect::BaseEffectType

*Enum*

Kind of [`BaseEffect`](struct.BaseEffect.html).

Currently base effect support only xinput model of force feedback, which means that  gamepad
have weak and strong motor.

**Variants:**
- `Weak{ magnitude: u16 }`
- `Strong{ magnitude: u16 }`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Mul**
  - `fn mul(self: Self, rhs: f32) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::ff::base_effect::Envelope

*Struct*

Envelope shaped attenuation(time) function.

**Fields:**
- `attack_length: super::time::Ticks`
- `attack_level: f32`
- `fade_length: super::time::Ticks`
- `fade_level: f32`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## gilrs::ff::base_effect::Replay

*Struct*

Defines scheduling of the basic force feedback effect.

```text
       ____________            ____________            ____________
       |          |            |          |            |
_______|          |____________|          |____________|
 after   play_for   with_delay   play_for   with_delay   play_for
```

**Fields:**
- `after: super::time::Ticks` - Start playback `after` ticks after `Effect::play()` is called.
- `play_for: super::time::Ticks` - Playback duration.
- `with_delay: super::time::Ticks` - If playback should be repeated delay it for `with_delay` ticks.

**Methods:**

- `fn dur(self: &Self) -> Ticks` - Returns duration of effect calculated as `play_for + with_delay`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



