**fontique > source_cache**

# Module: source_cache

## Contents

**Structs**

- [`SourceCache`](#sourcecache) - Cache for font data loaded from the file system.
- [`SourceCacheOptions`](#sourcecacheoptions) - Options for a [source cache].

---

## fontique::source_cache::SourceCache

*Struct*

Cache for font data loaded from the file system.

**Methods:**

- `fn new(options: SourceCacheOptions) -> Self` - Creates an empty cache with the given [options].
- `fn new_shared() -> Self` - Creates an empty cache that is suitable for multi-threaded use.
- `fn make_shared(self: & mut Self)` - Turns an unshared cache into a shared cache that can used to ensure that fonts only get loaded once
- `fn get(self: & mut Self, source: &SourceInfo) -> Option<Blob<u8>>` - Returns the [blob] for the given font data, attempting to load
- `fn prune(self: & mut Self, max_age: u64, prune_failed: bool)` - Removes all cached blobs that have not been accessed in the last

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## fontique::source_cache::SourceCacheOptions

*Struct*

Options for a [source cache].

[source cache]: SourceCache

**Fields:**
- `shared: bool` - If true, the source cache will use a secondary shared cache

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



