**tracing_subscriber > filter > env > builder**

# Module: filter::env::builder

## Contents

**Structs**

- [`Builder`](#builder) - A [builder] for constructing new [`EnvFilter`]s.

---

## tracing_subscriber::filter::env::builder::Builder

*Struct*

A [builder] for constructing new [`EnvFilter`]s.

[builder]: https://rust-unofficial.github.io/patterns/patterns/creational/builder.html

**Methods:**

- `fn with_regex(self: Self, regex: bool) -> Self` - Sets whether span field values can be matched with regular expressions.
- `fn with_default_directive(self: Self, default_directive: Directive) -> Self` - Sets a default [filtering directive] that will be added to the filter if
- `fn with_env_var<impl ToString>(self: Self, var: impl Trait) -> Self` - Sets the name of the environment variable used by the [`from_env`],
- `fn parse_lossy<S>(self: &Self, dirs: S) -> EnvFilter` - Returns a new [`EnvFilter`] from the directives in the given string,
- `fn parse<S>(self: &Self, dirs: S) -> Result<EnvFilter, crate::filter::directive::ParseError>` - Returns a new [`EnvFilter`] from the directives in the given string,
- `fn from_env_lossy(self: &Self) -> EnvFilter` - Returns a new [`EnvFilter`] from the directives in the configured
- `fn from_env(self: &Self) -> Result<EnvFilter, FromEnvError>` - Returns a new [`EnvFilter`] from the directives in the configured
- `fn try_from_env(self: &Self) -> Result<EnvFilter, FromEnvError>` - Returns a new [`EnvFilter`] from the directives in the configured

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



