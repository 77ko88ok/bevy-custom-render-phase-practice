**parlance > script > Script**

# Module: script::Script

## Contents

**Functions**

- [`from_bytes`](#from_bytes) - Creates a `Script` from raw ISO 15924 bytes.

---

## parlance::script::Script::from_bytes

*Function*

Creates a `Script` from raw ISO 15924 bytes.

The input must be four ASCII bytes in canonical form. This function does not validate.

The ASCII bytes can be provided as a byte array literal:
```
# use parlance::Script;
const LATIN: Script = Script::from_bytes(*b"Latn");
```

```rust
fn from_bytes(raw: [u8; 4]) -> Self
```



