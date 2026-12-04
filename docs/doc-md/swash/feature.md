**swash > feature**

# Module: feature

## Contents

**Structs**

- [`Feature`](#feature) - Typographic rule that produces modifications to a sequence of glyphs.
- [`Features`](#features) - Iterator over a collection of typographic features.
- [`WritingSystem`](#writingsystem) - Script, language and associated typographic features available in a font.
- [`WritingSystems`](#writingsystems) - Iterator over a collection of writing systems.

**Enums**

- [`Action`](#action) - Modification performed by a feature.

---

## swash::feature::Action

*Enum*

Modification performed by a feature.

**Variants:**
- `Substitution` - Replaces one or more glyphs such as in ligation.
- `Attachment` - Attaches one glyph to another such as in accent mark placement.
- `Adjustment` - Adjusts the position of one or more glyphs such as in kerning.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::feature::Feature

*Struct*

Typographic rule that produces modifications to a sequence of glyphs.

**Methods:**

- `fn tag(self: &Self) -> Tag` - Returns the feature tag.
- `fn name(self: &Self) -> Option<&'static str>` - Returns the name of the feature, if available.
- `fn action(self: &Self) -> Action` - Returns the action of the feature.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::feature::Features

*Struct*

Iterator over a collection of typographic features.

**Generic Parameters:**
- 'a

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## swash::feature::WritingSystem

*Struct*

Script, language and associated typographic features available in a font.

**Generic Parameters:**
- 'a

**Methods:**

- `fn script_tag(self: &Self) -> Tag` - Returns the OpenType script tag for the writing system.
- `fn language_tag(self: &Self) -> Tag` - Returns the OpenType language tag for the writing system.
- `fn script(self: &Self) -> Option<Script>` - Returns the script for the writing system.
- `fn language(self: &Self) -> Option<Language>` - Returns the language for the writing system.
- `fn features(self: &Self) -> Features<'a>` - Returns an iterator over the features provided by the writing

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::feature::WritingSystems

*Struct*

Iterator over a collection of writing systems.

**Generic Parameters:**
- 'a

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



