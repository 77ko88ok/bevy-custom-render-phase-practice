**bevy_text**

# Module: bevy_text

## Contents

**Modules**

- [`prelude`](#prelude) - The text prelude.

**Structs**

- [`EditableTextSystems`](#editabletextsystems) - System set where [`EditableText::pending_edits`] are applied.
- [`Text2dUpdateSystems`](#text2dupdatesystems) - System set in [`PostUpdate`] where all 2d text update systems are executed.
- [`TextPlugin`](#textplugin) - Adds text rendering support to an app.

**Constants**

- [`DEFAULT_FONT_DATA`](#default_font_data) - The raw data for the default font used by `bevy_text`

---

## bevy_text::DEFAULT_FONT_DATA

*Constant*: `&[u8]`

The raw data for the default font used by `bevy_text`



## bevy_text::EditableTextSystems

*Struct*

System set where [`EditableText::pending_edits`] are applied.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_text::Text2dUpdateSystems

*Struct*

System set in [`PostUpdate`] where all 2d text update systems are executed.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_text::TextPlugin

*Struct*

Adds text rendering support to an app.

When the `bevy_text` feature is enabled with the `bevy` crate, this
plugin is included by default in the `DefaultPlugins`.

## Clipboard support

[`EditableText`] supports copy, cut, and paste via [`bevy_clipboard::Clipboard`].
By default, clipboard operations use an in-process fallback buffer rather than the OS clipboard.
To enable OS clipboard integration, activate the `system_clipboard` feature on this crate:

```toml
bevy_text = { version = "...", features = ["system_clipboard"] }
```

When using the top-level `bevy` crate, `bevy/system_clipboard` enables this transitively.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## Module: prelude

The text prelude.

This includes the most common types in this crate, re-exported for your convenience.



