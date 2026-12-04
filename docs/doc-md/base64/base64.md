**base64**

# Module: base64

## Contents

**Modules**

- [`alphabet`](#alphabet) - Provides [Alphabet] and constants for alphabets commonly used in the wild.
- [`display`](#display) - Enables base64'd output anywhere you might use a `Display` implementation, like a format string.
- [`engine`](#engine) - Provides the [Engine] abstraction and out of the box implementations.
- [`prelude`](#prelude) - Preconfigured engines for common use cases.
- [`read`](#read) - Implementations of `io::Read` to transparently decode base64.
- [`write`](#write) - Implementations of `io::Write` to transparently handle base64.

---

## Module: alphabet

Provides [Alphabet] and constants for alphabets commonly used in the wild.



## Module: display

Enables base64'd output anywhere you might use a `Display` implementation, like a format string.

```
use base64::{display::Base64Display, engine::general_purpose::STANDARD};

let data = vec![0x0, 0x1, 0x2, 0x3];
let wrapper = Base64Display::new(&data, &STANDARD);

assert_eq!("base64: AAECAw==", format!("base64: {}", wrapper));
```



## Module: engine

Provides the [Engine] abstraction and out of the box implementations.



## Module: prelude

Preconfigured engines for common use cases.

These are re-exports of `const` engines in [crate::engine::general_purpose], renamed with a `BASE64_`
prefix for those who prefer to `use` the entire path to a name.

All of these engine presets enforce no trailing bits when decoding.

# Examples

```
use base64::prelude::{Engine as _, BASE64_STANDARD_NO_PAD};

assert_eq!("c29tZSBieXRlcw", &BASE64_STANDARD_NO_PAD.encode(b"some bytes"));
```



## Module: read

Implementations of `io::Read` to transparently decode base64.



## Module: write

Implementations of `io::Write` to transparently handle base64.



