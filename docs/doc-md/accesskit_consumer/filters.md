**accesskit_consumer > filters**

# Module: filters

## Contents

**Enums**

- [`FilterResult`](#filterresult)

**Functions**

- [`common_filter`](#common_filter)
- [`common_filter_with_root_exception`](#common_filter_with_root_exception)

---

## accesskit_consumer::filters::FilterResult

*Enum*

**Variants:**
- `Include`
- `ExcludeNode`
- `ExcludeSubtree`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## accesskit_consumer::filters::common_filter

*Function*

```rust
fn common_filter(node: &crate::node::Node) -> FilterResult
```



## accesskit_consumer::filters::common_filter_with_root_exception

*Function*

```rust
fn common_filter_with_root_exception(node: &crate::node::Node) -> FilterResult
```



