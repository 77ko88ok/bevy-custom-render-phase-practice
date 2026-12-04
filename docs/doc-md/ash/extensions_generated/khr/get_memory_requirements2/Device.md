**ash > extensions_generated > khr > get_memory_requirements2 > Device**

# Module: extensions_generated::khr::get_memory_requirements2::Device

## Contents

**Functions**

- [`get_image_sparse_memory_requirements2`](#get_image_sparse_memory_requirements2) - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSparseMemoryRequirements2KHR.html>
- [`get_image_sparse_memory_requirements2_len`](#get_image_sparse_memory_requirements2_len) - Retrieve the number of elements to pass to [`get_image_sparse_memory_requirements2()`][Self::get_image_sparse_memory_requirements2()]

---

## ash::extensions_generated::khr::get_memory_requirements2::Device::get_image_sparse_memory_requirements2

*Function*

<https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetImageSparseMemoryRequirements2KHR.html>

Call [`get_image_sparse_memory_requirements2_len()`][Self::get_image_sparse_memory_requirements2_len()] to query the number of elements to pass to `out`.
Be sure to [`Default::default()`]-initialize these elements and optionally set their `p_next` pointer.

```rust
fn get_image_sparse_memory_requirements2(self: &Self, info: &vk::ImageSparseMemoryRequirementsInfo2KHR, out: & mut [vk::SparseImageMemoryRequirements2KHR])
```



## ash::extensions_generated::khr::get_memory_requirements2::Device::get_image_sparse_memory_requirements2_len

*Function*

Retrieve the number of elements to pass to [`get_image_sparse_memory_requirements2()`][Self::get_image_sparse_memory_requirements2()]

```rust
fn get_image_sparse_memory_requirements2_len(self: &Self, info: &vk::ImageSparseMemoryRequirementsInfo2KHR) -> usize
```



