**wgpu_types > backend > Dx12AgilitySDKLoadFailure**

# Module: backend::Dx12AgilitySDKLoadFailure

## Contents

**Functions**

- [`from_env`](#from_env) - Read the load failure behavior from the environment variable

---

## wgpu_types::backend::Dx12AgilitySDKLoadFailure::from_env

*Function*

Read the load failure behavior from the environment variable
`WGPU_DX12_AGILITY_SDK_REQUIRE`.

When set to `1`, returns [`Error`](Self::Error).
When set to `0`, returns [`Fallback`](Self::Fallback).

```rust
fn from_env() -> Option<Self>
```



