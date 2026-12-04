**aho_corasick > nfa > contiguous > NFA**

# Module: nfa::contiguous::NFA

## Contents

**Functions**

- [`new`](#new) - Create a new Aho-Corasick contiguous NFA using the default

---

## aho_corasick::nfa::contiguous::NFA::new

*Function*

Create a new Aho-Corasick contiguous NFA using the default
configuration.

Use a [`Builder`] if you want to change the configuration.

```rust
fn new<I, P>(patterns: I) -> Result<NFA, BuildError>
```



