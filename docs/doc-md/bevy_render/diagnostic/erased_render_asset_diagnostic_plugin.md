**bevy_render > diagnostic > erased_render_asset_diagnostic_plugin**

# Module: diagnostic::erased_render_asset_diagnostic_plugin

## Contents

**Structs**

- [`ErasedRenderAssetDiagnosticPlugin`](#erasedrenderassetdiagnosticplugin) - Collects diagnostics for a [`ErasedRenderAsset`].

---

## bevy_render::diagnostic::erased_render_asset_diagnostic_plugin::ErasedRenderAssetDiagnosticPlugin

*Struct*

Collects diagnostics for a [`ErasedRenderAsset`].

If the [`ErasedRenderAsset::ErasedAsset`] is shared between other
[`ErasedRenderAsset`], they all will report the same number.

**Generic Parameters:**
- A

**Methods:**

- `fn new(suffix: &'static str) -> Self`
- `fn render_asset_diagnostic_path() -> DiagnosticPath`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut bevy_app::App)`



