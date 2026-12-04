**fontique > collection > Collection**

# Module: collection::Collection

## Contents

**Functions**

- [`query`](#query) - Returns an object for selecting fonts from this collection.
- [`register_fonts`](#register_fonts) - Registers all fonts that exist in the given data.

---

## fontique::collection::Collection::query

*Function*

Returns an object for selecting fonts from this collection.

```rust
fn query<'a>(self: &'a  mut Self, source_cache: &'a  mut SourceCache) -> Query<'a>
```



## fontique::collection::Collection::register_fonts

*Function*

Registers all fonts that exist in the given data.

Returns a list of pairs each containing the family identifier and fonts
added to that family.

Optionally, you can override various aspects of the font's metadata.

```rust
fn register_fonts(self: & mut Self, data: Blob<u8>, info_override: Option<FontInfoOverride>) -> Vec<(FamilyId, Vec<FontInfo>)>
```



