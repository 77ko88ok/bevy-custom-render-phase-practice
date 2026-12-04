# ash

# Vulkan API

<https://registry.khronos.org/vulkan/specs/1.3-extensions/html/index.html>

## Examples

```no_run
use ash::{vk, Entry};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let entry = Entry::linked();
let app_info = vk::ApplicationInfo {
    api_version: vk::make_api_version(0, 1, 0, 0),
    ..Default::default()
};
let create_info = vk::InstanceCreateInfo {
    p_application_info: &app_info,
    ..Default::default()
};
let instance = unsafe { entry.create_instance(&create_info, None)? };
# Ok(()) }
```

## Getting started

Load the Vulkan library linked at compile time using [`Entry::linked()`], or load it at runtime
using [`Entry::load()`], which uses `libloading`. If you want to perform entry point loading
yourself, call [`Entry::from_static_fn()`].

## Crate features

* **debug** (default): Whether Vulkan structs should implement `Debug`.
* **loaded** (default): Support searching for the Vulkan loader manually at runtime.
* **linked**: Link the Vulkan loader at compile time.
* **std** (default): Whether ash depends on the standard library (otherwise `alloc` is required)

## Modules

### [`ash`](ash.md)

*1 trait, 3 modules, 5 macros*

### [`device`](device.md)

*1 struct*

### [`device::Device`](device/Device.md)

*5 functions*

### [`entry`](entry.md)

*2 structs*

### [`entry::Entry`](entry/Entry.md)

*5 functions*

### [`entry::loaded`](entry/loaded.md)

*1 enum*

### [`extensions_generated`](extensions_generated.md)

*22 modules*

### [`extensions_generated::amd`](extensions_generated/amd.md)

*22 modules*

### [`extensions_generated::amd::buffer_marker`](extensions_generated/amd/buffer_marker.md)

*2 structs*

### [`extensions_generated::amd::display_native_hdr`](extensions_generated/amd/display_native_hdr.md)

*2 structs*

### [`extensions_generated::amd::draw_indirect_count`](extensions_generated/amd/draw_indirect_count.md)

*2 structs*

### [`extensions_generated::amd::shader_info`](extensions_generated/amd/shader_info.md)

*2 structs*

### [`extensions_generated::amdx`](extensions_generated/amdx.md)

*1 module*

### [`extensions_generated::amdx::shader_enqueue`](extensions_generated/amdx/shader_enqueue.md)

*2 structs*

### [`extensions_generated::android`](extensions_generated/android.md)

*3 modules*

### [`extensions_generated::android::external_memory_android_hardware_buffer`](extensions_generated/android/external_memory_android_hardware_buffer.md)

*2 structs*

### [`extensions_generated::android::native_buffer`](extensions_generated/android/native_buffer.md)

*2 structs*

### [`extensions_generated::arm`](extensions_generated/arm.md)

*5 modules*

### [`extensions_generated::ext`](extensions_generated/ext.md)

*126 modules*

### [`extensions_generated::ext::acquire_drm_display`](extensions_generated/ext/acquire_drm_display.md)

*2 structs*

### [`extensions_generated::ext::acquire_xlib_display`](extensions_generated/ext/acquire_xlib_display.md)

*2 structs*

### [`extensions_generated::ext::attachment_feedback_loop_dynamic_state`](extensions_generated/ext/attachment_feedback_loop_dynamic_state.md)

*2 structs*

### [`extensions_generated::ext::buffer_device_address`](extensions_generated/ext/buffer_device_address.md)

*2 structs*

### [`extensions_generated::ext::calibrated_timestamps`](extensions_generated/ext/calibrated_timestamps.md)

*4 structs*

### [`extensions_generated::ext::color_write_enable`](extensions_generated/ext/color_write_enable.md)

*2 structs*

### [`extensions_generated::ext::conditional_rendering`](extensions_generated/ext/conditional_rendering.md)

*2 structs*

### [`extensions_generated::ext::debug_marker`](extensions_generated/ext/debug_marker.md)

*2 structs*

### [`extensions_generated::ext::debug_report`](extensions_generated/ext/debug_report.md)

*2 structs*

### [`extensions_generated::ext::debug_utils`](extensions_generated/ext/debug_utils.md)

*4 structs*

### [`extensions_generated::ext::depth_bias_control`](extensions_generated/ext/depth_bias_control.md)

*2 structs*

### [`extensions_generated::ext::descriptor_buffer`](extensions_generated/ext/descriptor_buffer.md)

*2 structs*

### [`extensions_generated::ext::device_fault`](extensions_generated/ext/device_fault.md)

*2 structs*

### [`extensions_generated::ext::direct_mode_display`](extensions_generated/ext/direct_mode_display.md)

*2 structs*

### [`extensions_generated::ext::directfb_surface`](extensions_generated/ext/directfb_surface.md)

*2 structs*

### [`extensions_generated::ext::discard_rectangles`](extensions_generated/ext/discard_rectangles.md)

*2 structs*

### [`extensions_generated::ext::display_control`](extensions_generated/ext/display_control.md)

*2 structs*

### [`extensions_generated::ext::display_surface_counter`](extensions_generated/ext/display_surface_counter.md)

*2 structs*

### [`extensions_generated::ext::extended_dynamic_state`](extensions_generated/ext/extended_dynamic_state.md)

*2 structs*

### [`extensions_generated::ext::extended_dynamic_state2`](extensions_generated/ext/extended_dynamic_state2.md)

*2 structs*

### [`extensions_generated::ext::extended_dynamic_state3`](extensions_generated/ext/extended_dynamic_state3.md)

*2 structs*

### [`extensions_generated::ext::external_memory_host`](extensions_generated/ext/external_memory_host.md)

*2 structs*

### [`extensions_generated::ext::full_screen_exclusive`](extensions_generated/ext/full_screen_exclusive.md)

*4 structs*

### [`extensions_generated::ext::hdr_metadata`](extensions_generated/ext/hdr_metadata.md)

*2 structs*

### [`extensions_generated::ext::headless_surface`](extensions_generated/ext/headless_surface.md)

*2 structs*

### [`extensions_generated::ext::host_image_copy`](extensions_generated/ext/host_image_copy.md)

*2 structs*

### [`extensions_generated::ext::host_image_copy::Device`](extensions_generated/ext/host_image_copy/Device.md)

*1 function*

### [`extensions_generated::ext::host_query_reset`](extensions_generated/ext/host_query_reset.md)

*2 structs*

### [`extensions_generated::ext::image_compression_control`](extensions_generated/ext/image_compression_control.md)

*2 structs*

### [`extensions_generated::ext::image_compression_control::Device`](extensions_generated/ext/image_compression_control/Device.md)

*1 function*

### [`extensions_generated::ext::image_drm_format_modifier`](extensions_generated/ext/image_drm_format_modifier.md)

*2 structs*

### [`extensions_generated::ext::line_rasterization`](extensions_generated/ext/line_rasterization.md)

*2 structs*

### [`extensions_generated::ext::mesh_shader`](extensions_generated/ext/mesh_shader.md)

*2 structs*

### [`extensions_generated::ext::metal_objects`](extensions_generated/ext/metal_objects.md)

*2 structs*

### [`extensions_generated::ext::metal_surface`](extensions_generated/ext/metal_surface.md)

*2 structs*

### [`extensions_generated::ext::multi_draw`](extensions_generated/ext/multi_draw.md)

*2 structs*

### [`extensions_generated::ext::opacity_micromap`](extensions_generated/ext/opacity_micromap.md)

*2 structs*

### [`extensions_generated::ext::pageable_device_local_memory`](extensions_generated/ext/pageable_device_local_memory.md)

*2 structs*

### [`extensions_generated::ext::pipeline_properties`](extensions_generated/ext/pipeline_properties.md)

*1 trait, 2 structs*

### [`extensions_generated::ext::private_data`](extensions_generated/ext/private_data.md)

*2 structs*

### [`extensions_generated::ext::sample_locations`](extensions_generated/ext/sample_locations.md)

*4 structs*

### [`extensions_generated::ext::shader_module_identifier`](extensions_generated/ext/shader_module_identifier.md)

*2 structs*

### [`extensions_generated::ext::shader_object`](extensions_generated/ext/shader_object.md)

*2 structs*

### [`extensions_generated::ext::swapchain_maintenance1`](extensions_generated/ext/swapchain_maintenance1.md)

*2 structs*

### [`extensions_generated::ext::tooling_info`](extensions_generated/ext/tooling_info.md)

*2 structs*

### [`extensions_generated::ext::transform_feedback`](extensions_generated/ext/transform_feedback.md)

*2 structs*

### [`extensions_generated::ext::validation_cache`](extensions_generated/ext/validation_cache.md)

*2 structs*

### [`extensions_generated::ext::vertex_input_dynamic_state`](extensions_generated/ext/vertex_input_dynamic_state.md)

*2 structs*

### [`extensions_generated::fuchsia`](extensions_generated/fuchsia.md)

*4 modules*

### [`extensions_generated::fuchsia::buffer_collection`](extensions_generated/fuchsia/buffer_collection.md)

*2 structs*

### [`extensions_generated::fuchsia::external_memory`](extensions_generated/fuchsia/external_memory.md)

*2 structs*

### [`extensions_generated::fuchsia::external_semaphore`](extensions_generated/fuchsia/external_semaphore.md)

*2 structs*

### [`extensions_generated::fuchsia::imagepipe_surface`](extensions_generated/fuchsia/imagepipe_surface.md)

*2 structs*

### [`extensions_generated::ggp`](extensions_generated/ggp.md)

*2 modules*

### [`extensions_generated::ggp::stream_descriptor_surface`](extensions_generated/ggp/stream_descriptor_surface.md)

*2 structs*

### [`extensions_generated::google`](extensions_generated/google.md)

*5 modules*

### [`extensions_generated::google::display_timing`](extensions_generated/google/display_timing.md)

*2 structs*

### [`extensions_generated::huawei`](extensions_generated/huawei.md)

*3 modules*

### [`extensions_generated::huawei::cluster_culling_shader`](extensions_generated/huawei/cluster_culling_shader.md)

*2 structs*

### [`extensions_generated::huawei::invocation_mask`](extensions_generated/huawei/invocation_mask.md)

*2 structs*

### [`extensions_generated::huawei::subpass_shading`](extensions_generated/huawei/subpass_shading.md)

*2 structs*

### [`extensions_generated::img`](extensions_generated/img.md)

*3 modules*

### [`extensions_generated::intel`](extensions_generated/intel.md)

*2 modules*

### [`extensions_generated::intel::performance_query`](extensions_generated/intel/performance_query.md)

*2 structs*

### [`extensions_generated::khr`](extensions_generated/khr.md)

*116 modules*

### [`extensions_generated::khr::acceleration_structure`](extensions_generated/khr/acceleration_structure.md)

*2 structs*

### [`extensions_generated::khr::android_surface`](extensions_generated/khr/android_surface.md)

*2 structs*

### [`extensions_generated::khr::bind_memory2`](extensions_generated/khr/bind_memory2.md)

*2 structs*

### [`extensions_generated::khr::buffer_device_address`](extensions_generated/khr/buffer_device_address.md)

*2 structs*

### [`extensions_generated::khr::calibrated_timestamps`](extensions_generated/khr/calibrated_timestamps.md)

*4 structs*

### [`extensions_generated::khr::cooperative_matrix`](extensions_generated/khr/cooperative_matrix.md)

*2 structs*

### [`extensions_generated::khr::copy_commands2`](extensions_generated/khr/copy_commands2.md)

*2 structs*

### [`extensions_generated::khr::create_renderpass2`](extensions_generated/khr/create_renderpass2.md)

*2 structs*

### [`extensions_generated::khr::deferred_host_operations`](extensions_generated/khr/deferred_host_operations.md)

*2 structs*

### [`extensions_generated::khr::descriptor_update_template`](extensions_generated/khr/descriptor_update_template.md)

*2 structs*

### [`extensions_generated::khr::device_group`](extensions_generated/khr/device_group.md)

*4 structs*

### [`extensions_generated::khr::device_group::Device`](extensions_generated/khr/device_group/Device.md)

*3 functions*

### [`extensions_generated::khr::device_group::Instance`](extensions_generated/khr/device_group/Instance.md)

*1 function*

### [`extensions_generated::khr::device_group_creation`](extensions_generated/khr/device_group_creation.md)

*2 structs*

### [`extensions_generated::khr::device_group_creation::Instance`](extensions_generated/khr/device_group_creation/Instance.md)

*2 functions*

### [`extensions_generated::khr::display`](extensions_generated/khr/display.md)

*2 structs*

### [`extensions_generated::khr::display_swapchain`](extensions_generated/khr/display_swapchain.md)

*2 structs*

### [`extensions_generated::khr::draw_indirect_count`](extensions_generated/khr/draw_indirect_count.md)

*2 structs*

### [`extensions_generated::khr::dynamic_rendering`](extensions_generated/khr/dynamic_rendering.md)

*2 structs*

### [`extensions_generated::khr::dynamic_rendering_local_read`](extensions_generated/khr/dynamic_rendering_local_read.md)

*2 structs*

### [`extensions_generated::khr::external_fence_capabilities`](extensions_generated/khr/external_fence_capabilities.md)

*2 structs*

### [`extensions_generated::khr::external_fence_fd`](extensions_generated/khr/external_fence_fd.md)

*2 structs*

### [`extensions_generated::khr::external_fence_win32`](extensions_generated/khr/external_fence_win32.md)

*2 structs*

### [`extensions_generated::khr::external_memory_capabilities`](extensions_generated/khr/external_memory_capabilities.md)

*2 structs*

### [`extensions_generated::khr::external_memory_fd`](extensions_generated/khr/external_memory_fd.md)

*2 structs*

### [`extensions_generated::khr::external_memory_win32`](extensions_generated/khr/external_memory_win32.md)

*2 structs*

### [`extensions_generated::khr::external_semaphore_capabilities`](extensions_generated/khr/external_semaphore_capabilities.md)

*2 structs*

### [`extensions_generated::khr::external_semaphore_fd`](extensions_generated/khr/external_semaphore_fd.md)

*2 structs*

### [`extensions_generated::khr::external_semaphore_win32`](extensions_generated/khr/external_semaphore_win32.md)

*2 structs*

### [`extensions_generated::khr::fragment_shading_rate`](extensions_generated/khr/fragment_shading_rate.md)

*4 structs*

### [`extensions_generated::khr::get_display_properties2`](extensions_generated/khr/get_display_properties2.md)

*2 structs*

### [`extensions_generated::khr::get_memory_requirements2`](extensions_generated/khr/get_memory_requirements2.md)

*2 structs*

### [`extensions_generated::khr::get_memory_requirements2::Device`](extensions_generated/khr/get_memory_requirements2/Device.md)

*2 functions*

### [`extensions_generated::khr::get_physical_device_properties2`](extensions_generated/khr/get_physical_device_properties2.md)

*2 structs*

### [`extensions_generated::khr::get_physical_device_properties2::Instance`](extensions_generated/khr/get_physical_device_properties2/Instance.md)

*4 functions*

### [`extensions_generated::khr::get_surface_capabilities2`](extensions_generated/khr/get_surface_capabilities2.md)

*2 structs*

### [`extensions_generated::khr::get_surface_capabilities2::Instance`](extensions_generated/khr/get_surface_capabilities2/Instance.md)

*2 functions*

### [`extensions_generated::khr::line_rasterization`](extensions_generated/khr/line_rasterization.md)

*2 structs*

### [`extensions_generated::khr::maintenance1`](extensions_generated/khr/maintenance1.md)

*2 structs*

### [`extensions_generated::khr::maintenance3`](extensions_generated/khr/maintenance3.md)

*2 structs*

### [`extensions_generated::khr::maintenance4`](extensions_generated/khr/maintenance4.md)

*2 structs*

### [`extensions_generated::khr::maintenance4::Device`](extensions_generated/khr/maintenance4/Device.md)

*2 functions*

### [`extensions_generated::khr::maintenance5`](extensions_generated/khr/maintenance5.md)

*2 structs*

### [`extensions_generated::khr::maintenance5::Device`](extensions_generated/khr/maintenance5/Device.md)

*1 function*

### [`extensions_generated::khr::maintenance6`](extensions_generated/khr/maintenance6.md)

*2 structs*

### [`extensions_generated::khr::map_memory2`](extensions_generated/khr/map_memory2.md)

*2 structs*

### [`extensions_generated::khr::performance_query`](extensions_generated/khr/performance_query.md)

*4 structs*

### [`extensions_generated::khr::performance_query::Instance`](extensions_generated/khr/performance_query/Instance.md)

*2 functions*

### [`extensions_generated::khr::pipeline_executable_properties`](extensions_generated/khr/pipeline_executable_properties.md)

*2 structs*

### [`extensions_generated::khr::present_wait`](extensions_generated/khr/present_wait.md)

*2 structs*

### [`extensions_generated::khr::push_descriptor`](extensions_generated/khr/push_descriptor.md)

*2 structs*

### [`extensions_generated::khr::ray_tracing_maintenance1`](extensions_generated/khr/ray_tracing_maintenance1.md)

*2 structs*

### [`extensions_generated::khr::ray_tracing_pipeline`](extensions_generated/khr/ray_tracing_pipeline.md)

*2 structs*

### [`extensions_generated::khr::sampler_ycbcr_conversion`](extensions_generated/khr/sampler_ycbcr_conversion.md)

*2 structs*

### [`extensions_generated::khr::shared_presentable_image`](extensions_generated/khr/shared_presentable_image.md)

*2 structs*

### [`extensions_generated::khr::surface`](extensions_generated/khr/surface.md)

*2 structs*

### [`extensions_generated::khr::swapchain`](extensions_generated/khr/swapchain.md)

*4 structs*

### [`extensions_generated::khr::swapchain::Device`](extensions_generated/khr/swapchain/Device.md)

*3 functions*

### [`extensions_generated::khr::swapchain::Instance`](extensions_generated/khr/swapchain/Instance.md)

*1 function*

### [`extensions_generated::khr::synchronization2`](extensions_generated/khr/synchronization2.md)

*2 structs*

### [`extensions_generated::khr::timeline_semaphore`](extensions_generated/khr/timeline_semaphore.md)

*2 structs*

### [`extensions_generated::khr::video_decode_queue`](extensions_generated/khr/video_decode_queue.md)

*2 structs*

### [`extensions_generated::khr::video_encode_queue`](extensions_generated/khr/video_encode_queue.md)

*4 structs*

### [`extensions_generated::khr::video_queue`](extensions_generated/khr/video_queue.md)

*4 structs*

### [`extensions_generated::khr::wayland_surface`](extensions_generated/khr/wayland_surface.md)

*2 structs*

### [`extensions_generated::khr::win32_surface`](extensions_generated/khr/win32_surface.md)

*2 structs*

### [`extensions_generated::khr::xcb_surface`](extensions_generated/khr/xcb_surface.md)

*2 structs*

### [`extensions_generated::khr::xlib_surface`](extensions_generated/khr/xlib_surface.md)

*2 structs*

### [`extensions_generated::lunarg`](extensions_generated/lunarg.md)

*1 module*

### [`extensions_generated::msft`](extensions_generated/msft.md)

*1 module*

### [`extensions_generated::mvk`](extensions_generated/mvk.md)

*2 modules*

### [`extensions_generated::mvk::ios_surface`](extensions_generated/mvk/ios_surface.md)

*2 structs*

### [`extensions_generated::mvk::macos_surface`](extensions_generated/mvk/macos_surface.md)

*2 structs*

### [`extensions_generated::nn`](extensions_generated/nn.md)

*1 module*

### [`extensions_generated::nn::vi_surface`](extensions_generated/nn/vi_surface.md)

*2 structs*

### [`extensions_generated::nv`](extensions_generated/nv.md)

*53 modules*

### [`extensions_generated::nv::acquire_winrt_display`](extensions_generated/nv/acquire_winrt_display.md)

*2 structs*

### [`extensions_generated::nv::clip_space_w_scaling`](extensions_generated/nv/clip_space_w_scaling.md)

*2 structs*

### [`extensions_generated::nv::cooperative_matrix`](extensions_generated/nv/cooperative_matrix.md)

*2 structs*

### [`extensions_generated::nv::copy_memory_indirect`](extensions_generated/nv/copy_memory_indirect.md)

*2 structs*

### [`extensions_generated::nv::coverage_reduction_mode`](extensions_generated/nv/coverage_reduction_mode.md)

*2 structs*

### [`extensions_generated::nv::coverage_reduction_mode::Instance`](extensions_generated/nv/coverage_reduction_mode/Instance.md)

*2 functions*

### [`extensions_generated::nv::cuda_kernel_launch`](extensions_generated/nv/cuda_kernel_launch.md)

*2 structs*

### [`extensions_generated::nv::device_diagnostic_checkpoints`](extensions_generated/nv/device_diagnostic_checkpoints.md)

*2 structs*

### [`extensions_generated::nv::device_diagnostic_checkpoints::Device`](extensions_generated/nv/device_diagnostic_checkpoints/Device.md)

*2 functions*

### [`extensions_generated::nv::device_generated_commands`](extensions_generated/nv/device_generated_commands.md)

*2 structs*

### [`extensions_generated::nv::device_generated_commands_compute`](extensions_generated/nv/device_generated_commands_compute.md)

*2 structs*

### [`extensions_generated::nv::external_memory_capabilities`](extensions_generated/nv/external_memory_capabilities.md)

*2 structs*

### [`extensions_generated::nv::external_memory_rdma`](extensions_generated/nv/external_memory_rdma.md)

*2 structs*

### [`extensions_generated::nv::external_memory_win32`](extensions_generated/nv/external_memory_win32.md)

*2 structs*

### [`extensions_generated::nv::fragment_shading_rate_enums`](extensions_generated/nv/fragment_shading_rate_enums.md)

*2 structs*

### [`extensions_generated::nv::low_latency2`](extensions_generated/nv/low_latency2.md)

*2 structs*

### [`extensions_generated::nv::memory_decompression`](extensions_generated/nv/memory_decompression.md)

*2 structs*

### [`extensions_generated::nv::mesh_shader`](extensions_generated/nv/mesh_shader.md)

*2 structs*

### [`extensions_generated::nv::optical_flow`](extensions_generated/nv/optical_flow.md)

*4 structs*

### [`extensions_generated::nv::ray_tracing`](extensions_generated/nv/ray_tracing.md)

*2 structs*

### [`extensions_generated::nv::scissor_exclusive`](extensions_generated/nv/scissor_exclusive.md)

*2 structs*

### [`extensions_generated::nv::shading_rate_image`](extensions_generated/nv/shading_rate_image.md)

*2 structs*

### [`extensions_generated::nvx`](extensions_generated/nvx.md)

*3 modules*

### [`extensions_generated::nvx::binary_import`](extensions_generated/nvx/binary_import.md)

*2 structs*

### [`extensions_generated::nvx::image_view_handle`](extensions_generated/nvx/image_view_handle.md)

*2 structs*

### [`extensions_generated::qcom`](extensions_generated/qcom.md)

*13 modules*

### [`extensions_generated::qcom::tile_properties`](extensions_generated/qcom/tile_properties.md)

*2 structs*

### [`extensions_generated::qnx`](extensions_generated/qnx.md)

*2 modules*

### [`extensions_generated::qnx::external_memory_screen_buffer`](extensions_generated/qnx/external_memory_screen_buffer.md)

*2 structs*

### [`extensions_generated::qnx::screen_surface`](extensions_generated/qnx/screen_surface.md)

*2 structs*

### [`extensions_generated::sec`](extensions_generated/sec.md)

*1 module*

### [`extensions_generated::valve`](extensions_generated/valve.md)

*2 modules*

### [`extensions_generated::valve::descriptor_set_host_mapping`](extensions_generated/valve/descriptor_set_host_mapping.md)

*2 structs*

### [`instance`](instance.md)

*1 struct*

### [`instance::Instance`](instance/Instance.md)

*9 functions*

### [`prelude`](prelude.md)

*1 type alias*

### [`tables`](tables.md)

*13 structs*

### [`util`](util.md)

*1 function, 2 structs*

### [`util::Align`](util/Align.md)

*1 function*

### [`vk`](vk.md)

*1 module, 1 trait*

### [`vk::aliases`](vk/aliases.md)

*239 type aliases*

### [`vk::bitflags`](vk/bitflags.md)

*139 structs*

### [`vk::constants`](vk/constants.md)

*28 constants*

### [`vk::definitions`](vk/definitions.md)

*108 traits, 1131 structs, 12 unions, 17 type aliases, 6 constants, 9 functions*

### [`vk::definitions::ShaderEXT`](vk/definitions/ShaderEXT.md)

*1 function*

### [`vk::enums`](vk/enums.md)

*125 structs*

### [`vk::extensions`](vk/extensions.md)

*461 type aliases, 742 constants*

### [`vk::features`](vk/features.md)

*139 type aliases*

### [`vk::native`](vk/native.md)

*243 constants, 28 type aliases, 81 structs*

### [`vk::platform_types`](vk/platform_types.md)

*36 type aliases*

### [`vk::prelude`](vk/prelude.md)

*1 trait, 2 structs*

### [`vk::prelude::Packed24_8`](vk/prelude/Packed24_8.md)

*1 function*

