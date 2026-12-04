**wgpu_naga_bridge**

# Module: wgpu_naga_bridge

## Contents

**Functions**

- [`create_validator`](#create_validator) - Create a [`naga::valid::Validator`] configured for the given feature set.
- [`features_to_naga_capabilities`](#features_to_naga_capabilities) - Map [`wgt::Features`] and [`wgt::DownlevelFlags`] to [`naga::valid::Capabilities`].
- [`map_naga_stage`](#map_naga_stage) - Map a [`naga::ShaderStage`] to the corresponding [`wgt::ShaderStages`] flag.
- [`map_storage_format_from_naga`](#map_storage_format_from_naga) - Map a [`naga::StorageFormat`] to the corresponding [`wgt::TextureFormat`].
- [`map_storage_format_to_naga`](#map_storage_format_to_naga) - Map a [`wgt::TextureFormat`] to the corresponding [`naga::StorageFormat`], if any.

---

## wgpu_naga_bridge::create_validator

*Function*

Create a [`naga::valid::Validator`] configured for the given feature set.

```rust
fn create_validator(features: wgt::Features, downlevel: wgt::DownlevelFlags, flags: naga::valid::ValidationFlags) -> naga::valid::Validator
```



## wgpu_naga_bridge::features_to_naga_capabilities

*Function*

Map [`wgt::Features`] and [`wgt::DownlevelFlags`] to [`naga::valid::Capabilities`].

```rust
fn features_to_naga_capabilities(features: wgt::Features, downlevel: wgt::DownlevelFlags) -> naga::valid::Capabilities
```



## wgpu_naga_bridge::map_naga_stage

*Function*

Map a [`naga::ShaderStage`] to the corresponding [`wgt::ShaderStages`] flag.

```rust
fn map_naga_stage(stage: naga::ShaderStage) -> wgt::ShaderStages
```



## wgpu_naga_bridge::map_storage_format_from_naga

*Function*

Map a [`naga::StorageFormat`] to the corresponding [`wgt::TextureFormat`].

```rust
fn map_storage_format_from_naga(format: naga::StorageFormat) -> wgt::TextureFormat
```



## wgpu_naga_bridge::map_storage_format_to_naga

*Function*

Map a [`wgt::TextureFormat`] to the corresponding [`naga::StorageFormat`], if any.

```rust
fn map_storage_format_to_naga(format: wgt::TextureFormat) -> Option<naga::StorageFormat>
```



