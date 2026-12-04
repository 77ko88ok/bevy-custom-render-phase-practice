**wgpu_types > backend > NoopBackendOptions**

# Module: backend::NoopBackendOptions

## Contents

**Functions**

- [`from_env_or_default`](#from_env_or_default) - Choose whether the noop backend is enabled from the environment.

---

## wgpu_types::backend::NoopBackendOptions::from_env_or_default

*Function*

Choose whether the noop backend is enabled from the environment.

It will be enabled if the environment variable `WGPU_NOOP_BACKEND` has the value `1`
and not otherwise. Future versions may assign other meanings to other values.

```rust
fn from_env_or_default() -> Self
```



