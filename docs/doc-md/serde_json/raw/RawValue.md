**serde_json > raw > RawValue**

# Module: raw::RawValue

## Contents

**Functions**

- [`from_string`](#from_string) - Convert an owned `String` of JSON data to an owned `RawValue`.

---

## serde_json::raw::RawValue::from_string

*Function*

Convert an owned `String` of JSON data to an owned `RawValue`.

This function is equivalent to `serde_json::from_str::<Box<RawValue>>`
except that we avoid an allocation and memcpy if both of the following
are true:

- the input has no leading or trailing whitespace, and
- the input has capacity equal to its length.

```rust
fn from_string(json: String) -> Result<Box<Self>, Error>
```



