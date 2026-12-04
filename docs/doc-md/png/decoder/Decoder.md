**png > decoder > Decoder**

# Module: decoder::Decoder

## Contents

**Functions**

- [`read_info`](#read_info) - Reads all meta data until the first IDAT chunk

---

## png::decoder::Decoder::read_info

*Function*

Reads all meta data until the first IDAT chunk

```rust
fn read_info(self: Self) -> Result<Reader<R>, DecodingError>
```



