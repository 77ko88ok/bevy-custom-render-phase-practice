**naga > proc > emitter**

# Module: proc::emitter

## Contents

**Structs**

- [`Emitter`](#emitter) - Helper class to emit expressions

---

## naga::proc::emitter::Emitter

*Struct*

Helper class to emit expressions

**Methods:**

- `fn start(self: & mut Self, arena: &Arena<crate::Expression>)`
- `fn is_running(self: &Self) -> bool`
- `fn finish(self: & mut Self, arena: &Arena<crate::Expression>) -> Option<(crate::Statement, crate::span::Span)>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



