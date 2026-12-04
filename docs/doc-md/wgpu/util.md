**wgpu > util**

# Module: util

## Contents

**Structs**

- [`DownloadBuffer`](#downloadbuffer) - CPU-accessible buffer used to retrieve data from buffers that cannot or must not be mapped.

**Functions**

- [`pipeline_cache_key`](#pipeline_cache_key) - A recommended key for storing [`PipelineCache`]s for the adapter

**Traits**

- [`TextureFormatExt`](#textureformatext) - Adds extra conversion functions to `TextureFormat`.

---

## wgpu::util::DownloadBuffer

*Struct*

CPU-accessible buffer used to retrieve data from buffers that cannot or must not be mapped.

This utility is a convenience wrapper around creating and mapping a temporary
[`Buffer`][crate::Buffer].

**Methods:**

- `fn read_buffer<impl FnOnce(Result<Self, super::BufferAsyncError>) + Send + 'static>(device: &super::Device, queue: &super::Queue, buffer_slice: &super::BufferSlice, callback: impl Trait)` - Asynchronously read the contents of a buffer by copying it to a staging buffer.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &[u8]`



## wgpu::util::TextureFormatExt

*Trait*

Adds extra conversion functions to `TextureFormat`.

**Methods:**

- `from_storage_format`: Finds the [`TextureFormat`](wgt::TextureFormat) corresponding to the given
- `to_storage_format`: Finds the [`StorageFormat`](wgc::naga::StorageFormat) corresponding to the given [`TextureFormat`](wgt::TextureFormat).



## wgpu::util::pipeline_cache_key

*Function*

A recommended key for storing [`PipelineCache`]s for the adapter
associated with the given [`AdapterInfo`](wgt::AdapterInfo)
This key will define a class of adapters for which the same cache
might be valid.

If this returns `None`, the adapter doesn't support [`PipelineCache`].
This may be because the API doesn't support application managed caches
(such as browser WebGPU), or that `wgpu` hasn't implemented it for
that API yet.

This key could be used as a filename, as seen in the example below.

# Examples

```no_run
# use std::path::PathBuf;
use wgpu::PipelineCacheDescriptor;
# let adapter_info = todo!();
# let device: wgpu::Device = todo!();
let cache_dir: PathBuf = unimplemented!("Some reasonable platform-specific cache directory for your app.");
let filename = wgpu::util::pipeline_cache_key(&adapter_info);
let (pipeline_cache, cache_file) = if let Some(filename) = filename {
    let cache_path = cache_dir.join(&filename);
    // If we failed to read the cache, for whatever reason, treat the data as lost.
    // In a real app, we'd probably avoid caching entirely unless the error was "file not found".
    let cache_data = std::fs::read(&cache_path).ok();
    let pipeline_cache = unsafe {
        device.create_pipeline_cache(&PipelineCacheDescriptor {
            data: cache_data.as_deref(),
            label: None,
            fallback: true
        })
    };
    (Some(pipeline_cache), Some(cache_path))
} else {
    (None, None)
};

// Run pipeline initialisation, making sure to set the `cache`
// fields of your `*PipelineDescriptor` to `pipeline_cache`

// And then save the resulting cache (probably off the main thread).
if let (Some(pipeline_cache), Some(cache_file)) = (pipeline_cache, cache_file) {
    let data = pipeline_cache.get_data();
    if let Some(data) = data {
        let temp_file = cache_file.with_extension("temp");
        std::fs::write(&temp_file, &data)?;
        std::fs::rename(&temp_file, &cache_file)?;
    }
}
# Ok::<_, std::io::Error>(())
```

[`PipelineCache`]: super::PipelineCache

```rust
fn pipeline_cache_key(adapter_info: &wgt::AdapterInfo) -> Option<alloc::string::String>
```



