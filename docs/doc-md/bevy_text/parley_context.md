**bevy_text > parley_context**

# Module: parley_context

## Contents

**Structs**

- [`FontCx`](#fontcx) - A font database and cache, used for font family resolution and text layout.
- [`LayoutCx`](#layoutcx) - Text layout context
- [`ScaleCx`](#scalecx) - Text scaler context
- [`TextBrush`](#textbrush) - Per-section metadata attached to shaped text runs.

---

## bevy_text::parley_context::FontCx

*Struct*

A font database and cache, used for font family resolution and text layout.

This resource is a wrapper around [`parley::FontContext`].

**Fields:**
- `context: parley::FontContext` - A font database/cache (wrapper around a Fontique [`Collection`](parley::fontique::Collection) and [`SourceCache`](parley::fontique::SourceCache)).

**Methods:**

- `fn get_family<'a>(self: &'a  mut Self, source: &'a FontSource) -> Option<&'a str>` - Get the family name associated with a [`FontSource`].
- `fn set_generic_family(self: & mut Self, generic_family: GenericFontFamily, family_name: &str) -> Result<(), TextError>` - Sets the fallback font for a given generic family.
- `fn set_serif_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the serif generic family mapping.
- `fn set_sans_serif_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the sans-serif generic family mapping.
- `fn set_cursive_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the cursive generic family mapping.
- `fn set_fantasy_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the fantasy generic family mapping.
- `fn set_monospace_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the monospace generic family mapping.
- `fn set_system_ui_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the system-ui generic family mapping.
- `fn set_ui_serif_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the ui-serif generic family mapping.
- `fn set_ui_sans_serif_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the ui-sans-serif generic family mapping.
- `fn set_ui_monospace_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the ui-monospace generic family mapping.
- `fn set_ui_rounded_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the ui-rounded generic family mapping.
- `fn set_emoji_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the emoji generic family mapping.
- `fn set_math_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the math generic family mapping.
- `fn set_fang_song_family(self: & mut Self, family_name: &str) -> Result<(), TextError>` - Sets the fangsong generic family mapping.
- `fn restore_generic_families(self: & mut Self)` - Call after clearing the font `Collection` to restore the generic family mappings.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_text::parley_context::LayoutCx

*Struct*

Text layout context

**Tuple Struct**: `(parley::LayoutContext<TextBrush>)`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_text::parley_context::ScaleCx

*Struct*

Text scaler context

**Tuple Struct**: `(swash::scale::ScaleContext)`

**Traits:** Resource

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_text::parley_context::TextBrush

*Struct*

Per-section metadata attached to shaped text runs.

This brush is stored in Parley's [`Layout`](`parley::Layout`) so Bevy can identify which text section
a glyph run belongs to, and the antialiasing method that should be used during rendering.

**Fields:**
- `section_index: u32` - Index of the text section within its `ComputedTextBlock`.
- `font_smoothing: crate::FontSmoothing` - Antialiasing method to use when rendering the text.

**Methods:**

- `fn new(section_index: u32, font_smoothing: FontSmoothing) -> Self` - Creates a new brush for glyphs from the given text section.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



