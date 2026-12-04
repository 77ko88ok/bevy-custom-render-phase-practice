**naga > proc > namer > Namer**

# Module: proc::namer::Namer

## Contents

**Functions**

- [`reset`](#reset)

---

## naga::proc::namer::Namer::reset

*Function*

```rust
fn reset(self: & mut Self, module: &crate::Module, reserved_keywords: &'static KeywordSet, builtin_identifiers: &'static KeywordSet, reserved_keywords_case_insensitive: &'static CaseInsensitiveKeywordSet, reserved_prefixes: &[&'static str], output: & mut FastHashMap<NameKey, String>)
```



