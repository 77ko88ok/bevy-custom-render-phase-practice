**taffy > tree > cache**

# Module: tree::cache

## Contents

**Structs**

- [`Cache`](#cache) - A cache for caching the results of a sizing a Grid Item or Flexbox Item

**Enums**

- [`ClearState`](#clearstate) - Clear operation outcome. See [`Cache::clear`]

---

## taffy::tree::cache::Cache

*Struct*

A cache for caching the results of a sizing a Grid Item or Flexbox Item

**Methods:**

- `fn new() -> Self` - Create a new empty cache
- `fn get(self: & mut Self, input: &LayoutInput) -> Option<LayoutOutput>` - Try to retrieve a cached result from the cache
- `fn store(self: & mut Self, input: &LayoutInput, layout_output: LayoutOutput)` - Store a computed size in the cache
- `fn clear(self: & mut Self) -> ClearState` - Clear all cache entries and reports clear operation outcome ([`ClearState`])
- `fn is_empty(self: &Self) -> bool` - Returns true if all cache entries are None, else false

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## taffy::tree::cache::ClearState

*Enum*

Clear operation outcome. See [`Cache::clear`]

**Variants:**
- `Cleared` - Cleared some values
- `AlreadyEmpty` - Everything was already cleared



