**fontique > collection**

# Module: collection

## Contents

**Structs**

- [`Collection`](#collection) - Collection of fonts.
- [`CollectionOptions`](#collectionoptions) - Options for a [font collection](Collection).

---

## fontique::collection::Collection

*Struct*

Collection of fonts.

**Methods:**

- `fn new(options: CollectionOptions) -> Self` - Creates a new collection with the given options.
- `fn make_shared(self: & mut Self)` - Converts an unshared collection into a shared collection
- `fn load_system_fonts(self: & mut Self)` - Load system fonts. If system fonts are already loaded then this does nothing.
- `fn load_fonts_from_paths<impl AsRef<Path>, impl IntoIterator<Item = impl AsRef<Path>>>(self: & mut Self, paths: impl Trait)` - Loads all fonts contained within the specified directory(s)
- `fn family_names(self: & mut Self) -> impl Trait` - Returns an iterator over all available family names in the collection.
- `fn family_id(self: & mut Self, name: &str) -> Option<FamilyId>` - Returns the family identifier for the given family name.
- `fn family_name(self: & mut Self, id: FamilyId) -> Option<&str>` - Returns the family name for the given family identifier.
- `fn family(self: & mut Self, id: FamilyId) -> Option<FamilyInfo>` - Returns the family object for the given family identifier.
- `fn family_by_name(self: & mut Self, name: &str) -> Option<FamilyInfo>` - Returns the family object for the given name.
- `fn generic_families(self: & mut Self, family: GenericFamily) -> impl Trait` - Returns an iterator over the family identifiers for the given
- `fn set_generic_families<impl Iterator<Item = FamilyId>>(self: & mut Self, generic: GenericFamily, families: impl Trait)` - Replaces the set of family identifiers associated with the given generic
- `fn append_generic_families<impl Iterator<Item = FamilyId>>(self: & mut Self, generic: GenericFamily, families: impl Trait)` - Appends the set of family identifiers to the given generic family.
- `fn fallback_families<impl Into<FallbackKey>>(self: & mut Self, key: impl Trait) -> impl Trait` - Returns an iterator over the fallback families for the given
- `fn set_fallbacks<impl Into<FallbackKey>, impl Iterator<Item = FamilyId>>(self: & mut Self, key: impl Trait, families: impl Trait) -> bool` - Replaces the set of family identifiers associated with the fallback
- `fn append_fallbacks<impl Into<FallbackKey>, impl Iterator<Item = FamilyId>>(self: & mut Self, key: impl Trait, families: impl Trait) -> bool` - Appends the set of family identifiers to the given fallback key.
- `fn query<'a>(self: &'a  mut Self, source_cache: &'a  mut SourceCache) -> Query<'a>` - Returns an object for selecting fonts from this collection.
- `fn register_fonts(self: & mut Self, data: Blob<u8>, info_override: Option<FontInfoOverride>) -> Vec<(FamilyId, Vec<FontInfo>)>` - Registers all fonts that exist in the given data.
- `fn unregister_font(self: & mut Self, family: FamilyId, width: FontWidth, style: FontStyle, weight: FontWeight) -> bool` - Unregisters the font with the given attributes from the given family.
- `fn clear(self: & mut Self)` - Clears this collection. Un-registers all fonts previously registered via

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## fontique::collection::CollectionOptions

*Struct*

Options for a [font collection](Collection).

**Fields:**
- `shared: bool` - If true, the font collection will use a secondary shared store
- `system_fonts: bool` - If true, the font collection will provide access to system fonts

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



