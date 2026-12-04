**anstyle_wincon > ansi**

# Module: ansi

## Contents

**Functions**

- [`write_colored`](#write_colored) - Write ANSI colored text to the stream

---

## anstyle_wincon::ansi::write_colored

*Function*

Write ANSI colored text to the stream

```rust
fn write_colored<S>(stream: & mut S, fg: Option<anstyle::AnsiColor>, bg: Option<anstyle::AnsiColor>, data: &[u8]) -> std::io::Result<usize>
```



