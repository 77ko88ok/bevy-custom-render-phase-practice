# icu_locale_core

Parsing, manipulating, and serializing Unicode Language and Locale Identifiers.

This module is published as its own crate ([`icu_locale_core`](https://docs.rs/icu_locale_core/latest/icu_locale_core/))
and as part of the [`icu`](https://docs.rs/icu/latest/icu/) crate. See the latter for more details on the ICU4X project.

The module provides algorithms for parsing a string into a well-formed language or locale identifier
as defined by [`UTS #35: Unicode LDML 3. Unicode Language and Locale Identifiers`]. Additionally
the module provides [`preferences`] interface for operations on locale preferences and conversions
from and to locale unicode extensions.

[`Locale`] is the most common structure to use for storing information about a language,
script, region, variants and extensions. In almost all cases, this struct should be used as the
base unit for all locale management operations.

[`LanguageIdentifier`] is a strict subset of [`Locale`] which can be useful in a narrow range of
cases where [`Unicode Extensions`] are not relevant.

If in doubt, use [`Locale`].

# Examples

```
use icu::locale::Locale;
use icu::locale::{
    locale,
    subtags::{language, region},
};

let mut loc: Locale = locale!("en-US");

assert_eq!(loc.id.language, language!("en"));
assert_eq!(loc.id.script, None);
assert_eq!(loc.id.region, Some(region!("US")));
assert_eq!(loc.id.variants.len(), 0);

loc.id.region = Some(region!("GB"));

assert_eq!(loc, locale!("en-GB"));
```

For more details, see [`Locale`] and [`LanguageIdentifier`].

[`UTS #35: Unicode LDML 3. Unicode Language and Locale Identifiers`]: https://unicode.org/reports/tr35/tr35.html#Unicode_Language_and_Locale_Identifiers
[`ICU4X`]: ../icu/index.html
[`Unicode Extensions`]: extensions

## Modules

### [`icu_locale_core`](icu_locale_core.md)

*3 macros, 4 modules*

### [`data`](data.md)

*1 struct*

### [`extensions`](extensions.md)

*1 enum, 1 struct, 4 modules*

### [`extensions::other`](extensions/other.md)

*1 struct*

### [`extensions::other::Other`](extensions/other/Other.md)

*1 function*

### [`extensions::private`](extensions/private.md)

*1 struct*

### [`extensions::private::Private`](extensions/private/Private.md)

*1 function*

### [`extensions::private::other`](extensions/private/other.md)

*1 struct*

### [`extensions::private::other::Subtag`](extensions/private/other/Subtag.md)

*5 functions*

### [`extensions::transform`](extensions/transform.md)

*1 struct*

### [`extensions::transform::Transform`](extensions/transform/Transform.md)

*1 function*

### [`extensions::transform::fields`](extensions/transform/fields.md)

*1 struct*

### [`extensions::transform::key`](extensions/transform/key.md)

*1 struct*

### [`extensions::transform::key::Key`](extensions/transform/key/Key.md)

*5 functions*

### [`extensions::transform::value`](extensions/transform/value.md)

*1 struct*

### [`extensions::transform::value::Value`](extensions/transform/value/Value.md)

*1 function*

### [`extensions::unicode`](extensions/unicode.md)

*1 struct*

### [`extensions::unicode::Unicode`](extensions/unicode/Unicode.md)

*1 function*

### [`extensions::unicode::attribute`](extensions/unicode/attribute.md)

*1 struct*

### [`extensions::unicode::attribute::Attribute`](extensions/unicode/attribute/Attribute.md)

*5 functions*

### [`extensions::unicode::attributes`](extensions/unicode/attributes.md)

*1 struct*

### [`extensions::unicode::attributes::Attributes`](extensions/unicode/attributes/Attributes.md)

*1 function*

### [`extensions::unicode::key`](extensions/unicode/key.md)

*1 struct*

### [`extensions::unicode::key::Key`](extensions/unicode/key/Key.md)

*5 functions*

### [`extensions::unicode::keywords`](extensions/unicode/keywords.md)

*1 struct*

### [`extensions::unicode::keywords::Keywords`](extensions/unicode/keywords/Keywords.md)

*1 function*

### [`extensions::unicode::subdivision`](extensions/unicode/subdivision.md)

*2 structs*

### [`extensions::unicode::subdivision::SubdivisionId`](extensions/unicode/subdivision/SubdivisionId.md)

*1 function*

### [`extensions::unicode::subdivision::SubdivisionSuffix`](extensions/unicode/subdivision/SubdivisionSuffix.md)

*5 functions*

### [`extensions::unicode::value`](extensions/unicode/value.md)

*1 struct*

### [`extensions::unicode::value::Value`](extensions/unicode/value/Value.md)

*1 function*

### [`langid`](langid.md)

*1 struct*

### [`langid::LanguageIdentifier`](langid/LanguageIdentifier.md)

*3 functions*

### [`locale`](locale.md)

*1 struct*

### [`locale::Locale`](locale/Locale.md)

*3 functions*

### [`parser::errors`](parser/errors.md)

*1 enum*

### [`preferences`](preferences.md)

*1 module, 1 trait*

### [`preferences::extensions`](preferences/extensions.md)

*1 module*

### [`preferences::extensions::unicode`](preferences/extensions/unicode.md)

*2 modules*

### [`preferences::extensions::unicode::errors`](preferences/extensions/unicode/errors.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::calendar`](preferences/extensions/unicode/keywords/calendar.md)

*2 enums*

### [`preferences::extensions::unicode::keywords::collation`](preferences/extensions/unicode/keywords/collation.md)

*3 enums*

### [`preferences::extensions::unicode::keywords::currency`](preferences/extensions/unicode/keywords/currency.md)

*1 struct*

### [`preferences::extensions::unicode::keywords::currency::CurrencyType`](preferences/extensions/unicode/keywords/currency/CurrencyType.md)

*5 functions*

### [`preferences::extensions::unicode::keywords::currency_format`](preferences/extensions/unicode/keywords/currency_format.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::dictionary_break`](preferences/extensions/unicode/keywords/dictionary_break.md)

*1 struct*

### [`preferences::extensions::unicode::keywords::emoji`](preferences/extensions/unicode/keywords/emoji.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::first_day`](preferences/extensions/unicode/keywords/first_day.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::hour_cycle`](preferences/extensions/unicode/keywords/hour_cycle.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::line_break`](preferences/extensions/unicode/keywords/line_break.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::line_break_word`](preferences/extensions/unicode/keywords/line_break_word.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::measurement_system`](preferences/extensions/unicode/keywords/measurement_system.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::measurement_unit_override`](preferences/extensions/unicode/keywords/measurement_unit_override.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::numbering_system`](preferences/extensions/unicode/keywords/numbering_system.md)

*1 struct*

### [`preferences::extensions::unicode::keywords::region_override`](preferences/extensions/unicode/keywords/region_override.md)

*1 struct*

### [`preferences::extensions::unicode::keywords::regional_subdivision`](preferences/extensions/unicode/keywords/regional_subdivision.md)

*1 struct*

### [`preferences::extensions::unicode::keywords::sentence_supression`](preferences/extensions/unicode/keywords/sentence_supression.md)

*1 enum*

### [`preferences::extensions::unicode::keywords::timezone`](preferences/extensions/unicode/keywords/timezone.md)

*1 struct*

### [`preferences::extensions::unicode::keywords::variant`](preferences/extensions/unicode/keywords/variant.md)

*1 enum*

### [`preferences::locale`](preferences/locale.md)

*1 struct*

### [`shortvec`](shortvec.md)

*1 struct*

### [`subtags`](subtags.md)

*1 struct*

### [`subtags::Subtag`](subtags/Subtag.md)

*5 functions*

### [`subtags::language`](subtags/language.md)

*1 struct*

### [`subtags::language::Language`](subtags/language/Language.md)

*5 functions*

### [`subtags::region`](subtags/region.md)

*1 struct*

### [`subtags::region::Region`](subtags/region/Region.md)

*5 functions*

### [`subtags::script`](subtags/script.md)

*1 struct*

### [`subtags::script::Script`](subtags/script/Script.md)

*5 functions*

### [`subtags::variant`](subtags/variant.md)

*1 struct*

### [`subtags::variant::Variant`](subtags/variant/Variant.md)

*5 functions*

### [`subtags::variants`](subtags/variants.md)

*1 struct*

