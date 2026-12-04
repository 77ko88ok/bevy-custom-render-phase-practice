**tracing_subscriber > filter > env > directive**

# Module: filter::env::directive

## Contents

**Structs**

- [`Directive`](#directive) - A single filtering directive.

---

## tracing_subscriber::filter::env::directive::Directive

*Struct*

A single filtering directive.

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(level: Level) -> Self`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(level: LevelFilter) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Directive) -> Option<Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Directive) -> Ordering`
- **FromStr**
  - `fn from_str(from: &str) -> Result<Self, <Self as >::Err>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



