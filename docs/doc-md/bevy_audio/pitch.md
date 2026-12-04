**bevy_audio > pitch**

# Module: pitch

## Contents

**Structs**

- [`Pitch`](#pitch) - A source of sine wave sound

---

## bevy_audio::pitch::Pitch

*Struct*

A source of sine wave sound

**Fields:**
- `frequency: f32` - Frequency at which sound will be played
- `duration: core::time::Duration` - Duration for which sound will be played

**Methods:**

- `fn new(frequency: f32, duration: core::time::Duration) -> Self` - Creates a new note

**Traits:** Asset

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Decodable**
  - `fn decoder(self: &Self) -> <Self as >::Decoder`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`



