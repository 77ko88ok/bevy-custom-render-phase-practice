**taffy > style > compact_length > CompactLength**

# Module: style::compact_length::CompactLength

## Contents

**Functions**

- [`auto`](#auto) - The dimension should be automatically computed according to algorithm-specific rules
- [`max_content`](#max_content) - The size should be the "max-content" size.
- [`min_content`](#min_content) - The size should be the "min-content" size.

---

## taffy::style::compact_length::CompactLength::auto

*Function*

The dimension should be automatically computed according to algorithm-specific rules
regarding the default size of boxes.

```rust
fn auto() -> Self
```



## taffy::style::compact_length::CompactLength::max_content

*Function*

The size should be the "max-content" size.
This is the smallest size that can fit the item's contents with NO soft line-wrapping opportunities taken

```rust
fn max_content() -> Self
```



## taffy::style::compact_length::CompactLength::min_content

*Function*

The size should be the "min-content" size.
This is the smallest size that can fit the item's contents with ALL soft line-wrapping opportunities taken

```rust
fn min_content() -> Self
```



