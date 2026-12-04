**wgpu_types > backend > Dx12SwapchainKind**

# Module: backend::Dx12SwapchainKind

## Contents

**Functions**

- [`from_env`](#from_env) - Choose which presentation system to use from the environment variable `WGPU_DX12_PRESENTATION_SYSTEM`.

---

## wgpu_types::backend::Dx12SwapchainKind::from_env

*Function*

Choose which presentation system to use from the environment variable `WGPU_DX12_PRESENTATION_SYSTEM`.

Valid values, case insensitive:
- `DxgiFromVisual` or `Visual`
- `DxgiFromHwnd` or `Hwnd` for [`Self::DxgiFromHwnd`]

```rust
fn from_env() -> Option<Self>
```



