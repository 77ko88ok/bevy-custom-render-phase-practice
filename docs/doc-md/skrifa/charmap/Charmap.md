**skrifa > charmap > Charmap**

# Module: charmap::Charmap

## Contents

**Functions**

- [`mappings`](#mappings) - Returns an iterator over all mappings of codepoint to nominal glyph
- [`variant_mappings`](#variant_mappings) - Returns an iterator over all mappings of character and variation

---

## skrifa::charmap::Charmap::mappings

*Function*

Returns an iterator over all mappings of codepoint to nominal glyph
identifiers in the character map.

```rust
fn mappings(self: &Self) -> Mappings<'a>
```



## skrifa::charmap::Charmap::variant_mappings

*Function*

Returns an iterator over all mappings of character and variation
selector to nominal glyph identifier in the character map.

```rust
fn variant_mappings(self: &Self) -> VariantMappings<'a>
```



