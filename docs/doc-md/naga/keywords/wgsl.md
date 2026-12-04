**naga > keywords > wgsl**

# Module: keywords::wgsl

## Contents

**Statics**

- [`BUILTIN_IDENTIFIER_SET`](#builtin_identifier_set)
- [`RESERVED_SET`](#reserved_set) - The above set of reserved keywords, turned into a cached HashSet. This saves

**Constants**

- [`BUILTIN_IDENTIFIERS`](#builtin_identifiers) - Shadowable words that the WGSL backend should avoid using for declarations.
- [`RESERVED`](#reserved)

---

## naga::keywords::wgsl::BUILTIN_IDENTIFIERS

*Constant*: `&[&str]`

Shadowable words that the WGSL backend should avoid using for declarations.

Includes:
- [6.9. Predeclared Types and Type-Generators]
- [6.3.1. Predeclared enumerants]
- [17. Built-in Functions]

This set must be separate from the [`RESERVED`] set above since the
[`Namer`](crate::proc::Namer) must ignore these identifiers if they appear
as struct member names. This is because this set contains `fract` and `exp`
which are also names used by return types of the `frexp` and `modf` built-in functions.

[6.9. Predeclared Types and Type-Generators]: https://www.w3.org/TR/WGSL/#predeclared-types
[6.3.1. Predeclared enumerants]: https://www.w3.org/TR/WGSL/#predeclared-enumerants
[17. Built-in Functions]: https://www.w3.org/TR/WGSL/#builtin-functions



## naga::keywords::wgsl::BUILTIN_IDENTIFIER_SET

*Static*

```rust
static BUILTIN_IDENTIFIER_SET: crate::racy_lock::RacyLock<crate::proc::KeywordSet>
```



## naga::keywords::wgsl::RESERVED

*Constant*: `&[&str]`



## naga::keywords::wgsl::RESERVED_SET

*Static*

The above set of reserved keywords, turned into a cached HashSet. This saves
significant time during [`Namer::reset`](crate::proc::Namer::reset).

See <https://github.com/gfx-rs/wgpu/pull/7338> for benchmarks.

```rust
static RESERVED_SET: crate::racy_lock::RacyLock<crate::proc::KeywordSet>
```



