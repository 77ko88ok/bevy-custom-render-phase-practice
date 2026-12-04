**png > encoder > StreamWriter**

# Module: encoder::StreamWriter

## Contents

**Functions**

- [`finish`](#finish) - Consume the stream writer with validation.

---

## png::encoder::StreamWriter::finish

*Function*

Consume the stream writer with validation.

Unlike a simple drop this ensures that the all data was written correctly. When other
validation options (chunk sequencing) had been turned on in the configuration of inner
[`Writer`], then it will also do a check on their correctness. Differently from
[`Writer::finish`], this just `flush`es, returns error if some data is abandoned.

```rust
fn finish(self: Self) -> result::Result<(), EncodingError>
```



