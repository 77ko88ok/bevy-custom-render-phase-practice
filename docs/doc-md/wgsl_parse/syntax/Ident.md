**wgsl_parse > syntax > Ident**

# Module: syntax::Ident

## Contents

**Functions**

- [`rename`](#rename) - Rename all shared instances of the ident
- [`use_count`](#use_count) - Count shared instances of the ident

---

## wgsl_parse::syntax::Ident::rename

*Function*

Rename all shared instances of the ident

```rust
fn rename(self: & mut Self, name: String)
```



## wgsl_parse::syntax::Ident::use_count

*Function*

Count shared instances of the ident

```rust
fn use_count(self: &Self) -> usize
```



