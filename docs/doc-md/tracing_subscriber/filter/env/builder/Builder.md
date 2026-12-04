**tracing_subscriber > filter > env > builder > Builder**

# Module: filter::env::builder::Builder

## Contents

**Functions**

- [`from_env`](#from_env) - Returns a new [`EnvFilter`] from the directives in the configured
- [`from_env_lossy`](#from_env_lossy) - Returns a new [`EnvFilter`] from the directives in the configured
- [`parse`](#parse) - Returns a new [`EnvFilter`] from the directives in the given string,
- [`parse_lossy`](#parse_lossy) - Returns a new [`EnvFilter`] from the directives in the given string,
- [`try_from_env`](#try_from_env) - Returns a new [`EnvFilter`] from the directives in the configured
- [`with_default_directive`](#with_default_directive) - Sets a default [filtering directive] that will be added to the filter if
- [`with_regex`](#with_regex) - Sets whether span field values can be matched with regular expressions.

---

## tracing_subscriber::filter::env::builder::Builder::from_env

*Function*

Returns a new [`EnvFilter`] from the directives in the configured
environment variable. If the environment variable is unset, no directive is added.

An error is returned if the environment contains invalid directives.

If the environment variable is empty, then the [default directive]
is used instead.

[default directive]: Self::with_default_directive

```rust
fn from_env(self: &Self) -> Result<EnvFilter, FromEnvError>
```



## tracing_subscriber::filter::env::builder::Builder::from_env_lossy

*Function*

Returns a new [`EnvFilter`] from the directives in the configured
environment variable, ignoring any directives that are invalid.

If the environment variable is empty, then the [default directive]
is used instead.

[default directive]: Self::with_default_directive

```rust
fn from_env_lossy(self: &Self) -> EnvFilter
```



## tracing_subscriber::filter::env::builder::Builder::parse

*Function*

Returns a new [`EnvFilter`] from the directives in the given string,
or an error if any are invalid.

If `parse` is called with an empty string, then the [default directive]
is used instead.

[default directive]: Self::with_default_directive

```rust
fn parse<S>(self: &Self, dirs: S) -> Result<EnvFilter, crate::filter::directive::ParseError>
```



## tracing_subscriber::filter::env::builder::Builder::parse_lossy

*Function*

Returns a new [`EnvFilter`] from the directives in the given string,
*ignoring* any that are invalid.

If `parse_lossy` is called with an empty string, then the
[default directive] is used instead.

[default directive]: Self::with_default_directive

```rust
fn parse_lossy<S>(self: &Self, dirs: S) -> EnvFilter
```



## tracing_subscriber::filter::env::builder::Builder::try_from_env

*Function*

Returns a new [`EnvFilter`] from the directives in the configured
environment variable, or an error if the environment variable is not set
or contains invalid directives.

If the environment variable is empty, then the [default directive]
is used instead.

[default directive]: Self::with_default_directive

```rust
fn try_from_env(self: &Self) -> Result<EnvFilter, FromEnvError>
```



## tracing_subscriber::filter::env::builder::Builder::with_default_directive

*Function*

Sets a default [filtering directive] that will be added to the filter if
the parsed string or environment variable contains no filter directives.

By default, there is no default directive.

# Examples

If [`parse`], [`parse_lossy`], [`from_env`], or [`from_env_lossy`] are
called with an empty string or environment variable, the default
directive is used instead:

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

let filter = EnvFilter::builder()
    .with_default_directive(LevelFilter::INFO.into())
    .parse("")?;

assert_eq!(format!("{}", filter), "info");
# Ok(()) }
```

Note that the `lossy` variants ([`parse_lossy`] and [`from_env_lossy`])
will ignore any invalid directives. If all directives in a filter
string or environment variable are invalid, those methods will also use
the default directive:

```rust
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

let filter = EnvFilter::builder()
    .with_default_directive(LevelFilter::INFO.into())
    .parse_lossy("some_target=fake level,foo::bar=lolwut");

assert_eq!(format!("{}", filter), "info");
```


If the string or environment variable contains valid filtering
directives, the default directive is not used:

```rust
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

let filter = EnvFilter::builder()
    .with_default_directive(LevelFilter::INFO.into())
    .parse_lossy("foo=trace");

// The default directive is *not* used:
assert_eq!(format!("{}", filter), "foo=trace");
```

Parsing a more complex default directive from a string:

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

let default = "myapp=debug".parse()
    .expect("hard-coded default directive should be valid");

let filter = EnvFilter::builder()
    .with_default_directive(default)
    .parse("")?;

assert_eq!(format!("{}", filter), "myapp=debug");
# Ok(()) }
```

[`parse_lossy`]: Self::parse_lossy
[`from_env_lossy`]: Self::from_env_lossy
[`parse`]: Self::parse
[`from_env`]: Self::from_env

```rust
fn with_default_directive(self: Self, default_directive: Directive) -> Self
```



## tracing_subscriber::filter::env::builder::Builder::with_regex

*Function*

Sets whether span field values can be matched with regular expressions.

If this is `true`, field filter directives will be interpreted as
regular expressions if they are not able to be interpreted as a `bool`,
`i64`, `u64`, or `f64` literal. If this is `false,` those field values
will be interpreted as literal [`std::fmt::Debug`] output instead.

By default, regular expressions are enabled.

**Note**: when [`EnvFilter`]s are constructed from untrusted inputs,
disabling regular expressions is strongly encouraged.

```rust
fn with_regex(self: Self, regex: bool) -> Self
```



