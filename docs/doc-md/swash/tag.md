**swash > tag**

# Module: tag

## Contents

**Functions**

- [`tag_from_bytes`](#tag_from_bytes) - Creates a tag from four bytes.
- [`tag_from_str_lossy`](#tag_from_str_lossy) - Creates a tag from the first four bytes of a string, inserting

**Type Aliases**

- [`Tag`](#tag) - Four byte tag value.

---

## swash::tag::Tag

*Type Alias*: `u32`

Four byte tag value.



## swash::tag::tag_from_bytes

*Function*

Creates a tag from four bytes.

```rust
fn tag_from_bytes(bytes: &[u8; 4]) -> Tag
```



## swash::tag::tag_from_str_lossy

*Function*

Creates a tag from the first four bytes of a string, inserting
spaces for any missing bytes.

```rust
fn tag_from_str_lossy(s: &str) -> Tag
```



