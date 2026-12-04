**anstyle_query > windows**

# Module: windows

## Contents

**Functions**

- [`enable_ansi_colors`](#enable_ansi_colors) - Enable ANSI escape codes ([`ENABLE_VIRTUAL_TERMINAL_PROCESSING`](https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences#output-sequences))
- [`enable_virtual_terminal_processing`](#enable_virtual_terminal_processing) - Raw `ENABLE_VIRTUAL_TERMINAL_PROCESSING` on stdout/stderr

---

## anstyle_query::windows::enable_ansi_colors

*Function*

Enable ANSI escape codes ([`ENABLE_VIRTUAL_TERMINAL_PROCESSING`](https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences#output-sequences))

For non-windows systems, returns `None`

```rust
fn enable_ansi_colors() -> Option<bool>
```



## anstyle_query::windows::enable_virtual_terminal_processing

*Function*

Raw `ENABLE_VIRTUAL_TERMINAL_PROCESSING` on stdout/stderr

```rust
fn enable_virtual_terminal_processing() -> std::io::Result<()>
```



