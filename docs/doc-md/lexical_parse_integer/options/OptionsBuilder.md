**lexical_parse_integer > options > OptionsBuilder**

# Module: options::OptionsBuilder

## Contents

**Functions**

- [`is_valid`](#is_valid) - Check if the builder state is valid (always [`true`]).
- [`no_multi_digit`](#no_multi_digit) - Set if we disable the use of multi-digit optimizations.

---

## lexical_parse_integer::options::OptionsBuilder::is_valid

*Function*

Check if the builder state is valid (always [`true`]).

```rust
fn is_valid(self: &Self) -> bool
```



## lexical_parse_integer::options::OptionsBuilder::no_multi_digit

*Function*

Set if we disable the use of multi-digit optimizations.

Defaults to [`true`].

# Examples

```rust
use lexical_parse_integer::Options;

const OPTIONS: Options = Options::builder()
    .no_multi_digit(false)
    .build_strict();
assert_eq!(OPTIONS.get_no_multi_digit(), false);
```

```rust
fn no_multi_digit(self: Self, no_multi_digit: bool) -> Self
```



