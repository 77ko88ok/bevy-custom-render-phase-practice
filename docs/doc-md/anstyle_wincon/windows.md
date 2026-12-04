**anstyle_wincon > windows**

# Module: windows

## Contents

**Functions**

- [`get_colors`](#get_colors) - Get the colors currently active on the console
- [`set_colors`](#set_colors) - Apply colors to future writes
- [`stderr_initial_colors`](#stderr_initial_colors) - Cached [`get_colors`] call for [`std::io::stderr`]
- [`stdout_initial_colors`](#stdout_initial_colors) - Cached [`get_colors`] call for [`std::io::stdout`]

---

## anstyle_wincon::windows::get_colors

*Function*

Get the colors currently active on the console

```rust
fn get_colors<S>(stream: &S) -> std::io::Result<(anstyle::AnsiColor, anstyle::AnsiColor)>
```



## anstyle_wincon::windows::set_colors

*Function*

Apply colors to future writes

**Note:** Make sure any buffers are first flushed or else these colors will apply

```rust
fn set_colors<S>(stream: & mut S, fg: anstyle::AnsiColor, bg: anstyle::AnsiColor) -> std::io::Result<()>
```



## anstyle_wincon::windows::stderr_initial_colors

*Function*

Cached [`get_colors`] call for [`std::io::stderr`]

```rust
fn stderr_initial_colors() -> std::io::Result<(anstyle::AnsiColor, anstyle::AnsiColor)>
```



## anstyle_wincon::windows::stdout_initial_colors

*Function*

Cached [`get_colors`] call for [`std::io::stdout`]

```rust
fn stdout_initial_colors() -> std::io::Result<(anstyle::AnsiColor, anstyle::AnsiColor)>
```



