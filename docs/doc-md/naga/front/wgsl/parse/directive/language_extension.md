**naga > front > wgsl > parse > directive > language_extension**

# Module: front::wgsl::parse::directive::language_extension

## Contents

**Enums**

- [`ImplementedLanguageExtension`](#implementedlanguageextension) - A variant of [`LanguageExtension::Implemented`].
- [`LanguageExtension`](#languageextension) - A language extension recognized by Naga, but not guaranteed to be present in all environments.
- [`UnimplementedLanguageExtension`](#unimplementedlanguageextension) - A variant of [`LanguageExtension::Unimplemented`].

---

## naga::front::wgsl::parse::directive::language_extension::ImplementedLanguageExtension

*Enum*

A variant of [`LanguageExtension::Implemented`].

**Variants:**
- `ReadOnlyAndReadWriteStorageTextures`
- `Packed4x8IntegerDotProduct`
- `PointerCompositeAccess`

**Methods:**

- `fn all() -> &'static [Self]` - Returns slice of all variants of [`ImplementedLanguageExtension`].
- `fn to_ident(self: Self) -> &'static str` - Maps this [`ImplementedLanguageExtension`] into the sentinel word associated with it in WGSL.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::front::wgsl::parse::directive::language_extension::LanguageExtension

*Enum*

A language extension recognized by Naga, but not guaranteed to be present in all environments.

WGSL spec.: <https://www.w3.org/TR/WGSL/#language-extensions-sec>

**Variants:**
- `Implemented(ImplementedLanguageExtension)`
- `Unimplemented(UnimplementedLanguageExtension)`

**Methods:**

- `fn from_ident(s: &str) -> Option<Self>` - Convert from a sentinel word in WGSL into its associated [`LanguageExtension`], if possible.
- `fn to_ident(self: Self) -> &'static str` - Maps this [`LanguageExtension`] into the sentinel word associated with it in WGSL.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## naga::front::wgsl::parse::directive::language_extension::UnimplementedLanguageExtension

*Enum*

A variant of [`LanguageExtension::Unimplemented`].

**Variants:**
- `UnrestrictedPointerParameters`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



