**ctrlc > signal**

# Module: signal

## Contents

**Enums**

- [`SignalType`](#signaltype) - A cross-platform way to represent Ctrl-C or program termination signal. Other

---

## ctrlc::signal::SignalType

*Enum*

A cross-platform way to represent Ctrl-C or program termination signal. Other
signals/events are supported via `Other`-variant.

**Variants:**
- `Ctrlc` - Ctrl-C
- `Termination` - Program termination
- `Other(platform::Signal)` - Other signal/event using platform-specific data

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



