**ctrlc > error**

# Module: error

## Contents

**Enums**

- [`Error`](#error) - Ctrl-C error.

---

## ctrlc::error::Error

*Enum*

Ctrl-C error.

**Variants:**
- `NoSuchSignal(crate::SignalType)` - Signal could not be found from the system.
- `MultipleHandlers` - Ctrl-C signal handler already registered.
- `System(std::io::Error)` - Unexpected system error.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Error**
  - `fn description(self: &Self) -> &str`
  - `fn cause(self: &Self) -> Option<&dyn std::error::Error>`
- **From**
  - `fn from(e: io::Error) -> Error`



