**icu_locale_fallback > provider**

# Module: provider

## Contents

**Structs**

- [`Baked`](#baked) - Baked data
- [`LikelySubtagsForLanguage`](#likelysubtagsforlanguage) - This likely subtags data is used for the minimize and maximize operations.
- [`LocaleLikelySubtagsLanguageV1`](#localelikelysubtagslanguagev1) - Marker for data for likely subtags for languages.
- [`LocaleParentsV1`](#localeparentsv1) - Marker for locale fallback parents data.
- [`Parents`](#parents) - Locale fallback rules derived from CLDR parent locales data.

---

## icu_locale_fallback::provider::Baked

*Struct*

Baked data

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. In particular, the `DataProvider` implementations are only
guaranteed to match with this version's `*_unstable` providers. Use with caution.
</div>

**Unit Struct**

**Trait Implementations:**

- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::locale::fallback::provider::LocaleParentsV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::locale::fallback::provider::LocaleLikelySubtagsLanguageV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: $crate::DataRequest) -> Result<$crate::DataResponse<$crate::marker::NeverMarker<Y>>, $crate::DataError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_locale_fallback::provider::LikelySubtagsForLanguage

*Struct*

This likely subtags data is used for the minimize and maximize operations.

Each field defines a mapping from an old identifier to a new identifier,
based upon the rules in
<https://www.unicode.org/reports/tr35/#Likely_Subtags>.

The data is stored is broken down into smaller vectors based upon the rules
defined for the likely subtags maximize algorithm.

For efficiency, only the relevant part of the [`icu_locale_core::LanguageIdentifier`] is stored
for searching and replacing. E.g., the `language_script` field is used to store
rules for [`icu_locale_core::LanguageIdentifier`]s that contain a language and a script, but not a
region.

This struct contains mappings when the input contains a language subtag.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Fields:**
- `language_script: zerovec::ZeroMap<'data, (tinystr::UnvalidatedTinyAsciiStr<3>, tinystr::UnvalidatedTinyAsciiStr<4>), icu_locale_core::subtags::Region>` - Language and script.
- `language_region: zerovec::ZeroMap<'data, (tinystr::UnvalidatedTinyAsciiStr<3>, tinystr::UnvalidatedTinyAsciiStr<3>), icu_locale_core::subtags::Script>` - Language and region.
- `language: zerovec::ZeroMap<'data, tinystr::UnvalidatedTinyAsciiStr<3>, (icu_locale_core::subtags::Script, icu_locale_core::subtags::Region)>` - Just language.
- `und: (icu_locale_core::subtags::Language, icu_locale_core::subtags::Script, icu_locale_core::subtags::Region)` - Undefined.

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **ZeroFrom**
  - `fn zero_from(this: &'zf LikelySubtagsForLanguage<'zf_inner>) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_locale_fallback::provider::LocaleLikelySubtagsLanguageV1

*Struct*

Marker for data for likely subtags for languages.

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_locale_fallback::provider::LocaleParentsV1

*Struct*

Marker for locale fallback parents data.

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_locale_fallback::provider::Parents

*Struct*

Locale fallback rules derived from CLDR parent locales data.

**Generic Parameters:**
- 'data

**Fields:**
- `parents: zerovec::ZeroMap<'data, potential_utf::PotentialUtf8, (icu_locale_core::subtags::Language, Option<icu_locale_core::subtags::Script>, Option<icu_locale_core::subtags::Region>)>` - Map from language identifier to language identifier, indicating that the language on the

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **ZeroFrom**
  - `fn zero_from(this: &'zf Parents<'zf_inner>) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



