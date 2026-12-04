**swash > text > cluster > cluster > CharCluster**

# Module: text::cluster::cluster::CharCluster

## Contents

**Functions**

- [`map`](#map) - Applies a nominal glyph identifier mapping to the cluster, returning

---

## swash::text::cluster::cluster::CharCluster::map

*Function*

Applies a nominal glyph identifier mapping to the cluster, returning
a result indicating the status of the mapping.

```rust
fn map<impl Fn(char) -> GlyphId>(self: & mut Self, f: impl Trait) -> Status
```



