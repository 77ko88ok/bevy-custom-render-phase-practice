**bevy_asset > processor > AssetProcessor**

# Module: processor::AssetProcessor

## Contents

**Functions**

- [`register_processor`](#register_processor) - Register a new asset processor.
- [`set_default_processor`](#set_default_processor) - Set the default processor for the given `extension`. Make sure `P` is registered with [`AssetProcessor::register_processor`].
- [`write_default_meta_file_for_path`](#write_default_meta_file_for_path) - Writes the default meta file for the provided `path`.

---

## bevy_asset::processor::AssetProcessor::register_processor

*Function*

Register a new asset processor.

```rust
fn register_processor<P>(self: &Self, processor: P)
```



## bevy_asset::processor::AssetProcessor::set_default_processor

*Function*

Set the default processor for the given `extension`. Make sure `P` is registered with [`AssetProcessor::register_processor`].

```rust
fn set_default_processor<P>(self: &Self, extension: &str)
```



## bevy_asset::processor::AssetProcessor::write_default_meta_file_for_path

*Function*

Writes the default meta file for the provided `path`.

This function generates the appropriate meta file to process `path` with the default
processor. If there is no default processor, it falls back to the default loader.

Note if there is already a meta file for `path`, this function returns
`Err(WriteDefaultMetaError::MetaAlreadyExists)`.

```rust
fn write_default_meta_file_for_path<impl Into<AssetPath<'_>>>(self: &Self, path: impl Trait) -> Result<(), WriteDefaultMetaError>
```



