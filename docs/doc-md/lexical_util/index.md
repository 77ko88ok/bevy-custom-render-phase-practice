# lexical_util

Shared utilities for lexical conversion routines.

These are not meant to be used publicly for any numeric
conversion routines, but provide optimized math routines,
format packed struct definitions, and custom iterators
for all workspaces.

# Features

* `power-of-two` - Add support for parsing and writing power-of-two integer
  strings.
* `radix` - Add support for parsing and writing strings of any radix.
* `format` - Add support for custom number formats.
* `write-integers` - Add support for writing integers (used for
  [`lexical-write-integer`]).
* `write-floats` - Add support for writing floats (used for
  [`lexical-write-float`]).
* `parse-integers` - Add support for parsing integers (used for
  [`lexical-parse-integer`]).
* `parse-floats` - Add support for parsing floats (used for
  [`lexical-write-float`]).
* `compact` - Reduce code size at the cost of performance.
* `f16` - Enable support for half-precision [`f16`][`ieee-f16`] and
  [`bf16`][`brain-float`] floats.
* `std` (Default) - Disable to allow use in a [`no_std`] environment.

[`no_std`]: https://docs.rust-embedded.org/book/intro/no-std.html
[`ieee-f16`]: https://en.wikipedia.org/wiki/Half-precision_floating-point_format
[`brain-float`]: https://en.wikipedia.org/wiki/Bfloat16_floating-point_format

# Public API

[`lexical-util`] mainly exists as an implementation detail for
the other lexical crates, although its API is mostly stable. If you would
like to use a high-level API that writes to and parses from [`String`] and
[`str`], respectively, please look at [`lexical`] instead. If you would like
an API that supports multiple numeric conversions without a dependency on
[`alloc`], please look at [`lexical-core`] instead.

<div class="warning">

Any undocumented, implementation details may change release-to-release
without major or minor version changes. Use internal implementation details
at your own risk. Any changes other than to [`NumberFormatBuilder`],
[`NumberFormat`], [`mod@format`], and [`mod@options`] will not be considered
a breaking change.

</div>

# Version Support

The minimum, standard, required version is [`1.63.0`][`rust-1.63.0`], for
const generic support. Older versions of lexical support older Rust
versions.

# Safety Guarantees

For a detailed breakdown on the use of [`unsafe`], how and why our traits
are implemented safely, and how to verify this, see [`Safety`].

[`lexical`]: https://crates.io/crates/lexical
[`lexical-parse-float`]: https://crates.io/crates/lexical-parse-float
[`lexical-parse-integer`]: https://crates.io/crates/lexical-parse-integer
[`lexical-write-float`]: https://crates.io/crates/lexical-write-float
[`lexical-write-integer`]: https://crates.io/crates/lexical-write-integer
[`lexical-core`]: https://crates.io/crates/lexical-core
[`lexical-util`]: https://crates.io/crates/lexical-util
[`rust-1.63.0`]: https://blog.rust-lang.org/2022/08/11/Rust-1.63.0.html
[`alloc`]: https://doc.rust-lang.org/alloc/
[`String`]: https://doc.rust-lang.org/alloc/string/struct.String.html
[`Safety`]: https://github.com/Alexhuszagh/rust-lexical/blob/main/lexical-util/docs/Safety.md
[`unsafe`]: https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html

## Modules

### [`lexical_util`](lexical_util.md)

*12 modules, 4 macros*

### [`algorithm`](algorithm.md)

*4 functions*

### [`ascii`](ascii.md)

*4 functions*

### [`digit`](digit.md)

*7 functions*

### [`div128`](div128.md)

*5 functions*

### [`extended_float`](extended_float.md)

*1 struct*

### [`feature_format`](feature_format.md)

*1 struct*

### [`feature_format::NumberFormat`](feature_format/NumberFormat.md)

*43 functions*

### [`format`](format.md)

*1 constant, 2 functions*

### [`format_builder`](format_builder.md)

*1 struct*

### [`format_builder::NumberFormatBuilder`](format_builder/NumberFormatBuilder.md)

*76 functions*

### [`iterator`](iterator.md)

*2 traits*

### [`mul`](mul.md)

*2 functions*

### [`num`](num.md)

*1 function, 8 traits*

### [`options`](options.md)

*2 traits, 84 constants*

### [`prebuilt_formats`](prebuilt_formats.md)

*145 constants*

### [`result`](result.md)

*1 type alias*

### [`skip`](skip.md)

*1 trait, 5 structs*

### [`step`](step.md)

*3 functions*

