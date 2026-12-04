**tracing_subscriber > filter > env > EnvFilter**

# Module: filter::env::EnvFilter

## Contents

**Functions**

- [`builder`](#builder) - Returns a [builder] that can be used to configure a new [`EnvFilter`]
- [`from_default_env`](#from_default_env) - Returns a new `EnvFilter` from the value of the `RUST_LOG` environment
- [`from_env`](#from_env) - Returns a new `EnvFilter` from the value of the given environment
- [`new`](#new) - Returns a new `EnvFilter` from the directives in the given string,
- [`try_from_default_env`](#try_from_default_env) - Returns a new `EnvFilter` from the value of the `RUST_LOG` environment
- [`try_from_env`](#try_from_env) - Returns a new `EnvFilter` from the value of the given environment
- [`try_new`](#try_new) - Returns a new `EnvFilter` from the directives in the given string,

---

## tracing_subscriber::filter::env::EnvFilter::builder

*Function*

Returns a [builder] that can be used to configure a new [`EnvFilter`]
instance.

The [`Builder`] type is used to set additional configurations, such as
[whether regular expressions are enabled](Builder::with_regex) or [the
default directive](Builder::with_default_directive) before parsing an
[`EnvFilter`] from a string or environment variable.

[builder]: https://rust-unofficial.github.io/patterns/patterns/creational/builder.html

```rust
fn builder() -> Builder
```



## tracing_subscriber::filter::env::EnvFilter::from_default_env

*Function*

Returns a new `EnvFilter` from the value of the `RUST_LOG` environment
variable, ignoring any invalid filter directives.

If the environment variable is empty or not set, or if it contains only
invalid directives, a default directive enabling the [`ERROR`] level is
added.

To set additional configuration options prior to parsing the filter, use
the [`Builder`] type instead.

This function is equivalent to the following:

```rust
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

# fn docs() -> EnvFilter {
EnvFilter::builder()
    .with_default_directive(LevelFilter::ERROR.into())
    .from_env_lossy()
# }
```

[`ERROR`]: tracing::Level::ERROR

```rust
fn from_default_env() -> Self
```



## tracing_subscriber::filter::env::EnvFilter::from_env

*Function*

Returns a new `EnvFilter` from the value of the given environment
variable, ignoring any invalid filter directives.

If the environment variable is empty or not set, or if it contains only
invalid directives, a default directive enabling the [`ERROR`] level is
added.

To set additional configuration options prior to parsing the filter, use
the [`Builder`] type instead.

This function is equivalent to the following:

```rust
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

# fn docs() -> EnvFilter {
# let env = "";
EnvFilter::builder()
    .with_default_directive(LevelFilter::ERROR.into())
    .with_env_var(env)
    .from_env_lossy()
# }
```

[`ERROR`]: tracing::Level::ERROR

```rust
fn from_env<A>(env: A) -> Self
```



## tracing_subscriber::filter::env::EnvFilter::new

*Function*

Returns a new `EnvFilter` from the directives in the given string,
ignoring any that are invalid.

If the string is empty or contains only invalid directives, a default
directive enabling the [`ERROR`] level is added.

To set additional configuration options prior to parsing the filter, use
the [`Builder`] type instead.

This function is equivalent to the following:

```rust
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

# fn docs() -> EnvFilter {
# let directives = "";
EnvFilter::builder()
    .with_default_directive(LevelFilter::ERROR.into())
    .parse_lossy(directives)
# }
```

[`ERROR`]: tracing::Level::ERROR

```rust
fn new<S>(directives: S) -> Self
```



## tracing_subscriber::filter::env::EnvFilter::try_from_default_env

*Function*

Returns a new `EnvFilter` from the value of the `RUST_LOG` environment
variable, or an error if the environment variable is unset or contains
any invalid filter directives.

To set additional configuration options prior to parsing the filter, use
the [`Builder`] type instead.

This function is equivalent to the following:

```rust
use tracing_subscriber::EnvFilter;

# fn docs() -> Result<EnvFilter, tracing_subscriber::filter::FromEnvError> {
EnvFilter::builder().try_from_env()
# }
```

```rust
fn try_from_default_env() -> Result<Self, FromEnvError>
```



## tracing_subscriber::filter::env::EnvFilter::try_from_env

*Function*

Returns a new `EnvFilter` from the value of the given environment
variable, or an error if the environment variable is unset or contains
any invalid filter directives.

To set additional configuration options prior to parsing the filter, use
the [`Builder`] type instead.

This function is equivalent to the following:

```rust
use tracing_subscriber::EnvFilter;

# fn docs() -> Result<EnvFilter, tracing_subscriber::filter::FromEnvError> {
# let env = "";
EnvFilter::builder().with_env_var(env).try_from_env()
# }
```

```rust
fn try_from_env<A>(env: A) -> Result<Self, FromEnvError>
```



## tracing_subscriber::filter::env::EnvFilter::try_new

*Function*

Returns a new `EnvFilter` from the directives in the given string,
or an error if any are invalid.

If the string is empty, a default directive enabling the [`ERROR`] level
is added.

To set additional configuration options prior to parsing the filter, use
the [`Builder`] type instead.

This function is equivalent to the following:

```rust
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

# fn docs() -> Result<EnvFilter, tracing_subscriber::filter::ParseError> {
# let directives = "";
EnvFilter::builder()
    .with_default_directive(LevelFilter::ERROR.into())
    .parse(directives)
# }
```

[`ERROR`]: tracing::Level::ERROR

```rust
fn try_new<S>(dirs: S) -> Result<Self, crate::filter::directive::ParseError>
```



