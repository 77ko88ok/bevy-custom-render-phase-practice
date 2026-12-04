**wgpu > api > pipeline_cache > PipelineCache**

# Module: api::pipeline_cache::PipelineCache

## Contents

**Functions**

- [`get_data`](#get_data) - Get the data associated with this pipeline cache.

---

## wgpu::api::pipeline_cache::PipelineCache::get_data

*Function*

Get the data associated with this pipeline cache.
The data format is an implementation detail of `wgpu`.
The only defined operation on this data setting it as the `data` field
on [`PipelineCacheDescriptor`], then to [`Device::create_pipeline_cache`].

This function is unique to the Rust API of `wgpu`.

```rust
fn get_data(self: &Self) -> Option<Vec<u8>>
```



