**fontique > fallback**

# Module: fallback

## Contents

**Structs**

- [`FallbackKey`](#fallbackkey) - Describes a selector for fallback families.

---

## fontique::fallback::FallbackKey

*Struct*

Describes a selector for fallback families.

This is a [`Script`] and optionally, a `locale`, represented as a [`Language`].

It can be constructed directly via [`FallbackKey::new`] or any of
a variety of `From` implementations to improve the ease of use.

**Methods:**

- `fn new<impl Into<Script>>(script: impl Trait, locale: Option<&Language>) -> Self` - Creates a new fallback key from the given script and locale.
- `fn script(self: &Self) -> Script` - Returns the requested script.
- `fn locale(self: &Self) -> Option<Language>` - Returns a normalized version of the requested locale.
- `fn locale_str(self: &Self) -> Option<&str>` - Returns the requested locale as a string, if present.
- `fn is_default(self: &Self) -> bool` - Returns `true` if the requested locale is considered the "default"
- `fn is_tracked(self: &Self) -> bool` - Returns `true` if the requested script and locale pair are actually

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: Script) -> Self`
- **From**
  - `fn from(value: (S, &Language)) -> Self`
- **From**
  - `fn from(value: (S, &str)) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



