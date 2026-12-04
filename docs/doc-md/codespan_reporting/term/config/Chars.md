**codespan_reporting > term > config > Chars**

# Module: term::config::Chars

## Contents

**Functions**

- [`ascii`](#ascii) - A character set that only uses ASCII characters.

---

## codespan_reporting::term::config::Chars::ascii

*Function*

A character set that only uses ASCII characters.

This is useful if your terminal's font does not support box drawing
characters well and results in output that looks similar to rustc's
diagnostic output.

```rust
fn ascii() -> Chars
```



