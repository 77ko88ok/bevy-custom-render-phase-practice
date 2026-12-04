**ron > options > Options**

# Module: options::Options

## Contents

**Functions**

- [`to_io_writer`](#to_io_writer) - Serializes `value` into `writer`.
- [`to_io_writer_pretty`](#to_io_writer_pretty) - Serializes `value` into `writer` in a pretty way.
- [`to_string_pretty`](#to_string_pretty) - Serializes `value` in the recommended RON layout in a pretty way.
- [`to_writer_pretty`](#to_writer_pretty) - Serializes `value` into `writer` in a pretty way.

---

## ron::options::Options::to_io_writer

*Function*

Serializes `value` into `writer`.

This function does not generate any newlines or nice formatting;
if you want that, you can use
[`to_io_writer_pretty`][Self::to_io_writer_pretty] instead.

```rust
fn to_io_writer<W, T>(self: &Self, writer: W, value: &T) -> Result<()>
```



## ron::options::Options::to_io_writer_pretty

*Function*

Serializes `value` into `writer` in a pretty way.

```rust
fn to_io_writer_pretty<W, T>(self: &Self, writer: W, value: &T, config: PrettyConfig) -> Result<()>
```



## ron::options::Options::to_string_pretty

*Function*

Serializes `value` in the recommended RON layout in a pretty way.

```rust
fn to_string_pretty<T>(self: &Self, value: &T, config: PrettyConfig) -> Result<String>
```



## ron::options::Options::to_writer_pretty

*Function*

Serializes `value` into `writer` in a pretty way.

```rust
fn to_writer_pretty<W, T>(self: &Self, writer: W, value: &T, config: PrettyConfig) -> Result<()>
```



