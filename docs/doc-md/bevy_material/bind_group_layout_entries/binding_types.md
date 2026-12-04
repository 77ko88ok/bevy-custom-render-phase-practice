**bevy_material > bind_group_layout_entries > binding_types**

# Module: bind_group_layout_entries::binding_types

## Contents

**Functions**

- [`acceleration_structure`](#acceleration_structure)
- [`acceleration_structure_vertex_return`](#acceleration_structure_vertex_return)
- [`sampler`](#sampler)
- [`storage_buffer`](#storage_buffer)
- [`storage_buffer_read_only`](#storage_buffer_read_only)
- [`storage_buffer_read_only_sized`](#storage_buffer_read_only_sized)
- [`storage_buffer_sized`](#storage_buffer_sized)
- [`texture_1d`](#texture_1d)
- [`texture_2d`](#texture_2d)
- [`texture_2d_array`](#texture_2d_array)
- [`texture_2d_array_multisampled`](#texture_2d_array_multisampled)
- [`texture_2d_multisampled`](#texture_2d_multisampled)
- [`texture_3d`](#texture_3d)
- [`texture_3d_multisampled`](#texture_3d_multisampled)
- [`texture_cube`](#texture_cube)
- [`texture_cube_array`](#texture_cube_array)
- [`texture_cube_array_multisampled`](#texture_cube_array_multisampled)
- [`texture_cube_multisampled`](#texture_cube_multisampled)
- [`texture_depth_2d`](#texture_depth_2d)
- [`texture_depth_2d_multisampled`](#texture_depth_2d_multisampled)
- [`texture_storage_2d`](#texture_storage_2d)
- [`texture_storage_2d_array`](#texture_storage_2d_array)
- [`texture_storage_3d`](#texture_storage_3d)
- [`uniform_buffer`](#uniform_buffer)
- [`uniform_buffer_sized`](#uniform_buffer_sized)

---

## bevy_material::bind_group_layout_entries::binding_types::acceleration_structure

*Function*

```rust
fn acceleration_structure() -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::acceleration_structure_vertex_return

*Function*

```rust
fn acceleration_structure_vertex_return() -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::sampler

*Function*

```rust
fn sampler(sampler_binding_type: wgpu_types::SamplerBindingType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::storage_buffer

*Function*

```rust
fn storage_buffer<T>(has_dynamic_offset: bool) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::storage_buffer_read_only

*Function*

```rust
fn storage_buffer_read_only<T>(has_dynamic_offset: bool) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::storage_buffer_read_only_sized

*Function*

```rust
fn storage_buffer_read_only_sized(has_dynamic_offset: bool, min_binding_size: Option<core::num::NonZero<u64>>) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::storage_buffer_sized

*Function*

```rust
fn storage_buffer_sized(has_dynamic_offset: bool, min_binding_size: Option<core::num::NonZero<u64>>) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_1d

*Function*

```rust
fn texture_1d(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_2d

*Function*

```rust
fn texture_2d(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_2d_array

*Function*

```rust
fn texture_2d_array(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_2d_array_multisampled

*Function*

```rust
fn texture_2d_array_multisampled(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_2d_multisampled

*Function*

```rust
fn texture_2d_multisampled(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_3d

*Function*

```rust
fn texture_3d(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_3d_multisampled

*Function*

```rust
fn texture_3d_multisampled(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_cube

*Function*

```rust
fn texture_cube(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_cube_array

*Function*

```rust
fn texture_cube_array(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_cube_array_multisampled

*Function*

```rust
fn texture_cube_array_multisampled(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_cube_multisampled

*Function*

```rust
fn texture_cube_multisampled(sample_type: wgpu_types::TextureSampleType) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_depth_2d

*Function*

```rust
fn texture_depth_2d() -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_depth_2d_multisampled

*Function*

```rust
fn texture_depth_2d_multisampled() -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_storage_2d

*Function*

```rust
fn texture_storage_2d(format: wgpu_types::TextureFormat, access: wgpu_types::StorageTextureAccess) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_storage_2d_array

*Function*

```rust
fn texture_storage_2d_array(format: wgpu_types::TextureFormat, access: wgpu_types::StorageTextureAccess) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::texture_storage_3d

*Function*

```rust
fn texture_storage_3d(format: wgpu_types::TextureFormat, access: wgpu_types::StorageTextureAccess) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::uniform_buffer

*Function*

```rust
fn uniform_buffer<T>(has_dynamic_offset: bool) -> BindGroupLayoutEntryBuilder
```



## bevy_material::bind_group_layout_entries::binding_types::uniform_buffer_sized

*Function*

```rust
fn uniform_buffer_sized(has_dynamic_offset: bool, min_binding_size: Option<core::num::NonZero<u64>>) -> BindGroupLayoutEntryBuilder
```



