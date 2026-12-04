**annotate_snippets > level**

# Module: level

## Contents

**Structs**

- [`Level`](#level) - Severity level for [`Title`]s and [`Message`]s

**Constants**

- [`ERROR`](#error) - Default `error:` [`Level`]
- [`HELP`](#help) - Default `help:` [`Level`]
- [`INFO`](#info) - Default `info:` [`Level`]
- [`NOTE`](#note) - Default `note:` [`Level`]
- [`WARNING`](#warning) - Default `warning:` [`Level`]

---

## annotate_snippets::level::ERROR

*Constant*: `Level`

Default `error:` [`Level`]



## annotate_snippets::level::HELP

*Constant*: `Level`

Default `help:` [`Level`]



## annotate_snippets::level::INFO

*Constant*: `Level`

Default `info:` [`Level`]



## annotate_snippets::level::Level

*Struct*

Severity level for [`Title`]s and [`Message`]s

# Example

```rust
# use annotate_snippets::*;
let report = &[
    Level::ERROR.primary_title("mismatched types").id("E0308")
        .element(Level::NOTE.message("expected reference")),
    Group::with_title(
        Level::HELP.secondary_title("function defined here")
    ),
];
```

**Generic Parameters:**
- 'a

**Methods:**

- `fn with_name<impl Into<OptionCow<'a>>>(self: Self, name: impl Trait) -> Self` - Replace the name describing this [`Level`]
- `fn no_name(self: Self) -> Self` - Do not show the [`Level`]s name
- `fn primary_title<impl Into<Cow<'a, str>>>(self: Self, text: impl Trait) -> Title<'a>` - For the primary, or root cause, [`Group`][crate::Group] (the first) in a [`Report`][crate::Report]
- `fn secondary_title<impl Into<Cow<'a, str>>>(self: Self, text: impl Trait) -> Title<'a>` - For any secondary, or context, [`Group`][crate::Group]s (subsequent) in a [`Report`][crate::Report]
- `fn message<impl Into<Cow<'a, str>>>(self: Self, text: impl Trait) -> Message<'a>` - A text [`Element`][crate::Element] in a [`Group`][crate::Group]

**Traits:** Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## annotate_snippets::level::NOTE

*Constant*: `Level`

Default `note:` [`Level`]



## annotate_snippets::level::WARNING

*Constant*: `Level`

Default `warning:` [`Level`]



