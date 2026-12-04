**ash > extensions_generated > khr**

# Module: extensions_generated::khr

## Contents

**Modules**

- [`_16bit_storage`](#_16bit_storage) - VK_KHR_16bit_storage
- [`_8bit_storage`](#_8bit_storage) - VK_KHR_8bit_storage
- [`acceleration_structure`](#acceleration_structure) - VK_KHR_acceleration_structure
- [`android_surface`](#android_surface) - VK_KHR_android_surface
- [`bind_memory2`](#bind_memory2) - VK_KHR_bind_memory2
- [`buffer_device_address`](#buffer_device_address) - VK_KHR_buffer_device_address
- [`calibrated_timestamps`](#calibrated_timestamps) - VK_KHR_calibrated_timestamps
- [`cooperative_matrix`](#cooperative_matrix) - VK_KHR_cooperative_matrix
- [`copy_commands2`](#copy_commands2) - VK_KHR_copy_commands2
- [`create_renderpass2`](#create_renderpass2) - VK_KHR_create_renderpass2
- [`dedicated_allocation`](#dedicated_allocation) - VK_KHR_dedicated_allocation
- [`deferred_host_operations`](#deferred_host_operations) - VK_KHR_deferred_host_operations
- [`depth_stencil_resolve`](#depth_stencil_resolve) - VK_KHR_depth_stencil_resolve
- [`descriptor_update_template`](#descriptor_update_template) - VK_KHR_descriptor_update_template
- [`device_group`](#device_group) - VK_KHR_device_group
- [`device_group_creation`](#device_group_creation) - VK_KHR_device_group_creation
- [`display`](#display) - VK_KHR_display
- [`display_swapchain`](#display_swapchain) - VK_KHR_display_swapchain
- [`draw_indirect_count`](#draw_indirect_count) - VK_KHR_draw_indirect_count
- [`driver_properties`](#driver_properties) - VK_KHR_driver_properties
- [`dynamic_rendering`](#dynamic_rendering) - VK_KHR_dynamic_rendering
- [`dynamic_rendering_local_read`](#dynamic_rendering_local_read) - VK_KHR_dynamic_rendering_local_read
- [`external_fence`](#external_fence) - VK_KHR_external_fence
- [`external_fence_capabilities`](#external_fence_capabilities) - VK_KHR_external_fence_capabilities
- [`external_fence_fd`](#external_fence_fd) - VK_KHR_external_fence_fd
- [`external_fence_win32`](#external_fence_win32) - VK_KHR_external_fence_win32
- [`external_memory`](#external_memory) - VK_KHR_external_memory
- [`external_memory_capabilities`](#external_memory_capabilities) - VK_KHR_external_memory_capabilities
- [`external_memory_fd`](#external_memory_fd) - VK_KHR_external_memory_fd
- [`external_memory_win32`](#external_memory_win32) - VK_KHR_external_memory_win32
- [`external_semaphore`](#external_semaphore) - VK_KHR_external_semaphore
- [`external_semaphore_capabilities`](#external_semaphore_capabilities) - VK_KHR_external_semaphore_capabilities
- [`external_semaphore_fd`](#external_semaphore_fd) - VK_KHR_external_semaphore_fd
- [`external_semaphore_win32`](#external_semaphore_win32) - VK_KHR_external_semaphore_win32
- [`format_feature_flags2`](#format_feature_flags2) - VK_KHR_format_feature_flags2
- [`fragment_shader_barycentric`](#fragment_shader_barycentric) - VK_KHR_fragment_shader_barycentric
- [`fragment_shading_rate`](#fragment_shading_rate) - VK_KHR_fragment_shading_rate
- [`get_display_properties2`](#get_display_properties2) - VK_KHR_get_display_properties2
- [`get_memory_requirements2`](#get_memory_requirements2) - VK_KHR_get_memory_requirements2
- [`get_physical_device_properties2`](#get_physical_device_properties2) - VK_KHR_get_physical_device_properties2
- [`get_surface_capabilities2`](#get_surface_capabilities2) - VK_KHR_get_surface_capabilities2
- [`global_priority`](#global_priority) - VK_KHR_global_priority
- [`image_format_list`](#image_format_list) - VK_KHR_image_format_list
- [`imageless_framebuffer`](#imageless_framebuffer) - VK_KHR_imageless_framebuffer
- [`incremental_present`](#incremental_present) - VK_KHR_incremental_present
- [`index_type_uint8`](#index_type_uint8) - VK_KHR_index_type_uint8
- [`line_rasterization`](#line_rasterization) - VK_KHR_line_rasterization
- [`load_store_op_none`](#load_store_op_none) - VK_KHR_load_store_op_none
- [`maintenance1`](#maintenance1) - VK_KHR_maintenance1
- [`maintenance2`](#maintenance2) - VK_KHR_maintenance2
- [`maintenance3`](#maintenance3) - VK_KHR_maintenance3
- [`maintenance4`](#maintenance4) - VK_KHR_maintenance4
- [`maintenance5`](#maintenance5) - VK_KHR_maintenance5
- [`maintenance6`](#maintenance6) - VK_KHR_maintenance6
- [`map_memory2`](#map_memory2) - VK_KHR_map_memory2
- [`multiview`](#multiview) - VK_KHR_multiview
- [`performance_query`](#performance_query) - VK_KHR_performance_query
- [`pipeline_executable_properties`](#pipeline_executable_properties) - VK_KHR_pipeline_executable_properties
- [`pipeline_library`](#pipeline_library) - VK_KHR_pipeline_library
- [`portability_enumeration`](#portability_enumeration) - VK_KHR_portability_enumeration
- [`portability_subset`](#portability_subset) - VK_KHR_portability_subset
- [`present_id`](#present_id) - VK_KHR_present_id
- [`present_wait`](#present_wait) - VK_KHR_present_wait
- [`push_descriptor`](#push_descriptor) - VK_KHR_push_descriptor
- [`ray_query`](#ray_query) - VK_KHR_ray_query
- [`ray_tracing_maintenance1`](#ray_tracing_maintenance1) - VK_KHR_ray_tracing_maintenance1
- [`ray_tracing_pipeline`](#ray_tracing_pipeline) - VK_KHR_ray_tracing_pipeline
- [`ray_tracing_position_fetch`](#ray_tracing_position_fetch) - VK_KHR_ray_tracing_position_fetch
- [`relaxed_block_layout`](#relaxed_block_layout) - VK_KHR_relaxed_block_layout
- [`sampler_mirror_clamp_to_edge`](#sampler_mirror_clamp_to_edge) - VK_KHR_sampler_mirror_clamp_to_edge
- [`sampler_ycbcr_conversion`](#sampler_ycbcr_conversion) - VK_KHR_sampler_ycbcr_conversion
- [`separate_depth_stencil_layouts`](#separate_depth_stencil_layouts) - VK_KHR_separate_depth_stencil_layouts
- [`shader_atomic_int64`](#shader_atomic_int64) - VK_KHR_shader_atomic_int64
- [`shader_clock`](#shader_clock) - VK_KHR_shader_clock
- [`shader_draw_parameters`](#shader_draw_parameters) - VK_KHR_shader_draw_parameters
- [`shader_expect_assume`](#shader_expect_assume) - VK_KHR_shader_expect_assume
- [`shader_float16_int8`](#shader_float16_int8) - VK_KHR_shader_float16_int8
- [`shader_float_controls`](#shader_float_controls) - VK_KHR_shader_float_controls
- [`shader_float_controls2`](#shader_float_controls2) - VK_KHR_shader_float_controls2
- [`shader_integer_dot_product`](#shader_integer_dot_product) - VK_KHR_shader_integer_dot_product
- [`shader_maximal_reconvergence`](#shader_maximal_reconvergence) - VK_KHR_shader_maximal_reconvergence
- [`shader_non_semantic_info`](#shader_non_semantic_info) - VK_KHR_shader_non_semantic_info
- [`shader_quad_control`](#shader_quad_control) - VK_KHR_shader_quad_control
- [`shader_subgroup_extended_types`](#shader_subgroup_extended_types) - VK_KHR_shader_subgroup_extended_types
- [`shader_subgroup_rotate`](#shader_subgroup_rotate) - VK_KHR_shader_subgroup_rotate
- [`shader_subgroup_uniform_control_flow`](#shader_subgroup_uniform_control_flow) - VK_KHR_shader_subgroup_uniform_control_flow
- [`shader_terminate_invocation`](#shader_terminate_invocation) - VK_KHR_shader_terminate_invocation
- [`shared_presentable_image`](#shared_presentable_image) - VK_KHR_shared_presentable_image
- [`spirv_1_4`](#spirv_1_4) - VK_KHR_spirv_1_4
- [`storage_buffer_storage_class`](#storage_buffer_storage_class) - VK_KHR_storage_buffer_storage_class
- [`surface`](#surface) - VK_KHR_surface
- [`surface_protected_capabilities`](#surface_protected_capabilities) - VK_KHR_surface_protected_capabilities
- [`swapchain`](#swapchain) - VK_KHR_swapchain
- [`swapchain_mutable_format`](#swapchain_mutable_format) - VK_KHR_swapchain_mutable_format
- [`synchronization2`](#synchronization2) - VK_KHR_synchronization2
- [`timeline_semaphore`](#timeline_semaphore) - VK_KHR_timeline_semaphore
- [`uniform_buffer_standard_layout`](#uniform_buffer_standard_layout) - VK_KHR_uniform_buffer_standard_layout
- [`variable_pointers`](#variable_pointers) - VK_KHR_variable_pointers
- [`vertex_attribute_divisor`](#vertex_attribute_divisor) - VK_KHR_vertex_attribute_divisor
- [`video_decode_av1`](#video_decode_av1) - VK_KHR_video_decode_av1
- [`video_decode_h264`](#video_decode_h264) - VK_KHR_video_decode_h264
- [`video_decode_h265`](#video_decode_h265) - VK_KHR_video_decode_h265
- [`video_decode_queue`](#video_decode_queue) - VK_KHR_video_decode_queue
- [`video_encode_h264`](#video_encode_h264) - VK_KHR_video_encode_h264
- [`video_encode_h265`](#video_encode_h265) - VK_KHR_video_encode_h265
- [`video_encode_queue`](#video_encode_queue) - VK_KHR_video_encode_queue
- [`video_maintenance1`](#video_maintenance1) - VK_KHR_video_maintenance1
- [`video_queue`](#video_queue) - VK_KHR_video_queue
- [`vulkan_memory_model`](#vulkan_memory_model) - VK_KHR_vulkan_memory_model
- [`wayland_surface`](#wayland_surface) - VK_KHR_wayland_surface
- [`win32_keyed_mutex`](#win32_keyed_mutex) - VK_KHR_win32_keyed_mutex
- [`win32_surface`](#win32_surface) - VK_KHR_win32_surface
- [`workgroup_memory_explicit_layout`](#workgroup_memory_explicit_layout) - VK_KHR_workgroup_memory_explicit_layout
- [`xcb_surface`](#xcb_surface) - VK_KHR_xcb_surface
- [`xlib_surface`](#xlib_surface) - VK_KHR_xlib_surface
- [`zero_initialize_workgroup_memory`](#zero_initialize_workgroup_memory) - VK_KHR_zero_initialize_workgroup_memory

---

## Module: _16bit_storage

VK_KHR_16bit_storage



## Module: _8bit_storage

VK_KHR_8bit_storage



## Module: acceleration_structure

VK_KHR_acceleration_structure



## Module: android_surface

VK_KHR_android_surface



## Module: bind_memory2

VK_KHR_bind_memory2



## Module: buffer_device_address

VK_KHR_buffer_device_address



## Module: calibrated_timestamps

VK_KHR_calibrated_timestamps



## Module: cooperative_matrix

VK_KHR_cooperative_matrix



## Module: copy_commands2

VK_KHR_copy_commands2



## Module: create_renderpass2

VK_KHR_create_renderpass2



## Module: dedicated_allocation

VK_KHR_dedicated_allocation



## Module: deferred_host_operations

VK_KHR_deferred_host_operations



## Module: depth_stencil_resolve

VK_KHR_depth_stencil_resolve



## Module: descriptor_update_template

VK_KHR_descriptor_update_template



## Module: device_group

VK_KHR_device_group



## Module: device_group_creation

VK_KHR_device_group_creation



## Module: display

VK_KHR_display



## Module: display_swapchain

VK_KHR_display_swapchain



## Module: draw_indirect_count

VK_KHR_draw_indirect_count



## Module: driver_properties

VK_KHR_driver_properties



## Module: dynamic_rendering

VK_KHR_dynamic_rendering



## Module: dynamic_rendering_local_read

VK_KHR_dynamic_rendering_local_read



## Module: external_fence

VK_KHR_external_fence



## Module: external_fence_capabilities

VK_KHR_external_fence_capabilities



## Module: external_fence_fd

VK_KHR_external_fence_fd



## Module: external_fence_win32

VK_KHR_external_fence_win32



## Module: external_memory

VK_KHR_external_memory



## Module: external_memory_capabilities

VK_KHR_external_memory_capabilities



## Module: external_memory_fd

VK_KHR_external_memory_fd



## Module: external_memory_win32

VK_KHR_external_memory_win32



## Module: external_semaphore

VK_KHR_external_semaphore



## Module: external_semaphore_capabilities

VK_KHR_external_semaphore_capabilities



## Module: external_semaphore_fd

VK_KHR_external_semaphore_fd



## Module: external_semaphore_win32

VK_KHR_external_semaphore_win32



## Module: format_feature_flags2

VK_KHR_format_feature_flags2



## Module: fragment_shader_barycentric

VK_KHR_fragment_shader_barycentric



## Module: fragment_shading_rate

VK_KHR_fragment_shading_rate



## Module: get_display_properties2

VK_KHR_get_display_properties2



## Module: get_memory_requirements2

VK_KHR_get_memory_requirements2



## Module: get_physical_device_properties2

VK_KHR_get_physical_device_properties2



## Module: get_surface_capabilities2

VK_KHR_get_surface_capabilities2



## Module: global_priority

VK_KHR_global_priority



## Module: image_format_list

VK_KHR_image_format_list



## Module: imageless_framebuffer

VK_KHR_imageless_framebuffer



## Module: incremental_present

VK_KHR_incremental_present



## Module: index_type_uint8

VK_KHR_index_type_uint8



## Module: line_rasterization

VK_KHR_line_rasterization



## Module: load_store_op_none

VK_KHR_load_store_op_none



## Module: maintenance1

VK_KHR_maintenance1



## Module: maintenance2

VK_KHR_maintenance2



## Module: maintenance3

VK_KHR_maintenance3



## Module: maintenance4

VK_KHR_maintenance4



## Module: maintenance5

VK_KHR_maintenance5



## Module: maintenance6

VK_KHR_maintenance6



## Module: map_memory2

VK_KHR_map_memory2



## Module: multiview

VK_KHR_multiview



## Module: performance_query

VK_KHR_performance_query



## Module: pipeline_executable_properties

VK_KHR_pipeline_executable_properties



## Module: pipeline_library

VK_KHR_pipeline_library



## Module: portability_enumeration

VK_KHR_portability_enumeration



## Module: portability_subset

VK_KHR_portability_subset



## Module: present_id

VK_KHR_present_id



## Module: present_wait

VK_KHR_present_wait



## Module: push_descriptor

VK_KHR_push_descriptor



## Module: ray_query

VK_KHR_ray_query



## Module: ray_tracing_maintenance1

VK_KHR_ray_tracing_maintenance1



## Module: ray_tracing_pipeline

VK_KHR_ray_tracing_pipeline



## Module: ray_tracing_position_fetch

VK_KHR_ray_tracing_position_fetch



## Module: relaxed_block_layout

VK_KHR_relaxed_block_layout



## Module: sampler_mirror_clamp_to_edge

VK_KHR_sampler_mirror_clamp_to_edge



## Module: sampler_ycbcr_conversion

VK_KHR_sampler_ycbcr_conversion



## Module: separate_depth_stencil_layouts

VK_KHR_separate_depth_stencil_layouts



## Module: shader_atomic_int64

VK_KHR_shader_atomic_int64



## Module: shader_clock

VK_KHR_shader_clock



## Module: shader_draw_parameters

VK_KHR_shader_draw_parameters



## Module: shader_expect_assume

VK_KHR_shader_expect_assume



## Module: shader_float16_int8

VK_KHR_shader_float16_int8



## Module: shader_float_controls

VK_KHR_shader_float_controls



## Module: shader_float_controls2

VK_KHR_shader_float_controls2



## Module: shader_integer_dot_product

VK_KHR_shader_integer_dot_product



## Module: shader_maximal_reconvergence

VK_KHR_shader_maximal_reconvergence



## Module: shader_non_semantic_info

VK_KHR_shader_non_semantic_info



## Module: shader_quad_control

VK_KHR_shader_quad_control



## Module: shader_subgroup_extended_types

VK_KHR_shader_subgroup_extended_types



## Module: shader_subgroup_rotate

VK_KHR_shader_subgroup_rotate



## Module: shader_subgroup_uniform_control_flow

VK_KHR_shader_subgroup_uniform_control_flow



## Module: shader_terminate_invocation

VK_KHR_shader_terminate_invocation



## Module: shared_presentable_image

VK_KHR_shared_presentable_image



## Module: spirv_1_4

VK_KHR_spirv_1_4



## Module: storage_buffer_storage_class

VK_KHR_storage_buffer_storage_class



## Module: surface

VK_KHR_surface



## Module: surface_protected_capabilities

VK_KHR_surface_protected_capabilities



## Module: swapchain

VK_KHR_swapchain



## Module: swapchain_mutable_format

VK_KHR_swapchain_mutable_format



## Module: synchronization2

VK_KHR_synchronization2



## Module: timeline_semaphore

VK_KHR_timeline_semaphore



## Module: uniform_buffer_standard_layout

VK_KHR_uniform_buffer_standard_layout



## Module: variable_pointers

VK_KHR_variable_pointers



## Module: vertex_attribute_divisor

VK_KHR_vertex_attribute_divisor



## Module: video_decode_av1

VK_KHR_video_decode_av1



## Module: video_decode_h264

VK_KHR_video_decode_h264



## Module: video_decode_h265

VK_KHR_video_decode_h265



## Module: video_decode_queue

VK_KHR_video_decode_queue



## Module: video_encode_h264

VK_KHR_video_encode_h264



## Module: video_encode_h265

VK_KHR_video_encode_h265



## Module: video_encode_queue

VK_KHR_video_encode_queue



## Module: video_maintenance1

VK_KHR_video_maintenance1



## Module: video_queue

VK_KHR_video_queue



## Module: vulkan_memory_model

VK_KHR_vulkan_memory_model



## Module: wayland_surface

VK_KHR_wayland_surface



## Module: win32_keyed_mutex

VK_KHR_win32_keyed_mutex



## Module: win32_surface

VK_KHR_win32_surface



## Module: workgroup_memory_explicit_layout

VK_KHR_workgroup_memory_explicit_layout



## Module: xcb_surface

VK_KHR_xcb_surface



## Module: xlib_surface

VK_KHR_xlib_surface



## Module: zero_initialize_workgroup_memory

VK_KHR_zero_initialize_workgroup_memory



