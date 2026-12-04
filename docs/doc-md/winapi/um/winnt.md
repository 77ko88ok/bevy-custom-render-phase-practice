**winapi > um > winnt**

# Module: um::winnt

## Contents

**Structs**

- [`ACCESS_ALLOWED_ACE`](#access_allowed_ace)
- [`ACCESS_ALLOWED_CALLBACK_ACE`](#access_allowed_callback_ace)
- [`ACCESS_ALLOWED_CALLBACK_OBJECT_ACE`](#access_allowed_callback_object_ace)
- [`ACCESS_ALLOWED_OBJECT_ACE`](#access_allowed_object_ace)
- [`ACCESS_DENIED_ACE`](#access_denied_ace)
- [`ACCESS_DENIED_CALLBACK_ACE`](#access_denied_callback_ace)
- [`ACCESS_DENIED_CALLBACK_OBJECT_ACE`](#access_denied_callback_object_ace)
- [`ACCESS_DENIED_OBJECT_ACE`](#access_denied_object_ace)
- [`ACCESS_REASONS`](#access_reasons)
- [`ACE_HEADER`](#ace_header)
- [`ACL`](#acl)
- [`ACL_REVISION_INFORMATION`](#acl_revision_information)
- [`ACL_SIZE_INFORMATION`](#acl_size_information)
- [`ACTIVATION_CONTEXT`](#activation_context)
- [`ACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION`](#activation_context_assembly_detailed_information)
- [`ACTIVATION_CONTEXT_COMPATIBILITY_INFORMATION`](#activation_context_compatibility_information)
- [`ACTIVATION_CONTEXT_DETAILED_INFORMATION`](#activation_context_detailed_information)
- [`ACTIVATION_CONTEXT_QUERY_INDEX`](#activation_context_query_index)
- [`ACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION`](#activation_context_run_level_information)
- [`ADMINISTRATOR_POWER_POLICY`](#administrator_power_policy)
- [`ANON_OBJECT_HEADER`](#anon_object_header)
- [`ANON_OBJECT_HEADER_BIGOBJ`](#anon_object_header_bigobj)
- [`ANON_OBJECT_HEADER_V2`](#anon_object_header_v2)
- [`APPLICATIONLAUNCH_SETTING_VALUE`](#applicationlaunch_setting_value)
- [`ASSEMBLY_FILE_DETAILED_INFORMATION`](#assembly_file_detailed_information)
- [`BATTERY_REPORTING_SCALE`](#battery_reporting_scale)
- [`CACHE_DESCRIPTOR`](#cache_descriptor)
- [`CACHE_RELATIONSHIP`](#cache_relationship)
- [`CFG_CALL_TARGET_INFO`](#cfg_call_target_info)
- [`CLAIM_SECURITY_ATTRIBUTES_INFORMATION`](#claim_security_attributes_information)
- [`CLAIM_SECURITY_ATTRIBUTES_INFORMATION_Attribute`](#claim_security_attributes_information_attribute)
- [`CLAIM_SECURITY_ATTRIBUTE_FQBN_VALUE`](#claim_security_attribute_fqbn_value)
- [`CLAIM_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`](#claim_security_attribute_octet_string_value)
- [`CLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1`](#claim_security_attribute_relative_v1)
- [`CLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1_Values`](#claim_security_attribute_relative_v1_values)
- [`CLAIM_SECURITY_ATTRIBUTE_V1`](#claim_security_attribute_v1)
- [`CLAIM_SECURITY_ATTRIBUTE_V1_Values`](#claim_security_attribute_v1_values)
- [`CM_POWER_DATA`](#cm_power_data)
- [`COMPATIBILITY_CONTEXT_ELEMENT`](#compatibility_context_element)
- [`CONTEXT`](#context)
- [`CONTEXT_u`](#context_u)
- [`CONTEXT_u_s`](#context_u_s)
- [`DISPATCHER_CONTEXT`](#dispatcher_context)
- [`ENCLAVE_CREATE_INFO_SGX`](#enclave_create_info_sgx)
- [`ENCLAVE_INIT_INFO_SGX`](#enclave_init_info_sgx)
- [`ENLISTMENT_BASIC_INFORMATION`](#enlistment_basic_information)
- [`ENLISTMENT_CRM_INFORMATION`](#enlistment_crm_information)
- [`EVENTLOGRECORD`](#eventlogrecord)
- [`EVENTSFORLOGFILE`](#eventsforlogfile)
- [`EXCEPTION_POINTERS`](#exception_pointers)
- [`EXCEPTION_RECORD`](#exception_record)
- [`EXCEPTION_RECORD32`](#exception_record32)
- [`EXCEPTION_RECORD64`](#exception_record64)
- [`EXCEPTION_REGISTRATION_RECORD`](#exception_registration_record)
- [`FILE_ID_128`](#file_id_128)
- [`FILE_NOTIFY_INFORMATION`](#file_notify_information)
- [`FILE_SEGMENT_ELEMENT`](#file_segment_element)
- [`FLOAT128`](#float128)
- [`FPO_DATA`](#fpo_data)
- [`GENERIC_MAPPING`](#generic_mapping)
- [`GROUP_AFFINITY`](#group_affinity)
- [`GROUP_RELATIONSHIP`](#group_relationship)
- [`HARDWARE_COUNTER_DATA`](#hardware_counter_data)
- [`HEAP_OPTIMIZE_RESOURCES_INFORMATION`](#heap_optimize_resources_information)
- [`HIBERFILE_BUCKET`](#hiberfile_bucket)
- [`IMAGE_ALPHA64_RUNTIME_FUNCTION_ENTRY`](#image_alpha64_runtime_function_entry)
- [`IMAGE_ALPHA_RUNTIME_FUNCTION_ENTRY`](#image_alpha_runtime_function_entry)
- [`IMAGE_ARCHITECTURE_ENTRY`](#image_architecture_entry)
- [`IMAGE_ARCHITECTURE_HEADER`](#image_architecture_header)
- [`IMAGE_ARCHIVE_MEMBER_HEADER`](#image_archive_member_header)
- [`IMAGE_ARM64_RUNTIME_FUNCTION_ENTRY`](#image_arm64_runtime_function_entry)
- [`IMAGE_ARM_RUNTIME_FUNCTION_ENTRY`](#image_arm_runtime_function_entry)
- [`IMAGE_AUX_SYMBOL`](#image_aux_symbol)
- [`IMAGE_AUX_SYMBOL_CRC`](#image_aux_symbol_crc)
- [`IMAGE_AUX_SYMBOL_EX`](#image_aux_symbol_ex)
- [`IMAGE_AUX_SYMBOL_EX_CRC`](#image_aux_symbol_ex_crc)
- [`IMAGE_AUX_SYMBOL_EX_File`](#image_aux_symbol_ex_file)
- [`IMAGE_AUX_SYMBOL_EX_Section`](#image_aux_symbol_ex_section)
- [`IMAGE_AUX_SYMBOL_EX_Sym`](#image_aux_symbol_ex_sym)
- [`IMAGE_AUX_SYMBOL_EX_s`](#image_aux_symbol_ex_s)
- [`IMAGE_AUX_SYMBOL_File`](#image_aux_symbol_file)
- [`IMAGE_AUX_SYMBOL_Section`](#image_aux_symbol_section)
- [`IMAGE_AUX_SYMBOL_Sym`](#image_aux_symbol_sym)
- [`IMAGE_AUX_SYMBOL_Sym_FcnAry`](#image_aux_symbol_sym_fcnary)
- [`IMAGE_AUX_SYMBOL_Sym_FcnAry_Array`](#image_aux_symbol_sym_fcnary_array)
- [`IMAGE_AUX_SYMBOL_Sym_FcnAry_Function`](#image_aux_symbol_sym_fcnary_function)
- [`IMAGE_AUX_SYMBOL_Sym_Misc`](#image_aux_symbol_sym_misc)
- [`IMAGE_AUX_SYMBOL_Sym_Misc_LnSz`](#image_aux_symbol_sym_misc_lnsz)
- [`IMAGE_AUX_SYMBOL_TOKEN_DEF`](#image_aux_symbol_token_def)
- [`IMAGE_BASE_RELOCATION`](#image_base_relocation)
- [`IMAGE_BOUND_FORWARDER_REF`](#image_bound_forwarder_ref)
- [`IMAGE_BOUND_IMPORT_DESCRIPTOR`](#image_bound_import_descriptor)
- [`IMAGE_CE_RUNTIME_FUNCTION_ENTRY`](#image_ce_runtime_function_entry)
- [`IMAGE_COFF_SYMBOLS_HEADER`](#image_coff_symbols_header)
- [`IMAGE_COR20_HEADER`](#image_cor20_header)
- [`IMAGE_COR20_HEADER_u`](#image_cor20_header_u)
- [`IMAGE_DATA_DIRECTORY`](#image_data_directory)
- [`IMAGE_DEBUG_DIRECTORY`](#image_debug_directory)
- [`IMAGE_DEBUG_MISC`](#image_debug_misc)
- [`IMAGE_DELAYLOAD_DESCRIPTOR`](#image_delayload_descriptor)
- [`IMAGE_DELAYLOAD_DESCRIPTOR_Attributes`](#image_delayload_descriptor_attributes)
- [`IMAGE_DOS_HEADER`](#image_dos_header)
- [`IMAGE_DYNAMIC_RELOCATION32`](#image_dynamic_relocation32)
- [`IMAGE_DYNAMIC_RELOCATION32_V2`](#image_dynamic_relocation32_v2)
- [`IMAGE_DYNAMIC_RELOCATION64`](#image_dynamic_relocation64)
- [`IMAGE_DYNAMIC_RELOCATION64_V2`](#image_dynamic_relocation64_v2)
- [`IMAGE_DYNAMIC_RELOCATION_TABLE`](#image_dynamic_relocation_table)
- [`IMAGE_EPILOGUE_DYNAMIC_RELOCATION_HEADER`](#image_epilogue_dynamic_relocation_header)
- [`IMAGE_EXPORT_DIRECTORY`](#image_export_directory)
- [`IMAGE_FILE_HEADER`](#image_file_header)
- [`IMAGE_FUNCTION_ENTRY`](#image_function_entry)
- [`IMAGE_FUNCTION_ENTRY64`](#image_function_entry64)
- [`IMAGE_FUNCTION_ENTRY64_u`](#image_function_entry64_u)
- [`IMAGE_HOT_PATCH_BASE`](#image_hot_patch_base)
- [`IMAGE_HOT_PATCH_HASHES`](#image_hot_patch_hashes)
- [`IMAGE_HOT_PATCH_INFO`](#image_hot_patch_info)
- [`IMAGE_IMPORT_BY_NAME`](#image_import_by_name)
- [`IMAGE_IMPORT_DESCRIPTOR`](#image_import_descriptor)
- [`IMAGE_IMPORT_DESCRIPTOR_u`](#image_import_descriptor_u)
- [`IMAGE_LINENUMBER`](#image_linenumber)
- [`IMAGE_LINENUMBER_Type`](#image_linenumber_type)
- [`IMAGE_LOAD_CONFIG_CODE_INTEGRITY`](#image_load_config_code_integrity)
- [`IMAGE_LOAD_CONFIG_DIRECTORY32`](#image_load_config_directory32)
- [`IMAGE_LOAD_CONFIG_DIRECTORY64`](#image_load_config_directory64)
- [`IMAGE_NT_HEADERS32`](#image_nt_headers32)
- [`IMAGE_NT_HEADERS64`](#image_nt_headers64)
- [`IMAGE_OPTIONAL_HEADER32`](#image_optional_header32)
- [`IMAGE_OPTIONAL_HEADER64`](#image_optional_header64)
- [`IMAGE_OS2_HEADER`](#image_os2_header)
- [`IMAGE_PROLOGUE_DYNAMIC_RELOCATION_HEADER`](#image_prologue_dynamic_relocation_header)
- [`IMAGE_RELOCATION`](#image_relocation)
- [`IMAGE_RELOCATION_u`](#image_relocation_u)
- [`IMAGE_RESOURCE_DATA_ENTRY`](#image_resource_data_entry)
- [`IMAGE_RESOURCE_DIRECTORY`](#image_resource_directory)
- [`IMAGE_RESOURCE_DIRECTORY_ENTRY`](#image_resource_directory_entry)
- [`IMAGE_RESOURCE_DIRECTORY_ENTRY_u`](#image_resource_directory_entry_u)
- [`IMAGE_RESOURCE_DIRECTORY_ENTRY_u_s`](#image_resource_directory_entry_u_s)
- [`IMAGE_RESOURCE_DIRECTORY_STRING`](#image_resource_directory_string)
- [`IMAGE_RESOURCE_DIR_STRING_U`](#image_resource_dir_string_u)
- [`IMAGE_ROM_HEADERS`](#image_rom_headers)
- [`IMAGE_ROM_OPTIONAL_HEADER`](#image_rom_optional_header)
- [`IMAGE_RUNTIME_FUNCTION_ENTRY_u`](#image_runtime_function_entry_u)
- [`IMAGE_SECTION_HEADER`](#image_section_header)
- [`IMAGE_SECTION_HEADER_Misc`](#image_section_header_misc)
- [`IMAGE_SEPARATE_DEBUG_HEADER`](#image_separate_debug_header)
- [`IMAGE_SYMBOL`](#image_symbol)
- [`IMAGE_SYMBOL_EX`](#image_symbol_ex)
- [`IMAGE_SYMBOL_EX_N`](#image_symbol_ex_n)
- [`IMAGE_SYMBOL_EX_N_Name`](#image_symbol_ex_n_name)
- [`IMAGE_SYMBOL_N`](#image_symbol_n)
- [`IMAGE_SYMBOL_N_Name`](#image_symbol_n_name)
- [`IMAGE_THUNK_DATA32`](#image_thunk_data32)
- [`IMAGE_THUNK_DATA32_u1`](#image_thunk_data32_u1)
- [`IMAGE_THUNK_DATA64`](#image_thunk_data64)
- [`IMAGE_THUNK_DATA64_u1`](#image_thunk_data64_u1)
- [`IMAGE_TLS_DIRECTORY32`](#image_tls_directory32)
- [`IMAGE_TLS_DIRECTORY64`](#image_tls_directory64)
- [`IMAGE_VXD_HEADER`](#image_vxd_header)
- [`IMPORT_OBJECT_HEADER`](#import_object_header)
- [`IMPORT_OBJECT_HEADER_u`](#import_object_header_u)
- [`IO_COUNTERS`](#io_counters)
- [`JOBOBJECT_ASSOCIATE_COMPLETION_PORT`](#jobobject_associate_completion_port)
- [`JOBOBJECT_BASIC_ACCOUNTING_INFORMATION`](#jobobject_basic_accounting_information)
- [`JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION`](#jobobject_basic_and_io_accounting_information)
- [`JOBOBJECT_BASIC_LIMIT_INFORMATION`](#jobobject_basic_limit_information)
- [`JOBOBJECT_BASIC_PROCESS_ID_LIST`](#jobobject_basic_process_id_list)
- [`JOBOBJECT_BASIC_UI_RESTRICTIONS`](#jobobject_basic_ui_restrictions)
- [`JOBOBJECT_CPU_RATE_CONTROL_INFORMATION`](#jobobject_cpu_rate_control_information)
- [`JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_u`](#jobobject_cpu_rate_control_information_u)
- [`JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_u_s`](#jobobject_cpu_rate_control_information_u_s)
- [`JOBOBJECT_END_OF_JOB_TIME_INFORMATION`](#jobobject_end_of_job_time_information)
- [`JOBOBJECT_EXTENDED_LIMIT_INFORMATION`](#jobobject_extended_limit_information)
- [`JOBOBJECT_IO_ATTRIBUTION_INFORMATION`](#jobobject_io_attribution_information)
- [`JOBOBJECT_IO_ATTRIBUTION_STATS`](#jobobject_io_attribution_stats)
- [`JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE`](#jobobject_io_rate_control_information_native)
- [`JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE_V2`](#jobobject_io_rate_control_information_native_v2)
- [`JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE_V3`](#jobobject_io_rate_control_information_native_v3)
- [`JOBOBJECT_JOBSET_INFORMATION`](#jobobject_jobset_information)
- [`JOBOBJECT_LIMIT_VIOLATION_INFORMATION`](#jobobject_limit_violation_information)
- [`JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2`](#jobobject_limit_violation_information_2)
- [`JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u1`](#jobobject_limit_violation_information_2_u1)
- [`JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u2`](#jobobject_limit_violation_information_2_u2)
- [`JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u3`](#jobobject_limit_violation_information_2_u3)
- [`JOBOBJECT_NET_RATE_CONTROL_INFORMATION`](#jobobject_net_rate_control_information)
- [`JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION`](#jobobject_notification_limit_information)
- [`JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2`](#jobobject_notification_limit_information_2)
- [`JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u1`](#jobobject_notification_limit_information_2_u1)
- [`JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u2`](#jobobject_notification_limit_information_2_u2)
- [`JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u3`](#jobobject_notification_limit_information_2_u3)
- [`JOBOBJECT_SECURITY_LIMIT_INFORMATION`](#jobobject_security_limit_information)
- [`JOB_SET_ARRAY`](#job_set_array)
- [`KNONVOLATILE_CONTEXT_POINTERS`](#knonvolatile_context_pointers)
- [`KNONVOLATILE_CONTEXT_POINTERS_u1`](#knonvolatile_context_pointers_u1)
- [`KNONVOLATILE_CONTEXT_POINTERS_u1_s`](#knonvolatile_context_pointers_u1_s)
- [`KNONVOLATILE_CONTEXT_POINTERS_u2`](#knonvolatile_context_pointers_u2)
- [`KNONVOLATILE_CONTEXT_POINTERS_u2_s`](#knonvolatile_context_pointers_u2_s)
- [`KTMOBJECT_CURSOR`](#ktmobject_cursor)
- [`LDT_ENTRY`](#ldt_entry)
- [`LDT_ENTRY_Bits`](#ldt_entry_bits)
- [`LDT_ENTRY_Bytes`](#ldt_entry_bytes)
- [`LDT_ENTRY_HighWord`](#ldt_entry_highword)
- [`LIST_ENTRY`](#list_entry)
- [`LIST_ENTRY32`](#list_entry32)
- [`LIST_ENTRY64`](#list_entry64)
- [`LUID_AND_ATTRIBUTES`](#luid_and_attributes)
- [`M128A`](#m128a)
- [`MEMORY_BASIC_INFORMATION`](#memory_basic_information)
- [`MEMORY_BASIC_INFORMATION32`](#memory_basic_information32)
- [`MEMORY_BASIC_INFORMATION64`](#memory_basic_information64)
- [`MESSAGE_RESOURCE_BLOCK`](#message_resource_block)
- [`MESSAGE_RESOURCE_DATA`](#message_resource_data)
- [`MESSAGE_RESOURCE_ENTRY`](#message_resource_entry)
- [`NETWORK_APP_INSTANCE_EA`](#network_app_instance_ea)
- [`NON_PAGED_DEBUG_INFO`](#non_paged_debug_info)
- [`NOTIFY_USER_POWER_SETTING`](#notify_user_power_setting)
- [`NT_TIB`](#nt_tib)
- [`NT_TIB32`](#nt_tib32)
- [`NT_TIB32_u`](#nt_tib32_u)
- [`NT_TIB64`](#nt_tib64)
- [`NT_TIB64_u`](#nt_tib64_u)
- [`NT_TIB_u`](#nt_tib_u)
- [`NUMA_NODE_RELATIONSHIP`](#numa_node_relationship)
- [`NV_MEMORY_RANGE`](#nv_memory_range)
- [`OBJECTID`](#objectid)
- [`OBJECT_TYPE_LIST`](#object_type_list)
- [`OSVERSIONINFOA`](#osversioninfoa)
- [`OSVERSIONINFOEXA`](#osversioninfoexa)
- [`OSVERSIONINFOEXW`](#osversioninfoexw)
- [`OSVERSIONINFOW`](#osversioninfow)
- [`PACKEDEVENTINFO`](#packedeventinfo)
- [`PERFORMANCE_DATA`](#performance_data)
- [`POWER_ACTION_POLICY`](#power_action_policy)
- [`POWER_IDLE_RESILIENCY`](#power_idle_resiliency)
- [`POWER_MONITOR_INVOCATION`](#power_monitor_invocation)
- [`POWER_PLATFORM_INFORMATION`](#power_platform_information)
- [`POWER_SESSION_CONNECT`](#power_session_connect)
- [`POWER_SESSION_RIT_STATE`](#power_session_rit_state)
- [`POWER_SESSION_TIMEOUTS`](#power_session_timeouts)
- [`POWER_SESSION_WINLOGON`](#power_session_winlogon)
- [`POWER_USER_PRESENCE`](#power_user_presence)
- [`PPM_IDLESTATE_EVENT`](#ppm_idlestate_event)
- [`PPM_IDLE_ACCOUNTING`](#ppm_idle_accounting)
- [`PPM_IDLE_ACCOUNTING_EX`](#ppm_idle_accounting_ex)
- [`PPM_IDLE_STATE_ACCOUNTING`](#ppm_idle_state_accounting)
- [`PPM_IDLE_STATE_ACCOUNTING_EX`](#ppm_idle_state_accounting_ex)
- [`PPM_IDLE_STATE_BUCKET_EX`](#ppm_idle_state_bucket_ex)
- [`PPM_PERFSTATE_DOMAIN_EVENT`](#ppm_perfstate_domain_event)
- [`PPM_PERFSTATE_EVENT`](#ppm_perfstate_event)
- [`PPM_THERMALCHANGE_EVENT`](#ppm_thermalchange_event)
- [`PPM_THERMAL_POLICY_EVENT`](#ppm_thermal_policy_event)
- [`PPM_WMI_IDLE_STATE`](#ppm_wmi_idle_state)
- [`PPM_WMI_IDLE_STATES`](#ppm_wmi_idle_states)
- [`PPM_WMI_IDLE_STATES_EX`](#ppm_wmi_idle_states_ex)
- [`PPM_WMI_LEGACY_PERFSTATE`](#ppm_wmi_legacy_perfstate)
- [`PPM_WMI_PERF_STATE`](#ppm_wmi_perf_state)
- [`PPM_WMI_PERF_STATES`](#ppm_wmi_perf_states)
- [`PPM_WMI_PERF_STATES_EX`](#ppm_wmi_perf_states_ex)
- [`PRIVILEGE_SET`](#privilege_set)
- [`PROCESSOR_GROUP_INFO`](#processor_group_info)
- [`PROCESSOR_IDLESTATE_INFO`](#processor_idlestate_info)
- [`PROCESSOR_IDLESTATE_POLICY`](#processor_idlestate_policy)
- [`PROCESSOR_IDLESTATE_POLICY_Flags`](#processor_idlestate_policy_flags)
- [`PROCESSOR_NUMBER`](#processor_number)
- [`PROCESSOR_PERFSTATE_POLICY`](#processor_perfstate_policy)
- [`PROCESSOR_PERFSTATE_POLICY_u`](#processor_perfstate_policy_u)
- [`PROCESSOR_PERFSTATE_POLICY_u_Flags`](#processor_perfstate_policy_u_flags)
- [`PROCESSOR_POWER_POLICY`](#processor_power_policy)
- [`PROCESSOR_POWER_POLICY_INFO`](#processor_power_policy_info)
- [`PROCESSOR_RELATIONSHIP`](#processor_relationship)
- [`PROCESS_MITIGATION_ASLR_POLICY`](#process_mitigation_aslr_policy)
- [`PROCESS_MITIGATION_BINARY_SIGNATURE_POLICY`](#process_mitigation_binary_signature_policy)
- [`PROCESS_MITIGATION_CHILD_PROCESS_POLICY`](#process_mitigation_child_process_policy)
- [`PROCESS_MITIGATION_CONTROL_FLOW_GUARD_POLICY`](#process_mitigation_control_flow_guard_policy)
- [`PROCESS_MITIGATION_DEP_POLICY`](#process_mitigation_dep_policy)
- [`PROCESS_MITIGATION_DYNAMIC_CODE_POLICY`](#process_mitigation_dynamic_code_policy)
- [`PROCESS_MITIGATION_EXTENSION_POINT_DISABLE_POLICY`](#process_mitigation_extension_point_disable_policy)
- [`PROCESS_MITIGATION_FONT_DISABLE_POLICY`](#process_mitigation_font_disable_policy)
- [`PROCESS_MITIGATION_IMAGE_LOAD_POLICY`](#process_mitigation_image_load_policy)
- [`PROCESS_MITIGATION_PAYLOAD_RESTRICTION_POLICY`](#process_mitigation_payload_restriction_policy)
- [`PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY`](#process_mitigation_strict_handle_check_policy)
- [`PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`](#process_mitigation_system_call_disable_policy)
- [`PROCESS_MITIGATION_SYSTEM_CALL_FILTER_POLICY`](#process_mitigation_system_call_filter_policy)
- [`QUOTA_LIMITS`](#quota_limits)
- [`QUOTA_LIMITS_EX`](#quota_limits_ex)
- [`RATE_QUOTA_LIMIT`](#rate_quota_limit)
- [`REPARSE_GUID_DATA_BUFFER`](#reparse_guid_data_buffer)
- [`REPARSE_GUID_DATA_BUFFER_GenericReparseBuffer`](#reparse_guid_data_buffer_genericreparsebuffer)
- [`RESOURCEMANAGER_BASIC_INFORMATION`](#resourcemanager_basic_information)
- [`RESOURCEMANAGER_COMPLETION_INFORMATION`](#resourcemanager_completion_information)
- [`RESUME_PERFORMANCE`](#resume_performance)
- [`RTL_BARRIER`](#rtl_barrier)
- [`RTL_CONDITION_VARIABLE`](#rtl_condition_variable)
- [`RTL_CRITICAL_SECTION`](#rtl_critical_section)
- [`RTL_CRITICAL_SECTION_DEBUG`](#rtl_critical_section_debug)
- [`RTL_RUN_ONCE`](#rtl_run_once)
- [`RTL_SRWLOCK`](#rtl_srwlock)
- [`SCOPE_TABLE_AMD64`](#scope_table_amd64)
- [`SCOPE_TABLE_AMD64_ScopeRecord`](#scope_table_amd64_scoperecord)
- [`SCOPE_TABLE_ARM64`](#scope_table_arm64)
- [`SCOPE_TABLE_ARM64_ScopeRecord`](#scope_table_arm64_scoperecord)
- [`SCRUB_DATA_INPUT`](#scrub_data_input)
- [`SCRUB_DATA_OUTPUT`](#scrub_data_output)
- [`SCRUB_PARITY_EXTENT`](#scrub_parity_extent)
- [`SCRUB_PARITY_EXTENT_DATA`](#scrub_parity_extent_data)
- [`SECURITY_CAPABILITIES`](#security_capabilities)
- [`SECURITY_DESCRIPTOR`](#security_descriptor)
- [`SECURITY_DESCRIPTOR_RELATIVE`](#security_descriptor_relative)
- [`SECURITY_OBJECT_AI_PARAMS`](#security_object_ai_params)
- [`SECURITY_QUALITY_OF_SERVICE`](#security_quality_of_service)
- [`SERVERSILO_BASIC_INFORMATION`](#serversilo_basic_information)
- [`SET_POWER_SETTING_VALUE`](#set_power_setting_value)
- [`SE_ACCESS_REPLY`](#se_access_reply)
- [`SE_ACCESS_REQUEST`](#se_access_request)
- [`SE_IMPERSONATION_STATE`](#se_impersonation_state)
- [`SE_SECURITY_DESCRIPTOR`](#se_security_descriptor)
- [`SE_SID`](#se_sid)
- [`SE_TOKEN_USER`](#se_token_user)
- [`SE_TOKEN_USER_u1`](#se_token_user_u1)
- [`SE_TOKEN_USER_u2`](#se_token_user_u2)
- [`SHARED_VIRTUAL_DISK_SUPPORT`](#shared_virtual_disk_support)
- [`SID`](#sid)
- [`SID_AND_ATTRIBUTES`](#sid_and_attributes)
- [`SID_AND_ATTRIBUTES_HASH`](#sid_and_attributes_hash)
- [`SID_IDENTIFIER_AUTHORITY`](#sid_identifier_authority)
- [`SILOOBJECT_BASIC_INFORMATION`](#siloobject_basic_information)
- [`SINGLE_LIST_ENTRY`](#single_list_entry)
- [`SLIST_ENTRY`](#slist_entry)
- [`SLIST_HEADER`](#slist_header)
- [`SLIST_HEADER_HeaderX64`](#slist_header_headerx64)
- [`SLIST_HEADER_s`](#slist_header_s)
- [`SUPPORTED_OS_INFO`](#supported_os_info)
- [`SYSTEM_ACCESS_FILTER_ACE`](#system_access_filter_ace)
- [`SYSTEM_ALARM_ACE`](#system_alarm_ace)
- [`SYSTEM_ALARM_CALLBACK_ACE`](#system_alarm_callback_ace)
- [`SYSTEM_ALARM_CALLBACK_OBJECT_ACE`](#system_alarm_callback_object_ace)
- [`SYSTEM_ALARM_OBJECT_ACE`](#system_alarm_object_ace)
- [`SYSTEM_AUDIT_ACE`](#system_audit_ace)
- [`SYSTEM_AUDIT_CALLBACK_ACE`](#system_audit_callback_ace)
- [`SYSTEM_AUDIT_CALLBACK_OBJECT_ACE`](#system_audit_callback_object_ace)
- [`SYSTEM_AUDIT_OBJECT_ACE`](#system_audit_object_ace)
- [`SYSTEM_BATTERY_STATE`](#system_battery_state)
- [`SYSTEM_CPU_SET_INFORMATION`](#system_cpu_set_information)
- [`SYSTEM_CPU_SET_INFORMATION_CpuSet`](#system_cpu_set_information_cpuset)
- [`SYSTEM_LOGICAL_PROCESSOR_INFORMATION`](#system_logical_processor_information)
- [`SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX`](#system_logical_processor_information_ex)
- [`SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX_u`](#system_logical_processor_information_ex_u)
- [`SYSTEM_LOGICAL_PROCESSOR_INFORMATION_NumaNode`](#system_logical_processor_information_numanode)
- [`SYSTEM_LOGICAL_PROCESSOR_INFORMATION_ProcessorCore`](#system_logical_processor_information_processorcore)
- [`SYSTEM_LOGICAL_PROCESSOR_INFORMATION_u`](#system_logical_processor_information_u)
- [`SYSTEM_MANDATORY_LABEL_ACE`](#system_mandatory_label_ace)
- [`SYSTEM_POWER_CAPABILITIES`](#system_power_capabilities)
- [`SYSTEM_POWER_LEVEL`](#system_power_level)
- [`SYSTEM_POWER_POLICY`](#system_power_policy)
- [`SYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION`](#system_processor_cycle_time_information)
- [`SYSTEM_PROCESS_TRUST_LABEL_ACE`](#system_process_trust_label_ace)
- [`SYSTEM_RESOURCE_ATTRIBUTE_ACE`](#system_resource_attribute_ace)
- [`SYSTEM_SCOPED_POLICY_ID_ACE`](#system_scoped_policy_id_ace)
- [`TAPE_CREATE_PARTITION`](#tape_create_partition)
- [`TAPE_ERASE`](#tape_erase)
- [`TAPE_GET_DRIVE_PARAMETERS`](#tape_get_drive_parameters)
- [`TAPE_GET_MEDIA_PARAMETERS`](#tape_get_media_parameters)
- [`TAPE_GET_POSITION`](#tape_get_position)
- [`TAPE_PREPARE`](#tape_prepare)
- [`TAPE_SET_DRIVE_PARAMETERS`](#tape_set_drive_parameters)
- [`TAPE_SET_MEDIA_PARAMETERS`](#tape_set_media_parameters)
- [`TAPE_SET_POSITION`](#tape_set_position)
- [`TAPE_WMI_OPERATIONS`](#tape_wmi_operations)
- [`TAPE_WRITE_MARKS`](#tape_write_marks)
- [`TOKEN_ACCESS_INFORMATION`](#token_access_information)
- [`TOKEN_APPCONTAINER_INFORMATION`](#token_appcontainer_information)
- [`TOKEN_AUDIT_POLICY`](#token_audit_policy)
- [`TOKEN_BNO_ISOLATION_INFORMATION`](#token_bno_isolation_information)
- [`TOKEN_CONTROL`](#token_control)
- [`TOKEN_DEFAULT_DACL`](#token_default_dacl)
- [`TOKEN_DEVICE_CLAIMS`](#token_device_claims)
- [`TOKEN_ELEVATION`](#token_elevation)
- [`TOKEN_GROUPS`](#token_groups)
- [`TOKEN_GROUPS_AND_PRIVILEGES`](#token_groups_and_privileges)
- [`TOKEN_LINKED_TOKEN`](#token_linked_token)
- [`TOKEN_MANDATORY_LABEL`](#token_mandatory_label)
- [`TOKEN_MANDATORY_POLICY`](#token_mandatory_policy)
- [`TOKEN_ORIGIN`](#token_origin)
- [`TOKEN_OWNER`](#token_owner)
- [`TOKEN_PRIMARY_GROUP`](#token_primary_group)
- [`TOKEN_PRIVILEGES`](#token_privileges)
- [`TOKEN_SID_INFORMATION`](#token_sid_information)
- [`TOKEN_SOURCE`](#token_source)
- [`TOKEN_STATISTICS`](#token_statistics)
- [`TOKEN_USER`](#token_user)
- [`TOKEN_USER_CLAIMS`](#token_user_claims)
- [`TP_CALLBACK_ENVIRON_V3`](#tp_callback_environ_v3)
- [`TP_CALLBACK_ENVIRON_V3_u`](#tp_callback_environ_v3_u)
- [`TP_CALLBACK_ENVIRON_V3_u_s`](#tp_callback_environ_v3_u_s)
- [`TP_CALLBACK_INSTANCE`](#tp_callback_instance)
- [`TP_CLEANUP_GROUP`](#tp_cleanup_group)
- [`TP_IO`](#tp_io)
- [`TP_POOL`](#tp_pool)
- [`TP_POOL_STACK_INFORMATION`](#tp_pool_stack_information)
- [`TP_TIMER`](#tp_timer)
- [`TP_WAIT`](#tp_wait)
- [`TP_WORK`](#tp_work)
- [`TRANSACTIONMANAGER_BASIC_INFORMATION`](#transactionmanager_basic_information)
- [`TRANSACTIONMANAGER_LOGPATH_INFORMATION`](#transactionmanager_logpath_information)
- [`TRANSACTIONMANAGER_LOG_INFORMATION`](#transactionmanager_log_information)
- [`TRANSACTIONMANAGER_OLDEST_INFORMATION`](#transactionmanager_oldest_information)
- [`TRANSACTIONMANAGER_RECOVERY_INFORMATION`](#transactionmanager_recovery_information)
- [`TRANSACTION_BASIC_INFORMATION`](#transaction_basic_information)
- [`TRANSACTION_BIND_INFORMATION`](#transaction_bind_information)
- [`TRANSACTION_ENLISTMENTS_INFORMATION`](#transaction_enlistments_information)
- [`TRANSACTION_ENLISTMENT_PAIR`](#transaction_enlistment_pair)
- [`TRANSACTION_LIST_ENTRY`](#transaction_list_entry)
- [`TRANSACTION_LIST_INFORMATION`](#transaction_list_information)
- [`TRANSACTION_PROPERTIES_INFORMATION`](#transaction_properties_information)
- [`TRANSACTION_SUPERIOR_ENLISTMENT_INFORMATION`](#transaction_superior_enlistment_information)
- [`UMS_CREATE_THREAD_ATTRIBUTES`](#ums_create_thread_attributes)
- [`UNWIND_HISTORY_TABLE`](#unwind_history_table)
- [`UNWIND_HISTORY_TABLE_ENTRY`](#unwind_history_table_entry)
- [`WOW64_ARCHITECTURE_INFORMATION`](#wow64_architecture_information)
- [`WOW64_CONTEXT`](#wow64_context)
- [`WOW64_DESCRIPTOR_TABLE_ENTRY`](#wow64_descriptor_table_entry)
- [`WOW64_FLOATING_SAVE_AREA`](#wow64_floating_save_area)
- [`WOW64_LDT_ENTRY`](#wow64_ldt_entry)
- [`WOW64_LDT_ENTRY_Bits`](#wow64_ldt_entry_bits)
- [`WOW64_LDT_ENTRY_Bytes`](#wow64_ldt_entry_bytes)
- [`WOW64_LDT_ENTRY_HighWord`](#wow64_ldt_entry_highword)
- [`XSAVE_AREA`](#xsave_area)
- [`XSAVE_AREA_HEADER`](#xsave_area_header)
- [`XSAVE_FORMAT`](#xsave_format)
- [`XSTATE_CONFIGURATION`](#xstate_configuration)
- [`XSTATE_CONTEXT`](#xstate_context)
- [`XSTATE_FEATURE`](#xstate_feature)
- [`_IMAGE_RUNTIME_FUNCTION_ENTRY`](#_image_runtime_function_entry)

**Functions**

- [`BTYPE`](#btype)
- [`DECREF`](#decref)
- [`HEAP_MAKE_TAG_FLAGS`](#heap_make_tag_flags)
- [`IMAGE_ORDINAL`](#image_ordinal)
- [`IMAGE_ORDINAL32`](#image_ordinal32)
- [`IMAGE_ORDINAL64`](#image_ordinal64)
- [`IMAGE_SNAP_BY_ORDINAL`](#image_snap_by_ordinal)
- [`IMAGE_SNAP_BY_ORDINAL32`](#image_snap_by_ordinal32)
- [`IMAGE_SNAP_BY_ORDINAL64`](#image_snap_by_ordinal64)
- [`INCREF`](#incref)
- [`ISARY`](#isary)
- [`ISFCN`](#isfcn)
- [`ISPTR`](#isptr)
- [`ISTAG`](#istag)
- [`IS_DISPATCHING`](#is_dispatching)
- [`IS_TARGET_UNWIND`](#is_target_unwind)
- [`IS_UNWINDING`](#is_unwinding)
- [`IS_VALIDATION_ENABLED`](#is_validation_enabled)
- [`IsReparseTagDirectory`](#isreparsetagdirectory)
- [`IsReparseTagMicrosoft`](#isreparsetagmicrosoft)
- [`IsReparseTagNameSurrogate`](#isreparsetagnamesurrogate)
- [`IsVirtualDiskFileShared`](#isvirtualdiskfileshared)
- [`LANGIDFROMLCID`](#langidfromlcid)
- [`MAKELANGID`](#makelangid)
- [`MAKELCID`](#makelcid)
- [`MAKESORTLCID`](#makesortlcid)
- [`MANDATORY_LEVEL_TO_MANDATORY_RID`](#mandatory_level_to_mandatory_rid)
- [`PRIMARYLANGID`](#primarylangid)
- [`RtlAddFunctionTable`](#rtladdfunctiontable)
- [`RtlAddGrowableFunctionTable`](#rtladdgrowablefunctiontable)
- [`RtlCaptureContext`](#rtlcapturecontext)
- [`RtlCaptureStackBackTrace`](#rtlcapturestackbacktrace)
- [`RtlCompareMemory`](#rtlcomparememory)
- [`RtlConvertDeviceFamilyInfoToString`](#rtlconvertdevicefamilyinfotostring)
- [`RtlCopyMemory`](#rtlcopymemory)
- [`RtlCrc32`](#rtlcrc32)
- [`RtlCrc64`](#rtlcrc64)
- [`RtlDeleteFunctionTable`](#rtldeletefunctiontable)
- [`RtlDeleteGrowableFunctionTable`](#rtldeletegrowablefunctiontable)
- [`RtlFillMemory`](#rtlfillmemory)
- [`RtlFirstEntrySList`](#rtlfirstentryslist)
- [`RtlGetDeviceFamilyInfoEnum`](#rtlgetdevicefamilyinfoenum)
- [`RtlGetProductInfo`](#rtlgetproductinfo)
- [`RtlGrowFunctionTable`](#rtlgrowfunctiontable)
- [`RtlInitializeSListHead`](#rtlinitializeslisthead)
- [`RtlInstallFunctionTableCallback`](#rtlinstallfunctiontablecallback)
- [`RtlInterlockedFlushSList`](#rtlinterlockedflushslist)
- [`RtlInterlockedPopEntrySList`](#rtlinterlockedpopentryslist)
- [`RtlInterlockedPushEntrySList`](#rtlinterlockedpushentryslist)
- [`RtlInterlockedPushListSListEx`](#rtlinterlockedpushlistslistex)
- [`RtlLookupFunctionEntry`](#rtllookupfunctionentry)
- [`RtlMoveMemory`](#rtlmovememory)
- [`RtlOsDeploymentState`](#rtlosdeploymentstate)
- [`RtlPcToFileHeader`](#rtlpctofileheader)
- [`RtlQueryDepthSList`](#rtlquerydepthslist)
- [`RtlRestoreContext`](#rtlrestorecontext)
- [`RtlSwitchedVVI`](#rtlswitchedvvi)
- [`RtlUnwind`](#rtlunwind)
- [`RtlUnwindEx`](#rtlunwindex)
- [`RtlVirtualUnwind`](#rtlvirtualunwind)
- [`RtlZeroMemory`](#rtlzeromemory)
- [`SORTIDFROMLCID`](#sortidfromlcid)
- [`SORTVERSIONFROMLCID`](#sortversionfromlcid)
- [`SUBLANGID`](#sublangid)
- [`VALID_IMPERSONATION_LEVEL`](#valid_impersonation_level)
- [`VerSetConditionMask`](#versetconditionmask)
- [`WT_SET_MAX_THREADPOOL_THREADS`](#wt_set_max_threadpool_threads)

**Constants**

- [`ACCESS_ALLOWED_ACE_TYPE`](#access_allowed_ace_type)
- [`ACCESS_ALLOWED_CALLBACK_ACE_TYPE`](#access_allowed_callback_ace_type)
- [`ACCESS_ALLOWED_CALLBACK_OBJECT_ACE_TYPE`](#access_allowed_callback_object_ace_type)
- [`ACCESS_ALLOWED_COMPOUND_ACE_TYPE`](#access_allowed_compound_ace_type)
- [`ACCESS_ALLOWED_OBJECT_ACE_TYPE`](#access_allowed_object_ace_type)
- [`ACCESS_DENIED_ACE_TYPE`](#access_denied_ace_type)
- [`ACCESS_DENIED_CALLBACK_ACE_TYPE`](#access_denied_callback_ace_type)
- [`ACCESS_DENIED_CALLBACK_OBJECT_ACE_TYPE`](#access_denied_callback_object_ace_type)
- [`ACCESS_DENIED_OBJECT_ACE_TYPE`](#access_denied_object_ace_type)
- [`ACCESS_DS_OBJECT_TYPE_NAME`](#access_ds_object_type_name)
- [`ACCESS_DS_SOURCE`](#access_ds_source)
- [`ACCESS_FILTER_SECURITY_INFORMATION`](#access_filter_security_information)
- [`ACCESS_MAX_LEVEL`](#access_max_level)
- [`ACCESS_MAX_MS_ACE_TYPE`](#access_max_ms_ace_type)
- [`ACCESS_MAX_MS_OBJECT_ACE_TYPE`](#access_max_ms_object_ace_type)
- [`ACCESS_MAX_MS_V2_ACE_TYPE`](#access_max_ms_v2_ace_type)
- [`ACCESS_MAX_MS_V3_ACE_TYPE`](#access_max_ms_v3_ace_type)
- [`ACCESS_MAX_MS_V4_ACE_TYPE`](#access_max_ms_v4_ace_type)
- [`ACCESS_MAX_MS_V5_ACE_TYPE`](#access_max_ms_v5_ace_type)
- [`ACCESS_MIN_MS_ACE_TYPE`](#access_min_ms_ace_type)
- [`ACCESS_MIN_MS_OBJECT_ACE_TYPE`](#access_min_ms_object_ace_type)
- [`ACCESS_OBJECT_GUID`](#access_object_guid)
- [`ACCESS_PROPERTY_GUID`](#access_property_guid)
- [`ACCESS_PROPERTY_SET_GUID`](#access_property_set_guid)
- [`ACCESS_REASON_DATA_MASK`](#access_reason_data_mask)
- [`ACCESS_REASON_EXDATA_MASK`](#access_reason_exdata_mask)
- [`ACCESS_REASON_STAGING_MASK`](#access_reason_staging_mask)
- [`ACCESS_REASON_TYPE_MASK`](#access_reason_type_mask)
- [`ACCESS_SYSTEM_SECURITY`](#access_system_security)
- [`ACE_INHERITED_OBJECT_TYPE_PRESENT`](#ace_inherited_object_type_present)
- [`ACE_OBJECT_TYPE_PRESENT`](#ace_object_type_present)
- [`ACL_REVISION`](#acl_revision)
- [`ACL_REVISION1`](#acl_revision1)
- [`ACL_REVISION2`](#acl_revision2)
- [`ACL_REVISION3`](#acl_revision3)
- [`ACL_REVISION4`](#acl_revision4)
- [`ACL_REVISION_DS`](#acl_revision_ds)
- [`ACPI_PPM_HARDWARE_ALL`](#acpi_ppm_hardware_all)
- [`ACPI_PPM_SOFTWARE_ALL`](#acpi_ppm_software_all)
- [`ACPI_PPM_SOFTWARE_ANY`](#acpi_ppm_software_any)
- [`ACTCTX_COMPATIBILITY_ELEMENT_TYPE_MITIGATION`](#actctx_compatibility_element_type_mitigation)
- [`ACTCTX_COMPATIBILITY_ELEMENT_TYPE_OS`](#actctx_compatibility_element_type_os)
- [`ACTCTX_COMPATIBILITY_ELEMENT_TYPE_UNKNOWN`](#actctx_compatibility_element_type_unknown)
- [`ACTCTX_RUN_LEVEL_AS_INVOKER`](#actctx_run_level_as_invoker)
- [`ACTCTX_RUN_LEVEL_HIGHEST_AVAILABLE`](#actctx_run_level_highest_available)
- [`ACTCTX_RUN_LEVEL_NUMBERS`](#actctx_run_level_numbers)
- [`ACTCTX_RUN_LEVEL_REQUIRE_ADMIN`](#actctx_run_level_require_admin)
- [`ACTCTX_RUN_LEVEL_UNSPECIFIED`](#actctx_run_level_unspecified)
- [`ACTIVATION_CONTEXT_PATH_TYPE_ASSEMBLYREF`](#activation_context_path_type_assemblyref)
- [`ACTIVATION_CONTEXT_PATH_TYPE_NONE`](#activation_context_path_type_none)
- [`ACTIVATION_CONTEXT_PATH_TYPE_URL`](#activation_context_path_type_url)
- [`ACTIVATION_CONTEXT_PATH_TYPE_WIN32_FILE`](#activation_context_path_type_win32_file)
- [`ACTIVATION_CONTEXT_SECTION_APPLICATION_SETTINGS`](#activation_context_section_application_settings)
- [`ACTIVATION_CONTEXT_SECTION_ASSEMBLY_INFORMATION`](#activation_context_section_assembly_information)
- [`ACTIVATION_CONTEXT_SECTION_CLR_SURROGATES`](#activation_context_section_clr_surrogates)
- [`ACTIVATION_CONTEXT_SECTION_COMPATIBILITY_INFO`](#activation_context_section_compatibility_info)
- [`ACTIVATION_CONTEXT_SECTION_COM_INTERFACE_REDIRECTION`](#activation_context_section_com_interface_redirection)
- [`ACTIVATION_CONTEXT_SECTION_COM_PROGID_REDIRECTION`](#activation_context_section_com_progid_redirection)
- [`ACTIVATION_CONTEXT_SECTION_COM_SERVER_REDIRECTION`](#activation_context_section_com_server_redirection)
- [`ACTIVATION_CONTEXT_SECTION_COM_TYPE_LIBRARY_REDIRECTION`](#activation_context_section_com_type_library_redirection)
- [`ACTIVATION_CONTEXT_SECTION_DLL_REDIRECTION`](#activation_context_section_dll_redirection)
- [`ACTIVATION_CONTEXT_SECTION_GLOBAL_OBJECT_RENAME_TABLE`](#activation_context_section_global_object_rename_table)
- [`ACTIVATION_CONTEXT_SECTION_WINDOW_CLASS_REDIRECTION`](#activation_context_section_window_class_redirection)
- [`ALL_POWERSCHEMES_GUID`](#all_powerschemes_guid)
- [`ALL_PROCESSOR_GROUPS`](#all_processor_groups)
- [`ANONYMOUS_LOGON_LUID`](#anonymous_logon_luid)
- [`ANSI_NULL`](#ansi_null)
- [`ANYSIZE_ARRAY`](#anysize_array)
- [`APPLICATION_ERROR_MASK`](#application_error_mask)
- [`ATTRIBUTE_SECURITY_INFORMATION`](#attribute_security_information)
- [`AUDIT_ALLOW_NO_PRIVILEGE`](#audit_allow_no_privilege)
- [`AccessReasonAllowedAce`](#accessreasonallowedace)
- [`AccessReasonAllowedParentAce`](#accessreasonallowedparentace)
- [`AccessReasonDeniedAce`](#accessreasondeniedace)
- [`AccessReasonDeniedParentAce`](#accessreasondeniedparentace)
- [`AccessReasonEmptyDacl`](#accessreasonemptydacl)
- [`AccessReasonFilterAce`](#accessreasonfilterace)
- [`AccessReasonFromPrivilege`](#accessreasonfromprivilege)
- [`AccessReasonIntegrityLevel`](#accessreasonintegritylevel)
- [`AccessReasonMissingPrivilege`](#accessreasonmissingprivilege)
- [`AccessReasonNoGrant`](#accessreasonnogrant)
- [`AccessReasonNoSD`](#accessreasonnosd)
- [`AccessReasonNone`](#accessreasonnone)
- [`AccessReasonNotGrantedByCape`](#accessreasonnotgrantedbycape)
- [`AccessReasonNotGrantedByParentCape`](#accessreasonnotgrantedbyparentcape)
- [`AccessReasonNotGrantedToAppContainer`](#accessreasonnotgrantedtoappcontainer)
- [`AccessReasonNullDacl`](#accessreasonnulldacl)
- [`AccessReasonOwnership`](#accessreasonownership)
- [`AccessReasonTrustLabel`](#accessreasontrustlabel)
- [`AclRevisionInformation`](#aclrevisioninformation)
- [`AclSizeInformation`](#aclsizeinformation)
- [`ActivationContextBasicInformation`](#activationcontextbasicinformation)
- [`ActivationContextDetailedInformation`](#activationcontextdetailedinformation)
- [`ActivationContextManifestResourceName`](#activationcontextmanifestresourcename)
- [`AdapterType`](#adaptertype)
- [`AdministratorPowerPolicy`](#administratorpowerpolicy)
- [`AssemblyDetailedInformationInActivationContext`](#assemblydetailedinformationinactivationcontext)
- [`AssemblyDetailedInformationInActivationContxt`](#assemblydetailedinformationinactivationcontxt)
- [`AuditEventDirectoryServiceAccess`](#auditeventdirectoryserviceaccess)
- [`AuditEventObjectAccess`](#auditeventobjectaccess)
- [`AutoLoad`](#autoload)
- [`BACKUP_SECURITY_INFORMATION`](#backup_security_information)
- [`BATTERY_DISCHARGE_FLAGS_ENABLE`](#battery_discharge_flags_enable)
- [`BATTERY_DISCHARGE_FLAGS_EVENTCODE_MASK`](#battery_discharge_flags_eventcode_mask)
- [`BatteryDeviceState`](#batterydevicestate)
- [`BootLoad`](#bootload)
- [`CACHE_FULLY_ASSOCIATIVE`](#cache_fully_associative)
- [`CFG_CALL_TARGET_CONVERT_EXPORT_SUPPRESSED_TO_VALID`](#cfg_call_target_convert_export_suppressed_to_valid)
- [`CFG_CALL_TARGET_PROCESSED`](#cfg_call_target_processed)
- [`CFG_CALL_TARGET_VALID`](#cfg_call_target_valid)
- [`CLAIM_SECURITY_ATTRIBUTES_INFORMATION_VERSION`](#claim_security_attributes_information_version)
- [`CLAIM_SECURITY_ATTRIBUTES_INFORMATION_VERSION_V1`](#claim_security_attributes_information_version_v1)
- [`CLAIM_SECURITY_ATTRIBUTE_CUSTOM_FLAGS`](#claim_security_attribute_custom_flags)
- [`CLAIM_SECURITY_ATTRIBUTE_DISABLED`](#claim_security_attribute_disabled)
- [`CLAIM_SECURITY_ATTRIBUTE_DISABLED_BY_DEFAULT`](#claim_security_attribute_disabled_by_default)
- [`CLAIM_SECURITY_ATTRIBUTE_MANDATORY`](#claim_security_attribute_mandatory)
- [`CLAIM_SECURITY_ATTRIBUTE_NON_INHERITABLE`](#claim_security_attribute_non_inheritable)
- [`CLAIM_SECURITY_ATTRIBUTE_TYPE_BOOLEAN`](#claim_security_attribute_type_boolean)
- [`CLAIM_SECURITY_ATTRIBUTE_TYPE_FQBN`](#claim_security_attribute_type_fqbn)
- [`CLAIM_SECURITY_ATTRIBUTE_TYPE_INT64`](#claim_security_attribute_type_int64)
- [`CLAIM_SECURITY_ATTRIBUTE_TYPE_INVALID`](#claim_security_attribute_type_invalid)
- [`CLAIM_SECURITY_ATTRIBUTE_TYPE_OCTET_STRING`](#claim_security_attribute_type_octet_string)
- [`CLAIM_SECURITY_ATTRIBUTE_TYPE_SID`](#claim_security_attribute_type_sid)
- [`CLAIM_SECURITY_ATTRIBUTE_TYPE_STRING`](#claim_security_attribute_type_string)
- [`CLAIM_SECURITY_ATTRIBUTE_TYPE_UINT64`](#claim_security_attribute_type_uint64)
- [`CLAIM_SECURITY_ATTRIBUTE_USE_FOR_DENY_ONLY`](#claim_security_attribute_use_for_deny_only)
- [`CLAIM_SECURITY_ATTRIBUTE_VALID_FLAGS`](#claim_security_attribute_valid_flags)
- [`CLAIM_SECURITY_ATTRIBUTE_VALUE_CASE_SENSITIVE`](#claim_security_attribute_value_case_sensitive)
- [`CM_SERVICE_MEASURED_BOOT_LOAD`](#cm_service_measured_boot_load)
- [`CM_SERVICE_NETWORK_BOOT_LOAD`](#cm_service_network_boot_load)
- [`CM_SERVICE_SD_DISK_BOOT_LOAD`](#cm_service_sd_disk_boot_load)
- [`CM_SERVICE_USB3_DISK_BOOT_LOAD`](#cm_service_usb3_disk_boot_load)
- [`CM_SERVICE_USB_DISK_BOOT_LOAD`](#cm_service_usb_disk_boot_load)
- [`CM_SERVICE_VALID_PROMOTION_MASK`](#cm_service_valid_promotion_mask)
- [`CM_SERVICE_VERIFIER_BOOT_LOAD`](#cm_service_verifier_boot_load)
- [`CM_SERVICE_VIRTUAL_DISK_BOOT_LOAD`](#cm_service_virtual_disk_boot_load)
- [`CM_SERVICE_WINPE_BOOT_LOAD`](#cm_service_winpe_boot_load)
- [`COMIMAGE_FLAGS_32BITPREFERRED`](#comimage_flags_32bitpreferred)
- [`COMIMAGE_FLAGS_32BITREQUIRED`](#comimage_flags_32bitrequired)
- [`COMIMAGE_FLAGS_ILONLY`](#comimage_flags_ilonly)
- [`COMIMAGE_FLAGS_IL_LIBRARY`](#comimage_flags_il_library)
- [`COMIMAGE_FLAGS_NATIVE_ENTRYPOINT`](#comimage_flags_native_entrypoint)
- [`COMIMAGE_FLAGS_STRONGNAMESIGNED`](#comimage_flags_strongnamesigned)
- [`COMIMAGE_FLAGS_TRACKDEBUGDATA`](#comimage_flags_trackdebugdata)
- [`COMPRESSION_ENGINE_HIBER`](#compression_engine_hiber)
- [`COMPRESSION_ENGINE_MAXIMUM`](#compression_engine_maximum)
- [`COMPRESSION_ENGINE_STANDARD`](#compression_engine_standard)
- [`COMPRESSION_FORMAT_DEFAULT`](#compression_format_default)
- [`COMPRESSION_FORMAT_LZNT1`](#compression_format_lznt1)
- [`COMPRESSION_FORMAT_NONE`](#compression_format_none)
- [`COMPRESSION_FORMAT_XPRESS`](#compression_format_xpress)
- [`COMPRESSION_FORMAT_XPRESS_HUFF`](#compression_format_xpress_huff)
- [`CONTAINER_INHERIT_ACE`](#container_inherit_ace)
- [`CONTEXT_ALL`](#context_all)
- [`CONTEXT_AMD64`](#context_amd64)
- [`CONTEXT_CONTROL`](#context_control)
- [`CONTEXT_DEBUG_REGISTERS`](#context_debug_registers)
- [`CONTEXT_EXCEPTION_ACTIVE`](#context_exception_active)
- [`CONTEXT_EXCEPTION_REPORTING`](#context_exception_reporting)
- [`CONTEXT_EXCEPTION_REQUEST`](#context_exception_request)
- [`CONTEXT_FLOATING_POINT`](#context_floating_point)
- [`CONTEXT_FULL`](#context_full)
- [`CONTEXT_INTEGER`](#context_integer)
- [`CONTEXT_SEGMENTS`](#context_segments)
- [`CONTEXT_SERVICE_ACTIVE`](#context_service_active)
- [`CONTEXT_XSTATE`](#context_xstate)
- [`CORE_PARKING_POLICY_CHANGE_IDEAL`](#core_parking_policy_change_ideal)
- [`CORE_PARKING_POLICY_CHANGE_MAX`](#core_parking_policy_change_max)
- [`CORE_PARKING_POLICY_CHANGE_MULTISTEP`](#core_parking_policy_change_multistep)
- [`CORE_PARKING_POLICY_CHANGE_ROCKET`](#core_parking_policy_change_rocket)
- [`CORE_PARKING_POLICY_CHANGE_SINGLE`](#core_parking_policy_change_single)
- [`COR_DELETED_NAME_LENGTH`](#cor_deleted_name_length)
- [`COR_ILMETHOD_SECT_SMALL_MAX_DATASIZE`](#cor_ilmethod_sect_small_max_datasize)
- [`COR_VERSION_MAJOR`](#cor_version_major)
- [`COR_VERSION_MAJOR_V2`](#cor_version_major_v2)
- [`COR_VERSION_MINOR`](#cor_version_minor)
- [`COR_VTABLEGAP_NAME_LENGTH`](#cor_vtablegap_name_length)
- [`COR_VTABLE_32BIT`](#cor_vtable_32bit)
- [`COR_VTABLE_64BIT`](#cor_vtable_64bit)
- [`COR_VTABLE_CALL_MOST_DERIVED`](#cor_vtable_call_most_derived)
- [`COR_VTABLE_FROM_UNMANAGED`](#cor_vtable_from_unmanaged)
- [`COR_VTABLE_FROM_UNMANAGED_RETAIN_APPDOMAIN`](#cor_vtable_from_unmanaged_retain_appdomain)
- [`CREATE_BOUNDARY_DESCRIPTOR_ADD_APPCONTAINER_SID`](#create_boundary_descriptor_add_appcontainer_sid)
- [`CTMF_INCLUDE_APPCONTAINER`](#ctmf_include_appcontainer)
- [`CTMF_INCLUDE_LPAC`](#ctmf_include_lpac)
- [`CTMF_VALID_FLAGS`](#ctmf_valid_flags)
- [`CacheData`](#cachedata)
- [`CacheInstruction`](#cacheinstruction)
- [`CacheTrace`](#cachetrace)
- [`CacheUnified`](#cacheunified)
- [`CompatibilityInformationInActivationContext`](#compatibilityinformationinactivationcontext)
- [`CpuSetInformation`](#cpusetinformation)
- [`CriticalError`](#criticalerror)
- [`CsDeviceNotification`](#csdevicenotification)
- [`DACL_SECURITY_INFORMATION`](#dacl_security_information)
- [`DBG_COMMAND_EXCEPTION`](#dbg_command_exception)
- [`DBG_CONTINUE`](#dbg_continue)
- [`DBG_CONTROL_BREAK`](#dbg_control_break)
- [`DBG_CONTROL_C`](#dbg_control_c)
- [`DBG_EXCEPTION_HANDLED`](#dbg_exception_handled)
- [`DBG_EXCEPTION_NOT_HANDLED`](#dbg_exception_not_handled)
- [`DBG_PRINTEXCEPTION_C`](#dbg_printexception_c)
- [`DBG_PRINTEXCEPTION_WIDE_C`](#dbg_printexception_wide_c)
- [`DBG_REPLY_LATER`](#dbg_reply_later)
- [`DBG_RIPEXCEPTION`](#dbg_ripexception)
- [`DBG_TERMINATE_PROCESS`](#dbg_terminate_process)
- [`DBG_TERMINATE_THREAD`](#dbg_terminate_thread)
- [`DEFAULT_COMPARTMENT_ID`](#default_compartment_id)
- [`DEFAULT_IMPERSONATION_LEVEL`](#default_impersonation_level)
- [`DELETE`](#delete)
- [`DEVICEFAMILYDEVICEFORM_ALLINONE`](#devicefamilydeviceform_allinone)
- [`DEVICEFAMILYDEVICEFORM_BANKING`](#devicefamilydeviceform_banking)
- [`DEVICEFAMILYDEVICEFORM_BUILDING_AUTOMATION`](#devicefamilydeviceform_building_automation)
- [`DEVICEFAMILYDEVICEFORM_CONVERTIBLE`](#devicefamilydeviceform_convertible)
- [`DEVICEFAMILYDEVICEFORM_DESKTOP`](#devicefamilydeviceform_desktop)
- [`DEVICEFAMILYDEVICEFORM_DETACHABLE`](#devicefamilydeviceform_detachable)
- [`DEVICEFAMILYDEVICEFORM_DIGITAL_SIGNAGE`](#devicefamilydeviceform_digital_signage)
- [`DEVICEFAMILYDEVICEFORM_GAMING`](#devicefamilydeviceform_gaming)
- [`DEVICEFAMILYDEVICEFORM_HMD`](#devicefamilydeviceform_hmd)
- [`DEVICEFAMILYDEVICEFORM_HOME_AUTOMATION`](#devicefamilydeviceform_home_automation)
- [`DEVICEFAMILYDEVICEFORM_INDUSTRIAL_AUTOMATION`](#devicefamilydeviceform_industrial_automation)
- [`DEVICEFAMILYDEVICEFORM_INDUSTRY_HANDHELD`](#devicefamilydeviceform_industry_handheld)
- [`DEVICEFAMILYDEVICEFORM_INDUSTRY_OTHER`](#devicefamilydeviceform_industry_other)
- [`DEVICEFAMILYDEVICEFORM_INDUSTRY_TABLET`](#devicefamilydeviceform_industry_tablet)
- [`DEVICEFAMILYDEVICEFORM_KEY`](#devicefamilydeviceform_key)
- [`DEVICEFAMILYDEVICEFORM_KIOSK`](#devicefamilydeviceform_kiosk)
- [`DEVICEFAMILYDEVICEFORM_LARGESCREEN`](#devicefamilydeviceform_largescreen)
- [`DEVICEFAMILYDEVICEFORM_MAKER_BOARD`](#devicefamilydeviceform_maker_board)
- [`DEVICEFAMILYDEVICEFORM_MAX`](#devicefamilydeviceform_max)
- [`DEVICEFAMILYDEVICEFORM_MEDICAL`](#devicefamilydeviceform_medical)
- [`DEVICEFAMILYDEVICEFORM_NETWORKING`](#devicefamilydeviceform_networking)
- [`DEVICEFAMILYDEVICEFORM_NOTEBOOK`](#devicefamilydeviceform_notebook)
- [`DEVICEFAMILYDEVICEFORM_PHONE`](#devicefamilydeviceform_phone)
- [`DEVICEFAMILYDEVICEFORM_POINT_OF_SERVICE`](#devicefamilydeviceform_point_of_service)
- [`DEVICEFAMILYDEVICEFORM_PRINTING`](#devicefamilydeviceform_printing)
- [`DEVICEFAMILYDEVICEFORM_PUCK`](#devicefamilydeviceform_puck)
- [`DEVICEFAMILYDEVICEFORM_STICKPC`](#devicefamilydeviceform_stickpc)
- [`DEVICEFAMILYDEVICEFORM_TABLET`](#devicefamilydeviceform_tablet)
- [`DEVICEFAMILYDEVICEFORM_THIN_CLIENT`](#devicefamilydeviceform_thin_client)
- [`DEVICEFAMILYDEVICEFORM_TOY`](#devicefamilydeviceform_toy)
- [`DEVICEFAMILYDEVICEFORM_UNKNOWN`](#devicefamilydeviceform_unknown)
- [`DEVICEFAMILYDEVICEFORM_VALUE`](#devicefamilydeviceform_value)
- [`DEVICEFAMILYDEVICEFORM_VENDING`](#devicefamilydeviceform_vending)
- [`DEVICEFAMILYINFOENUM_DESKTOP`](#devicefamilyinfoenum_desktop)
- [`DEVICEFAMILYINFOENUM_HOLOGRAPHIC`](#devicefamilyinfoenum_holographic)
- [`DEVICEFAMILYINFOENUM_IOT`](#devicefamilyinfoenum_iot)
- [`DEVICEFAMILYINFOENUM_IOT_HEADLESS`](#devicefamilyinfoenum_iot_headless)
- [`DEVICEFAMILYINFOENUM_MAX`](#devicefamilyinfoenum_max)
- [`DEVICEFAMILYINFOENUM_MOBILE`](#devicefamilyinfoenum_mobile)
- [`DEVICEFAMILYINFOENUM_SERVER`](#devicefamilyinfoenum_server)
- [`DEVICEFAMILYINFOENUM_SERVER_NANO`](#devicefamilyinfoenum_server_nano)
- [`DEVICEFAMILYINFOENUM_TEAM`](#devicefamilyinfoenum_team)
- [`DEVICEFAMILYINFOENUM_UAP`](#devicefamilyinfoenum_uap)
- [`DEVICEFAMILYINFOENUM_WINDOWS_8X`](#devicefamilyinfoenum_windows_8x)
- [`DEVICEFAMILYINFOENUM_WINDOWS_PHONE_8X`](#devicefamilyinfoenum_windows_phone_8x)
- [`DEVICEFAMILYINFOENUM_XBOX`](#devicefamilyinfoenum_xbox)
- [`DEVICEFAMILYINFOENUM_XBOXERA`](#devicefamilyinfoenum_xboxera)
- [`DEVICEFAMILYINFOENUM_XBOXSRA`](#devicefamilyinfoenum_xboxsra)
- [`DIAGNOSTIC_REASON_DETAILED_STRING`](#diagnostic_reason_detailed_string)
- [`DIAGNOSTIC_REASON_INVALID_FLAGS`](#diagnostic_reason_invalid_flags)
- [`DIAGNOSTIC_REASON_NOT_SPECIFIED`](#diagnostic_reason_not_specified)
- [`DIAGNOSTIC_REASON_SIMPLE_STRING`](#diagnostic_reason_simple_string)
- [`DIAGNOSTIC_REASON_VERSION`](#diagnostic_reason_version)
- [`DISABLE_MAX_PRIVILEGE`](#disable_max_privilege)
- [`DISCHARGE_POLICY_CRITICAL`](#discharge_policy_critical)
- [`DISCHARGE_POLICY_LOW`](#discharge_policy_low)
- [`DLL_PROCESS_ATTACH`](#dll_process_attach)
- [`DLL_PROCESS_DETACH`](#dll_process_detach)
- [`DLL_THREAD_ATTACH`](#dll_thread_attach)
- [`DLL_THREAD_DETACH`](#dll_thread_detach)
- [`DOMAIN_ALIAS_RID_ACCESS_CONTROL_ASSISTANCE_OPS`](#domain_alias_rid_access_control_assistance_ops)
- [`DOMAIN_ALIAS_RID_ACCOUNT_OPS`](#domain_alias_rid_account_ops)
- [`DOMAIN_ALIAS_RID_ADMINS`](#domain_alias_rid_admins)
- [`DOMAIN_ALIAS_RID_AUTHORIZATIONACCESS`](#domain_alias_rid_authorizationaccess)
- [`DOMAIN_ALIAS_RID_BACKUP_OPS`](#domain_alias_rid_backup_ops)
- [`DOMAIN_ALIAS_RID_CACHEABLE_PRINCIPALS_GROUP`](#domain_alias_rid_cacheable_principals_group)
- [`DOMAIN_ALIAS_RID_CERTSVC_DCOM_ACCESS_GROUP`](#domain_alias_rid_certsvc_dcom_access_group)
- [`DOMAIN_ALIAS_RID_CRYPTO_OPERATORS`](#domain_alias_rid_crypto_operators)
- [`DOMAIN_ALIAS_RID_DCOM_USERS`](#domain_alias_rid_dcom_users)
- [`DOMAIN_ALIAS_RID_DEFAULT_ACCOUNT`](#domain_alias_rid_default_account)
- [`DOMAIN_ALIAS_RID_EVENT_LOG_READERS_GROUP`](#domain_alias_rid_event_log_readers_group)
- [`DOMAIN_ALIAS_RID_GUESTS`](#domain_alias_rid_guests)
- [`DOMAIN_ALIAS_RID_HYPER_V_ADMINS`](#domain_alias_rid_hyper_v_admins)
- [`DOMAIN_ALIAS_RID_INCOMING_FOREST_TRUST_BUILDERS`](#domain_alias_rid_incoming_forest_trust_builders)
- [`DOMAIN_ALIAS_RID_IUSERS`](#domain_alias_rid_iusers)
- [`DOMAIN_ALIAS_RID_LOGGING_USERS`](#domain_alias_rid_logging_users)
- [`DOMAIN_ALIAS_RID_MONITORING_USERS`](#domain_alias_rid_monitoring_users)
- [`DOMAIN_ALIAS_RID_NETWORK_CONFIGURATION_OPS`](#domain_alias_rid_network_configuration_ops)
- [`DOMAIN_ALIAS_RID_NON_CACHEABLE_PRINCIPALS_GROUP`](#domain_alias_rid_non_cacheable_principals_group)
- [`DOMAIN_ALIAS_RID_POWER_USERS`](#domain_alias_rid_power_users)
- [`DOMAIN_ALIAS_RID_PREW2KCOMPACCESS`](#domain_alias_rid_prew2kcompaccess)
- [`DOMAIN_ALIAS_RID_PRINT_OPS`](#domain_alias_rid_print_ops)
- [`DOMAIN_ALIAS_RID_RAS_SERVERS`](#domain_alias_rid_ras_servers)
- [`DOMAIN_ALIAS_RID_RDS_ENDPOINT_SERVERS`](#domain_alias_rid_rds_endpoint_servers)
- [`DOMAIN_ALIAS_RID_RDS_MANAGEMENT_SERVERS`](#domain_alias_rid_rds_management_servers)
- [`DOMAIN_ALIAS_RID_RDS_REMOTE_ACCESS_SERVERS`](#domain_alias_rid_rds_remote_access_servers)
- [`DOMAIN_ALIAS_RID_REMOTE_DESKTOP_USERS`](#domain_alias_rid_remote_desktop_users)
- [`DOMAIN_ALIAS_RID_REMOTE_MANAGEMENT_USERS`](#domain_alias_rid_remote_management_users)
- [`DOMAIN_ALIAS_RID_REPLICATOR`](#domain_alias_rid_replicator)
- [`DOMAIN_ALIAS_RID_STORAGE_REPLICA_ADMINS`](#domain_alias_rid_storage_replica_admins)
- [`DOMAIN_ALIAS_RID_SYSTEM_OPS`](#domain_alias_rid_system_ops)
- [`DOMAIN_ALIAS_RID_TS_LICENSE_SERVERS`](#domain_alias_rid_ts_license_servers)
- [`DOMAIN_ALIAS_RID_USERS`](#domain_alias_rid_users)
- [`DOMAIN_GROUP_RID_ADMINS`](#domain_group_rid_admins)
- [`DOMAIN_GROUP_RID_AUTHORIZATION_DATA_CONTAINS_CLAIMS`](#domain_group_rid_authorization_data_contains_claims)
- [`DOMAIN_GROUP_RID_AUTHORIZATION_DATA_IS_COMPOUNDED`](#domain_group_rid_authorization_data_is_compounded)
- [`DOMAIN_GROUP_RID_CDC_RESERVED`](#domain_group_rid_cdc_reserved)
- [`DOMAIN_GROUP_RID_CERT_ADMINS`](#domain_group_rid_cert_admins)
- [`DOMAIN_GROUP_RID_CLONEABLE_CONTROLLERS`](#domain_group_rid_cloneable_controllers)
- [`DOMAIN_GROUP_RID_COMPUTERS`](#domain_group_rid_computers)
- [`DOMAIN_GROUP_RID_CONTROLLERS`](#domain_group_rid_controllers)
- [`DOMAIN_GROUP_RID_ENTERPRISE_ADMINS`](#domain_group_rid_enterprise_admins)
- [`DOMAIN_GROUP_RID_ENTERPRISE_KEY_ADMINS`](#domain_group_rid_enterprise_key_admins)
- [`DOMAIN_GROUP_RID_ENTERPRISE_READONLY_DOMAIN_CONTROLLERS`](#domain_group_rid_enterprise_readonly_domain_controllers)
- [`DOMAIN_GROUP_RID_GUESTS`](#domain_group_rid_guests)
- [`DOMAIN_GROUP_RID_KEY_ADMINS`](#domain_group_rid_key_admins)
- [`DOMAIN_GROUP_RID_POLICY_ADMINS`](#domain_group_rid_policy_admins)
- [`DOMAIN_GROUP_RID_PROTECTED_USERS`](#domain_group_rid_protected_users)
- [`DOMAIN_GROUP_RID_READONLY_CONTROLLERS`](#domain_group_rid_readonly_controllers)
- [`DOMAIN_GROUP_RID_SCHEMA_ADMINS`](#domain_group_rid_schema_admins)
- [`DOMAIN_GROUP_RID_USERS`](#domain_group_rid_users)
- [`DOMAIN_USER_RID_ADMIN`](#domain_user_rid_admin)
- [`DOMAIN_USER_RID_DEFAULT_ACCOUNT`](#domain_user_rid_default_account)
- [`DOMAIN_USER_RID_GUEST`](#domain_user_rid_guest)
- [`DOMAIN_USER_RID_KRBTGT`](#domain_user_rid_krbtgt)
- [`DOMAIN_USER_RID_MAX`](#domain_user_rid_max)
- [`DUPLICATE_CLOSE_SOURCE`](#duplicate_close_source)
- [`DUPLICATE_SAME_ACCESS`](#duplicate_same_access)
- [`DemandLoad`](#demandload)
- [`DisableLoad`](#disableload)
- [`DisplayBurst`](#displayburst)
- [`DriverType`](#drivertype)
- [`ENCLAVE_TYPE_SGX`](#enclave_type_sgx)
- [`ENCLAVE_TYPE_SGX2`](#enclave_type_sgx2)
- [`ENLISTMENT_ALL_ACCESS`](#enlistment_all_access)
- [`ENLISTMENT_GENERIC_EXECUTE`](#enlistment_generic_execute)
- [`ENLISTMENT_GENERIC_READ`](#enlistment_generic_read)
- [`ENLISTMENT_GENERIC_WRITE`](#enlistment_generic_write)
- [`ENLISTMENT_QUERY_INFORMATION`](#enlistment_query_information)
- [`ENLISTMENT_RECOVER`](#enlistment_recover)
- [`ENLISTMENT_SET_INFORMATION`](#enlistment_set_information)
- [`ENLISTMENT_SUBORDINATE_RIGHTS`](#enlistment_subordinate_rights)
- [`ENLISTMENT_SUPERIOR_RIGHTS`](#enlistment_superior_rights)
- [`ERROR_SEVERITY_ERROR`](#error_severity_error)
- [`ERROR_SEVERITY_INFORMATIONAL`](#error_severity_informational)
- [`ERROR_SEVERITY_SUCCESS`](#error_severity_success)
- [`ERROR_SEVERITY_WARNING`](#error_severity_warning)
- [`ES_AWAYMODE_REQUIRED`](#es_awaymode_required)
- [`ES_CONTINUOUS`](#es_continuous)
- [`ES_DISPLAY_REQUIRED`](#es_display_required)
- [`ES_SYSTEM_REQUIRED`](#es_system_required)
- [`ES_USER_PRESENT`](#es_user_present)
- [`EVENTLOG_AUDIT_FAILURE`](#eventlog_audit_failure)
- [`EVENTLOG_AUDIT_SUCCESS`](#eventlog_audit_success)
- [`EVENTLOG_BACKWARDS_READ`](#eventlog_backwards_read)
- [`EVENTLOG_END_ALL_PAIRED_EVENTS`](#eventlog_end_all_paired_events)
- [`EVENTLOG_END_PAIRED_EVENT`](#eventlog_end_paired_event)
- [`EVENTLOG_ERROR_TYPE`](#eventlog_error_type)
- [`EVENTLOG_FORWARDS_READ`](#eventlog_forwards_read)
- [`EVENTLOG_INFORMATION_TYPE`](#eventlog_information_type)
- [`EVENTLOG_PAIRED_EVENT_ACTIVE`](#eventlog_paired_event_active)
- [`EVENTLOG_PAIRED_EVENT_INACTIVE`](#eventlog_paired_event_inactive)
- [`EVENTLOG_SEEK_READ`](#eventlog_seek_read)
- [`EVENTLOG_SEQUENTIAL_READ`](#eventlog_sequential_read)
- [`EVENTLOG_START_PAIRED_EVENT`](#eventlog_start_paired_event)
- [`EVENTLOG_SUCCESS`](#eventlog_success)
- [`EVENTLOG_WARNING_TYPE`](#eventlog_warning_type)
- [`EVENT_ALL_ACCESS`](#event_all_access)
- [`EVENT_MODIFY_STATE`](#event_modify_state)
- [`EXCEPTION_COLLIDED_UNWIND`](#exception_collided_unwind)
- [`EXCEPTION_EXECUTE_FAULT`](#exception_execute_fault)
- [`EXCEPTION_EXIT_UNWIND`](#exception_exit_unwind)
- [`EXCEPTION_MAXIMUM_PARAMETERS`](#exception_maximum_parameters)
- [`EXCEPTION_NESTED_CALL`](#exception_nested_call)
- [`EXCEPTION_NONCONTINUABLE`](#exception_noncontinuable)
- [`EXCEPTION_READ_FAULT`](#exception_read_fault)
- [`EXCEPTION_STACK_INVALID`](#exception_stack_invalid)
- [`EXCEPTION_TARGET_UNWIND`](#exception_target_unwind)
- [`EXCEPTION_UNWIND`](#exception_unwind)
- [`EXCEPTION_UNWINDING`](#exception_unwinding)
- [`EXCEPTION_WRITE_FAULT`](#exception_write_fault)
- [`EnergyTrackerCreate`](#energytrackercreate)
- [`EnergyTrackerQuery`](#energytrackerquery)
- [`EnlistmentBasicInformation`](#enlistmentbasicinformation)
- [`EnlistmentCrmInformation`](#enlistmentcrminformation)
- [`EnlistmentRecoveryInformation`](#enlistmentrecoveryinformation)
- [`ExitLatencySamplingPercentage`](#exitlatencysamplingpercentage)
- [`FAILED_ACCESS_ACE_FLAG`](#failed_access_ace_flag)
- [`FAST_FAIL_APCS_DISABLED`](#fast_fail_apcs_disabled)
- [`FAST_FAIL_CERTIFICATION_FAILURE`](#fast_fail_certification_failure)
- [`FAST_FAIL_CORRUPT_LIST_ENTRY`](#fast_fail_corrupt_list_entry)
- [`FAST_FAIL_CRYPTO_LIBRARY`](#fast_fail_crypto_library)
- [`FAST_FAIL_DEPRECATED_SERVICE_INVOKED`](#fast_fail_deprecated_service_invoked)
- [`FAST_FAIL_DLOAD_PROTECTION_FAILURE`](#fast_fail_dload_protection_failure)
- [`FAST_FAIL_FATAL_APP_EXIT`](#fast_fail_fatal_app_exit)
- [`FAST_FAIL_GS_COOKIE_INIT`](#fast_fail_gs_cookie_init)
- [`FAST_FAIL_GUARD_EXPORT_SUPPRESSION_FAILURE`](#fast_fail_guard_export_suppression_failure)
- [`FAST_FAIL_GUARD_ICALL_CHECK_FAILURE`](#fast_fail_guard_icall_check_failure)
- [`FAST_FAIL_GUARD_ICALL_CHECK_SUPPRESSED`](#fast_fail_guard_icall_check_suppressed)
- [`FAST_FAIL_GUARD_JUMPTABLE`](#fast_fail_guard_jumptable)
- [`FAST_FAIL_GUARD_SS_FAILURE`](#fast_fail_guard_ss_failure)
- [`FAST_FAIL_GUARD_WRITE_CHECK_FAILURE`](#fast_fail_guard_write_check_failure)
- [`FAST_FAIL_INCORRECT_STACK`](#fast_fail_incorrect_stack)
- [`FAST_FAIL_INVALID_ARG`](#fast_fail_invalid_arg)
- [`FAST_FAIL_INVALID_BALANCED_TREE`](#fast_fail_invalid_balanced_tree)
- [`FAST_FAIL_INVALID_BUFFER_ACCESS`](#fast_fail_invalid_buffer_access)
- [`FAST_FAIL_INVALID_CALL_IN_DLL_CALLOUT`](#fast_fail_invalid_call_in_dll_callout)
- [`FAST_FAIL_INVALID_CONTROL_STACK`](#fast_fail_invalid_control_stack)
- [`FAST_FAIL_INVALID_DISPATCH_CONTEXT`](#fast_fail_invalid_dispatch_context)
- [`FAST_FAIL_INVALID_EXCEPTION_CHAIN`](#fast_fail_invalid_exception_chain)
- [`FAST_FAIL_INVALID_FAST_FAIL_CODE`](#fast_fail_invalid_fast_fail_code)
- [`FAST_FAIL_INVALID_FIBER_SWITCH`](#fast_fail_invalid_fiber_switch)
- [`FAST_FAIL_INVALID_FILE_OPERATION`](#fast_fail_invalid_file_operation)
- [`FAST_FAIL_INVALID_IDLE_STATE`](#fast_fail_invalid_idle_state)
- [`FAST_FAIL_INVALID_IMAGE_BASE`](#fast_fail_invalid_image_base)
- [`FAST_FAIL_INVALID_JUMP_BUFFER`](#fast_fail_invalid_jump_buffer)
- [`FAST_FAIL_INVALID_LOCK_STATE`](#fast_fail_invalid_lock_state)
- [`FAST_FAIL_INVALID_LONGJUMP_TARGET`](#fast_fail_invalid_longjump_target)
- [`FAST_FAIL_INVALID_NEXT_THREAD`](#fast_fail_invalid_next_thread)
- [`FAST_FAIL_INVALID_REFERENCE_COUNT`](#fast_fail_invalid_reference_count)
- [`FAST_FAIL_INVALID_SET_OF_CONTEXT`](#fast_fail_invalid_set_of_context)
- [`FAST_FAIL_INVALID_SYSCALL_NUMBER`](#fast_fail_invalid_syscall_number)
- [`FAST_FAIL_INVALID_THREAD`](#fast_fail_invalid_thread)
- [`FAST_FAIL_LEGACY_GS_VIOLATION`](#fast_fail_legacy_gs_violation)
- [`FAST_FAIL_LOADER_CONTINUITY_FAILURE`](#fast_fail_loader_continuity_failure)
- [`FAST_FAIL_LPAC_ACCESS_DENIED`](#fast_fail_lpac_access_denied)
- [`FAST_FAIL_MRDATA_MODIFIED`](#fast_fail_mrdata_modified)
- [`FAST_FAIL_MRDATA_PROTECTION_FAILURE`](#fast_fail_mrdata_protection_failure)
- [`FAST_FAIL_RANGE_CHECK_FAILURE`](#fast_fail_range_check_failure)
- [`FAST_FAIL_SET_CONTEXT_DENIED`](#fast_fail_set_context_denied)
- [`FAST_FAIL_STACK_COOKIE_CHECK_FAILURE`](#fast_fail_stack_cookie_check_failure)
- [`FAST_FAIL_UNEXPECTED_HEAP_EXCEPTION`](#fast_fail_unexpected_heap_exception)
- [`FAST_FAIL_UNSAFE_EXTENSION_CALL`](#fast_fail_unsafe_extension_call)
- [`FAST_FAIL_UNSAFE_REGISTRY_ACCESS`](#fast_fail_unsafe_registry_access)
- [`FAST_FAIL_VTGUARD_CHECK_FAILURE`](#fast_fail_vtguard_check_failure)
- [`FILE_ACTION_ADDED`](#file_action_added)
- [`FILE_ACTION_MODIFIED`](#file_action_modified)
- [`FILE_ACTION_REMOVED`](#file_action_removed)
- [`FILE_ACTION_RENAMED_NEW_NAME`](#file_action_renamed_new_name)
- [`FILE_ACTION_RENAMED_OLD_NAME`](#file_action_renamed_old_name)
- [`FILE_ADD_FILE`](#file_add_file)
- [`FILE_ADD_SUBDIRECTORY`](#file_add_subdirectory)
- [`FILE_ALL_ACCESS`](#file_all_access)
- [`FILE_APPEND_DATA`](#file_append_data)
- [`FILE_ATTRIBUTE_ARCHIVE`](#file_attribute_archive)
- [`FILE_ATTRIBUTE_COMPRESSED`](#file_attribute_compressed)
- [`FILE_ATTRIBUTE_DEVICE`](#file_attribute_device)
- [`FILE_ATTRIBUTE_DIRECTORY`](#file_attribute_directory)
- [`FILE_ATTRIBUTE_EA`](#file_attribute_ea)
- [`FILE_ATTRIBUTE_ENCRYPTED`](#file_attribute_encrypted)
- [`FILE_ATTRIBUTE_HIDDEN`](#file_attribute_hidden)
- [`FILE_ATTRIBUTE_INTEGRITY_STREAM`](#file_attribute_integrity_stream)
- [`FILE_ATTRIBUTE_NORMAL`](#file_attribute_normal)
- [`FILE_ATTRIBUTE_NOT_CONTENT_INDEXED`](#file_attribute_not_content_indexed)
- [`FILE_ATTRIBUTE_NO_SCRUB_DATA`](#file_attribute_no_scrub_data)
- [`FILE_ATTRIBUTE_OFFLINE`](#file_attribute_offline)
- [`FILE_ATTRIBUTE_PINNED`](#file_attribute_pinned)
- [`FILE_ATTRIBUTE_READONLY`](#file_attribute_readonly)
- [`FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS`](#file_attribute_recall_on_data_access)
- [`FILE_ATTRIBUTE_RECALL_ON_OPEN`](#file_attribute_recall_on_open)
- [`FILE_ATTRIBUTE_REPARSE_POINT`](#file_attribute_reparse_point)
- [`FILE_ATTRIBUTE_SPARSE_FILE`](#file_attribute_sparse_file)
- [`FILE_ATTRIBUTE_SYSTEM`](#file_attribute_system)
- [`FILE_ATTRIBUTE_TEMPORARY`](#file_attribute_temporary)
- [`FILE_ATTRIBUTE_UNPINNED`](#file_attribute_unpinned)
- [`FILE_ATTRIBUTE_VIRTUAL`](#file_attribute_virtual)
- [`FILE_CASE_PRESERVED_NAMES`](#file_case_preserved_names)
- [`FILE_CASE_SENSITIVE_SEARCH`](#file_case_sensitive_search)
- [`FILE_CREATE_PIPE_INSTANCE`](#file_create_pipe_instance)
- [`FILE_DAX_VOLUME`](#file_dax_volume)
- [`FILE_DELETE_CHILD`](#file_delete_child)
- [`FILE_EXECUTE`](#file_execute)
- [`FILE_FILE_COMPRESSION`](#file_file_compression)
- [`FILE_GENERIC_EXECUTE`](#file_generic_execute)
- [`FILE_GENERIC_READ`](#file_generic_read)
- [`FILE_GENERIC_WRITE`](#file_generic_write)
- [`FILE_INVALID_FILE_ID`](#file_invalid_file_id)
- [`FILE_LIST_DIRECTORY`](#file_list_directory)
- [`FILE_NAMED_STREAMS`](#file_named_streams)
- [`FILE_NOTIFY_CHANGE_ATTRIBUTES`](#file_notify_change_attributes)
- [`FILE_NOTIFY_CHANGE_CREATION`](#file_notify_change_creation)
- [`FILE_NOTIFY_CHANGE_DIR_NAME`](#file_notify_change_dir_name)
- [`FILE_NOTIFY_CHANGE_FILE_NAME`](#file_notify_change_file_name)
- [`FILE_NOTIFY_CHANGE_LAST_ACCESS`](#file_notify_change_last_access)
- [`FILE_NOTIFY_CHANGE_LAST_WRITE`](#file_notify_change_last_write)
- [`FILE_NOTIFY_CHANGE_SECURITY`](#file_notify_change_security)
- [`FILE_NOTIFY_CHANGE_SIZE`](#file_notify_change_size)
- [`FILE_PERSISTENT_ACLS`](#file_persistent_acls)
- [`FILE_READ_ATTRIBUTES`](#file_read_attributes)
- [`FILE_READ_DATA`](#file_read_data)
- [`FILE_READ_EA`](#file_read_ea)
- [`FILE_READ_ONLY_VOLUME`](#file_read_only_volume)
- [`FILE_RETURNS_CLEANUP_RESULT_INFO`](#file_returns_cleanup_result_info)
- [`FILE_SEQUENTIAL_WRITE_ONCE`](#file_sequential_write_once)
- [`FILE_SHARE_DELETE`](#file_share_delete)
- [`FILE_SHARE_READ`](#file_share_read)
- [`FILE_SHARE_WRITE`](#file_share_write)
- [`FILE_SUPPORTS_BLOCK_REFCOUNTING`](#file_supports_block_refcounting)
- [`FILE_SUPPORTS_ENCRYPTION`](#file_supports_encryption)
- [`FILE_SUPPORTS_EXTENDED_ATTRIBUTES`](#file_supports_extended_attributes)
- [`FILE_SUPPORTS_GHOSTING`](#file_supports_ghosting)
- [`FILE_SUPPORTS_HARD_LINKS`](#file_supports_hard_links)
- [`FILE_SUPPORTS_INTEGRITY_STREAMS`](#file_supports_integrity_streams)
- [`FILE_SUPPORTS_OBJECT_IDS`](#file_supports_object_ids)
- [`FILE_SUPPORTS_OPEN_BY_FILE_ID`](#file_supports_open_by_file_id)
- [`FILE_SUPPORTS_REMOTE_STORAGE`](#file_supports_remote_storage)
- [`FILE_SUPPORTS_REPARSE_POINTS`](#file_supports_reparse_points)
- [`FILE_SUPPORTS_SPARSE_FILES`](#file_supports_sparse_files)
- [`FILE_SUPPORTS_SPARSE_VDL`](#file_supports_sparse_vdl)
- [`FILE_SUPPORTS_TRANSACTIONS`](#file_supports_transactions)
- [`FILE_SUPPORTS_USN_JOURNAL`](#file_supports_usn_journal)
- [`FILE_TRAVERSE`](#file_traverse)
- [`FILE_UNICODE_ON_DISK`](#file_unicode_on_disk)
- [`FILE_VOLUME_IS_COMPRESSED`](#file_volume_is_compressed)
- [`FILE_VOLUME_QUOTAS`](#file_volume_quotas)
- [`FILE_WRITE_ATTRIBUTES`](#file_write_attributes)
- [`FILE_WRITE_DATA`](#file_write_data)
- [`FILE_WRITE_EA`](#file_write_ea)
- [`FLS_MAXIMUM_AVAILABLE`](#fls_maximum_available)
- [`FLUSH_FLAGS_FILE_DATA_ONLY`](#flush_flags_file_data_only)
- [`FLUSH_FLAGS_FILE_DATA_SYNC_ONLY`](#flush_flags_file_data_sync_only)
- [`FLUSH_FLAGS_NO_SYNC`](#flush_flags_no_sync)
- [`FLUSH_NV_MEMORY_DEFAULT_TOKEN`](#flush_nv_memory_default_token)
- [`FLUSH_NV_MEMORY_IN_FLAG_NO_DRAIN`](#flush_nv_memory_in_flag_no_drain)
- [`FOREST_USER_RID_MAX`](#forest_user_rid_max)
- [`FRAME_FPO`](#frame_fpo)
- [`FRAME_NONFPO`](#frame_nonfpo)
- [`FRAME_TRAP`](#frame_trap)
- [`FRAME_TSS`](#frame_tss)
- [`FileInformationInAssemblyOfAssemblyInActivationContext`](#fileinformationinassemblyofassemblyinactivationcontext)
- [`FileInformationInAssemblyOfAssemblyInActivationContxt`](#fileinformationinassemblyofassemblyinactivationcontxt)
- [`FileSystemType`](#filesystemtype)
- [`FirmwareTableInformationRegistered`](#firmwaretableinformationregistered)
- [`FirmwareTypeBios`](#firmwaretypebios)
- [`FirmwareTypeMax`](#firmwaretypemax)
- [`FirmwareTypeUefi`](#firmwaretypeuefi)
- [`FirmwareTypeUnknown`](#firmwaretypeunknown)
- [`GENERIC_ALL`](#generic_all)
- [`GENERIC_EXECUTE`](#generic_execute)
- [`GENERIC_READ`](#generic_read)
- [`GENERIC_WRITE`](#generic_write)
- [`GROUP_SECURITY_INFORMATION`](#group_security_information)
- [`GUID_ACDC_POWER_SOURCE`](#guid_acdc_power_source)
- [`GUID_ACTIVE_POWERSCHEME`](#guid_active_powerscheme)
- [`GUID_ADAPTIVE_INPUT_CONTROLLER_STATE`](#guid_adaptive_input_controller_state)
- [`GUID_ADAPTIVE_POWER_BEHAVIOR_SUBGROUP`](#guid_adaptive_power_behavior_subgroup)
- [`GUID_ALLOW_AWAYMODE`](#guid_allow_awaymode)
- [`GUID_ALLOW_DISPLAY_REQUIRED`](#guid_allow_display_required)
- [`GUID_ALLOW_RTC_WAKE`](#guid_allow_rtc_wake)
- [`GUID_ALLOW_STANDBY_STATES`](#guid_allow_standby_states)
- [`GUID_ALLOW_SYSTEM_REQUIRED`](#guid_allow_system_required)
- [`GUID_APPLAUNCH_BUTTON`](#guid_applaunch_button)
- [`GUID_BACKGROUND_TASK_NOTIFICATION`](#guid_background_task_notification)
- [`GUID_BATTERY_COUNT`](#guid_battery_count)
- [`GUID_BATTERY_DISCHARGE_ACTION_0`](#guid_battery_discharge_action_0)
- [`GUID_BATTERY_DISCHARGE_ACTION_1`](#guid_battery_discharge_action_1)
- [`GUID_BATTERY_DISCHARGE_ACTION_2`](#guid_battery_discharge_action_2)
- [`GUID_BATTERY_DISCHARGE_ACTION_3`](#guid_battery_discharge_action_3)
- [`GUID_BATTERY_DISCHARGE_FLAGS_0`](#guid_battery_discharge_flags_0)
- [`GUID_BATTERY_DISCHARGE_FLAGS_1`](#guid_battery_discharge_flags_1)
- [`GUID_BATTERY_DISCHARGE_FLAGS_2`](#guid_battery_discharge_flags_2)
- [`GUID_BATTERY_DISCHARGE_FLAGS_3`](#guid_battery_discharge_flags_3)
- [`GUID_BATTERY_DISCHARGE_LEVEL_0`](#guid_battery_discharge_level_0)
- [`GUID_BATTERY_DISCHARGE_LEVEL_1`](#guid_battery_discharge_level_1)
- [`GUID_BATTERY_DISCHARGE_LEVEL_2`](#guid_battery_discharge_level_2)
- [`GUID_BATTERY_DISCHARGE_LEVEL_3`](#guid_battery_discharge_level_3)
- [`GUID_BATTERY_PERCENTAGE_REMAINING`](#guid_battery_percentage_remaining)
- [`GUID_BATTERY_SUBGROUP`](#guid_battery_subgroup)
- [`GUID_CONNECTIVITY_IN_STANDBY`](#guid_connectivity_in_standby)
- [`GUID_CONSOLE_DISPLAY_STATE`](#guid_console_display_state)
- [`GUID_CRITICAL_POWER_TRANSITION`](#guid_critical_power_transition)
- [`GUID_DEEP_SLEEP_ENABLED`](#guid_deep_sleep_enabled)
- [`GUID_DEEP_SLEEP_PLATFORM_STATE`](#guid_deep_sleep_platform_state)
- [`GUID_DEVICE_IDLE_POLICY`](#guid_device_idle_policy)
- [`GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS`](#guid_device_power_policy_video_brightness)
- [`GUID_DEVICE_POWER_POLICY_VIDEO_DIM_BRIGHTNESS`](#guid_device_power_policy_video_dim_brightness)
- [`GUID_DISCONNECTED_STANDBY_MODE`](#guid_disconnected_standby_mode)
- [`GUID_DISK_ADAPTIVE_POWERDOWN`](#guid_disk_adaptive_powerdown)
- [`GUID_DISK_BURST_IGNORE_THRESHOLD`](#guid_disk_burst_ignore_threshold)
- [`GUID_DISK_COALESCING_POWERDOWN_TIMEOUT`](#guid_disk_coalescing_powerdown_timeout)
- [`GUID_DISK_IDLE_TIMEOUT`](#guid_disk_idle_timeout)
- [`GUID_DISK_MAX_POWER`](#guid_disk_max_power)
- [`GUID_DISK_POWERDOWN_TIMEOUT`](#guid_disk_powerdown_timeout)
- [`GUID_DISK_SUBGROUP`](#guid_disk_subgroup)
- [`GUID_ENABLE_SWITCH_FORCED_SHUTDOWN`](#guid_enable_switch_forced_shutdown)
- [`GUID_ENERGY_SAVER_BATTERY_THRESHOLD`](#guid_energy_saver_battery_threshold)
- [`GUID_ENERGY_SAVER_BRIGHTNESS`](#guid_energy_saver_brightness)
- [`GUID_ENERGY_SAVER_POLICY`](#guid_energy_saver_policy)
- [`GUID_ENERGY_SAVER_SUBGROUP`](#guid_energy_saver_subgroup)
- [`GUID_EXECUTION_REQUIRED_REQUEST_TIMEOUT`](#guid_execution_required_request_timeout)
- [`GUID_GLOBAL_USER_PRESENCE`](#guid_global_user_presence)
- [`GUID_HIBERNATE_FASTS4_POLICY`](#guid_hibernate_fasts4_policy)
- [`GUID_HIBERNATE_TIMEOUT`](#guid_hibernate_timeout)
- [`GUID_IDLE_BACKGROUND_TASK`](#guid_idle_background_task)
- [`GUID_IDLE_RESILIENCY_PERIOD`](#guid_idle_resiliency_period)
- [`GUID_IDLE_RESILIENCY_SUBGROUP`](#guid_idle_resiliency_subgroup)
- [`GUID_INTSTEER_LOAD_PER_PROC_TRIGGER`](#guid_intsteer_load_per_proc_trigger)
- [`GUID_INTSTEER_MODE`](#guid_intsteer_mode)
- [`GUID_INTSTEER_SUBGROUP`](#guid_intsteer_subgroup)
- [`GUID_INTSTEER_TIME_UNPARK_TRIGGER`](#guid_intsteer_time_unpark_trigger)
- [`GUID_LIDCLOSE_ACTION`](#guid_lidclose_action)
- [`GUID_LIDOPEN_POWERSTATE`](#guid_lidopen_powerstate)
- [`GUID_LIDSWITCH_STATE_CHANGE`](#guid_lidswitch_state_change)
- [`GUID_LOCK_CONSOLE_ON_WAKE`](#guid_lock_console_on_wake)
- [`GUID_MAX_POWER_SAVINGS`](#guid_max_power_savings)
- [`GUID_MIN_POWER_SAVINGS`](#guid_min_power_savings)
- [`GUID_MONITOR_POWER_ON`](#guid_monitor_power_on)
- [`GUID_NON_ADAPTIVE_INPUT_TIMEOUT`](#guid_non_adaptive_input_timeout)
- [`GUID_PCIEXPRESS_ASPM_POLICY`](#guid_pciexpress_aspm_policy)
- [`GUID_PCIEXPRESS_SETTINGS_SUBGROUP`](#guid_pciexpress_settings_subgroup)
- [`GUID_POWERBUTTON_ACTION`](#guid_powerbutton_action)
- [`GUID_POWERSCHEME_PERSONALITY`](#guid_powerscheme_personality)
- [`GUID_POWER_SAVING_STATUS`](#guid_power_saving_status)
- [`GUID_PROCESSOR_ALLOW_THROTTLING`](#guid_processor_allow_throttling)
- [`GUID_PROCESSOR_CLASS0_FLOOR_PERF`](#guid_processor_class0_floor_perf)
- [`GUID_PROCESSOR_CLASS1_INITIAL_PERF`](#guid_processor_class1_initial_perf)
- [`GUID_PROCESSOR_CORE_PARKING_AFFINITY_HISTORY_DECREASE_FACTOR`](#guid_processor_core_parking_affinity_history_decrease_factor)
- [`GUID_PROCESSOR_CORE_PARKING_AFFINITY_HISTORY_THRESHOLD`](#guid_processor_core_parking_affinity_history_threshold)
- [`GUID_PROCESSOR_CORE_PARKING_AFFINITY_WEIGHTING`](#guid_processor_core_parking_affinity_weighting)
- [`GUID_PROCESSOR_CORE_PARKING_DECREASE_POLICY`](#guid_processor_core_parking_decrease_policy)
- [`GUID_PROCESSOR_CORE_PARKING_DECREASE_THRESHOLD`](#guid_processor_core_parking_decrease_threshold)
- [`GUID_PROCESSOR_CORE_PARKING_DECREASE_TIME`](#guid_processor_core_parking_decrease_time)
- [`GUID_PROCESSOR_CORE_PARKING_INCREASE_POLICY`](#guid_processor_core_parking_increase_policy)
- [`GUID_PROCESSOR_CORE_PARKING_INCREASE_THRESHOLD`](#guid_processor_core_parking_increase_threshold)
- [`GUID_PROCESSOR_CORE_PARKING_INCREASE_TIME`](#guid_processor_core_parking_increase_time)
- [`GUID_PROCESSOR_CORE_PARKING_MAX_CORES`](#guid_processor_core_parking_max_cores)
- [`GUID_PROCESSOR_CORE_PARKING_MAX_CORES_1`](#guid_processor_core_parking_max_cores_1)
- [`GUID_PROCESSOR_CORE_PARKING_MIN_CORES`](#guid_processor_core_parking_min_cores)
- [`GUID_PROCESSOR_CORE_PARKING_MIN_CORES_1`](#guid_processor_core_parking_min_cores_1)
- [`GUID_PROCESSOR_CORE_PARKING_OVER_UTILIZATION_HISTORY_DECREASE_FACTOR`](#guid_processor_core_parking_over_utilization_history_decrease_factor)
- [`GUID_PROCESSOR_CORE_PARKING_OVER_UTILIZATION_HISTORY_THRESHOLD`](#guid_processor_core_parking_over_utilization_history_threshold)
- [`GUID_PROCESSOR_CORE_PARKING_OVER_UTILIZATION_THRESHOLD`](#guid_processor_core_parking_over_utilization_threshold)
- [`GUID_PROCESSOR_CORE_PARKING_OVER_UTILIZATION_WEIGHTING`](#guid_processor_core_parking_over_utilization_weighting)
- [`GUID_PROCESSOR_DISTRIBUTE_UTILITY`](#guid_processor_distribute_utility)
- [`GUID_PROCESSOR_DUTY_CYCLING`](#guid_processor_duty_cycling)
- [`GUID_PROCESSOR_FREQUENCY_LIMIT`](#guid_processor_frequency_limit)
- [`GUID_PROCESSOR_FREQUENCY_LIMIT_1`](#guid_processor_frequency_limit_1)
- [`GUID_PROCESSOR_HETEROGENEOUS_POLICY`](#guid_processor_heterogeneous_policy)
- [`GUID_PROCESSOR_HETERO_DECREASE_THRESHOLD`](#guid_processor_hetero_decrease_threshold)
- [`GUID_PROCESSOR_HETERO_DECREASE_TIME`](#guid_processor_hetero_decrease_time)
- [`GUID_PROCESSOR_HETERO_INCREASE_THRESHOLD`](#guid_processor_hetero_increase_threshold)
- [`GUID_PROCESSOR_HETERO_INCREASE_TIME`](#guid_processor_hetero_increase_time)
- [`GUID_PROCESSOR_IDLESTATE_POLICY`](#guid_processor_idlestate_policy)
- [`GUID_PROCESSOR_IDLE_ALLOW_SCALING`](#guid_processor_idle_allow_scaling)
- [`GUID_PROCESSOR_IDLE_DEMOTE_THRESHOLD`](#guid_processor_idle_demote_threshold)
- [`GUID_PROCESSOR_IDLE_DISABLE`](#guid_processor_idle_disable)
- [`GUID_PROCESSOR_IDLE_PROMOTE_THRESHOLD`](#guid_processor_idle_promote_threshold)
- [`GUID_PROCESSOR_IDLE_STATE_MAXIMUM`](#guid_processor_idle_state_maximum)
- [`GUID_PROCESSOR_IDLE_TIME_CHECK`](#guid_processor_idle_time_check)
- [`GUID_PROCESSOR_LATENCY_HINT_MIN_UNPARK`](#guid_processor_latency_hint_min_unpark)
- [`GUID_PROCESSOR_LATENCY_HINT_MIN_UNPARK_1`](#guid_processor_latency_hint_min_unpark_1)
- [`GUID_PROCESSOR_PARKING_CONCURRENCY_THRESHOLD`](#guid_processor_parking_concurrency_threshold)
- [`GUID_PROCESSOR_PARKING_CORE_OVERRIDE`](#guid_processor_parking_core_override)
- [`GUID_PROCESSOR_PARKING_DISTRIBUTION_THRESHOLD`](#guid_processor_parking_distribution_threshold)
- [`GUID_PROCESSOR_PARKING_HEADROOM_THRESHOLD`](#guid_processor_parking_headroom_threshold)
- [`GUID_PROCESSOR_PARKING_PERF_STATE`](#guid_processor_parking_perf_state)
- [`GUID_PROCESSOR_PARKING_PERF_STATE_1`](#guid_processor_parking_perf_state_1)
- [`GUID_PROCESSOR_PERFSTATE_POLICY`](#guid_processor_perfstate_policy)
- [`GUID_PROCESSOR_PERF_AUTONOMOUS_ACTIVITY_WINDOW`](#guid_processor_perf_autonomous_activity_window)
- [`GUID_PROCESSOR_PERF_AUTONOMOUS_MODE`](#guid_processor_perf_autonomous_mode)
- [`GUID_PROCESSOR_PERF_BOOST_MODE`](#guid_processor_perf_boost_mode)
- [`GUID_PROCESSOR_PERF_BOOST_POLICY`](#guid_processor_perf_boost_policy)
- [`GUID_PROCESSOR_PERF_CORE_PARKING_HISTORY`](#guid_processor_perf_core_parking_history)
- [`GUID_PROCESSOR_PERF_DECREASE_HISTORY`](#guid_processor_perf_decrease_history)
- [`GUID_PROCESSOR_PERF_DECREASE_POLICY`](#guid_processor_perf_decrease_policy)
- [`GUID_PROCESSOR_PERF_DECREASE_POLICY_1`](#guid_processor_perf_decrease_policy_1)
- [`GUID_PROCESSOR_PERF_DECREASE_THRESHOLD`](#guid_processor_perf_decrease_threshold)
- [`GUID_PROCESSOR_PERF_DECREASE_THRESHOLD_1`](#guid_processor_perf_decrease_threshold_1)
- [`GUID_PROCESSOR_PERF_DECREASE_TIME`](#guid_processor_perf_decrease_time)
- [`GUID_PROCESSOR_PERF_DECREASE_TIME_1`](#guid_processor_perf_decrease_time_1)
- [`GUID_PROCESSOR_PERF_ENERGY_PERFORMANCE_PREFERENCE`](#guid_processor_perf_energy_performance_preference)
- [`GUID_PROCESSOR_PERF_HISTORY`](#guid_processor_perf_history)
- [`GUID_PROCESSOR_PERF_HISTORY_1`](#guid_processor_perf_history_1)
- [`GUID_PROCESSOR_PERF_INCREASE_HISTORY`](#guid_processor_perf_increase_history)
- [`GUID_PROCESSOR_PERF_INCREASE_POLICY`](#guid_processor_perf_increase_policy)
- [`GUID_PROCESSOR_PERF_INCREASE_POLICY_1`](#guid_processor_perf_increase_policy_1)
- [`GUID_PROCESSOR_PERF_INCREASE_THRESHOLD`](#guid_processor_perf_increase_threshold)
- [`GUID_PROCESSOR_PERF_INCREASE_THRESHOLD_1`](#guid_processor_perf_increase_threshold_1)
- [`GUID_PROCESSOR_PERF_INCREASE_TIME`](#guid_processor_perf_increase_time)
- [`GUID_PROCESSOR_PERF_INCREASE_TIME_1`](#guid_processor_perf_increase_time_1)
- [`GUID_PROCESSOR_PERF_LATENCY_HINT`](#guid_processor_perf_latency_hint)
- [`GUID_PROCESSOR_PERF_LATENCY_HINT_PERF`](#guid_processor_perf_latency_hint_perf)
- [`GUID_PROCESSOR_PERF_LATENCY_HINT_PERF_1`](#guid_processor_perf_latency_hint_perf_1)
- [`GUID_PROCESSOR_PERF_TIME_CHECK`](#guid_processor_perf_time_check)
- [`GUID_PROCESSOR_SETTINGS_SUBGROUP`](#guid_processor_settings_subgroup)
- [`GUID_PROCESSOR_THROTTLE_MAXIMUM`](#guid_processor_throttle_maximum)
- [`GUID_PROCESSOR_THROTTLE_MAXIMUM_1`](#guid_processor_throttle_maximum_1)
- [`GUID_PROCESSOR_THROTTLE_MINIMUM`](#guid_processor_throttle_minimum)
- [`GUID_PROCESSOR_THROTTLE_MINIMUM_1`](#guid_processor_throttle_minimum_1)
- [`GUID_PROCESSOR_THROTTLE_POLICY`](#guid_processor_throttle_policy)
- [`GUID_SESSION_DISPLAY_STATUS`](#guid_session_display_status)
- [`GUID_SESSION_USER_PRESENCE`](#guid_session_user_presence)
- [`GUID_SLEEPBUTTON_ACTION`](#guid_sleepbutton_action)
- [`GUID_SLEEP_IDLE_THRESHOLD`](#guid_sleep_idle_threshold)
- [`GUID_SLEEP_SUBGROUP`](#guid_sleep_subgroup)
- [`GUID_STANDBY_BUDGET_GRACE_PERIOD`](#guid_standby_budget_grace_period)
- [`GUID_STANDBY_BUDGET_PERCENT`](#guid_standby_budget_percent)
- [`GUID_STANDBY_RESERVE_GRACE_PERIOD`](#guid_standby_reserve_grace_period)
- [`GUID_STANDBY_RESERVE_TIME`](#guid_standby_reserve_time)
- [`GUID_STANDBY_RESET_PERCENT`](#guid_standby_reset_percent)
- [`GUID_STANDBY_TIMEOUT`](#guid_standby_timeout)
- [`GUID_SYSTEM_AWAYMODE`](#guid_system_awaymode)
- [`GUID_SYSTEM_BUTTON_SUBGROUP`](#guid_system_button_subgroup)
- [`GUID_SYSTEM_COOLING_POLICY`](#guid_system_cooling_policy)
- [`GUID_TYPICAL_POWER_SAVINGS`](#guid_typical_power_savings)
- [`GUID_UNATTEND_SLEEP_TIMEOUT`](#guid_unattend_sleep_timeout)
- [`GUID_USERINTERFACEBUTTON_ACTION`](#guid_userinterfacebutton_action)
- [`GUID_USER_PRESENCE_PREDICTION`](#guid_user_presence_prediction)
- [`GUID_VIDEO_ADAPTIVE_DISPLAY_BRIGHTNESS`](#guid_video_adaptive_display_brightness)
- [`GUID_VIDEO_ADAPTIVE_PERCENT_INCREASE`](#guid_video_adaptive_percent_increase)
- [`GUID_VIDEO_ADAPTIVE_POWERDOWN`](#guid_video_adaptive_powerdown)
- [`GUID_VIDEO_ANNOYANCE_TIMEOUT`](#guid_video_annoyance_timeout)
- [`GUID_VIDEO_CONSOLE_LOCK_TIMEOUT`](#guid_video_console_lock_timeout)
- [`GUID_VIDEO_CURRENT_MONITOR_BRIGHTNESS`](#guid_video_current_monitor_brightness)
- [`GUID_VIDEO_DIM_TIMEOUT`](#guid_video_dim_timeout)
- [`GUID_VIDEO_POWERDOWN_TIMEOUT`](#guid_video_powerdown_timeout)
- [`GUID_VIDEO_SUBGROUP`](#guid_video_subgroup)
- [`GetPowerRequestList`](#getpowerrequestlist)
- [`GetPowerSettingValue`](#getpowersettingvalue)
- [`GroupPark`](#grouppark)
- [`HEAP_CREATE_ALIGN_16`](#heap_create_align_16)
- [`HEAP_CREATE_ENABLE_EXECUTE`](#heap_create_enable_execute)
- [`HEAP_CREATE_ENABLE_TRACING`](#heap_create_enable_tracing)
- [`HEAP_CREATE_HARDENED`](#heap_create_hardened)
- [`HEAP_CREATE_SEGMENT_HEAP`](#heap_create_segment_heap)
- [`HEAP_DISABLE_COALESCE_ON_FREE`](#heap_disable_coalesce_on_free)
- [`HEAP_FREE_CHECKING_ENABLED`](#heap_free_checking_enabled)
- [`HEAP_GENERATE_EXCEPTIONS`](#heap_generate_exceptions)
- [`HEAP_GROWABLE`](#heap_growable)
- [`HEAP_MAXIMUM_TAG`](#heap_maximum_tag)
- [`HEAP_NO_SERIALIZE`](#heap_no_serialize)
- [`HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION`](#heap_optimize_resources_current_version)
- [`HEAP_PSEUDO_TAG_FLAG`](#heap_pseudo_tag_flag)
- [`HEAP_REALLOC_IN_PLACE_ONLY`](#heap_realloc_in_place_only)
- [`HEAP_TAG_SHIFT`](#heap_tag_shift)
- [`HEAP_TAIL_CHECKING_ENABLED`](#heap_tail_checking_enabled)
- [`HEAP_ZERO_MEMORY`](#heap_zero_memory)
- [`HIBERFILE_TYPE_FULL`](#hiberfile_type_full)
- [`HIBERFILE_TYPE_MAX`](#hiberfile_type_max)
- [`HIBERFILE_TYPE_NONE`](#hiberfile_type_none)
- [`HIBERFILE_TYPE_REDUCED`](#hiberfile_type_reduced)
- [`HeapCompatibilityInformation`](#heapcompatibilityinformation)
- [`HeapEnableTerminationOnCorruption`](#heapenableterminationoncorruption)
- [`HeapOptimizeResources`](#heapoptimizeresources)
- [`HiberFileBucket16GB`](#hiberfilebucket16gb)
- [`HiberFileBucket1GB`](#hiberfilebucket1gb)
- [`HiberFileBucket2GB`](#hiberfilebucket2gb)
- [`HiberFileBucket32GB`](#hiberfilebucket32gb)
- [`HiberFileBucket4GB`](#hiberfilebucket4gb)
- [`HiberFileBucket8GB`](#hiberfilebucket8gb)
- [`HiberFileBucketMax`](#hiberfilebucketmax)
- [`HiberFileBucketUnlimited`](#hiberfilebucketunlimited)
- [`IMAGE_ARCHIVE_END`](#image_archive_end)
- [`IMAGE_ARCHIVE_HYBRIDMAP_MEMBER`](#image_archive_hybridmap_member)
- [`IMAGE_ARCHIVE_LINKER_MEMBER`](#image_archive_linker_member)
- [`IMAGE_ARCHIVE_LONGNAMES_MEMBER`](#image_archive_longnames_member)
- [`IMAGE_ARCHIVE_PAD`](#image_archive_pad)
- [`IMAGE_ARCHIVE_START`](#image_archive_start)
- [`IMAGE_ARCHIVE_START_SIZE`](#image_archive_start_size)
- [`IMAGE_AUX_SYMBOL_TYPE_TOKEN_DEF`](#image_aux_symbol_type_token_def)
- [`IMAGE_COMDAT_SELECT_ANY`](#image_comdat_select_any)
- [`IMAGE_COMDAT_SELECT_ASSOCIATIVE`](#image_comdat_select_associative)
- [`IMAGE_COMDAT_SELECT_EXACT_MATCH`](#image_comdat_select_exact_match)
- [`IMAGE_COMDAT_SELECT_LARGEST`](#image_comdat_select_largest)
- [`IMAGE_COMDAT_SELECT_NEWEST`](#image_comdat_select_newest)
- [`IMAGE_COMDAT_SELECT_NODUPLICATES`](#image_comdat_select_noduplicates)
- [`IMAGE_COMDAT_SELECT_SAME_SIZE`](#image_comdat_select_same_size)
- [`IMAGE_COR_EATJ_THUNK_SIZE`](#image_cor_eatj_thunk_size)
- [`IMAGE_COR_MIH_BASICBLOCK`](#image_cor_mih_basicblock)
- [`IMAGE_COR_MIH_EHRVA`](#image_cor_mih_ehrva)
- [`IMAGE_COR_MIH_METHODRVA`](#image_cor_mih_methodrva)
- [`IMAGE_DEBUG_MISC_EXENAME`](#image_debug_misc_exename)
- [`IMAGE_DEBUG_TYPE_BORLAND`](#image_debug_type_borland)
- [`IMAGE_DEBUG_TYPE_CLSID`](#image_debug_type_clsid)
- [`IMAGE_DEBUG_TYPE_CODEVIEW`](#image_debug_type_codeview)
- [`IMAGE_DEBUG_TYPE_COFF`](#image_debug_type_coff)
- [`IMAGE_DEBUG_TYPE_EXCEPTION`](#image_debug_type_exception)
- [`IMAGE_DEBUG_TYPE_FIXUP`](#image_debug_type_fixup)
- [`IMAGE_DEBUG_TYPE_FPO`](#image_debug_type_fpo)
- [`IMAGE_DEBUG_TYPE_ILTCG`](#image_debug_type_iltcg)
- [`IMAGE_DEBUG_TYPE_MISC`](#image_debug_type_misc)
- [`IMAGE_DEBUG_TYPE_MPX`](#image_debug_type_mpx)
- [`IMAGE_DEBUG_TYPE_OMAP_FROM_SRC`](#image_debug_type_omap_from_src)
- [`IMAGE_DEBUG_TYPE_OMAP_TO_SRC`](#image_debug_type_omap_to_src)
- [`IMAGE_DEBUG_TYPE_POGO`](#image_debug_type_pogo)
- [`IMAGE_DEBUG_TYPE_REPRO`](#image_debug_type_repro)
- [`IMAGE_DEBUG_TYPE_RESERVED10`](#image_debug_type_reserved10)
- [`IMAGE_DEBUG_TYPE_UNKNOWN`](#image_debug_type_unknown)
- [`IMAGE_DEBUG_TYPE_VC_FEATURE`](#image_debug_type_vc_feature)
- [`IMAGE_DIRECTORY_ENTRY_ARCHITECTURE`](#image_directory_entry_architecture)
- [`IMAGE_DIRECTORY_ENTRY_BASERELOC`](#image_directory_entry_basereloc)
- [`IMAGE_DIRECTORY_ENTRY_BOUND_IMPORT`](#image_directory_entry_bound_import)
- [`IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR`](#image_directory_entry_com_descriptor)
- [`IMAGE_DIRECTORY_ENTRY_DEBUG`](#image_directory_entry_debug)
- [`IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT`](#image_directory_entry_delay_import)
- [`IMAGE_DIRECTORY_ENTRY_EXCEPTION`](#image_directory_entry_exception)
- [`IMAGE_DIRECTORY_ENTRY_EXPORT`](#image_directory_entry_export)
- [`IMAGE_DIRECTORY_ENTRY_GLOBALPTR`](#image_directory_entry_globalptr)
- [`IMAGE_DIRECTORY_ENTRY_IAT`](#image_directory_entry_iat)
- [`IMAGE_DIRECTORY_ENTRY_IMPORT`](#image_directory_entry_import)
- [`IMAGE_DIRECTORY_ENTRY_LOAD_CONFIG`](#image_directory_entry_load_config)
- [`IMAGE_DIRECTORY_ENTRY_RESOURCE`](#image_directory_entry_resource)
- [`IMAGE_DIRECTORY_ENTRY_SECURITY`](#image_directory_entry_security)
- [`IMAGE_DIRECTORY_ENTRY_TLS`](#image_directory_entry_tls)
- [`IMAGE_DLLCHARACTERISTICS_APPCONTAINER`](#image_dllcharacteristics_appcontainer)
- [`IMAGE_DLLCHARACTERISTICS_DYNAMIC_BASE`](#image_dllcharacteristics_dynamic_base)
- [`IMAGE_DLLCHARACTERISTICS_FORCE_INTEGRITY`](#image_dllcharacteristics_force_integrity)
- [`IMAGE_DLLCHARACTERISTICS_GUARD_CF`](#image_dllcharacteristics_guard_cf)
- [`IMAGE_DLLCHARACTERISTICS_HIGH_ENTROPY_VA`](#image_dllcharacteristics_high_entropy_va)
- [`IMAGE_DLLCHARACTERISTICS_NO_BIND`](#image_dllcharacteristics_no_bind)
- [`IMAGE_DLLCHARACTERISTICS_NO_ISOLATION`](#image_dllcharacteristics_no_isolation)
- [`IMAGE_DLLCHARACTERISTICS_NO_SEH`](#image_dllcharacteristics_no_seh)
- [`IMAGE_DLLCHARACTERISTICS_NX_COMPAT`](#image_dllcharacteristics_nx_compat)
- [`IMAGE_DLLCHARACTERISTICS_TERMINAL_SERVER_AWARE`](#image_dllcharacteristics_terminal_server_aware)
- [`IMAGE_DLLCHARACTERISTICS_WDM_DRIVER`](#image_dllcharacteristics_wdm_driver)
- [`IMAGE_DOS_SIGNATURE`](#image_dos_signature)
- [`IMAGE_DYNAMIC_RELOCATION_GUARD_RF_EPILOGUE`](#image_dynamic_relocation_guard_rf_epilogue)
- [`IMAGE_DYNAMIC_RELOCATION_GUARD_RF_PROLOGUE`](#image_dynamic_relocation_guard_rf_prologue)
- [`IMAGE_FILE_32BIT_MACHINE`](#image_file_32bit_machine)
- [`IMAGE_FILE_AGGRESIVE_WS_TRIM`](#image_file_aggresive_ws_trim)
- [`IMAGE_FILE_BYTES_REVERSED_HI`](#image_file_bytes_reversed_hi)
- [`IMAGE_FILE_BYTES_REVERSED_LO`](#image_file_bytes_reversed_lo)
- [`IMAGE_FILE_DEBUG_STRIPPED`](#image_file_debug_stripped)
- [`IMAGE_FILE_DLL`](#image_file_dll)
- [`IMAGE_FILE_EXECUTABLE_IMAGE`](#image_file_executable_image)
- [`IMAGE_FILE_LARGE_ADDRESS_AWARE`](#image_file_large_address_aware)
- [`IMAGE_FILE_LINE_NUMS_STRIPPED`](#image_file_line_nums_stripped)
- [`IMAGE_FILE_LOCAL_SYMS_STRIPPED`](#image_file_local_syms_stripped)
- [`IMAGE_FILE_MACHINE_ALPHA`](#image_file_machine_alpha)
- [`IMAGE_FILE_MACHINE_ALPHA64`](#image_file_machine_alpha64)
- [`IMAGE_FILE_MACHINE_AM33`](#image_file_machine_am33)
- [`IMAGE_FILE_MACHINE_AMD64`](#image_file_machine_amd64)
- [`IMAGE_FILE_MACHINE_ARM`](#image_file_machine_arm)
- [`IMAGE_FILE_MACHINE_ARM64`](#image_file_machine_arm64)
- [`IMAGE_FILE_MACHINE_ARMNT`](#image_file_machine_armnt)
- [`IMAGE_FILE_MACHINE_AXP64`](#image_file_machine_axp64)
- [`IMAGE_FILE_MACHINE_CEE`](#image_file_machine_cee)
- [`IMAGE_FILE_MACHINE_CEF`](#image_file_machine_cef)
- [`IMAGE_FILE_MACHINE_EBC`](#image_file_machine_ebc)
- [`IMAGE_FILE_MACHINE_I386`](#image_file_machine_i386)
- [`IMAGE_FILE_MACHINE_IA64`](#image_file_machine_ia64)
- [`IMAGE_FILE_MACHINE_M32R`](#image_file_machine_m32r)
- [`IMAGE_FILE_MACHINE_MIPS16`](#image_file_machine_mips16)
- [`IMAGE_FILE_MACHINE_MIPSFPU`](#image_file_machine_mipsfpu)
- [`IMAGE_FILE_MACHINE_MIPSFPU16`](#image_file_machine_mipsfpu16)
- [`IMAGE_FILE_MACHINE_POWERPC`](#image_file_machine_powerpc)
- [`IMAGE_FILE_MACHINE_POWERPCFP`](#image_file_machine_powerpcfp)
- [`IMAGE_FILE_MACHINE_R10000`](#image_file_machine_r10000)
- [`IMAGE_FILE_MACHINE_R3000`](#image_file_machine_r3000)
- [`IMAGE_FILE_MACHINE_R4000`](#image_file_machine_r4000)
- [`IMAGE_FILE_MACHINE_SH3`](#image_file_machine_sh3)
- [`IMAGE_FILE_MACHINE_SH3DSP`](#image_file_machine_sh3dsp)
- [`IMAGE_FILE_MACHINE_SH3E`](#image_file_machine_sh3e)
- [`IMAGE_FILE_MACHINE_SH4`](#image_file_machine_sh4)
- [`IMAGE_FILE_MACHINE_SH5`](#image_file_machine_sh5)
- [`IMAGE_FILE_MACHINE_TARGET_HOST`](#image_file_machine_target_host)
- [`IMAGE_FILE_MACHINE_THUMB`](#image_file_machine_thumb)
- [`IMAGE_FILE_MACHINE_TRICORE`](#image_file_machine_tricore)
- [`IMAGE_FILE_MACHINE_UNKNOWN`](#image_file_machine_unknown)
- [`IMAGE_FILE_MACHINE_WCEMIPSV2`](#image_file_machine_wcemipsv2)
- [`IMAGE_FILE_NET_RUN_FROM_SWAP`](#image_file_net_run_from_swap)
- [`IMAGE_FILE_RELOCS_STRIPPED`](#image_file_relocs_stripped)
- [`IMAGE_FILE_REMOVABLE_RUN_FROM_SWAP`](#image_file_removable_run_from_swap)
- [`IMAGE_FILE_SYSTEM`](#image_file_system)
- [`IMAGE_FILE_UP_SYSTEM_ONLY`](#image_file_up_system_only)
- [`IMAGE_GUARD_CFW_INSTRUMENTED`](#image_guard_cfw_instrumented)
- [`IMAGE_GUARD_CF_ENABLE_EXPORT_SUPPRESSION`](#image_guard_cf_enable_export_suppression)
- [`IMAGE_GUARD_CF_EXPORT_SUPPRESSION_INFO_PRESENT`](#image_guard_cf_export_suppression_info_present)
- [`IMAGE_GUARD_CF_FUNCTION_TABLE_PRESENT`](#image_guard_cf_function_table_present)
- [`IMAGE_GUARD_CF_FUNCTION_TABLE_SIZE_MASK`](#image_guard_cf_function_table_size_mask)
- [`IMAGE_GUARD_CF_FUNCTION_TABLE_SIZE_SHIFT`](#image_guard_cf_function_table_size_shift)
- [`IMAGE_GUARD_CF_INSTRUMENTED`](#image_guard_cf_instrumented)
- [`IMAGE_GUARD_CF_LONGJUMP_TABLE_PRESENT`](#image_guard_cf_longjump_table_present)
- [`IMAGE_GUARD_DELAYLOAD_IAT_IN_ITS_OWN_SECTION`](#image_guard_delayload_iat_in_its_own_section)
- [`IMAGE_GUARD_FLAG_EXPORT_SUPPRESSED`](#image_guard_flag_export_suppressed)
- [`IMAGE_GUARD_FLAG_FID_SUPPRESSED`](#image_guard_flag_fid_suppressed)
- [`IMAGE_GUARD_PROTECT_DELAYLOAD_IAT`](#image_guard_protect_delayload_iat)
- [`IMAGE_GUARD_RF_ENABLE`](#image_guard_rf_enable)
- [`IMAGE_GUARD_RF_INSTRUMENTED`](#image_guard_rf_instrumented)
- [`IMAGE_GUARD_RF_STRICT`](#image_guard_rf_strict)
- [`IMAGE_GUARD_SECURITY_COOKIE_UNUSED`](#image_guard_security_cookie_unused)
- [`IMAGE_HOT_PATCH_ABSOLUTE`](#image_hot_patch_absolute)
- [`IMAGE_HOT_PATCH_BASE_OBLIGATORY`](#image_hot_patch_base_obligatory)
- [`IMAGE_HOT_PATCH_CALL_TARGET`](#image_hot_patch_call_target)
- [`IMAGE_HOT_PATCH_CHUNK_INVERSE`](#image_hot_patch_chunk_inverse)
- [`IMAGE_HOT_PATCH_CHUNK_OBLIGATORY`](#image_hot_patch_chunk_obligatory)
- [`IMAGE_HOT_PATCH_CHUNK_RESERVED`](#image_hot_patch_chunk_reserved)
- [`IMAGE_HOT_PATCH_CHUNK_SIZE`](#image_hot_patch_chunk_size)
- [`IMAGE_HOT_PATCH_CHUNK_SOURCE_RVA`](#image_hot_patch_chunk_source_rva)
- [`IMAGE_HOT_PATCH_CHUNK_TARGET_RVA`](#image_hot_patch_chunk_target_rva)
- [`IMAGE_HOT_PATCH_CHUNK_TYPE`](#image_hot_patch_chunk_type)
- [`IMAGE_HOT_PATCH_DYNAMIC_VALUE`](#image_hot_patch_dynamic_value)
- [`IMAGE_HOT_PATCH_FUNCTION`](#image_hot_patch_function)
- [`IMAGE_HOT_PATCH_INDIRECT`](#image_hot_patch_indirect)
- [`IMAGE_HOT_PATCH_NONE`](#image_hot_patch_none)
- [`IMAGE_HOT_PATCH_NO_CALL_TARGET`](#image_hot_patch_no_call_target)
- [`IMAGE_HOT_PATCH_REL32`](#image_hot_patch_rel32)
- [`IMAGE_NT_OPTIONAL_HDR32_MAGIC`](#image_nt_optional_hdr32_magic)
- [`IMAGE_NT_OPTIONAL_HDR64_MAGIC`](#image_nt_optional_hdr64_magic)
- [`IMAGE_NT_OPTIONAL_HDR_MAGIC`](#image_nt_optional_hdr_magic)
- [`IMAGE_NT_SIGNATURE`](#image_nt_signature)
- [`IMAGE_NUMBEROF_DIRECTORY_ENTRIES`](#image_numberof_directory_entries)
- [`IMAGE_ORDINAL_FLAG`](#image_ordinal_flag)
- [`IMAGE_ORDINAL_FLAG32`](#image_ordinal_flag32)
- [`IMAGE_ORDINAL_FLAG64`](#image_ordinal_flag64)
- [`IMAGE_OS2_SIGNATURE`](#image_os2_signature)
- [`IMAGE_OS2_SIGNATURE_LE`](#image_os2_signature_le)
- [`IMAGE_REL_ALPHA_ABSOLUTE`](#image_rel_alpha_absolute)
- [`IMAGE_REL_ALPHA_BRADDR`](#image_rel_alpha_braddr)
- [`IMAGE_REL_ALPHA_GPDISP`](#image_rel_alpha_gpdisp)
- [`IMAGE_REL_ALPHA_GPREL32`](#image_rel_alpha_gprel32)
- [`IMAGE_REL_ALPHA_GPRELHI`](#image_rel_alpha_gprelhi)
- [`IMAGE_REL_ALPHA_GPRELLO`](#image_rel_alpha_gprello)
- [`IMAGE_REL_ALPHA_HINT`](#image_rel_alpha_hint)
- [`IMAGE_REL_ALPHA_INLINE_REFLONG`](#image_rel_alpha_inline_reflong)
- [`IMAGE_REL_ALPHA_LITERAL`](#image_rel_alpha_literal)
- [`IMAGE_REL_ALPHA_LITUSE`](#image_rel_alpha_lituse)
- [`IMAGE_REL_ALPHA_MATCH`](#image_rel_alpha_match)
- [`IMAGE_REL_ALPHA_PAIR`](#image_rel_alpha_pair)
- [`IMAGE_REL_ALPHA_REFHI`](#image_rel_alpha_refhi)
- [`IMAGE_REL_ALPHA_REFLO`](#image_rel_alpha_reflo)
- [`IMAGE_REL_ALPHA_REFLONG`](#image_rel_alpha_reflong)
- [`IMAGE_REL_ALPHA_REFLONGNB`](#image_rel_alpha_reflongnb)
- [`IMAGE_REL_ALPHA_REFQ1`](#image_rel_alpha_refq1)
- [`IMAGE_REL_ALPHA_REFQ2`](#image_rel_alpha_refq2)
- [`IMAGE_REL_ALPHA_REFQ3`](#image_rel_alpha_refq3)
- [`IMAGE_REL_ALPHA_REFQUAD`](#image_rel_alpha_refquad)
- [`IMAGE_REL_ALPHA_SECREL`](#image_rel_alpha_secrel)
- [`IMAGE_REL_ALPHA_SECRELHI`](#image_rel_alpha_secrelhi)
- [`IMAGE_REL_ALPHA_SECRELLO`](#image_rel_alpha_secrello)
- [`IMAGE_REL_ALPHA_SECTION`](#image_rel_alpha_section)
- [`IMAGE_REL_AMD64_ABSOLUTE`](#image_rel_amd64_absolute)
- [`IMAGE_REL_AMD64_ADDR32`](#image_rel_amd64_addr32)
- [`IMAGE_REL_AMD64_ADDR32NB`](#image_rel_amd64_addr32nb)
- [`IMAGE_REL_AMD64_ADDR64`](#image_rel_amd64_addr64)
- [`IMAGE_REL_AMD64_PAIR`](#image_rel_amd64_pair)
- [`IMAGE_REL_AMD64_REL32`](#image_rel_amd64_rel32)
- [`IMAGE_REL_AMD64_REL32_1`](#image_rel_amd64_rel32_1)
- [`IMAGE_REL_AMD64_REL32_2`](#image_rel_amd64_rel32_2)
- [`IMAGE_REL_AMD64_REL32_3`](#image_rel_amd64_rel32_3)
- [`IMAGE_REL_AMD64_REL32_4`](#image_rel_amd64_rel32_4)
- [`IMAGE_REL_AMD64_REL32_5`](#image_rel_amd64_rel32_5)
- [`IMAGE_REL_AMD64_SECREL`](#image_rel_amd64_secrel)
- [`IMAGE_REL_AMD64_SECREL7`](#image_rel_amd64_secrel7)
- [`IMAGE_REL_AMD64_SECTION`](#image_rel_amd64_section)
- [`IMAGE_REL_AMD64_SREL32`](#image_rel_amd64_srel32)
- [`IMAGE_REL_AMD64_SSPAN32`](#image_rel_amd64_sspan32)
- [`IMAGE_REL_AMD64_TOKEN`](#image_rel_amd64_token)
- [`IMAGE_REL_AM_ABSOLUTE`](#image_rel_am_absolute)
- [`IMAGE_REL_AM_ADDR32`](#image_rel_am_addr32)
- [`IMAGE_REL_AM_ADDR32NB`](#image_rel_am_addr32nb)
- [`IMAGE_REL_AM_CALL32`](#image_rel_am_call32)
- [`IMAGE_REL_AM_FUNCINFO`](#image_rel_am_funcinfo)
- [`IMAGE_REL_AM_REL32_1`](#image_rel_am_rel32_1)
- [`IMAGE_REL_AM_REL32_2`](#image_rel_am_rel32_2)
- [`IMAGE_REL_AM_SECREL`](#image_rel_am_secrel)
- [`IMAGE_REL_AM_SECTION`](#image_rel_am_section)
- [`IMAGE_REL_AM_TOKEN`](#image_rel_am_token)
- [`IMAGE_REL_ARM64_ABSOLUTE`](#image_rel_arm64_absolute)
- [`IMAGE_REL_ARM64_ADDR32`](#image_rel_arm64_addr32)
- [`IMAGE_REL_ARM64_ADDR32NB`](#image_rel_arm64_addr32nb)
- [`IMAGE_REL_ARM64_ADDR64`](#image_rel_arm64_addr64)
- [`IMAGE_REL_ARM64_BRANCH19`](#image_rel_arm64_branch19)
- [`IMAGE_REL_ARM64_BRANCH26`](#image_rel_arm64_branch26)
- [`IMAGE_REL_ARM64_PAGEBASE_REL21`](#image_rel_arm64_pagebase_rel21)
- [`IMAGE_REL_ARM64_PAGEOFFSET_12A`](#image_rel_arm64_pageoffset_12a)
- [`IMAGE_REL_ARM64_PAGEOFFSET_12L`](#image_rel_arm64_pageoffset_12l)
- [`IMAGE_REL_ARM64_REL21`](#image_rel_arm64_rel21)
- [`IMAGE_REL_ARM64_SECREL`](#image_rel_arm64_secrel)
- [`IMAGE_REL_ARM64_SECREL_HIGH12A`](#image_rel_arm64_secrel_high12a)
- [`IMAGE_REL_ARM64_SECREL_LOW12A`](#image_rel_arm64_secrel_low12a)
- [`IMAGE_REL_ARM64_SECREL_LOW12L`](#image_rel_arm64_secrel_low12l)
- [`IMAGE_REL_ARM64_SECTION`](#image_rel_arm64_section)
- [`IMAGE_REL_ARM64_TOKEN`](#image_rel_arm64_token)
- [`IMAGE_REL_ARM_ABSOLUTE`](#image_rel_arm_absolute)
- [`IMAGE_REL_ARM_ADDR32`](#image_rel_arm_addr32)
- [`IMAGE_REL_ARM_ADDR32NB`](#image_rel_arm_addr32nb)
- [`IMAGE_REL_ARM_BLX11`](#image_rel_arm_blx11)
- [`IMAGE_REL_ARM_BLX23T`](#image_rel_arm_blx23t)
- [`IMAGE_REL_ARM_BLX24`](#image_rel_arm_blx24)
- [`IMAGE_REL_ARM_BRANCH11`](#image_rel_arm_branch11)
- [`IMAGE_REL_ARM_BRANCH20T`](#image_rel_arm_branch20t)
- [`IMAGE_REL_ARM_BRANCH24`](#image_rel_arm_branch24)
- [`IMAGE_REL_ARM_BRANCH24T`](#image_rel_arm_branch24t)
- [`IMAGE_REL_ARM_GPREL12`](#image_rel_arm_gprel12)
- [`IMAGE_REL_ARM_GPREL7`](#image_rel_arm_gprel7)
- [`IMAGE_REL_ARM_MOV32`](#image_rel_arm_mov32)
- [`IMAGE_REL_ARM_MOV32A`](#image_rel_arm_mov32a)
- [`IMAGE_REL_ARM_MOV32T`](#image_rel_arm_mov32t)
- [`IMAGE_REL_ARM_SECREL`](#image_rel_arm_secrel)
- [`IMAGE_REL_ARM_SECTION`](#image_rel_arm_section)
- [`IMAGE_REL_ARM_TOKEN`](#image_rel_arm_token)
- [`IMAGE_REL_BASED_ABSOLUTE`](#image_rel_based_absolute)
- [`IMAGE_REL_BASED_ARM_MOV32`](#image_rel_based_arm_mov32)
- [`IMAGE_REL_BASED_DIR64`](#image_rel_based_dir64)
- [`IMAGE_REL_BASED_HIGH`](#image_rel_based_high)
- [`IMAGE_REL_BASED_HIGHADJ`](#image_rel_based_highadj)
- [`IMAGE_REL_BASED_HIGHLOW`](#image_rel_based_highlow)
- [`IMAGE_REL_BASED_IA64_IMM64`](#image_rel_based_ia64_imm64)
- [`IMAGE_REL_BASED_LOW`](#image_rel_based_low)
- [`IMAGE_REL_BASED_MACHINE_SPECIFIC_5`](#image_rel_based_machine_specific_5)
- [`IMAGE_REL_BASED_MACHINE_SPECIFIC_7`](#image_rel_based_machine_specific_7)
- [`IMAGE_REL_BASED_MACHINE_SPECIFIC_8`](#image_rel_based_machine_specific_8)
- [`IMAGE_REL_BASED_MACHINE_SPECIFIC_9`](#image_rel_based_machine_specific_9)
- [`IMAGE_REL_BASED_MIPS_JMPADDR`](#image_rel_based_mips_jmpaddr)
- [`IMAGE_REL_BASED_MIPS_JMPADDR16`](#image_rel_based_mips_jmpaddr16)
- [`IMAGE_REL_BASED_RESERVED`](#image_rel_based_reserved)
- [`IMAGE_REL_BASED_THUMB_MOV32`](#image_rel_based_thumb_mov32)
- [`IMAGE_REL_CEE_ABSOLUTE`](#image_rel_cee_absolute)
- [`IMAGE_REL_CEE_ADDR32`](#image_rel_cee_addr32)
- [`IMAGE_REL_CEE_ADDR32NB`](#image_rel_cee_addr32nb)
- [`IMAGE_REL_CEE_ADDR64`](#image_rel_cee_addr64)
- [`IMAGE_REL_CEE_SECREL`](#image_rel_cee_secrel)
- [`IMAGE_REL_CEE_SECTION`](#image_rel_cee_section)
- [`IMAGE_REL_CEE_TOKEN`](#image_rel_cee_token)
- [`IMAGE_REL_CEF_ABSOLUTE`](#image_rel_cef_absolute)
- [`IMAGE_REL_CEF_ADDR32`](#image_rel_cef_addr32)
- [`IMAGE_REL_CEF_ADDR32NB`](#image_rel_cef_addr32nb)
- [`IMAGE_REL_CEF_ADDR64`](#image_rel_cef_addr64)
- [`IMAGE_REL_CEF_SECREL`](#image_rel_cef_secrel)
- [`IMAGE_REL_CEF_SECTION`](#image_rel_cef_section)
- [`IMAGE_REL_CEF_TOKEN`](#image_rel_cef_token)
- [`IMAGE_REL_EBC_ABSOLUTE`](#image_rel_ebc_absolute)
- [`IMAGE_REL_EBC_ADDR32NB`](#image_rel_ebc_addr32nb)
- [`IMAGE_REL_EBC_REL32`](#image_rel_ebc_rel32)
- [`IMAGE_REL_EBC_SECREL`](#image_rel_ebc_secrel)
- [`IMAGE_REL_EBC_SECTION`](#image_rel_ebc_section)
- [`IMAGE_REL_I386_ABSOLUTE`](#image_rel_i386_absolute)
- [`IMAGE_REL_I386_DIR16`](#image_rel_i386_dir16)
- [`IMAGE_REL_I386_DIR32`](#image_rel_i386_dir32)
- [`IMAGE_REL_I386_DIR32NB`](#image_rel_i386_dir32nb)
- [`IMAGE_REL_I386_REL16`](#image_rel_i386_rel16)
- [`IMAGE_REL_I386_REL32`](#image_rel_i386_rel32)
- [`IMAGE_REL_I386_SECREL`](#image_rel_i386_secrel)
- [`IMAGE_REL_I386_SECREL7`](#image_rel_i386_secrel7)
- [`IMAGE_REL_I386_SECTION`](#image_rel_i386_section)
- [`IMAGE_REL_I386_SEG12`](#image_rel_i386_seg12)
- [`IMAGE_REL_I386_TOKEN`](#image_rel_i386_token)
- [`IMAGE_REL_IA64_ABSOLUTE`](#image_rel_ia64_absolute)
- [`IMAGE_REL_IA64_ADDEND`](#image_rel_ia64_addend)
- [`IMAGE_REL_IA64_DIR32`](#image_rel_ia64_dir32)
- [`IMAGE_REL_IA64_DIR32NB`](#image_rel_ia64_dir32nb)
- [`IMAGE_REL_IA64_DIR64`](#image_rel_ia64_dir64)
- [`IMAGE_REL_IA64_GPREL22`](#image_rel_ia64_gprel22)
- [`IMAGE_REL_IA64_GPREL32`](#image_rel_ia64_gprel32)
- [`IMAGE_REL_IA64_IMM14`](#image_rel_ia64_imm14)
- [`IMAGE_REL_IA64_IMM22`](#image_rel_ia64_imm22)
- [`IMAGE_REL_IA64_IMM64`](#image_rel_ia64_imm64)
- [`IMAGE_REL_IA64_IMMGPREL64`](#image_rel_ia64_immgprel64)
- [`IMAGE_REL_IA64_LTOFF22`](#image_rel_ia64_ltoff22)
- [`IMAGE_REL_IA64_PCREL21B`](#image_rel_ia64_pcrel21b)
- [`IMAGE_REL_IA64_PCREL21F`](#image_rel_ia64_pcrel21f)
- [`IMAGE_REL_IA64_PCREL21M`](#image_rel_ia64_pcrel21m)
- [`IMAGE_REL_IA64_PCREL60B`](#image_rel_ia64_pcrel60b)
- [`IMAGE_REL_IA64_PCREL60F`](#image_rel_ia64_pcrel60f)
- [`IMAGE_REL_IA64_PCREL60I`](#image_rel_ia64_pcrel60i)
- [`IMAGE_REL_IA64_PCREL60M`](#image_rel_ia64_pcrel60m)
- [`IMAGE_REL_IA64_PCREL60X`](#image_rel_ia64_pcrel60x)
- [`IMAGE_REL_IA64_SECREL22`](#image_rel_ia64_secrel22)
- [`IMAGE_REL_IA64_SECREL32`](#image_rel_ia64_secrel32)
- [`IMAGE_REL_IA64_SECREL64I`](#image_rel_ia64_secrel64i)
- [`IMAGE_REL_IA64_SECTION`](#image_rel_ia64_section)
- [`IMAGE_REL_IA64_SREL14`](#image_rel_ia64_srel14)
- [`IMAGE_REL_IA64_SREL22`](#image_rel_ia64_srel22)
- [`IMAGE_REL_IA64_SREL32`](#image_rel_ia64_srel32)
- [`IMAGE_REL_IA64_TOKEN`](#image_rel_ia64_token)
- [`IMAGE_REL_IA64_UREL32`](#image_rel_ia64_urel32)
- [`IMAGE_REL_M32R_ABSOLUTE`](#image_rel_m32r_absolute)
- [`IMAGE_REL_M32R_ADDR24`](#image_rel_m32r_addr24)
- [`IMAGE_REL_M32R_ADDR32`](#image_rel_m32r_addr32)
- [`IMAGE_REL_M32R_ADDR32NB`](#image_rel_m32r_addr32nb)
- [`IMAGE_REL_M32R_GPREL16`](#image_rel_m32r_gprel16)
- [`IMAGE_REL_M32R_PAIR`](#image_rel_m32r_pair)
- [`IMAGE_REL_M32R_PCREL16`](#image_rel_m32r_pcrel16)
- [`IMAGE_REL_M32R_PCREL24`](#image_rel_m32r_pcrel24)
- [`IMAGE_REL_M32R_PCREL8`](#image_rel_m32r_pcrel8)
- [`IMAGE_REL_M32R_REFHALF`](#image_rel_m32r_refhalf)
- [`IMAGE_REL_M32R_REFHI`](#image_rel_m32r_refhi)
- [`IMAGE_REL_M32R_REFLO`](#image_rel_m32r_reflo)
- [`IMAGE_REL_M32R_SECREL32`](#image_rel_m32r_secrel32)
- [`IMAGE_REL_M32R_SECTION`](#image_rel_m32r_section)
- [`IMAGE_REL_M32R_TOKEN`](#image_rel_m32r_token)
- [`IMAGE_REL_MIPS_ABSOLUTE`](#image_rel_mips_absolute)
- [`IMAGE_REL_MIPS_GPREL`](#image_rel_mips_gprel)
- [`IMAGE_REL_MIPS_JMPADDR`](#image_rel_mips_jmpaddr)
- [`IMAGE_REL_MIPS_JMPADDR16`](#image_rel_mips_jmpaddr16)
- [`IMAGE_REL_MIPS_LITERAL`](#image_rel_mips_literal)
- [`IMAGE_REL_MIPS_PAIR`](#image_rel_mips_pair)
- [`IMAGE_REL_MIPS_REFHALF`](#image_rel_mips_refhalf)
- [`IMAGE_REL_MIPS_REFHI`](#image_rel_mips_refhi)
- [`IMAGE_REL_MIPS_REFLO`](#image_rel_mips_reflo)
- [`IMAGE_REL_MIPS_REFWORD`](#image_rel_mips_refword)
- [`IMAGE_REL_MIPS_REFWORDNB`](#image_rel_mips_refwordnb)
- [`IMAGE_REL_MIPS_SECREL`](#image_rel_mips_secrel)
- [`IMAGE_REL_MIPS_SECRELHI`](#image_rel_mips_secrelhi)
- [`IMAGE_REL_MIPS_SECRELLO`](#image_rel_mips_secrello)
- [`IMAGE_REL_MIPS_SECTION`](#image_rel_mips_section)
- [`IMAGE_REL_MIPS_TOKEN`](#image_rel_mips_token)
- [`IMAGE_REL_PPC_ABSOLUTE`](#image_rel_ppc_absolute)
- [`IMAGE_REL_PPC_ADDR14`](#image_rel_ppc_addr14)
- [`IMAGE_REL_PPC_ADDR16`](#image_rel_ppc_addr16)
- [`IMAGE_REL_PPC_ADDR24`](#image_rel_ppc_addr24)
- [`IMAGE_REL_PPC_ADDR32`](#image_rel_ppc_addr32)
- [`IMAGE_REL_PPC_ADDR32NB`](#image_rel_ppc_addr32nb)
- [`IMAGE_REL_PPC_ADDR64`](#image_rel_ppc_addr64)
- [`IMAGE_REL_PPC_BRNTAKEN`](#image_rel_ppc_brntaken)
- [`IMAGE_REL_PPC_BRTAKEN`](#image_rel_ppc_brtaken)
- [`IMAGE_REL_PPC_GPREL`](#image_rel_ppc_gprel)
- [`IMAGE_REL_PPC_IFGLUE`](#image_rel_ppc_ifglue)
- [`IMAGE_REL_PPC_IMGLUE`](#image_rel_ppc_imglue)
- [`IMAGE_REL_PPC_NEG`](#image_rel_ppc_neg)
- [`IMAGE_REL_PPC_PAIR`](#image_rel_ppc_pair)
- [`IMAGE_REL_PPC_REFHI`](#image_rel_ppc_refhi)
- [`IMAGE_REL_PPC_REFLO`](#image_rel_ppc_reflo)
- [`IMAGE_REL_PPC_REL14`](#image_rel_ppc_rel14)
- [`IMAGE_REL_PPC_REL24`](#image_rel_ppc_rel24)
- [`IMAGE_REL_PPC_SECREL`](#image_rel_ppc_secrel)
- [`IMAGE_REL_PPC_SECREL16`](#image_rel_ppc_secrel16)
- [`IMAGE_REL_PPC_SECRELHI`](#image_rel_ppc_secrelhi)
- [`IMAGE_REL_PPC_SECRELLO`](#image_rel_ppc_secrello)
- [`IMAGE_REL_PPC_SECTION`](#image_rel_ppc_section)
- [`IMAGE_REL_PPC_TOCDEFN`](#image_rel_ppc_tocdefn)
- [`IMAGE_REL_PPC_TOCREL14`](#image_rel_ppc_tocrel14)
- [`IMAGE_REL_PPC_TOCREL16`](#image_rel_ppc_tocrel16)
- [`IMAGE_REL_PPC_TOKEN`](#image_rel_ppc_token)
- [`IMAGE_REL_PPC_TYPEMASK`](#image_rel_ppc_typemask)
- [`IMAGE_REL_SH3_ABSOLUTE`](#image_rel_sh3_absolute)
- [`IMAGE_REL_SH3_DIRECT16`](#image_rel_sh3_direct16)
- [`IMAGE_REL_SH3_DIRECT32`](#image_rel_sh3_direct32)
- [`IMAGE_REL_SH3_DIRECT32_NB`](#image_rel_sh3_direct32_nb)
- [`IMAGE_REL_SH3_DIRECT4`](#image_rel_sh3_direct4)
- [`IMAGE_REL_SH3_DIRECT4_LONG`](#image_rel_sh3_direct4_long)
- [`IMAGE_REL_SH3_DIRECT4_WORD`](#image_rel_sh3_direct4_word)
- [`IMAGE_REL_SH3_DIRECT8`](#image_rel_sh3_direct8)
- [`IMAGE_REL_SH3_DIRECT8_LONG`](#image_rel_sh3_direct8_long)
- [`IMAGE_REL_SH3_DIRECT8_WORD`](#image_rel_sh3_direct8_word)
- [`IMAGE_REL_SH3_GPREL4_LONG`](#image_rel_sh3_gprel4_long)
- [`IMAGE_REL_SH3_PCREL12_WORD`](#image_rel_sh3_pcrel12_word)
- [`IMAGE_REL_SH3_PCREL8_LONG`](#image_rel_sh3_pcrel8_long)
- [`IMAGE_REL_SH3_PCREL8_WORD`](#image_rel_sh3_pcrel8_word)
- [`IMAGE_REL_SH3_SECREL`](#image_rel_sh3_secrel)
- [`IMAGE_REL_SH3_SECTION`](#image_rel_sh3_section)
- [`IMAGE_REL_SH3_SIZEOF_SECTION`](#image_rel_sh3_sizeof_section)
- [`IMAGE_REL_SH3_STARTOF_SECTION`](#image_rel_sh3_startof_section)
- [`IMAGE_REL_SH3_TOKEN`](#image_rel_sh3_token)
- [`IMAGE_REL_SHM_PAIR`](#image_rel_shm_pair)
- [`IMAGE_REL_SHM_PCRELPT`](#image_rel_shm_pcrelpt)
- [`IMAGE_REL_SHM_REFHALF`](#image_rel_shm_refhalf)
- [`IMAGE_REL_SHM_REFLO`](#image_rel_shm_reflo)
- [`IMAGE_REL_SHM_RELHALF`](#image_rel_shm_relhalf)
- [`IMAGE_REL_SHM_RELLO`](#image_rel_shm_rello)
- [`IMAGE_REL_SH_NOMODE`](#image_rel_sh_nomode)
- [`IMAGE_REL_THUMB_BLX23`](#image_rel_thumb_blx23)
- [`IMAGE_REL_THUMB_BRANCH20`](#image_rel_thumb_branch20)
- [`IMAGE_REL_THUMB_BRANCH24`](#image_rel_thumb_branch24)
- [`IMAGE_REL_THUMB_MOV32`](#image_rel_thumb_mov32)
- [`IMAGE_RESOURCE_DATA_IS_DIRECTORY`](#image_resource_data_is_directory)
- [`IMAGE_RESOURCE_NAME_IS_STRING`](#image_resource_name_is_string)
- [`IMAGE_ROM_OPTIONAL_HDR_MAGIC`](#image_rom_optional_hdr_magic)
- [`IMAGE_SCN_ALIGN_1024BYTES`](#image_scn_align_1024bytes)
- [`IMAGE_SCN_ALIGN_128BYTES`](#image_scn_align_128bytes)
- [`IMAGE_SCN_ALIGN_16BYTES`](#image_scn_align_16bytes)
- [`IMAGE_SCN_ALIGN_1BYTES`](#image_scn_align_1bytes)
- [`IMAGE_SCN_ALIGN_2048BYTES`](#image_scn_align_2048bytes)
- [`IMAGE_SCN_ALIGN_256BYTES`](#image_scn_align_256bytes)
- [`IMAGE_SCN_ALIGN_2BYTES`](#image_scn_align_2bytes)
- [`IMAGE_SCN_ALIGN_32BYTES`](#image_scn_align_32bytes)
- [`IMAGE_SCN_ALIGN_4096BYTES`](#image_scn_align_4096bytes)
- [`IMAGE_SCN_ALIGN_4BYTES`](#image_scn_align_4bytes)
- [`IMAGE_SCN_ALIGN_512BYTES`](#image_scn_align_512bytes)
- [`IMAGE_SCN_ALIGN_64BYTES`](#image_scn_align_64bytes)
- [`IMAGE_SCN_ALIGN_8192BYTES`](#image_scn_align_8192bytes)
- [`IMAGE_SCN_ALIGN_8BYTES`](#image_scn_align_8bytes)
- [`IMAGE_SCN_ALIGN_MASK`](#image_scn_align_mask)
- [`IMAGE_SCN_CNT_CODE`](#image_scn_cnt_code)
- [`IMAGE_SCN_CNT_INITIALIZED_DATA`](#image_scn_cnt_initialized_data)
- [`IMAGE_SCN_CNT_UNINITIALIZED_DATA`](#image_scn_cnt_uninitialized_data)
- [`IMAGE_SCN_GPREL`](#image_scn_gprel)
- [`IMAGE_SCN_LNK_COMDAT`](#image_scn_lnk_comdat)
- [`IMAGE_SCN_LNK_INFO`](#image_scn_lnk_info)
- [`IMAGE_SCN_LNK_NRELOC_OVFL`](#image_scn_lnk_nreloc_ovfl)
- [`IMAGE_SCN_LNK_OTHER`](#image_scn_lnk_other)
- [`IMAGE_SCN_LNK_REMOVE`](#image_scn_lnk_remove)
- [`IMAGE_SCN_MEM_16BIT`](#image_scn_mem_16bit)
- [`IMAGE_SCN_MEM_DISCARDABLE`](#image_scn_mem_discardable)
- [`IMAGE_SCN_MEM_EXECUTE`](#image_scn_mem_execute)
- [`IMAGE_SCN_MEM_FARDATA`](#image_scn_mem_fardata)
- [`IMAGE_SCN_MEM_LOCKED`](#image_scn_mem_locked)
- [`IMAGE_SCN_MEM_NOT_CACHED`](#image_scn_mem_not_cached)
- [`IMAGE_SCN_MEM_NOT_PAGED`](#image_scn_mem_not_paged)
- [`IMAGE_SCN_MEM_PRELOAD`](#image_scn_mem_preload)
- [`IMAGE_SCN_MEM_PURGEABLE`](#image_scn_mem_purgeable)
- [`IMAGE_SCN_MEM_READ`](#image_scn_mem_read)
- [`IMAGE_SCN_MEM_SHARED`](#image_scn_mem_shared)
- [`IMAGE_SCN_MEM_WRITE`](#image_scn_mem_write)
- [`IMAGE_SCN_NO_DEFER_SPEC_EXC`](#image_scn_no_defer_spec_exc)
- [`IMAGE_SCN_SCALE_INDEX`](#image_scn_scale_index)
- [`IMAGE_SCN_TYPE_NO_PAD`](#image_scn_type_no_pad)
- [`IMAGE_SEPARATE_DEBUG_FLAGS_MASK`](#image_separate_debug_flags_mask)
- [`IMAGE_SEPARATE_DEBUG_MISMATCH`](#image_separate_debug_mismatch)
- [`IMAGE_SEPARATE_DEBUG_SIGNATURE`](#image_separate_debug_signature)
- [`IMAGE_SIZEOF_ARCHIVE_MEMBER_HDR`](#image_sizeof_archive_member_hdr)
- [`IMAGE_SIZEOF_FILE_HEADER`](#image_sizeof_file_header)
- [`IMAGE_SIZEOF_SECTION_HEADER`](#image_sizeof_section_header)
- [`IMAGE_SIZEOF_SHORT_NAME`](#image_sizeof_short_name)
- [`IMAGE_SIZEOF_SYMBOL`](#image_sizeof_symbol)
- [`IMAGE_SUBSYSTEM_EFI_APPLICATION`](#image_subsystem_efi_application)
- [`IMAGE_SUBSYSTEM_EFI_BOOT_SERVICE_DRIVER`](#image_subsystem_efi_boot_service_driver)
- [`IMAGE_SUBSYSTEM_EFI_ROM`](#image_subsystem_efi_rom)
- [`IMAGE_SUBSYSTEM_EFI_RUNTIME_DRIVER`](#image_subsystem_efi_runtime_driver)
- [`IMAGE_SUBSYSTEM_NATIVE`](#image_subsystem_native)
- [`IMAGE_SUBSYSTEM_NATIVE_WINDOWS`](#image_subsystem_native_windows)
- [`IMAGE_SUBSYSTEM_OS2_CUI`](#image_subsystem_os2_cui)
- [`IMAGE_SUBSYSTEM_POSIX_CUI`](#image_subsystem_posix_cui)
- [`IMAGE_SUBSYSTEM_UNKNOWN`](#image_subsystem_unknown)
- [`IMAGE_SUBSYSTEM_WINDOWS_BOOT_APPLICATION`](#image_subsystem_windows_boot_application)
- [`IMAGE_SUBSYSTEM_WINDOWS_CE_GUI`](#image_subsystem_windows_ce_gui)
- [`IMAGE_SUBSYSTEM_WINDOWS_CUI`](#image_subsystem_windows_cui)
- [`IMAGE_SUBSYSTEM_WINDOWS_GUI`](#image_subsystem_windows_gui)
- [`IMAGE_SUBSYSTEM_XBOX`](#image_subsystem_xbox)
- [`IMAGE_SUBSYSTEM_XBOX_CODE_CATALOG`](#image_subsystem_xbox_code_catalog)
- [`IMAGE_SYM_ABSOLUTE`](#image_sym_absolute)
- [`IMAGE_SYM_CLASS_ARGUMENT`](#image_sym_class_argument)
- [`IMAGE_SYM_CLASS_AUTOMATIC`](#image_sym_class_automatic)
- [`IMAGE_SYM_CLASS_BIT_FIELD`](#image_sym_class_bit_field)
- [`IMAGE_SYM_CLASS_BLOCK`](#image_sym_class_block)
- [`IMAGE_SYM_CLASS_CLR_TOKEN`](#image_sym_class_clr_token)
- [`IMAGE_SYM_CLASS_END_OF_FUNCTION`](#image_sym_class_end_of_function)
- [`IMAGE_SYM_CLASS_END_OF_STRUCT`](#image_sym_class_end_of_struct)
- [`IMAGE_SYM_CLASS_ENUM_TAG`](#image_sym_class_enum_tag)
- [`IMAGE_SYM_CLASS_EXTERNAL`](#image_sym_class_external)
- [`IMAGE_SYM_CLASS_EXTERNAL_DEF`](#image_sym_class_external_def)
- [`IMAGE_SYM_CLASS_FAR_EXTERNAL`](#image_sym_class_far_external)
- [`IMAGE_SYM_CLASS_FILE`](#image_sym_class_file)
- [`IMAGE_SYM_CLASS_FUNCTION`](#image_sym_class_function)
- [`IMAGE_SYM_CLASS_LABEL`](#image_sym_class_label)
- [`IMAGE_SYM_CLASS_MEMBER_OF_ENUM`](#image_sym_class_member_of_enum)
- [`IMAGE_SYM_CLASS_MEMBER_OF_STRUCT`](#image_sym_class_member_of_struct)
- [`IMAGE_SYM_CLASS_MEMBER_OF_UNION`](#image_sym_class_member_of_union)
- [`IMAGE_SYM_CLASS_NULL`](#image_sym_class_null)
- [`IMAGE_SYM_CLASS_REGISTER`](#image_sym_class_register)
- [`IMAGE_SYM_CLASS_REGISTER_PARAM`](#image_sym_class_register_param)
- [`IMAGE_SYM_CLASS_SECTION`](#image_sym_class_section)
- [`IMAGE_SYM_CLASS_STATIC`](#image_sym_class_static)
- [`IMAGE_SYM_CLASS_STRUCT_TAG`](#image_sym_class_struct_tag)
- [`IMAGE_SYM_CLASS_TYPE_DEFINITION`](#image_sym_class_type_definition)
- [`IMAGE_SYM_CLASS_UNDEFINED_LABEL`](#image_sym_class_undefined_label)
- [`IMAGE_SYM_CLASS_UNDEFINED_STATIC`](#image_sym_class_undefined_static)
- [`IMAGE_SYM_CLASS_UNION_TAG`](#image_sym_class_union_tag)
- [`IMAGE_SYM_CLASS_WEAK_EXTERNAL`](#image_sym_class_weak_external)
- [`IMAGE_SYM_DEBUG`](#image_sym_debug)
- [`IMAGE_SYM_DTYPE_ARRAY`](#image_sym_dtype_array)
- [`IMAGE_SYM_DTYPE_FUNCTION`](#image_sym_dtype_function)
- [`IMAGE_SYM_DTYPE_NULL`](#image_sym_dtype_null)
- [`IMAGE_SYM_DTYPE_POINTER`](#image_sym_dtype_pointer)
- [`IMAGE_SYM_SECTION_MAX`](#image_sym_section_max)
- [`IMAGE_SYM_SECTION_MAX_EX`](#image_sym_section_max_ex)
- [`IMAGE_SYM_TYPE_BYTE`](#image_sym_type_byte)
- [`IMAGE_SYM_TYPE_CHAR`](#image_sym_type_char)
- [`IMAGE_SYM_TYPE_DOUBLE`](#image_sym_type_double)
- [`IMAGE_SYM_TYPE_DWORD`](#image_sym_type_dword)
- [`IMAGE_SYM_TYPE_ENUM`](#image_sym_type_enum)
- [`IMAGE_SYM_TYPE_FLOAT`](#image_sym_type_float)
- [`IMAGE_SYM_TYPE_INT`](#image_sym_type_int)
- [`IMAGE_SYM_TYPE_LONG`](#image_sym_type_long)
- [`IMAGE_SYM_TYPE_MOE`](#image_sym_type_moe)
- [`IMAGE_SYM_TYPE_NULL`](#image_sym_type_null)
- [`IMAGE_SYM_TYPE_PCODE`](#image_sym_type_pcode)
- [`IMAGE_SYM_TYPE_SHORT`](#image_sym_type_short)
- [`IMAGE_SYM_TYPE_STRUCT`](#image_sym_type_struct)
- [`IMAGE_SYM_TYPE_UINT`](#image_sym_type_uint)
- [`IMAGE_SYM_TYPE_UNION`](#image_sym_type_union)
- [`IMAGE_SYM_TYPE_VOID`](#image_sym_type_void)
- [`IMAGE_SYM_TYPE_WORD`](#image_sym_type_word)
- [`IMAGE_SYM_UNDEFINED`](#image_sym_undefined)
- [`IMAGE_VXD_SIGNATURE`](#image_vxd_signature)
- [`IMAGE_WEAK_EXTERN_SEARCH_ALIAS`](#image_weak_extern_search_alias)
- [`IMAGE_WEAK_EXTERN_SEARCH_LIBRARY`](#image_weak_extern_search_library)
- [`IMAGE_WEAK_EXTERN_SEARCH_NOLIBRARY`](#image_weak_extern_search_nolibrary)
- [`IMPORT_OBJECT_CODE`](#import_object_code)
- [`IMPORT_OBJECT_CONST`](#import_object_const)
- [`IMPORT_OBJECT_DATA`](#import_object_data)
- [`IMPORT_OBJECT_HDR_SIG2`](#import_object_hdr_sig2)
- [`IMPORT_OBJECT_NAME`](#import_object_name)
- [`IMPORT_OBJECT_NAME_EXPORTAS`](#import_object_name_exportas)
- [`IMPORT_OBJECT_NAME_NO_PREFIX`](#import_object_name_no_prefix)
- [`IMPORT_OBJECT_NAME_UNDECORATE`](#import_object_name_undecorate)
- [`IMPORT_OBJECT_ORDINAL`](#import_object_ordinal)
- [`INHERITED_ACE`](#inherited_ace)
- [`INHERIT_ONLY_ACE`](#inherit_only_ace)
- [`INITIAL_FPCSR`](#initial_fpcsr)
- [`INITIAL_MXCSR`](#initial_mxcsr)
- [`IO_COMPLETION_ALL_ACCESS`](#io_completion_all_access)
- [`IO_COMPLETION_MODIFY_STATE`](#io_completion_modify_state)
- [`IO_QOS_MAX_RESERVATION`](#io_qos_max_reservation)
- [`IO_REPARSE_TAG_APPEXECLINK`](#io_reparse_tag_appexeclink)
- [`IO_REPARSE_TAG_CLOUD`](#io_reparse_tag_cloud)
- [`IO_REPARSE_TAG_CLOUD_ON_DEMAND`](#io_reparse_tag_cloud_on_demand)
- [`IO_REPARSE_TAG_CLOUD_ROOT`](#io_reparse_tag_cloud_root)
- [`IO_REPARSE_TAG_CLOUD_ROOT_ON_DEMAND`](#io_reparse_tag_cloud_root_on_demand)
- [`IO_REPARSE_TAG_CSV`](#io_reparse_tag_csv)
- [`IO_REPARSE_TAG_DEDUP`](#io_reparse_tag_dedup)
- [`IO_REPARSE_TAG_DFS`](#io_reparse_tag_dfs)
- [`IO_REPARSE_TAG_DFSR`](#io_reparse_tag_dfsr)
- [`IO_REPARSE_TAG_FILE_PLACEHOLDER`](#io_reparse_tag_file_placeholder)
- [`IO_REPARSE_TAG_GLOBAL_REPARSE`](#io_reparse_tag_global_reparse)
- [`IO_REPARSE_TAG_GVFS`](#io_reparse_tag_gvfs)
- [`IO_REPARSE_TAG_GVFS_TOMBSTONE`](#io_reparse_tag_gvfs_tombstone)
- [`IO_REPARSE_TAG_HSM`](#io_reparse_tag_hsm)
- [`IO_REPARSE_TAG_HSM2`](#io_reparse_tag_hsm2)
- [`IO_REPARSE_TAG_MOUNT_POINT`](#io_reparse_tag_mount_point)
- [`IO_REPARSE_TAG_NFS`](#io_reparse_tag_nfs)
- [`IO_REPARSE_TAG_ONEDRIVE`](#io_reparse_tag_onedrive)
- [`IO_REPARSE_TAG_RESERVED_ONE`](#io_reparse_tag_reserved_one)
- [`IO_REPARSE_TAG_RESERVED_RANGE`](#io_reparse_tag_reserved_range)
- [`IO_REPARSE_TAG_RESERVED_TWO`](#io_reparse_tag_reserved_two)
- [`IO_REPARSE_TAG_RESERVED_ZERO`](#io_reparse_tag_reserved_zero)
- [`IO_REPARSE_TAG_SIS`](#io_reparse_tag_sis)
- [`IO_REPARSE_TAG_SYMLINK`](#io_reparse_tag_symlink)
- [`IO_REPARSE_TAG_UNHANDLED`](#io_reparse_tag_unhandled)
- [`IO_REPARSE_TAG_WCI`](#io_reparse_tag_wci)
- [`IO_REPARSE_TAG_WCI_TOMBSTONE`](#io_reparse_tag_wci_tombstone)
- [`IO_REPARSE_TAG_WIM`](#io_reparse_tag_wim)
- [`IO_REPARSE_TAG_WOF`](#io_reparse_tag_wof)
- [`IS_TEXT_UNICODE_ASCII16`](#is_text_unicode_ascii16)
- [`IS_TEXT_UNICODE_CONTROLS`](#is_text_unicode_controls)
- [`IS_TEXT_UNICODE_DBCS_LEADBYTE`](#is_text_unicode_dbcs_leadbyte)
- [`IS_TEXT_UNICODE_ILLEGAL_CHARS`](#is_text_unicode_illegal_chars)
- [`IS_TEXT_UNICODE_NOT_ASCII_MASK`](#is_text_unicode_not_ascii_mask)
- [`IS_TEXT_UNICODE_NOT_UNICODE_MASK`](#is_text_unicode_not_unicode_mask)
- [`IS_TEXT_UNICODE_NULL_BYTES`](#is_text_unicode_null_bytes)
- [`IS_TEXT_UNICODE_ODD_LENGTH`](#is_text_unicode_odd_length)
- [`IS_TEXT_UNICODE_REVERSE_ASCII16`](#is_text_unicode_reverse_ascii16)
- [`IS_TEXT_UNICODE_REVERSE_CONTROLS`](#is_text_unicode_reverse_controls)
- [`IS_TEXT_UNICODE_REVERSE_MASK`](#is_text_unicode_reverse_mask)
- [`IS_TEXT_UNICODE_REVERSE_SIGNATURE`](#is_text_unicode_reverse_signature)
- [`IS_TEXT_UNICODE_REVERSE_STATISTICS`](#is_text_unicode_reverse_statistics)
- [`IS_TEXT_UNICODE_SIGNATURE`](#is_text_unicode_signature)
- [`IS_TEXT_UNICODE_STATISTICS`](#is_text_unicode_statistics)
- [`IS_TEXT_UNICODE_UNICODE_MASK`](#is_text_unicode_unicode_mask)
- [`IUSER_LUID`](#iuser_luid)
- [`IdleResiliency`](#idleresiliency)
- [`IgnoreError`](#ignoreerror)
- [`JOBOBJECT_IO_ATTRIBUTION_CONTROL_DISABLE`](#jobobject_io_attribution_control_disable)
- [`JOBOBJECT_IO_ATTRIBUTION_CONTROL_ENABLE`](#jobobject_io_attribution_control_enable)
- [`JOBOBJECT_IO_ATTRIBUTION_CONTROL_VALID_FLAGS`](#jobobject_io_attribution_control_valid_flags)
- [`JOB_OBJECT_ALL_ACCESS`](#job_object_all_access)
- [`JOB_OBJECT_ASSIGN_PROCESS`](#job_object_assign_process)
- [`JOB_OBJECT_BASIC_LIMIT_VALID_FLAGS`](#job_object_basic_limit_valid_flags)
- [`JOB_OBJECT_CPU_RATE_CONTROL_ENABLE`](#job_object_cpu_rate_control_enable)
- [`JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP`](#job_object_cpu_rate_control_hard_cap)
- [`JOB_OBJECT_CPU_RATE_CONTROL_MIN_MAX_RATE`](#job_object_cpu_rate_control_min_max_rate)
- [`JOB_OBJECT_CPU_RATE_CONTROL_NOTIFY`](#job_object_cpu_rate_control_notify)
- [`JOB_OBJECT_CPU_RATE_CONTROL_VALID_FLAGS`](#job_object_cpu_rate_control_valid_flags)
- [`JOB_OBJECT_CPU_RATE_CONTROL_WEIGHT_BASED`](#job_object_cpu_rate_control_weight_based)
- [`JOB_OBJECT_EXTENDED_LIMIT_VALID_FLAGS`](#job_object_extended_limit_valid_flags)
- [`JOB_OBJECT_IMPERSONATE`](#job_object_impersonate)
- [`JOB_OBJECT_IO_RATE_CONTROL_ENABLE`](#job_object_io_rate_control_enable)
- [`JOB_OBJECT_IO_RATE_CONTROL_STANDALONE_VOLUME`](#job_object_io_rate_control_standalone_volume)
- [`JOB_OBJECT_IO_RATE_CONTROL_VALID_FLAGS`](#job_object_io_rate_control_valid_flags)
- [`JOB_OBJECT_LIMIT_ACTIVE_PROCESS`](#job_object_limit_active_process)
- [`JOB_OBJECT_LIMIT_AFFINITY`](#job_object_limit_affinity)
- [`JOB_OBJECT_LIMIT_BREAKAWAY_OK`](#job_object_limit_breakaway_ok)
- [`JOB_OBJECT_LIMIT_CPU_RATE_CONTROL`](#job_object_limit_cpu_rate_control)
- [`JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`](#job_object_limit_die_on_unhandled_exception)
- [`JOB_OBJECT_LIMIT_IO_RATE_CONTROL`](#job_object_limit_io_rate_control)
- [`JOB_OBJECT_LIMIT_JOB_MEMORY`](#job_object_limit_job_memory)
- [`JOB_OBJECT_LIMIT_JOB_MEMORY_HIGH`](#job_object_limit_job_memory_high)
- [`JOB_OBJECT_LIMIT_JOB_MEMORY_LOW`](#job_object_limit_job_memory_low)
- [`JOB_OBJECT_LIMIT_JOB_READ_BYTES`](#job_object_limit_job_read_bytes)
- [`JOB_OBJECT_LIMIT_JOB_TIME`](#job_object_limit_job_time)
- [`JOB_OBJECT_LIMIT_JOB_WRITE_BYTES`](#job_object_limit_job_write_bytes)
- [`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`](#job_object_limit_kill_on_job_close)
- [`JOB_OBJECT_LIMIT_NET_RATE_CONTROL`](#job_object_limit_net_rate_control)
- [`JOB_OBJECT_LIMIT_PRESERVE_JOB_TIME`](#job_object_limit_preserve_job_time)
- [`JOB_OBJECT_LIMIT_PRIORITY_CLASS`](#job_object_limit_priority_class)
- [`JOB_OBJECT_LIMIT_PROCESS_MEMORY`](#job_object_limit_process_memory)
- [`JOB_OBJECT_LIMIT_PROCESS_TIME`](#job_object_limit_process_time)
- [`JOB_OBJECT_LIMIT_RATE_CONTROL`](#job_object_limit_rate_control)
- [`JOB_OBJECT_LIMIT_SCHEDULING_CLASS`](#job_object_limit_scheduling_class)
- [`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`](#job_object_limit_silent_breakaway_ok)
- [`JOB_OBJECT_LIMIT_SUBSET_AFFINITY`](#job_object_limit_subset_affinity)
- [`JOB_OBJECT_LIMIT_VALID_FLAGS`](#job_object_limit_valid_flags)
- [`JOB_OBJECT_LIMIT_WORKINGSET`](#job_object_limit_workingset)
- [`JOB_OBJECT_MSG_ABNORMAL_EXIT_PROCESS`](#job_object_msg_abnormal_exit_process)
- [`JOB_OBJECT_MSG_ACTIVE_PROCESS_LIMIT`](#job_object_msg_active_process_limit)
- [`JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO`](#job_object_msg_active_process_zero)
- [`JOB_OBJECT_MSG_END_OF_JOB_TIME`](#job_object_msg_end_of_job_time)
- [`JOB_OBJECT_MSG_END_OF_PROCESS_TIME`](#job_object_msg_end_of_process_time)
- [`JOB_OBJECT_MSG_EXIT_PROCESS`](#job_object_msg_exit_process)
- [`JOB_OBJECT_MSG_JOB_CYCLE_TIME_LIMIT`](#job_object_msg_job_cycle_time_limit)
- [`JOB_OBJECT_MSG_JOB_MEMORY_LIMIT`](#job_object_msg_job_memory_limit)
- [`JOB_OBJECT_MSG_MAXIMUM`](#job_object_msg_maximum)
- [`JOB_OBJECT_MSG_MINIMUM`](#job_object_msg_minimum)
- [`JOB_OBJECT_MSG_NEW_PROCESS`](#job_object_msg_new_process)
- [`JOB_OBJECT_MSG_NOTIFICATION_LIMIT`](#job_object_msg_notification_limit)
- [`JOB_OBJECT_MSG_PROCESS_MEMORY_LIMIT`](#job_object_msg_process_memory_limit)
- [`JOB_OBJECT_MSG_SILO_TERMINATED`](#job_object_msg_silo_terminated)
- [`JOB_OBJECT_NET_RATE_CONTROL_DSCP_TAG`](#job_object_net_rate_control_dscp_tag)
- [`JOB_OBJECT_NET_RATE_CONTROL_ENABLE`](#job_object_net_rate_control_enable)
- [`JOB_OBJECT_NET_RATE_CONTROL_MAX_BANDWIDTH`](#job_object_net_rate_control_max_bandwidth)
- [`JOB_OBJECT_NET_RATE_CONTROL_MAX_DSCP_TAG`](#job_object_net_rate_control_max_dscp_tag)
- [`JOB_OBJECT_NET_RATE_CONTROL_VALID_FLAGS`](#job_object_net_rate_control_valid_flags)
- [`JOB_OBJECT_NOTIFICATION_LIMIT_VALID_FLAGS`](#job_object_notification_limit_valid_flags)
- [`JOB_OBJECT_POST_AT_END_OF_JOB`](#job_object_post_at_end_of_job)
- [`JOB_OBJECT_QUERY`](#job_object_query)
- [`JOB_OBJECT_SECURITY_FILTER_TOKENS`](#job_object_security_filter_tokens)
- [`JOB_OBJECT_SECURITY_NO_ADMIN`](#job_object_security_no_admin)
- [`JOB_OBJECT_SECURITY_ONLY_TOKEN`](#job_object_security_only_token)
- [`JOB_OBJECT_SECURITY_RESTRICTED_TOKEN`](#job_object_security_restricted_token)
- [`JOB_OBJECT_SECURITY_VALID_FLAGS`](#job_object_security_valid_flags)
- [`JOB_OBJECT_SET_ATTRIBUTES`](#job_object_set_attributes)
- [`JOB_OBJECT_SET_SECURITY_ATTRIBUTES`](#job_object_set_security_attributes)
- [`JOB_OBJECT_TERMINATE`](#job_object_terminate)
- [`JOB_OBJECT_TERMINATE_AT_END_OF_JOB`](#job_object_terminate_at_end_of_job)
- [`JOB_OBJECT_UILIMIT_ALL`](#job_object_uilimit_all)
- [`JOB_OBJECT_UILIMIT_DESKTOP`](#job_object_uilimit_desktop)
- [`JOB_OBJECT_UILIMIT_DISPLAYSETTINGS`](#job_object_uilimit_displaysettings)
- [`JOB_OBJECT_UILIMIT_EXITWINDOWS`](#job_object_uilimit_exitwindows)
- [`JOB_OBJECT_UILIMIT_GLOBALATOMS`](#job_object_uilimit_globalatoms)
- [`JOB_OBJECT_UILIMIT_HANDLES`](#job_object_uilimit_handles)
- [`JOB_OBJECT_UILIMIT_NONE`](#job_object_uilimit_none)
- [`JOB_OBJECT_UILIMIT_READCLIPBOARD`](#job_object_uilimit_readclipboard)
- [`JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS`](#job_object_uilimit_systemparameters)
- [`JOB_OBJECT_UILIMIT_WRITECLIPBOARD`](#job_object_uilimit_writeclipboard)
- [`JOB_OBJECT_UI_VALID_FLAGS`](#job_object_ui_valid_flags)
- [`JOB_OBJECT_VALID_COMPLETION_FILTER`](#job_object_valid_completion_filter)
- [`JobObjectAssociateCompletionPortInformation`](#jobobjectassociatecompletionportinformation)
- [`JobObjectBasicAccountingInformation`](#jobobjectbasicaccountinginformation)
- [`JobObjectBasicAndIoAccountingInformation`](#jobobjectbasicandioaccountinginformation)
- [`JobObjectBasicLimitInformation`](#jobobjectbasiclimitinformation)
- [`JobObjectBasicProcessIdList`](#jobobjectbasicprocessidlist)
- [`JobObjectBasicUIRestrictions`](#jobobjectbasicuirestrictions)
- [`JobObjectCompletionCounter`](#jobobjectcompletioncounter)
- [`JobObjectCompletionFilter`](#jobobjectcompletionfilter)
- [`JobObjectCpuRateControlInformation`](#jobobjectcpuratecontrolinformation)
- [`JobObjectCreateSilo`](#jobobjectcreatesilo)
- [`JobObjectEndOfJobTimeInformation`](#jobobjectendofjobtimeinformation)
- [`JobObjectExtendedLimitInformation`](#jobobjectextendedlimitinformation)
- [`JobObjectGroupInformation`](#jobobjectgroupinformation)
- [`JobObjectGroupInformationEx`](#jobobjectgroupinformationex)
- [`JobObjectJobSetInformation`](#jobobjectjobsetinformation)
- [`JobObjectLimitViolationInformation`](#jobobjectlimitviolationinformation)
- [`JobObjectLimitViolationInformation2`](#jobobjectlimitviolationinformation2)
- [`JobObjectNetRateControlInformation`](#jobobjectnetratecontrolinformation)
- [`JobObjectNotificationLimitInformation`](#jobobjectnotificationlimitinformation)
- [`JobObjectNotificationLimitInformation2`](#jobobjectnotificationlimitinformation2)
- [`JobObjectReserved10Information`](#jobobjectreserved10information)
- [`JobObjectReserved11Information`](#jobobjectreserved11information)
- [`JobObjectReserved12Information`](#jobobjectreserved12information)
- [`JobObjectReserved13Information`](#jobobjectreserved13information)
- [`JobObjectReserved14Information`](#jobobjectreserved14information)
- [`JobObjectReserved15Information`](#jobobjectreserved15information)
- [`JobObjectReserved16Information`](#jobobjectreserved16information)
- [`JobObjectReserved17Information`](#jobobjectreserved17information)
- [`JobObjectReserved18Information`](#jobobjectreserved18information)
- [`JobObjectReserved19Information`](#jobobjectreserved19information)
- [`JobObjectReserved1Information`](#jobobjectreserved1information)
- [`JobObjectReserved20Information`](#jobobjectreserved20information)
- [`JobObjectReserved21Information`](#jobobjectreserved21information)
- [`JobObjectReserved22Information`](#jobobjectreserved22information)
- [`JobObjectReserved23Information`](#jobobjectreserved23information)
- [`JobObjectReserved24Information`](#jobobjectreserved24information)
- [`JobObjectReserved25Information`](#jobobjectreserved25information)
- [`JobObjectReserved2Information`](#jobobjectreserved2information)
- [`JobObjectReserved3Information`](#jobobjectreserved3information)
- [`JobObjectReserved4Information`](#jobobjectreserved4information)
- [`JobObjectReserved5Information`](#jobobjectreserved5information)
- [`JobObjectReserved6Information`](#jobobjectreserved6information)
- [`JobObjectReserved7Information`](#jobobjectreserved7information)
- [`JobObjectReserved8Information`](#jobobjectreserved8information)
- [`JobObjectReserved9Information`](#jobobjectreserved9information)
- [`JobObjectSecurityLimitInformation`](#jobobjectsecuritylimitinformation)
- [`JobObjectSiloBasicInformation`](#jobobjectsilobasicinformation)
- [`KEY_ALL_ACCESS`](#key_all_access)
- [`KEY_CREATE_LINK`](#key_create_link)
- [`KEY_CREATE_SUB_KEY`](#key_create_sub_key)
- [`KEY_ENUMERATE_SUB_KEYS`](#key_enumerate_sub_keys)
- [`KEY_EXECUTE`](#key_execute)
- [`KEY_NOTIFY`](#key_notify)
- [`KEY_QUERY_VALUE`](#key_query_value)
- [`KEY_READ`](#key_read)
- [`KEY_SET_VALUE`](#key_set_value)
- [`KEY_WOW64_32KEY`](#key_wow64_32key)
- [`KEY_WOW64_64KEY`](#key_wow64_64key)
- [`KEY_WOW64_RES`](#key_wow64_res)
- [`KEY_WRITE`](#key_write)
- [`KTMOBJECT_ENLISTMENT`](#ktmobject_enlistment)
- [`KTMOBJECT_INVALID`](#ktmobject_invalid)
- [`KTMOBJECT_RESOURCE_MANAGER`](#ktmobject_resource_manager)
- [`KTMOBJECT_TRANSACTION`](#ktmobject_transaction)
- [`KTMOBJECT_TRANSACTION_MANAGER`](#ktmobject_transaction_manager)
- [`LABEL_SECURITY_INFORMATION`](#label_security_information)
- [`LANG_AFRIKAANS`](#lang_afrikaans)
- [`LANG_ALBANIAN`](#lang_albanian)
- [`LANG_ALSATIAN`](#lang_alsatian)
- [`LANG_AMHARIC`](#lang_amharic)
- [`LANG_ARABIC`](#lang_arabic)
- [`LANG_ARMENIAN`](#lang_armenian)
- [`LANG_ASSAMESE`](#lang_assamese)
- [`LANG_AZERBAIJANI`](#lang_azerbaijani)
- [`LANG_AZERI`](#lang_azeri)
- [`LANG_BANGLA`](#lang_bangla)
- [`LANG_BASHKIR`](#lang_bashkir)
- [`LANG_BASQUE`](#lang_basque)
- [`LANG_BELARUSIAN`](#lang_belarusian)
- [`LANG_BENGALI`](#lang_bengali)
- [`LANG_BOSNIAN`](#lang_bosnian)
- [`LANG_BOSNIAN_NEUTRAL`](#lang_bosnian_neutral)
- [`LANG_BRETON`](#lang_breton)
- [`LANG_BULGARIAN`](#lang_bulgarian)
- [`LANG_CATALAN`](#lang_catalan)
- [`LANG_CENTRAL_KURDISH`](#lang_central_kurdish)
- [`LANG_CHEROKEE`](#lang_cherokee)
- [`LANG_CHINESE`](#lang_chinese)
- [`LANG_CHINESE_SIMPLIFIED`](#lang_chinese_simplified)
- [`LANG_CHINESE_TRADITIONAL`](#lang_chinese_traditional)
- [`LANG_CORSICAN`](#lang_corsican)
- [`LANG_CROATIAN`](#lang_croatian)
- [`LANG_CZECH`](#lang_czech)
- [`LANG_DANISH`](#lang_danish)
- [`LANG_DARI`](#lang_dari)
- [`LANG_DIVEHI`](#lang_divehi)
- [`LANG_DUTCH`](#lang_dutch)
- [`LANG_ENGLISH`](#lang_english)
- [`LANG_ESTONIAN`](#lang_estonian)
- [`LANG_FAEROESE`](#lang_faeroese)
- [`LANG_FARSI`](#lang_farsi)
- [`LANG_FILIPINO`](#lang_filipino)
- [`LANG_FINNISH`](#lang_finnish)
- [`LANG_FRENCH`](#lang_french)
- [`LANG_FRISIAN`](#lang_frisian)
- [`LANG_FULAH`](#lang_fulah)
- [`LANG_GALICIAN`](#lang_galician)
- [`LANG_GEORGIAN`](#lang_georgian)
- [`LANG_GERMAN`](#lang_german)
- [`LANG_GREEK`](#lang_greek)
- [`LANG_GREENLANDIC`](#lang_greenlandic)
- [`LANG_GUJARATI`](#lang_gujarati)
- [`LANG_HAUSA`](#lang_hausa)
- [`LANG_HAWAIIAN`](#lang_hawaiian)
- [`LANG_HEBREW`](#lang_hebrew)
- [`LANG_HINDI`](#lang_hindi)
- [`LANG_HUNGARIAN`](#lang_hungarian)
- [`LANG_ICELANDIC`](#lang_icelandic)
- [`LANG_IGBO`](#lang_igbo)
- [`LANG_INDONESIAN`](#lang_indonesian)
- [`LANG_INUKTITUT`](#lang_inuktitut)
- [`LANG_INVARIANT`](#lang_invariant)
- [`LANG_IRISH`](#lang_irish)
- [`LANG_ITALIAN`](#lang_italian)
- [`LANG_JAPANESE`](#lang_japanese)
- [`LANG_KANNADA`](#lang_kannada)
- [`LANG_KASHMIRI`](#lang_kashmiri)
- [`LANG_KAZAK`](#lang_kazak)
- [`LANG_KHMER`](#lang_khmer)
- [`LANG_KICHE`](#lang_kiche)
- [`LANG_KINYARWANDA`](#lang_kinyarwanda)
- [`LANG_KONKANI`](#lang_konkani)
- [`LANG_KOREAN`](#lang_korean)
- [`LANG_KYRGYZ`](#lang_kyrgyz)
- [`LANG_LAO`](#lang_lao)
- [`LANG_LATVIAN`](#lang_latvian)
- [`LANG_LITHUANIAN`](#lang_lithuanian)
- [`LANG_LOWER_SORBIAN`](#lang_lower_sorbian)
- [`LANG_LUXEMBOURGISH`](#lang_luxembourgish)
- [`LANG_MACEDONIAN`](#lang_macedonian)
- [`LANG_MALAY`](#lang_malay)
- [`LANG_MALAYALAM`](#lang_malayalam)
- [`LANG_MALTESE`](#lang_maltese)
- [`LANG_MANIPURI`](#lang_manipuri)
- [`LANG_MAORI`](#lang_maori)
- [`LANG_MAPUDUNGUN`](#lang_mapudungun)
- [`LANG_MARATHI`](#lang_marathi)
- [`LANG_MOHAWK`](#lang_mohawk)
- [`LANG_MONGOLIAN`](#lang_mongolian)
- [`LANG_NEPALI`](#lang_nepali)
- [`LANG_NEUTRAL`](#lang_neutral)
- [`LANG_NORWEGIAN`](#lang_norwegian)
- [`LANG_OCCITAN`](#lang_occitan)
- [`LANG_ODIA`](#lang_odia)
- [`LANG_ORIYA`](#lang_oriya)
- [`LANG_PASHTO`](#lang_pashto)
- [`LANG_PERSIAN`](#lang_persian)
- [`LANG_POLISH`](#lang_polish)
- [`LANG_PORTUGUESE`](#lang_portuguese)
- [`LANG_PULAR`](#lang_pular)
- [`LANG_PUNJABI`](#lang_punjabi)
- [`LANG_QUECHUA`](#lang_quechua)
- [`LANG_ROMANIAN`](#lang_romanian)
- [`LANG_ROMANSH`](#lang_romansh)
- [`LANG_RUSSIAN`](#lang_russian)
- [`LANG_SAKHA`](#lang_sakha)
- [`LANG_SAMI`](#lang_sami)
- [`LANG_SANSKRIT`](#lang_sanskrit)
- [`LANG_SCOTTISH_GAELIC`](#lang_scottish_gaelic)
- [`LANG_SERBIAN`](#lang_serbian)
- [`LANG_SERBIAN_NEUTRAL`](#lang_serbian_neutral)
- [`LANG_SINDHI`](#lang_sindhi)
- [`LANG_SINHALESE`](#lang_sinhalese)
- [`LANG_SLOVAK`](#lang_slovak)
- [`LANG_SLOVENIAN`](#lang_slovenian)
- [`LANG_SOTHO`](#lang_sotho)
- [`LANG_SPANISH`](#lang_spanish)
- [`LANG_SWAHILI`](#lang_swahili)
- [`LANG_SWEDISH`](#lang_swedish)
- [`LANG_SYRIAC`](#lang_syriac)
- [`LANG_SYSTEM_DEFAULT`](#lang_system_default)
- [`LANG_TAJIK`](#lang_tajik)
- [`LANG_TAMAZIGHT`](#lang_tamazight)
- [`LANG_TAMIL`](#lang_tamil)
- [`LANG_TATAR`](#lang_tatar)
- [`LANG_TELUGU`](#lang_telugu)
- [`LANG_THAI`](#lang_thai)
- [`LANG_TIBETAN`](#lang_tibetan)
- [`LANG_TIGRIGNA`](#lang_tigrigna)
- [`LANG_TIGRINYA`](#lang_tigrinya)
- [`LANG_TSWANA`](#lang_tswana)
- [`LANG_TURKISH`](#lang_turkish)
- [`LANG_TURKMEN`](#lang_turkmen)
- [`LANG_UIGHUR`](#lang_uighur)
- [`LANG_UKRAINIAN`](#lang_ukrainian)
- [`LANG_UPPER_SORBIAN`](#lang_upper_sorbian)
- [`LANG_URDU`](#lang_urdu)
- [`LANG_USER_DEFAULT`](#lang_user_default)
- [`LANG_UZBEK`](#lang_uzbek)
- [`LANG_VALENCIAN`](#lang_valencian)
- [`LANG_VIETNAMESE`](#lang_vietnamese)
- [`LANG_WELSH`](#lang_welsh)
- [`LANG_WOLOF`](#lang_wolof)
- [`LANG_XHOSA`](#lang_xhosa)
- [`LANG_YAKUT`](#lang_yakut)
- [`LANG_YI`](#lang_yi)
- [`LANG_YORUBA`](#lang_yoruba)
- [`LANG_ZULU`](#lang_zulu)
- [`LOCALE_CUSTOM_DEFAULT`](#locale_custom_default)
- [`LOCALE_CUSTOM_UI_DEFAULT`](#locale_custom_ui_default)
- [`LOCALE_CUSTOM_UNSPECIFIED`](#locale_custom_unspecified)
- [`LOCALE_INVARIANT`](#locale_invariant)
- [`LOCALE_NAME_MAX_LENGTH`](#locale_name_max_length)
- [`LOCALE_NEUTRAL`](#locale_neutral)
- [`LOCALE_SYSTEM_DEFAULT`](#locale_system_default)
- [`LOCALE_TRANSIENT_KEYBOARD1`](#locale_transient_keyboard1)
- [`LOCALE_TRANSIENT_KEYBOARD2`](#locale_transient_keyboard2)
- [`LOCALE_TRANSIENT_KEYBOARD3`](#locale_transient_keyboard3)
- [`LOCALE_TRANSIENT_KEYBOARD4`](#locale_transient_keyboard4)
- [`LOCALE_UNASSIGNED_LCID`](#locale_unassigned_lcid)
- [`LOCALE_USER_DEFAULT`](#locale_user_default)
- [`LOCALSERVICE_LUID`](#localservice_luid)
- [`LTP_PC_SMT`](#ltp_pc_smt)
- [`LT_DONT_CARE`](#lt_dont_care)
- [`LT_LOWEST_LATENCY`](#lt_lowest_latency)
- [`LUA_TOKEN`](#lua_token)
- [`LastResumePerformance`](#lastresumeperformance)
- [`LastSleepTime`](#lastsleeptime)
- [`LastWakeTime`](#lastwaketime)
- [`LogicalProcessorIdling`](#logicalprocessoridling)
- [`MAILSLOT_NO_MESSAGE`](#mailslot_no_message)
- [`MAILSLOT_WAIT_FOREVER`](#mailslot_wait_forever)
- [`MAXBYTE`](#maxbyte)
- [`MAXCHAR`](#maxchar)
- [`MAXDWORD`](#maxdword)
- [`MAXIMUM_ALLOWED`](#maximum_allowed)
- [`MAXIMUM_PROCESSORS`](#maximum_processors)
- [`MAXIMUM_PROC_PER_GROUP`](#maximum_proc_per_group)
- [`MAXIMUM_REPARSE_DATA_BUFFER_SIZE`](#maximum_reparse_data_buffer_size)
- [`MAXIMUM_SUSPEND_COUNT`](#maximum_suspend_count)
- [`MAXIMUM_WAIT_OBJECTS`](#maximum_wait_objects)
- [`MAXIMUM_XSTATE_FEATURES`](#maximum_xstate_features)
- [`MAXLOGICALLOGNAMESIZE`](#maxlogicallognamesize)
- [`MAXLONG`](#maxlong)
- [`MAXLONGLONG`](#maxlonglong)
- [`MAXSHORT`](#maxshort)
- [`MAXWORD`](#maxword)
- [`MAX_ACL_REVISION`](#max_acl_revision)
- [`MAX_CLASS_NAME`](#max_class_name)
- [`MAX_HW_COUNTERS`](#max_hw_counters)
- [`MAX_NATURAL_ALIGNMENT`](#max_natural_alignment)
- [`MAX_PACKAGE_NAME`](#max_package_name)
- [`MAX_UCSCHAR`](#max_ucschar)
- [`MEMORY_ALLOCATION_ALIGNMENT`](#memory_allocation_alignment)
- [`MEMORY_PARTITION_ALL_ACCESS`](#memory_partition_all_access)
- [`MEMORY_PARTITION_MODIFY_ACCESS`](#memory_partition_modify_access)
- [`MEMORY_PARTITION_QUERY_ACCESS`](#memory_partition_query_access)
- [`MEMORY_PRIORITY_BELOW_NORMAL`](#memory_priority_below_normal)
- [`MEMORY_PRIORITY_LOW`](#memory_priority_low)
- [`MEMORY_PRIORITY_LOWEST`](#memory_priority_lowest)
- [`MEMORY_PRIORITY_MEDIUM`](#memory_priority_medium)
- [`MEMORY_PRIORITY_NORMAL`](#memory_priority_normal)
- [`MEMORY_PRIORITY_VERY_LOW`](#memory_priority_very_low)
- [`MEM_4MB_PAGES`](#mem_4mb_pages)
- [`MEM_64K_PAGES`](#mem_64k_pages)
- [`MEM_COMMIT`](#mem_commit)
- [`MEM_DECOMMIT`](#mem_decommit)
- [`MEM_DIFFERENT_IMAGE_BASE_OK`](#mem_different_image_base_ok)
- [`MEM_FREE`](#mem_free)
- [`MEM_IMAGE`](#mem_image)
- [`MEM_LARGE_PAGES`](#mem_large_pages)
- [`MEM_MAPPED`](#mem_mapped)
- [`MEM_PHYSICAL`](#mem_physical)
- [`MEM_PRIVATE`](#mem_private)
- [`MEM_RELEASE`](#mem_release)
- [`MEM_RESERVE`](#mem_reserve)
- [`MEM_RESET`](#mem_reset)
- [`MEM_RESET_UNDO`](#mem_reset_undo)
- [`MEM_ROTATE`](#mem_rotate)
- [`MEM_TOP_DOWN`](#mem_top_down)
- [`MEM_UNMAP_WITH_TRANSIENT_BOOST`](#mem_unmap_with_transient_boost)
- [`MEM_WRITE_WATCH`](#mem_write_watch)
- [`MESSAGE_RESOURCE_UNICODE`](#message_resource_unicode)
- [`MINCHAR`](#minchar)
- [`MINLONG`](#minlong)
- [`MINSHORT`](#minshort)
- [`MIN_ACL_REVISION`](#min_acl_revision)
- [`MIN_UCSCHAR`](#min_ucschar)
- [`MS_PPM_SOFTWARE_ALL`](#ms_ppm_software_all)
- [`MUTANT_ALL_ACCESS`](#mutant_all_access)
- [`MUTANT_QUERY_STATE`](#mutant_query_state)
- [`MandatoryLevelCount`](#mandatorylevelcount)
- [`MandatoryLevelHigh`](#mandatorylevelhigh)
- [`MandatoryLevelLow`](#mandatorylevellow)
- [`MandatoryLevelMedium`](#mandatorylevelmedium)
- [`MandatoryLevelSecureProcess`](#mandatorylevelsecureprocess)
- [`MandatoryLevelSystem`](#mandatorylevelsystem)
- [`MandatoryLevelUntrusted`](#mandatoryleveluntrusted)
- [`MaxActivationContextInfoClass`](#maxactivationcontextinfoclass)
- [`MaxHardwareCounterType`](#maxhardwarecountertype)
- [`MaxJobObjectInfoClass`](#maxjobobjectinfoclass)
- [`MaxProcessMitigationPolicy`](#maxprocessmitigationpolicy)
- [`MaxTokenInfoClass`](#maxtokeninfoclass)
- [`MonitorCapabilities`](#monitorcapabilities)
- [`MonitorInvocation`](#monitorinvocation)
- [`MonitorRequestReasonAcDcDisplayBurst`](#monitorrequestreasonacdcdisplayburst)
- [`MonitorRequestReasonAcDcDisplayBurstSuppressed`](#monitorrequestreasonacdcdisplayburstsuppressed)
- [`MonitorRequestReasonBatteryCountChange`](#monitorrequestreasonbatterycountchange)
- [`MonitorRequestReasonDP`](#monitorrequestreasondp)
- [`MonitorRequestReasonFullWake`](#monitorrequestreasonfullwake)
- [`MonitorRequestReasonGracePeriod`](#monitorrequestreasongraceperiod)
- [`MonitorRequestReasonIdleTimeout`](#monitorrequestreasonidletimeout)
- [`MonitorRequestReasonLid`](#monitorrequestreasonlid)
- [`MonitorRequestReasonMax`](#monitorrequestreasonmax)
- [`MonitorRequestReasonNearProximity`](#monitorrequestreasonnearproximity)
- [`MonitorRequestReasonPdcSignal`](#monitorrequestreasonpdcsignal)
- [`MonitorRequestReasonPnP`](#monitorrequestreasonpnp)
- [`MonitorRequestReasonPoSetSystemState`](#monitorrequestreasonposetsystemstate)
- [`MonitorRequestReasonPolicyChange`](#monitorrequestreasonpolicychange)
- [`MonitorRequestReasonPowerButton`](#monitorrequestreasonpowerbutton)
- [`MonitorRequestReasonRemoteConnection`](#monitorrequestreasonremoteconnection)
- [`MonitorRequestReasonResumePdc`](#monitorrequestreasonresumepdc)
- [`MonitorRequestReasonResumeS4`](#monitorrequestreasonresumes4)
- [`MonitorRequestReasonScMonitorpower`](#monitorrequestreasonscmonitorpower)
- [`MonitorRequestReasonScreenOffRequest`](#monitorrequestreasonscreenoffrequest)
- [`MonitorRequestReasonSessionUnlock`](#monitorrequestreasonsessionunlock)
- [`MonitorRequestReasonSetThreadExecutionState`](#monitorrequestreasonsetthreadexecutionstate)
- [`MonitorRequestReasonSleepButton`](#monitorrequestreasonsleepbutton)
- [`MonitorRequestReasonSxTransition`](#monitorrequestreasonsxtransition)
- [`MonitorRequestReasonSystemIdle`](#monitorrequestreasonsystemidle)
- [`MonitorRequestReasonSystemStateEntered`](#monitorrequestreasonsystemstateentered)
- [`MonitorRequestReasonTerminal`](#monitorrequestreasonterminal)
- [`MonitorRequestReasonThermalStandby`](#monitorrequestreasonthermalstandby)
- [`MonitorRequestReasonUnknown`](#monitorrequestreasonunknown)
- [`MonitorRequestReasonUserDisplayBurst`](#monitorrequestreasonuserdisplayburst)
- [`MonitorRequestReasonUserInput`](#monitorrequestreasonuserinput)
- [`MonitorRequestReasonWinrt`](#monitorrequestreasonwinrt)
- [`MonitorRequestTypeOff`](#monitorrequesttypeoff)
- [`MonitorRequestTypeOnAndPresent`](#monitorrequesttypeonandpresent)
- [`MonitorRequestTypeToggleOn`](#monitorrequesttypetoggleon)
- [`NATIVE_TYPE_MAX_CB`](#native_type_max_cb)
- [`NETWORKSERVICE_LUID`](#networkservice_luid)
- [`NETWORK_APP_INSTANCE_CSV_FLAGS_VALID_ONLY_IF_CSV_COORDINATOR`](#network_app_instance_csv_flags_valid_only_if_csv_coordinator)
- [`NLS_VALID_LOCALE_MASK`](#nls_valid_locale_mask)
- [`NON_PAGED_DEBUG_SIGNATURE`](#non_paged_debug_signature)
- [`NO_PROPAGATE_INHERIT_ACE`](#no_propagate_inherit_ace)
- [`NO_SUBGROUP_GUID`](#no_subgroup_guid)
- [`NUM_DISCHARGE_POLICIES`](#num_discharge_policies)
- [`N_BTMASK`](#n_btmask)
- [`N_BTSHFT`](#n_btshft)
- [`N_TMASK`](#n_tmask)
- [`N_TMASK1`](#n_tmask1)
- [`N_TMASK2`](#n_tmask2)
- [`N_TSHIFT`](#n_tshift)
- [`NormalError`](#normalerror)
- [`NotifyUserModeLegacyPowerEvent`](#notifyusermodelegacypowerevent)
- [`NotifyUserPowerSetting`](#notifyuserpowersetting)
- [`OBJECT_INHERIT_ACE`](#object_inherit_ace)
- [`OS_DEPLOYMENT_COMPACT`](#os_deployment_compact)
- [`OS_DEPLOYMENT_STANDARD`](#os_deployment_standard)
- [`OUT_OF_PROCESS_FUNCTION_TABLE_CALLBACK_EXPORT_NAME`](#out_of_process_function_table_callback_export_name)
- [`OWNER_SECURITY_INFORMATION`](#owner_security_information)
- [`PAGE_ENCLAVE_DECOMMIT`](#page_enclave_decommit)
- [`PAGE_ENCLAVE_THREAD_CONTROL`](#page_enclave_thread_control)
- [`PAGE_ENCLAVE_UNVALIDATED`](#page_enclave_unvalidated)
- [`PAGE_EXECUTE`](#page_execute)
- [`PAGE_EXECUTE_READ`](#page_execute_read)
- [`PAGE_EXECUTE_READWRITE`](#page_execute_readwrite)
- [`PAGE_EXECUTE_WRITECOPY`](#page_execute_writecopy)
- [`PAGE_GUARD`](#page_guard)
- [`PAGE_NOACCESS`](#page_noaccess)
- [`PAGE_NOCACHE`](#page_nocache)
- [`PAGE_READONLY`](#page_readonly)
- [`PAGE_READWRITE`](#page_readwrite)
- [`PAGE_REVERT_TO_FILE_MAP`](#page_revert_to_file_map)
- [`PAGE_TARGETS_INVALID`](#page_targets_invalid)
- [`PAGE_TARGETS_NO_UPDATE`](#page_targets_no_update)
- [`PAGE_WRITECOMBINE`](#page_writecombine)
- [`PAGE_WRITECOPY`](#page_writecopy)
- [`PDCAP_D0_SUPPORTED`](#pdcap_d0_supported)
- [`PDCAP_D1_SUPPORTED`](#pdcap_d1_supported)
- [`PDCAP_D2_SUPPORTED`](#pdcap_d2_supported)
- [`PDCAP_D3_SUPPORTED`](#pdcap_d3_supported)
- [`PDCAP_WAKE_FROM_D0_SUPPORTED`](#pdcap_wake_from_d0_supported)
- [`PDCAP_WAKE_FROM_D1_SUPPORTED`](#pdcap_wake_from_d1_supported)
- [`PDCAP_WAKE_FROM_D2_SUPPORTED`](#pdcap_wake_from_d2_supported)
- [`PDCAP_WAKE_FROM_D3_SUPPORTED`](#pdcap_wake_from_d3_supported)
- [`PDCAP_WARM_EJECT_SUPPORTED`](#pdcap_warm_eject_supported)
- [`PERFORMANCE_DATA_VERSION`](#performance_data_version)
- [`PERFSTATE_POLICY_CHANGE_DECREASE_MAX`](#perfstate_policy_change_decrease_max)
- [`PERFSTATE_POLICY_CHANGE_IDEAL`](#perfstate_policy_change_ideal)
- [`PERFSTATE_POLICY_CHANGE_IDEAL_AGGRESSIVE`](#perfstate_policy_change_ideal_aggressive)
- [`PERFSTATE_POLICY_CHANGE_INCREASE_MAX`](#perfstate_policy_change_increase_max)
- [`PERFSTATE_POLICY_CHANGE_ROCKET`](#perfstate_policy_change_rocket)
- [`PERFSTATE_POLICY_CHANGE_SINGLE`](#perfstate_policy_change_single)
- [`PF_3DNOW_INSTRUCTIONS_AVAILABLE`](#pf_3dnow_instructions_available)
- [`PF_ALPHA_BYTE_INSTRUCTIONS`](#pf_alpha_byte_instructions)
- [`PF_ARM_64BIT_LOADSTORE_ATOMIC`](#pf_arm_64bit_loadstore_atomic)
- [`PF_ARM_DIVIDE_INSTRUCTION_AVAILABLE`](#pf_arm_divide_instruction_available)
- [`PF_ARM_EXTERNAL_CACHE_AVAILABLE`](#pf_arm_external_cache_available)
- [`PF_ARM_FMAC_INSTRUCTIONS_AVAILABLE`](#pf_arm_fmac_instructions_available)
- [`PF_ARM_NEON_INSTRUCTIONS_AVAILABLE`](#pf_arm_neon_instructions_available)
- [`PF_ARM_V8_CRC32_INSTRUCTIONS_AVAILABLE`](#pf_arm_v8_crc32_instructions_available)
- [`PF_ARM_V8_CRYPTO_INSTRUCTIONS_AVAILABLE`](#pf_arm_v8_crypto_instructions_available)
- [`PF_ARM_V8_INSTRUCTIONS_AVAILABLE`](#pf_arm_v8_instructions_available)
- [`PF_ARM_VFP_32_REGISTERS_AVAILABLE`](#pf_arm_vfp_32_registers_available)
- [`PF_CHANNELS_ENABLED`](#pf_channels_enabled)
- [`PF_COMPARE64_EXCHANGE128`](#pf_compare64_exchange128)
- [`PF_COMPARE_EXCHANGE128`](#pf_compare_exchange128)
- [`PF_COMPARE_EXCHANGE_DOUBLE`](#pf_compare_exchange_double)
- [`PF_FASTFAIL_AVAILABLE`](#pf_fastfail_available)
- [`PF_FLOATING_POINT_EMULATED`](#pf_floating_point_emulated)
- [`PF_FLOATING_POINT_PRECISION_ERRATA`](#pf_floating_point_precision_errata)
- [`PF_MMX_INSTRUCTIONS_AVAILABLE`](#pf_mmx_instructions_available)
- [`PF_NX_ENABLED`](#pf_nx_enabled)
- [`PF_PAE_ENABLED`](#pf_pae_enabled)
- [`PF_PPC_MOVEMEM_64BIT_OK`](#pf_ppc_movemem_64bit_ok)
- [`PF_RDRAND_INSTRUCTION_AVAILABLE`](#pf_rdrand_instruction_available)
- [`PF_RDTSCP_INSTRUCTION_AVAILABLE`](#pf_rdtscp_instruction_available)
- [`PF_RDTSC_INSTRUCTION_AVAILABLE`](#pf_rdtsc_instruction_available)
- [`PF_RDWRFSGSBASE_AVAILABLE`](#pf_rdwrfsgsbase_available)
- [`PF_SECOND_LEVEL_ADDRESS_TRANSLATION`](#pf_second_level_address_translation)
- [`PF_SSE3_INSTRUCTIONS_AVAILABLE`](#pf_sse3_instructions_available)
- [`PF_SSE_DAZ_MODE_AVAILABLE`](#pf_sse_daz_mode_available)
- [`PF_VIRT_FIRMWARE_ENABLED`](#pf_virt_firmware_enabled)
- [`PF_XMMI64_INSTRUCTIONS_AVAILABLE`](#pf_xmmi64_instructions_available)
- [`PF_XMMI_INSTRUCTIONS_AVAILABLE`](#pf_xmmi_instructions_available)
- [`PF_XSAVE_ENABLED`](#pf_xsave_enabled)
- [`PMCCounter`](#pmccounter)
- [`POLICY_AUDIT_SUBCATEGORY_COUNT`](#policy_audit_subcategory_count)
- [`POWERBUTTON_ACTION_INDEX_HIBERNATE`](#powerbutton_action_index_hibernate)
- [`POWERBUTTON_ACTION_INDEX_NOTHING`](#powerbutton_action_index_nothing)
- [`POWERBUTTON_ACTION_INDEX_SHUTDOWN`](#powerbutton_action_index_shutdown)
- [`POWERBUTTON_ACTION_INDEX_SLEEP`](#powerbutton_action_index_sleep)
- [`POWERBUTTON_ACTION_INDEX_TURN_OFF_THE_DISPLAY`](#powerbutton_action_index_turn_off_the_display)
- [`POWERBUTTON_ACTION_VALUE_HIBERNATE`](#powerbutton_action_value_hibernate)
- [`POWERBUTTON_ACTION_VALUE_NOTHING`](#powerbutton_action_value_nothing)
- [`POWERBUTTON_ACTION_VALUE_SHUTDOWN`](#powerbutton_action_value_shutdown)
- [`POWERBUTTON_ACTION_VALUE_SLEEP`](#powerbutton_action_value_sleep)
- [`POWERBUTTON_ACTION_VALUE_TURN_OFF_THE_DISPLAY`](#powerbutton_action_value_turn_off_the_display)
- [`POWER_ACTION_CRITICAL`](#power_action_critical)
- [`POWER_ACTION_DISABLE_WAKES`](#power_action_disable_wakes)
- [`POWER_ACTION_DOZE_TO_HIBERNATE`](#power_action_doze_to_hibernate)
- [`POWER_ACTION_HIBERBOOT`](#power_action_hiberboot)
- [`POWER_ACTION_LIGHTEST_FIRST`](#power_action_lightest_first)
- [`POWER_ACTION_LOCK_CONSOLE`](#power_action_lock_console)
- [`POWER_ACTION_OVERRIDE_APPS`](#power_action_override_apps)
- [`POWER_ACTION_PSEUDO_TRANSITION`](#power_action_pseudo_transition)
- [`POWER_ACTION_QUERY_ALLOWED`](#power_action_query_allowed)
- [`POWER_ACTION_UI_ALLOWED`](#power_action_ui_allowed)
- [`POWER_ACTION_USER_NOTIFY`](#power_action_user_notify)
- [`POWER_CONNECTIVITY_IN_STANDBY_DISABLED`](#power_connectivity_in_standby_disabled)
- [`POWER_CONNECTIVITY_IN_STANDBY_DISABLED_LID_CLOSE`](#power_connectivity_in_standby_disabled_lid_close)
- [`POWER_CONNECTIVITY_IN_STANDBY_ENABLED`](#power_connectivity_in_standby_enabled)
- [`POWER_DEVICE_IDLE_POLICY_CONSERVATIVE`](#power_device_idle_policy_conservative)
- [`POWER_DEVICE_IDLE_POLICY_PERFORMANCE`](#power_device_idle_policy_performance)
- [`POWER_DISCONNECTED_STANDBY_MODE_AGGRESSIVE`](#power_disconnected_standby_mode_aggressive)
- [`POWER_DISCONNECTED_STANDBY_MODE_NORMAL`](#power_disconnected_standby_mode_normal)
- [`POWER_FORCE_TRIGGER_RESET`](#power_force_trigger_reset)
- [`POWER_LEVEL_USER_NOTIFY_EXEC`](#power_level_user_notify_exec)
- [`POWER_LEVEL_USER_NOTIFY_SOUND`](#power_level_user_notify_sound)
- [`POWER_LEVEL_USER_NOTIFY_TEXT`](#power_level_user_notify_text)
- [`POWER_PLATFORM_ROLE_V1`](#power_platform_role_v1)
- [`POWER_PLATFORM_ROLE_V1_MAX`](#power_platform_role_v1_max)
- [`POWER_PLATFORM_ROLE_V2`](#power_platform_role_v2)
- [`POWER_PLATFORM_ROLE_V2_MAX`](#power_platform_role_v2_max)
- [`POWER_PLATFORM_ROLE_VERSION`](#power_platform_role_version)
- [`POWER_PLATFORM_ROLE_VERSION_MAX`](#power_platform_role_version_max)
- [`POWER_REQUEST_CONTEXT_DETAILED_STRING`](#power_request_context_detailed_string)
- [`POWER_REQUEST_CONTEXT_SIMPLE_STRING`](#power_request_context_simple_string)
- [`POWER_REQUEST_CONTEXT_VERSION`](#power_request_context_version)
- [`POWER_SYSTEM_MAXIMUM`](#power_system_maximum)
- [`POWER_USER_NOTIFY_BUTTON`](#power_user_notify_button)
- [`POWER_USER_NOTIFY_FORCED_SHUTDOWN`](#power_user_notify_forced_shutdown)
- [`POWER_USER_NOTIFY_SHUTDOWN`](#power_user_notify_shutdown)
- [`PO_THROTTLE_ADAPTIVE`](#po_throttle_adaptive)
- [`PO_THROTTLE_CONSTANT`](#po_throttle_constant)
- [`PO_THROTTLE_DEGRADE`](#po_throttle_degrade)
- [`PO_THROTTLE_MAXIMUM`](#po_throttle_maximum)
- [`PO_THROTTLE_NONE`](#po_throttle_none)
- [`PPM_FIRMWARE_ACPI1C2`](#ppm_firmware_acpi1c2)
- [`PPM_FIRMWARE_ACPI1C3`](#ppm_firmware_acpi1c3)
- [`PPM_FIRMWARE_ACPI1TSTATES`](#ppm_firmware_acpi1tstates)
- [`PPM_FIRMWARE_CPC`](#ppm_firmware_cpc)
- [`PPM_FIRMWARE_CSD`](#ppm_firmware_csd)
- [`PPM_FIRMWARE_CST`](#ppm_firmware_cst)
- [`PPM_FIRMWARE_LPI`](#ppm_firmware_lpi)
- [`PPM_FIRMWARE_OSC`](#ppm_firmware_osc)
- [`PPM_FIRMWARE_PCCH`](#ppm_firmware_pcch)
- [`PPM_FIRMWARE_PCCP`](#ppm_firmware_pccp)
- [`PPM_FIRMWARE_PCT`](#ppm_firmware_pct)
- [`PPM_FIRMWARE_PDC`](#ppm_firmware_pdc)
- [`PPM_FIRMWARE_PPC`](#ppm_firmware_ppc)
- [`PPM_FIRMWARE_PSD`](#ppm_firmware_psd)
- [`PPM_FIRMWARE_PSS`](#ppm_firmware_pss)
- [`PPM_FIRMWARE_PTC`](#ppm_firmware_ptc)
- [`PPM_FIRMWARE_TPC`](#ppm_firmware_tpc)
- [`PPM_FIRMWARE_TSD`](#ppm_firmware_tsd)
- [`PPM_FIRMWARE_TSS`](#ppm_firmware_tss)
- [`PPM_FIRMWARE_XPSS`](#ppm_firmware_xpss)
- [`PPM_IDLESTATES_DATA_GUID`](#ppm_idlestates_data_guid)
- [`PPM_IDLESTATE_CHANGE_GUID`](#ppm_idlestate_change_guid)
- [`PPM_IDLE_ACCOUNTING_EX_GUID`](#ppm_idle_accounting_ex_guid)
- [`PPM_IDLE_ACCOUNTING_GUID`](#ppm_idle_accounting_guid)
- [`PPM_IDLE_IMPLEMENTATION_CSTATES`](#ppm_idle_implementation_cstates)
- [`PPM_IDLE_IMPLEMENTATION_LPISTATES`](#ppm_idle_implementation_lpistates)
- [`PPM_IDLE_IMPLEMENTATION_MICROPEP`](#ppm_idle_implementation_micropep)
- [`PPM_IDLE_IMPLEMENTATION_NONE`](#ppm_idle_implementation_none)
- [`PPM_IDLE_IMPLEMENTATION_PEP`](#ppm_idle_implementation_pep)
- [`PPM_PERFMON_PERFSTATE_GUID`](#ppm_perfmon_perfstate_guid)
- [`PPM_PERFORMANCE_IMPLEMENTATION_CPPC`](#ppm_performance_implementation_cppc)
- [`PPM_PERFORMANCE_IMPLEMENTATION_NONE`](#ppm_performance_implementation_none)
- [`PPM_PERFORMANCE_IMPLEMENTATION_PCCV1`](#ppm_performance_implementation_pccv1)
- [`PPM_PERFORMANCE_IMPLEMENTATION_PEP`](#ppm_performance_implementation_pep)
- [`PPM_PERFORMANCE_IMPLEMENTATION_PSTATES`](#ppm_performance_implementation_pstates)
- [`PPM_PERFSTATES_DATA_GUID`](#ppm_perfstates_data_guid)
- [`PPM_PERFSTATE_CHANGE_GUID`](#ppm_perfstate_change_guid)
- [`PPM_PERFSTATE_DOMAIN_CHANGE_GUID`](#ppm_perfstate_domain_change_guid)
- [`PPM_THERMALCONSTRAINT_GUID`](#ppm_thermalconstraint_guid)
- [`PPM_THERMAL_POLICY_CHANGE_GUID`](#ppm_thermal_policy_change_guid)
- [`PRIVILEGE_SET_ALL_NECESSARY`](#privilege_set_all_necessary)
- [`PROCESSOR_ALPHA_21064`](#processor_alpha_21064)
- [`PROCESSOR_AMD_X8664`](#processor_amd_x8664)
- [`PROCESSOR_ARCHITECTURE_ALPHA`](#processor_architecture_alpha)
- [`PROCESSOR_ARCHITECTURE_ALPHA64`](#processor_architecture_alpha64)
- [`PROCESSOR_ARCHITECTURE_AMD64`](#processor_architecture_amd64)
- [`PROCESSOR_ARCHITECTURE_ARM`](#processor_architecture_arm)
- [`PROCESSOR_ARCHITECTURE_ARM32_ON_WIN64`](#processor_architecture_arm32_on_win64)
- [`PROCESSOR_ARCHITECTURE_ARM64`](#processor_architecture_arm64)
- [`PROCESSOR_ARCHITECTURE_IA32_ON_ARM64`](#processor_architecture_ia32_on_arm64)
- [`PROCESSOR_ARCHITECTURE_IA32_ON_WIN64`](#processor_architecture_ia32_on_win64)
- [`PROCESSOR_ARCHITECTURE_IA64`](#processor_architecture_ia64)
- [`PROCESSOR_ARCHITECTURE_INTEL`](#processor_architecture_intel)
- [`PROCESSOR_ARCHITECTURE_MIPS`](#processor_architecture_mips)
- [`PROCESSOR_ARCHITECTURE_MSIL`](#processor_architecture_msil)
- [`PROCESSOR_ARCHITECTURE_NEUTRAL`](#processor_architecture_neutral)
- [`PROCESSOR_ARCHITECTURE_PPC`](#processor_architecture_ppc)
- [`PROCESSOR_ARCHITECTURE_SHX`](#processor_architecture_shx)
- [`PROCESSOR_ARCHITECTURE_UNKNOWN`](#processor_architecture_unknown)
- [`PROCESSOR_ARM720`](#processor_arm720)
- [`PROCESSOR_ARM820`](#processor_arm820)
- [`PROCESSOR_ARM920`](#processor_arm920)
- [`PROCESSOR_ARM_7TDMI`](#processor_arm_7tdmi)
- [`PROCESSOR_DUTY_CYCLING_DISABLED`](#processor_duty_cycling_disabled)
- [`PROCESSOR_DUTY_CYCLING_ENABLED`](#processor_duty_cycling_enabled)
- [`PROCESSOR_HITACHI_SH3`](#processor_hitachi_sh3)
- [`PROCESSOR_HITACHI_SH3E`](#processor_hitachi_sh3e)
- [`PROCESSOR_HITACHI_SH4`](#processor_hitachi_sh4)
- [`PROCESSOR_IDLESTATE_POLICY_COUNT`](#processor_idlestate_policy_count)
- [`PROCESSOR_INTEL_386`](#processor_intel_386)
- [`PROCESSOR_INTEL_486`](#processor_intel_486)
- [`PROCESSOR_INTEL_IA64`](#processor_intel_ia64)
- [`PROCESSOR_INTEL_PENTIUM`](#processor_intel_pentium)
- [`PROCESSOR_MIPS_R4000`](#processor_mips_r4000)
- [`PROCESSOR_MOTOROLA_821`](#processor_motorola_821)
- [`PROCESSOR_OPTIL`](#processor_optil)
- [`PROCESSOR_PERF_AUTONOMOUS_MODE_DISABLED`](#processor_perf_autonomous_mode_disabled)
- [`PROCESSOR_PERF_AUTONOMOUS_MODE_ENABLED`](#processor_perf_autonomous_mode_enabled)
- [`PROCESSOR_PERF_BOOST_MODE_AGGRESSIVE`](#processor_perf_boost_mode_aggressive)
- [`PROCESSOR_PERF_BOOST_MODE_AGGRESSIVE_AT_GUARANTEED`](#processor_perf_boost_mode_aggressive_at_guaranteed)
- [`PROCESSOR_PERF_BOOST_MODE_DISABLED`](#processor_perf_boost_mode_disabled)
- [`PROCESSOR_PERF_BOOST_MODE_EFFICIENT_AGGRESSIVE`](#processor_perf_boost_mode_efficient_aggressive)
- [`PROCESSOR_PERF_BOOST_MODE_EFFICIENT_AGGRESSIVE_AT_GUARANTEED`](#processor_perf_boost_mode_efficient_aggressive_at_guaranteed)
- [`PROCESSOR_PERF_BOOST_MODE_EFFICIENT_ENABLED`](#processor_perf_boost_mode_efficient_enabled)
- [`PROCESSOR_PERF_BOOST_MODE_ENABLED`](#processor_perf_boost_mode_enabled)
- [`PROCESSOR_PERF_BOOST_MODE_MAX`](#processor_perf_boost_mode_max)
- [`PROCESSOR_PERF_BOOST_POLICY_DISABLED`](#processor_perf_boost_policy_disabled)
- [`PROCESSOR_PERF_BOOST_POLICY_MAX`](#processor_perf_boost_policy_max)
- [`PROCESSOR_PERF_ENERGY_PREFERENCE`](#processor_perf_energy_preference)
- [`PROCESSOR_PERF_MAXIMUM_ACTIVITY_WINDOW`](#processor_perf_maximum_activity_window)
- [`PROCESSOR_PERF_MINIMUM_ACTIVITY_WINDOW`](#processor_perf_minimum_activity_window)
- [`PROCESSOR_PERF_PERFORMANCE_PREFERENCE`](#processor_perf_performance_preference)
- [`PROCESSOR_PPC_601`](#processor_ppc_601)
- [`PROCESSOR_PPC_603`](#processor_ppc_603)
- [`PROCESSOR_PPC_604`](#processor_ppc_604)
- [`PROCESSOR_PPC_620`](#processor_ppc_620)
- [`PROCESSOR_SHx_SH3`](#processor_shx_sh3)
- [`PROCESSOR_SHx_SH4`](#processor_shx_sh4)
- [`PROCESSOR_STRONGARM`](#processor_strongarm)
- [`PROCESSOR_THROTTLE_AUTOMATIC`](#processor_throttle_automatic)
- [`PROCESSOR_THROTTLE_DISABLED`](#processor_throttle_disabled)
- [`PROCESSOR_THROTTLE_ENABLED`](#processor_throttle_enabled)
- [`PROCESS_ALL_ACCESS`](#process_all_access)
- [`PROCESS_CREATE_PROCESS`](#process_create_process)
- [`PROCESS_CREATE_THREAD`](#process_create_thread)
- [`PROCESS_DUP_HANDLE`](#process_dup_handle)
- [`PROCESS_QUERY_INFORMATION`](#process_query_information)
- [`PROCESS_QUERY_LIMITED_INFORMATION`](#process_query_limited_information)
- [`PROCESS_SET_INFORMATION`](#process_set_information)
- [`PROCESS_SET_LIMITED_INFORMATION`](#process_set_limited_information)
- [`PROCESS_SET_QUOTA`](#process_set_quota)
- [`PROCESS_SET_SESSIONID`](#process_set_sessionid)
- [`PROCESS_SUSPEND_RESUME`](#process_suspend_resume)
- [`PROCESS_TERMINATE`](#process_terminate)
- [`PROCESS_TRUST_LABEL_SECURITY_INFORMATION`](#process_trust_label_security_information)
- [`PROCESS_VM_OPERATION`](#process_vm_operation)
- [`PROCESS_VM_READ`](#process_vm_read)
- [`PROCESS_VM_WRITE`](#process_vm_write)
- [`PROC_IDLE_BUCKET_COUNT`](#proc_idle_bucket_count)
- [`PROC_IDLE_BUCKET_COUNT_EX`](#proc_idle_bucket_count_ex)
- [`PRODUCT_ARM64_SERVER`](#product_arm64_server)
- [`PRODUCT_AZURE_NANO_SERVER`](#product_azure_nano_server)
- [`PRODUCT_AZURE_SERVER_CORE`](#product_azure_server_core)
- [`PRODUCT_BUSINESS`](#product_business)
- [`PRODUCT_BUSINESS_N`](#product_business_n)
- [`PRODUCT_CLOUD`](#product_cloud)
- [`PRODUCT_CLOUDN`](#product_cloudn)
- [`PRODUCT_CLOUD_HOST_INFRASTRUCTURE_SERVER`](#product_cloud_host_infrastructure_server)
- [`PRODUCT_CLOUD_STORAGE_SERVER`](#product_cloud_storage_server)
- [`PRODUCT_CLUSTER_SERVER`](#product_cluster_server)
- [`PRODUCT_CLUSTER_SERVER_V`](#product_cluster_server_v)
- [`PRODUCT_CONNECTED_CAR`](#product_connected_car)
- [`PRODUCT_CORE`](#product_core)
- [`PRODUCT_CORE_ARM`](#product_core_arm)
- [`PRODUCT_CORE_CONNECTED`](#product_core_connected)
- [`PRODUCT_CORE_CONNECTED_COUNTRYSPECIFIC`](#product_core_connected_countryspecific)
- [`PRODUCT_CORE_CONNECTED_N`](#product_core_connected_n)
- [`PRODUCT_CORE_CONNECTED_SINGLELANGUAGE`](#product_core_connected_singlelanguage)
- [`PRODUCT_CORE_COUNTRYSPECIFIC`](#product_core_countryspecific)
- [`PRODUCT_CORE_N`](#product_core_n)
- [`PRODUCT_CORE_SINGLELANGUAGE`](#product_core_singlelanguage)
- [`PRODUCT_DATACENTER_A_SERVER_CORE`](#product_datacenter_a_server_core)
- [`PRODUCT_DATACENTER_EVALUATION_SERVER`](#product_datacenter_evaluation_server)
- [`PRODUCT_DATACENTER_EVALUATION_SERVER_CORE`](#product_datacenter_evaluation_server_core)
- [`PRODUCT_DATACENTER_NANO_SERVER`](#product_datacenter_nano_server)
- [`PRODUCT_DATACENTER_SERVER`](#product_datacenter_server)
- [`PRODUCT_DATACENTER_SERVER_CORE`](#product_datacenter_server_core)
- [`PRODUCT_DATACENTER_SERVER_CORE_V`](#product_datacenter_server_core_v)
- [`PRODUCT_DATACENTER_SERVER_V`](#product_datacenter_server_v)
- [`PRODUCT_DATACENTER_WS_SERVER_CORE`](#product_datacenter_ws_server_core)
- [`PRODUCT_EDUCATION`](#product_education)
- [`PRODUCT_EDUCATION_N`](#product_education_n)
- [`PRODUCT_EMBEDDED`](#product_embedded)
- [`PRODUCT_EMBEDDED_A`](#product_embedded_a)
- [`PRODUCT_EMBEDDED_AUTOMOTIVE`](#product_embedded_automotive)
- [`PRODUCT_EMBEDDED_E`](#product_embedded_e)
- [`PRODUCT_EMBEDDED_EVAL`](#product_embedded_eval)
- [`PRODUCT_EMBEDDED_E_EVAL`](#product_embedded_e_eval)
- [`PRODUCT_EMBEDDED_INDUSTRY`](#product_embedded_industry)
- [`PRODUCT_EMBEDDED_INDUSTRY_A`](#product_embedded_industry_a)
- [`PRODUCT_EMBEDDED_INDUSTRY_A_E`](#product_embedded_industry_a_e)
- [`PRODUCT_EMBEDDED_INDUSTRY_E`](#product_embedded_industry_e)
- [`PRODUCT_EMBEDDED_INDUSTRY_EVAL`](#product_embedded_industry_eval)
- [`PRODUCT_EMBEDDED_INDUSTRY_E_EVAL`](#product_embedded_industry_e_eval)
- [`PRODUCT_ENTERPRISE`](#product_enterprise)
- [`PRODUCT_ENTERPRISEG`](#product_enterpriseg)
- [`PRODUCT_ENTERPRISEGN`](#product_enterprisegn)
- [`PRODUCT_ENTERPRISE_E`](#product_enterprise_e)
- [`PRODUCT_ENTERPRISE_EVALUATION`](#product_enterprise_evaluation)
- [`PRODUCT_ENTERPRISE_N`](#product_enterprise_n)
- [`PRODUCT_ENTERPRISE_N_EVALUATION`](#product_enterprise_n_evaluation)
- [`PRODUCT_ENTERPRISE_S`](#product_enterprise_s)
- [`PRODUCT_ENTERPRISE_SERVER`](#product_enterprise_server)
- [`PRODUCT_ENTERPRISE_SERVER_CORE`](#product_enterprise_server_core)
- [`PRODUCT_ENTERPRISE_SERVER_CORE_V`](#product_enterprise_server_core_v)
- [`PRODUCT_ENTERPRISE_SERVER_IA64`](#product_enterprise_server_ia64)
- [`PRODUCT_ENTERPRISE_SERVER_V`](#product_enterprise_server_v)
- [`PRODUCT_ENTERPRISE_SUBSCRIPTION`](#product_enterprise_subscription)
- [`PRODUCT_ENTERPRISE_SUBSCRIPTION_N`](#product_enterprise_subscription_n)
- [`PRODUCT_ENTERPRISE_S_EVALUATION`](#product_enterprise_s_evaluation)
- [`PRODUCT_ENTERPRISE_S_N`](#product_enterprise_s_n)
- [`PRODUCT_ENTERPRISE_S_N_EVALUATION`](#product_enterprise_s_n_evaluation)
- [`PRODUCT_ESSENTIALBUSINESS_SERVER_ADDL`](#product_essentialbusiness_server_addl)
- [`PRODUCT_ESSENTIALBUSINESS_SERVER_ADDLSVC`](#product_essentialbusiness_server_addlsvc)
- [`PRODUCT_ESSENTIALBUSINESS_SERVER_MGMT`](#product_essentialbusiness_server_mgmt)
- [`PRODUCT_ESSENTIALBUSINESS_SERVER_MGMTSVC`](#product_essentialbusiness_server_mgmtsvc)
- [`PRODUCT_HOLOGRAPHIC`](#product_holographic)
- [`PRODUCT_HOME_BASIC`](#product_home_basic)
- [`PRODUCT_HOME_BASIC_E`](#product_home_basic_e)
- [`PRODUCT_HOME_BASIC_N`](#product_home_basic_n)
- [`PRODUCT_HOME_PREMIUM`](#product_home_premium)
- [`PRODUCT_HOME_PREMIUM_E`](#product_home_premium_e)
- [`PRODUCT_HOME_PREMIUM_N`](#product_home_premium_n)
- [`PRODUCT_HOME_PREMIUM_SERVER`](#product_home_premium_server)
- [`PRODUCT_HOME_SERVER`](#product_home_server)
- [`PRODUCT_HYPERV`](#product_hyperv)
- [`PRODUCT_INDUSTRY_HANDHELD`](#product_industry_handheld)
- [`PRODUCT_IOTUAP`](#product_iotuap)
- [`PRODUCT_MEDIUMBUSINESS_SERVER_MANAGEMENT`](#product_mediumbusiness_server_management)
- [`PRODUCT_MEDIUMBUSINESS_SERVER_MESSAGING`](#product_mediumbusiness_server_messaging)
- [`PRODUCT_MEDIUMBUSINESS_SERVER_SECURITY`](#product_mediumbusiness_server_security)
- [`PRODUCT_MOBILE_CORE`](#product_mobile_core)
- [`PRODUCT_MULTIPOINT_PREMIUM_SERVER`](#product_multipoint_premium_server)
- [`PRODUCT_MULTIPOINT_STANDARD_SERVER`](#product_multipoint_standard_server)
- [`PRODUCT_NANO_SERVER`](#product_nano_server)
- [`PRODUCT_PPI_PRO`](#product_ppi_pro)
- [`PRODUCT_PROFESSIONAL`](#product_professional)
- [`PRODUCT_PROFESSIONAL_E`](#product_professional_e)
- [`PRODUCT_PROFESSIONAL_EMBEDDED`](#product_professional_embedded)
- [`PRODUCT_PROFESSIONAL_N`](#product_professional_n)
- [`PRODUCT_PROFESSIONAL_S`](#product_professional_s)
- [`PRODUCT_PROFESSIONAL_STUDENT`](#product_professional_student)
- [`PRODUCT_PROFESSIONAL_STUDENT_N`](#product_professional_student_n)
- [`PRODUCT_PROFESSIONAL_S_N`](#product_professional_s_n)
- [`PRODUCT_PROFESSIONAL_WMC`](#product_professional_wmc)
- [`PRODUCT_PRO_CHINA`](#product_pro_china)
- [`PRODUCT_PRO_FOR_EDUCATION`](#product_pro_for_education)
- [`PRODUCT_PRO_FOR_EDUCATION_N`](#product_pro_for_education_n)
- [`PRODUCT_PRO_SINGLE_LANGUAGE`](#product_pro_single_language)
- [`PRODUCT_PRO_WORKSTATION`](#product_pro_workstation)
- [`PRODUCT_PRO_WORKSTATION_N`](#product_pro_workstation_n)
- [`PRODUCT_SB_SOLUTION_SERVER`](#product_sb_solution_server)
- [`PRODUCT_SB_SOLUTION_SERVER_EM`](#product_sb_solution_server_em)
- [`PRODUCT_SERVER_FOR_SB_SOLUTIONS`](#product_server_for_sb_solutions)
- [`PRODUCT_SERVER_FOR_SB_SOLUTIONS_EM`](#product_server_for_sb_solutions_em)
- [`PRODUCT_SERVER_FOR_SMALLBUSINESS`](#product_server_for_smallbusiness)
- [`PRODUCT_SERVER_FOR_SMALLBUSINESS_V`](#product_server_for_smallbusiness_v)
- [`PRODUCT_SERVER_FOUNDATION`](#product_server_foundation)
- [`PRODUCT_SMALLBUSINESS_SERVER`](#product_smallbusiness_server)
- [`PRODUCT_SMALLBUSINESS_SERVER_PREMIUM`](#product_smallbusiness_server_premium)
- [`PRODUCT_SMALLBUSINESS_SERVER_PREMIUM_CORE`](#product_smallbusiness_server_premium_core)
- [`PRODUCT_SOLUTION_EMBEDDEDSERVER`](#product_solution_embeddedserver)
- [`PRODUCT_SOLUTION_EMBEDDEDSERVER_CORE`](#product_solution_embeddedserver_core)
- [`PRODUCT_STANDARD_A_SERVER_CORE`](#product_standard_a_server_core)
- [`PRODUCT_STANDARD_EVALUATION_SERVER`](#product_standard_evaluation_server)
- [`PRODUCT_STANDARD_EVALUATION_SERVER_CORE`](#product_standard_evaluation_server_core)
- [`PRODUCT_STANDARD_NANO_SERVER`](#product_standard_nano_server)
- [`PRODUCT_STANDARD_SERVER`](#product_standard_server)
- [`PRODUCT_STANDARD_SERVER_CORE`](#product_standard_server_core)
- [`PRODUCT_STANDARD_SERVER_CORE_V`](#product_standard_server_core_v)
- [`PRODUCT_STANDARD_SERVER_SOLUTIONS`](#product_standard_server_solutions)
- [`PRODUCT_STANDARD_SERVER_SOLUTIONS_CORE`](#product_standard_server_solutions_core)
- [`PRODUCT_STANDARD_SERVER_V`](#product_standard_server_v)
- [`PRODUCT_STANDARD_WS_SERVER_CORE`](#product_standard_ws_server_core)
- [`PRODUCT_STARTER`](#product_starter)
- [`PRODUCT_STARTER_E`](#product_starter_e)
- [`PRODUCT_STARTER_N`](#product_starter_n)
- [`PRODUCT_STORAGE_ENTERPRISE_SERVER`](#product_storage_enterprise_server)
- [`PRODUCT_STORAGE_ENTERPRISE_SERVER_CORE`](#product_storage_enterprise_server_core)
- [`PRODUCT_STORAGE_EXPRESS_SERVER`](#product_storage_express_server)
- [`PRODUCT_STORAGE_EXPRESS_SERVER_CORE`](#product_storage_express_server_core)
- [`PRODUCT_STORAGE_STANDARD_EVALUATION_SERVER`](#product_storage_standard_evaluation_server)
- [`PRODUCT_STORAGE_STANDARD_SERVER`](#product_storage_standard_server)
- [`PRODUCT_STORAGE_STANDARD_SERVER_CORE`](#product_storage_standard_server_core)
- [`PRODUCT_STORAGE_WORKGROUP_EVALUATION_SERVER`](#product_storage_workgroup_evaluation_server)
- [`PRODUCT_STORAGE_WORKGROUP_SERVER`](#product_storage_workgroup_server)
- [`PRODUCT_STORAGE_WORKGROUP_SERVER_CORE`](#product_storage_workgroup_server_core)
- [`PRODUCT_THINPC`](#product_thinpc)
- [`PRODUCT_ULTIMATE`](#product_ultimate)
- [`PRODUCT_ULTIMATE_E`](#product_ultimate_e)
- [`PRODUCT_ULTIMATE_N`](#product_ultimate_n)
- [`PRODUCT_UNDEFINED`](#product_undefined)
- [`PRODUCT_UNLICENSED`](#product_unlicensed)
- [`PRODUCT_UTILITY_VM`](#product_utility_vm)
- [`PRODUCT_WEB_SERVER`](#product_web_server)
- [`PRODUCT_WEB_SERVER_CORE`](#product_web_server_core)
- [`PROTECTED_DACL_SECURITY_INFORMATION`](#protected_dacl_security_information)
- [`PROTECTED_SACL_SECURITY_INFORMATION`](#protected_sacl_security_information)
- [`PdcInvocation`](#pdcinvocation)
- [`PhysicalPowerButtonPress`](#physicalpowerbuttonpress)
- [`PlatformIdleStates`](#platformidlestates)
- [`PlatformIdleVeto`](#platformidleveto)
- [`PlatformInformation`](#platforminformation)
- [`PlatformRole`](#platformrole)
- [`PlatformRoleAppliancePC`](#platformroleappliancepc)
- [`PlatformRoleDesktop`](#platformroledesktop)
- [`PlatformRoleEnterpriseServer`](#platformroleenterpriseserver)
- [`PlatformRoleMaximum`](#platformrolemaximum)
- [`PlatformRoleMobile`](#platformrolemobile)
- [`PlatformRolePerformanceServer`](#platformroleperformanceserver)
- [`PlatformRoleSOHOServer`](#platformrolesohoserver)
- [`PlatformRoleSlate`](#platformroleslate)
- [`PlatformRoleUnspecified`](#platformroleunspecified)
- [`PlatformRoleWorkstation`](#platformroleworkstation)
- [`PlmPowerRequestCreate`](#plmpowerrequestcreate)
- [`PoAc`](#poac)
- [`PoConditionMaximum`](#poconditionmaximum)
- [`PoDc`](#podc)
- [`PoHot`](#pohot)
- [`PowerActionDisplayOff`](#poweractiondisplayoff)
- [`PowerActionHibernate`](#poweractionhibernate)
- [`PowerActionNone`](#poweractionnone)
- [`PowerActionReserved`](#poweractionreserved)
- [`PowerActionShutdown`](#poweractionshutdown)
- [`PowerActionShutdownOff`](#poweractionshutdownoff)
- [`PowerActionShutdownReset`](#poweractionshutdownreset)
- [`PowerActionSleep`](#poweractionsleep)
- [`PowerActionWarmEject`](#poweractionwarmeject)
- [`PowerDeviceD0`](#powerdeviced0)
- [`PowerDeviceD1`](#powerdeviced1)
- [`PowerDeviceD2`](#powerdeviced2)
- [`PowerDeviceD3`](#powerdeviced3)
- [`PowerDeviceMaximum`](#powerdevicemaximum)
- [`PowerDeviceUnspecified`](#powerdeviceunspecified)
- [`PowerInformationInternal`](#powerinformationinternal)
- [`PowerInformationLevelMaximum`](#powerinformationlevelmaximum)
- [`PowerInformationLevelUnused0`](#powerinformationlevelunused0)
- [`PowerMonitorDim`](#powermonitordim)
- [`PowerMonitorOff`](#powermonitoroff)
- [`PowerMonitorOn`](#powermonitoron)
- [`PowerRequestAction`](#powerrequestaction)
- [`PowerRequestActionInternal`](#powerrequestactioninternal)
- [`PowerRequestAwayModeRequired`](#powerrequestawaymoderequired)
- [`PowerRequestCreate`](#powerrequestcreate)
- [`PowerRequestDisplayRequired`](#powerrequestdisplayrequired)
- [`PowerRequestExecutionRequired`](#powerrequestexecutionrequired)
- [`PowerRequestSystemRequired`](#powerrequestsystemrequired)
- [`PowerSettingNotificationName`](#powersettingnotificationname)
- [`PowerShutdownNotification`](#powershutdownnotification)
- [`PowerSystemHibernate`](#powersystemhibernate)
- [`PowerSystemMaximum`](#powersystemmaximum)
- [`PowerSystemShutdown`](#powersystemshutdown)
- [`PowerSystemSleeping1`](#powersystemsleeping1)
- [`PowerSystemSleeping2`](#powersystemsleeping2)
- [`PowerSystemSleeping3`](#powersystemsleeping3)
- [`PowerSystemUnspecified`](#powersystemunspecified)
- [`PowerSystemWorking`](#powersystemworking)
- [`PowerUserInactive`](#poweruserinactive)
- [`PowerUserInvalid`](#poweruserinvalid)
- [`PowerUserMaximum`](#powerusermaximum)
- [`PowerUserNotPresent`](#powerusernotpresent)
- [`PowerUserPresent`](#poweruserpresent)
- [`ProcessASLRPolicy`](#processaslrpolicy)
- [`ProcessControlFlowGuardPolicy`](#processcontrolflowguardpolicy)
- [`ProcessDEPPolicy`](#processdeppolicy)
- [`ProcessDynamicCodePolicy`](#processdynamiccodepolicy)
- [`ProcessExtensionPointDisablePolicy`](#processextensionpointdisablepolicy)
- [`ProcessFontDisablePolicy`](#processfontdisablepolicy)
- [`ProcessImageLoadPolicy`](#processimageloadpolicy)
- [`ProcessMitigationOptionsMask`](#processmitigationoptionsmask)
- [`ProcessSignaturePolicy`](#processsignaturepolicy)
- [`ProcessStrictHandleCheckPolicy`](#processstricthandlecheckpolicy)
- [`ProcessSystemCallDisablePolicy`](#processsystemcalldisablepolicy)
- [`ProcessorCap`](#processorcap)
- [`ProcessorIdleDomains`](#processoridledomains)
- [`ProcessorIdleStates`](#processoridlestates)
- [`ProcessorIdleStatesHv`](#processoridlestateshv)
- [`ProcessorIdleVeto`](#processoridleveto)
- [`ProcessorInformation`](#processorinformation)
- [`ProcessorInformationEx`](#processorinformationex)
- [`ProcessorLoad`](#processorload)
- [`ProcessorPerfCapHv`](#processorperfcaphv)
- [`ProcessorPerfStates`](#processorperfstates)
- [`ProcessorPerfStatesHv`](#processorperfstateshv)
- [`ProcessorPowerPolicyAc`](#processorpowerpolicyac)
- [`ProcessorPowerPolicyCurrent`](#processorpowerpolicycurrent)
- [`ProcessorPowerPolicyDc`](#processorpowerpolicydc)
- [`ProcessorSetIdle`](#processorsetidle)
- [`ProcessorStateHandler`](#processorstatehandler)
- [`ProcessorStateHandler2`](#processorstatehandler2)
- [`QUOTA_LIMITS_HARDWS_MAX_DISABLE`](#quota_limits_hardws_max_disable)
- [`QUOTA_LIMITS_HARDWS_MAX_ENABLE`](#quota_limits_hardws_max_enable)
- [`QUOTA_LIMITS_HARDWS_MIN_DISABLE`](#quota_limits_hardws_min_disable)
- [`QUOTA_LIMITS_HARDWS_MIN_ENABLE`](#quota_limits_hardws_min_enable)
- [`QUOTA_LIMITS_USE_DEFAULT_LIMITS`](#quota_limits_use_default_limits)
- [`QueryPotentialDripsConstraint`](#querypotentialdripsconstraint)
- [`READ_CONTROL`](#read_control)
- [`READ_THREAD_PROFILING_FLAG_DISPATCHING`](#read_thread_profiling_flag_dispatching)
- [`READ_THREAD_PROFILING_FLAG_HARDWARE_COUNTERS`](#read_thread_profiling_flag_hardware_counters)
- [`REG_APP_HIVE`](#reg_app_hive)
- [`REG_APP_HIVE_OPEN_READ_ONLY`](#reg_app_hive_open_read_only)
- [`REG_BINARY`](#reg_binary)
- [`REG_BOOT_HIVE`](#reg_boot_hive)
- [`REG_CREATED_NEW_KEY`](#reg_created_new_key)
- [`REG_DWORD`](#reg_dword)
- [`REG_DWORD_BIG_ENDIAN`](#reg_dword_big_endian)
- [`REG_DWORD_LITTLE_ENDIAN`](#reg_dword_little_endian)
- [`REG_EXPAND_SZ`](#reg_expand_sz)
- [`REG_FLUSH_HIVE_FILE_GROWTH`](#reg_flush_hive_file_growth)
- [`REG_FORCE_RESTORE`](#reg_force_restore)
- [`REG_FORCE_UNLOAD`](#reg_force_unload)
- [`REG_FULL_RESOURCE_DESCRIPTOR`](#reg_full_resource_descriptor)
- [`REG_HIVE_EXACT_FILE_GROWTH`](#reg_hive_exact_file_growth)
- [`REG_HIVE_NO_RM`](#reg_hive_no_rm)
- [`REG_HIVE_SINGLE_LOG`](#reg_hive_single_log)
- [`REG_IMMUTABLE`](#reg_immutable)
- [`REG_LATEST_FORMAT`](#reg_latest_format)
- [`REG_LEGAL_CHANGE_FILTER`](#reg_legal_change_filter)
- [`REG_LEGAL_OPTION`](#reg_legal_option)
- [`REG_LINK`](#reg_link)
- [`REG_LOAD_HIVE_OPEN_HANDLE`](#reg_load_hive_open_handle)
- [`REG_MULTI_SZ`](#reg_multi_sz)
- [`REG_NONE`](#reg_none)
- [`REG_NOTIFY_CHANGE_ATTRIBUTES`](#reg_notify_change_attributes)
- [`REG_NOTIFY_CHANGE_LAST_SET`](#reg_notify_change_last_set)
- [`REG_NOTIFY_CHANGE_NAME`](#reg_notify_change_name)
- [`REG_NOTIFY_CHANGE_SECURITY`](#reg_notify_change_security)
- [`REG_NOTIFY_THREAD_AGNOSTIC`](#reg_notify_thread_agnostic)
- [`REG_NO_COMPRESSION`](#reg_no_compression)
- [`REG_NO_LAZY_FLUSH`](#reg_no_lazy_flush)
- [`REG_OPENED_EXISTING_KEY`](#reg_opened_existing_key)
- [`REG_OPEN_LEGAL_OPTION`](#reg_open_legal_option)
- [`REG_OPEN_READ_ONLY`](#reg_open_read_only)
- [`REG_OPTION_BACKUP_RESTORE`](#reg_option_backup_restore)
- [`REG_OPTION_CREATE_LINK`](#reg_option_create_link)
- [`REG_OPTION_DONT_VIRTUALIZE`](#reg_option_dont_virtualize)
- [`REG_OPTION_NON_VOLATILE`](#reg_option_non_volatile)
- [`REG_OPTION_OPEN_LINK`](#reg_option_open_link)
- [`REG_OPTION_RESERVED`](#reg_option_reserved)
- [`REG_OPTION_VOLATILE`](#reg_option_volatile)
- [`REG_PROCESS_PRIVATE`](#reg_process_private)
- [`REG_QWORD`](#reg_qword)
- [`REG_QWORD_LITTLE_ENDIAN`](#reg_qword_little_endian)
- [`REG_REFRESH_HIVE`](#reg_refresh_hive)
- [`REG_RESOURCE_LIST`](#reg_resource_list)
- [`REG_RESOURCE_REQUIREMENTS_LIST`](#reg_resource_requirements_list)
- [`REG_STANDARD_FORMAT`](#reg_standard_format)
- [`REG_START_JOURNAL`](#reg_start_journal)
- [`REG_SZ`](#reg_sz)
- [`REG_UNLOAD_LEGAL_FLAGS`](#reg_unload_legal_flags)
- [`REG_WHOLE_HIVE_VOLATILE`](#reg_whole_hive_volatile)
- [`RESOURCEMANAGER_ALL_ACCESS`](#resourcemanager_all_access)
- [`RESOURCEMANAGER_COMPLETE_PROPAGATION`](#resourcemanager_complete_propagation)
- [`RESOURCEMANAGER_ENLIST`](#resourcemanager_enlist)
- [`RESOURCEMANAGER_GENERIC_EXECUTE`](#resourcemanager_generic_execute)
- [`RESOURCEMANAGER_GENERIC_READ`](#resourcemanager_generic_read)
- [`RESOURCEMANAGER_GENERIC_WRITE`](#resourcemanager_generic_write)
- [`RESOURCEMANAGER_GET_NOTIFICATION`](#resourcemanager_get_notification)
- [`RESOURCEMANAGER_QUERY_INFORMATION`](#resourcemanager_query_information)
- [`RESOURCEMANAGER_RECOVER`](#resourcemanager_recover)
- [`RESOURCEMANAGER_REGISTER_PROTOCOL`](#resourcemanager_register_protocol)
- [`RESOURCEMANAGER_SET_INFORMATION`](#resourcemanager_set_information)
- [`RTL_CONDITION_VARIABLE_INIT`](#rtl_condition_variable_init)
- [`RTL_CONDITION_VARIABLE_LOCKMODE_SHARED`](#rtl_condition_variable_lockmode_shared)
- [`RTL_CRITICAL_SECTION_ALL_FLAG_BITS`](#rtl_critical_section_all_flag_bits)
- [`RTL_CRITICAL_SECTION_DEBUG_FLAG_STATIC_INIT`](#rtl_critical_section_debug_flag_static_init)
- [`RTL_CRITICAL_SECTION_FLAG_DYNAMIC_SPIN`](#rtl_critical_section_flag_dynamic_spin)
- [`RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO`](#rtl_critical_section_flag_force_debug_info)
- [`RTL_CRITICAL_SECTION_FLAG_NO_DEBUG_INFO`](#rtl_critical_section_flag_no_debug_info)
- [`RTL_CRITICAL_SECTION_FLAG_RESERVED`](#rtl_critical_section_flag_reserved)
- [`RTL_CRITICAL_SECTION_FLAG_RESOURCE_TYPE`](#rtl_critical_section_flag_resource_type)
- [`RTL_CRITICAL_SECTION_FLAG_STATIC_INIT`](#rtl_critical_section_flag_static_init)
- [`RTL_RUN_ONCE_ASYNC`](#rtl_run_once_async)
- [`RTL_RUN_ONCE_CHECK_ONLY`](#rtl_run_once_check_only)
- [`RTL_RUN_ONCE_INIT`](#rtl_run_once_init)
- [`RTL_RUN_ONCE_INIT_FAILED`](#rtl_run_once_init_failed)
- [`RTL_SRWLOCK_INIT`](#rtl_srwlock_init)
- [`RTL_UMS_VERSION`](#rtl_ums_version)
- [`RUNTIME_FUNCTION_INDIRECT`](#runtime_function_indirect)
- [`RecognizerType`](#recognizertype)
- [`RegisterSpmPowerSettings`](#registerspmpowersettings)
- [`RelationAll`](#relationall)
- [`RelationCache`](#relationcache)
- [`RelationGroup`](#relationgroup)
- [`RelationNumaNode`](#relationnumanode)
- [`RelationProcessorCore`](#relationprocessorcore)
- [`RelationProcessorPackage`](#relationprocessorpackage)
- [`ResourceManagerBasicInformation`](#resourcemanagerbasicinformation)
- [`ResourceManagerCompletionInformation`](#resourcemanagercompletioninformation)
- [`RunlevelInformationInActivationContext`](#runlevelinformationinactivationcontext)
- [`SACL_SECURITY_INFORMATION`](#sacl_security_information)
- [`SANDBOX_INERT`](#sandbox_inert)
- [`SCOPE_SECURITY_INFORMATION`](#scope_security_information)
- [`SCRUB_DATA_INPUT_FLAG_RESUME`](#scrub_data_input_flag_resume)
- [`SCRUB_DATA_INPUT_FLAG_SKIP_IN_SYNC`](#scrub_data_input_flag_skip_in_sync)
- [`SCRUB_DATA_INPUT_FLAG_SKIP_NON_INTEGRITY_DATA`](#scrub_data_input_flag_skip_non_integrity_data)
- [`SCRUB_DATA_OUTPUT_FLAG_INCOMPLETE`](#scrub_data_output_flag_incomplete)
- [`SCRUB_DATA_OUTPUT_FLAG_NON_USER_DATA_RANGE`](#scrub_data_output_flag_non_user_data_range)
- [`SCRUB_DATA_OUTPUT_FLAG_PARITY_EXTENT_DATA_RETURNED`](#scrub_data_output_flag_parity_extent_data_returned)
- [`SCRUB_DATA_OUTPUT_FLAG_RESUME_CONTEXT_LENGTH_SPECIFIED`](#scrub_data_output_flag_resume_context_length_specified)
- [`SECTION_ALL_ACCESS`](#section_all_access)
- [`SECTION_EXTEND_SIZE`](#section_extend_size)
- [`SECTION_MAP_EXECUTE`](#section_map_execute)
- [`SECTION_MAP_EXECUTE_EXPLICIT`](#section_map_execute_explicit)
- [`SECTION_MAP_READ`](#section_map_read)
- [`SECTION_MAP_WRITE`](#section_map_write)
- [`SECTION_QUERY`](#section_query)
- [`SECURITY_ANONYMOUS_LOGON_RID`](#security_anonymous_logon_rid)
- [`SECURITY_APPPOOL_ID_BASE_RID`](#security_apppool_id_base_rid)
- [`SECURITY_APPPOOL_ID_RID_COUNT`](#security_apppool_id_rid_count)
- [`SECURITY_APP_PACKAGE_AUTHORITY`](#security_app_package_authority)
- [`SECURITY_APP_PACKAGE_BASE_RID`](#security_app_package_base_rid)
- [`SECURITY_APP_PACKAGE_RID_COUNT`](#security_app_package_rid_count)
- [`SECURITY_AUTHENTICATED_USER_RID`](#security_authenticated_user_rid)
- [`SECURITY_AUTHENTICATION_AUTHORITY`](#security_authentication_authority)
- [`SECURITY_AUTHENTICATION_AUTHORITY_ASSERTED_RID`](#security_authentication_authority_asserted_rid)
- [`SECURITY_AUTHENTICATION_AUTHORITY_RID_COUNT`](#security_authentication_authority_rid_count)
- [`SECURITY_AUTHENTICATION_FRESH_KEY_AUTH_RID`](#security_authentication_fresh_key_auth_rid)
- [`SECURITY_AUTHENTICATION_KEY_PROPERTY_ATTESTATION_RID`](#security_authentication_key_property_attestation_rid)
- [`SECURITY_AUTHENTICATION_KEY_PROPERTY_MFA_RID`](#security_authentication_key_property_mfa_rid)
- [`SECURITY_AUTHENTICATION_KEY_TRUST_RID`](#security_authentication_key_trust_rid)
- [`SECURITY_AUTHENTICATION_SERVICE_ASSERTED_RID`](#security_authentication_service_asserted_rid)
- [`SECURITY_BATCH_RID`](#security_batch_rid)
- [`SECURITY_BUILTIN_APP_PACKAGE_RID_COUNT`](#security_builtin_app_package_rid_count)
- [`SECURITY_BUILTIN_CAPABILITY_RID_COUNT`](#security_builtin_capability_rid_count)
- [`SECURITY_BUILTIN_DOMAIN_RID`](#security_builtin_domain_rid)
- [`SECURITY_BUILTIN_PACKAGE_ANY_PACKAGE`](#security_builtin_package_any_package)
- [`SECURITY_BUILTIN_PACKAGE_ANY_RESTRICTED_PACKAGE`](#security_builtin_package_any_restricted_package)
- [`SECURITY_CAPABILITY_APPOINTMENTS`](#security_capability_appointments)
- [`SECURITY_CAPABILITY_APP_RID`](#security_capability_app_rid)
- [`SECURITY_CAPABILITY_BASE_RID`](#security_capability_base_rid)
- [`SECURITY_CAPABILITY_CONTACTS`](#security_capability_contacts)
- [`SECURITY_CAPABILITY_DOCUMENTS_LIBRARY`](#security_capability_documents_library)
- [`SECURITY_CAPABILITY_ENTERPRISE_AUTHENTICATION`](#security_capability_enterprise_authentication)
- [`SECURITY_CAPABILITY_INTERNET_CLIENT`](#security_capability_internet_client)
- [`SECURITY_CAPABILITY_INTERNET_CLIENT_SERVER`](#security_capability_internet_client_server)
- [`SECURITY_CAPABILITY_INTERNET_EXPLORER`](#security_capability_internet_explorer)
- [`SECURITY_CAPABILITY_MUSIC_LIBRARY`](#security_capability_music_library)
- [`SECURITY_CAPABILITY_PICTURES_LIBRARY`](#security_capability_pictures_library)
- [`SECURITY_CAPABILITY_PRIVATE_NETWORK_CLIENT_SERVER`](#security_capability_private_network_client_server)
- [`SECURITY_CAPABILITY_REMOVABLE_STORAGE`](#security_capability_removable_storage)
- [`SECURITY_CAPABILITY_RID_COUNT`](#security_capability_rid_count)
- [`SECURITY_CAPABILITY_SHARED_USER_CERTIFICATES`](#security_capability_shared_user_certificates)
- [`SECURITY_CAPABILITY_VIDEOS_LIBRARY`](#security_capability_videos_library)
- [`SECURITY_CCG_ID_BASE_RID`](#security_ccg_id_base_rid)
- [`SECURITY_CHILD_PACKAGE_RID_COUNT`](#security_child_package_rid_count)
- [`SECURITY_CLOUD_INFRASTRUCTURE_SERVICES_ID_BASE_RID`](#security_cloud_infrastructure_services_id_base_rid)
- [`SECURITY_CLOUD_INFRASTRUCTURE_SERVICES_ID_RID_COUNT`](#security_cloud_infrastructure_services_id_rid_count)
- [`SECURITY_COM_ID_BASE_RID`](#security_com_id_base_rid)
- [`SECURITY_CREATOR_GROUP_RID`](#security_creator_group_rid)
- [`SECURITY_CREATOR_GROUP_SERVER_RID`](#security_creator_group_server_rid)
- [`SECURITY_CREATOR_OWNER_RID`](#security_creator_owner_rid)
- [`SECURITY_CREATOR_OWNER_RIGHTS_RID`](#security_creator_owner_rights_rid)
- [`SECURITY_CREATOR_OWNER_SERVER_RID`](#security_creator_owner_server_rid)
- [`SECURITY_CREATOR_SID_AUTHORITY`](#security_creator_sid_authority)
- [`SECURITY_CRED_TYPE_BASE_RID`](#security_cred_type_base_rid)
- [`SECURITY_CRED_TYPE_RID_COUNT`](#security_cred_type_rid_count)
- [`SECURITY_CRED_TYPE_THIS_ORG_CERT_RID`](#security_cred_type_this_org_cert_rid)
- [`SECURITY_DASHOST_ID_BASE_RID`](#security_dashost_id_base_rid)
- [`SECURITY_DASHOST_ID_RID_COUNT`](#security_dashost_id_rid_count)
- [`SECURITY_DESCRIPTOR_MIN_LENGTH`](#security_descriptor_min_length)
- [`SECURITY_DESCRIPTOR_REVISION`](#security_descriptor_revision)
- [`SECURITY_DESCRIPTOR_REVISION1`](#security_descriptor_revision1)
- [`SECURITY_DIALUP_RID`](#security_dialup_rid)
- [`SECURITY_DYNAMIC_TRACKING`](#security_dynamic_tracking)
- [`SECURITY_ENTERPRISE_CONTROLLERS_RID`](#security_enterprise_controllers_rid)
- [`SECURITY_ENTERPRISE_READONLY_CONTROLLERS_RID`](#security_enterprise_readonly_controllers_rid)
- [`SECURITY_INSTALLER_CAPABILITY_RID_COUNT`](#security_installer_capability_rid_count)
- [`SECURITY_INSTALLER_GROUP_CAPABILITY_BASE`](#security_installer_group_capability_base)
- [`SECURITY_INSTALLER_GROUP_CAPABILITY_RID_COUNT`](#security_installer_group_capability_rid_count)
- [`SECURITY_INTERACTIVE_RID`](#security_interactive_rid)
- [`SECURITY_IUSER_RID`](#security_iuser_rid)
- [`SECURITY_LOCAL_ACCOUNT_AND_ADMIN_RID`](#security_local_account_and_admin_rid)
- [`SECURITY_LOCAL_ACCOUNT_RID`](#security_local_account_rid)
- [`SECURITY_LOCAL_LOGON_RID`](#security_local_logon_rid)
- [`SECURITY_LOCAL_RID`](#security_local_rid)
- [`SECURITY_LOCAL_SERVICE_RID`](#security_local_service_rid)
- [`SECURITY_LOCAL_SID_AUTHORITY`](#security_local_sid_authority)
- [`SECURITY_LOCAL_SYSTEM_RID`](#security_local_system_rid)
- [`SECURITY_LOGON_IDS_RID`](#security_logon_ids_rid)
- [`SECURITY_LOGON_IDS_RID_COUNT`](#security_logon_ids_rid_count)
- [`SECURITY_MANDATORY_HIGH_RID`](#security_mandatory_high_rid)
- [`SECURITY_MANDATORY_LABEL_AUTHORITY`](#security_mandatory_label_authority)
- [`SECURITY_MANDATORY_LOW_RID`](#security_mandatory_low_rid)
- [`SECURITY_MANDATORY_MAXIMUM_USER_RID`](#security_mandatory_maximum_user_rid)
- [`SECURITY_MANDATORY_MEDIUM_PLUS_RID`](#security_mandatory_medium_plus_rid)
- [`SECURITY_MANDATORY_MEDIUM_RID`](#security_mandatory_medium_rid)
- [`SECURITY_MANDATORY_SYSTEM_RID`](#security_mandatory_system_rid)
- [`SECURITY_MANDATORY_UNTRUSTED_RID`](#security_mandatory_untrusted_rid)
- [`SECURITY_MAX_ALWAYS_FILTERED`](#security_max_always_filtered)
- [`SECURITY_MAX_BASE_RID`](#security_max_base_rid)
- [`SECURITY_MAX_IMPERSONATION_LEVEL`](#security_max_impersonation_level)
- [`SECURITY_MAX_SID_SIZE`](#security_max_sid_size)
- [`SECURITY_MAX_SID_STRING_CHARACTERS`](#security_max_sid_string_characters)
- [`SECURITY_MIN_BASE_RID`](#security_min_base_rid)
- [`SECURITY_MIN_IMPERSONATION_LEVEL`](#security_min_impersonation_level)
- [`SECURITY_MIN_NEVER_FILTERED`](#security_min_never_filtered)
- [`SECURITY_NETWORK_RID`](#security_network_rid)
- [`SECURITY_NETWORK_SERVICE_RID`](#security_network_service_rid)
- [`SECURITY_NFS_ID_BASE_RID`](#security_nfs_id_base_rid)
- [`SECURITY_NON_UNIQUE_AUTHORITY`](#security_non_unique_authority)
- [`SECURITY_NT_AUTHORITY`](#security_nt_authority)
- [`SECURITY_NT_NON_UNIQUE`](#security_nt_non_unique)
- [`SECURITY_NT_NON_UNIQUE_SUB_AUTH_COUNT`](#security_nt_non_unique_sub_auth_count)
- [`SECURITY_NULL_RID`](#security_null_rid)
- [`SECURITY_NULL_SID_AUTHORITY`](#security_null_sid_authority)
- [`SECURITY_OTHER_ORGANIZATION_RID`](#security_other_organization_rid)
- [`SECURITY_PACKAGE_BASE_RID`](#security_package_base_rid)
- [`SECURITY_PACKAGE_DIGEST_RID`](#security_package_digest_rid)
- [`SECURITY_PACKAGE_NTLM_RID`](#security_package_ntlm_rid)
- [`SECURITY_PACKAGE_RID_COUNT`](#security_package_rid_count)
- [`SECURITY_PACKAGE_SCHANNEL_RID`](#security_package_schannel_rid)
- [`SECURITY_PARENT_PACKAGE_RID_COUNT`](#security_parent_package_rid_count)
- [`SECURITY_PRINCIPAL_SELF_RID`](#security_principal_self_rid)
- [`SECURITY_PROCESS_PROTECTION_LEVEL_APP_RID`](#security_process_protection_level_app_rid)
- [`SECURITY_PROCESS_PROTECTION_LEVEL_NONE_RID`](#security_process_protection_level_none_rid)
- [`SECURITY_PROCESS_PROTECTION_LEVEL_WINDOWS_RID`](#security_process_protection_level_windows_rid)
- [`SECURITY_PROCESS_PROTECTION_LEVEL_WINTCB_RID`](#security_process_protection_level_wintcb_rid)
- [`SECURITY_PROCESS_PROTECTION_TYPE_FULL_RID`](#security_process_protection_type_full_rid)
- [`SECURITY_PROCESS_PROTECTION_TYPE_LITE_RID`](#security_process_protection_type_lite_rid)
- [`SECURITY_PROCESS_PROTECTION_TYPE_NONE_RID`](#security_process_protection_type_none_rid)
- [`SECURITY_PROCESS_TRUST_AUTHORITY`](#security_process_trust_authority)
- [`SECURITY_PROCESS_TRUST_AUTHORITY_RID_COUNT`](#security_process_trust_authority_rid_count)
- [`SECURITY_PROXY_RID`](#security_proxy_rid)
- [`SECURITY_RDV_GFX_BASE_RID`](#security_rdv_gfx_base_rid)
- [`SECURITY_REMOTE_LOGON_RID`](#security_remote_logon_rid)
- [`SECURITY_RESERVED_ID_BASE_RID`](#security_reserved_id_base_rid)
- [`SECURITY_RESOURCE_MANAGER_AUTHORITY`](#security_resource_manager_authority)
- [`SECURITY_RESTRICTED_CODE_RID`](#security_restricted_code_rid)
- [`SECURITY_SCOPED_POLICY_ID_AUTHORITY`](#security_scoped_policy_id_authority)
- [`SECURITY_SERVER_LOGON_RID`](#security_server_logon_rid)
- [`SECURITY_SERVICE_ID_BASE_RID`](#security_service_id_base_rid)
- [`SECURITY_SERVICE_ID_RID_COUNT`](#security_service_id_rid_count)
- [`SECURITY_SERVICE_RID`](#security_service_rid)
- [`SECURITY_STATIC_TRACKING`](#security_static_tracking)
- [`SECURITY_TASK_ID_BASE_RID`](#security_task_id_base_rid)
- [`SECURITY_TERMINAL_SERVER_RID`](#security_terminal_server_rid)
- [`SECURITY_THIS_ORGANIZATION_RID`](#security_this_organization_rid)
- [`SECURITY_TRUSTED_INSTALLER_RID1`](#security_trusted_installer_rid1)
- [`SECURITY_TRUSTED_INSTALLER_RID2`](#security_trusted_installer_rid2)
- [`SECURITY_TRUSTED_INSTALLER_RID3`](#security_trusted_installer_rid3)
- [`SECURITY_TRUSTED_INSTALLER_RID4`](#security_trusted_installer_rid4)
- [`SECURITY_TRUSTED_INSTALLER_RID5`](#security_trusted_installer_rid5)
- [`SECURITY_UMFD_BASE_RID`](#security_umfd_base_rid)
- [`SECURITY_USERMANAGER_ID_BASE_RID`](#security_usermanager_id_base_rid)
- [`SECURITY_USERMANAGER_ID_RID_COUNT`](#security_usermanager_id_rid_count)
- [`SECURITY_USERMODEDRIVERHOST_ID_BASE_RID`](#security_usermodedriverhost_id_base_rid)
- [`SECURITY_USERMODEDRIVERHOST_ID_RID_COUNT`](#security_usermodedriverhost_id_rid_count)
- [`SECURITY_VIRTUALACCOUNT_ID_RID_COUNT`](#security_virtualaccount_id_rid_count)
- [`SECURITY_VIRTUALSERVER_ID_BASE_RID`](#security_virtualserver_id_base_rid)
- [`SECURITY_VIRTUALSERVER_ID_RID_COUNT`](#security_virtualserver_id_rid_count)
- [`SECURITY_WINDOWSMOBILE_ID_BASE_RID`](#security_windowsmobile_id_base_rid)
- [`SECURITY_WINDOW_MANAGER_BASE_RID`](#security_window_manager_base_rid)
- [`SECURITY_WINRM_ID_BASE_RID`](#security_winrm_id_base_rid)
- [`SECURITY_WINRM_ID_RID_COUNT`](#security_winrm_id_rid_count)
- [`SECURITY_WMIHOST_ID_BASE_RID`](#security_wmihost_id_base_rid)
- [`SECURITY_WMIHOST_ID_RID_COUNT`](#security_wmihost_id_rid_count)
- [`SECURITY_WORLD_RID`](#security_world_rid)
- [`SECURITY_WORLD_SID_AUTHORITY`](#security_world_sid_authority)
- [`SECURITY_WRITE_RESTRICTED_CODE_RID`](#security_write_restricted_code_rid)
- [`SEC_64K_PAGES`](#sec_64k_pages)
- [`SEC_COMMIT`](#sec_commit)
- [`SEC_FILE`](#sec_file)
- [`SEC_IMAGE`](#sec_image)
- [`SEC_IMAGE_NO_EXECUTE`](#sec_image_no_execute)
- [`SEC_LARGE_PAGES`](#sec_large_pages)
- [`SEC_NOCACHE`](#sec_nocache)
- [`SEC_PROTECTED_IMAGE`](#sec_protected_image)
- [`SEC_RESERVE`](#sec_reserve)
- [`SEC_WRITECOMBINE`](#sec_writecombine)
- [`SEF_AI_USE_EXTRA_PARAMS`](#sef_ai_use_extra_params)
- [`SEF_AVOID_OWNER_CHECK`](#sef_avoid_owner_check)
- [`SEF_AVOID_OWNER_RESTRICTION`](#sef_avoid_owner_restriction)
- [`SEF_AVOID_PRIVILEGE_CHECK`](#sef_avoid_privilege_check)
- [`SEF_DACL_AUTO_INHERIT`](#sef_dacl_auto_inherit)
- [`SEF_DEFAULT_DESCRIPTOR_FOR_OBJECT`](#sef_default_descriptor_for_object)
- [`SEF_DEFAULT_GROUP_FROM_PARENT`](#sef_default_group_from_parent)
- [`SEF_DEFAULT_OWNER_FROM_PARENT`](#sef_default_owner_from_parent)
- [`SEF_MACL_NO_EXECUTE_UP`](#sef_macl_no_execute_up)
- [`SEF_MACL_NO_READ_UP`](#sef_macl_no_read_up)
- [`SEF_MACL_NO_WRITE_UP`](#sef_macl_no_write_up)
- [`SEF_MACL_VALID_FLAGS`](#sef_macl_valid_flags)
- [`SEF_SACL_AUTO_INHERIT`](#sef_sacl_auto_inherit)
- [`SEMAPHORE_ALL_ACCESS`](#semaphore_all_access)
- [`SEMAPHORE_MODIFY_STATE`](#semaphore_modify_state)
- [`SERVERSILO_INITING`](#serversilo_initing)
- [`SERVERSILO_SHUTTING_DOWN`](#serversilo_shutting_down)
- [`SERVERSILO_STARTED`](#serversilo_started)
- [`SERVERSILO_TERMINATED`](#serversilo_terminated)
- [`SERVERSILO_TERMINATING`](#serversilo_terminating)
- [`SERVICE_ADAPTER`](#service_adapter)
- [`SERVICE_AUTO_START`](#service_auto_start)
- [`SERVICE_BOOT_START`](#service_boot_start)
- [`SERVICE_DEMAND_START`](#service_demand_start)
- [`SERVICE_DISABLED`](#service_disabled)
- [`SERVICE_DRIVER`](#service_driver)
- [`SERVICE_ERROR_CRITICAL`](#service_error_critical)
- [`SERVICE_ERROR_IGNORE`](#service_error_ignore)
- [`SERVICE_ERROR_NORMAL`](#service_error_normal)
- [`SERVICE_ERROR_SEVERE`](#service_error_severe)
- [`SERVICE_FILE_SYSTEM_DRIVER`](#service_file_system_driver)
- [`SERVICE_INTERACTIVE_PROCESS`](#service_interactive_process)
- [`SERVICE_KERNEL_DRIVER`](#service_kernel_driver)
- [`SERVICE_PKG_SERVICE`](#service_pkg_service)
- [`SERVICE_RECOGNIZER_DRIVER`](#service_recognizer_driver)
- [`SERVICE_SYSTEM_START`](#service_system_start)
- [`SERVICE_TYPE_ALL`](#service_type_all)
- [`SERVICE_USERSERVICE_INSTANCE`](#service_userservice_instance)
- [`SERVICE_USER_OWN_PROCESS`](#service_user_own_process)
- [`SERVICE_USER_SERVICE`](#service_user_service)
- [`SERVICE_USER_SHARE_PROCESS`](#service_user_share_process)
- [`SERVICE_WIN32`](#service_win32)
- [`SERVICE_WIN32_OWN_PROCESS`](#service_win32_own_process)
- [`SERVICE_WIN32_SHARE_PROCESS`](#service_win32_share_process)
- [`SESSION_ALL_ACCESS`](#session_all_access)
- [`SESSION_MODIFY_ACCESS`](#session_modify_access)
- [`SESSION_QUERY_ACCESS`](#session_query_access)
- [`SE_ACTIVATE_AS_USER_CAPABILITY`](#se_activate_as_user_capability)
- [`SE_ASSIGNPRIMARYTOKEN_NAME`](#se_assignprimarytoken_name)
- [`SE_AUDIT_NAME`](#se_audit_name)
- [`SE_BACKUP_NAME`](#se_backup_name)
- [`SE_CHANGE_NOTIFY_NAME`](#se_change_notify_name)
- [`SE_CONSTRAINED_IMPERSONATION_CAPABILITY`](#se_constrained_impersonation_capability)
- [`SE_CREATE_GLOBAL_NAME`](#se_create_global_name)
- [`SE_CREATE_PAGEFILE_NAME`](#se_create_pagefile_name)
- [`SE_CREATE_PERMANENT_NAME`](#se_create_permanent_name)
- [`SE_CREATE_SYMBOLIC_LINK_NAME`](#se_create_symbolic_link_name)
- [`SE_CREATE_TOKEN_NAME`](#se_create_token_name)
- [`SE_DACL_AUTO_INHERITED`](#se_dacl_auto_inherited)
- [`SE_DACL_AUTO_INHERIT_REQ`](#se_dacl_auto_inherit_req)
- [`SE_DACL_DEFAULTED`](#se_dacl_defaulted)
- [`SE_DACL_PRESENT`](#se_dacl_present)
- [`SE_DACL_PROTECTED`](#se_dacl_protected)
- [`SE_DEBUG_NAME`](#se_debug_name)
- [`SE_DELEGATE_SESSION_USER_IMPERSONATE_NAME`](#se_delegate_session_user_impersonate_name)
- [`SE_DEVELOPMENT_MODE_NETWORK_CAPABILITY`](#se_development_mode_network_capability)
- [`SE_ENABLE_DELEGATION_NAME`](#se_enable_delegation_name)
- [`SE_GROUP_DEFAULTED`](#se_group_defaulted)
- [`SE_GROUP_ENABLED`](#se_group_enabled)
- [`SE_GROUP_ENABLED_BY_DEFAULT`](#se_group_enabled_by_default)
- [`SE_GROUP_INTEGRITY`](#se_group_integrity)
- [`SE_GROUP_INTEGRITY_ENABLED`](#se_group_integrity_enabled)
- [`SE_GROUP_LOGON_ID`](#se_group_logon_id)
- [`SE_GROUP_MANDATORY`](#se_group_mandatory)
- [`SE_GROUP_OWNER`](#se_group_owner)
- [`SE_GROUP_RESOURCE`](#se_group_resource)
- [`SE_GROUP_USE_FOR_DENY_ONLY`](#se_group_use_for_deny_only)
- [`SE_GROUP_VALID_ATTRIBUTES`](#se_group_valid_attributes)
- [`SE_IMPERSONATE_NAME`](#se_impersonate_name)
- [`SE_INCREASE_QUOTA_NAME`](#se_increase_quota_name)
- [`SE_INC_BASE_PRIORITY_NAME`](#se_inc_base_priority_name)
- [`SE_INC_WORKING_SET_NAME`](#se_inc_working_set_name)
- [`SE_LOAD_DRIVER_NAME`](#se_load_driver_name)
- [`SE_LOCK_MEMORY_NAME`](#se_lock_memory_name)
- [`SE_MACHINE_ACCOUNT_NAME`](#se_machine_account_name)
- [`SE_MANAGE_VOLUME_NAME`](#se_manage_volume_name)
- [`SE_MUMA_CAPABILITY`](#se_muma_capability)
- [`SE_OWNER_DEFAULTED`](#se_owner_defaulted)
- [`SE_PRIVILEGE_ENABLED`](#se_privilege_enabled)
- [`SE_PRIVILEGE_ENABLED_BY_DEFAULT`](#se_privilege_enabled_by_default)
- [`SE_PRIVILEGE_REMOVED`](#se_privilege_removed)
- [`SE_PRIVILEGE_USED_FOR_ACCESS`](#se_privilege_used_for_access)
- [`SE_PRIVILEGE_VALID_ATTRIBUTES`](#se_privilege_valid_attributes)
- [`SE_PROF_SINGLE_PROCESS_NAME`](#se_prof_single_process_name)
- [`SE_RELABEL_NAME`](#se_relabel_name)
- [`SE_REMOTE_SHUTDOWN_NAME`](#se_remote_shutdown_name)
- [`SE_RESTORE_NAME`](#se_restore_name)
- [`SE_RM_CONTROL_VALID`](#se_rm_control_valid)
- [`SE_SACL_AUTO_INHERITED`](#se_sacl_auto_inherited)
- [`SE_SACL_AUTO_INHERIT_REQ`](#se_sacl_auto_inherit_req)
- [`SE_SACL_DEFAULTED`](#se_sacl_defaulted)
- [`SE_SACL_PRESENT`](#se_sacl_present)
- [`SE_SACL_PROTECTED`](#se_sacl_protected)
- [`SE_SECURITY_DESCRIPTOR_FLAG_NO_ACCESS_FILTER_ACE`](#se_security_descriptor_flag_no_access_filter_ace)
- [`SE_SECURITY_DESCRIPTOR_FLAG_NO_LABEL_ACE`](#se_security_descriptor_flag_no_label_ace)
- [`SE_SECURITY_DESCRIPTOR_FLAG_NO_OWNER_ACE`](#se_security_descriptor_flag_no_owner_ace)
- [`SE_SECURITY_DESCRIPTOR_VALID_FLAGS`](#se_security_descriptor_valid_flags)
- [`SE_SECURITY_NAME`](#se_security_name)
- [`SE_SELF_RELATIVE`](#se_self_relative)
- [`SE_SESSION_IMPERSONATION_CAPABILITY`](#se_session_impersonation_capability)
- [`SE_SHUTDOWN_NAME`](#se_shutdown_name)
- [`SE_SIGNING_LEVEL_ANTIMALWARE`](#se_signing_level_antimalware)
- [`SE_SIGNING_LEVEL_AUTHENTICODE`](#se_signing_level_authenticode)
- [`SE_SIGNING_LEVEL_CUSTOM_1`](#se_signing_level_custom_1)
- [`SE_SIGNING_LEVEL_CUSTOM_2`](#se_signing_level_custom_2)
- [`SE_SIGNING_LEVEL_CUSTOM_3`](#se_signing_level_custom_3)
- [`SE_SIGNING_LEVEL_CUSTOM_4`](#se_signing_level_custom_4)
- [`SE_SIGNING_LEVEL_CUSTOM_5`](#se_signing_level_custom_5)
- [`SE_SIGNING_LEVEL_CUSTOM_6`](#se_signing_level_custom_6)
- [`SE_SIGNING_LEVEL_CUSTOM_7`](#se_signing_level_custom_7)
- [`SE_SIGNING_LEVEL_DYNAMIC_CODEGEN`](#se_signing_level_dynamic_codegen)
- [`SE_SIGNING_LEVEL_ENTERPRISE`](#se_signing_level_enterprise)
- [`SE_SIGNING_LEVEL_MICROSOFT`](#se_signing_level_microsoft)
- [`SE_SIGNING_LEVEL_STORE`](#se_signing_level_store)
- [`SE_SIGNING_LEVEL_UNCHECKED`](#se_signing_level_unchecked)
- [`SE_SIGNING_LEVEL_UNSIGNED`](#se_signing_level_unsigned)
- [`SE_SIGNING_LEVEL_WINDOWS`](#se_signing_level_windows)
- [`SE_SIGNING_LEVEL_WINDOWS_TCB`](#se_signing_level_windows_tcb)
- [`SE_SYNC_AGENT_NAME`](#se_sync_agent_name)
- [`SE_SYSTEMTIME_NAME`](#se_systemtime_name)
- [`SE_SYSTEM_ENVIRONMENT_NAME`](#se_system_environment_name)
- [`SE_SYSTEM_PROFILE_NAME`](#se_system_profile_name)
- [`SE_TAKE_OWNERSHIP_NAME`](#se_take_ownership_name)
- [`SE_TCB_NAME`](#se_tcb_name)
- [`SE_TIME_ZONE_NAME`](#se_time_zone_name)
- [`SE_TRUSTED_CREDMAN_ACCESS_NAME`](#se_trusted_credman_access_name)
- [`SE_UNDOCK_NAME`](#se_undock_name)
- [`SE_UNSOLICITED_INPUT_NAME`](#se_unsolicited_input_name)
- [`SID_HASH_SIZE`](#sid_hash_size)
- [`SID_MAX_SUB_AUTHORITIES`](#sid_max_sub_authorities)
- [`SID_RECOMMENDED_SUB_AUTHORITIES`](#sid_recommended_sub_authorities)
- [`SID_REVISION`](#sid_revision)
- [`SIZEOF_RFPO_DATA`](#sizeof_rfpo_data)
- [`SMB_CCF_APP_INSTANCE_EA_NAME`](#smb_ccf_app_instance_ea_name)
- [`SORT_CHINESE_BIG5`](#sort_chinese_big5)
- [`SORT_CHINESE_BOPOMOFO`](#sort_chinese_bopomofo)
- [`SORT_CHINESE_PRC`](#sort_chinese_prc)
- [`SORT_CHINESE_PRCP`](#sort_chinese_prcp)
- [`SORT_CHINESE_RADICALSTROKE`](#sort_chinese_radicalstroke)
- [`SORT_CHINESE_UNICODE`](#sort_chinese_unicode)
- [`SORT_DEFAULT`](#sort_default)
- [`SORT_GEORGIAN_MODERN`](#sort_georgian_modern)
- [`SORT_GEORGIAN_TRADITIONAL`](#sort_georgian_traditional)
- [`SORT_GERMAN_PHONE_BOOK`](#sort_german_phone_book)
- [`SORT_HUNGARIAN_DEFAULT`](#sort_hungarian_default)
- [`SORT_HUNGARIAN_TECHNICAL`](#sort_hungarian_technical)
- [`SORT_INVARIANT_MATH`](#sort_invariant_math)
- [`SORT_JAPANESE_RADICALSTROKE`](#sort_japanese_radicalstroke)
- [`SORT_JAPANESE_UNICODE`](#sort_japanese_unicode)
- [`SORT_JAPANESE_XJIS`](#sort_japanese_xjis)
- [`SORT_KOREAN_KSC`](#sort_korean_ksc)
- [`SORT_KOREAN_UNICODE`](#sort_korean_unicode)
- [`SPECIFIC_RIGHTS_ALL`](#specific_rights_all)
- [`STANDARD_RIGHTS_ALL`](#standard_rights_all)
- [`STANDARD_RIGHTS_EXECUTE`](#standard_rights_execute)
- [`STANDARD_RIGHTS_READ`](#standard_rights_read)
- [`STANDARD_RIGHTS_REQUIRED`](#standard_rights_required)
- [`STANDARD_RIGHTS_WRITE`](#standard_rights_write)
- [`STATUS_ABANDONED_WAIT_0`](#status_abandoned_wait_0)
- [`STATUS_ACCESS_VIOLATION`](#status_access_violation)
- [`STATUS_ARRAY_BOUNDS_EXCEEDED`](#status_array_bounds_exceeded)
- [`STATUS_ASSERTION_FAILURE`](#status_assertion_failure)
- [`STATUS_BREAKPOINT`](#status_breakpoint)
- [`STATUS_CONTROL_C_EXIT`](#status_control_c_exit)
- [`STATUS_DATATYPE_MISALIGNMENT`](#status_datatype_misalignment)
- [`STATUS_DLL_INIT_FAILED`](#status_dll_init_failed)
- [`STATUS_DLL_NOT_FOUND`](#status_dll_not_found)
- [`STATUS_ENTRYPOINT_NOT_FOUND`](#status_entrypoint_not_found)
- [`STATUS_FATAL_APP_EXIT`](#status_fatal_app_exit)
- [`STATUS_FLOAT_DENORMAL_OPERAND`](#status_float_denormal_operand)
- [`STATUS_FLOAT_DIVIDE_BY_ZERO`](#status_float_divide_by_zero)
- [`STATUS_FLOAT_INEXACT_RESULT`](#status_float_inexact_result)
- [`STATUS_FLOAT_INVALID_OPERATION`](#status_float_invalid_operation)
- [`STATUS_FLOAT_MULTIPLE_FAULTS`](#status_float_multiple_faults)
- [`STATUS_FLOAT_MULTIPLE_TRAPS`](#status_float_multiple_traps)
- [`STATUS_FLOAT_OVERFLOW`](#status_float_overflow)
- [`STATUS_FLOAT_STACK_CHECK`](#status_float_stack_check)
- [`STATUS_FLOAT_UNDERFLOW`](#status_float_underflow)
- [`STATUS_GUARD_PAGE_VIOLATION`](#status_guard_page_violation)
- [`STATUS_HEAP_CORRUPTION`](#status_heap_corruption)
- [`STATUS_ILLEGAL_INSTRUCTION`](#status_illegal_instruction)
- [`STATUS_INTEGER_DIVIDE_BY_ZERO`](#status_integer_divide_by_zero)
- [`STATUS_INTEGER_OVERFLOW`](#status_integer_overflow)
- [`STATUS_INVALID_CRUNTIME_PARAMETER`](#status_invalid_cruntime_parameter)
- [`STATUS_INVALID_DISPOSITION`](#status_invalid_disposition)
- [`STATUS_INVALID_HANDLE`](#status_invalid_handle)
- [`STATUS_INVALID_PARAMETER`](#status_invalid_parameter)
- [`STATUS_IN_PAGE_ERROR`](#status_in_page_error)
- [`STATUS_LONGJUMP`](#status_longjump)
- [`STATUS_NONCONTINUABLE_EXCEPTION`](#status_noncontinuable_exception)
- [`STATUS_NO_MEMORY`](#status_no_memory)
- [`STATUS_ORDINAL_NOT_FOUND`](#status_ordinal_not_found)
- [`STATUS_PENDING`](#status_pending)
- [`STATUS_PRIVILEGED_INSTRUCTION`](#status_privileged_instruction)
- [`STATUS_REG_NAT_CONSUMPTION`](#status_reg_nat_consumption)
- [`STATUS_SEGMENT_NOTIFICATION`](#status_segment_notification)
- [`STATUS_SINGLE_STEP`](#status_single_step)
- [`STATUS_STACK_BUFFER_OVERRUN`](#status_stack_buffer_overrun)
- [`STATUS_STACK_OVERFLOW`](#status_stack_overflow)
- [`STATUS_SXS_EARLY_DEACTIVATION`](#status_sxs_early_deactivation)
- [`STATUS_SXS_INVALID_DEACTIVATION`](#status_sxs_invalid_deactivation)
- [`STATUS_TIMEOUT`](#status_timeout)
- [`STATUS_UNWIND_CONSOLIDATE`](#status_unwind_consolidate)
- [`STATUS_USER_APC`](#status_user_apc)
- [`STATUS_WAIT_0`](#status_wait_0)
- [`SUBLANG_AFRIKAANS_SOUTH_AFRICA`](#sublang_afrikaans_south_africa)
- [`SUBLANG_ALBANIAN_ALBANIA`](#sublang_albanian_albania)
- [`SUBLANG_ALSATIAN_FRANCE`](#sublang_alsatian_france)
- [`SUBLANG_AMHARIC_ETHIOPIA`](#sublang_amharic_ethiopia)
- [`SUBLANG_ARABIC_ALGERIA`](#sublang_arabic_algeria)
- [`SUBLANG_ARABIC_BAHRAIN`](#sublang_arabic_bahrain)
- [`SUBLANG_ARABIC_EGYPT`](#sublang_arabic_egypt)
- [`SUBLANG_ARABIC_IRAQ`](#sublang_arabic_iraq)
- [`SUBLANG_ARABIC_JORDAN`](#sublang_arabic_jordan)
- [`SUBLANG_ARABIC_KUWAIT`](#sublang_arabic_kuwait)
- [`SUBLANG_ARABIC_LEBANON`](#sublang_arabic_lebanon)
- [`SUBLANG_ARABIC_LIBYA`](#sublang_arabic_libya)
- [`SUBLANG_ARABIC_MOROCCO`](#sublang_arabic_morocco)
- [`SUBLANG_ARABIC_OMAN`](#sublang_arabic_oman)
- [`SUBLANG_ARABIC_QATAR`](#sublang_arabic_qatar)
- [`SUBLANG_ARABIC_SAUDI_ARABIA`](#sublang_arabic_saudi_arabia)
- [`SUBLANG_ARABIC_SYRIA`](#sublang_arabic_syria)
- [`SUBLANG_ARABIC_TUNISIA`](#sublang_arabic_tunisia)
- [`SUBLANG_ARABIC_UAE`](#sublang_arabic_uae)
- [`SUBLANG_ARABIC_YEMEN`](#sublang_arabic_yemen)
- [`SUBLANG_ARMENIAN_ARMENIA`](#sublang_armenian_armenia)
- [`SUBLANG_ASSAMESE_INDIA`](#sublang_assamese_india)
- [`SUBLANG_AZERBAIJANI_AZERBAIJAN_CYRILLIC`](#sublang_azerbaijani_azerbaijan_cyrillic)
- [`SUBLANG_AZERBAIJANI_AZERBAIJAN_LATIN`](#sublang_azerbaijani_azerbaijan_latin)
- [`SUBLANG_AZERI_CYRILLIC`](#sublang_azeri_cyrillic)
- [`SUBLANG_AZERI_LATIN`](#sublang_azeri_latin)
- [`SUBLANG_BANGLA_BANGLADESH`](#sublang_bangla_bangladesh)
- [`SUBLANG_BANGLA_INDIA`](#sublang_bangla_india)
- [`SUBLANG_BASHKIR_RUSSIA`](#sublang_bashkir_russia)
- [`SUBLANG_BASQUE_BASQUE`](#sublang_basque_basque)
- [`SUBLANG_BELARUSIAN_BELARUS`](#sublang_belarusian_belarus)
- [`SUBLANG_BENGALI_BANGLADESH`](#sublang_bengali_bangladesh)
- [`SUBLANG_BENGALI_INDIA`](#sublang_bengali_india)
- [`SUBLANG_BOSNIAN_BOSNIA_HERZEGOVINA_CYRILLIC`](#sublang_bosnian_bosnia_herzegovina_cyrillic)
- [`SUBLANG_BOSNIAN_BOSNIA_HERZEGOVINA_LATIN`](#sublang_bosnian_bosnia_herzegovina_latin)
- [`SUBLANG_BRETON_FRANCE`](#sublang_breton_france)
- [`SUBLANG_BULGARIAN_BULGARIA`](#sublang_bulgarian_bulgaria)
- [`SUBLANG_CATALAN_CATALAN`](#sublang_catalan_catalan)
- [`SUBLANG_CENTRAL_KURDISH_IRAQ`](#sublang_central_kurdish_iraq)
- [`SUBLANG_CHEROKEE_CHEROKEE`](#sublang_cherokee_cherokee)
- [`SUBLANG_CHINESE_HONGKONG`](#sublang_chinese_hongkong)
- [`SUBLANG_CHINESE_MACAU`](#sublang_chinese_macau)
- [`SUBLANG_CHINESE_SIMPLIFIED`](#sublang_chinese_simplified)
- [`SUBLANG_CHINESE_SINGAPORE`](#sublang_chinese_singapore)
- [`SUBLANG_CHINESE_TRADITIONAL`](#sublang_chinese_traditional)
- [`SUBLANG_CORSICAN_FRANCE`](#sublang_corsican_france)
- [`SUBLANG_CROATIAN_BOSNIA_HERZEGOVINA_LATIN`](#sublang_croatian_bosnia_herzegovina_latin)
- [`SUBLANG_CROATIAN_CROATIA`](#sublang_croatian_croatia)
- [`SUBLANG_CUSTOM_DEFAULT`](#sublang_custom_default)
- [`SUBLANG_CUSTOM_UNSPECIFIED`](#sublang_custom_unspecified)
- [`SUBLANG_CZECH_CZECH_REPUBLIC`](#sublang_czech_czech_republic)
- [`SUBLANG_DANISH_DENMARK`](#sublang_danish_denmark)
- [`SUBLANG_DARI_AFGHANISTAN`](#sublang_dari_afghanistan)
- [`SUBLANG_DEFAULT`](#sublang_default)
- [`SUBLANG_DIVEHI_MALDIVES`](#sublang_divehi_maldives)
- [`SUBLANG_DUTCH`](#sublang_dutch)
- [`SUBLANG_DUTCH_BELGIAN`](#sublang_dutch_belgian)
- [`SUBLANG_ENGLISH_AUS`](#sublang_english_aus)
- [`SUBLANG_ENGLISH_BELIZE`](#sublang_english_belize)
- [`SUBLANG_ENGLISH_CAN`](#sublang_english_can)
- [`SUBLANG_ENGLISH_CARIBBEAN`](#sublang_english_caribbean)
- [`SUBLANG_ENGLISH_EIRE`](#sublang_english_eire)
- [`SUBLANG_ENGLISH_INDIA`](#sublang_english_india)
- [`SUBLANG_ENGLISH_JAMAICA`](#sublang_english_jamaica)
- [`SUBLANG_ENGLISH_MALAYSIA`](#sublang_english_malaysia)
- [`SUBLANG_ENGLISH_NZ`](#sublang_english_nz)
- [`SUBLANG_ENGLISH_PHILIPPINES`](#sublang_english_philippines)
- [`SUBLANG_ENGLISH_SINGAPORE`](#sublang_english_singapore)
- [`SUBLANG_ENGLISH_SOUTH_AFRICA`](#sublang_english_south_africa)
- [`SUBLANG_ENGLISH_TRINIDAD`](#sublang_english_trinidad)
- [`SUBLANG_ENGLISH_UK`](#sublang_english_uk)
- [`SUBLANG_ENGLISH_US`](#sublang_english_us)
- [`SUBLANG_ENGLISH_ZIMBABWE`](#sublang_english_zimbabwe)
- [`SUBLANG_ESTONIAN_ESTONIA`](#sublang_estonian_estonia)
- [`SUBLANG_FAEROESE_FAROE_ISLANDS`](#sublang_faeroese_faroe_islands)
- [`SUBLANG_FILIPINO_PHILIPPINES`](#sublang_filipino_philippines)
- [`SUBLANG_FINNISH_FINLAND`](#sublang_finnish_finland)
- [`SUBLANG_FRENCH`](#sublang_french)
- [`SUBLANG_FRENCH_BELGIAN`](#sublang_french_belgian)
- [`SUBLANG_FRENCH_CANADIAN`](#sublang_french_canadian)
- [`SUBLANG_FRENCH_LUXEMBOURG`](#sublang_french_luxembourg)
- [`SUBLANG_FRENCH_MONACO`](#sublang_french_monaco)
- [`SUBLANG_FRENCH_SWISS`](#sublang_french_swiss)
- [`SUBLANG_FRISIAN_NETHERLANDS`](#sublang_frisian_netherlands)
- [`SUBLANG_FULAH_SENEGAL`](#sublang_fulah_senegal)
- [`SUBLANG_GALICIAN_GALICIAN`](#sublang_galician_galician)
- [`SUBLANG_GEORGIAN_GEORGIA`](#sublang_georgian_georgia)
- [`SUBLANG_GERMAN`](#sublang_german)
- [`SUBLANG_GERMAN_AUSTRIAN`](#sublang_german_austrian)
- [`SUBLANG_GERMAN_LIECHTENSTEIN`](#sublang_german_liechtenstein)
- [`SUBLANG_GERMAN_LUXEMBOURG`](#sublang_german_luxembourg)
- [`SUBLANG_GERMAN_SWISS`](#sublang_german_swiss)
- [`SUBLANG_GREEK_GREECE`](#sublang_greek_greece)
- [`SUBLANG_GREENLANDIC_GREENLAND`](#sublang_greenlandic_greenland)
- [`SUBLANG_GUJARATI_INDIA`](#sublang_gujarati_india)
- [`SUBLANG_HAUSA_NIGERIA_LATIN`](#sublang_hausa_nigeria_latin)
- [`SUBLANG_HAWAIIAN_US`](#sublang_hawaiian_us)
- [`SUBLANG_HEBREW_ISRAEL`](#sublang_hebrew_israel)
- [`SUBLANG_HINDI_INDIA`](#sublang_hindi_india)
- [`SUBLANG_HUNGARIAN_HUNGARY`](#sublang_hungarian_hungary)
- [`SUBLANG_ICELANDIC_ICELAND`](#sublang_icelandic_iceland)
- [`SUBLANG_IGBO_NIGERIA`](#sublang_igbo_nigeria)
- [`SUBLANG_INDONESIAN_INDONESIA`](#sublang_indonesian_indonesia)
- [`SUBLANG_INUKTITUT_CANADA`](#sublang_inuktitut_canada)
- [`SUBLANG_INUKTITUT_CANADA_LATIN`](#sublang_inuktitut_canada_latin)
- [`SUBLANG_IRISH_IRELAND`](#sublang_irish_ireland)
- [`SUBLANG_ITALIAN`](#sublang_italian)
- [`SUBLANG_ITALIAN_SWISS`](#sublang_italian_swiss)
- [`SUBLANG_JAPANESE_JAPAN`](#sublang_japanese_japan)
- [`SUBLANG_KANNADA_INDIA`](#sublang_kannada_india)
- [`SUBLANG_KASHMIRI_INDIA`](#sublang_kashmiri_india)
- [`SUBLANG_KASHMIRI_SASIA`](#sublang_kashmiri_sasia)
- [`SUBLANG_KAZAK_KAZAKHSTAN`](#sublang_kazak_kazakhstan)
- [`SUBLANG_KHMER_CAMBODIA`](#sublang_khmer_cambodia)
- [`SUBLANG_KICHE_GUATEMALA`](#sublang_kiche_guatemala)
- [`SUBLANG_KINYARWANDA_RWANDA`](#sublang_kinyarwanda_rwanda)
- [`SUBLANG_KONKANI_INDIA`](#sublang_konkani_india)
- [`SUBLANG_KOREAN`](#sublang_korean)
- [`SUBLANG_KYRGYZ_KYRGYZSTAN`](#sublang_kyrgyz_kyrgyzstan)
- [`SUBLANG_LAO_LAO`](#sublang_lao_lao)
- [`SUBLANG_LATVIAN_LATVIA`](#sublang_latvian_latvia)
- [`SUBLANG_LITHUANIAN`](#sublang_lithuanian)
- [`SUBLANG_LOWER_SORBIAN_GERMANY`](#sublang_lower_sorbian_germany)
- [`SUBLANG_LUXEMBOURGISH_LUXEMBOURG`](#sublang_luxembourgish_luxembourg)
- [`SUBLANG_MACEDONIAN_MACEDONIA`](#sublang_macedonian_macedonia)
- [`SUBLANG_MALAYALAM_INDIA`](#sublang_malayalam_india)
- [`SUBLANG_MALAY_BRUNEI_DARUSSALAM`](#sublang_malay_brunei_darussalam)
- [`SUBLANG_MALAY_MALAYSIA`](#sublang_malay_malaysia)
- [`SUBLANG_MALTESE_MALTA`](#sublang_maltese_malta)
- [`SUBLANG_MAORI_NEW_ZEALAND`](#sublang_maori_new_zealand)
- [`SUBLANG_MAPUDUNGUN_CHILE`](#sublang_mapudungun_chile)
- [`SUBLANG_MARATHI_INDIA`](#sublang_marathi_india)
- [`SUBLANG_MOHAWK_MOHAWK`](#sublang_mohawk_mohawk)
- [`SUBLANG_MONGOLIAN_CYRILLIC_MONGOLIA`](#sublang_mongolian_cyrillic_mongolia)
- [`SUBLANG_MONGOLIAN_PRC`](#sublang_mongolian_prc)
- [`SUBLANG_NEPALI_INDIA`](#sublang_nepali_india)
- [`SUBLANG_NEPALI_NEPAL`](#sublang_nepali_nepal)
- [`SUBLANG_NEUTRAL`](#sublang_neutral)
- [`SUBLANG_NORWEGIAN_BOKMAL`](#sublang_norwegian_bokmal)
- [`SUBLANG_NORWEGIAN_NYNORSK`](#sublang_norwegian_nynorsk)
- [`SUBLANG_OCCITAN_FRANCE`](#sublang_occitan_france)
- [`SUBLANG_ODIA_INDIA`](#sublang_odia_india)
- [`SUBLANG_ORIYA_INDIA`](#sublang_oriya_india)
- [`SUBLANG_PASHTO_AFGHANISTAN`](#sublang_pashto_afghanistan)
- [`SUBLANG_PERSIAN_IRAN`](#sublang_persian_iran)
- [`SUBLANG_POLISH_POLAND`](#sublang_polish_poland)
- [`SUBLANG_PORTUGUESE`](#sublang_portuguese)
- [`SUBLANG_PORTUGUESE_BRAZILIAN`](#sublang_portuguese_brazilian)
- [`SUBLANG_PULAR_SENEGAL`](#sublang_pular_senegal)
- [`SUBLANG_PUNJABI_INDIA`](#sublang_punjabi_india)
- [`SUBLANG_PUNJABI_PAKISTAN`](#sublang_punjabi_pakistan)
- [`SUBLANG_QUECHUA_BOLIVIA`](#sublang_quechua_bolivia)
- [`SUBLANG_QUECHUA_ECUADOR`](#sublang_quechua_ecuador)
- [`SUBLANG_QUECHUA_PERU`](#sublang_quechua_peru)
- [`SUBLANG_ROMANIAN_ROMANIA`](#sublang_romanian_romania)
- [`SUBLANG_ROMANSH_SWITZERLAND`](#sublang_romansh_switzerland)
- [`SUBLANG_RUSSIAN_RUSSIA`](#sublang_russian_russia)
- [`SUBLANG_SAKHA_RUSSIA`](#sublang_sakha_russia)
- [`SUBLANG_SAMI_INARI_FINLAND`](#sublang_sami_inari_finland)
- [`SUBLANG_SAMI_LULE_NORWAY`](#sublang_sami_lule_norway)
- [`SUBLANG_SAMI_LULE_SWEDEN`](#sublang_sami_lule_sweden)
- [`SUBLANG_SAMI_NORTHERN_FINLAND`](#sublang_sami_northern_finland)
- [`SUBLANG_SAMI_NORTHERN_NORWAY`](#sublang_sami_northern_norway)
- [`SUBLANG_SAMI_NORTHERN_SWEDEN`](#sublang_sami_northern_sweden)
- [`SUBLANG_SAMI_SKOLT_FINLAND`](#sublang_sami_skolt_finland)
- [`SUBLANG_SAMI_SOUTHERN_NORWAY`](#sublang_sami_southern_norway)
- [`SUBLANG_SAMI_SOUTHERN_SWEDEN`](#sublang_sami_southern_sweden)
- [`SUBLANG_SANSKRIT_INDIA`](#sublang_sanskrit_india)
- [`SUBLANG_SCOTTISH_GAELIC`](#sublang_scottish_gaelic)
- [`SUBLANG_SERBIAN_BOSNIA_HERZEGOVINA_CYRILLIC`](#sublang_serbian_bosnia_herzegovina_cyrillic)
- [`SUBLANG_SERBIAN_BOSNIA_HERZEGOVINA_LATIN`](#sublang_serbian_bosnia_herzegovina_latin)
- [`SUBLANG_SERBIAN_CROATIA`](#sublang_serbian_croatia)
- [`SUBLANG_SERBIAN_CYRILLIC`](#sublang_serbian_cyrillic)
- [`SUBLANG_SERBIAN_LATIN`](#sublang_serbian_latin)
- [`SUBLANG_SERBIAN_MONTENEGRO_CYRILLIC`](#sublang_serbian_montenegro_cyrillic)
- [`SUBLANG_SERBIAN_MONTENEGRO_LATIN`](#sublang_serbian_montenegro_latin)
- [`SUBLANG_SERBIAN_SERBIA_CYRILLIC`](#sublang_serbian_serbia_cyrillic)
- [`SUBLANG_SERBIAN_SERBIA_LATIN`](#sublang_serbian_serbia_latin)
- [`SUBLANG_SINDHI_AFGHANISTAN`](#sublang_sindhi_afghanistan)
- [`SUBLANG_SINDHI_INDIA`](#sublang_sindhi_india)
- [`SUBLANG_SINDHI_PAKISTAN`](#sublang_sindhi_pakistan)
- [`SUBLANG_SINHALESE_SRI_LANKA`](#sublang_sinhalese_sri_lanka)
- [`SUBLANG_SLOVAK_SLOVAKIA`](#sublang_slovak_slovakia)
- [`SUBLANG_SLOVENIAN_SLOVENIA`](#sublang_slovenian_slovenia)
- [`SUBLANG_SOTHO_NORTHERN_SOUTH_AFRICA`](#sublang_sotho_northern_south_africa)
- [`SUBLANG_SPANISH`](#sublang_spanish)
- [`SUBLANG_SPANISH_ARGENTINA`](#sublang_spanish_argentina)
- [`SUBLANG_SPANISH_BOLIVIA`](#sublang_spanish_bolivia)
- [`SUBLANG_SPANISH_CHILE`](#sublang_spanish_chile)
- [`SUBLANG_SPANISH_COLOMBIA`](#sublang_spanish_colombia)
- [`SUBLANG_SPANISH_COSTA_RICA`](#sublang_spanish_costa_rica)
- [`SUBLANG_SPANISH_DOMINICAN_REPUBLIC`](#sublang_spanish_dominican_republic)
- [`SUBLANG_SPANISH_ECUADOR`](#sublang_spanish_ecuador)
- [`SUBLANG_SPANISH_EL_SALVADOR`](#sublang_spanish_el_salvador)
- [`SUBLANG_SPANISH_GUATEMALA`](#sublang_spanish_guatemala)
- [`SUBLANG_SPANISH_HONDURAS`](#sublang_spanish_honduras)
- [`SUBLANG_SPANISH_MEXICAN`](#sublang_spanish_mexican)
- [`SUBLANG_SPANISH_MODERN`](#sublang_spanish_modern)
- [`SUBLANG_SPANISH_NICARAGUA`](#sublang_spanish_nicaragua)
- [`SUBLANG_SPANISH_PANAMA`](#sublang_spanish_panama)
- [`SUBLANG_SPANISH_PARAGUAY`](#sublang_spanish_paraguay)
- [`SUBLANG_SPANISH_PERU`](#sublang_spanish_peru)
- [`SUBLANG_SPANISH_PUERTO_RICO`](#sublang_spanish_puerto_rico)
- [`SUBLANG_SPANISH_URUGUAY`](#sublang_spanish_uruguay)
- [`SUBLANG_SPANISH_US`](#sublang_spanish_us)
- [`SUBLANG_SPANISH_VENEZUELA`](#sublang_spanish_venezuela)
- [`SUBLANG_SWAHILI_KENYA`](#sublang_swahili_kenya)
- [`SUBLANG_SWEDISH`](#sublang_swedish)
- [`SUBLANG_SWEDISH_FINLAND`](#sublang_swedish_finland)
- [`SUBLANG_SYRIAC_SYRIA`](#sublang_syriac_syria)
- [`SUBLANG_SYS_DEFAULT`](#sublang_sys_default)
- [`SUBLANG_TAJIK_TAJIKISTAN`](#sublang_tajik_tajikistan)
- [`SUBLANG_TAMAZIGHT_ALGERIA_LATIN`](#sublang_tamazight_algeria_latin)
- [`SUBLANG_TAMAZIGHT_MOROCCO_TIFINAGH`](#sublang_tamazight_morocco_tifinagh)
- [`SUBLANG_TAMIL_INDIA`](#sublang_tamil_india)
- [`SUBLANG_TAMIL_SRI_LANKA`](#sublang_tamil_sri_lanka)
- [`SUBLANG_TATAR_RUSSIA`](#sublang_tatar_russia)
- [`SUBLANG_TELUGU_INDIA`](#sublang_telugu_india)
- [`SUBLANG_THAI_THAILAND`](#sublang_thai_thailand)
- [`SUBLANG_TIBETAN_PRC`](#sublang_tibetan_prc)
- [`SUBLANG_TIGRIGNA_ERITREA`](#sublang_tigrigna_eritrea)
- [`SUBLANG_TIGRINYA_ERITREA`](#sublang_tigrinya_eritrea)
- [`SUBLANG_TIGRINYA_ETHIOPIA`](#sublang_tigrinya_ethiopia)
- [`SUBLANG_TSWANA_BOTSWANA`](#sublang_tswana_botswana)
- [`SUBLANG_TSWANA_SOUTH_AFRICA`](#sublang_tswana_south_africa)
- [`SUBLANG_TURKISH_TURKEY`](#sublang_turkish_turkey)
- [`SUBLANG_TURKMEN_TURKMENISTAN`](#sublang_turkmen_turkmenistan)
- [`SUBLANG_UIGHUR_PRC`](#sublang_uighur_prc)
- [`SUBLANG_UI_CUSTOM_DEFAULT`](#sublang_ui_custom_default)
- [`SUBLANG_UKRAINIAN_UKRAINE`](#sublang_ukrainian_ukraine)
- [`SUBLANG_UPPER_SORBIAN_GERMANY`](#sublang_upper_sorbian_germany)
- [`SUBLANG_URDU_INDIA`](#sublang_urdu_india)
- [`SUBLANG_URDU_PAKISTAN`](#sublang_urdu_pakistan)
- [`SUBLANG_UZBEK_CYRILLIC`](#sublang_uzbek_cyrillic)
- [`SUBLANG_UZBEK_LATIN`](#sublang_uzbek_latin)
- [`SUBLANG_VALENCIAN_VALENCIA`](#sublang_valencian_valencia)
- [`SUBLANG_VIETNAMESE_VIETNAM`](#sublang_vietnamese_vietnam)
- [`SUBLANG_WELSH_UNITED_KINGDOM`](#sublang_welsh_united_kingdom)
- [`SUBLANG_WOLOF_SENEGAL`](#sublang_wolof_senegal)
- [`SUBLANG_XHOSA_SOUTH_AFRICA`](#sublang_xhosa_south_africa)
- [`SUBLANG_YAKUT_RUSSIA`](#sublang_yakut_russia)
- [`SUBLANG_YI_PRC`](#sublang_yi_prc)
- [`SUBLANG_YORUBA_NIGERIA`](#sublang_yoruba_nigeria)
- [`SUBLANG_ZULU_SOUTH_AFRICA`](#sublang_zulu_south_africa)
- [`SUCCESSFUL_ACCESS_ACE_FLAG`](#successful_access_ace_flag)
- [`SYNCHRONIZE`](#synchronize)
- [`SYSTEM_ACCESS_FILTER_ACE_TYPE`](#system_access_filter_ace_type)
- [`SYSTEM_ACCESS_FILTER_NOCONSTRAINT_MASK`](#system_access_filter_noconstraint_mask)
- [`SYSTEM_ACCESS_FILTER_VALID_MASK`](#system_access_filter_valid_mask)
- [`SYSTEM_ALARM_ACE_TYPE`](#system_alarm_ace_type)
- [`SYSTEM_ALARM_CALLBACK_ACE_TYPE`](#system_alarm_callback_ace_type)
- [`SYSTEM_ALARM_CALLBACK_OBJECT_ACE_TYPE`](#system_alarm_callback_object_ace_type)
- [`SYSTEM_ALARM_OBJECT_ACE_TYPE`](#system_alarm_object_ace_type)
- [`SYSTEM_AUDIT_ACE_TYPE`](#system_audit_ace_type)
- [`SYSTEM_AUDIT_CALLBACK_ACE_TYPE`](#system_audit_callback_ace_type)
- [`SYSTEM_AUDIT_CALLBACK_OBJECT_ACE_TYPE`](#system_audit_callback_object_ace_type)
- [`SYSTEM_AUDIT_OBJECT_ACE_TYPE`](#system_audit_object_ace_type)
- [`SYSTEM_CACHE_ALIGNMENT_SIZE`](#system_cache_alignment_size)
- [`SYSTEM_CPU_SET_INFORMATION_ALLOCATED`](#system_cpu_set_information_allocated)
- [`SYSTEM_CPU_SET_INFORMATION_ALLOCATED_TO_TARGET_PROCESS`](#system_cpu_set_information_allocated_to_target_process)
- [`SYSTEM_CPU_SET_INFORMATION_PARKED`](#system_cpu_set_information_parked)
- [`SYSTEM_CPU_SET_INFORMATION_REALTIME`](#system_cpu_set_information_realtime)
- [`SYSTEM_LUID`](#system_luid)
- [`SYSTEM_MANDATORY_LABEL_ACE_TYPE`](#system_mandatory_label_ace_type)
- [`SYSTEM_MANDATORY_LABEL_NO_EXECUTE_UP`](#system_mandatory_label_no_execute_up)
- [`SYSTEM_MANDATORY_LABEL_NO_READ_UP`](#system_mandatory_label_no_read_up)
- [`SYSTEM_MANDATORY_LABEL_NO_WRITE_UP`](#system_mandatory_label_no_write_up)
- [`SYSTEM_MANDATORY_LABEL_VALID_MASK`](#system_mandatory_label_valid_mask)
- [`SYSTEM_PROCESS_TRUST_LABEL_ACE_TYPE`](#system_process_trust_label_ace_type)
- [`SYSTEM_PROCESS_TRUST_LABEL_VALID_MASK`](#system_process_trust_label_valid_mask)
- [`SYSTEM_PROCESS_TRUST_NOCONSTRAINT_MASK`](#system_process_trust_noconstraint_mask)
- [`SYSTEM_RESOURCE_ATTRIBUTE_ACE_TYPE`](#system_resource_attribute_ace_type)
- [`SYSTEM_SCOPED_POLICY_ID_ACE_TYPE`](#system_scoped_policy_id_ace_type)
- [`ScreenOff`](#screenoff)
- [`SeImageSignatureCache`](#seimagesignaturecache)
- [`SeImageSignatureCatalogCached`](#seimagesignaturecatalogcached)
- [`SeImageSignatureCatalogHint`](#seimagesignaturecataloghint)
- [`SeImageSignatureCatalogNotCached`](#seimagesignaturecatalognotcached)
- [`SeImageSignatureEmbedded`](#seimagesignatureembedded)
- [`SeImageSignatureNone`](#seimagesignaturenone)
- [`SeImageSignaturePackageCatalog`](#seimagesignaturepackagecatalog)
- [`SeLearningModeInvalidType`](#selearningmodeinvalidtype)
- [`SeLearningModeMax`](#selearningmodemax)
- [`SeLearningModeSettings`](#selearningmodesettings)
- [`SecurityAnonymous`](#securityanonymous)
- [`SecurityDelegation`](#securitydelegation)
- [`SecurityIdentification`](#securityidentification)
- [`SecurityImpersonation`](#securityimpersonation)
- [`SessionConnectNotification`](#sessionconnectnotification)
- [`SessionDisplayState`](#sessiondisplaystate)
- [`SessionLockState`](#sessionlockstate)
- [`SessionPowerCleanup`](#sessionpowercleanup)
- [`SessionPowerInit`](#sessionpowerinit)
- [`SessionRITState`](#sessionritstate)
- [`SetPowerSettingValue`](#setpowersettingvalue)
- [`SetShutdownSelectedTime`](#setshutdownselectedtime)
- [`SevereError`](#severeerror)
- [`SharedVirtualDiskCDPSnapshotsSupported`](#sharedvirtualdiskcdpsnapshotssupported)
- [`SharedVirtualDiskHandleStateFileShared`](#sharedvirtualdiskhandlestatefileshared)
- [`SharedVirtualDiskHandleStateHandleShared`](#sharedvirtualdiskhandlestatehandleshared)
- [`SharedVirtualDiskHandleStateNone`](#sharedvirtualdiskhandlestatenone)
- [`SharedVirtualDiskSnapshotsSupported`](#sharedvirtualdisksnapshotssupported)
- [`SharedVirtualDisksSupported`](#sharedvirtualdiskssupported)
- [`SharedVirtualDisksUnsupported`](#sharedvirtualdisksunsupported)
- [`SidTypeAlias`](#sidtypealias)
- [`SidTypeComputer`](#sidtypecomputer)
- [`SidTypeDeletedAccount`](#sidtypedeletedaccount)
- [`SidTypeDomain`](#sidtypedomain)
- [`SidTypeGroup`](#sidtypegroup)
- [`SidTypeInvalid`](#sidtypeinvalid)
- [`SidTypeLabel`](#sidtypelabel)
- [`SidTypeLogonSession`](#sidtypelogonsession)
- [`SidTypeUnknown`](#sidtypeunknown)
- [`SidTypeUser`](#sidtypeuser)
- [`SidTypeWellKnownGroup`](#sidtypewellknowngroup)
- [`SuspendResumeInvocation`](#suspendresumeinvocation)
- [`SystemBatteryState`](#systembatterystate)
- [`SystemBatteryStatePrecise`](#systembatterystateprecise)
- [`SystemExecutionState`](#systemexecutionstate)
- [`SystemHiberFileInformation`](#systemhiberfileinformation)
- [`SystemHiberFileSize`](#systemhiberfilesize)
- [`SystemHiberFileType`](#systemhiberfiletype)
- [`SystemHiberbootState`](#systemhiberbootstate)
- [`SystemLoad`](#systemload)
- [`SystemMonitorHiberBootPowerOff`](#systemmonitorhiberbootpoweroff)
- [`SystemPowerCapabilities`](#systempowercapabilities)
- [`SystemPowerInformation`](#systempowerinformation)
- [`SystemPowerLoggingEntry`](#systempowerloggingentry)
- [`SystemPowerPolicyAc`](#systempowerpolicyac)
- [`SystemPowerPolicyCurrent`](#systempowerpolicycurrent)
- [`SystemPowerPolicyDc`](#systempowerpolicydc)
- [`SystemPowerStateHandler`](#systempowerstatehandler)
- [`SystemPowerStateLogging`](#systempowerstatelogging)
- [`SystemPowerStateNotifyHandler`](#systempowerstatenotifyhandler)
- [`SystemReserveHiberFile`](#systemreservehiberfile)
- [`SystemVideoState`](#systemvideostate)
- [`SystemWakeSource`](#systemwakesource)
- [`TAPE_ABSOLUTE_BLOCK`](#tape_absolute_block)
- [`TAPE_ABSOLUTE_POSITION`](#tape_absolute_position)
- [`TAPE_CHECK_FOR_DRIVE_PROBLEM`](#tape_check_for_drive_problem)
- [`TAPE_DRIVE_ABSOLUTE_BLK`](#tape_drive_absolute_blk)
- [`TAPE_DRIVE_ABS_BLK_IMMED`](#tape_drive_abs_blk_immed)
- [`TAPE_DRIVE_CLEAN_REQUESTS`](#tape_drive_clean_requests)
- [`TAPE_DRIVE_COMPRESSION`](#tape_drive_compression)
- [`TAPE_DRIVE_ECC`](#tape_drive_ecc)
- [`TAPE_DRIVE_EJECT_MEDIA`](#tape_drive_eject_media)
- [`TAPE_DRIVE_END_OF_DATA`](#tape_drive_end_of_data)
- [`TAPE_DRIVE_EOT_WZ_SIZE`](#tape_drive_eot_wz_size)
- [`TAPE_DRIVE_ERASE_BOP_ONLY`](#tape_drive_erase_bop_only)
- [`TAPE_DRIVE_ERASE_IMMEDIATE`](#tape_drive_erase_immediate)
- [`TAPE_DRIVE_ERASE_LONG`](#tape_drive_erase_long)
- [`TAPE_DRIVE_ERASE_SHORT`](#tape_drive_erase_short)
- [`TAPE_DRIVE_FILEMARKS`](#tape_drive_filemarks)
- [`TAPE_DRIVE_FIXED`](#tape_drive_fixed)
- [`TAPE_DRIVE_FIXED_BLOCK`](#tape_drive_fixed_block)
- [`TAPE_DRIVE_FORMAT`](#tape_drive_format)
- [`TAPE_DRIVE_FORMAT_IMMEDIATE`](#tape_drive_format_immediate)
- [`TAPE_DRIVE_GET_ABSOLUTE_BLK`](#tape_drive_get_absolute_blk)
- [`TAPE_DRIVE_GET_LOGICAL_BLK`](#tape_drive_get_logical_blk)
- [`TAPE_DRIVE_HIGH_FEATURES`](#tape_drive_high_features)
- [`TAPE_DRIVE_INITIATOR`](#tape_drive_initiator)
- [`TAPE_DRIVE_LOAD_UNLD_IMMED`](#tape_drive_load_unld_immed)
- [`TAPE_DRIVE_LOAD_UNLOAD`](#tape_drive_load_unload)
- [`TAPE_DRIVE_LOCK_UNLK_IMMED`](#tape_drive_lock_unlk_immed)
- [`TAPE_DRIVE_LOCK_UNLOCK`](#tape_drive_lock_unlock)
- [`TAPE_DRIVE_LOGICAL_BLK`](#tape_drive_logical_blk)
- [`TAPE_DRIVE_LOG_BLK_IMMED`](#tape_drive_log_blk_immed)
- [`TAPE_DRIVE_PADDING`](#tape_drive_padding)
- [`TAPE_DRIVE_RELATIVE_BLKS`](#tape_drive_relative_blks)
- [`TAPE_DRIVE_REPORT_SMKS`](#tape_drive_report_smks)
- [`TAPE_DRIVE_RESERVED_BIT`](#tape_drive_reserved_bit)
- [`TAPE_DRIVE_REVERSE_POSITION`](#tape_drive_reverse_position)
- [`TAPE_DRIVE_REWIND_IMMEDIATE`](#tape_drive_rewind_immediate)
- [`TAPE_DRIVE_SELECT`](#tape_drive_select)
- [`TAPE_DRIVE_SEQUENTIAL_FMKS`](#tape_drive_sequential_fmks)
- [`TAPE_DRIVE_SEQUENTIAL_SMKS`](#tape_drive_sequential_smks)
- [`TAPE_DRIVE_SETMARKS`](#tape_drive_setmarks)
- [`TAPE_DRIVE_SET_BLOCK_SIZE`](#tape_drive_set_block_size)
- [`TAPE_DRIVE_SET_CMP_BOP_ONLY`](#tape_drive_set_cmp_bop_only)
- [`TAPE_DRIVE_SET_COMPRESSION`](#tape_drive_set_compression)
- [`TAPE_DRIVE_SET_ECC`](#tape_drive_set_ecc)
- [`TAPE_DRIVE_SET_EOT_WZ_SIZE`](#tape_drive_set_eot_wz_size)
- [`TAPE_DRIVE_SET_PADDING`](#tape_drive_set_padding)
- [`TAPE_DRIVE_SET_REPORT_SMKS`](#tape_drive_set_report_smks)
- [`TAPE_DRIVE_SPACE_IMMEDIATE`](#tape_drive_space_immediate)
- [`TAPE_DRIVE_TAPE_CAPACITY`](#tape_drive_tape_capacity)
- [`TAPE_DRIVE_TAPE_REMAINING`](#tape_drive_tape_remaining)
- [`TAPE_DRIVE_TENSION`](#tape_drive_tension)
- [`TAPE_DRIVE_TENSION_IMMED`](#tape_drive_tension_immed)
- [`TAPE_DRIVE_VARIABLE_BLOCK`](#tape_drive_variable_block)
- [`TAPE_DRIVE_WRITE_FILEMARKS`](#tape_drive_write_filemarks)
- [`TAPE_DRIVE_WRITE_LONG_FMKS`](#tape_drive_write_long_fmks)
- [`TAPE_DRIVE_WRITE_MARK_IMMED`](#tape_drive_write_mark_immed)
- [`TAPE_DRIVE_WRITE_PROTECT`](#tape_drive_write_protect)
- [`TAPE_DRIVE_WRITE_SETMARKS`](#tape_drive_write_setmarks)
- [`TAPE_DRIVE_WRITE_SHORT_FMKS`](#tape_drive_write_short_fmks)
- [`TAPE_ERASE_LONG`](#tape_erase_long)
- [`TAPE_ERASE_SHORT`](#tape_erase_short)
- [`TAPE_FILEMARKS`](#tape_filemarks)
- [`TAPE_FIXED_PARTITIONS`](#tape_fixed_partitions)
- [`TAPE_FORMAT`](#tape_format)
- [`TAPE_INITIATOR_PARTITIONS`](#tape_initiator_partitions)
- [`TAPE_LOAD`](#tape_load)
- [`TAPE_LOCK`](#tape_lock)
- [`TAPE_LOGICAL_BLOCK`](#tape_logical_block)
- [`TAPE_LOGICAL_POSITION`](#tape_logical_position)
- [`TAPE_LONG_FILEMARKS`](#tape_long_filemarks)
- [`TAPE_PSEUDO_LOGICAL_BLOCK`](#tape_pseudo_logical_block)
- [`TAPE_PSEUDO_LOGICAL_POSITION`](#tape_pseudo_logical_position)
- [`TAPE_QUERY_DEVICE_ERROR_DATA`](#tape_query_device_error_data)
- [`TAPE_QUERY_DRIVE_PARAMETERS`](#tape_query_drive_parameters)
- [`TAPE_QUERY_IO_ERROR_DATA`](#tape_query_io_error_data)
- [`TAPE_QUERY_MEDIA_CAPACITY`](#tape_query_media_capacity)
- [`TAPE_REWIND`](#tape_rewind)
- [`TAPE_SELECT_PARTITIONS`](#tape_select_partitions)
- [`TAPE_SETMARKS`](#tape_setmarks)
- [`TAPE_SHORT_FILEMARKS`](#tape_short_filemarks)
- [`TAPE_SPACE_END_OF_DATA`](#tape_space_end_of_data)
- [`TAPE_SPACE_FILEMARKS`](#tape_space_filemarks)
- [`TAPE_SPACE_RELATIVE_BLOCKS`](#tape_space_relative_blocks)
- [`TAPE_SPACE_SEQUENTIAL_FMKS`](#tape_space_sequential_fmks)
- [`TAPE_SPACE_SEQUENTIAL_SMKS`](#tape_space_sequential_smks)
- [`TAPE_SPACE_SETMARKS`](#tape_space_setmarks)
- [`TAPE_TENSION`](#tape_tension)
- [`TAPE_UNLOAD`](#tape_unload)
- [`TAPE_UNLOCK`](#tape_unlock)
- [`THREAD_ALL_ACCESS`](#thread_all_access)
- [`THREAD_BASE_PRIORITY_IDLE`](#thread_base_priority_idle)
- [`THREAD_BASE_PRIORITY_LOWRT`](#thread_base_priority_lowrt)
- [`THREAD_BASE_PRIORITY_MAX`](#thread_base_priority_max)
- [`THREAD_BASE_PRIORITY_MIN`](#thread_base_priority_min)
- [`THREAD_DIRECT_IMPERSONATION`](#thread_direct_impersonation)
- [`THREAD_DYNAMIC_CODE_ALLOW`](#thread_dynamic_code_allow)
- [`THREAD_GET_CONTEXT`](#thread_get_context)
- [`THREAD_IMPERSONATE`](#thread_impersonate)
- [`THREAD_PROFILING_FLAG_DISPATCH`](#thread_profiling_flag_dispatch)
- [`THREAD_QUERY_INFORMATION`](#thread_query_information)
- [`THREAD_QUERY_LIMITED_INFORMATION`](#thread_query_limited_information)
- [`THREAD_RESUME`](#thread_resume)
- [`THREAD_SET_CONTEXT`](#thread_set_context)
- [`THREAD_SET_INFORMATION`](#thread_set_information)
- [`THREAD_SET_LIMITED_INFORMATION`](#thread_set_limited_information)
- [`THREAD_SET_THREAD_TOKEN`](#thread_set_thread_token)
- [`THREAD_SUSPEND_RESUME`](#thread_suspend_resume)
- [`THREAD_TERMINATE`](#thread_terminate)
- [`TIMER_ALL_ACCESS`](#timer_all_access)
- [`TIMER_MODIFY_STATE`](#timer_modify_state)
- [`TIMER_QUERY_STATE`](#timer_query_state)
- [`TIME_ZONE_ID_DAYLIGHT`](#time_zone_id_daylight)
- [`TIME_ZONE_ID_STANDARD`](#time_zone_id_standard)
- [`TIME_ZONE_ID_UNKNOWN`](#time_zone_id_unknown)
- [`TLS_MINIMUM_AVAILABLE`](#tls_minimum_available)
- [`TOKEN_ACCESS_PSEUDO_HANDLE`](#token_access_pseudo_handle)
- [`TOKEN_ACCESS_PSEUDO_HANDLE_WIN8`](#token_access_pseudo_handle_win8)
- [`TOKEN_ADJUST_DEFAULT`](#token_adjust_default)
- [`TOKEN_ADJUST_GROUPS`](#token_adjust_groups)
- [`TOKEN_ADJUST_PRIVILEGES`](#token_adjust_privileges)
- [`TOKEN_ADJUST_SESSIONID`](#token_adjust_sessionid)
- [`TOKEN_ALL_ACCESS`](#token_all_access)
- [`TOKEN_ALL_ACCESS_P`](#token_all_access_p)
- [`TOKEN_ASSIGN_PRIMARY`](#token_assign_primary)
- [`TOKEN_DUPLICATE`](#token_duplicate)
- [`TOKEN_EXECUTE`](#token_execute)
- [`TOKEN_IMPERSONATE`](#token_impersonate)
- [`TOKEN_MANDATORY_POLICY_NEW_PROCESS_MIN`](#token_mandatory_policy_new_process_min)
- [`TOKEN_MANDATORY_POLICY_NO_WRITE_UP`](#token_mandatory_policy_no_write_up)
- [`TOKEN_MANDATORY_POLICY_OFF`](#token_mandatory_policy_off)
- [`TOKEN_MANDATORY_POLICY_VALID_MASK`](#token_mandatory_policy_valid_mask)
- [`TOKEN_QUERY`](#token_query)
- [`TOKEN_QUERY_SOURCE`](#token_query_source)
- [`TOKEN_READ`](#token_read)
- [`TOKEN_SOURCE_LENGTH`](#token_source_length)
- [`TOKEN_TRUST_CONSTRAINT_MASK`](#token_trust_constraint_mask)
- [`TOKEN_WRITE`](#token_write)
- [`TP_CALLBACK_PRIORITY_COUNT`](#tp_callback_priority_count)
- [`TP_CALLBACK_PRIORITY_HIGH`](#tp_callback_priority_high)
- [`TP_CALLBACK_PRIORITY_INVALID`](#tp_callback_priority_invalid)
- [`TP_CALLBACK_PRIORITY_LOW`](#tp_callback_priority_low)
- [`TP_CALLBACK_PRIORITY_NORMAL`](#tp_callback_priority_normal)
- [`TRANSACTIONMANAGER_ALL_ACCESS`](#transactionmanager_all_access)
- [`TRANSACTIONMANAGER_BIND_TRANSACTION`](#transactionmanager_bind_transaction)
- [`TRANSACTIONMANAGER_CREATE_RM`](#transactionmanager_create_rm)
- [`TRANSACTIONMANAGER_GENERIC_EXECUTE`](#transactionmanager_generic_execute)
- [`TRANSACTIONMANAGER_GENERIC_READ`](#transactionmanager_generic_read)
- [`TRANSACTIONMANAGER_GENERIC_WRITE`](#transactionmanager_generic_write)
- [`TRANSACTIONMANAGER_QUERY_INFORMATION`](#transactionmanager_query_information)
- [`TRANSACTIONMANAGER_RECOVER`](#transactionmanager_recover)
- [`TRANSACTIONMANAGER_RENAME`](#transactionmanager_rename)
- [`TRANSACTIONMANAGER_SET_INFORMATION`](#transactionmanager_set_information)
- [`TRANSACTION_ALL_ACCESS`](#transaction_all_access)
- [`TRANSACTION_COMMIT`](#transaction_commit)
- [`TRANSACTION_ENLIST`](#transaction_enlist)
- [`TRANSACTION_GENERIC_EXECUTE`](#transaction_generic_execute)
- [`TRANSACTION_GENERIC_READ`](#transaction_generic_read)
- [`TRANSACTION_GENERIC_WRITE`](#transaction_generic_write)
- [`TRANSACTION_PROPAGATE`](#transaction_propagate)
- [`TRANSACTION_QUERY_INFORMATION`](#transaction_query_information)
- [`TRANSACTION_RESOURCE_MANAGER_RIGHTS`](#transaction_resource_manager_rights)
- [`TRANSACTION_RIGHT_RESERVED1`](#transaction_right_reserved1)
- [`TRANSACTION_ROLLBACK`](#transaction_rollback)
- [`TRANSACTION_SET_INFORMATION`](#transaction_set_information)
- [`TRUST_PROTECTED_FILTER_ACE_FLAG`](#trust_protected_filter_ace_flag)
- [`TapeDriveCleanDriveNow`](#tapedrivecleandrivenow)
- [`TapeDriveHardwareError`](#tapedrivehardwareerror)
- [`TapeDriveMediaLifeExpired`](#tapedrivemedialifeexpired)
- [`TapeDriveProblemNone`](#tapedriveproblemnone)
- [`TapeDriveReadError`](#tapedrivereaderror)
- [`TapeDriveReadWarning`](#tapedrivereadwarning)
- [`TapeDriveReadWriteError`](#tapedrivereadwriteerror)
- [`TapeDriveReadWriteWarning`](#tapedrivereadwritewarning)
- [`TapeDriveScsiConnectionError`](#tapedrivescsiconnectionerror)
- [`TapeDriveSnappedTape`](#tapedrivesnappedtape)
- [`TapeDriveTimetoClean`](#tapedrivetimetoclean)
- [`TapeDriveUnsupportedMedia`](#tapedriveunsupportedmedia)
- [`TapeDriveWriteError`](#tapedrivewriteerror)
- [`TapeDriveWriteWarning`](#tapedrivewritewarning)
- [`ThermalEvent`](#thermalevent)
- [`ThermalStandby`](#thermalstandby)
- [`TokenAccessInformation`](#tokenaccessinformation)
- [`TokenAppContainerNumber`](#tokenappcontainernumber)
- [`TokenAppContainerSid`](#tokenappcontainersid)
- [`TokenAuditPolicy`](#tokenauditpolicy)
- [`TokenBnoIsolation`](#tokenbnoisolation)
- [`TokenCapabilities`](#tokencapabilities)
- [`TokenDefaultDacl`](#tokendefaultdacl)
- [`TokenDeviceClaimAttributes`](#tokendeviceclaimattributes)
- [`TokenDeviceGroups`](#tokendevicegroups)
- [`TokenElevation`](#tokenelevation)
- [`TokenElevationType`](#tokenelevationtype)
- [`TokenElevationTypeDefault`](#tokenelevationtypedefault)
- [`TokenElevationTypeFull`](#tokenelevationtypefull)
- [`TokenElevationTypeLimited`](#tokenelevationtypelimited)
- [`TokenGroups`](#tokengroups)
- [`TokenGroupsAndPrivileges`](#tokengroupsandprivileges)
- [`TokenHasRestrictions`](#tokenhasrestrictions)
- [`TokenImpersonation`](#tokenimpersonation)
- [`TokenImpersonationLevel`](#tokenimpersonationlevel)
- [`TokenIntegrityLevel`](#tokenintegritylevel)
- [`TokenIsAppContainer`](#tokenisappcontainer)
- [`TokenIsRestricted`](#tokenisrestricted)
- [`TokenLinkedToken`](#tokenlinkedtoken)
- [`TokenLogonSid`](#tokenlogonsid)
- [`TokenMandatoryPolicy`](#tokenmandatorypolicy)
- [`TokenOrigin`](#tokenorigin)
- [`TokenOwner`](#tokenowner)
- [`TokenPrimary`](#tokenprimary)
- [`TokenPrimaryGroup`](#tokenprimarygroup)
- [`TokenPrivateNameSpace`](#tokenprivatenamespace)
- [`TokenPrivileges`](#tokenprivileges)
- [`TokenProcessTrustLevel`](#tokenprocesstrustlevel)
- [`TokenRestrictedDeviceClaimAttributes`](#tokenrestricteddeviceclaimattributes)
- [`TokenRestrictedDeviceGroups`](#tokenrestricteddevicegroups)
- [`TokenRestrictedSids`](#tokenrestrictedsids)
- [`TokenRestrictedUserClaimAttributes`](#tokenrestricteduserclaimattributes)
- [`TokenSandBoxInert`](#tokensandboxinert)
- [`TokenSecurityAttributes`](#tokensecurityattributes)
- [`TokenSessionId`](#tokensessionid)
- [`TokenSessionReference`](#tokensessionreference)
- [`TokenSingletonAttributes`](#tokensingletonattributes)
- [`TokenSource`](#tokensource)
- [`TokenStatistics`](#tokenstatistics)
- [`TokenType`](#tokentype)
- [`TokenUIAccess`](#tokenuiaccess)
- [`TokenUser`](#tokenuser)
- [`TokenUserClaimAttributes`](#tokenuserclaimattributes)
- [`TokenVirtualizationAllowed`](#tokenvirtualizationallowed)
- [`TokenVirtualizationEnabled`](#tokenvirtualizationenabled)
- [`ToleranceHigh`](#tolerancehigh)
- [`ToleranceIntervalLong`](#toleranceintervallong)
- [`ToleranceIntervalMedium`](#toleranceintervalmedium)
- [`ToleranceIntervalShort`](#toleranceintervalshort)
- [`ToleranceLow`](#tolerancelow)
- [`ToleranceMedium`](#tolerancemedium)
- [`TraceApplicationPowerMessage`](#traceapplicationpowermessage)
- [`TraceApplicationPowerMessageEnd`](#traceapplicationpowermessageend)
- [`TraceServicePowerMessage`](#traceservicepowermessage)
- [`TransactionBasicInformation`](#transactionbasicinformation)
- [`TransactionBindInformation`](#transactionbindinformation)
- [`TransactionDTCPrivateInformation`](#transactiondtcprivateinformation)
- [`TransactionEnlistmentInformation`](#transactionenlistmentinformation)
- [`TransactionManagerBasicInformation`](#transactionmanagerbasicinformation)
- [`TransactionManagerLogInformation`](#transactionmanagerloginformation)
- [`TransactionManagerLogPathInformation`](#transactionmanagerlogpathinformation)
- [`TransactionManagerOldestTransactionInformation`](#transactionmanageroldesttransactioninformation)
- [`TransactionManagerOnlineProbeInformation`](#transactionmanageronlineprobeinformation)
- [`TransactionManagerRecoveryInformation`](#transactionmanagerrecoveryinformation)
- [`TransactionOutcomeAborted`](#transactionoutcomeaborted)
- [`TransactionOutcomeCommitted`](#transactionoutcomecommitted)
- [`TransactionOutcomeUndetermined`](#transactionoutcomeundetermined)
- [`TransactionPropertiesInformation`](#transactionpropertiesinformation)
- [`TransactionStateCommittedNotify`](#transactionstatecommittednotify)
- [`TransactionStateIndoubt`](#transactionstateindoubt)
- [`TransactionStateNormal`](#transactionstatenormal)
- [`TransactionSuperiorEnlistmentInformation`](#transactionsuperiorenlistmentinformation)
- [`UCSCHAR_INVALID_CHARACTER`](#ucschar_invalid_character)
- [`UNICODE_NULL`](#unicode_null)
- [`UNICODE_STRING_MAX_BYTES`](#unicode_string_max_bytes)
- [`UNICODE_STRING_MAX_CHARS`](#unicode_string_max_chars)
- [`UNIFIEDBUILDREVISION_KEY`](#unifiedbuildrevision_key)
- [`UNIFIEDBUILDREVISION_MIN`](#unifiedbuildrevision_min)
- [`UNIFIEDBUILDREVISION_VALUE`](#unifiedbuildrevision_value)
- [`UNPROTECTED_DACL_SECURITY_INFORMATION`](#unprotected_dacl_security_information)
- [`UNPROTECTED_SACL_SECURITY_INFORMATION`](#unprotected_sacl_security_information)
- [`UNSPECIFIED_COMPARTMENT_ID`](#unspecified_compartment_id)
- [`UNWIND_HISTORY_TABLE_SIZE`](#unwind_history_table_size)
- [`UNW_FLAG_CHAININFO`](#unw_flag_chaininfo)
- [`UNW_FLAG_EHANDLER`](#unw_flag_ehandler)
- [`UNW_FLAG_NHANDLER`](#unw_flag_nhandler)
- [`UNW_FLAG_NO_EPILOGUE`](#unw_flag_no_epilogue)
- [`UNW_FLAG_UHANDLER`](#unw_flag_uhandler)
- [`UmsSchedulerStartup`](#umsschedulerstartup)
- [`UmsSchedulerThreadBlocked`](#umsschedulerthreadblocked)
- [`UmsSchedulerThreadYield`](#umsschedulerthreadyield)
- [`UmsThreadAffinity`](#umsthreadaffinity)
- [`UmsThreadInvalidInfoClass`](#umsthreadinvalidinfoclass)
- [`UmsThreadIsSuspended`](#umsthreadissuspended)
- [`UmsThreadIsTerminated`](#umsthreadisterminated)
- [`UmsThreadMaxInfoClass`](#umsthreadmaxinfoclass)
- [`UmsThreadPriority`](#umsthreadpriority)
- [`UmsThreadTeb`](#umsthreadteb)
- [`UmsThreadUserContext`](#umsthreadusercontext)
- [`UpdateBlackBoxRecorder`](#updateblackboxrecorder)
- [`UserNotPresent`](#usernotpresent)
- [`UserPresence`](#userpresence)
- [`UserPresent`](#userpresent)
- [`UserUnknown`](#userunknown)
- [`VALID_INHERIT_FLAGS`](#valid_inherit_flags)
- [`VER_AND`](#ver_and)
- [`VER_BUILDNUMBER`](#ver_buildnumber)
- [`VER_CONDITION_MASK`](#ver_condition_mask)
- [`VER_EQUAL`](#ver_equal)
- [`VER_GREATER`](#ver_greater)
- [`VER_GREATER_EQUAL`](#ver_greater_equal)
- [`VER_LESS`](#ver_less)
- [`VER_LESS_EQUAL`](#ver_less_equal)
- [`VER_MAJORVERSION`](#ver_majorversion)
- [`VER_MINORVERSION`](#ver_minorversion)
- [`VER_NT_DOMAIN_CONTROLLER`](#ver_nt_domain_controller)
- [`VER_NT_SERVER`](#ver_nt_server)
- [`VER_NT_WORKSTATION`](#ver_nt_workstation)
- [`VER_NUM_BITS_PER_CONDITION_MASK`](#ver_num_bits_per_condition_mask)
- [`VER_OR`](#ver_or)
- [`VER_PLATFORMID`](#ver_platformid)
- [`VER_PLATFORM_WIN32_NT`](#ver_platform_win32_nt)
- [`VER_PLATFORM_WIN32_WINDOWS`](#ver_platform_win32_windows)
- [`VER_PLATFORM_WIN32s`](#ver_platform_win32s)
- [`VER_PRODUCT_TYPE`](#ver_product_type)
- [`VER_SERVER_NT`](#ver_server_nt)
- [`VER_SERVICEPACKMAJOR`](#ver_servicepackmajor)
- [`VER_SERVICEPACKMINOR`](#ver_servicepackminor)
- [`VER_SUITENAME`](#ver_suitename)
- [`VER_SUITE_BACKOFFICE`](#ver_suite_backoffice)
- [`VER_SUITE_BLADE`](#ver_suite_blade)
- [`VER_SUITE_COMMUNICATIONS`](#ver_suite_communications)
- [`VER_SUITE_COMPUTE_SERVER`](#ver_suite_compute_server)
- [`VER_SUITE_DATACENTER`](#ver_suite_datacenter)
- [`VER_SUITE_EMBEDDEDNT`](#ver_suite_embeddednt)
- [`VER_SUITE_EMBEDDED_RESTRICTED`](#ver_suite_embedded_restricted)
- [`VER_SUITE_ENTERPRISE`](#ver_suite_enterprise)
- [`VER_SUITE_PERSONAL`](#ver_suite_personal)
- [`VER_SUITE_SECURITY_APPLIANCE`](#ver_suite_security_appliance)
- [`VER_SUITE_SINGLEUSERTS`](#ver_suite_singleuserts)
- [`VER_SUITE_SMALLBUSINESS`](#ver_suite_smallbusiness)
- [`VER_SUITE_SMALLBUSINESS_RESTRICTED`](#ver_suite_smallbusiness_restricted)
- [`VER_SUITE_STORAGE_SERVER`](#ver_suite_storage_server)
- [`VER_SUITE_TERMINAL`](#ver_suite_terminal)
- [`VER_SUITE_WH_SERVER`](#ver_suite_wh_server)
- [`VER_WORKSTATION_NT`](#ver_workstation_nt)
- [`VRL_CLASS_CONSISTENCY`](#vrl_class_consistency)
- [`VRL_CUSTOM_CLASS_BEGIN`](#vrl_custom_class_begin)
- [`VRL_ENABLE_KERNEL_BREAKS`](#vrl_enable_kernel_breaks)
- [`VRL_PREDEFINED_CLASS_BEGIN`](#vrl_predefined_class_begin)
- [`VerifyProcessorPowerPolicyAc`](#verifyprocessorpowerpolicyac)
- [`VerifyProcessorPowerPolicyDc`](#verifyprocessorpowerpolicydc)
- [`VerifySystemPolicyAc`](#verifysystempolicyac)
- [`VerifySystemPolicyDc`](#verifysystempolicydc)
- [`WOW64_CONTEXT_ALL`](#wow64_context_all)
- [`WOW64_CONTEXT_CONTROL`](#wow64_context_control)
- [`WOW64_CONTEXT_DEBUG_REGISTERS`](#wow64_context_debug_registers)
- [`WOW64_CONTEXT_EXCEPTION_ACTIVE`](#wow64_context_exception_active)
- [`WOW64_CONTEXT_EXCEPTION_REPORTING`](#wow64_context_exception_reporting)
- [`WOW64_CONTEXT_EXCEPTION_REQUEST`](#wow64_context_exception_request)
- [`WOW64_CONTEXT_EXTENDED_REGISTERS`](#wow64_context_extended_registers)
- [`WOW64_CONTEXT_FLOATING_POINT`](#wow64_context_floating_point)
- [`WOW64_CONTEXT_FULL`](#wow64_context_full)
- [`WOW64_CONTEXT_INTEGER`](#wow64_context_integer)
- [`WOW64_CONTEXT_SEGMENTS`](#wow64_context_segments)
- [`WOW64_CONTEXT_SERVICE_ACTIVE`](#wow64_context_service_active)
- [`WOW64_CONTEXT_XSTATE`](#wow64_context_xstate)
- [`WOW64_CONTEXT_i386`](#wow64_context_i386)
- [`WOW64_CONTEXT_i486`](#wow64_context_i486)
- [`WOW64_MAXIMUM_SUPPORTED_EXTENSION`](#wow64_maximum_supported_extension)
- [`WOW64_SIZE_OF_80387_REGISTERS`](#wow64_size_of_80387_registers)
- [`WRITE_DAC`](#write_dac)
- [`WRITE_OWNER`](#write_owner)
- [`WRITE_RESTRICTED`](#write_restricted)
- [`WRITE_WATCH_FLAG_RESET`](#write_watch_flag_reset)
- [`WT_EXECUTEDEFAULT`](#wt_executedefault)
- [`WT_EXECUTEDELETEWAIT`](#wt_executedeletewait)
- [`WT_EXECUTEINIOTHREAD`](#wt_executeiniothread)
- [`WT_EXECUTEINLONGTHREAD`](#wt_executeinlongthread)
- [`WT_EXECUTEINPERSISTENTIOTHREAD`](#wt_executeinpersistentiothread)
- [`WT_EXECUTEINPERSISTENTTHREAD`](#wt_executeinpersistentthread)
- [`WT_EXECUTEINTIMERTHREAD`](#wt_executeintimerthread)
- [`WT_EXECUTEINUITHREAD`](#wt_executeinuithread)
- [`WT_EXECUTEINWAITTHREAD`](#wt_executeinwaitthread)
- [`WT_EXECUTELONGFUNCTION`](#wt_executelongfunction)
- [`WT_EXECUTEONLYONCE`](#wt_executeonlyonce)
- [`WT_TRANSFER_IMPERSONATION`](#wt_transfer_impersonation)
- [`WakeTimerList`](#waketimerlist)
- [`Win32ServiceOwnProcess`](#win32serviceownprocess)
- [`Win32ServiceShareProcess`](#win32serviceshareprocess)
- [`WinAccountAdministratorSid`](#winaccountadministratorsid)
- [`WinAccountCertAdminsSid`](#winaccountcertadminssid)
- [`WinAccountCloneableControllersSid`](#winaccountcloneablecontrollerssid)
- [`WinAccountComputersSid`](#winaccountcomputerssid)
- [`WinAccountControllersSid`](#winaccountcontrollerssid)
- [`WinAccountDefaultSystemManagedSid`](#winaccountdefaultsystemmanagedsid)
- [`WinAccountDomainAdminsSid`](#winaccountdomainadminssid)
- [`WinAccountDomainGuestsSid`](#winaccountdomainguestssid)
- [`WinAccountDomainUsersSid`](#winaccountdomainuserssid)
- [`WinAccountEnterpriseAdminsSid`](#winaccountenterpriseadminssid)
- [`WinAccountEnterpriseKeyAdminsSid`](#winaccountenterprisekeyadminssid)
- [`WinAccountGuestSid`](#winaccountguestsid)
- [`WinAccountKeyAdminsSid`](#winaccountkeyadminssid)
- [`WinAccountKrbtgtSid`](#winaccountkrbtgtsid)
- [`WinAccountPolicyAdminsSid`](#winaccountpolicyadminssid)
- [`WinAccountProtectedUsersSid`](#winaccountprotecteduserssid)
- [`WinAccountRasAndIasServersSid`](#winaccountrasandiasserverssid)
- [`WinAccountReadonlyControllersSid`](#winaccountreadonlycontrollerssid)
- [`WinAccountSchemaAdminsSid`](#winaccountschemaadminssid)
- [`WinAnonymousSid`](#winanonymoussid)
- [`WinApplicationPackageAuthoritySid`](#winapplicationpackageauthoritysid)
- [`WinAuthenticatedUserSid`](#winauthenticatedusersid)
- [`WinAuthenticationAuthorityAssertedSid`](#winauthenticationauthorityassertedsid)
- [`WinAuthenticationFreshKeyAuthSid`](#winauthenticationfreshkeyauthsid)
- [`WinAuthenticationKeyPropertyAttestationSid`](#winauthenticationkeypropertyattestationsid)
- [`WinAuthenticationKeyPropertyMFASid`](#winauthenticationkeypropertymfasid)
- [`WinAuthenticationKeyTrustSid`](#winauthenticationkeytrustsid)
- [`WinAuthenticationServiceAssertedSid`](#winauthenticationserviceassertedsid)
- [`WinBatchSid`](#winbatchsid)
- [`WinBuiltinAccessControlAssistanceOperatorsSid`](#winbuiltinaccesscontrolassistanceoperatorssid)
- [`WinBuiltinAccountOperatorsSid`](#winbuiltinaccountoperatorssid)
- [`WinBuiltinAdministratorsSid`](#winbuiltinadministratorssid)
- [`WinBuiltinAnyPackageSid`](#winbuiltinanypackagesid)
- [`WinBuiltinAuthorizationAccessSid`](#winbuiltinauthorizationaccesssid)
- [`WinBuiltinBackupOperatorsSid`](#winbuiltinbackupoperatorssid)
- [`WinBuiltinCertSvcDComAccessGroup`](#winbuiltincertsvcdcomaccessgroup)
- [`WinBuiltinCryptoOperatorsSid`](#winbuiltincryptooperatorssid)
- [`WinBuiltinDCOMUsersSid`](#winbuiltindcomuserssid)
- [`WinBuiltinDefaultSystemManagedGroupSid`](#winbuiltindefaultsystemmanagedgroupsid)
- [`WinBuiltinDomainSid`](#winbuiltindomainsid)
- [`WinBuiltinEventLogReadersGroup`](#winbuiltineventlogreadersgroup)
- [`WinBuiltinGuestsSid`](#winbuiltinguestssid)
- [`WinBuiltinHyperVAdminsSid`](#winbuiltinhypervadminssid)
- [`WinBuiltinIUsersSid`](#winbuiltiniuserssid)
- [`WinBuiltinIncomingForestTrustBuildersSid`](#winbuiltinincomingforesttrustbuilderssid)
- [`WinBuiltinNetworkConfigurationOperatorsSid`](#winbuiltinnetworkconfigurationoperatorssid)
- [`WinBuiltinPerfLoggingUsersSid`](#winbuiltinperflogginguserssid)
- [`WinBuiltinPerfMonitoringUsersSid`](#winbuiltinperfmonitoringuserssid)
- [`WinBuiltinPowerUsersSid`](#winbuiltinpoweruserssid)
- [`WinBuiltinPreWindows2000CompatibleAccessSid`](#winbuiltinprewindows2000compatibleaccesssid)
- [`WinBuiltinPrintOperatorsSid`](#winbuiltinprintoperatorssid)
- [`WinBuiltinRDSEndpointServersSid`](#winbuiltinrdsendpointserverssid)
- [`WinBuiltinRDSManagementServersSid`](#winbuiltinrdsmanagementserverssid)
- [`WinBuiltinRDSRemoteAccessServersSid`](#winbuiltinrdsremoteaccessserverssid)
- [`WinBuiltinRemoteDesktopUsersSid`](#winbuiltinremotedesktopuserssid)
- [`WinBuiltinRemoteManagementUsersSid`](#winbuiltinremotemanagementuserssid)
- [`WinBuiltinReplicatorSid`](#winbuiltinreplicatorsid)
- [`WinBuiltinStorageReplicaAdminsSid`](#winbuiltinstoragereplicaadminssid)
- [`WinBuiltinSystemOperatorsSid`](#winbuiltinsystemoperatorssid)
- [`WinBuiltinTerminalServerLicenseServersSid`](#winbuiltinterminalserverlicenseserverssid)
- [`WinBuiltinUsersSid`](#winbuiltinuserssid)
- [`WinCacheablePrincipalsGroupSid`](#wincacheableprincipalsgroupsid)
- [`WinCapabilityAppointmentsSid`](#wincapabilityappointmentssid)
- [`WinCapabilityContactsSid`](#wincapabilitycontactssid)
- [`WinCapabilityDocumentsLibrarySid`](#wincapabilitydocumentslibrarysid)
- [`WinCapabilityEnterpriseAuthenticationSid`](#wincapabilityenterpriseauthenticationsid)
- [`WinCapabilityInternetClientServerSid`](#wincapabilityinternetclientserversid)
- [`WinCapabilityInternetClientSid`](#wincapabilityinternetclientsid)
- [`WinCapabilityMusicLibrarySid`](#wincapabilitymusiclibrarysid)
- [`WinCapabilityPicturesLibrarySid`](#wincapabilitypictureslibrarysid)
- [`WinCapabilityPrivateNetworkClientServerSid`](#wincapabilityprivatenetworkclientserversid)
- [`WinCapabilityRemovableStorageSid`](#wincapabilityremovablestoragesid)
- [`WinCapabilitySharedUserCertificatesSid`](#wincapabilitysharedusercertificatessid)
- [`WinCapabilityVideosLibrarySid`](#wincapabilityvideoslibrarysid)
- [`WinConsoleLogonSid`](#winconsolelogonsid)
- [`WinCreatorGroupServerSid`](#wincreatorgroupserversid)
- [`WinCreatorGroupSid`](#wincreatorgroupsid)
- [`WinCreatorOwnerRightsSid`](#wincreatorownerrightssid)
- [`WinCreatorOwnerServerSid`](#wincreatorownerserversid)
- [`WinCreatorOwnerSid`](#wincreatorownersid)
- [`WinDialupSid`](#windialupsid)
- [`WinDigestAuthenticationSid`](#windigestauthenticationsid)
- [`WinEnterpriseControllersSid`](#winenterprisecontrollerssid)
- [`WinEnterpriseReadonlyControllersSid`](#winenterprisereadonlycontrollerssid)
- [`WinHighLabelSid`](#winhighlabelsid)
- [`WinIUserSid`](#winiusersid)
- [`WinInteractiveSid`](#wininteractivesid)
- [`WinLocalAccountAndAdministratorSid`](#winlocalaccountandadministratorsid)
- [`WinLocalAccountSid`](#winlocalaccountsid)
- [`WinLocalLogonSid`](#winlocallogonsid)
- [`WinLocalServiceSid`](#winlocalservicesid)
- [`WinLocalSid`](#winlocalsid)
- [`WinLocalSystemSid`](#winlocalsystemsid)
- [`WinLogonIdsSid`](#winlogonidssid)
- [`WinLowLabelSid`](#winlowlabelsid)
- [`WinMediumLabelSid`](#winmediumlabelsid)
- [`WinMediumPlusLabelSid`](#winmediumpluslabelsid)
- [`WinNTLMAuthenticationSid`](#winntlmauthenticationsid)
- [`WinNetworkServiceSid`](#winnetworkservicesid)
- [`WinNetworkSid`](#winnetworksid)
- [`WinNewEnterpriseReadonlyControllersSid`](#winnewenterprisereadonlycontrollerssid)
- [`WinNonCacheablePrincipalsGroupSid`](#winnoncacheableprincipalsgroupsid)
- [`WinNtAuthoritySid`](#winntauthoritysid)
- [`WinNullSid`](#winnullsid)
- [`WinOtherOrganizationSid`](#winotherorganizationsid)
- [`WinProxySid`](#winproxysid)
- [`WinRemoteLogonIdSid`](#winremotelogonidsid)
- [`WinRestrictedCodeSid`](#winrestrictedcodesid)
- [`WinSChannelAuthenticationSid`](#winschannelauthenticationsid)
- [`WinSelfSid`](#winselfsid)
- [`WinServiceSid`](#winservicesid)
- [`WinSystemLabelSid`](#winsystemlabelsid)
- [`WinTerminalServerSid`](#winterminalserversid)
- [`WinThisOrganizationCertificateSid`](#winthisorganizationcertificatesid)
- [`WinThisOrganizationSid`](#winthisorganizationsid)
- [`WinUntrustedLabelSid`](#winuntrustedlabelsid)
- [`WinUserModeDriversSid`](#winusermodedriverssid)
- [`WinWorldSid`](#winworldsid)
- [`WinWriteRestrictedCodeSid`](#winwriterestrictedcodesid)
- [`XSTATE_ALIGN_BIT`](#xstate_align_bit)
- [`XSTATE_ALIGN_MASK`](#xstate_align_mask)
- [`XSTATE_AVX`](#xstate_avx)
- [`XSTATE_AVX512_KMASK`](#xstate_avx512_kmask)
- [`XSTATE_AVX512_ZMM`](#xstate_avx512_zmm)
- [`XSTATE_AVX512_ZMM_H`](#xstate_avx512_zmm_h)
- [`XSTATE_COMPACTION_ENABLE`](#xstate_compaction_enable)
- [`XSTATE_COMPACTION_ENABLE_MASK`](#xstate_compaction_enable_mask)
- [`XSTATE_CONTROLFLAG_VALID_MASK`](#xstate_controlflag_valid_mask)
- [`XSTATE_CONTROLFLAG_XSAVEC_MASK`](#xstate_controlflag_xsavec_mask)
- [`XSTATE_CONTROLFLAG_XSAVEOPT_MASK`](#xstate_controlflag_xsaveopt_mask)
- [`XSTATE_GSSE`](#xstate_gsse)
- [`XSTATE_IPT`](#xstate_ipt)
- [`XSTATE_LEGACY_FLOATING_POINT`](#xstate_legacy_floating_point)
- [`XSTATE_LEGACY_SSE`](#xstate_legacy_sse)
- [`XSTATE_LWP`](#xstate_lwp)
- [`XSTATE_MASK_ALLOWED`](#xstate_mask_allowed)
- [`XSTATE_MASK_AVX`](#xstate_mask_avx)
- [`XSTATE_MASK_AVX512`](#xstate_mask_avx512)
- [`XSTATE_MASK_GSSE`](#xstate_mask_gsse)
- [`XSTATE_MASK_IPT`](#xstate_mask_ipt)
- [`XSTATE_MASK_LEGACY`](#xstate_mask_legacy)
- [`XSTATE_MASK_LEGACY_FLOATING_POINT`](#xstate_mask_legacy_floating_point)
- [`XSTATE_MASK_LEGACY_SSE`](#xstate_mask_legacy_sse)
- [`XSTATE_MASK_LWP`](#xstate_mask_lwp)
- [`XSTATE_MASK_MPX`](#xstate_mask_mpx)
- [`XSTATE_MASK_PERSISTENT`](#xstate_mask_persistent)
- [`XSTATE_MPX_BNDCSR`](#xstate_mpx_bndcsr)
- [`XSTATE_MPX_BNDREGS`](#xstate_mpx_bndregs)

**Type Aliases**

- [`ACCESS_MASK`](#access_mask)
- [`ACCESS_REASON`](#access_reason)
- [`ACCESS_REASON_TYPE`](#access_reason_type)
- [`ACL_INFORMATION_CLASS`](#acl_information_class)
- [`ACTCTX_COMPATIBILITY_ELEMENT_TYPE`](#actctx_compatibility_element_type)
- [`ACTCTX_REQUESTED_RUN_LEVEL`](#actctx_requested_run_level)
- [`ACTIVATIONCONTEXTINFOCLASS`](#activationcontextinfoclass)
- [`ACTIVATION_CONTEXT_INFO_CLASS`](#activation_context_info_class)
- [`APC_CALLBACK_FUNCTION`](#apc_callback_function)
- [`ASSEMBLY_DLL_REDIRECTION_DETAILED_INFORMATION`](#assembly_dll_redirection_detailed_information)
- [`AUDIT_EVENT_TYPE`](#audit_event_type)
- [`BOOLEAN`](#boolean)
- [`CCHAR`](#cchar)
- [`CHAR`](#char)
- [`COMPARTMENT_ID`](#compartment_id)
- [`CPU_SET_INFORMATION_TYPE`](#cpu_set_information_type)
- [`DEVICE_POWER_STATE`](#device_power_state)
- [`DWORDLONG`](#dwordlong)
- [`ENLISTMENT_INFORMATION_CLASS`](#enlistment_information_class)
- [`EXECUTION_STATE`](#execution_state)
- [`FCHAR`](#fchar)
- [`FIRMWARE_TYPE`](#firmware_type)
- [`FLONG`](#flong)
- [`FSHORT`](#fshort)
- [`HANDLE`](#handle)
- [`HARDWARE_COUNTER_TYPE`](#hardware_counter_type)
- [`HEAP_INFORMATION_CLASS`](#heap_information_class)
- [`HIBERFILE_BUCKET_SIZE`](#hiberfile_bucket_size)
- [`HRESULT`](#hresult)
- [`IMAGE_AUX_SYMBOL_TYPE`](#image_aux_symbol_type)
- [`IMAGE_DYNAMIC_RELOCATION`](#image_dynamic_relocation)
- [`IMAGE_DYNAMIC_RELOCATION_V2`](#image_dynamic_relocation_v2)
- [`IMAGE_IA64_RUNTIME_FUNCTION_ENTRY`](#image_ia64_runtime_function_entry)
- [`IMAGE_LOAD_CONFIG_DIRECTORY`](#image_load_config_directory)
- [`IMAGE_NT_HEADERS`](#image_nt_headers)
- [`IMAGE_OPTIONAL_HEADER`](#image_optional_header)
- [`IMAGE_RUNTIME_FUNCTION_ENTRY`](#image_runtime_function_entry)
- [`IMAGE_THUNK_DATA`](#image_thunk_data)
- [`IMAGE_TLS_DIRECTORY`](#image_tls_directory)
- [`IMPORT_OBJECT_NAME_TYPE`](#import_object_name_type)
- [`IMPORT_OBJECT_TYPE`](#import_object_type)
- [`INT`](#int)
- [`JOBOBJECTINFOCLASS`](#jobobjectinfoclass)
- [`JOBOBJECT_IO_ATTRIBUTION_CONTROL_FLAGS`](#jobobject_io_attribution_control_flags)
- [`JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE_V1`](#jobobject_io_rate_control_information_native_v1)
- [`JOBOBJECT_RATE_CONTROL_TOLERANCE`](#jobobject_rate_control_tolerance)
- [`JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`](#jobobject_rate_control_tolerance_interval)
- [`JOB_OBJECT_IO_RATE_CONTROL_FLAGS`](#job_object_io_rate_control_flags)
- [`JOB_OBJECT_NET_RATE_CONTROL_FLAGS`](#job_object_net_rate_control_flags)
- [`KSPIN_LOCK`](#kspin_lock)
- [`KTMOBJECT_TYPE`](#ktmobject_type)
- [`LANGID`](#langid)
- [`LATENCY_TIME`](#latency_time)
- [`LCID`](#lcid)
- [`LOGICAL_PROCESSOR_RELATIONSHIP`](#logical_processor_relationship)
- [`LONG`](#long)
- [`LONGLONG`](#longlong)
- [`LPCCH`](#lpcch)
- [`LPCH`](#lpch)
- [`LPCSTR`](#lpcstr)
- [`LPCUWCHAR`](#lpcuwchar)
- [`LPCUWSTR`](#lpcuwstr)
- [`LPCWCH`](#lpcwch)
- [`LPCWCHAR`](#lpcwchar)
- [`LPCWSTR`](#lpcwstr)
- [`LPOSVERSIONINFOA`](#lposversioninfoa)
- [`LPOSVERSIONINFOEXA`](#lposversioninfoexa)
- [`LPOSVERSIONINFOEXW`](#lposversioninfoexw)
- [`LPOSVERSIONINFOW`](#lposversioninfow)
- [`LPSECURITY_CAPABILITIES`](#lpsecurity_capabilities)
- [`LPSTR`](#lpstr)
- [`LPUWSTR`](#lpuwstr)
- [`LPWCH`](#lpwch)
- [`LPWSTR`](#lpwstr)
- [`LUID_AND_ATTRIBUTES_ARRAY`](#luid_and_attributes_array)
- [`MANDATORY_LEVEL`](#mandatory_level)
- [`MONITOR_DISPLAY_STATE`](#monitor_display_state)
- [`NPSTR`](#npstr)
- [`NWPSTR`](#nwpstr)
- [`OS_DEPLOYEMENT_STATE_VALUES`](#os_deployement_state_values)
- [`PACCESS_ALLOWED_ACE`](#paccess_allowed_ace)
- [`PACCESS_ALLOWED_CALLBACK_ACE`](#paccess_allowed_callback_ace)
- [`PACCESS_ALLOWED_CALLBACK_OBJECT_ACE`](#paccess_allowed_callback_object_ace)
- [`PACCESS_ALLOWED_OBJECT_ACE`](#paccess_allowed_object_ace)
- [`PACCESS_DENIED_ACE`](#paccess_denied_ace)
- [`PACCESS_DENIED_CALLBACK_ACE`](#paccess_denied_callback_ace)
- [`PACCESS_DENIED_CALLBACK_OBJECT_ACE`](#paccess_denied_callback_object_ace)
- [`PACCESS_DENIED_OBJECT_ACE`](#paccess_denied_object_ace)
- [`PACCESS_MASK`](#paccess_mask)
- [`PACCESS_REASONS`](#paccess_reasons)
- [`PACCESS_TOKEN`](#paccess_token)
- [`PACE_HEADER`](#pace_header)
- [`PACL`](#pacl)
- [`PACL_REVISION_INFORMATION`](#pacl_revision_information)
- [`PACL_SIZE_INFORMATION`](#pacl_size_information)
- [`PACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION`](#pactivation_context_assembly_detailed_information)
- [`PACTIVATION_CONTEXT_COMPATIBILITY_INFORMATION`](#pactivation_context_compatibility_information)
- [`PACTIVATION_CONTEXT_DETAILED_INFORMATION`](#pactivation_context_detailed_information)
- [`PACTIVATION_CONTEXT_QUERY_INDEX`](#pactivation_context_query_index)
- [`PACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION`](#pactivation_context_run_level_information)
- [`PADMINISTRATOR_POWER_POLICY`](#padministrator_power_policy)
- [`PAPCFUNC`](#papcfunc)
- [`PAPPLICATIONLAUNCH_SETTING_VALUE`](#papplicationlaunch_setting_value)
- [`PASSEMBLY_DLL_REDIRECTION_DETAILED_INFORMATION`](#passembly_dll_redirection_detailed_information)
- [`PASSEMBLY_FILE_DETAILED_INFORMATION`](#passembly_file_detailed_information)
- [`PBATTERY_REPORTING_SCALE`](#pbattery_reporting_scale)
- [`PBOOLEAN`](#pboolean)
- [`PCACHE_DESCRIPTOR`](#pcache_descriptor)
- [`PCACHE_RELATIONSHIP`](#pcache_relationship)
- [`PCACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION`](#pcactivation_context_assembly_detailed_information)
- [`PCACTIVATION_CONTEXT_COMPATIBILITY_INFORMATION`](#pcactivation_context_compatibility_information)
- [`PCACTIVATION_CONTEXT_DETAILED_INFORMATION`](#pcactivation_context_detailed_information)
- [`PCACTIVATION_CONTEXT_QUERY_INDEX`](#pcactivation_context_query_index)
- [`PCACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION`](#pcactivation_context_run_level_information)
- [`PCASSEMBLY_DLL_REDIRECTION_DETAILED_INFORMATION`](#pcassembly_dll_redirection_detailed_information)
- [`PCASSEMBLY_FILE_DETAILED_INFORMATION`](#pcassembly_file_detailed_information)
- [`PCCH`](#pcch)
- [`PCCOMPATIBILITY_CONTEXT_ELEMENT`](#pccompatibility_context_element)
- [`PCFG_CALL_TARGET_INFO`](#pcfg_call_target_info)
- [`PCH`](#pch)
- [`PCHAR`](#pchar)
- [`PCIMAGE_DELAYLOAD_DESCRIPTOR`](#pcimage_delayload_descriptor)
- [`PCLAIMS_BLOB`](#pclaims_blob)
- [`PCLAIM_SECURITY_ATTRIBUTES_INFORMATION`](#pclaim_security_attributes_information)
- [`PCLAIM_SECURITY_ATTRIBUTE_FQBN_VALUE`](#pclaim_security_attribute_fqbn_value)
- [`PCLAIM_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`](#pclaim_security_attribute_octet_string_value)
- [`PCLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1`](#pclaim_security_attribute_relative_v1)
- [`PCLAIM_SECURITY_ATTRIBUTE_V1`](#pclaim_security_attribute_v1)
- [`PCM_POWER_DATA`](#pcm_power_data)
- [`PCNZCH`](#pcnzch)
- [`PCNZWCH`](#pcnzwch)
- [`PCOMPARTMENT_ID`](#pcompartment_id)
- [`PCOMPATIBILITY_CONTEXT_ELEMENT`](#pcompatibility_context_element)
- [`PCONTEXT`](#pcontext)
- [`PCPU_SET_INFORMATION_TYPE`](#pcpu_set_information_type)
- [`PCSTR`](#pcstr)
- [`PCUCSCHAR`](#pcucschar)
- [`PCUCSSTR`](#pcucsstr)
- [`PCUNZWCH`](#pcunzwch)
- [`PCUUCSCHAR`](#pcuucschar)
- [`PCUUCSSTR`](#pcuucsstr)
- [`PCUWCHAR`](#pcuwchar)
- [`PCUWSTR`](#pcuwstr)
- [`PCUZZWSTR`](#pcuzzwstr)
- [`PCWCH`](#pcwch)
- [`PCWCHAR`](#pcwchar)
- [`PCWSTR`](#pcwstr)
- [`PCZPCSTR`](#pczpcstr)
- [`PCZPCWSTR`](#pczpcwstr)
- [`PCZPSTR`](#pczpstr)
- [`PCZPWSTR`](#pczpwstr)
- [`PCZZSTR`](#pczzstr)
- [`PCZZWSTR`](#pczzwstr)
- [`PDEVICE_POWER_STATE`](#pdevice_power_state)
- [`PDISPATCHER_CONTEXT`](#pdispatcher_context)
- [`PDWORDLONG`](#pdwordlong)
- [`PENCLAVE_CREATE_INFO_SGX`](#penclave_create_info_sgx)
- [`PENCLAVE_INIT_INFO_SGX`](#penclave_init_info_sgx)
- [`PENLISTMENT_BASIC_INFORMATION`](#penlistment_basic_information)
- [`PENLISTMENT_CRM_INFORMATION`](#penlistment_crm_information)
- [`PEVENTLOGRECORD`](#peventlogrecord)
- [`PEVENTSFORLOGFILE`](#peventsforlogfile)
- [`PEXCEPTION_FILTER`](#pexception_filter)
- [`PEXCEPTION_POINTERS`](#pexception_pointers)
- [`PEXCEPTION_RECORD`](#pexception_record)
- [`PEXCEPTION_RECORD32`](#pexception_record32)
- [`PEXCEPTION_RECORD64`](#pexception_record64)
- [`PEXCEPTION_REGISTRATION_RECORD`](#pexception_registration_record)
- [`PEXCEPTION_ROUTINE`](#pexception_routine)
- [`PEXECUTION_STATE`](#pexecution_state)
- [`PFILE_ID_128`](#pfile_id_128)
- [`PFILE_SEGMENT_ELEMENT`](#pfile_segment_element)
- [`PFIRMWARE_TYPE`](#pfirmware_type)
- [`PFLOAT128`](#pfloat128)
- [`PFLS_CALLBACK_FUNCTION`](#pfls_callback_function)
- [`PFPO_DATA`](#pfpo_data)
- [`PGENERIC_MAPPING`](#pgeneric_mapping)
- [`PGET_RUNTIME_FUNCTION_CALLBACK`](#pget_runtime_function_callback)
- [`PGROUP_AFFINITY`](#pgroup_affinity)
- [`PGROUP_RELATIONSHIP`](#pgroup_relationship)
- [`PHANDLE`](#phandle)
- [`PHARDWARE_COUNTER_DATA`](#phardware_counter_data)
- [`PHARDWARE_COUNTER_TYPE`](#phardware_counter_type)
- [`PHEAP_OPTIMIZE_RESOURCES_INFORMATION`](#pheap_optimize_resources_information)
- [`PHIBERFILE_BUCKET`](#phiberfile_bucket)
- [`PIMAGE_ALPHA64_RUNTIME_FUNCTION_ENTRY`](#pimage_alpha64_runtime_function_entry)
- [`PIMAGE_ALPHA_RUNTIME_FUNCTION_ENTRY`](#pimage_alpha_runtime_function_entry)
- [`PIMAGE_ARCHITECTURE_ENTRY`](#pimage_architecture_entry)
- [`PIMAGE_ARCHITECTURE_HEADER`](#pimage_architecture_header)
- [`PIMAGE_ARCHIVE_MEMBER_HEADER`](#pimage_archive_member_header)
- [`PIMAGE_ARM64_RUNTIME_FUNCTION_ENTRY`](#pimage_arm64_runtime_function_entry)
- [`PIMAGE_ARM_RUNTIME_FUNCTION_ENTRY`](#pimage_arm_runtime_function_entry)
- [`PIMAGE_AUX_SYMBOL`](#pimage_aux_symbol)
- [`PIMAGE_AUX_SYMBOL_EX`](#pimage_aux_symbol_ex)
- [`PIMAGE_AUX_SYMBOL_TOKEN_DEF`](#pimage_aux_symbol_token_def)
- [`PIMAGE_BASE_RELOCATION`](#pimage_base_relocation)
- [`PIMAGE_BOUND_FORWARDER_REF`](#pimage_bound_forwarder_ref)
- [`PIMAGE_BOUND_IMPORT_DESCRIPTOR`](#pimage_bound_import_descriptor)
- [`PIMAGE_CE_RUNTIME_FUNCTION_ENTRY`](#pimage_ce_runtime_function_entry)
- [`PIMAGE_COFF_SYMBOLS_HEADER`](#pimage_coff_symbols_header)
- [`PIMAGE_COR20_HEADER`](#pimage_cor20_header)
- [`PIMAGE_DATA_DIRECTORY`](#pimage_data_directory)
- [`PIMAGE_DEBUG_DIRECTORY`](#pimage_debug_directory)
- [`PIMAGE_DEBUG_MISC`](#pimage_debug_misc)
- [`PIMAGE_DELAYLOAD_DESCRIPTOR`](#pimage_delayload_descriptor)
- [`PIMAGE_DOS_HEADER`](#pimage_dos_header)
- [`PIMAGE_DYNAMIC_RELOCATION`](#pimage_dynamic_relocation)
- [`PIMAGE_DYNAMIC_RELOCATION32`](#pimage_dynamic_relocation32)
- [`PIMAGE_DYNAMIC_RELOCATION32_V2`](#pimage_dynamic_relocation32_v2)
- [`PIMAGE_DYNAMIC_RELOCATION64`](#pimage_dynamic_relocation64)
- [`PIMAGE_DYNAMIC_RELOCATION64_V2`](#pimage_dynamic_relocation64_v2)
- [`PIMAGE_DYNAMIC_RELOCATION_TABLE`](#pimage_dynamic_relocation_table)
- [`PIMAGE_DYNAMIC_RELOCATION_V2`](#pimage_dynamic_relocation_v2)
- [`PIMAGE_EPILOGUE_DYNAMIC_RELOCATION_HEADER`](#pimage_epilogue_dynamic_relocation_header)
- [`PIMAGE_EXPORT_DIRECTORY`](#pimage_export_directory)
- [`PIMAGE_FILE_HEADER`](#pimage_file_header)
- [`PIMAGE_FUNCTION_ENTRY`](#pimage_function_entry)
- [`PIMAGE_FUNCTION_ENTRY64`](#pimage_function_entry64)
- [`PIMAGE_HOT_PATCH_BASE`](#pimage_hot_patch_base)
- [`PIMAGE_HOT_PATCH_HASHES`](#pimage_hot_patch_hashes)
- [`PIMAGE_HOT_PATCH_INFO`](#pimage_hot_patch_info)
- [`PIMAGE_IA64_RUNTIME_FUNCTION_ENTRY`](#pimage_ia64_runtime_function_entry)
- [`PIMAGE_IMPORT_BY_NAME`](#pimage_import_by_name)
- [`PIMAGE_IMPORT_DESCRIPTOR`](#pimage_import_descriptor)
- [`PIMAGE_LINENUMBER`](#pimage_linenumber)
- [`PIMAGE_LOAD_CONFIG_CODE_INTEGRITY`](#pimage_load_config_code_integrity)
- [`PIMAGE_LOAD_CONFIG_DIRECTORY`](#pimage_load_config_directory)
- [`PIMAGE_LOAD_CONFIG_DIRECTORY32`](#pimage_load_config_directory32)
- [`PIMAGE_LOAD_CONFIG_DIRECTORY64`](#pimage_load_config_directory64)
- [`PIMAGE_NT_HEADERS`](#pimage_nt_headers)
- [`PIMAGE_NT_HEADERS32`](#pimage_nt_headers32)
- [`PIMAGE_NT_HEADERS64`](#pimage_nt_headers64)
- [`PIMAGE_OPTIONAL_HEADER`](#pimage_optional_header)
- [`PIMAGE_OPTIONAL_HEADER32`](#pimage_optional_header32)
- [`PIMAGE_OPTIONAL_HEADER64`](#pimage_optional_header64)
- [`PIMAGE_OS2_HEADER`](#pimage_os2_header)
- [`PIMAGE_PROLOGUE_DYNAMIC_RELOCATION_HEADER`](#pimage_prologue_dynamic_relocation_header)
- [`PIMAGE_RELOCATION`](#pimage_relocation)
- [`PIMAGE_RESOURCE_DATA_ENTRY`](#pimage_resource_data_entry)
- [`PIMAGE_RESOURCE_DIRECTORY`](#pimage_resource_directory)
- [`PIMAGE_RESOURCE_DIRECTORY_ENTRY`](#pimage_resource_directory_entry)
- [`PIMAGE_RESOURCE_DIRECTORY_STRING`](#pimage_resource_directory_string)
- [`PIMAGE_RESOURCE_DIR_STRING_U`](#pimage_resource_dir_string_u)
- [`PIMAGE_ROM_HEADERS`](#pimage_rom_headers)
- [`PIMAGE_ROM_OPTIONAL_HEADER`](#pimage_rom_optional_header)
- [`PIMAGE_RUNTIME_FUNCTION_ENTRY`](#pimage_runtime_function_entry)
- [`PIMAGE_SECTION_HEADER`](#pimage_section_header)
- [`PIMAGE_SEPARATE_DEBUG_HEADER`](#pimage_separate_debug_header)
- [`PIMAGE_SYMBOL`](#pimage_symbol)
- [`PIMAGE_SYMBOL_EX`](#pimage_symbol_ex)
- [`PIMAGE_THUNK_DATA`](#pimage_thunk_data)
- [`PIMAGE_THUNK_DATA32`](#pimage_thunk_data32)
- [`PIMAGE_THUNK_DATA64`](#pimage_thunk_data64)
- [`PIMAGE_TLS_CALLBACK`](#pimage_tls_callback)
- [`PIMAGE_TLS_DIRECTORY`](#pimage_tls_directory)
- [`PIMAGE_TLS_DIRECTORY32`](#pimage_tls_directory32)
- [`PIMAGE_TLS_DIRECTORY64`](#pimage_tls_directory64)
- [`PIMAGE_VXD_HEADER`](#pimage_vxd_header)
- [`PIO_COUNTERS`](#pio_counters)
- [`PISECURITY_DESCRIPTOR`](#pisecurity_descriptor)
- [`PISECURITY_DESCRIPTOR_RELATIVE`](#pisecurity_descriptor_relative)
- [`PISID`](#pisid)
- [`PJOBOBJECT_ASSOCIATE_COMPLETION_PORT`](#pjobobject_associate_completion_port)
- [`PJOBOBJECT_BASIC_ACCOUNTING_INFORMATION`](#pjobobject_basic_accounting_information)
- [`PJOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION`](#pjobobject_basic_and_io_accounting_information)
- [`PJOBOBJECT_BASIC_LIMIT_INFORMATION`](#pjobobject_basic_limit_information)
- [`PJOBOBJECT_BASIC_PROCESS_ID_LIST`](#pjobobject_basic_process_id_list)
- [`PJOBOBJECT_BASIC_UI_RESTRICTIONS`](#pjobobject_basic_ui_restrictions)
- [`PJOBOBJECT_CPU_RATE_CONTROL_INFORMATION`](#pjobobject_cpu_rate_control_information)
- [`PJOBOBJECT_END_OF_JOB_TIME_INFORMATION`](#pjobobject_end_of_job_time_information)
- [`PJOBOBJECT_EXTENDED_LIMIT_INFORMATION`](#pjobobject_extended_limit_information)
- [`PJOBOBJECT_IO_ATTRIBUTION_INFORMATION`](#pjobobject_io_attribution_information)
- [`PJOBOBJECT_IO_ATTRIBUTION_STATS`](#pjobobject_io_attribution_stats)
- [`PJOBOBJECT_JOBSET_INFORMATION`](#pjobobject_jobset_information)
- [`PJOBOBJECT_LIMIT_VIOLATION_INFORMATION`](#pjobobject_limit_violation_information)
- [`PJOBOBJECT_NOTIFICATION_LIMIT_INFORMATION`](#pjobobject_notification_limit_information)
- [`PJOBOBJECT_RATE_CONTROL_TOLERANCE`](#pjobobject_rate_control_tolerance)
- [`PJOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`](#pjobobject_rate_control_tolerance_interval)
- [`PJOBOBJECT_SECURITY_LIMIT_INFORMATION`](#pjobobject_security_limit_information)
- [`PJOB_SET_ARRAY`](#pjob_set_array)
- [`PKNONVOLATILE_CONTEXT_POINTERS`](#pknonvolatile_context_pointers)
- [`PKSPIN_LOCK`](#pkspin_lock)
- [`PKTMOBJECT_CURSOR`](#pktmobject_cursor)
- [`PKTMOBJECT_TYPE`](#pktmobject_type)
- [`PLARGE_INTEGER`](#plarge_integer)
- [`PLCID`](#plcid)
- [`PLDT_ENTRY`](#pldt_entry)
- [`PLIST_ENTRY`](#plist_entry)
- [`PLIST_ENTRY32`](#plist_entry32)
- [`PLIST_ENTRY64`](#plist_entry64)
- [`PLONG`](#plong)
- [`PLONGLONG`](#plonglong)
- [`PLUID`](#pluid)
- [`PLUID_AND_ATTRIBUTES`](#pluid_and_attributes)
- [`PLUID_AND_ATTRIBUTES_ARRAY`](#pluid_and_attributes_array)
- [`PM128A`](#pm128a)
- [`PMANDATORY_LEVEL`](#pmandatory_level)
- [`PMEMORY_BASIC_INFORMATION`](#pmemory_basic_information)
- [`PMEMORY_BASIC_INFORMATION32`](#pmemory_basic_information32)
- [`PMEMORY_BASIC_INFORMATION64`](#pmemory_basic_information64)
- [`PMESSAGE_RESOURCE_BLOCK`](#pmessage_resource_block)
- [`PMESSAGE_RESOURCE_DATA`](#pmessage_resource_data)
- [`PMESSAGE_RESOURCE_ENTRY`](#pmessage_resource_entry)
- [`PMONITOR_DISPLAY_STATE`](#pmonitor_display_state)
- [`PNETWORK_APP_INSTANCE_EA`](#pnetwork_app_instance_ea)
- [`PNON_PAGED_DEBUG_INFO`](#pnon_paged_debug_info)
- [`PNOTIFY_USER_POWER_SETTING`](#pnotify_user_power_setting)
- [`PNT_TIB`](#pnt_tib)
- [`PNT_TIB32`](#pnt_tib32)
- [`PNT_TIB64`](#pnt_tib64)
- [`PNUMA_NODE_RELATIONSHIP`](#pnuma_node_relationship)
- [`PNV_MEMORY_RANGE`](#pnv_memory_range)
- [`PNZCH`](#pnzch)
- [`PNZWCH`](#pnzwch)
- [`POBJECT_TYPE_LIST`](#pobject_type_list)
- [`POSVERSIONINFOA`](#posversioninfoa)
- [`POSVERSIONINFOEXA`](#posversioninfoexa)
- [`POSVERSIONINFOEXW`](#posversioninfoexw)
- [`POSVERSIONINFOW`](#posversioninfow)
- [`POUT_OF_PROCESS_FUNCTION_TABLE_CALLBACK`](#pout_of_process_function_table_callback)
- [`POWER_ACTION`](#power_action)
- [`POWER_INFORMATION_LEVEL`](#power_information_level)
- [`POWER_MONITOR_REQUEST_REASON`](#power_monitor_request_reason)
- [`POWER_MONITOR_REQUEST_TYPE`](#power_monitor_request_type)
- [`POWER_PLATFORM_ROLE`](#power_platform_role)
- [`POWER_REQUEST_TYPE`](#power_request_type)
- [`POWER_USER_PRESENCE_TYPE`](#power_user_presence_type)
- [`PPACKEDEVENTINFO`](#ppackedeventinfo)
- [`PPERFORMANCE_DATA`](#pperformance_data)
- [`PPOWER_ACTION`](#ppower_action)
- [`PPOWER_ACTION_POLICY`](#ppower_action_policy)
- [`PPOWER_IDLE_RESILIENCY`](#ppower_idle_resiliency)
- [`PPOWER_MONITOR_INVOCATION`](#ppower_monitor_invocation)
- [`PPOWER_PLATFORM_INFORMATION`](#ppower_platform_information)
- [`PPOWER_PLATFORM_ROLE`](#ppower_platform_role)
- [`PPOWER_REQUEST_TYPE`](#ppower_request_type)
- [`PPOWER_SESSION_CONNECT`](#ppower_session_connect)
- [`PPOWER_SESSION_RIT_STATE`](#ppower_session_rit_state)
- [`PPOWER_SESSION_TIMEOUTS`](#ppower_session_timeouts)
- [`PPOWER_SESSION_WINLOGON`](#ppower_session_winlogon)
- [`PPOWER_USER_PRESENCE`](#ppower_user_presence)
- [`PPOWER_USER_PRESENCE_TYPE`](#ppower_user_presence_type)
- [`PPPM_IDLESTATE_EVENT`](#pppm_idlestate_event)
- [`PPPM_IDLE_ACCOUNTING`](#pppm_idle_accounting)
- [`PPPM_IDLE_ACCOUNTING_EX`](#pppm_idle_accounting_ex)
- [`PPPM_IDLE_STATE_ACCOUNTING`](#pppm_idle_state_accounting)
- [`PPPM_IDLE_STATE_ACCOUNTING_EX`](#pppm_idle_state_accounting_ex)
- [`PPPM_IDLE_STATE_BUCKET_EX`](#pppm_idle_state_bucket_ex)
- [`PPPM_PERFSTATE_DOMAIN_EVENT`](#pppm_perfstate_domain_event)
- [`PPPM_PERFSTATE_EVENT`](#pppm_perfstate_event)
- [`PPPM_THERMALCHANGE_EVENT`](#pppm_thermalchange_event)
- [`PPPM_THERMAL_POLICY_EVENT`](#pppm_thermal_policy_event)
- [`PPPM_WMI_IDLE_STATE`](#pppm_wmi_idle_state)
- [`PPPM_WMI_IDLE_STATES`](#pppm_wmi_idle_states)
- [`PPPM_WMI_IDLE_STATES_EX`](#pppm_wmi_idle_states_ex)
- [`PPPM_WMI_LEGACY_PERFSTATE`](#pppm_wmi_legacy_perfstate)
- [`PPPM_WMI_PERF_STATE`](#pppm_wmi_perf_state)
- [`PPPM_WMI_PERF_STATES`](#pppm_wmi_perf_states)
- [`PPPM_WMI_PERF_STATES_EX`](#pppm_wmi_perf_states_ex)
- [`PPPROCESS_MITIGATION_SYSTEM_CALL_FILTER_POLICY`](#ppprocess_mitigation_system_call_filter_policy)
- [`PPRIVILEGE_SET`](#pprivilege_set)
- [`PPROCESSOR_GROUP_INFO`](#pprocessor_group_info)
- [`PPROCESSOR_IDLESTATE_INFO`](#pprocessor_idlestate_info)
- [`PPROCESSOR_IDLESTATE_POLICY`](#pprocessor_idlestate_policy)
- [`PPROCESSOR_NUMBER`](#pprocessor_number)
- [`PPROCESSOR_PERFSTATE_POLICY`](#pprocessor_perfstate_policy)
- [`PPROCESSOR_POWER_POLICY`](#pprocessor_power_policy)
- [`PPROCESSOR_POWER_POLICY_INFO`](#pprocessor_power_policy_info)
- [`PPROCESSOR_RELATIONSHIP`](#pprocessor_relationship)
- [`PPROCESS_MITIGATION_ASLR_POLICY`](#pprocess_mitigation_aslr_policy)
- [`PPROCESS_MITIGATION_BINARY_SIGNATURE_POLICY`](#pprocess_mitigation_binary_signature_policy)
- [`PPROCESS_MITIGATION_CHILD_PROCESS_POLICY`](#pprocess_mitigation_child_process_policy)
- [`PPROCESS_MITIGATION_CONTROL_FLOW_GUARD_POLICY`](#pprocess_mitigation_control_flow_guard_policy)
- [`PPROCESS_MITIGATION_DEP_POLICY`](#pprocess_mitigation_dep_policy)
- [`PPROCESS_MITIGATION_DYNAMIC_CODE_POLICY`](#pprocess_mitigation_dynamic_code_policy)
- [`PPROCESS_MITIGATION_EXTENSION_POINT_DISABLE_POLICY`](#pprocess_mitigation_extension_point_disable_policy)
- [`PPROCESS_MITIGATION_FONT_DISABLE_POLICY`](#pprocess_mitigation_font_disable_policy)
- [`PPROCESS_MITIGATION_IMAGE_LOAD_POLICY`](#pprocess_mitigation_image_load_policy)
- [`PPROCESS_MITIGATION_PAYLOAD_RESTRICTION_POLICY`](#pprocess_mitigation_payload_restriction_policy)
- [`PPROCESS_MITIGATION_POLICY`](#pprocess_mitigation_policy)
- [`PPROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY`](#pprocess_mitigation_strict_handle_check_policy)
- [`PPROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`](#pprocess_mitigation_system_call_disable_policy)
- [`PQUOTA_LIMITS`](#pquota_limits)
- [`PQUOTA_LIMITS_EX`](#pquota_limits_ex)
- [`PRATE_QUOTA_LIMIT`](#prate_quota_limit)
- [`PREPARSE_GUID_DATA_BUFFER`](#preparse_guid_data_buffer)
- [`PRESOURCEMANAGER_BASIC_INFORMATION`](#presourcemanager_basic_information)
- [`PRESOURCEMANAGER_COMPLETION_INFORMATION`](#presourcemanager_completion_information)
- [`PRESUME_PERFORMANCE`](#presume_performance)
- [`PRLIST_ENTRY`](#prlist_entry)
- [`PROCESSOR_CACHE_TYPE`](#processor_cache_type)
- [`PROCESS_MITIGATION_POLICY`](#process_mitigation_policy)
- [`PRTL_BARRIER`](#prtl_barrier)
- [`PRTL_CONDITION_VARIABLE`](#prtl_condition_variable)
- [`PRTL_CRITICAL_SECTION`](#prtl_critical_section)
- [`PRTL_CRITICAL_SECTION_DEBUG`](#prtl_critical_section_debug)
- [`PRTL_OSVERSIONINFOEXW`](#prtl_osversioninfoexw)
- [`PRTL_OSVERSIONINFOW`](#prtl_osversioninfow)
- [`PRTL_REFERENCE_COUNT`](#prtl_reference_count)
- [`PRTL_REFERENCE_COUNT32`](#prtl_reference_count32)
- [`PRTL_RESOURCE_DEBUG`](#prtl_resource_debug)
- [`PRTL_RUN_ONCE`](#prtl_run_once)
- [`PRTL_SRWLOCK`](#prtl_srwlock)
- [`PRTL_UMS_SCHEDULER_ENTRY_POINT`](#prtl_ums_scheduler_entry_point)
- [`PRUNTIME_FUNCTION`](#pruntime_function)
- [`PSCOPE_TABLE`](#pscope_table)
- [`PSCOPE_TABLE_AMD64`](#pscope_table_amd64)
- [`PSCOPE_TABLE_ARM64`](#pscope_table_arm64)
- [`PSCRUB_DATA_INPUT`](#pscrub_data_input)
- [`PSCRUB_DATA_OUTPUT`](#pscrub_data_output)
- [`PSCRUB_PARITY_EXTENT`](#pscrub_parity_extent)
- [`PSCRUB_PARITY_EXTENT_DATA`](#pscrub_parity_extent_data)
- [`PSECURE_MEMORY_CACHE_CALLBACK`](#psecure_memory_cache_callback)
- [`PSECURITY_ATTRIBUTES_OPAQUE`](#psecurity_attributes_opaque)
- [`PSECURITY_CAPABILITIES`](#psecurity_capabilities)
- [`PSECURITY_CONTEXT_TRACKING_MODE`](#psecurity_context_tracking_mode)
- [`PSECURITY_DESCRIPTOR`](#psecurity_descriptor)
- [`PSECURITY_DESCRIPTOR_CONTROL`](#psecurity_descriptor_control)
- [`PSECURITY_IMPERSONATION_LEVEL`](#psecurity_impersonation_level)
- [`PSECURITY_INFORMATION`](#psecurity_information)
- [`PSECURITY_OBJECT_AI_PARAMS`](#psecurity_object_ai_params)
- [`PSECURITY_QUALITY_OF_SERVICE`](#psecurity_quality_of_service)
- [`PSERVERSILO_BASIC_INFORMATION`](#pserversilo_basic_information)
- [`PSERVERSILO_STATE`](#pserversilo_state)
- [`PSET_POWER_SETTING_VALUE`](#pset_power_setting_value)
- [`PSE_ACCESS_REPLY`](#pse_access_reply)
- [`PSE_ACCESS_REQUEST`](#pse_access_request)
- [`PSE_IMAGE_SIGNATURE_TYPE`](#pse_image_signature_type)
- [`PSE_IMPERSONATION_STATE`](#pse_impersonation_state)
- [`PSE_SECURITY_DESCRIPTOR`](#pse_security_descriptor)
- [`PSE_SID`](#pse_sid)
- [`PSE_SIGNING_LEVEL`](#pse_signing_level)
- [`PSE_TOKEN_USER`](#pse_token_user)
- [`PSHARED_VIRTUAL_DISK_SUPPORT`](#pshared_virtual_disk_support)
- [`PSHORT`](#pshort)
- [`PSID`](#psid)
- [`PSID_AND_ATTRIBUTES`](#psid_and_attributes)
- [`PSID_AND_ATTRIBUTES_ARRAY`](#psid_and_attributes_array)
- [`PSID_AND_ATTRIBUTES_HASH`](#psid_and_attributes_hash)
- [`PSID_HASH_ENTRY`](#psid_hash_entry)
- [`PSID_IDENTIFIER_AUTHORITY`](#psid_identifier_authority)
- [`PSID_NAME_USE`](#psid_name_use)
- [`PSILOOBJECT_BASIC_INFORMATION`](#psiloobject_basic_information)
- [`PSINGLE_LIST_ENTRY`](#psingle_list_entry)
- [`PSLIST_ENTRY`](#pslist_entry)
- [`PSLIST_HEADER`](#pslist_header)
- [`PSTR`](#pstr)
- [`PSUPPORTED_OS_INFO`](#psupported_os_info)
- [`PSYSTEM_ACCESS_FILTER_ACE`](#psystem_access_filter_ace)
- [`PSYSTEM_ALARM_ACE`](#psystem_alarm_ace)
- [`PSYSTEM_ALARM_CALLBACK_ACE`](#psystem_alarm_callback_ace)
- [`PSYSTEM_ALARM_CALLBACK_OBJECT_ACE`](#psystem_alarm_callback_object_ace)
- [`PSYSTEM_ALARM_OBJECT_ACE`](#psystem_alarm_object_ace)
- [`PSYSTEM_AUDIT_ACE`](#psystem_audit_ace)
- [`PSYSTEM_AUDIT_CALLBACK_ACE`](#psystem_audit_callback_ace)
- [`PSYSTEM_AUDIT_CALLBACK_OBJECT_ACE`](#psystem_audit_callback_object_ace)
- [`PSYSTEM_AUDIT_OBJECT_ACE`](#psystem_audit_object_ace)
- [`PSYSTEM_BATTERY_STATE`](#psystem_battery_state)
- [`PSYSTEM_CPU_SET_INFORMATION`](#psystem_cpu_set_information)
- [`PSYSTEM_LOGICAL_PROCESSOR_INFORMATION`](#psystem_logical_processor_information)
- [`PSYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX`](#psystem_logical_processor_information_ex)
- [`PSYSTEM_MANDATORY_LABEL_ACE`](#psystem_mandatory_label_ace)
- [`PSYSTEM_POWER_CAPABILITIES`](#psystem_power_capabilities)
- [`PSYSTEM_POWER_LEVEL`](#psystem_power_level)
- [`PSYSTEM_POWER_POLICY`](#psystem_power_policy)
- [`PSYSTEM_POWER_STATE`](#psystem_power_state)
- [`PSYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION`](#psystem_processor_cycle_time_information)
- [`PSYSTEM_PROCESS_TRUST_LABEL_ACE`](#psystem_process_trust_label_ace)
- [`PSYSTEM_RESOURCE_ATTRIBUTE_ACE`](#psystem_resource_attribute_ace)
- [`PSYSTEM_SCOPED_POLICY_ID_ACE`](#psystem_scoped_policy_id_ace)
- [`PTAPE_CREATE_PARTITION`](#ptape_create_partition)
- [`PTAPE_ERASE`](#ptape_erase)
- [`PTAPE_GET_DRIVE_PARAMETERS`](#ptape_get_drive_parameters)
- [`PTAPE_GET_MEDIA_PARAMETERS`](#ptape_get_media_parameters)
- [`PTAPE_GET_POSITION`](#ptape_get_position)
- [`PTAPE_PREPARE`](#ptape_prepare)
- [`PTAPE_SET_DRIVE_PARAMETERS`](#ptape_set_drive_parameters)
- [`PTAPE_SET_MEDIA_PARAMETERS`](#ptape_set_media_parameters)
- [`PTAPE_SET_POSITION`](#ptape_set_position)
- [`PTAPE_WMI_OPERATIONS`](#ptape_wmi_operations)
- [`PTAPE_WRITE_MARKS`](#ptape_write_marks)
- [`PTERMINATION_HANDLER`](#ptermination_handler)
- [`PTOKEN_ACCESS_INFORMATION`](#ptoken_access_information)
- [`PTOKEN_APPCONTAINER_INFORMATION`](#ptoken_appcontainer_information)
- [`PTOKEN_AUDIT_POLICY`](#ptoken_audit_policy)
- [`PTOKEN_BNO_ISOLATION_INFORMATION`](#ptoken_bno_isolation_information)
- [`PTOKEN_CONTROL`](#ptoken_control)
- [`PTOKEN_DEFAULT_DACL`](#ptoken_default_dacl)
- [`PTOKEN_DEVICE_CLAIMS`](#ptoken_device_claims)
- [`PTOKEN_ELEVATION`](#ptoken_elevation)
- [`PTOKEN_ELEVATION_TYPE`](#ptoken_elevation_type)
- [`PTOKEN_GROUPS`](#ptoken_groups)
- [`PTOKEN_GROUPS_AND_PRIVILEGES`](#ptoken_groups_and_privileges)
- [`PTOKEN_INFORMATION_CLASS`](#ptoken_information_class)
- [`PTOKEN_LINKED_TOKEN`](#ptoken_linked_token)
- [`PTOKEN_MANDATORY_LABEL`](#ptoken_mandatory_label)
- [`PTOKEN_MANDATORY_POLICY`](#ptoken_mandatory_policy)
- [`PTOKEN_ORIGIN`](#ptoken_origin)
- [`PTOKEN_OWNER`](#ptoken_owner)
- [`PTOKEN_PRIMARY_GROUP`](#ptoken_primary_group)
- [`PTOKEN_PRIVILEGES`](#ptoken_privileges)
- [`PTOKEN_SID_INFORMATION`](#ptoken_sid_information)
- [`PTOKEN_SOURCE`](#ptoken_source)
- [`PTOKEN_STATISTICS`](#ptoken_statistics)
- [`PTOKEN_TYPE`](#ptoken_type)
- [`PTOKEN_USER`](#ptoken_user)
- [`PTOKEN_USER_CLAIMS`](#ptoken_user_claims)
- [`PTP_CALLBACK_ENVIRON`](#ptp_callback_environ)
- [`PTP_CALLBACK_INSTANCE`](#ptp_callback_instance)
- [`PTP_CLEANUP_GROUP`](#ptp_cleanup_group)
- [`PTP_CLEANUP_GROUP_CANCEL_CALLBACK`](#ptp_cleanup_group_cancel_callback)
- [`PTP_IO`](#ptp_io)
- [`PTP_POOL`](#ptp_pool)
- [`PTP_POOL_STACK_INFORMATION`](#ptp_pool_stack_information)
- [`PTP_SIMPLE_CALLBACK`](#ptp_simple_callback)
- [`PTP_TIMER`](#ptp_timer)
- [`PTP_TIMER_CALLBACK`](#ptp_timer_callback)
- [`PTP_VERSION`](#ptp_version)
- [`PTP_WAIT`](#ptp_wait)
- [`PTP_WAIT_CALLBACK`](#ptp_wait_callback)
- [`PTP_WORK`](#ptp_work)
- [`PTP_WORK_CALLBACK`](#ptp_work_callback)
- [`PTRANSACTIONMANAGER_BASIC_INFORMATION`](#ptransactionmanager_basic_information)
- [`PTRANSACTIONMANAGER_LOGPATH_INFORMATION`](#ptransactionmanager_logpath_information)
- [`PTRANSACTIONMANAGER_LOG_INFORMATION`](#ptransactionmanager_log_information)
- [`PTRANSACTIONMANAGER_OLDEST_INFORMATION`](#ptransactionmanager_oldest_information)
- [`PTRANSACTIONMANAGER_RECOVERY_INFORMATION`](#ptransactionmanager_recovery_information)
- [`PTRANSACTION_BASIC_INFORMATION`](#ptransaction_basic_information)
- [`PTRANSACTION_BIND_INFORMATION`](#ptransaction_bind_information)
- [`PTRANSACTION_ENLISTMENTS_INFORMATION`](#ptransaction_enlistments_information)
- [`PTRANSACTION_ENLISTMENT_PAIR`](#ptransaction_enlistment_pair)
- [`PTRANSACTION_LIST_ENTRY`](#ptransaction_list_entry)
- [`PTRANSACTION_LIST_INFORMATION`](#ptransaction_list_information)
- [`PTRANSACTION_PROPERTIES_INFORMATION`](#ptransaction_properties_information)
- [`PTRANSACTION_SUPERIOR_ENLISTMENT_INFORMATION`](#ptransaction_superior_enlistment_information)
- [`PUCSCHAR`](#pucschar)
- [`PUCSSTR`](#pucsstr)
- [`PULARGE_INTEGER`](#pularge_integer)
- [`PULONGLONG`](#pulonglong)
- [`PUMS_CREATE_THREAD_ATTRIBUTES`](#pums_create_thread_attributes)
- [`PUNWIND_HISTORY_TABLE`](#punwind_history_table)
- [`PUNWIND_HISTORY_TABLE_ENTRY`](#punwind_history_table_entry)
- [`PUNZWCH`](#punzwch)
- [`PUSER_ACTIVITY_PRESENCE`](#puser_activity_presence)
- [`PUUCSCHAR`](#puucschar)
- [`PUUCSSTR`](#puucsstr)
- [`PUWSTR`](#puwstr)
- [`PUZZWSTR`](#puzzwstr)
- [`PVECTORED_EXCEPTION_HANDLER`](#pvectored_exception_handler)
- [`PVOID`](#pvoid)
- [`PVOID64`](#pvoid64)
- [`PWCH`](#pwch)
- [`PWCHAR`](#pwchar)
- [`PWOW64_ARCHITECTURE_INFORMATION`](#pwow64_architecture_information)
- [`PWOW64_CONTEXT`](#pwow64_context)
- [`PWOW64_DESCRIPTOR_TABLE_ENTRY`](#pwow64_descriptor_table_entry)
- [`PWOW64_FLOATING_SAVE_AREA`](#pwow64_floating_save_area)
- [`PWOW64_LDT_ENTRY`](#pwow64_ldt_entry)
- [`PWSTR`](#pwstr)
- [`PXMM_SAVE_AREA32`](#pxmm_save_area32)
- [`PXSAVE_AREA`](#pxsave_area)
- [`PXSAVE_AREA_HEADER`](#pxsave_area_header)
- [`PXSAVE_FORMAT`](#pxsave_format)
- [`PXSTATE_CONFIGURATION`](#pxstate_configuration)
- [`PXSTATE_CONTEXT`](#pxstate_context)
- [`PXSTATE_FEATURE`](#pxstate_feature)
- [`PZPCSTR`](#pzpcstr)
- [`PZPCWSTR`](#pzpcwstr)
- [`PZPSTR`](#pzpstr)
- [`PZPWSTR`](#pzpwstr)
- [`PZZSTR`](#pzzstr)
- [`PZZWSTR`](#pzzwstr)
- [`RESOURCEMANAGER_INFORMATION_CLASS`](#resourcemanager_information_class)
- [`RTL_OSVERSIONINFOEXW`](#rtl_osversioninfoexw)
- [`RTL_OSVERSIONINFOW`](#rtl_osversioninfow)
- [`RTL_REFERENCE_COUNT`](#rtl_reference_count)
- [`RTL_REFERENCE_COUNT32`](#rtl_reference_count32)
- [`RTL_RESOURCE_DEBUG`](#rtl_resource_debug)
- [`RTL_UMS_SCHEDULER_REASON`](#rtl_ums_scheduler_reason)
- [`RTL_UMS_THREAD_INFO_CLASS`](#rtl_ums_thread_info_class)
- [`RUNTIME_FUNCTION`](#runtime_function)
- [`ReplacesCorHdrNumericDefines`](#replacescorhdrnumericdefines)
- [`SCOPE_TABLE`](#scope_table)
- [`SECURITY_CONTEXT_TRACKING_MODE`](#security_context_tracking_mode)
- [`SECURITY_DESCRIPTOR_CONTROL`](#security_descriptor_control)
- [`SECURITY_IMPERSONATION_LEVEL`](#security_impersonation_level)
- [`SECURITY_INFORMATION`](#security_information)
- [`SERVERSILO_STATE`](#serversilo_state)
- [`SERVICE_ERROR_TYPE`](#service_error_type)
- [`SERVICE_LOAD_TYPE`](#service_load_type)
- [`SERVICE_NODE_TYPE`](#service_node_type)
- [`SE_IMAGE_SIGNATURE_TYPE`](#se_image_signature_type)
- [`SE_LEARNING_MODE_DATA_TYPE`](#se_learning_mode_data_type)
- [`SE_SIGNING_LEVEL`](#se_signing_level)
- [`SHORT`](#short)
- [`SID_AND_ATTRIBUTES_ARRAY`](#sid_and_attributes_array)
- [`SID_HASH_ENTRY`](#sid_hash_entry)
- [`SID_NAME_USE`](#sid_name_use)
- [`SYSTEM_POWER_CONDITION`](#system_power_condition)
- [`SYSTEM_POWER_STATE`](#system_power_state)
- [`SharedVirtualDiskHandleState`](#sharedvirtualdiskhandlestate)
- [`SharedVirtualDiskSupportType`](#sharedvirtualdisksupporttype)
- [`TAPE_DRIVE_PROBLEM_TYPE`](#tape_drive_problem_type)
- [`TOKEN_ELEVATION_TYPE`](#token_elevation_type)
- [`TOKEN_INFORMATION_CLASS`](#token_information_class)
- [`TOKEN_TYPE`](#token_type)
- [`TP_CALLBACK_ENVIRON`](#tp_callback_environ)
- [`TP_CALLBACK_PRIORITY`](#tp_callback_priority)
- [`TP_VERSION`](#tp_version)
- [`TP_WAIT_RESULT`](#tp_wait_result)
- [`TRANSACTIONMANAGER_INFORMATION_CLASS`](#transactionmanager_information_class)
- [`TRANSACTION_INFORMATION_CLASS`](#transaction_information_class)
- [`TRANSACTION_OUTCOME`](#transaction_outcome)
- [`TRANSACTION_STATE`](#transaction_state)
- [`UCSCHAR`](#ucschar)
- [`ULONGLONG`](#ulonglong)
- [`USER_ACTIVITY_PRESENCE`](#user_activity_presence)
- [`USN`](#usn)
- [`VOID`](#void)
- [`WAITORTIMERCALLBACK`](#waitortimercallback)
- [`WAITORTIMERCALLBACKFUNC`](#waitortimercallbackfunc)
- [`WCHAR`](#wchar)
- [`WELL_KNOWN_SID_TYPE`](#well_known_sid_type)
- [`WORKERCALLBACKFUNC`](#workercallbackfunc)
- [`XMM_SAVE_AREA32`](#xmm_save_area32)
- [`_PIMAGE_RUNTIME_FUNCTION_ENTRY`](#_pimage_runtime_function_entry)

---

## winapi::um::winnt::ACCESS_ALLOWED_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACCESS_ALLOWED_ACE`



## winapi::um::winnt::ACCESS_ALLOWED_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_ALLOWED_CALLBACK_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACCESS_ALLOWED_CALLBACK_ACE`



## winapi::um::winnt::ACCESS_ALLOWED_CALLBACK_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_ALLOWED_CALLBACK_OBJECT_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `Flags: shared::minwindef::DWORD`
- `ObjectType: shared::guiddef::GUID`
- `InheritedObjectType: shared::guiddef::GUID`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACCESS_ALLOWED_CALLBACK_OBJECT_ACE`



## winapi::um::winnt::ACCESS_ALLOWED_CALLBACK_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_ALLOWED_COMPOUND_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_ALLOWED_OBJECT_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `Flags: shared::minwindef::DWORD`
- `ObjectType: shared::guiddef::GUID`
- `InheritedObjectType: shared::guiddef::GUID`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACCESS_ALLOWED_OBJECT_ACE`



## winapi::um::winnt::ACCESS_ALLOWED_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_DENIED_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACCESS_DENIED_ACE`



## winapi::um::winnt::ACCESS_DENIED_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_DENIED_CALLBACK_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACCESS_DENIED_CALLBACK_ACE`



## winapi::um::winnt::ACCESS_DENIED_CALLBACK_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_DENIED_CALLBACK_OBJECT_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `Flags: shared::minwindef::DWORD`
- `ObjectType: shared::guiddef::GUID`
- `InheritedObjectType: shared::guiddef::GUID`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACCESS_DENIED_CALLBACK_OBJECT_ACE`



## winapi::um::winnt::ACCESS_DENIED_CALLBACK_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_DENIED_OBJECT_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `Flags: shared::minwindef::DWORD`
- `ObjectType: shared::guiddef::GUID`
- `InheritedObjectType: shared::guiddef::GUID`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACCESS_DENIED_OBJECT_ACE`



## winapi::um::winnt::ACCESS_DENIED_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_DS_OBJECT_TYPE_NAME

*Constant*: `&'static str`



## winapi::um::winnt::ACCESS_DS_SOURCE

*Constant*: `&'static str`



## winapi::um::winnt::ACCESS_FILTER_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::ACCESS_MASK

*Type Alias*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACCESS_MAX_LEVEL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::ACCESS_MAX_MS_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_MAX_MS_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_MAX_MS_V2_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_MAX_MS_V3_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_MAX_MS_V4_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_MAX_MS_V5_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_MIN_MS_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_MIN_MS_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACCESS_OBJECT_GUID

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::ACCESS_PROPERTY_GUID

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::ACCESS_PROPERTY_SET_GUID

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::ACCESS_REASON

*Type Alias*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACCESS_REASONS

*Struct*

**Fields:**
- `Data: [ACCESS_REASON; 32]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACCESS_REASONS`



## winapi::um::winnt::ACCESS_REASON_DATA_MASK

*Constant*: `ACCESS_REASON`



## winapi::um::winnt::ACCESS_REASON_EXDATA_MASK

*Constant*: `ACCESS_REASON`



## winapi::um::winnt::ACCESS_REASON_STAGING_MASK

*Constant*: `ACCESS_REASON`



## winapi::um::winnt::ACCESS_REASON_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::ACCESS_REASON_TYPE_MASK

*Constant*: `ACCESS_REASON`



## winapi::um::winnt::ACCESS_SYSTEM_SECURITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACE_HEADER

*Struct*

**Fields:**
- `AceType: shared::minwindef::BYTE`
- `AceFlags: shared::minwindef::BYTE`
- `AceSize: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACE_HEADER`



## winapi::um::winnt::ACE_INHERITED_OBJECT_TYPE_PRESENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACE_OBJECT_TYPE_PRESENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACL

*Struct*

**Fields:**
- `AclRevision: shared::minwindef::BYTE`
- `Sbz1: shared::minwindef::BYTE`
- `AclSize: shared::minwindef::WORD`
- `AceCount: shared::minwindef::WORD`
- `Sbz2: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACL`



## winapi::um::winnt::ACL_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::winnt::ACL_REVISION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACL_REVISION1

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACL_REVISION2

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACL_REVISION3

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACL_REVISION4

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACL_REVISION_DS

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ACL_REVISION_INFORMATION

*Struct*

**Fields:**
- `AclRevision: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACL_REVISION_INFORMATION`



## winapi::um::winnt::ACL_SIZE_INFORMATION

*Struct*

**Fields:**
- `AceCount: shared::minwindef::DWORD`
- `AclBytesInUse: shared::minwindef::DWORD`
- `AclBytesFree: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACL_SIZE_INFORMATION`



## winapi::um::winnt::ACPI_PPM_HARDWARE_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACPI_PPM_SOFTWARE_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACPI_PPM_SOFTWARE_ANY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACTCTX_COMPATIBILITY_ELEMENT_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::ACTCTX_COMPATIBILITY_ELEMENT_TYPE_MITIGATION

*Constant*: `ACTCTX_COMPATIBILITY_ELEMENT_TYPE`



## winapi::um::winnt::ACTCTX_COMPATIBILITY_ELEMENT_TYPE_OS

*Constant*: `ACTCTX_COMPATIBILITY_ELEMENT_TYPE`



## winapi::um::winnt::ACTCTX_COMPATIBILITY_ELEMENT_TYPE_UNKNOWN

*Constant*: `ACTCTX_COMPATIBILITY_ELEMENT_TYPE`



## winapi::um::winnt::ACTCTX_REQUESTED_RUN_LEVEL

*Type Alias*: `u32`



## winapi::um::winnt::ACTCTX_RUN_LEVEL_AS_INVOKER

*Constant*: `ACTCTX_REQUESTED_RUN_LEVEL`



## winapi::um::winnt::ACTCTX_RUN_LEVEL_HIGHEST_AVAILABLE

*Constant*: `ACTCTX_REQUESTED_RUN_LEVEL`



## winapi::um::winnt::ACTCTX_RUN_LEVEL_NUMBERS

*Constant*: `ACTCTX_REQUESTED_RUN_LEVEL`



## winapi::um::winnt::ACTCTX_RUN_LEVEL_REQUIRE_ADMIN

*Constant*: `ACTCTX_REQUESTED_RUN_LEVEL`



## winapi::um::winnt::ACTCTX_RUN_LEVEL_UNSPECIFIED

*Constant*: `ACTCTX_REQUESTED_RUN_LEVEL`



## winapi::um::winnt::ACTIVATIONCONTEXTINFOCLASS

*Type Alias*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::ACTIVATION_CONTEXT

*Struct*

**Fields:**
- `dummy: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACTIVATION_CONTEXT`



## winapi::um::winnt::ACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION

*Struct*

**Fields:**
- `ulFlags: shared::minwindef::DWORD`
- `ulEncodedAssemblyIdentityLength: shared::minwindef::DWORD`
- `ulManifestPathType: shared::minwindef::DWORD`
- `ulManifestPathLength: shared::minwindef::DWORD`
- `liManifestLastWriteTime: LARGE_INTEGER`
- `ulPolicyPathType: shared::minwindef::DWORD`
- `ulPolicyPathLength: shared::minwindef::DWORD`
- `liPolicyLastWriteTime: LARGE_INTEGER`
- `ulMetadataSatelliteRosterIndex: shared::minwindef::DWORD`
- `ulManifestVersionMajor: shared::minwindef::DWORD`
- `ulManifestVersionMinor: shared::minwindef::DWORD`
- `ulPolicyVersionMajor: shared::minwindef::DWORD`
- `ulPolicyVersionMinor: shared::minwindef::DWORD`
- `ulAssemblyDirectoryNameLength: shared::minwindef::DWORD`
- `lpAssemblyEncodedAssemblyIdentity: PCWSTR`
- `lpAssemblyManifestPath: PCWSTR`
- `lpAssemblyPolicyPath: PCWSTR`
- `lpAssemblyDirectoryName: PCWSTR`
- `ulFileCount: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION`



## winapi::um::winnt::ACTIVATION_CONTEXT_COMPATIBILITY_INFORMATION

*Struct*

**Fields:**
- `ElementCount: shared::minwindef::DWORD`
- `Elements: [COMPATIBILITY_CONTEXT_ELEMENT; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACTIVATION_CONTEXT_COMPATIBILITY_INFORMATION`



## winapi::um::winnt::ACTIVATION_CONTEXT_DETAILED_INFORMATION

*Struct*

**Fields:**
- `dwFlags: shared::minwindef::DWORD`
- `ulFormatVersion: shared::minwindef::DWORD`
- `ulAssemblyCount: shared::minwindef::DWORD`
- `ulRootManifestPathType: shared::minwindef::DWORD`
- `ulRootManifestPathChars: shared::minwindef::DWORD`
- `ulRootConfigurationPathType: shared::minwindef::DWORD`
- `ulRootConfigurationPathChars: shared::minwindef::DWORD`
- `ulAppDirPathType: shared::minwindef::DWORD`
- `ulAppDirPathChars: shared::minwindef::DWORD`
- `lpRootManifestPath: PCWSTR`
- `lpRootConfigurationPath: PCWSTR`
- `lpAppDirPath: PCWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACTIVATION_CONTEXT_DETAILED_INFORMATION`



## winapi::um::winnt::ACTIVATION_CONTEXT_INFO_CLASS

*Type Alias*: `u32`



## winapi::um::winnt::ACTIVATION_CONTEXT_PATH_TYPE_ASSEMBLYREF

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACTIVATION_CONTEXT_PATH_TYPE_NONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACTIVATION_CONTEXT_PATH_TYPE_URL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACTIVATION_CONTEXT_PATH_TYPE_WIN32_FILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ACTIVATION_CONTEXT_QUERY_INDEX

*Struct*

**Fields:**
- `ulAssemblyIndex: shared::minwindef::DWORD`
- `ulFileIndexInAssembly: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACTIVATION_CONTEXT_QUERY_INDEX`



## winapi::um::winnt::ACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION

*Struct*

**Fields:**
- `ulFlags: shared::minwindef::DWORD`
- `RunLevel: ACTCTX_REQUESTED_RUN_LEVEL`
- `UiAccess: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_APPLICATION_SETTINGS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_ASSEMBLY_INFORMATION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_CLR_SURROGATES

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_COMPATIBILITY_INFO

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_COM_INTERFACE_REDIRECTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_COM_PROGID_REDIRECTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_COM_SERVER_REDIRECTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_COM_TYPE_LIBRARY_REDIRECTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_DLL_REDIRECTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_GLOBAL_OBJECT_RENAME_TABLE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ACTIVATION_CONTEXT_SECTION_WINDOW_CLASS_REDIRECTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::ADMINISTRATOR_POWER_POLICY

*Struct*

**Fields:**
- `MinSleep: SYSTEM_POWER_STATE`
- `MaxSleep: SYSTEM_POWER_STATE`
- `MinVideoTimeout: shared::minwindef::DWORD`
- `MaxVideoTimeout: shared::minwindef::DWORD`
- `MinSpindownTimeout: shared::minwindef::DWORD`
- `MaxSpindownTimeout: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ADMINISTRATOR_POWER_POLICY`



## winapi::um::winnt::ALL_POWERSCHEMES_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::ALL_PROCESSOR_GROUPS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::ANONYMOUS_LOGON_LUID

*Constant*: `LUID`



## winapi::um::winnt::ANON_OBJECT_HEADER

*Struct*

**Fields:**
- `Sig1: shared::minwindef::WORD`
- `Sig2: shared::minwindef::WORD`
- `Version: shared::minwindef::WORD`
- `Machine: shared::minwindef::WORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `ClassID: shared::guiddef::CLSID`
- `SizeOfData: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ANON_OBJECT_HEADER`



## winapi::um::winnt::ANON_OBJECT_HEADER_BIGOBJ

*Struct*

**Fields:**
- `Sig1: shared::minwindef::WORD`
- `Sig2: shared::minwindef::WORD`
- `Version: shared::minwindef::WORD`
- `Machine: shared::minwindef::WORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `ClassID: shared::guiddef::CLSID`
- `SizeOfData: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`
- `MetaDataSize: shared::minwindef::DWORD`
- `MetaDataOffset: shared::minwindef::DWORD`
- `NumberOfSections: shared::minwindef::DWORD`
- `PointerToSymbolTable: shared::minwindef::DWORD`
- `NumberOfSymbols: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ANON_OBJECT_HEADER_BIGOBJ`



## winapi::um::winnt::ANON_OBJECT_HEADER_V2

*Struct*

**Fields:**
- `Sig1: shared::minwindef::WORD`
- `Sig2: shared::minwindef::WORD`
- `Version: shared::minwindef::WORD`
- `Machine: shared::minwindef::WORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `ClassID: shared::guiddef::CLSID`
- `SizeOfData: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`
- `MetaDataSize: shared::minwindef::DWORD`
- `MetaDataOffset: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ANON_OBJECT_HEADER_V2`



## winapi::um::winnt::ANSI_NULL

*Constant*: `CHAR`



## winapi::um::winnt::ANYSIZE_ARRAY

*Constant*: `usize`



## winapi::um::winnt::APC_CALLBACK_FUNCTION

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::APPLICATIONLAUNCH_SETTING_VALUE

*Struct*

**Fields:**
- `ActivationTime: LARGE_INTEGER`
- `Flags: shared::minwindef::DWORD`
- `ButtonInstanceID: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> APPLICATIONLAUNCH_SETTING_VALUE`



## winapi::um::winnt::APPLICATION_ERROR_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ASSEMBLY_DLL_REDIRECTION_DETAILED_INFORMATION

*Type Alias*: `ASSEMBLY_FILE_DETAILED_INFORMATION`



## winapi::um::winnt::ASSEMBLY_FILE_DETAILED_INFORMATION

*Struct*

**Fields:**
- `ulFlags: shared::minwindef::DWORD`
- `ulFilenameLength: shared::minwindef::DWORD`
- `ulPathLength: shared::minwindef::DWORD`
- `lpFileName: PCWSTR`
- `lpFilePath: PCWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ASSEMBLY_FILE_DETAILED_INFORMATION`



## winapi::um::winnt::ATTRIBUTE_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::AUDIT_ALLOW_NO_PRIVILEGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::AUDIT_EVENT_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::AccessReasonAllowedAce

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonAllowedParentAce

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonDeniedAce

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonDeniedParentAce

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonEmptyDacl

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonFilterAce

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonFromPrivilege

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonIntegrityLevel

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonMissingPrivilege

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonNoGrant

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonNoSD

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonNone

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonNotGrantedByCape

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonNotGrantedByParentCape

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonNotGrantedToAppContainer

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonNullDacl

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonOwnership

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AccessReasonTrustLabel

*Constant*: `ACCESS_REASON_TYPE`



## winapi::um::winnt::AclRevisionInformation

*Constant*: `ACL_INFORMATION_CLASS`



## winapi::um::winnt::AclSizeInformation

*Constant*: `ACL_INFORMATION_CLASS`



## winapi::um::winnt::ActivationContextBasicInformation

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::ActivationContextDetailedInformation

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::ActivationContextManifestResourceName

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::AdapterType

*Constant*: `SERVICE_NODE_TYPE`



## winapi::um::winnt::AdministratorPowerPolicy

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::AssemblyDetailedInformationInActivationContext

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::AssemblyDetailedInformationInActivationContxt

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::AuditEventDirectoryServiceAccess

*Constant*: `AUDIT_EVENT_TYPE`



## winapi::um::winnt::AuditEventObjectAccess

*Constant*: `AUDIT_EVENT_TYPE`



## winapi::um::winnt::AutoLoad

*Constant*: `SERVICE_LOAD_TYPE`



## winapi::um::winnt::BACKUP_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::BATTERY_DISCHARGE_FLAGS_ENABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::BATTERY_DISCHARGE_FLAGS_EVENTCODE_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::BATTERY_REPORTING_SCALE

*Struct*

**Fields:**
- `Granularity: shared::minwindef::DWORD`
- `Capacity: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> BATTERY_REPORTING_SCALE`



## winapi::um::winnt::BOOLEAN

*Type Alias*: `shared::minwindef::BYTE`



## winapi::um::winnt::BTYPE

*Function*

```rust
fn BTYPE(x: shared::minwindef::WORD) -> bool
```



## winapi::um::winnt::BatteryDeviceState

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::BootLoad

*Constant*: `SERVICE_LOAD_TYPE`



## winapi::um::winnt::CACHE_DESCRIPTOR

*Struct*

**Fields:**
- `Level: shared::minwindef::BYTE`
- `Associativity: shared::minwindef::BYTE`
- `LineSize: shared::minwindef::WORD`
- `Size: shared::minwindef::DWORD`
- `Type: PROCESSOR_CACHE_TYPE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CACHE_DESCRIPTOR`



## winapi::um::winnt::CACHE_FULLY_ASSOCIATIVE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::CACHE_RELATIONSHIP

*Struct*

**Fields:**
- `Level: shared::minwindef::BYTE`
- `Associativity: shared::minwindef::BYTE`
- `LineSize: shared::minwindef::WORD`
- `CacheSize: shared::minwindef::DWORD`
- `Type: PROCESSOR_CACHE_TYPE`
- `Reserved: [shared::minwindef::BYTE; 20]`
- `GroupMask: GROUP_AFFINITY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CACHE_RELATIONSHIP`



## winapi::um::winnt::CCHAR

*Type Alias*: `ctypes::c_char`



## winapi::um::winnt::CFG_CALL_TARGET_CONVERT_EXPORT_SUPPRESSED_TO_VALID

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::CFG_CALL_TARGET_INFO

*Struct*

**Fields:**
- `Offset: shared::basetsd::ULONG_PTR`
- `Flags: shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CFG_CALL_TARGET_INFO`



## winapi::um::winnt::CFG_CALL_TARGET_PROCESSED

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::CFG_CALL_TARGET_VALID

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::CHAR

*Type Alias*: `ctypes::c_char`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTES_INFORMATION

*Struct*

**Fields:**
- `Version: shared::minwindef::WORD`
- `Reserved: shared::minwindef::WORD`
- `AttributeCount: shared::minwindef::DWORD`
- `Attribute: CLAIM_SECURITY_ATTRIBUTES_INFORMATION_Attribute`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLAIM_SECURITY_ATTRIBUTES_INFORMATION`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTES_INFORMATION_Attribute

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn pAttributeV1(self: &Self) -> &PCLAIM_SECURITY_ATTRIBUTE_V1`
- `fn pAttributeV1_mut(self: & mut Self) -> & mut PCLAIM_SECURITY_ATTRIBUTE_V1`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLAIM_SECURITY_ATTRIBUTES_INFORMATION_Attribute`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTES_INFORMATION_VERSION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTES_INFORMATION_VERSION_V1

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_CUSTOM_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_DISABLED_BY_DEFAULT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_FQBN_VALUE

*Struct*

**Fields:**
- `Version: shared::basetsd::DWORD64`
- `Name: PWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLAIM_SECURITY_ATTRIBUTE_FQBN_VALUE`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_MANDATORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_NON_INHERITABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE

*Struct*

**Fields:**
- `pValue: PVOID`
- `ValueLength: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLAIM_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1

*Struct*

**Fields:**
- `Name: shared::minwindef::DWORD`
- `ValueType: shared::minwindef::WORD`
- `Reserved: shared::minwindef::WORD`
- `Flags: shared::minwindef::DWORD`
- `ValueCount: shared::minwindef::DWORD`
- `Values: CLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1_Values`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1_Values

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn pInt64(self: &Self) -> &[DWORD; 1]`
- `fn pInt64_mut(self: & mut Self) -> & mut [DWORD; 1]`
- `fn pUint64(self: &Self) -> &[DWORD; 1]`
- `fn pUint64_mut(self: & mut Self) -> & mut [DWORD; 1]`
- `fn ppString(self: &Self) -> &[DWORD; 1]`
- `fn ppString_mut(self: & mut Self) -> & mut [DWORD; 1]`
- `fn pFqbn(self: &Self) -> &[DWORD; 1]`
- `fn pFqbn_mut(self: & mut Self) -> & mut [DWORD; 1]`
- `fn pOctetString(self: &Self) -> &[DWORD; 1]`
- `fn pOctetString_mut(self: & mut Self) -> & mut [DWORD; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1_Values`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_TYPE_BOOLEAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_TYPE_FQBN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_TYPE_INT64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_TYPE_INVALID

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_TYPE_OCTET_STRING

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_TYPE_SID

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_TYPE_STRING

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_TYPE_UINT64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_USE_FOR_DENY_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_V1

*Struct*

**Fields:**
- `Name: PWSTR`
- `ValueType: shared::minwindef::WORD`
- `Reserved: shared::minwindef::WORD`
- `Flags: shared::minwindef::DWORD`
- `ValueCount: shared::minwindef::DWORD`
- `Values: CLAIM_SECURITY_ATTRIBUTE_V1_Values`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLAIM_SECURITY_ATTRIBUTE_V1`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_V1_Values

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn pInt64(self: &Self) -> &PLONG64`
- `fn pInt64_mut(self: & mut Self) -> & mut PLONG64`
- `fn pUint64(self: &Self) -> &PDWORD64`
- `fn pUint64_mut(self: & mut Self) -> & mut PDWORD64`
- `fn ppString(self: &Self) -> &PWSTR`
- `fn ppString_mut(self: & mut Self) -> & mut PWSTR`
- `fn pFqbn(self: &Self) -> &PCLAIM_SECURITY_ATTRIBUTE_FQBN_VALUE`
- `fn pFqbn_mut(self: & mut Self) -> & mut PCLAIM_SECURITY_ATTRIBUTE_FQBN_VALUE`
- `fn pOctetString(self: &Self) -> &PCLAIM_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`
- `fn pOctetString_mut(self: & mut Self) -> & mut PCLAIM_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLAIM_SECURITY_ATTRIBUTE_V1_Values`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CLAIM_SECURITY_ATTRIBUTE_VALUE_CASE_SENSITIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CM_POWER_DATA

*Struct*

**Fields:**
- `PD_Size: shared::minwindef::DWORD`
- `PD_MostRecentPowerState: DEVICE_POWER_STATE`
- `PD_Capabilities: shared::minwindef::DWORD`
- `PD_D1Latency: shared::minwindef::DWORD`
- `PD_D2Latency: shared::minwindef::DWORD`
- `PD_D3Latency: shared::minwindef::DWORD`
- `PD_PowerStateMapping: [DEVICE_POWER_STATE; 7]`
- `PD_DeepestSystemWake: SYSTEM_POWER_STATE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CM_POWER_DATA`



## winapi::um::winnt::CM_SERVICE_MEASURED_BOOT_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CM_SERVICE_NETWORK_BOOT_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CM_SERVICE_SD_DISK_BOOT_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CM_SERVICE_USB3_DISK_BOOT_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CM_SERVICE_USB_DISK_BOOT_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CM_SERVICE_VALID_PROMOTION_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CM_SERVICE_VERIFIER_BOOT_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CM_SERVICE_VIRTUAL_DISK_BOOT_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CM_SERVICE_WINPE_BOOT_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::COMIMAGE_FLAGS_32BITPREFERRED

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COMIMAGE_FLAGS_32BITREQUIRED

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COMIMAGE_FLAGS_ILONLY

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COMIMAGE_FLAGS_IL_LIBRARY

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COMIMAGE_FLAGS_NATIVE_ENTRYPOINT

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COMIMAGE_FLAGS_STRONGNAMESIGNED

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COMIMAGE_FLAGS_TRACKDEBUGDATA

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COMPARTMENT_ID

*Type Alias*: `u32`



## winapi::um::winnt::COMPATIBILITY_CONTEXT_ELEMENT

*Struct*

**Fields:**
- `Id: shared::guiddef::GUID`
- `Type: ACTCTX_COMPATIBILITY_ELEMENT_TYPE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> COMPATIBILITY_CONTEXT_ELEMENT`



## winapi::um::winnt::COMPRESSION_ENGINE_HIBER

*Constant*: `shared::minwindef::USHORT`



## winapi::um::winnt::COMPRESSION_ENGINE_MAXIMUM

*Constant*: `shared::minwindef::USHORT`



## winapi::um::winnt::COMPRESSION_ENGINE_STANDARD

*Constant*: `shared::minwindef::USHORT`



## winapi::um::winnt::COMPRESSION_FORMAT_DEFAULT

*Constant*: `shared::minwindef::USHORT`



## winapi::um::winnt::COMPRESSION_FORMAT_LZNT1

*Constant*: `shared::minwindef::USHORT`



## winapi::um::winnt::COMPRESSION_FORMAT_NONE

*Constant*: `shared::minwindef::USHORT`



## winapi::um::winnt::COMPRESSION_FORMAT_XPRESS

*Constant*: `shared::minwindef::USHORT`



## winapi::um::winnt::COMPRESSION_FORMAT_XPRESS_HUFF

*Constant*: `shared::minwindef::USHORT`



## winapi::um::winnt::CONTAINER_INHERIT_ACE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::CONTEXT

*Struct*

**Fields:**
- `P1Home: shared::basetsd::DWORD64`
- `P2Home: shared::basetsd::DWORD64`
- `P3Home: shared::basetsd::DWORD64`
- `P4Home: shared::basetsd::DWORD64`
- `P5Home: shared::basetsd::DWORD64`
- `P6Home: shared::basetsd::DWORD64`
- `ContextFlags: shared::minwindef::DWORD`
- `MxCsr: shared::minwindef::DWORD`
- `SegCs: shared::minwindef::WORD`
- `SegDs: shared::minwindef::WORD`
- `SegEs: shared::minwindef::WORD`
- `SegFs: shared::minwindef::WORD`
- `SegGs: shared::minwindef::WORD`
- `SegSs: shared::minwindef::WORD`
- `EFlags: shared::minwindef::DWORD`
- `Dr0: shared::basetsd::DWORD64`
- `Dr1: shared::basetsd::DWORD64`
- `Dr2: shared::basetsd::DWORD64`
- `Dr3: shared::basetsd::DWORD64`
- `Dr6: shared::basetsd::DWORD64`
- `Dr7: shared::basetsd::DWORD64`
- `Rax: shared::basetsd::DWORD64`
- `Rcx: shared::basetsd::DWORD64`
- `Rdx: shared::basetsd::DWORD64`
- `Rbx: shared::basetsd::DWORD64`
- `Rsp: shared::basetsd::DWORD64`
- `Rbp: shared::basetsd::DWORD64`
- `Rsi: shared::basetsd::DWORD64`
- `Rdi: shared::basetsd::DWORD64`
- `R8: shared::basetsd::DWORD64`
- `R9: shared::basetsd::DWORD64`
- `R10: shared::basetsd::DWORD64`
- `R11: shared::basetsd::DWORD64`
- `R12: shared::basetsd::DWORD64`
- `R13: shared::basetsd::DWORD64`
- `R14: shared::basetsd::DWORD64`
- `R15: shared::basetsd::DWORD64`
- `Rip: shared::basetsd::DWORD64`
- `u: CONTEXT_u`
- `VectorRegister: [M128A; 26]`
- `VectorControl: shared::basetsd::DWORD64`
- `DebugControl: shared::basetsd::DWORD64`
- `LastBranchToRip: shared::basetsd::DWORD64`
- `LastBranchFromRip: shared::basetsd::DWORD64`
- `LastExceptionToRip: shared::basetsd::DWORD64`
- `LastExceptionFromRip: shared::basetsd::DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CONTEXT`



## winapi::um::winnt::CONTEXT_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_AMD64

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_DEBUG_REGISTERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_EXCEPTION_ACTIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_EXCEPTION_REPORTING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_EXCEPTION_REQUEST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_FLOATING_POINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_FULL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_INTEGER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_SEGMENTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_SERVICE_ACTIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_XSTATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CONTEXT_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn FltSave(self: &Self) -> &XMM_SAVE_AREA32`
- `fn FltSave_mut(self: & mut Self) -> & mut XMM_SAVE_AREA32`
- `fn s(self: &Self) -> &CONTEXT_u_s`
- `fn s_mut(self: & mut Self) -> & mut CONTEXT_u_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CONTEXT_u`



## winapi::um::winnt::CONTEXT_u_s

*Struct*

**Fields:**
- `Header: [M128A; 2]`
- `Legacy: [M128A; 8]`
- `Xmm0: M128A`
- `Xmm1: M128A`
- `Xmm2: M128A`
- `Xmm3: M128A`
- `Xmm4: M128A`
- `Xmm5: M128A`
- `Xmm6: M128A`
- `Xmm7: M128A`
- `Xmm8: M128A`
- `Xmm9: M128A`
- `Xmm10: M128A`
- `Xmm11: M128A`
- `Xmm12: M128A`
- `Xmm13: M128A`
- `Xmm14: M128A`
- `Xmm15: M128A`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CONTEXT_u_s`



## winapi::um::winnt::CORE_PARKING_POLICY_CHANGE_IDEAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CORE_PARKING_POLICY_CHANGE_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CORE_PARKING_POLICY_CHANGE_MULTISTEP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CORE_PARKING_POLICY_CHANGE_ROCKET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CORE_PARKING_POLICY_CHANGE_SINGLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::COR_DELETED_NAME_LENGTH

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_ILMETHOD_SECT_SMALL_MAX_DATASIZE

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_VERSION_MAJOR

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_VERSION_MAJOR_V2

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_VERSION_MINOR

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_VTABLEGAP_NAME_LENGTH

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_VTABLE_32BIT

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_VTABLE_64BIT

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_VTABLE_CALL_MOST_DERIVED

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_VTABLE_FROM_UNMANAGED

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::COR_VTABLE_FROM_UNMANAGED_RETAIN_APPDOMAIN

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::CPU_SET_INFORMATION_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::CREATE_BOUNDARY_DESCRIPTOR_ADD_APPCONTAINER_SID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::CTMF_INCLUDE_APPCONTAINER

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::CTMF_INCLUDE_LPAC

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::CTMF_VALID_FLAGS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::CacheData

*Constant*: `PROCESSOR_CACHE_TYPE`



## winapi::um::winnt::CacheInstruction

*Constant*: `PROCESSOR_CACHE_TYPE`



## winapi::um::winnt::CacheTrace

*Constant*: `PROCESSOR_CACHE_TYPE`



## winapi::um::winnt::CacheUnified

*Constant*: `PROCESSOR_CACHE_TYPE`



## winapi::um::winnt::CompatibilityInformationInActivationContext

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::CpuSetInformation

*Constant*: `CPU_SET_INFORMATION_TYPE`



## winapi::um::winnt::CriticalError

*Constant*: `SERVICE_ERROR_TYPE`



## winapi::um::winnt::CsDeviceNotification

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::DACL_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::DBG_COMMAND_EXCEPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_CONTINUE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_CONTROL_BREAK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_CONTROL_C

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_EXCEPTION_HANDLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_EXCEPTION_NOT_HANDLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_PRINTEXCEPTION_C

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_PRINTEXCEPTION_WIDE_C

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_REPLY_LATER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_RIPEXCEPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_TERMINATE_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DBG_TERMINATE_THREAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DECREF

*Function*

```rust
fn DECREF(x: shared::minwindef::WORD) -> shared::minwindef::WORD
```



## winapi::um::winnt::DEFAULT_COMPARTMENT_ID

*Constant*: `COMPARTMENT_ID`



## winapi::um::winnt::DEFAULT_IMPERSONATION_LEVEL

*Constant*: `SECURITY_IMPERSONATION_LEVEL`



## winapi::um::winnt::DELETE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_ALLINONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_BANKING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_BUILDING_AUTOMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_CONVERTIBLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_DESKTOP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_DETACHABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_DIGITAL_SIGNAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_GAMING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_HMD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_HOME_AUTOMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_INDUSTRIAL_AUTOMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_INDUSTRY_HANDHELD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_INDUSTRY_OTHER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_INDUSTRY_TABLET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_KEY

*Constant*: `&'static str`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_KIOSK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_LARGESCREEN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_MAKER_BOARD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_MEDICAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_NETWORKING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_NOTEBOOK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_PHONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_POINT_OF_SERVICE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_PRINTING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_PUCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_STICKPC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_TABLET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_THIN_CLIENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_TOY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_UNKNOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_VALUE

*Constant*: `&'static str`



## winapi::um::winnt::DEVICEFAMILYDEVICEFORM_VENDING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_DESKTOP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_HOLOGRAPHIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_IOT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_IOT_HEADLESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_MOBILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_SERVER_NANO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_TEAM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_UAP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_WINDOWS_8X

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_WINDOWS_PHONE_8X

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_XBOX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_XBOXERA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICEFAMILYINFOENUM_XBOXSRA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DEVICE_POWER_STATE

*Type Alias*: `u32`



## winapi::um::winnt::DIAGNOSTIC_REASON_DETAILED_STRING

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::DIAGNOSTIC_REASON_INVALID_FLAGS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::DIAGNOSTIC_REASON_NOT_SPECIFIED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::DIAGNOSTIC_REASON_SIMPLE_STRING

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::DIAGNOSTIC_REASON_VERSION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::DISABLE_MAX_PRIVILEGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DISCHARGE_POLICY_CRITICAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DISCHARGE_POLICY_LOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DISPATCHER_CONTEXT

*Struct*

**Fields:**
- `ControlPc: shared::basetsd::DWORD64`
- `ImageBase: shared::basetsd::DWORD64`
- `FunctionEntry: PRUNTIME_FUNCTION`
- `EstablisherFrame: shared::basetsd::DWORD64`
- `TargetIp: shared::basetsd::DWORD64`
- `ContextRecord: PCONTEXT`
- `LanguageHandler: PEXCEPTION_ROUTINE`
- `HandlerData: PVOID`
- `HistoryTable: PUNWIND_HISTORY_TABLE`
- `ScopeIndex: shared::minwindef::DWORD`
- `Fill0: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DISPATCHER_CONTEXT`



## winapi::um::winnt::DLL_PROCESS_ATTACH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DLL_PROCESS_DETACH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DLL_THREAD_ATTACH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DLL_THREAD_DETACH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_ACCESS_CONTROL_ASSISTANCE_OPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_ACCOUNT_OPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_AUTHORIZATIONACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_BACKUP_OPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_CACHEABLE_PRINCIPALS_GROUP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_CERTSVC_DCOM_ACCESS_GROUP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_CRYPTO_OPERATORS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_DCOM_USERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_DEFAULT_ACCOUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_EVENT_LOG_READERS_GROUP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_GUESTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_HYPER_V_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_INCOMING_FOREST_TRUST_BUILDERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_IUSERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_LOGGING_USERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_MONITORING_USERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_NETWORK_CONFIGURATION_OPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_NON_CACHEABLE_PRINCIPALS_GROUP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_POWER_USERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_PREW2KCOMPACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_PRINT_OPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_RAS_SERVERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_RDS_ENDPOINT_SERVERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_RDS_MANAGEMENT_SERVERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_RDS_REMOTE_ACCESS_SERVERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_REMOTE_DESKTOP_USERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_REMOTE_MANAGEMENT_USERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_REPLICATOR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_STORAGE_REPLICA_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_SYSTEM_OPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_TS_LICENSE_SERVERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_ALIAS_RID_USERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_AUTHORIZATION_DATA_CONTAINS_CLAIMS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_AUTHORIZATION_DATA_IS_COMPOUNDED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_CDC_RESERVED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_CERT_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_CLONEABLE_CONTROLLERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_COMPUTERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_CONTROLLERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_ENTERPRISE_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_ENTERPRISE_KEY_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_ENTERPRISE_READONLY_DOMAIN_CONTROLLERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_GUESTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_KEY_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_POLICY_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_PROTECTED_USERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_READONLY_CONTROLLERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_SCHEMA_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_GROUP_RID_USERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_USER_RID_ADMIN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_USER_RID_DEFAULT_ACCOUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_USER_RID_GUEST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_USER_RID_KRBTGT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DOMAIN_USER_RID_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DUPLICATE_CLOSE_SOURCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DUPLICATE_SAME_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::DWORDLONG

*Type Alias*: `ULONGLONG`



## winapi::um::winnt::DemandLoad

*Constant*: `SERVICE_LOAD_TYPE`



## winapi::um::winnt::DisableLoad

*Constant*: `SERVICE_LOAD_TYPE`



## winapi::um::winnt::DisplayBurst

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::DriverType

*Constant*: `SERVICE_NODE_TYPE`



## winapi::um::winnt::ENCLAVE_CREATE_INFO_SGX

*Struct*

**Fields:**
- `Secs: [shared::minwindef::BYTE; 4096]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ENCLAVE_CREATE_INFO_SGX`



## winapi::um::winnt::ENCLAVE_INIT_INFO_SGX

*Struct*

**Fields:**
- `SigStruct: [shared::minwindef::BYTE; 1808]`
- `Reserved1: [shared::minwindef::BYTE; 240]`
- `EInitToken: [shared::minwindef::BYTE; 304]`
- `Reserved2: [shared::minwindef::BYTE; 1744]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ENCLAVE_INIT_INFO_SGX`



## winapi::um::winnt::ENCLAVE_TYPE_SGX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENCLAVE_TYPE_SGX2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENLISTMENT_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENLISTMENT_BASIC_INFORMATION

*Struct*

**Fields:**
- `EnlistmentId: shared::guiddef::GUID`
- `TransactionId: shared::guiddef::GUID`
- `ResourceManagerId: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ENLISTMENT_BASIC_INFORMATION`



## winapi::um::winnt::ENLISTMENT_CRM_INFORMATION

*Struct*

**Fields:**
- `CrmTransactionManagerId: shared::guiddef::GUID`
- `CrmResourceManagerId: shared::guiddef::GUID`
- `CrmEnlistmentId: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ENLISTMENT_CRM_INFORMATION`



## winapi::um::winnt::ENLISTMENT_GENERIC_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENLISTMENT_GENERIC_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENLISTMENT_GENERIC_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENLISTMENT_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::winnt::ENLISTMENT_QUERY_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENLISTMENT_RECOVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENLISTMENT_SET_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENLISTMENT_SUBORDINATE_RIGHTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ENLISTMENT_SUPERIOR_RIGHTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ERROR_SEVERITY_ERROR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ERROR_SEVERITY_INFORMATIONAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ERROR_SEVERITY_SUCCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ERROR_SEVERITY_WARNING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ES_AWAYMODE_REQUIRED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ES_CONTINUOUS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ES_DISPLAY_REQUIRED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ES_SYSTEM_REQUIRED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ES_USER_PRESENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EVENTLOGRECORD

*Struct*

**Fields:**
- `Length: shared::minwindef::DWORD`
- `Reserved: shared::minwindef::DWORD`
- `RecordNumber: shared::minwindef::DWORD`
- `TimeGenerated: shared::minwindef::DWORD`
- `TimeWritten: shared::minwindef::DWORD`
- `EventID: shared::minwindef::DWORD`
- `EventType: shared::minwindef::WORD`
- `NumStrings: shared::minwindef::WORD`
- `EventCategory: shared::minwindef::WORD`
- `ReservedFlags: shared::minwindef::WORD`
- `ClosingRecordNumber: shared::minwindef::DWORD`
- `StringOffset: shared::minwindef::DWORD`
- `UserSidLength: shared::minwindef::DWORD`
- `UserSidOffset: shared::minwindef::DWORD`
- `DataLength: shared::minwindef::DWORD`
- `DataOffset: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENTLOGRECORD`



## winapi::um::winnt::EVENTLOG_AUDIT_FAILURE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_AUDIT_SUCCESS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_BACKWARDS_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EVENTLOG_END_ALL_PAIRED_EVENTS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_END_PAIRED_EVENT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_ERROR_TYPE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_FORWARDS_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EVENTLOG_INFORMATION_TYPE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_PAIRED_EVENT_ACTIVE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_PAIRED_EVENT_INACTIVE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_SEEK_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EVENTLOG_SEQUENTIAL_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EVENTLOG_START_PAIRED_EVENT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_SUCCESS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTLOG_WARNING_TYPE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::EVENTSFORLOGFILE

*Struct*

**Fields:**
- `ulSize: shared::minwindef::DWORD`
- `szLogicalLogFile: [WCHAR; 256]`
- `ulNumRecords: shared::minwindef::DWORD`
- `pEventLogRecords: [EVENTLOGRECORD; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENTSFORLOGFILE`



## winapi::um::winnt::EVENT_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EVENT_MODIFY_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_COLLIDED_UNWIND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_EXECUTE_FAULT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_EXIT_UNWIND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_MAXIMUM_PARAMETERS

*Constant*: `usize`



## winapi::um::winnt::EXCEPTION_NESTED_CALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_NONCONTINUABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_POINTERS

*Struct*

**Fields:**
- `ExceptionRecord: PEXCEPTION_RECORD`
- `ContextRecord: PCONTEXT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EXCEPTION_POINTERS`



## winapi::um::winnt::EXCEPTION_READ_FAULT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_RECORD

*Struct*

**Fields:**
- `ExceptionCode: shared::minwindef::DWORD`
- `ExceptionFlags: shared::minwindef::DWORD`
- `ExceptionRecord: *mut EXCEPTION_RECORD`
- `ExceptionAddress: PVOID`
- `NumberParameters: shared::minwindef::DWORD`
- `ExceptionInformation: [shared::basetsd::ULONG_PTR; 15]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EXCEPTION_RECORD`



## winapi::um::winnt::EXCEPTION_RECORD32

*Struct*

**Fields:**
- `ExceptionCode: shared::minwindef::DWORD`
- `ExceptionFlags: shared::minwindef::DWORD`
- `ExceptionRecord: shared::minwindef::DWORD`
- `ExceptionAddress: shared::minwindef::DWORD`
- `NumberParameters: shared::minwindef::DWORD`
- `ExceptionInformation: [shared::minwindef::DWORD; 15]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EXCEPTION_RECORD32`



## winapi::um::winnt::EXCEPTION_RECORD64

*Struct*

**Fields:**
- `ExceptionCode: shared::minwindef::DWORD`
- `ExceptionFlags: shared::minwindef::DWORD`
- `ExceptionRecord: shared::basetsd::DWORD64`
- `ExceptionAddress: shared::basetsd::DWORD64`
- `NumberParameters: shared::minwindef::DWORD`
- `__unusedAlignment: shared::minwindef::DWORD`
- `ExceptionInformation: [shared::basetsd::DWORD64; 15]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EXCEPTION_RECORD64`



## winapi::um::winnt::EXCEPTION_REGISTRATION_RECORD

*Struct*

**Fields:**
- `Next: *mut EXCEPTION_REGISTRATION_RECORD`
- `Handler: PEXCEPTION_ROUTINE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EXCEPTION_REGISTRATION_RECORD`



## winapi::um::winnt::EXCEPTION_STACK_INVALID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_TARGET_UNWIND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_UNWIND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_UNWINDING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXCEPTION_WRITE_FAULT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::EXECUTION_STATE

*Type Alias*: `shared::minwindef::DWORD`



## winapi::um::winnt::EnergyTrackerCreate

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::EnergyTrackerQuery

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::EnlistmentBasicInformation

*Constant*: `ENLISTMENT_INFORMATION_CLASS`



## winapi::um::winnt::EnlistmentCrmInformation

*Constant*: `ENLISTMENT_INFORMATION_CLASS`



## winapi::um::winnt::EnlistmentRecoveryInformation

*Constant*: `ENLISTMENT_INFORMATION_CLASS`



## winapi::um::winnt::ExitLatencySamplingPercentage

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::FAILED_ACCESS_ACE_FLAG

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::FAST_FAIL_APCS_DISABLED

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_CERTIFICATION_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_CORRUPT_LIST_ENTRY

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_CRYPTO_LIBRARY

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_DEPRECATED_SERVICE_INVOKED

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_DLOAD_PROTECTION_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_FATAL_APP_EXIT

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_GS_COOKIE_INIT

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_GUARD_EXPORT_SUPPRESSION_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_GUARD_ICALL_CHECK_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_GUARD_ICALL_CHECK_SUPPRESSED

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_GUARD_JUMPTABLE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_GUARD_SS_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_GUARD_WRITE_CHECK_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INCORRECT_STACK

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_ARG

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_BALANCED_TREE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_BUFFER_ACCESS

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_CALL_IN_DLL_CALLOUT

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_CONTROL_STACK

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_DISPATCH_CONTEXT

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_EXCEPTION_CHAIN

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_FAST_FAIL_CODE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_FIBER_SWITCH

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_FILE_OPERATION

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_IDLE_STATE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_IMAGE_BASE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_JUMP_BUFFER

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_LOCK_STATE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_LONGJUMP_TARGET

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_NEXT_THREAD

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_REFERENCE_COUNT

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_SET_OF_CONTEXT

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_SYSCALL_NUMBER

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_INVALID_THREAD

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_LEGACY_GS_VIOLATION

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_LOADER_CONTINUITY_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_LPAC_ACCESS_DENIED

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_MRDATA_MODIFIED

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_MRDATA_PROTECTION_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_RANGE_CHECK_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_SET_CONTEXT_DENIED

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_STACK_COOKIE_CHECK_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_UNEXPECTED_HEAP_EXCEPTION

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_UNSAFE_EXTENSION_CALL

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_UNSAFE_REGISTRY_ACCESS

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FAST_FAIL_VTGUARD_CHECK_FAILURE

*Constant*: `ctypes::c_uint`



## winapi::um::winnt::FCHAR

*Type Alias*: `shared::minwindef::BYTE`



## winapi::um::winnt::FILE_ACTION_ADDED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ACTION_MODIFIED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ACTION_REMOVED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ACTION_RENAMED_NEW_NAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ACTION_RENAMED_OLD_NAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ADD_FILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ADD_SUBDIRECTORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_APPEND_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_ARCHIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_COMPRESSED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_DEVICE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_DIRECTORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_EA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_ENCRYPTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_HIDDEN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_INTEGRITY_STREAM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_NORMAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_NOT_CONTENT_INDEXED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_NO_SCRUB_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_OFFLINE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_PINNED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_READONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_RECALL_ON_OPEN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_REPARSE_POINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_SPARSE_FILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_SYSTEM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_TEMPORARY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_UNPINNED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ATTRIBUTE_VIRTUAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_CASE_PRESERVED_NAMES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_CASE_SENSITIVE_SEARCH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_CREATE_PIPE_INSTANCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_DAX_VOLUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_DELETE_CHILD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_FILE_COMPRESSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_GENERIC_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_GENERIC_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_GENERIC_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_ID_128

*Struct*

**Fields:**
- `Identifier: [shared::minwindef::BYTE; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ID_128`



## winapi::um::winnt::FILE_INVALID_FILE_ID

*Constant*: `LONGLONG`



## winapi::um::winnt::FILE_LIST_DIRECTORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NAMED_STREAMS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NOTIFY_CHANGE_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NOTIFY_CHANGE_CREATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NOTIFY_CHANGE_DIR_NAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NOTIFY_CHANGE_FILE_NAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NOTIFY_CHANGE_LAST_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NOTIFY_CHANGE_LAST_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NOTIFY_CHANGE_SECURITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NOTIFY_CHANGE_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_NOTIFY_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: shared::minwindef::DWORD`
- `Action: shared::minwindef::DWORD`
- `FileNameLength: shared::minwindef::DWORD`
- `FileName: [WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_NOTIFY_INFORMATION`



## winapi::um::winnt::FILE_PERSISTENT_ACLS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_READ_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_READ_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_READ_EA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_READ_ONLY_VOLUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_RETURNS_CLEANUP_RESULT_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SEGMENT_ELEMENT

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Buffer(self: &Self) -> &PVOID64`
- `fn Buffer_mut(self: & mut Self) -> & mut PVOID64`
- `fn Alignment(self: &Self) -> &ULONGLONG`
- `fn Alignment_mut(self: & mut Self) -> & mut ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_SEGMENT_ELEMENT`



## winapi::um::winnt::FILE_SEQUENTIAL_WRITE_ONCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SHARE_DELETE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SHARE_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SHARE_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_BLOCK_REFCOUNTING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_ENCRYPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_EXTENDED_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_GHOSTING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_HARD_LINKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_INTEGRITY_STREAMS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_OBJECT_IDS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_OPEN_BY_FILE_ID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_REMOTE_STORAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_REPARSE_POINTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_SPARSE_FILES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_SPARSE_VDL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_TRANSACTIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_SUPPORTS_USN_JOURNAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_TRAVERSE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_UNICODE_ON_DISK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_VOLUME_IS_COMPRESSED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_VOLUME_QUOTAS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_WRITE_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_WRITE_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FILE_WRITE_EA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FIRMWARE_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::FLOAT128

*Struct*

**Fields:**
- `LowPart: ctypes::__int64`
- `HighPart: ctypes::__int64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FLOAT128`



## winapi::um::winnt::FLONG

*Type Alias*: `shared::minwindef::DWORD`



## winapi::um::winnt::FLS_MAXIMUM_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FLUSH_FLAGS_FILE_DATA_ONLY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::FLUSH_FLAGS_FILE_DATA_SYNC_ONLY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::FLUSH_FLAGS_NO_SYNC

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::FLUSH_NV_MEMORY_DEFAULT_TOKEN

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::FLUSH_NV_MEMORY_IN_FLAG_NO_DRAIN

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::FOREST_USER_RID_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::FPO_DATA

*Struct*

**Fields:**
- `ulOffStart: shared::minwindef::DWORD`
- `cbProcSize: shared::minwindef::DWORD`
- `cdwLocals: shared::minwindef::DWORD`
- `cdwParams: shared::minwindef::WORD`
- `BitFields: shared::minwindef::WORD`

**Methods:**

- `fn cbProlog(self: &Self) -> WORD`
- `fn set_cbProlog(self: & mut Self, val: WORD)`
- `fn cbRegs(self: &Self) -> WORD`
- `fn set_cbRegs(self: & mut Self, val: WORD)`
- `fn fHasSEH(self: &Self) -> WORD`
- `fn set_fHasSEH(self: & mut Self, val: WORD)`
- `fn fUseBP(self: &Self) -> WORD`
- `fn set_fUseBP(self: & mut Self, val: WORD)`
- `fn reserved(self: &Self) -> WORD`
- `fn set_reserved(self: & mut Self, val: WORD)`
- `fn cbFrame(self: &Self) -> WORD`
- `fn set_cbFrame(self: & mut Self, val: WORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FPO_DATA`



## winapi::um::winnt::FRAME_FPO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::FRAME_NONFPO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::FRAME_TRAP

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::FRAME_TSS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::FSHORT

*Type Alias*: `shared::minwindef::WORD`



## winapi::um::winnt::FileInformationInAssemblyOfAssemblyInActivationContext

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::FileInformationInAssemblyOfAssemblyInActivationContxt

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::FileSystemType

*Constant*: `SERVICE_NODE_TYPE`



## winapi::um::winnt::FirmwareTableInformationRegistered

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::FirmwareTypeBios

*Constant*: `FIRMWARE_TYPE`



## winapi::um::winnt::FirmwareTypeMax

*Constant*: `FIRMWARE_TYPE`



## winapi::um::winnt::FirmwareTypeUefi

*Constant*: `FIRMWARE_TYPE`



## winapi::um::winnt::FirmwareTypeUnknown

*Constant*: `FIRMWARE_TYPE`



## winapi::um::winnt::GENERIC_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::GENERIC_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::GENERIC_MAPPING

*Struct*

**Fields:**
- `GenericRead: ACCESS_MASK`
- `GenericWrite: ACCESS_MASK`
- `GenericExecute: ACCESS_MASK`
- `GenericAll: ACCESS_MASK`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GENERIC_MAPPING`



## winapi::um::winnt::GENERIC_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::GENERIC_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::GROUP_AFFINITY

*Struct*

**Fields:**
- `Mask: shared::basetsd::KAFFINITY`
- `Group: shared::minwindef::WORD`
- `Reserved: [shared::minwindef::WORD; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GROUP_AFFINITY`



## winapi::um::winnt::GROUP_RELATIONSHIP

*Struct*

**Fields:**
- `MaximumGroupCount: shared::minwindef::WORD`
- `ActiveGroupCount: shared::minwindef::WORD`
- `Reserved: [shared::minwindef::BYTE; 20]`
- `GroupInfo: [PROCESSOR_GROUP_INFO; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GROUP_RELATIONSHIP`



## winapi::um::winnt::GROUP_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::GUID_ACDC_POWER_SOURCE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ACTIVE_POWERSCHEME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ADAPTIVE_INPUT_CONTROLLER_STATE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ADAPTIVE_POWER_BEHAVIOR_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ALLOW_AWAYMODE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ALLOW_DISPLAY_REQUIRED

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ALLOW_RTC_WAKE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ALLOW_STANDBY_STATES

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ALLOW_SYSTEM_REQUIRED

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_APPLAUNCH_BUTTON

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BACKGROUND_TASK_NOTIFICATION

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_COUNT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_ACTION_0

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_ACTION_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_ACTION_2

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_ACTION_3

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_FLAGS_0

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_FLAGS_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_FLAGS_2

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_FLAGS_3

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_LEVEL_0

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_LEVEL_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_LEVEL_2

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_DISCHARGE_LEVEL_3

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_PERCENTAGE_REMAINING

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_BATTERY_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_CONNECTIVITY_IN_STANDBY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_CONSOLE_DISPLAY_STATE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_CRITICAL_POWER_TRANSITION

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DEEP_SLEEP_ENABLED

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DEEP_SLEEP_PLATFORM_STATE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DEVICE_IDLE_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DEVICE_POWER_POLICY_VIDEO_BRIGHTNESS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DEVICE_POWER_POLICY_VIDEO_DIM_BRIGHTNESS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DISCONNECTED_STANDBY_MODE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DISK_ADAPTIVE_POWERDOWN

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DISK_BURST_IGNORE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DISK_COALESCING_POWERDOWN_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DISK_IDLE_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DISK_MAX_POWER

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DISK_POWERDOWN_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_DISK_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ENABLE_SWITCH_FORCED_SHUTDOWN

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ENERGY_SAVER_BATTERY_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ENERGY_SAVER_BRIGHTNESS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ENERGY_SAVER_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_ENERGY_SAVER_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_EXECUTION_REQUIRED_REQUEST_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_GLOBAL_USER_PRESENCE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_HIBERNATE_FASTS4_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_HIBERNATE_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_IDLE_BACKGROUND_TASK

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_IDLE_RESILIENCY_PERIOD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_IDLE_RESILIENCY_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_INTSTEER_LOAD_PER_PROC_TRIGGER

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_INTSTEER_MODE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_INTSTEER_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_INTSTEER_TIME_UNPARK_TRIGGER

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_LIDCLOSE_ACTION

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_LIDOPEN_POWERSTATE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_LIDSWITCH_STATE_CHANGE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_LOCK_CONSOLE_ON_WAKE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_MAX_POWER_SAVINGS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_MIN_POWER_SAVINGS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_MONITOR_POWER_ON

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_NON_ADAPTIVE_INPUT_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PCIEXPRESS_ASPM_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PCIEXPRESS_SETTINGS_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_POWERBUTTON_ACTION

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_POWERSCHEME_PERSONALITY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_POWER_SAVING_STATUS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_ALLOW_THROTTLING

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CLASS0_FLOOR_PERF

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CLASS1_INITIAL_PERF

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_AFFINITY_HISTORY_DECREASE_FACTOR

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_AFFINITY_HISTORY_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_AFFINITY_WEIGHTING

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_DECREASE_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_DECREASE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_DECREASE_TIME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_INCREASE_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_INCREASE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_INCREASE_TIME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_MAX_CORES

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_MAX_CORES_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_MIN_CORES

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_MIN_CORES_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_OVER_UTILIZATION_HISTORY_DECREASE_FACTOR

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_OVER_UTILIZATION_HISTORY_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_OVER_UTILIZATION_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_CORE_PARKING_OVER_UTILIZATION_WEIGHTING

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_DISTRIBUTE_UTILITY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_DUTY_CYCLING

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_FREQUENCY_LIMIT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_FREQUENCY_LIMIT_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_HETEROGENEOUS_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_HETERO_DECREASE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_HETERO_DECREASE_TIME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_HETERO_INCREASE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_HETERO_INCREASE_TIME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_IDLESTATE_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_IDLE_ALLOW_SCALING

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_IDLE_DEMOTE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_IDLE_DISABLE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_IDLE_PROMOTE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_IDLE_STATE_MAXIMUM

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_IDLE_TIME_CHECK

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_LATENCY_HINT_MIN_UNPARK

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_LATENCY_HINT_MIN_UNPARK_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PARKING_CONCURRENCY_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PARKING_CORE_OVERRIDE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PARKING_DISTRIBUTION_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PARKING_HEADROOM_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PARKING_PERF_STATE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PARKING_PERF_STATE_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERFSTATE_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_AUTONOMOUS_ACTIVITY_WINDOW

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_AUTONOMOUS_MODE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_BOOST_MODE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_BOOST_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_CORE_PARKING_HISTORY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_DECREASE_HISTORY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_DECREASE_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_DECREASE_POLICY_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_DECREASE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_DECREASE_THRESHOLD_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_DECREASE_TIME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_DECREASE_TIME_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_ENERGY_PERFORMANCE_PREFERENCE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_HISTORY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_HISTORY_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_INCREASE_HISTORY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_INCREASE_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_INCREASE_POLICY_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_INCREASE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_INCREASE_THRESHOLD_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_INCREASE_TIME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_INCREASE_TIME_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_LATENCY_HINT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_LATENCY_HINT_PERF

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_LATENCY_HINT_PERF_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_PERF_TIME_CHECK

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_SETTINGS_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_THROTTLE_MAXIMUM

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_THROTTLE_MAXIMUM_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_THROTTLE_MINIMUM

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_THROTTLE_MINIMUM_1

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_PROCESSOR_THROTTLE_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_SESSION_DISPLAY_STATUS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_SESSION_USER_PRESENCE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_SLEEPBUTTON_ACTION

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_SLEEP_IDLE_THRESHOLD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_SLEEP_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_STANDBY_BUDGET_GRACE_PERIOD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_STANDBY_BUDGET_PERCENT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_STANDBY_RESERVE_GRACE_PERIOD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_STANDBY_RESERVE_TIME

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_STANDBY_RESET_PERCENT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_STANDBY_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_SYSTEM_AWAYMODE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_SYSTEM_BUTTON_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_SYSTEM_COOLING_POLICY

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_TYPICAL_POWER_SAVINGS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_UNATTEND_SLEEP_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_USERINTERFACEBUTTON_ACTION

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_USER_PRESENCE_PREDICTION

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_VIDEO_ADAPTIVE_DISPLAY_BRIGHTNESS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_VIDEO_ADAPTIVE_PERCENT_INCREASE

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_VIDEO_ADAPTIVE_POWERDOWN

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_VIDEO_ANNOYANCE_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_VIDEO_CONSOLE_LOCK_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_VIDEO_CURRENT_MONITOR_BRIGHTNESS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_VIDEO_DIM_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_VIDEO_POWERDOWN_TIMEOUT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GUID_VIDEO_SUBGROUP

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::GetPowerRequestList

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::GetPowerSettingValue

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::GroupPark

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::HANDLE

*Type Alias*: `*mut ctypes::c_void`



## winapi::um::winnt::HARDWARE_COUNTER_DATA

*Struct*

**Fields:**
- `Type: HARDWARE_COUNTER_TYPE`
- `Reserved: shared::minwindef::DWORD`
- `Value: shared::basetsd::DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> HARDWARE_COUNTER_DATA`



## winapi::um::winnt::HARDWARE_COUNTER_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::HEAP_CREATE_ALIGN_16

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_CREATE_ENABLE_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_CREATE_ENABLE_TRACING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_CREATE_HARDENED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_CREATE_SEGMENT_HEAP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_DISABLE_COALESCE_ON_FREE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_FREE_CHECKING_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_GENERATE_EXCEPTIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_GROWABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::winnt::HEAP_MAKE_TAG_FLAGS

*Function*

```rust
fn HEAP_MAKE_TAG_FLAGS(TagBase: shared::minwindef::DWORD, Tag: shared::minwindef::DWORD) -> shared::minwindef::DWORD
```



## winapi::um::winnt::HEAP_MAXIMUM_TAG

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_NO_SERIALIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_OPTIMIZE_RESOURCES_INFORMATION

*Struct*

**Fields:**
- `Version: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> HEAP_OPTIMIZE_RESOURCES_INFORMATION`



## winapi::um::winnt::HEAP_PSEUDO_TAG_FLAG

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_REALLOC_IN_PLACE_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_TAG_SHIFT

*Constant*: `usize`



## winapi::um::winnt::HEAP_TAIL_CHECKING_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HEAP_ZERO_MEMORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::HIBERFILE_BUCKET

*Struct*

**Fields:**
- `MaxPhysicalMemory: shared::basetsd::DWORD64`
- `PhysicalMemoryPercent: [shared::minwindef::DWORD; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> HIBERFILE_BUCKET`



## winapi::um::winnt::HIBERFILE_BUCKET_SIZE

*Type Alias*: `u32`



## winapi::um::winnt::HIBERFILE_TYPE_FULL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::HIBERFILE_TYPE_MAX

*Constant*: `usize`



## winapi::um::winnt::HIBERFILE_TYPE_NONE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::HIBERFILE_TYPE_REDUCED

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::HRESULT

*Type Alias*: `ctypes::c_long`



## winapi::um::winnt::HeapCompatibilityInformation

*Constant*: `HEAP_INFORMATION_CLASS`



## winapi::um::winnt::HeapEnableTerminationOnCorruption

*Constant*: `HEAP_INFORMATION_CLASS`



## winapi::um::winnt::HeapOptimizeResources

*Constant*: `HEAP_INFORMATION_CLASS`



## winapi::um::winnt::HiberFileBucket16GB

*Constant*: `HIBERFILE_BUCKET_SIZE`



## winapi::um::winnt::HiberFileBucket1GB

*Constant*: `HIBERFILE_BUCKET_SIZE`



## winapi::um::winnt::HiberFileBucket2GB

*Constant*: `HIBERFILE_BUCKET_SIZE`



## winapi::um::winnt::HiberFileBucket32GB

*Constant*: `HIBERFILE_BUCKET_SIZE`



## winapi::um::winnt::HiberFileBucket4GB

*Constant*: `HIBERFILE_BUCKET_SIZE`



## winapi::um::winnt::HiberFileBucket8GB

*Constant*: `HIBERFILE_BUCKET_SIZE`



## winapi::um::winnt::HiberFileBucketMax

*Constant*: `HIBERFILE_BUCKET_SIZE`



## winapi::um::winnt::HiberFileBucketUnlimited

*Constant*: `HIBERFILE_BUCKET_SIZE`



## winapi::um::winnt::IMAGE_ALPHA64_RUNTIME_FUNCTION_ENTRY

*Struct*

**Fields:**
- `BeginAddress: ULONGLONG`
- `EndAddress: ULONGLONG`
- `ExceptionHandler: ULONGLONG`
- `HandlerData: ULONGLONG`
- `PrologEndAddress: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_ALPHA64_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::IMAGE_ALPHA_RUNTIME_FUNCTION_ENTRY

*Struct*

**Fields:**
- `BeginAddress: shared::minwindef::DWORD`
- `EndAddress: shared::minwindef::DWORD`
- `ExceptionHandler: shared::minwindef::DWORD`
- `HandlerData: shared::minwindef::DWORD`
- `PrologEndAddress: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_ALPHA_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::IMAGE_ARCHITECTURE_ENTRY

*Struct*

**Fields:**
- `FixupInstRVA: shared::minwindef::DWORD`
- `NewInst: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_ARCHITECTURE_ENTRY`



## winapi::um::winnt::IMAGE_ARCHITECTURE_HEADER

*Struct*

**Fields:**
- `BitFields: ctypes::c_uint`
- `FirstEntryRVA: shared::minwindef::DWORD`

**Methods:**

- `fn AmaskValue(self: &Self) -> c_uint`
- `fn set_AmaskValue(self: & mut Self, val: c_uint)`
- `fn unused1(self: &Self) -> c_uint`
- `fn set_unused1(self: & mut Self, val: c_uint)`
- `fn AmaskShift(self: &Self) -> c_uint`
- `fn set_AmaskShift(self: & mut Self, val: c_uint)`
- `fn unused2(self: &Self) -> c_uint`
- `fn set_unused2(self: & mut Self, val: c_uint)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_ARCHITECTURE_HEADER`



## winapi::um::winnt::IMAGE_ARCHIVE_END

*Constant*: `&'static str`



## winapi::um::winnt::IMAGE_ARCHIVE_HYBRIDMAP_MEMBER

*Constant*: `&'static str`



## winapi::um::winnt::IMAGE_ARCHIVE_LINKER_MEMBER

*Constant*: `&'static str`



## winapi::um::winnt::IMAGE_ARCHIVE_LONGNAMES_MEMBER

*Constant*: `&'static str`



## winapi::um::winnt::IMAGE_ARCHIVE_MEMBER_HEADER

*Struct*

**Fields:**
- `Name: [shared::minwindef::BYTE; 16]`
- `Date: [shared::minwindef::BYTE; 12]`
- `UserID: [shared::minwindef::BYTE; 6]`
- `GroupID: [shared::minwindef::BYTE; 6]`
- `Mode: [shared::minwindef::BYTE; 8]`
- `Size: [shared::minwindef::BYTE; 10]`
- `EndHeader: [shared::minwindef::BYTE; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_ARCHIVE_MEMBER_HEADER`



## winapi::um::winnt::IMAGE_ARCHIVE_PAD

*Constant*: `&'static str`



## winapi::um::winnt::IMAGE_ARCHIVE_START

*Constant*: `&'static str`



## winapi::um::winnt::IMAGE_ARCHIVE_START_SIZE

*Constant*: `usize`



## winapi::um::winnt::IMAGE_ARM64_RUNTIME_FUNCTION_ENTRY

*Struct*

**Fields:**
- `BeginAddress: shared::minwindef::DWORD`
- `UnwindData: shared::minwindef::DWORD`

**Methods:**

- `fn Flag(self: &Self) -> DWORD`
- `fn set_Flag(self: & mut Self, val: DWORD)`
- `fn FunctionLength(self: &Self) -> DWORD`
- `fn set_FunctionLength(self: & mut Self, val: DWORD)`
- `fn RegF(self: &Self) -> DWORD`
- `fn set_RegF(self: & mut Self, val: DWORD)`
- `fn RegI(self: &Self) -> DWORD`
- `fn set_RegI(self: & mut Self, val: DWORD)`
- `fn H(self: &Self) -> DWORD`
- `fn set_H(self: & mut Self, val: DWORD)`
- `fn CR(self: &Self) -> DWORD`
- `fn set_cR(self: & mut Self, val: DWORD)`
- `fn FrameSize(self: &Self) -> DWORD`
- `fn set_FrameSize(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_ARM64_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::IMAGE_ARM_RUNTIME_FUNCTION_ENTRY

*Struct*

**Fields:**
- `BeginAddress: shared::minwindef::DWORD`
- `UnwindData: shared::minwindef::DWORD`

**Methods:**

- `fn Flag(self: &Self) -> DWORD`
- `fn set_Flag(self: & mut Self, val: DWORD)`
- `fn FunctionLength(self: &Self) -> DWORD`
- `fn set_FunctionLength(self: & mut Self, val: DWORD)`
- `fn Ret(self: &Self) -> DWORD`
- `fn set_Ret(self: & mut Self, val: DWORD)`
- `fn H(self: &Self) -> DWORD`
- `fn set_H(self: & mut Self, val: DWORD)`
- `fn Reg(self: &Self) -> DWORD`
- `fn set_Reg(self: & mut Self, val: DWORD)`
- `fn R(self: &Self) -> DWORD`
- `fn set_R(self: & mut Self, val: DWORD)`
- `fn L(self: &Self) -> DWORD`
- `fn set_L(self: & mut Self, val: DWORD)`
- `fn C(self: &Self) -> DWORD`
- `fn set_c(self: & mut Self, val: DWORD)`
- `fn StackAdjust(self: &Self) -> DWORD`
- `fn set_StackAdjust(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_ARM_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::IMAGE_AUX_SYMBOL

*Struct*

**Fields:**
- `Sym: IMAGE_AUX_SYMBOL_Sym`
- `File: IMAGE_AUX_SYMBOL_File`
- `Section: IMAGE_AUX_SYMBOL_Section`
- `TokenDef: IMAGE_AUX_SYMBOL_TOKEN_DEF`
- `CRC: IMAGE_AUX_SYMBOL_CRC`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_CRC

*Struct*

**Fields:**
- `crc: shared::minwindef::DWORD`
- `rgbReserved: [shared::minwindef::BYTE; 14]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_CRC`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_EX

*Struct*

**Fields:**
- `Sym: IMAGE_AUX_SYMBOL_EX_Sym`
- `File: IMAGE_AUX_SYMBOL_EX_File`
- `Section: IMAGE_AUX_SYMBOL_EX_Section`
- `s: IMAGE_AUX_SYMBOL_EX_s`
- `CRC: IMAGE_AUX_SYMBOL_EX_CRC`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_EX`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_EX_CRC

*Struct*

**Fields:**
- `crc: shared::minwindef::DWORD`
- `rgbReserved: [shared::minwindef::BYTE; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_EX_CRC`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_EX_File

*Struct*

**Fields:**
- `Name: [shared::minwindef::BYTE; 20]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_EX_File`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_EX_Section

*Struct*

**Fields:**
- `Length: shared::minwindef::DWORD`
- `NumberOfRelocations: shared::minwindef::WORD`
- `NumberOfLinenumbers: shared::minwindef::WORD`
- `CheckSum: shared::minwindef::DWORD`
- `Number: SHORT`
- `Selection: shared::minwindef::BYTE`
- `bReserved: shared::minwindef::BYTE`
- `HighNumber: SHORT`
- `rgbReserved: [shared::minwindef::BYTE; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_EX_Section`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_EX_Sym

*Struct*

**Fields:**
- `WeakDefaultSymIndex: shared::minwindef::DWORD`
- `WeakSearchType: shared::minwindef::DWORD`
- `rgbReserved: [shared::minwindef::BYTE; 12]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_EX_Sym`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_EX_s

*Struct*

**Fields:**
- `TokenDef: IMAGE_AUX_SYMBOL_TOKEN_DEF`
- `rgbReserved: [shared::minwindef::BYTE; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_EX_s`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_File

*Struct*

**Fields:**
- `Name: [shared::minwindef::BYTE; 18]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_File`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_Section

*Struct*

**Fields:**
- `Length: shared::minwindef::DWORD`
- `NumberOfRelocations: shared::minwindef::WORD`
- `NumberOfLinenumbers: shared::minwindef::WORD`
- `CheckSum: shared::minwindef::DWORD`
- `Number: SHORT`
- `Selection: shared::minwindef::BYTE`
- `bReserved: shared::minwindef::BYTE`
- `HighNumber: SHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_Section`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_Sym

*Struct*

**Fields:**
- `TagIndex: shared::minwindef::DWORD`
- `Misc: IMAGE_AUX_SYMBOL_Sym_Misc`
- `FcnAry: IMAGE_AUX_SYMBOL_Sym_FcnAry`
- `TvIndex: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_Sym`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_Sym_FcnAry

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Function(self: &Self) -> &IMAGE_AUX_SYMBOL_Sym_FcnAry_Function`
- `fn Function_mut(self: & mut Self) -> & mut IMAGE_AUX_SYMBOL_Sym_FcnAry_Function`
- `fn Array(self: &Self) -> &IMAGE_AUX_SYMBOL_Sym_FcnAry_Array`
- `fn Array_mut(self: & mut Self) -> & mut IMAGE_AUX_SYMBOL_Sym_FcnAry_Array`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_Sym_FcnAry`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_Sym_FcnAry_Array

*Struct*

**Fields:**
- `Dimension: [shared::minwindef::WORD; 4]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_Sym_FcnAry_Array`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_Sym_FcnAry_Function

*Struct*

**Fields:**
- `PointerToLinenumber: shared::minwindef::DWORD`
- `PointerToNextFunction: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_Sym_FcnAry_Function`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_Sym_Misc

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn LnSz(self: &Self) -> &IMAGE_AUX_SYMBOL_Sym_Misc_LnSz`
- `fn LnSz_mut(self: & mut Self) -> & mut IMAGE_AUX_SYMBOL_Sym_Misc_LnSz`
- `fn TotalSize(self: &Self) -> &DWORD`
- `fn TotalSize_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_Sym_Misc`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_Sym_Misc_LnSz

*Struct*

**Fields:**
- `Linenumber: shared::minwindef::WORD`
- `Size: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_Sym_Misc_LnSz`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_TOKEN_DEF

*Struct*

**Fields:**
- `bAuxType: shared::minwindef::BYTE`
- `bReserved: shared::minwindef::BYTE`
- `SymbolTableIndex: shared::minwindef::DWORD`
- `rgbReserved: [shared::minwindef::BYTE; 12]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_AUX_SYMBOL_TOKEN_DEF`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::IMAGE_AUX_SYMBOL_TYPE_TOKEN_DEF

*Constant*: `IMAGE_AUX_SYMBOL_TYPE`



## winapi::um::winnt::IMAGE_BASE_RELOCATION

*Struct*

**Fields:**
- `VirtualAddress: shared::minwindef::DWORD`
- `SizeOfBlock: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_BASE_RELOCATION`



## winapi::um::winnt::IMAGE_BOUND_FORWARDER_REF

*Struct*

**Fields:**
- `TimeDateStamp: shared::minwindef::DWORD`
- `OffsetModuleName: shared::minwindef::WORD`
- `Reserved: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_BOUND_FORWARDER_REF`



## winapi::um::winnt::IMAGE_BOUND_IMPORT_DESCRIPTOR

*Struct*

**Fields:**
- `TimeDateStamp: shared::minwindef::DWORD`
- `OffsetModuleName: shared::minwindef::WORD`
- `NumberOfModuleForwarderRefs: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_BOUND_IMPORT_DESCRIPTOR`



## winapi::um::winnt::IMAGE_CE_RUNTIME_FUNCTION_ENTRY

*Struct*

**Fields:**
- `FuncStart: shared::minwindef::DWORD`
- `BitFields: shared::minwindef::DWORD`

**Methods:**

- `fn PrologLen(self: &Self) -> DWORD`
- `fn set_PrologLen(self: & mut Self, val: DWORD)`
- `fn FuncLen(self: &Self) -> DWORD`
- `fn set_FuncLen(self: & mut Self, val: DWORD)`
- `fn ThirtyTwoBit(self: &Self) -> DWORD`
- `fn set_ThirtyTwoBit(self: & mut Self, val: DWORD)`
- `fn ExceptionFlag(self: &Self) -> DWORD`
- `fn set_ExceptionFlag(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_CE_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::IMAGE_COFF_SYMBOLS_HEADER

*Struct*

**Fields:**
- `NumberOfSymbols: shared::minwindef::DWORD`
- `LvaToFirstSymbol: shared::minwindef::DWORD`
- `NumberOfLinenumbers: shared::minwindef::DWORD`
- `LvaToFirstLinenumber: shared::minwindef::DWORD`
- `RvaToFirstByteOfCode: shared::minwindef::DWORD`
- `RvaToLastByteOfCode: shared::minwindef::DWORD`
- `RvaToFirstByteOfData: shared::minwindef::DWORD`
- `RvaToLastByteOfData: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_COFF_SYMBOLS_HEADER`



## winapi::um::winnt::IMAGE_COMDAT_SELECT_ANY

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_COMDAT_SELECT_ASSOCIATIVE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_COMDAT_SELECT_EXACT_MATCH

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_COMDAT_SELECT_LARGEST

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_COMDAT_SELECT_NEWEST

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_COMDAT_SELECT_NODUPLICATES

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_COMDAT_SELECT_SAME_SIZE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_COR20_HEADER

*Struct*

**Fields:**
- `cb: shared::minwindef::DWORD`
- `MajorRuntimeVersion: shared::minwindef::WORD`
- `MinorRuntimeVersion: shared::minwindef::WORD`
- `MetaData: IMAGE_DATA_DIRECTORY`
- `Flags: shared::minwindef::DWORD`
- `u: IMAGE_COR20_HEADER_u`
- `Resources: IMAGE_DATA_DIRECTORY`
- `StrongNameSignature: IMAGE_DATA_DIRECTORY`
- `CodeManagerTable: IMAGE_DATA_DIRECTORY`
- `VTableFixups: IMAGE_DATA_DIRECTORY`
- `ExportAddressTableJumps: IMAGE_DATA_DIRECTORY`
- `ManagedNativeHeader: IMAGE_DATA_DIRECTORY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_COR20_HEADER`



## winapi::um::winnt::IMAGE_COR20_HEADER_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn EntryPointToken(self: &Self) -> &DWORD`
- `fn EntryPointToken_mut(self: & mut Self) -> & mut DWORD`
- `fn EntryPointRVA(self: &Self) -> &DWORD`
- `fn EntryPointRVA_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_COR20_HEADER_u`



## winapi::um::winnt::IMAGE_COR_EATJ_THUNK_SIZE

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::IMAGE_COR_MIH_BASICBLOCK

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::IMAGE_COR_MIH_EHRVA

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::IMAGE_COR_MIH_METHODRVA

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::IMAGE_DATA_DIRECTORY

*Struct*

**Fields:**
- `VirtualAddress: shared::minwindef::DWORD`
- `Size: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DATA_DIRECTORY`



## winapi::um::winnt::IMAGE_DEBUG_DIRECTORY

*Struct*

**Fields:**
- `Characteristics: shared::minwindef::DWORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `MajorVersion: shared::minwindef::WORD`
- `MinorVersion: shared::minwindef::WORD`
- `Type: shared::minwindef::DWORD`
- `SizeOfData: shared::minwindef::DWORD`
- `AddressOfRawData: shared::minwindef::DWORD`
- `PointerToRawData: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DEBUG_DIRECTORY`



## winapi::um::winnt::IMAGE_DEBUG_MISC

*Struct*

**Fields:**
- `DataType: shared::minwindef::DWORD`
- `Length: shared::minwindef::DWORD`
- `Unicode: BOOLEAN`
- `Reserved: [shared::minwindef::BYTE; 3]`
- `Data: [shared::minwindef::BYTE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DEBUG_MISC`



## winapi::um::winnt::IMAGE_DEBUG_MISC_EXENAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_BORLAND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_CLSID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_CODEVIEW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_COFF

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_EXCEPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_FIXUP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_FPO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_ILTCG

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_MISC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_MPX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_OMAP_FROM_SRC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_OMAP_TO_SRC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_POGO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_REPRO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_RESERVED10

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_UNKNOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DEBUG_TYPE_VC_FEATURE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DELAYLOAD_DESCRIPTOR

*Struct*

**Fields:**
- `Attributes: IMAGE_DELAYLOAD_DESCRIPTOR_Attributes`
- `DllNameRVA: shared::minwindef::DWORD`
- `ModuleHandleRVA: shared::minwindef::DWORD`
- `ImportAddressTableRVA: shared::minwindef::DWORD`
- `ImportNameTableRVA: shared::minwindef::DWORD`
- `BoundImportAddressTableRVA: shared::minwindef::DWORD`
- `UnloadInformationTableRVA: shared::minwindef::DWORD`
- `TimeDateStamp: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DELAYLOAD_DESCRIPTOR`



## winapi::um::winnt::IMAGE_DELAYLOAD_DESCRIPTOR_Attributes

*Struct*

**Fields:**
- `AllAttributes: shared::minwindef::DWORD`

**Methods:**

- `fn RvaBased(self: &Self) -> DWORD`
- `fn set_RvaBased(self: & mut Self, val: DWORD)`
- `fn ReservedAttributes(self: &Self) -> DWORD`
- `fn set_ReservedAttributes(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DELAYLOAD_DESCRIPTOR_Attributes`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_ARCHITECTURE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_BASERELOC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_BOUND_IMPORT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_DEBUG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_EXCEPTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_EXPORT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_GLOBALPTR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_IAT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_IMPORT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_LOAD_CONFIG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_RESOURCE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_SECURITY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DIRECTORY_ENTRY_TLS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_APPCONTAINER

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_DYNAMIC_BASE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_FORCE_INTEGRITY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_GUARD_CF

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_HIGH_ENTROPY_VA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_NO_BIND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_NO_ISOLATION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_NO_SEH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_NX_COMPAT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_TERMINAL_SERVER_AWARE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DLLCHARACTERISTICS_WDM_DRIVER

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DOS_HEADER

*Struct*

**Fields:**
- `e_magic: shared::minwindef::WORD`
- `e_cblp: shared::minwindef::WORD`
- `e_cp: shared::minwindef::WORD`
- `e_crlc: shared::minwindef::WORD`
- `e_cparhdr: shared::minwindef::WORD`
- `e_minalloc: shared::minwindef::WORD`
- `e_maxalloc: shared::minwindef::WORD`
- `e_ss: shared::minwindef::WORD`
- `e_sp: shared::minwindef::WORD`
- `e_csum: shared::minwindef::WORD`
- `e_ip: shared::minwindef::WORD`
- `e_cs: shared::minwindef::WORD`
- `e_lfarlc: shared::minwindef::WORD`
- `e_ovno: shared::minwindef::WORD`
- `e_res: [shared::minwindef::WORD; 4]`
- `e_oemid: shared::minwindef::WORD`
- `e_oeminfo: shared::minwindef::WORD`
- `e_res2: [shared::minwindef::WORD; 10]`
- `e_lfanew: LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DOS_HEADER`



## winapi::um::winnt::IMAGE_DOS_SIGNATURE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_DYNAMIC_RELOCATION

*Type Alias*: `IMAGE_DYNAMIC_RELOCATION64`



## winapi::um::winnt::IMAGE_DYNAMIC_RELOCATION32

*Struct*

**Fields:**
- `Symbol: shared::minwindef::DWORD`
- `BaseRelocSize: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DYNAMIC_RELOCATION32`



## winapi::um::winnt::IMAGE_DYNAMIC_RELOCATION32_V2

*Struct*

**Fields:**
- `HeaderSize: shared::minwindef::DWORD`
- `FixupInfoSize: shared::minwindef::DWORD`
- `Symbol: shared::minwindef::DWORD`
- `SymbolGroup: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DYNAMIC_RELOCATION32_V2`



## winapi::um::winnt::IMAGE_DYNAMIC_RELOCATION64

*Struct*

**Fields:**
- `Symbol: ULONGLONG`
- `BaseRelocSize: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DYNAMIC_RELOCATION64`



## winapi::um::winnt::IMAGE_DYNAMIC_RELOCATION64_V2

*Struct*

**Fields:**
- `HeaderSize: shared::minwindef::DWORD`
- `FixupInfoSize: shared::minwindef::DWORD`
- `Symbol: ULONGLONG`
- `SymbolGroup: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DYNAMIC_RELOCATION64_V2`



## winapi::um::winnt::IMAGE_DYNAMIC_RELOCATION_GUARD_RF_EPILOGUE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DYNAMIC_RELOCATION_GUARD_RF_PROLOGUE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_DYNAMIC_RELOCATION_TABLE

*Struct*

**Fields:**
- `Version: shared::minwindef::DWORD`
- `Size: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_DYNAMIC_RELOCATION_TABLE`



## winapi::um::winnt::IMAGE_DYNAMIC_RELOCATION_V2

*Type Alias*: `IMAGE_DYNAMIC_RELOCATION64_V2`



## winapi::um::winnt::IMAGE_EPILOGUE_DYNAMIC_RELOCATION_HEADER

*Struct*

**Fields:**
- `EpilogueCount: shared::minwindef::DWORD`
- `EpilogueByteCount: shared::minwindef::BYTE`
- `BranchDescriptorElementSize: shared::minwindef::BYTE`
- `BranchDescriptorCount: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_EPILOGUE_DYNAMIC_RELOCATION_HEADER`



## winapi::um::winnt::IMAGE_EXPORT_DIRECTORY

*Struct*

**Fields:**
- `Characteristics: shared::minwindef::DWORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `MajorVersion: shared::minwindef::WORD`
- `MinorVersion: shared::minwindef::WORD`
- `Name: shared::minwindef::DWORD`
- `Base: shared::minwindef::DWORD`
- `NumberOfFunctions: shared::minwindef::DWORD`
- `NumberOfNames: shared::minwindef::DWORD`
- `AddressOfFunctions: shared::minwindef::DWORD`
- `AddressOfNames: shared::minwindef::DWORD`
- `AddressOfNameOrdinals: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_EXPORT_DIRECTORY`



## winapi::um::winnt::IMAGE_FILE_32BIT_MACHINE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_AGGRESIVE_WS_TRIM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_BYTES_REVERSED_HI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_BYTES_REVERSED_LO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_DEBUG_STRIPPED

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_DLL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_EXECUTABLE_IMAGE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_HEADER

*Struct*

**Fields:**
- `Machine: shared::minwindef::WORD`
- `NumberOfSections: shared::minwindef::WORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `PointerToSymbolTable: shared::minwindef::DWORD`
- `NumberOfSymbols: shared::minwindef::DWORD`
- `SizeOfOptionalHeader: shared::minwindef::WORD`
- `Characteristics: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_FILE_HEADER`



## winapi::um::winnt::IMAGE_FILE_LARGE_ADDRESS_AWARE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_LINE_NUMS_STRIPPED

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_LOCAL_SYMS_STRIPPED

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_ALPHA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_ALPHA64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_AM33

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_AMD64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_ARM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_ARM64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_ARMNT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_AXP64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_CEE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_CEF

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_EBC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_I386

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_IA64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_M32R

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_MIPS16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_MIPSFPU

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_MIPSFPU16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_POWERPC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_POWERPCFP

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_R10000

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_R3000

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_R4000

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_SH3

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_SH3DSP

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_SH3E

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_SH4

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_SH5

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_TARGET_HOST

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_THUMB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_TRICORE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_UNKNOWN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_MACHINE_WCEMIPSV2

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_NET_RUN_FROM_SWAP

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_RELOCS_STRIPPED

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_REMOVABLE_RUN_FROM_SWAP

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_SYSTEM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FILE_UP_SYSTEM_ONLY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_FUNCTION_ENTRY

*Struct*

**Fields:**
- `StartingAddress: shared::minwindef::DWORD`
- `EndingAddress: shared::minwindef::DWORD`
- `EndOfPrologue: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_FUNCTION_ENTRY`



## winapi::um::winnt::IMAGE_FUNCTION_ENTRY64

*Struct*

**Fields:**
- `StartingAddress: ULONGLONG`
- `EndingAddress: ULONGLONG`
- `u: IMAGE_FUNCTION_ENTRY64_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_FUNCTION_ENTRY64`



## winapi::um::winnt::IMAGE_FUNCTION_ENTRY64_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn EndOfPrologue(self: &Self) -> &ULONGLONG`
- `fn EndOfPrologue_mut(self: & mut Self) -> & mut ULONGLONG`
- `fn UnwindInfoAddress(self: &Self) -> &ULONGLONG`
- `fn UnwindInfoAddress_mut(self: & mut Self) -> & mut ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_FUNCTION_ENTRY64_u`



## winapi::um::winnt::IMAGE_GUARD_CFW_INSTRUMENTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_CF_ENABLE_EXPORT_SUPPRESSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_CF_EXPORT_SUPPRESSION_INFO_PRESENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_CF_FUNCTION_TABLE_PRESENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_CF_FUNCTION_TABLE_SIZE_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_CF_FUNCTION_TABLE_SIZE_SHIFT

*Constant*: `usize`



## winapi::um::winnt::IMAGE_GUARD_CF_INSTRUMENTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_CF_LONGJUMP_TABLE_PRESENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_DELAYLOAD_IAT_IN_ITS_OWN_SECTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_FLAG_EXPORT_SUPPRESSED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_FLAG_FID_SUPPRESSED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_PROTECT_DELAYLOAD_IAT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_RF_ENABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_RF_INSTRUMENTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_RF_STRICT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_GUARD_SECURITY_COOKIE_UNUSED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_ABSOLUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_BASE

*Struct*

**Fields:**
- `SequenceNumber: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`
- `OriginalTimeDateStamp: shared::minwindef::DWORD`
- `OriginalCheckSum: shared::minwindef::DWORD`
- `CodeIntegrityInfo: shared::minwindef::DWORD`
- `CodeIntegritySize: shared::minwindef::DWORD`
- `PatchTable: shared::minwindef::DWORD`
- `BufferOffset: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_HOT_PATCH_BASE`



## winapi::um::winnt::IMAGE_HOT_PATCH_BASE_OBLIGATORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_CALL_TARGET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_CHUNK_INVERSE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_CHUNK_OBLIGATORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_CHUNK_RESERVED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_CHUNK_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_CHUNK_SOURCE_RVA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_CHUNK_TARGET_RVA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_CHUNK_TYPE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_DYNAMIC_VALUE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_FUNCTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_HASHES

*Struct*

**Fields:**
- `SHA256: [shared::minwindef::BYTE; 32]`
- `SHA1: [shared::minwindef::BYTE; 20]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_HOT_PATCH_HASHES`



## winapi::um::winnt::IMAGE_HOT_PATCH_INDIRECT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_INFO

*Struct*

**Fields:**
- `Version: shared::minwindef::DWORD`
- `Size: shared::minwindef::DWORD`
- `SequenceNumber: shared::minwindef::DWORD`
- `BaseImageList: shared::minwindef::DWORD`
- `BaseImageCount: shared::minwindef::DWORD`
- `BufferOffset: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_HOT_PATCH_INFO`



## winapi::um::winnt::IMAGE_HOT_PATCH_NONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_NO_CALL_TARGET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_HOT_PATCH_REL32

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_IA64_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `_IMAGE_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::IMAGE_IMPORT_BY_NAME

*Struct*

**Fields:**
- `Hint: shared::minwindef::WORD`
- `Name: [CHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_IMPORT_BY_NAME`



## winapi::um::winnt::IMAGE_IMPORT_DESCRIPTOR

*Struct*

**Fields:**
- `u: IMAGE_IMPORT_DESCRIPTOR_u`
- `TimeDateStamp: shared::minwindef::DWORD`
- `ForwarderChain: shared::minwindef::DWORD`
- `Name: shared::minwindef::DWORD`
- `FirstThunk: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_IMPORT_DESCRIPTOR`



## winapi::um::winnt::IMAGE_IMPORT_DESCRIPTOR_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Characteristics(self: &Self) -> &DWORD`
- `fn Characteristics_mut(self: & mut Self) -> & mut DWORD`
- `fn OriginalFirstThunk(self: &Self) -> &DWORD`
- `fn OriginalFirstThunk_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_IMPORT_DESCRIPTOR_u`



## winapi::um::winnt::IMAGE_LINENUMBER

*Struct*

**Fields:**
- `Type: IMAGE_LINENUMBER_Type`
- `Linenumber: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_LINENUMBER`



## winapi::um::winnt::IMAGE_LINENUMBER_Type

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn SymbolTableIndex(self: &Self) -> &DWORD`
- `fn SymbolTableIndex_mut(self: & mut Self) -> & mut DWORD`
- `fn VirtualAddress(self: &Self) -> &DWORD`
- `fn VirtualAddress_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_LINENUMBER_Type`



## winapi::um::winnt::IMAGE_LOAD_CONFIG_CODE_INTEGRITY

*Struct*

**Fields:**
- `Flags: shared::minwindef::WORD`
- `Catalog: shared::minwindef::WORD`
- `CatalogOffset: shared::minwindef::DWORD`
- `Reserved: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_LOAD_CONFIG_CODE_INTEGRITY`



## winapi::um::winnt::IMAGE_LOAD_CONFIG_DIRECTORY

*Type Alias*: `IMAGE_LOAD_CONFIG_DIRECTORY64`



## winapi::um::winnt::IMAGE_LOAD_CONFIG_DIRECTORY32

*Struct*

**Fields:**
- `Size: shared::minwindef::DWORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `MajorVersion: shared::minwindef::WORD`
- `MinorVersion: shared::minwindef::WORD`
- `GlobalFlagsClear: shared::minwindef::DWORD`
- `GlobalFlagsSet: shared::minwindef::DWORD`
- `CriticalSectionDefaultTimeout: shared::minwindef::DWORD`
- `DeCommitFreeBlockThreshold: shared::minwindef::DWORD`
- `DeCommitTotalFreeThreshold: shared::minwindef::DWORD`
- `LockPrefixTable: shared::minwindef::DWORD`
- `MaximumAllocationSize: shared::minwindef::DWORD`
- `VirtualMemoryThreshold: shared::minwindef::DWORD`
- `ProcessHeapFlags: shared::minwindef::DWORD`
- `ProcessAffinityMask: shared::minwindef::DWORD`
- `CSDVersion: shared::minwindef::WORD`
- `DependentLoadFlags: shared::minwindef::WORD`
- `EditList: shared::minwindef::DWORD`
- `SecurityCookie: shared::minwindef::DWORD`
- `SEHandlerTable: shared::minwindef::DWORD`
- `SEHandlerCount: shared::minwindef::DWORD`
- `GuardCFCheckFunctionPointer: shared::minwindef::DWORD`
- `GuardCFDispatchFunctionPointer: shared::minwindef::DWORD`
- `GuardCFFunctionTable: shared::minwindef::DWORD`
- `GuardCFFunctionCount: shared::minwindef::DWORD`
- `GuardFlags: shared::minwindef::DWORD`
- `CodeIntegrity: IMAGE_LOAD_CONFIG_CODE_INTEGRITY`
- `GuardAddressTakenIatEntryTable: shared::minwindef::DWORD`
- `GuardAddressTakenIatEntryCount: shared::minwindef::DWORD`
- `GuardLongJumpTargetTable: shared::minwindef::DWORD`
- `GuardLongJumpTargetCount: shared::minwindef::DWORD`
- `DynamicValueRelocTable: shared::minwindef::DWORD`
- `CHPEMetadataPointer: shared::minwindef::DWORD`
- `GuardRFFailureRoutine: shared::minwindef::DWORD`
- `GuardRFFailureRoutineFunctionPointer: shared::minwindef::DWORD`
- `DynamicValueRelocTableOffset: shared::minwindef::DWORD`
- `DynamicValueRelocTableSection: shared::minwindef::WORD`
- `Reserved2: shared::minwindef::WORD`
- `GuardRFVerifyStackPointerFunctionPointer: shared::minwindef::DWORD`
- `HotPatchTableOffset: shared::minwindef::DWORD`
- `Reserved3: shared::minwindef::DWORD`
- `EnclaveConfigurationPointer: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_LOAD_CONFIG_DIRECTORY32`



## winapi::um::winnt::IMAGE_LOAD_CONFIG_DIRECTORY64

*Struct*

**Fields:**
- `Size: shared::minwindef::DWORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `MajorVersion: shared::minwindef::WORD`
- `MinorVersion: shared::minwindef::WORD`
- `GlobalFlagsClear: shared::minwindef::DWORD`
- `GlobalFlagsSet: shared::minwindef::DWORD`
- `CriticalSectionDefaultTimeout: shared::minwindef::DWORD`
- `DeCommitFreeBlockThreshold: ULONGLONG`
- `DeCommitTotalFreeThreshold: ULONGLONG`
- `LockPrefixTable: ULONGLONG`
- `MaximumAllocationSize: ULONGLONG`
- `VirtualMemoryThreshold: ULONGLONG`
- `ProcessAffinityMask: ULONGLONG`
- `ProcessHeapFlags: shared::minwindef::DWORD`
- `CSDVersion: shared::minwindef::WORD`
- `DependentLoadFlags: shared::minwindef::WORD`
- `EditList: ULONGLONG`
- `SecurityCookie: ULONGLONG`
- `SEHandlerTable: ULONGLONG`
- `SEHandlerCount: ULONGLONG`
- `GuardCFCheckFunctionPointer: ULONGLONG`
- `GuardCFDispatchFunctionPointer: ULONGLONG`
- `GuardCFFunctionTable: ULONGLONG`
- `GuardCFFunctionCount: ULONGLONG`
- `GuardFlags: shared::minwindef::DWORD`
- `CodeIntegrity: IMAGE_LOAD_CONFIG_CODE_INTEGRITY`
- `GuardAddressTakenIatEntryTable: ULONGLONG`
- `GuardAddressTakenIatEntryCount: ULONGLONG`
- `GuardLongJumpTargetTable: ULONGLONG`
- `GuardLongJumpTargetCount: ULONGLONG`
- `DynamicValueRelocTable: ULONGLONG`
- `CHPEMetadataPointer: ULONGLONG`
- `GuardRFFailureRoutine: ULONGLONG`
- `GuardRFFailureRoutineFunctionPointer: ULONGLONG`
- `DynamicValueRelocTableOffset: shared::minwindef::DWORD`
- `DynamicValueRelocTableSection: shared::minwindef::WORD`
- `Reserved2: shared::minwindef::WORD`
- `GuardRFVerifyStackPointerFunctionPointer: ULONGLONG`
- `HotPatchTableOffset: shared::minwindef::DWORD`
- `Reserved3: shared::minwindef::DWORD`
- `EnclaveConfigurationPointer: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_LOAD_CONFIG_DIRECTORY64`



## winapi::um::winnt::IMAGE_NT_HEADERS

*Type Alias*: `IMAGE_NT_HEADERS64`



## winapi::um::winnt::IMAGE_NT_HEADERS32

*Struct*

**Fields:**
- `Signature: shared::minwindef::DWORD`
- `FileHeader: IMAGE_FILE_HEADER`
- `OptionalHeader: IMAGE_OPTIONAL_HEADER32`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_NT_HEADERS32`



## winapi::um::winnt::IMAGE_NT_HEADERS64

*Struct*

**Fields:**
- `Signature: shared::minwindef::DWORD`
- `FileHeader: IMAGE_FILE_HEADER`
- `OptionalHeader: IMAGE_OPTIONAL_HEADER64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_NT_HEADERS64`



## winapi::um::winnt::IMAGE_NT_OPTIONAL_HDR32_MAGIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_NT_OPTIONAL_HDR64_MAGIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_NT_OPTIONAL_HDR_MAGIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_NT_SIGNATURE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_NUMBEROF_DIRECTORY_ENTRIES

*Constant*: `usize`



## winapi::um::winnt::IMAGE_OPTIONAL_HEADER

*Type Alias*: `IMAGE_OPTIONAL_HEADER64`



## winapi::um::winnt::IMAGE_OPTIONAL_HEADER32

*Struct*

**Fields:**
- `Magic: shared::minwindef::WORD`
- `MajorLinkerVersion: shared::minwindef::BYTE`
- `MinorLinkerVersion: shared::minwindef::BYTE`
- `SizeOfCode: shared::minwindef::DWORD`
- `SizeOfInitializedData: shared::minwindef::DWORD`
- `SizeOfUninitializedData: shared::minwindef::DWORD`
- `AddressOfEntryPoint: shared::minwindef::DWORD`
- `BaseOfCode: shared::minwindef::DWORD`
- `BaseOfData: shared::minwindef::DWORD`
- `ImageBase: shared::minwindef::DWORD`
- `SectionAlignment: shared::minwindef::DWORD`
- `FileAlignment: shared::minwindef::DWORD`
- `MajorOperatingSystemVersion: shared::minwindef::WORD`
- `MinorOperatingSystemVersion: shared::minwindef::WORD`
- `MajorImageVersion: shared::minwindef::WORD`
- `MinorImageVersion: shared::minwindef::WORD`
- `MajorSubsystemVersion: shared::minwindef::WORD`
- `MinorSubsystemVersion: shared::minwindef::WORD`
- `Win32VersionValue: shared::minwindef::DWORD`
- `SizeOfImage: shared::minwindef::DWORD`
- `SizeOfHeaders: shared::minwindef::DWORD`
- `CheckSum: shared::minwindef::DWORD`
- `Subsystem: shared::minwindef::WORD`
- `DllCharacteristics: shared::minwindef::WORD`
- `SizeOfStackReserve: shared::minwindef::DWORD`
- `SizeOfStackCommit: shared::minwindef::DWORD`
- `SizeOfHeapReserve: shared::minwindef::DWORD`
- `SizeOfHeapCommit: shared::minwindef::DWORD`
- `LoaderFlags: shared::minwindef::DWORD`
- `NumberOfRvaAndSizes: shared::minwindef::DWORD`
- `DataDirectory: [IMAGE_DATA_DIRECTORY; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_OPTIONAL_HEADER32`



## winapi::um::winnt::IMAGE_OPTIONAL_HEADER64

*Struct*

**Fields:**
- `Magic: shared::minwindef::WORD`
- `MajorLinkerVersion: shared::minwindef::BYTE`
- `MinorLinkerVersion: shared::minwindef::BYTE`
- `SizeOfCode: shared::minwindef::DWORD`
- `SizeOfInitializedData: shared::minwindef::DWORD`
- `SizeOfUninitializedData: shared::minwindef::DWORD`
- `AddressOfEntryPoint: shared::minwindef::DWORD`
- `BaseOfCode: shared::minwindef::DWORD`
- `ImageBase: ULONGLONG`
- `SectionAlignment: shared::minwindef::DWORD`
- `FileAlignment: shared::minwindef::DWORD`
- `MajorOperatingSystemVersion: shared::minwindef::WORD`
- `MinorOperatingSystemVersion: shared::minwindef::WORD`
- `MajorImageVersion: shared::minwindef::WORD`
- `MinorImageVersion: shared::minwindef::WORD`
- `MajorSubsystemVersion: shared::minwindef::WORD`
- `MinorSubsystemVersion: shared::minwindef::WORD`
- `Win32VersionValue: shared::minwindef::DWORD`
- `SizeOfImage: shared::minwindef::DWORD`
- `SizeOfHeaders: shared::minwindef::DWORD`
- `CheckSum: shared::minwindef::DWORD`
- `Subsystem: shared::minwindef::WORD`
- `DllCharacteristics: shared::minwindef::WORD`
- `SizeOfStackReserve: ULONGLONG`
- `SizeOfStackCommit: ULONGLONG`
- `SizeOfHeapReserve: ULONGLONG`
- `SizeOfHeapCommit: ULONGLONG`
- `LoaderFlags: shared::minwindef::DWORD`
- `NumberOfRvaAndSizes: shared::minwindef::DWORD`
- `DataDirectory: [IMAGE_DATA_DIRECTORY; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_OPTIONAL_HEADER64`



## winapi::um::winnt::IMAGE_ORDINAL

*Function*

```rust
fn IMAGE_ORDINAL(Ordinal: ULONGLONG) -> ULONGLONG
```



## winapi::um::winnt::IMAGE_ORDINAL32

*Function*

```rust
fn IMAGE_ORDINAL32(Ordinal: shared::minwindef::DWORD) -> shared::minwindef::DWORD
```



## winapi::um::winnt::IMAGE_ORDINAL64

*Function*

```rust
fn IMAGE_ORDINAL64(Ordinal: ULONGLONG) -> ULONGLONG
```



## winapi::um::winnt::IMAGE_ORDINAL_FLAG

*Constant*: `ULONGLONG`



## winapi::um::winnt::IMAGE_ORDINAL_FLAG32

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_ORDINAL_FLAG64

*Constant*: `ULONGLONG`



## winapi::um::winnt::IMAGE_OS2_HEADER

*Struct*

**Fields:**
- `ne_magic: shared::minwindef::WORD`
- `ne_ver: CHAR`
- `ne_rev: CHAR`
- `ne_enttab: shared::minwindef::WORD`
- `ne_cbenttab: shared::minwindef::WORD`
- `ne_crc: LONG`
- `ne_flags: shared::minwindef::WORD`
- `ne_autodata: shared::minwindef::WORD`
- `ne_heap: shared::minwindef::WORD`
- `ne_stack: shared::minwindef::WORD`
- `ne_csip: LONG`
- `ne_sssp: LONG`
- `ne_cseg: shared::minwindef::WORD`
- `ne_cmod: shared::minwindef::WORD`
- `ne_cbnrestab: shared::minwindef::WORD`
- `ne_segtab: shared::minwindef::WORD`
- `ne_rsrctab: shared::minwindef::WORD`
- `ne_restab: shared::minwindef::WORD`
- `ne_modtab: shared::minwindef::WORD`
- `ne_imptab: shared::minwindef::WORD`
- `ne_nrestab: LONG`
- `ne_cmovent: shared::minwindef::WORD`
- `ne_align: shared::minwindef::WORD`
- `ne_cres: shared::minwindef::WORD`
- `ne_exetyp: shared::minwindef::BYTE`
- `ne_flagsothers: shared::minwindef::BYTE`
- `ne_pretthunks: shared::minwindef::WORD`
- `ne_psegrefbytes: shared::minwindef::WORD`
- `ne_swaparea: shared::minwindef::WORD`
- `ne_expver: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_OS2_HEADER`



## winapi::um::winnt::IMAGE_OS2_SIGNATURE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_OS2_SIGNATURE_LE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_PROLOGUE_DYNAMIC_RELOCATION_HEADER

*Struct*

**Fields:**
- `PrologueByteCount: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_PROLOGUE_DYNAMIC_RELOCATION_HEADER`



## winapi::um::winnt::IMAGE_RELOCATION

*Struct*

**Fields:**
- `u: IMAGE_RELOCATION_u`
- `SymbolTableIndex: shared::minwindef::DWORD`
- `Type: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RELOCATION`



## winapi::um::winnt::IMAGE_RELOCATION_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn VirtualAddress(self: &Self) -> &DWORD`
- `fn VirtualAddress_mut(self: & mut Self) -> & mut DWORD`
- `fn RelocCount(self: &Self) -> &DWORD`
- `fn RelocCount_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RELOCATION_u`



## winapi::um::winnt::IMAGE_REL_ALPHA_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_BRADDR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_GPDISP

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_GPREL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_GPRELHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_GPRELLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_HINT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_INLINE_REFLONG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_LITERAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_LITUSE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_MATCH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_PAIR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_REFHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_REFLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_REFLONG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_REFLONGNB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_REFQ1

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_REFQ2

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_REFQ3

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_REFQUAD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_SECRELHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_SECRELLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ALPHA_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_ADDR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_ADDR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_ADDR64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_PAIR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_REL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_REL32_1

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_REL32_2

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_REL32_3

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_REL32_4

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_REL32_5

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_SECREL7

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_SREL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_SSPAN32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AMD64_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_ADDR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_ADDR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_CALL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_FUNCINFO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_REL32_1

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_REL32_2

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_AM_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_ADDR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_ADDR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_ADDR64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_BRANCH19

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_BRANCH26

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_PAGEBASE_REL21

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_PAGEOFFSET_12A

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_PAGEOFFSET_12L

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_REL21

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_SECREL_HIGH12A

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_SECREL_LOW12A

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_SECREL_LOW12L

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM64_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_ADDR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_ADDR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_BLX11

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_BLX23T

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_BLX24

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_BRANCH11

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_BRANCH20T

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_BRANCH24

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_BRANCH24T

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_GPREL12

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_GPREL7

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_MOV32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_MOV32A

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_MOV32T

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_ARM_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_ARM_MOV32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_DIR64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_HIGH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_HIGHADJ

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_HIGHLOW

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_IA64_IMM64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_LOW

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_MACHINE_SPECIFIC_5

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_MACHINE_SPECIFIC_7

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_MACHINE_SPECIFIC_8

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_MACHINE_SPECIFIC_9

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_MIPS_JMPADDR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_MIPS_JMPADDR16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_RESERVED

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_BASED_THUMB_MOV32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEE_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEE_ADDR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEE_ADDR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEE_ADDR64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEE_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEE_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEE_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEF_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEF_ADDR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEF_ADDR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEF_ADDR64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEF_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEF_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_CEF_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_EBC_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_EBC_ADDR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_EBC_REL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_EBC_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_EBC_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_DIR16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_DIR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_DIR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_REL16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_REL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_SECREL7

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_SEG12

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_I386_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_ADDEND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_DIR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_DIR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_DIR64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_GPREL22

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_GPREL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_IMM14

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_IMM22

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_IMM64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_IMMGPREL64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_LTOFF22

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_PCREL21B

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_PCREL21F

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_PCREL21M

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_PCREL60B

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_PCREL60F

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_PCREL60I

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_PCREL60M

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_PCREL60X

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_SECREL22

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_SECREL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_SECREL64I

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_SREL14

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_SREL22

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_SREL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_IA64_UREL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_ADDR24

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_ADDR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_ADDR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_GPREL16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_PAIR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_PCREL16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_PCREL24

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_PCREL8

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_REFHALF

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_REFHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_REFLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_SECREL32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_M32R_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_GPREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_JMPADDR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_JMPADDR16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_LITERAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_PAIR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_REFHALF

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_REFHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_REFLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_REFWORD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_REFWORDNB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_SECRELHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_SECRELLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_MIPS_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_ADDR14

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_ADDR16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_ADDR24

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_ADDR32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_ADDR32NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_ADDR64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_BRNTAKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_BRTAKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_GPREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_IFGLUE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_IMGLUE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_NEG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_PAIR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_REFHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_REFLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_REL14

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_REL24

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_SECREL16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_SECRELHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_SECRELLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_TOCDEFN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_TOCREL14

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_TOCREL16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_PPC_TYPEMASK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_ABSOLUTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_DIRECT16

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_DIRECT32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_DIRECT32_NB

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_DIRECT4

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_DIRECT4_LONG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_DIRECT4_WORD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_DIRECT8

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_DIRECT8_LONG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_DIRECT8_WORD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_GPREL4_LONG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_PCREL12_WORD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_PCREL8_LONG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_PCREL8_WORD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_SECREL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_SIZEOF_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_STARTOF_SECTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH3_TOKEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SHM_PAIR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SHM_PCRELPT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SHM_REFHALF

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SHM_REFLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SHM_RELHALF

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SHM_RELLO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_SH_NOMODE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_THUMB_BLX23

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_THUMB_BRANCH20

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_THUMB_BRANCH24

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_REL_THUMB_MOV32

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_RESOURCE_DATA_ENTRY

*Struct*

**Fields:**
- `OffsetToData: shared::minwindef::DWORD`
- `Size: shared::minwindef::DWORD`
- `CodePage: shared::minwindef::DWORD`
- `Reserved: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RESOURCE_DATA_ENTRY`



## winapi::um::winnt::IMAGE_RESOURCE_DATA_IS_DIRECTORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_RESOURCE_DIRECTORY

*Struct*

**Fields:**
- `Characteristics: shared::minwindef::DWORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `MajorVersion: shared::minwindef::WORD`
- `MinorVersion: shared::minwindef::WORD`
- `NumberOfNamedEntries: shared::minwindef::WORD`
- `NumberOfIdEntries: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RESOURCE_DIRECTORY`



## winapi::um::winnt::IMAGE_RESOURCE_DIRECTORY_ENTRY

*Struct*

**Fields:**
- `u: IMAGE_RESOURCE_DIRECTORY_ENTRY_u`
- `OffsetToData: shared::minwindef::DWORD`

**Methods:**

- `fn OffsetToDirectory(self: &Self) -> DWORD`
- `fn set_OffsetToDirectory(self: & mut Self, val: DWORD)`
- `fn DataIsDirectory(self: &Self) -> DWORD`
- `fn set_DataIsDirectory(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RESOURCE_DIRECTORY_ENTRY`



## winapi::um::winnt::IMAGE_RESOURCE_DIRECTORY_ENTRY_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s(self: &Self) -> &IMAGE_RESOURCE_DIRECTORY_ENTRY_u_s`
- `fn s_mut(self: & mut Self) -> & mut IMAGE_RESOURCE_DIRECTORY_ENTRY_u_s`
- `fn Name(self: &Self) -> &DWORD`
- `fn Name_mut(self: & mut Self) -> & mut DWORD`
- `fn Id(self: &Self) -> &WORD`
- `fn Id_mut(self: & mut Self) -> & mut WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RESOURCE_DIRECTORY_ENTRY_u`



## winapi::um::winnt::IMAGE_RESOURCE_DIRECTORY_ENTRY_u_s

*Struct*

**Fields:**
- `BitFields: shared::minwindef::DWORD`

**Methods:**

- `fn NameOffset(self: &Self) -> DWORD`
- `fn set_NameOffset(self: & mut Self, val: DWORD)`
- `fn NameIsString(self: &Self) -> DWORD`
- `fn set_NameIsString(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RESOURCE_DIRECTORY_ENTRY_u_s`



## winapi::um::winnt::IMAGE_RESOURCE_DIRECTORY_STRING

*Struct*

**Fields:**
- `Length: shared::minwindef::WORD`
- `NameString: [CHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RESOURCE_DIRECTORY_STRING`



## winapi::um::winnt::IMAGE_RESOURCE_DIR_STRING_U

*Struct*

**Fields:**
- `Length: shared::minwindef::WORD`
- `NameString: [WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RESOURCE_DIR_STRING_U`



## winapi::um::winnt::IMAGE_RESOURCE_NAME_IS_STRING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_ROM_HEADERS

*Struct*

**Fields:**
- `FileHeader: IMAGE_FILE_HEADER`
- `OptionalHeader: IMAGE_ROM_OPTIONAL_HEADER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_ROM_HEADERS`



## winapi::um::winnt::IMAGE_ROM_OPTIONAL_HDR_MAGIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_ROM_OPTIONAL_HEADER

*Struct*

**Fields:**
- `Magic: shared::minwindef::WORD`
- `MajorLinkerVersion: shared::minwindef::BYTE`
- `MinorLinkerVersion: shared::minwindef::BYTE`
- `SizeOfCode: shared::minwindef::DWORD`
- `SizeOfInitializedData: shared::minwindef::DWORD`
- `SizeOfUninitializedData: shared::minwindef::DWORD`
- `AddressOfEntryPoint: shared::minwindef::DWORD`
- `BaseOfCode: shared::minwindef::DWORD`
- `BaseOfData: shared::minwindef::DWORD`
- `BaseOfBss: shared::minwindef::DWORD`
- `GprMask: shared::minwindef::DWORD`
- `CprMask: [shared::minwindef::DWORD; 4]`
- `GpValue: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_ROM_OPTIONAL_HEADER`



## winapi::um::winnt::IMAGE_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `_IMAGE_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::IMAGE_RUNTIME_FUNCTION_ENTRY_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn UnwindInfoAddress(self: &Self) -> &DWORD`
- `fn UnwindInfoAddress_mut(self: & mut Self) -> & mut DWORD`
- `fn UnwindData(self: &Self) -> &DWORD`
- `fn UnwindData_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_RUNTIME_FUNCTION_ENTRY_u`



## winapi::um::winnt::IMAGE_SCN_ALIGN_1024BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_128BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_16BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_1BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_2048BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_256BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_2BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_32BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_4096BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_4BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_512BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_64BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_8192BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_8BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_ALIGN_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_CNT_CODE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_CNT_INITIALIZED_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_CNT_UNINITIALIZED_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_GPREL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_LNK_COMDAT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_LNK_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_LNK_NRELOC_OVFL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_LNK_OTHER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_LNK_REMOVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_16BIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_DISCARDABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_FARDATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_LOCKED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_NOT_CACHED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_NOT_PAGED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_PRELOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_PURGEABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_SHARED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_MEM_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_NO_DEFER_SPEC_EXC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_SCALE_INDEX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SCN_TYPE_NO_PAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IMAGE_SECTION_HEADER

*Struct*

**Fields:**
- `Name: [shared::minwindef::BYTE; 8]`
- `Misc: IMAGE_SECTION_HEADER_Misc`
- `VirtualAddress: shared::minwindef::DWORD`
- `SizeOfRawData: shared::minwindef::DWORD`
- `PointerToRawData: shared::minwindef::DWORD`
- `PointerToRelocations: shared::minwindef::DWORD`
- `PointerToLinenumbers: shared::minwindef::DWORD`
- `NumberOfRelocations: shared::minwindef::WORD`
- `NumberOfLinenumbers: shared::minwindef::WORD`
- `Characteristics: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_SECTION_HEADER`



## winapi::um::winnt::IMAGE_SECTION_HEADER_Misc

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn PhysicalAddress(self: &Self) -> &DWORD`
- `fn PhysicalAddress_mut(self: & mut Self) -> & mut DWORD`
- `fn VirtualSize(self: &Self) -> &DWORD`
- `fn VirtualSize_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_SECTION_HEADER_Misc`



## winapi::um::winnt::IMAGE_SEPARATE_DEBUG_FLAGS_MASK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SEPARATE_DEBUG_HEADER

*Struct*

**Fields:**
- `Signature: shared::minwindef::WORD`
- `Flags: shared::minwindef::WORD`
- `Machine: shared::minwindef::WORD`
- `Characteristics: shared::minwindef::WORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `CheckSum: shared::minwindef::DWORD`
- `ImageBase: shared::minwindef::DWORD`
- `SizeOfImage: shared::minwindef::DWORD`
- `NumberOfSections: shared::minwindef::DWORD`
- `ExportedNamesSize: shared::minwindef::DWORD`
- `DebugDirectorySize: shared::minwindef::DWORD`
- `SectionAlignment: shared::minwindef::DWORD`
- `Reserved: [shared::minwindef::DWORD; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_SEPARATE_DEBUG_HEADER`



## winapi::um::winnt::IMAGE_SEPARATE_DEBUG_MISMATCH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SEPARATE_DEBUG_SIGNATURE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SIZEOF_ARCHIVE_MEMBER_HDR

*Constant*: `usize`



## winapi::um::winnt::IMAGE_SIZEOF_FILE_HEADER

*Constant*: `usize`



## winapi::um::winnt::IMAGE_SIZEOF_SECTION_HEADER

*Constant*: `usize`



## winapi::um::winnt::IMAGE_SIZEOF_SHORT_NAME

*Constant*: `usize`



## winapi::um::winnt::IMAGE_SIZEOF_SYMBOL

*Constant*: `usize`



## winapi::um::winnt::IMAGE_SNAP_BY_ORDINAL

*Function*

```rust
fn IMAGE_SNAP_BY_ORDINAL(Ordinal: ULONGLONG) -> bool
```



## winapi::um::winnt::IMAGE_SNAP_BY_ORDINAL32

*Function*

```rust
fn IMAGE_SNAP_BY_ORDINAL32(Ordinal: shared::minwindef::DWORD) -> bool
```



## winapi::um::winnt::IMAGE_SNAP_BY_ORDINAL64

*Function*

```rust
fn IMAGE_SNAP_BY_ORDINAL64(Ordinal: ULONGLONG) -> bool
```



## winapi::um::winnt::IMAGE_SUBSYSTEM_EFI_APPLICATION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_EFI_BOOT_SERVICE_DRIVER

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_EFI_ROM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_EFI_RUNTIME_DRIVER

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_NATIVE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_NATIVE_WINDOWS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_OS2_CUI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_POSIX_CUI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_UNKNOWN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_WINDOWS_BOOT_APPLICATION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_WINDOWS_CE_GUI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_WINDOWS_CUI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_WINDOWS_GUI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_XBOX

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SUBSYSTEM_XBOX_CODE_CATALOG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYMBOL

*Struct*

**Fields:**
- `N: IMAGE_SYMBOL_N`
- `Value: shared::minwindef::DWORD`
- `SectionNumber: SHORT`
- `Type: shared::minwindef::WORD`
- `StorageClass: shared::minwindef::BYTE`
- `NumberOfAuxSymbols: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_SYMBOL`



## winapi::um::winnt::IMAGE_SYMBOL_EX

*Struct*

**Fields:**
- `N: IMAGE_SYMBOL_EX_N`
- `Value: shared::minwindef::DWORD`
- `SectionNumber: LONG`
- `Type: shared::minwindef::WORD`
- `StorageClass: shared::minwindef::BYTE`
- `NumberOfAuxSymbols: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_SYMBOL_EX`



## winapi::um::winnt::IMAGE_SYMBOL_EX_N

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn ShortName(self: &Self) -> &[BYTE; 8]`
- `fn ShortName_mut(self: & mut Self) -> & mut [BYTE; 8]`
- `fn Name(self: &Self) -> &IMAGE_SYMBOL_EX_N_Name`
- `fn Name_mut(self: & mut Self) -> & mut IMAGE_SYMBOL_EX_N_Name`
- `fn LongName(self: &Self) -> &[DWORD; 2]`
- `fn LongName_mut(self: & mut Self) -> & mut [DWORD; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_SYMBOL_EX_N`



## winapi::um::winnt::IMAGE_SYMBOL_EX_N_Name

*Struct*

**Fields:**
- `Short: shared::minwindef::DWORD`
- `Long: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_SYMBOL_EX_N_Name`



## winapi::um::winnt::IMAGE_SYMBOL_N

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn ShortName(self: &Self) -> &[BYTE; 8]`
- `fn ShortName_mut(self: & mut Self) -> & mut [BYTE; 8]`
- `fn Name(self: &Self) -> &IMAGE_SYMBOL_N_Name`
- `fn Name_mut(self: & mut Self) -> & mut IMAGE_SYMBOL_N_Name`
- `fn LongName(self: &Self) -> &[DWORD; 2]`
- `fn LongName_mut(self: & mut Self) -> & mut [DWORD; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_SYMBOL_N`



## winapi::um::winnt::IMAGE_SYMBOL_N_Name

*Struct*

**Fields:**
- `Short: shared::minwindef::DWORD`
- `Long: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_SYMBOL_N_Name`



## winapi::um::winnt::IMAGE_SYM_ABSOLUTE

*Constant*: `SHORT`



## winapi::um::winnt::IMAGE_SYM_CLASS_ARGUMENT

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_AUTOMATIC

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_BIT_FIELD

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_BLOCK

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_CLR_TOKEN

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_END_OF_FUNCTION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_END_OF_STRUCT

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_ENUM_TAG

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_EXTERNAL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_EXTERNAL_DEF

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_FAR_EXTERNAL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_FILE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_FUNCTION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_LABEL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_MEMBER_OF_ENUM

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_MEMBER_OF_STRUCT

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_MEMBER_OF_UNION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_NULL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_REGISTER

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_REGISTER_PARAM

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_SECTION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_STATIC

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_STRUCT_TAG

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_TYPE_DEFINITION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_UNDEFINED_LABEL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_UNDEFINED_STATIC

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_UNION_TAG

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_CLASS_WEAK_EXTERNAL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_SYM_DEBUG

*Constant*: `SHORT`



## winapi::um::winnt::IMAGE_SYM_DTYPE_ARRAY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_DTYPE_FUNCTION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_DTYPE_NULL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_DTYPE_POINTER

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_SECTION_MAX

*Constant*: `shared::minwindef::USHORT`



## winapi::um::winnt::IMAGE_SYM_SECTION_MAX_EX

*Constant*: `LONG`



## winapi::um::winnt::IMAGE_SYM_TYPE_BYTE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_CHAR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_DOUBLE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_DWORD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_ENUM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_FLOAT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_INT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_LONG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_MOE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_NULL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_PCODE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_SHORT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_STRUCT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_UINT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_UNION

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_VOID

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_TYPE_WORD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_SYM_UNDEFINED

*Constant*: `SHORT`



## winapi::um::winnt::IMAGE_THUNK_DATA

*Type Alias*: `IMAGE_THUNK_DATA64`



## winapi::um::winnt::IMAGE_THUNK_DATA32

*Struct*

**Fields:**
- `u1: IMAGE_THUNK_DATA32_u1`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_THUNK_DATA32`



## winapi::um::winnt::IMAGE_THUNK_DATA32_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn ForwarderString(self: &Self) -> &DWORD`
- `fn ForwarderString_mut(self: & mut Self) -> & mut DWORD`
- `fn Function(self: &Self) -> &DWORD`
- `fn Function_mut(self: & mut Self) -> & mut DWORD`
- `fn Ordinal(self: &Self) -> &DWORD`
- `fn Ordinal_mut(self: & mut Self) -> & mut DWORD`
- `fn AddressOfData(self: &Self) -> &DWORD`
- `fn AddressOfData_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_THUNK_DATA32_u1`



## winapi::um::winnt::IMAGE_THUNK_DATA64

*Struct*

**Fields:**
- `u1: IMAGE_THUNK_DATA64_u1`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_THUNK_DATA64`



## winapi::um::winnt::IMAGE_THUNK_DATA64_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn ForwarderString(self: &Self) -> &ULONGLONG`
- `fn ForwarderString_mut(self: & mut Self) -> & mut ULONGLONG`
- `fn Function(self: &Self) -> &ULONGLONG`
- `fn Function_mut(self: & mut Self) -> & mut ULONGLONG`
- `fn Ordinal(self: &Self) -> &ULONGLONG`
- `fn Ordinal_mut(self: & mut Self) -> & mut ULONGLONG`
- `fn AddressOfData(self: &Self) -> &ULONGLONG`
- `fn AddressOfData_mut(self: & mut Self) -> & mut ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_THUNK_DATA64_u1`



## winapi::um::winnt::IMAGE_TLS_DIRECTORY

*Type Alias*: `IMAGE_TLS_DIRECTORY64`



## winapi::um::winnt::IMAGE_TLS_DIRECTORY32

*Struct*

**Fields:**
- `StartAddressOfRawData: shared::minwindef::DWORD`
- `EndAddressOfRawData: shared::minwindef::DWORD`
- `AddressOfIndex: shared::minwindef::DWORD`
- `AddressOfCallBacks: shared::minwindef::DWORD`
- `SizeOfZeroFill: shared::minwindef::DWORD`
- `Characteristics: shared::minwindef::DWORD`

**Methods:**

- `fn Reserved0(self: &Self) -> DWORD`
- `fn set_Reserved0(self: & mut Self, val: DWORD)`
- `fn Alignment(self: &Self) -> DWORD`
- `fn set_Alignment(self: & mut Self, val: DWORD)`
- `fn Reserved1(self: &Self) -> DWORD`
- `fn set_Reserved1(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_TLS_DIRECTORY32`



## winapi::um::winnt::IMAGE_TLS_DIRECTORY64

*Struct*

**Fields:**
- `StartAddressOfRawData: ULONGLONG`
- `EndAddressOfRawData: ULONGLONG`
- `AddressOfIndex: ULONGLONG`
- `AddressOfCallBacks: ULONGLONG`
- `SizeOfZeroFill: shared::minwindef::DWORD`
- `Characteristics: shared::minwindef::DWORD`

**Methods:**

- `fn Reserved0(self: &Self) -> DWORD`
- `fn set_Reserved0(self: & mut Self, val: DWORD)`
- `fn Alignment(self: &Self) -> DWORD`
- `fn set_Alignment(self: & mut Self, val: DWORD)`
- `fn Reserved1(self: &Self) -> DWORD`
- `fn set_Reserved1(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_TLS_DIRECTORY64`



## winapi::um::winnt::IMAGE_VXD_HEADER

*Struct*

**Fields:**
- `e32_magic: shared::minwindef::WORD`
- `e32_border: shared::minwindef::BYTE`
- `e32_worder: shared::minwindef::BYTE`
- `e32_level: shared::minwindef::DWORD`
- `e32_cpu: shared::minwindef::WORD`
- `e32_os: shared::minwindef::WORD`
- `e32_ver: shared::minwindef::DWORD`
- `e32_mflags: shared::minwindef::DWORD`
- `e32_mpages: shared::minwindef::DWORD`
- `e32_startobj: shared::minwindef::DWORD`
- `e32_eip: shared::minwindef::DWORD`
- `e32_stackobj: shared::minwindef::DWORD`
- `e32_esp: shared::minwindef::DWORD`
- `e32_pagesize: shared::minwindef::DWORD`
- `e32_lastpagesize: shared::minwindef::DWORD`
- `e32_fixupsize: shared::minwindef::DWORD`
- `e32_fixupsum: shared::minwindef::DWORD`
- `e32_ldrsize: shared::minwindef::DWORD`
- `e32_ldrsum: shared::minwindef::DWORD`
- `e32_objtab: shared::minwindef::DWORD`
- `e32_objcnt: shared::minwindef::DWORD`
- `e32_objmap: shared::minwindef::DWORD`
- `e32_itermap: shared::minwindef::DWORD`
- `e32_rsrctab: shared::minwindef::DWORD`
- `e32_rsrccnt: shared::minwindef::DWORD`
- `e32_restab: shared::minwindef::DWORD`
- `e32_enttab: shared::minwindef::DWORD`
- `e32_dirtab: shared::minwindef::DWORD`
- `e32_dircnt: shared::minwindef::DWORD`
- `e32_fpagetab: shared::minwindef::DWORD`
- `e32_frectab: shared::minwindef::DWORD`
- `e32_impmod: shared::minwindef::DWORD`
- `e32_impmodcnt: shared::minwindef::DWORD`
- `e32_impproc: shared::minwindef::DWORD`
- `e32_pagesum: shared::minwindef::DWORD`
- `e32_datapage: shared::minwindef::DWORD`
- `e32_preload: shared::minwindef::DWORD`
- `e32_nrestab: shared::minwindef::DWORD`
- `e32_cbnrestab: shared::minwindef::DWORD`
- `e32_nressum: shared::minwindef::DWORD`
- `e32_autodata: shared::minwindef::DWORD`
- `e32_debuginfo: shared::minwindef::DWORD`
- `e32_debuglen: shared::minwindef::DWORD`
- `e32_instpreload: shared::minwindef::DWORD`
- `e32_instdemand: shared::minwindef::DWORD`
- `e32_heapsize: shared::minwindef::DWORD`
- `e32_res3: [shared::minwindef::BYTE; 12]`
- `e32_winresoff: shared::minwindef::DWORD`
- `e32_winreslen: shared::minwindef::DWORD`
- `e32_devid: shared::minwindef::WORD`
- `e32_ddkver: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMAGE_VXD_HEADER`



## winapi::um::winnt::IMAGE_VXD_SIGNATURE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMAGE_WEAK_EXTERN_SEARCH_ALIAS

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_WEAK_EXTERN_SEARCH_LIBRARY

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMAGE_WEAK_EXTERN_SEARCH_NOLIBRARY

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::IMPORT_OBJECT_CODE

*Constant*: `IMPORT_OBJECT_TYPE`



## winapi::um::winnt::IMPORT_OBJECT_CONST

*Constant*: `IMPORT_OBJECT_TYPE`



## winapi::um::winnt::IMPORT_OBJECT_DATA

*Constant*: `IMPORT_OBJECT_TYPE`



## winapi::um::winnt::IMPORT_OBJECT_HDR_SIG2

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::IMPORT_OBJECT_HEADER

*Struct*

**Fields:**
- `Sig1: shared::minwindef::WORD`
- `Sig2: shared::minwindef::WORD`
- `Version: shared::minwindef::WORD`
- `Machine: shared::minwindef::WORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `SizeOfData: shared::minwindef::DWORD`
- `u: IMPORT_OBJECT_HEADER_u`
- `BitFields: shared::minwindef::WORD`

**Methods:**

- `fn Type(self: &Self) -> WORD`
- `fn set_Type(self: & mut Self, val: WORD)`
- `fn NameType(self: &Self) -> WORD`
- `fn set_NameType(self: & mut Self, val: WORD)`
- `fn Reserved(self: &Self) -> WORD`
- `fn set_Reserved(self: & mut Self, val: WORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMPORT_OBJECT_HEADER`



## winapi::um::winnt::IMPORT_OBJECT_HEADER_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Ordinal(self: &Self) -> &WORD`
- `fn Ordinal_mut(self: & mut Self) -> & mut WORD`
- `fn Hint(self: &Self) -> &WORD`
- `fn Hint_mut(self: & mut Self) -> & mut WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IMPORT_OBJECT_HEADER_u`



## winapi::um::winnt::IMPORT_OBJECT_NAME

*Constant*: `IMPORT_OBJECT_NAME_TYPE`



## winapi::um::winnt::IMPORT_OBJECT_NAME_EXPORTAS

*Constant*: `IMPORT_OBJECT_NAME_TYPE`



## winapi::um::winnt::IMPORT_OBJECT_NAME_NO_PREFIX

*Constant*: `IMPORT_OBJECT_NAME_TYPE`



## winapi::um::winnt::IMPORT_OBJECT_NAME_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::IMPORT_OBJECT_NAME_UNDECORATE

*Constant*: `IMPORT_OBJECT_NAME_TYPE`



## winapi::um::winnt::IMPORT_OBJECT_ORDINAL

*Constant*: `IMPORT_OBJECT_NAME_TYPE`



## winapi::um::winnt::IMPORT_OBJECT_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::INCREF

*Function*

```rust
fn INCREF(x: shared::minwindef::WORD) -> shared::minwindef::WORD
```



## winapi::um::winnt::INHERITED_ACE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::INHERIT_ONLY_ACE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::INITIAL_FPCSR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::INITIAL_MXCSR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::INT

*Type Alias*: `ctypes::c_int`



## winapi::um::winnt::IO_COMPLETION_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_COMPLETION_MODIFY_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_COUNTERS

*Struct*

**Fields:**
- `ReadOperationCount: ULONGLONG`
- `WriteOperationCount: ULONGLONG`
- `OtherOperationCount: ULONGLONG`
- `ReadTransferCount: ULONGLONG`
- `WriteTransferCount: ULONGLONG`
- `OtherTransferCount: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IO_COUNTERS`



## winapi::um::winnt::IO_QOS_MAX_RESERVATION

*Constant*: `shared::basetsd::DWORD64`



## winapi::um::winnt::IO_REPARSE_TAG_APPEXECLINK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_CLOUD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_CLOUD_ON_DEMAND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_CLOUD_ROOT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_CLOUD_ROOT_ON_DEMAND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_CSV

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_DEDUP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_DFS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_DFSR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_FILE_PLACEHOLDER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_GLOBAL_REPARSE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_GVFS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_GVFS_TOMBSTONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_HSM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_HSM2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_MOUNT_POINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_NFS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_ONEDRIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_RESERVED_ONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_RESERVED_RANGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_RESERVED_TWO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_RESERVED_ZERO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_SIS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_SYMLINK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_UNHANDLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_WCI

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_WCI_TOMBSTONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_WIM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::IO_REPARSE_TAG_WOF

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::ISARY

*Function*

```rust
fn ISARY(x: shared::minwindef::WORD) -> bool
```



## winapi::um::winnt::ISFCN

*Function*

```rust
fn ISFCN(x: shared::minwindef::WORD) -> bool
```



## winapi::um::winnt::ISPTR

*Function*

```rust
fn ISPTR(x: shared::minwindef::WORD) -> bool
```



## winapi::um::winnt::ISTAG

*Function*

```rust
fn ISTAG(x: shared::minwindef::BYTE) -> bool
```



## winapi::um::winnt::IS_DISPATCHING

*Function*

```rust
fn IS_DISPATCHING(Flag: shared::minwindef::DWORD) -> bool
```



## winapi::um::winnt::IS_TARGET_UNWIND

*Function*

```rust
fn IS_TARGET_UNWIND(Flag: shared::minwindef::DWORD) -> bool
```



## winapi::um::winnt::IS_TEXT_UNICODE_ASCII16

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_CONTROLS

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_DBCS_LEADBYTE

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_ILLEGAL_CHARS

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_NOT_ASCII_MASK

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_NOT_UNICODE_MASK

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_NULL_BYTES

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_ODD_LENGTH

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_REVERSE_ASCII16

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_REVERSE_CONTROLS

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_REVERSE_MASK

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_REVERSE_SIGNATURE

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_REVERSE_STATISTICS

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_SIGNATURE

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_STATISTICS

*Constant*: `INT`



## winapi::um::winnt::IS_TEXT_UNICODE_UNICODE_MASK

*Constant*: `INT`



## winapi::um::winnt::IS_UNWINDING

*Function*

```rust
fn IS_UNWINDING(Flag: shared::minwindef::DWORD) -> bool
```



## winapi::um::winnt::IS_VALIDATION_ENABLED

*Function*

```rust
fn IS_VALIDATION_ENABLED(C: shared::minwindef::DWORD, L: shared::minwindef::DWORD) -> bool
```



## winapi::um::winnt::IUSER_LUID

*Constant*: `LUID`



## winapi::um::winnt::IdleResiliency

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::IgnoreError

*Constant*: `SERVICE_ERROR_TYPE`



## winapi::um::winnt::IsReparseTagDirectory

*Function*

```rust
fn IsReparseTagDirectory(_tag: shared::minwindef::DWORD) -> bool
```



## winapi::um::winnt::IsReparseTagMicrosoft

*Function*

```rust
fn IsReparseTagMicrosoft(_tag: shared::minwindef::DWORD) -> bool
```



## winapi::um::winnt::IsReparseTagNameSurrogate

*Function*

```rust
fn IsReparseTagNameSurrogate(_tag: shared::minwindef::DWORD) -> bool
```



## winapi::um::winnt::IsVirtualDiskFileShared

*Function*

```rust
fn IsVirtualDiskFileShared(HandleState: SharedVirtualDiskHandleState) -> bool
```



## winapi::um::winnt::JOBOBJECTINFOCLASS

*Type Alias*: `u32`



## winapi::um::winnt::JOBOBJECT_ASSOCIATE_COMPLETION_PORT

*Struct*

**Fields:**
- `CompletionKey: PVOID`
- `CompletionPort: HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_ASSOCIATE_COMPLETION_PORT`



## winapi::um::winnt::JOBOBJECT_BASIC_ACCOUNTING_INFORMATION

*Struct*

**Fields:**
- `TotalUserTime: LARGE_INTEGER`
- `TotalKernelTime: LARGE_INTEGER`
- `ThisPeriodTotalUserTime: LARGE_INTEGER`
- `ThisPeriodTotalKernelTime: LARGE_INTEGER`
- `TotalPageFaultCount: shared::minwindef::DWORD`
- `TotalProcesses: shared::minwindef::DWORD`
- `ActiveProcesses: shared::minwindef::DWORD`
- `TotalTerminatedProcesses: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_BASIC_ACCOUNTING_INFORMATION`



## winapi::um::winnt::JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION

*Struct*

**Fields:**
- `BasicInfo: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION`
- `IoInfo: IO_COUNTERS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION`



## winapi::um::winnt::JOBOBJECT_BASIC_LIMIT_INFORMATION

*Struct*

**Fields:**
- `PerProcessUserTimeLimit: LARGE_INTEGER`
- `PerJobUserTimeLimit: LARGE_INTEGER`
- `LimitFlags: shared::minwindef::DWORD`
- `MinimumWorkingSetSize: shared::basetsd::SIZE_T`
- `MaximumWorkingSetSize: shared::basetsd::SIZE_T`
- `ActiveProcessLimit: shared::minwindef::DWORD`
- `Affinity: shared::basetsd::ULONG_PTR`
- `PriorityClass: shared::minwindef::DWORD`
- `SchedulingClass: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_BASIC_LIMIT_INFORMATION`



## winapi::um::winnt::JOBOBJECT_BASIC_PROCESS_ID_LIST

*Struct*

**Fields:**
- `NumberOfAssignedProcesses: shared::minwindef::DWORD`
- `NumberOfProcessIdsInList: shared::minwindef::DWORD`
- `ProcessIdList: [shared::basetsd::ULONG_PTR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_BASIC_PROCESS_ID_LIST`



## winapi::um::winnt::JOBOBJECT_BASIC_UI_RESTRICTIONS

*Struct*

**Fields:**
- `UIRestrictionsClass: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_BASIC_UI_RESTRICTIONS`



## winapi::um::winnt::JOBOBJECT_CPU_RATE_CONTROL_INFORMATION

*Struct*

**Fields:**
- `ControlFlags: shared::minwindef::DWORD`
- `u: JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_CPU_RATE_CONTROL_INFORMATION`



## winapi::um::winnt::JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn CpuRate(self: &Self) -> &DWORD`
- `fn CpuRate_mut(self: & mut Self) -> & mut DWORD`
- `fn Weight(self: &Self) -> &DWORD`
- `fn Weight_mut(self: & mut Self) -> & mut DWORD`
- `fn s(self: &Self) -> &JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_u_s`
- `fn s_mut(self: & mut Self) -> & mut JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_u_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_u`



## winapi::um::winnt::JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_u_s

*Struct*

**Fields:**
- `MinRate: shared::minwindef::WORD`
- `MaxRate: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_u_s`



## winapi::um::winnt::JOBOBJECT_END_OF_JOB_TIME_INFORMATION

*Struct*

**Fields:**
- `EndOfJobTimeAction: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_END_OF_JOB_TIME_INFORMATION`



## winapi::um::winnt::JOBOBJECT_EXTENDED_LIMIT_INFORMATION

*Struct*

**Fields:**
- `BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION`
- `IoInfo: IO_COUNTERS`
- `ProcessMemoryLimit: shared::basetsd::SIZE_T`
- `JobMemoryLimit: shared::basetsd::SIZE_T`
- `PeakProcessMemoryUsed: shared::basetsd::SIZE_T`
- `PeakJobMemoryUsed: shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_EXTENDED_LIMIT_INFORMATION`



## winapi::um::winnt::JOBOBJECT_IO_ATTRIBUTION_CONTROL_DISABLE

*Constant*: `JOBOBJECT_IO_ATTRIBUTION_CONTROL_FLAGS`



## winapi::um::winnt::JOBOBJECT_IO_ATTRIBUTION_CONTROL_ENABLE

*Constant*: `JOBOBJECT_IO_ATTRIBUTION_CONTROL_FLAGS`



## winapi::um::winnt::JOBOBJECT_IO_ATTRIBUTION_CONTROL_FLAGS

*Type Alias*: `u32`



## winapi::um::winnt::JOBOBJECT_IO_ATTRIBUTION_CONTROL_VALID_FLAGS

*Constant*: `JOBOBJECT_IO_ATTRIBUTION_CONTROL_FLAGS`



## winapi::um::winnt::JOBOBJECT_IO_ATTRIBUTION_INFORMATION

*Struct*

**Fields:**
- `ControlFlags: shared::minwindef::DWORD`
- `ReadStats: JOBOBJECT_IO_ATTRIBUTION_STATS`
- `WriteStats: JOBOBJECT_IO_ATTRIBUTION_STATS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_IO_ATTRIBUTION_INFORMATION`



## winapi::um::winnt::JOBOBJECT_IO_ATTRIBUTION_STATS

*Struct*

**Fields:**
- `IoCount: shared::basetsd::ULONG_PTR`
- `TotalNonOverlappedQueueTime: ULONGLONG`
- `TotalNonOverlappedServiceTime: ULONGLONG`
- `TotalSize: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_IO_ATTRIBUTION_STATS`



## winapi::um::winnt::JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE

*Struct*

**Fields:**
- `MaxIops: shared::basetsd::LONG64`
- `MaxBandwidth: shared::basetsd::LONG64`
- `ReservationIops: shared::basetsd::LONG64`
- `VolumeName: PWSTR`
- `BaseIoSize: shared::minwindef::DWORD`
- `ControlFlags: JOB_OBJECT_IO_RATE_CONTROL_FLAGS`
- `VolumeNameLength: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE`



## winapi::um::winnt::JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE_V1

*Type Alias*: `JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE`



## winapi::um::winnt::JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE_V2

*Struct*

**Fields:**
- `MaxIops: shared::basetsd::LONG64`
- `MaxBandwidth: shared::basetsd::LONG64`
- `ReservationIops: shared::basetsd::LONG64`
- `VolumeName: PWSTR`
- `BaseIoSize: shared::minwindef::DWORD`
- `ControlFlags: JOB_OBJECT_IO_RATE_CONTROL_FLAGS`
- `VolumeNameLength: shared::minwindef::WORD`
- `CriticalReservationIops: shared::basetsd::LONG64`
- `ReservationBandwidth: shared::basetsd::LONG64`
- `CriticalReservationBandwidth: shared::basetsd::LONG64`
- `MaxTimePercent: shared::basetsd::LONG64`
- `ReservationTimePercent: shared::basetsd::LONG64`
- `CriticalReservationTimePercent: shared::basetsd::LONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE_V2`



## winapi::um::winnt::JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE_V3

*Struct*

**Fields:**
- `MaxIops: shared::basetsd::LONG64`
- `MaxBandwidth: shared::basetsd::LONG64`
- `ReservationIops: shared::basetsd::LONG64`
- `VolumeName: PWSTR`
- `BaseIoSize: shared::minwindef::DWORD`
- `ControlFlags: JOB_OBJECT_IO_RATE_CONTROL_FLAGS`
- `VolumeNameLength: shared::minwindef::WORD`
- `CriticalReservationIops: shared::basetsd::LONG64`
- `ReservationBandwidth: shared::basetsd::LONG64`
- `CriticalReservationBandwidth: shared::basetsd::LONG64`
- `MaxTimePercent: shared::basetsd::LONG64`
- `ReservationTimePercent: shared::basetsd::LONG64`
- `CriticalReservationTimePercent: shared::basetsd::LONG64`
- `SoftMaxIops: shared::basetsd::LONG64`
- `SoftMaxBandwidth: shared::basetsd::LONG64`
- `SoftMaxTimePercent: shared::basetsd::LONG64`
- `LimitExcessNotifyIops: shared::basetsd::LONG64`
- `LimitExcessNotifyBandwidth: shared::basetsd::LONG64`
- `LimitExcessNotifyTimePercent: shared::basetsd::LONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_IO_RATE_CONTROL_INFORMATION_NATIVE_V3`



## winapi::um::winnt::JOBOBJECT_JOBSET_INFORMATION

*Struct*

**Fields:**
- `MemberLevel: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_JOBSET_INFORMATION`



## winapi::um::winnt::JOBOBJECT_LIMIT_VIOLATION_INFORMATION

*Struct*

**Fields:**
- `LimitFlags: shared::minwindef::DWORD`
- `ViolationLimitFlags: shared::minwindef::DWORD`
- `IoReadBytes: shared::basetsd::DWORD64`
- `IoReadBytesLimit: shared::basetsd::DWORD64`
- `IoWriteBytes: shared::basetsd::DWORD64`
- `IoWriteBytesLimit: shared::basetsd::DWORD64`
- `PerJobUserTime: LARGE_INTEGER`
- `PerJobUserTimeLimit: LARGE_INTEGER`
- `JobMemory: shared::basetsd::DWORD64`
- `JobMemoryLimit: shared::basetsd::DWORD64`
- `RateControlTolerance: JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `RateControlToleranceLimit: JOBOBJECT_RATE_CONTROL_TOLERANCE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_LIMIT_VIOLATION_INFORMATION`



## winapi::um::winnt::JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2

*Struct*

**Fields:**
- `LimitFlags: shared::minwindef::DWORD`
- `ViolationLimitFlags: shared::minwindef::DWORD`
- `IoReadBytes: shared::basetsd::DWORD64`
- `IoReadBytesLimit: shared::basetsd::DWORD64`
- `IoWriteBytes: shared::basetsd::DWORD64`
- `IoWriteBytesLimit: shared::basetsd::DWORD64`
- `PerJobUserTime: LARGE_INTEGER`
- `PerJobUserTimeLimit: LARGE_INTEGER`
- `JobMemory: shared::basetsd::DWORD64`
- `u1: JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u1`
- `u2: JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u2`
- `u3: JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u3`
- `JobLowMemoryLimit: shared::basetsd::DWORD64`
- `IoRateControlTolerance: JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `IoRateControlToleranceLimit: JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `NetRateControlTolerance: JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `NetRateControlToleranceLimit: JOBOBJECT_RATE_CONTROL_TOLERANCE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2`



## winapi::um::winnt::JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn JobHighMemoryLimit(self: &Self) -> &DWORD64`
- `fn JobHighMemoryLimit_mut(self: & mut Self) -> & mut DWORD64`
- `fn JobMemoryLimit(self: &Self) -> &DWORD64`
- `fn JobMemoryLimit_mut(self: & mut Self) -> & mut DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u1`



## winapi::um::winnt::JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn RateControlTolerance(self: &Self) -> &JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `fn RateControlTolerance_mut(self: & mut Self) -> & mut JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `fn CpuRateControlTolerance(self: &Self) -> &JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `fn CpuRateControlTolerance_mut(self: & mut Self) -> & mut JOBOBJECT_RATE_CONTROL_TOLERANCE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u2`



## winapi::um::winnt::JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u3

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn RateControlToleranceLimit(self: &Self) -> &JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `fn RateControlToleranceLimit_mut(self: & mut Self) -> & mut JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `fn CpuRateControlToleranceLimit(self: &Self) -> &JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `fn CpuRateControlToleranceLimit_mut(self: & mut Self) -> & mut JOBOBJECT_RATE_CONTROL_TOLERANCE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_LIMIT_VIOLATION_INFORMATION_2_u3`



## winapi::um::winnt::JOBOBJECT_NET_RATE_CONTROL_INFORMATION

*Struct*

**Fields:**
- `MaxBandwidth: shared::basetsd::DWORD64`
- `ControlFlags: JOB_OBJECT_NET_RATE_CONTROL_FLAGS`
- `DscpTag: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_NET_RATE_CONTROL_INFORMATION`



## winapi::um::winnt::JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION

*Struct*

**Fields:**
- `IoReadBytesLimit: shared::basetsd::DWORD64`
- `IoWriteBytesLimit: shared::basetsd::DWORD64`
- `PerJobUserTimeLimit: LARGE_INTEGER`
- `JobMemoryLimit: shared::basetsd::DWORD64`
- `RateControlTolerance: JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `RateControlToleranceInterval: JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`
- `LimitFlags: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION`



## winapi::um::winnt::JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2

*Struct*

**Fields:**
- `IoReadBytesLimit: shared::basetsd::DWORD64`
- `IoWriteBytesLimit: shared::basetsd::DWORD64`
- `PerJobUserTimeLimit: LARGE_INTEGER`
- `u1: JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u1`
- `u2: JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u2`
- `u3: JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u3`
- `LimitFlags: shared::minwindef::DWORD`
- `IoRateControlTolerance: JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `JobLowMemoryLimit: shared::basetsd::DWORD64`
- `IoRateControlToleranceInterval: JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`
- `NetRateControlTolerance: JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `NetRateControlToleranceInterval: JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2`



## winapi::um::winnt::JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn JobHighMemoryLimit(self: &Self) -> &DWORD64`
- `fn JobHighMemoryLimit_mut(self: & mut Self) -> & mut DWORD64`
- `fn JobMemoryLimit(self: &Self) -> &DWORD64`
- `fn JobMemoryLimit_mut(self: & mut Self) -> & mut DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u1`



## winapi::um::winnt::JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn RateControlTolerance(self: &Self) -> &JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `fn RateControlTolerance_mut(self: & mut Self) -> & mut JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `fn CpuRateControlTolerance(self: &Self) -> &JOBOBJECT_RATE_CONTROL_TOLERANCE`
- `fn CpuRateControlTolerance_mut(self: & mut Self) -> & mut JOBOBJECT_RATE_CONTROL_TOLERANCE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u2`



## winapi::um::winnt::JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u3

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn RateControlToleranceInterval(self: &Self) -> &JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`
- `fn RateControlToleranceInterval_mut(self: & mut Self) -> & mut JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`
- `fn CpuRateControlToleranceInterval(self: &Self) -> &JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`
- `fn CpuRateControlToleranceInterval_mut(self: & mut Self) -> & mut JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION_2_u3`



## winapi::um::winnt::JOBOBJECT_RATE_CONTROL_TOLERANCE

*Type Alias*: `u32`



## winapi::um::winnt::JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL

*Type Alias*: `u32`



## winapi::um::winnt::JOBOBJECT_SECURITY_LIMIT_INFORMATION

*Struct*

**Fields:**
- `SecurityLimitFlags: shared::minwindef::DWORD`
- `JobToken: HANDLE`
- `SidsToDisable: PTOKEN_GROUPS`
- `PrivilegesToDelete: PTOKEN_PRIVILEGES`
- `RestrictedSids: PTOKEN_GROUPS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_SECURITY_LIMIT_INFORMATION`



## winapi::um::winnt::JOB_OBJECT_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_ASSIGN_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_BASIC_LIMIT_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_CPU_RATE_CONTROL_ENABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_CPU_RATE_CONTROL_MIN_MAX_RATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_CPU_RATE_CONTROL_NOTIFY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_CPU_RATE_CONTROL_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_CPU_RATE_CONTROL_WEIGHT_BASED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_EXTENDED_LIMIT_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_IMPERSONATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_IO_RATE_CONTROL_ENABLE

*Constant*: `JOB_OBJECT_IO_RATE_CONTROL_FLAGS`



## winapi::um::winnt::JOB_OBJECT_IO_RATE_CONTROL_FLAGS

*Type Alias*: `u32`



## winapi::um::winnt::JOB_OBJECT_IO_RATE_CONTROL_STANDALONE_VOLUME

*Constant*: `JOB_OBJECT_IO_RATE_CONTROL_FLAGS`



## winapi::um::winnt::JOB_OBJECT_IO_RATE_CONTROL_VALID_FLAGS

*Constant*: `JOB_OBJECT_IO_RATE_CONTROL_FLAGS`



## winapi::um::winnt::JOB_OBJECT_LIMIT_ACTIVE_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_AFFINITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_BREAKAWAY_OK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_CPU_RATE_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_IO_RATE_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_JOB_MEMORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_JOB_MEMORY_HIGH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_JOB_MEMORY_LOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_JOB_READ_BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_JOB_TIME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_JOB_WRITE_BYTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_NET_RATE_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_PRESERVE_JOB_TIME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_PRIORITY_CLASS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_PROCESS_MEMORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_PROCESS_TIME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_RATE_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_SCHEDULING_CLASS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_SUBSET_AFFINITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_LIMIT_WORKINGSET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_ABNORMAL_EXIT_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_ACTIVE_PROCESS_LIMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_END_OF_JOB_TIME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_END_OF_PROCESS_TIME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_EXIT_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_JOB_CYCLE_TIME_LIMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_JOB_MEMORY_LIMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_MAXIMUM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_MINIMUM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_NEW_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_NOTIFICATION_LIMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_PROCESS_MEMORY_LIMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_MSG_SILO_TERMINATED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_NET_RATE_CONTROL_DSCP_TAG

*Constant*: `JOB_OBJECT_NET_RATE_CONTROL_FLAGS`



## winapi::um::winnt::JOB_OBJECT_NET_RATE_CONTROL_ENABLE

*Constant*: `JOB_OBJECT_NET_RATE_CONTROL_FLAGS`



## winapi::um::winnt::JOB_OBJECT_NET_RATE_CONTROL_FLAGS

*Type Alias*: `u32`



## winapi::um::winnt::JOB_OBJECT_NET_RATE_CONTROL_MAX_BANDWIDTH

*Constant*: `JOB_OBJECT_NET_RATE_CONTROL_FLAGS`



## winapi::um::winnt::JOB_OBJECT_NET_RATE_CONTROL_MAX_DSCP_TAG

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_NET_RATE_CONTROL_VALID_FLAGS

*Constant*: `JOB_OBJECT_NET_RATE_CONTROL_FLAGS`



## winapi::um::winnt::JOB_OBJECT_NOTIFICATION_LIMIT_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_POST_AT_END_OF_JOB

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_QUERY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_SECURITY_FILTER_TOKENS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_SECURITY_NO_ADMIN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_SECURITY_ONLY_TOKEN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_SECURITY_RESTRICTED_TOKEN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_SECURITY_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_SET_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_SET_SECURITY_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_TERMINATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_TERMINATE_AT_END_OF_JOB

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_DESKTOP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_DISPLAYSETTINGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_EXITWINDOWS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_GLOBALATOMS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_HANDLES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_NONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_READCLIPBOARD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UILIMIT_WRITECLIPBOARD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_UI_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_OBJECT_VALID_COMPLETION_FILTER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::JOB_SET_ARRAY

*Struct*

**Fields:**
- `JobHandle: HANDLE`
- `MemberLevel: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOB_SET_ARRAY`



## winapi::um::winnt::JobObjectAssociateCompletionPortInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectBasicAccountingInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectBasicAndIoAccountingInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectBasicLimitInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectBasicProcessIdList

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectBasicUIRestrictions

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectCompletionCounter

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectCompletionFilter

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectCpuRateControlInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectCreateSilo

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectEndOfJobTimeInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectExtendedLimitInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectGroupInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectGroupInformationEx

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectJobSetInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectLimitViolationInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectLimitViolationInformation2

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectNetRateControlInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectNotificationLimitInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectNotificationLimitInformation2

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved10Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved11Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved12Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved13Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved14Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved15Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved16Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved17Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved18Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved19Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved1Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved20Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved21Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved22Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved23Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved24Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved25Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved2Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved3Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved4Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved5Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved6Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved7Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved8Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectReserved9Information

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectSecurityLimitInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::JobObjectSiloBasicInformation

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::KEY_ALL_ACCESS

*Constant*: `u32`



## winapi::um::winnt::KEY_CREATE_LINK

*Constant*: `u32`



## winapi::um::winnt::KEY_CREATE_SUB_KEY

*Constant*: `u32`



## winapi::um::winnt::KEY_ENUMERATE_SUB_KEYS

*Constant*: `u32`



## winapi::um::winnt::KEY_EXECUTE

*Constant*: `u32`



## winapi::um::winnt::KEY_NOTIFY

*Constant*: `u32`



## winapi::um::winnt::KEY_QUERY_VALUE

*Constant*: `u32`



## winapi::um::winnt::KEY_READ

*Constant*: `u32`



## winapi::um::winnt::KEY_SET_VALUE

*Constant*: `u32`



## winapi::um::winnt::KEY_WOW64_32KEY

*Constant*: `u32`



## winapi::um::winnt::KEY_WOW64_64KEY

*Constant*: `u32`



## winapi::um::winnt::KEY_WOW64_RES

*Constant*: `u32`



## winapi::um::winnt::KEY_WRITE

*Constant*: `u32`



## winapi::um::winnt::KNONVOLATILE_CONTEXT_POINTERS

*Struct*

**Fields:**
- `u1: KNONVOLATILE_CONTEXT_POINTERS_u1`
- `u2: KNONVOLATILE_CONTEXT_POINTERS_u2`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KNONVOLATILE_CONTEXT_POINTERS`



## winapi::um::winnt::KNONVOLATILE_CONTEXT_POINTERS_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn FloatingContext(self: &Self) -> &[PM128A; 16]`
- `fn FloatingContext_mut(self: & mut Self) -> & mut [PM128A; 16]`
- `fn s(self: &Self) -> &KNONVOLATILE_CONTEXT_POINTERS_u1_s`
- `fn s_mut(self: & mut Self) -> & mut KNONVOLATILE_CONTEXT_POINTERS_u1_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KNONVOLATILE_CONTEXT_POINTERS_u1`



## winapi::um::winnt::KNONVOLATILE_CONTEXT_POINTERS_u1_s

*Struct*

**Fields:**
- `Xmm0: PM128A`
- `Xmm1: PM128A`
- `Xmm2: PM128A`
- `Xmm3: PM128A`
- `Xmm4: PM128A`
- `Xmm5: PM128A`
- `Xmm6: PM128A`
- `Xmm7: PM128A`
- `Xmm8: PM128A`
- `Xmm9: PM128A`
- `Xmm10: PM128A`
- `Xmm11: PM128A`
- `Xmm12: PM128A`
- `Xmm13: PM128A`
- `Xmm14: PM128A`
- `Xmm15: PM128A`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KNONVOLATILE_CONTEXT_POINTERS_u1_s`



## winapi::um::winnt::KNONVOLATILE_CONTEXT_POINTERS_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn IntegerContext(self: &Self) -> &[PDWORD64; 16]`
- `fn IntegerContext_mut(self: & mut Self) -> & mut [PDWORD64; 16]`
- `fn s(self: &Self) -> &KNONVOLATILE_CONTEXT_POINTERS_u2_s`
- `fn s_mut(self: & mut Self) -> & mut KNONVOLATILE_CONTEXT_POINTERS_u2_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KNONVOLATILE_CONTEXT_POINTERS_u2`



## winapi::um::winnt::KNONVOLATILE_CONTEXT_POINTERS_u2_s

*Struct*

**Fields:**
- `Rax: shared::basetsd::PDWORD64`
- `Rcx: shared::basetsd::PDWORD64`
- `Rdx: shared::basetsd::PDWORD64`
- `Rbx: shared::basetsd::PDWORD64`
- `Rsp: shared::basetsd::PDWORD64`
- `Rbp: shared::basetsd::PDWORD64`
- `Rsi: shared::basetsd::PDWORD64`
- `Rdi: shared::basetsd::PDWORD64`
- `R8: shared::basetsd::PDWORD64`
- `R9: shared::basetsd::PDWORD64`
- `R10: shared::basetsd::PDWORD64`
- `R11: shared::basetsd::PDWORD64`
- `R12: shared::basetsd::PDWORD64`
- `R13: shared::basetsd::PDWORD64`
- `R14: shared::basetsd::PDWORD64`
- `R15: shared::basetsd::PDWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KNONVOLATILE_CONTEXT_POINTERS_u2_s`



## winapi::um::winnt::KSPIN_LOCK

*Type Alias*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::KTMOBJECT_CURSOR

*Struct*

**Fields:**
- `LastQuery: shared::guiddef::GUID`
- `ObjectIdCount: shared::minwindef::DWORD`
- `ObjectIds: [shared::guiddef::GUID; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KTMOBJECT_CURSOR`



## winapi::um::winnt::KTMOBJECT_ENLISTMENT

*Constant*: `KTMOBJECT_TYPE`



## winapi::um::winnt::KTMOBJECT_INVALID

*Constant*: `KTMOBJECT_TYPE`



## winapi::um::winnt::KTMOBJECT_RESOURCE_MANAGER

*Constant*: `KTMOBJECT_TYPE`



## winapi::um::winnt::KTMOBJECT_TRANSACTION

*Constant*: `KTMOBJECT_TYPE`



## winapi::um::winnt::KTMOBJECT_TRANSACTION_MANAGER

*Constant*: `KTMOBJECT_TYPE`



## winapi::um::winnt::KTMOBJECT_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::LABEL_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::LANGID

*Type Alias*: `shared::minwindef::WORD`



## winapi::um::winnt::LANGIDFROMLCID

*Function*

```rust
fn LANGIDFROMLCID(lcid: LCID) -> LANGID
```



## winapi::um::winnt::LANG_AFRIKAANS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ALBANIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ALSATIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_AMHARIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ARABIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ARMENIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ASSAMESE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_AZERBAIJANI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_AZERI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_BANGLA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_BASHKIR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_BASQUE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_BELARUSIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_BENGALI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_BOSNIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_BOSNIAN_NEUTRAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_BRETON

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_BULGARIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_CATALAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_CENTRAL_KURDISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_CHEROKEE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_CHINESE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_CHINESE_SIMPLIFIED

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_CHINESE_TRADITIONAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_CORSICAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_CROATIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_CZECH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_DANISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_DARI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_DIVEHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_DUTCH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ENGLISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ESTONIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_FAEROESE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_FARSI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_FILIPINO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_FINNISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_FRENCH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_FRISIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_FULAH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_GALICIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_GEORGIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_GERMAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_GREEK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_GREENLANDIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_GUJARATI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_HAUSA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_HAWAIIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_HEBREW

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_HINDI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_HUNGARIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ICELANDIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_IGBO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_INDONESIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_INUKTITUT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_INVARIANT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_IRISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ITALIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_JAPANESE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_KANNADA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_KASHMIRI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_KAZAK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_KHMER

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_KICHE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_KINYARWANDA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_KONKANI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_KOREAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_KYRGYZ

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_LAO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_LATVIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_LITHUANIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_LOWER_SORBIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_LUXEMBOURGISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MACEDONIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MALAY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MALAYALAM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MALTESE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MANIPURI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MAORI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MAPUDUNGUN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MARATHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MOHAWK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_MONGOLIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_NEPALI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_NEUTRAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_NORWEGIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_OCCITAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ODIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ORIYA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_PASHTO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_PERSIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_POLISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_PORTUGUESE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_PULAR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_PUNJABI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_QUECHUA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ROMANIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ROMANSH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_RUSSIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SAKHA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SAMI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SANSKRIT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SCOTTISH_GAELIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SERBIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SERBIAN_NEUTRAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SINDHI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SINHALESE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SLOVAK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SLOVENIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SOTHO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SPANISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SWAHILI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SWEDISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SYRIAC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_SYSTEM_DEFAULT

*Constant*: `LANGID`



## winapi::um::winnt::LANG_TAJIK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TAMAZIGHT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TAMIL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TATAR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TELUGU

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_THAI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TIBETAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TIGRIGNA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TIGRINYA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TSWANA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TURKISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_TURKMEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_UIGHUR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_UKRAINIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_UPPER_SORBIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_URDU

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_USER_DEFAULT

*Constant*: `LANGID`



## winapi::um::winnt::LANG_UZBEK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_VALENCIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_VIETNAMESE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_WELSH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_WOLOF

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_XHOSA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_YAKUT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_YI

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_YORUBA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LANG_ZULU

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::LATENCY_TIME

*Type Alias*: `u32`



## winapi::um::winnt::LCID

*Type Alias*: `shared::minwindef::DWORD`



## winapi::um::winnt::LDT_ENTRY

*Struct*

**Fields:**
- `LimitLow: shared::minwindef::WORD`
- `BaseLow: shared::minwindef::WORD`
- `HighWord: LDT_ENTRY_HighWord`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDT_ENTRY`



## winapi::um::winnt::LDT_ENTRY_Bits

*Struct*

**Fields:**
- `Bitfield: shared::minwindef::DWORD`

**Methods:**

- `fn BaseMid(self: &Self) -> DWORD`
- `fn set_BaseMid(self: & mut Self, val: DWORD)`
- `fn Type(self: &Self) -> DWORD`
- `fn set_Type(self: & mut Self, val: DWORD)`
- `fn Dpl(self: &Self) -> DWORD`
- `fn set_Dpl(self: & mut Self, val: DWORD)`
- `fn Pres(self: &Self) -> DWORD`
- `fn set_Pres(self: & mut Self, val: DWORD)`
- `fn LimitHi(self: &Self) -> DWORD`
- `fn set_LimitHi(self: & mut Self, val: DWORD)`
- `fn Sys(self: &Self) -> DWORD`
- `fn set_Sys(self: & mut Self, val: DWORD)`
- `fn Reserved_0(self: &Self) -> DWORD`
- `fn set_Reserved_0(self: & mut Self, val: DWORD)`
- `fn Default_Big(self: &Self) -> DWORD`
- `fn set_Default_Big(self: & mut Self, val: DWORD)`
- `fn Granularity(self: &Self) -> DWORD`
- `fn set_Granularity(self: & mut Self, val: DWORD)`
- `fn BaseHi(self: &Self) -> DWORD`
- `fn set_BaseHi(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDT_ENTRY_Bits`



## winapi::um::winnt::LDT_ENTRY_Bytes

*Struct*

**Fields:**
- `BaseMid: shared::minwindef::BYTE`
- `Flags1: shared::minwindef::BYTE`
- `Flags2: shared::minwindef::BYTE`
- `BaseHi: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDT_ENTRY_Bytes`



## winapi::um::winnt::LDT_ENTRY_HighWord

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Bytes(self: &Self) -> &LDT_ENTRY_Bytes`
- `fn Bytes_mut(self: & mut Self) -> & mut LDT_ENTRY_Bytes`
- `fn Bits(self: &Self) -> &LDT_ENTRY_Bits`
- `fn Bits_mut(self: & mut Self) -> & mut LDT_ENTRY_Bits`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDT_ENTRY_HighWord`



## winapi::um::winnt::LIST_ENTRY

*Struct*

**Fields:**
- `Flink: *mut LIST_ENTRY`
- `Blink: *mut LIST_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LIST_ENTRY`



## winapi::um::winnt::LIST_ENTRY32

*Struct*

**Fields:**
- `Flink: shared::minwindef::DWORD`
- `Blink: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LIST_ENTRY32`



## winapi::um::winnt::LIST_ENTRY64

*Struct*

**Fields:**
- `Flink: ULONGLONG`
- `Blink: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LIST_ENTRY64`



## winapi::um::winnt::LOCALE_CUSTOM_DEFAULT

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_CUSTOM_UI_DEFAULT

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_CUSTOM_UNSPECIFIED

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_INVARIANT

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_NAME_MAX_LENGTH

*Constant*: `usize`



## winapi::um::winnt::LOCALE_NEUTRAL

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_SYSTEM_DEFAULT

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_TRANSIENT_KEYBOARD1

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_TRANSIENT_KEYBOARD2

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_TRANSIENT_KEYBOARD3

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_TRANSIENT_KEYBOARD4

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_UNASSIGNED_LCID

*Constant*: `LCID`



## winapi::um::winnt::LOCALE_USER_DEFAULT

*Constant*: `LCID`



## winapi::um::winnt::LOCALSERVICE_LUID

*Constant*: `LUID`



## winapi::um::winnt::LOGICAL_PROCESSOR_RELATIONSHIP

*Type Alias*: `u32`



## winapi::um::winnt::LONG

*Type Alias*: `ctypes::c_long`



## winapi::um::winnt::LONGLONG

*Type Alias*: `ctypes::__int64`



## winapi::um::winnt::LPCCH

*Type Alias*: `*const CHAR`



## winapi::um::winnt::LPCH

*Type Alias*: `*mut CHAR`



## winapi::um::winnt::LPCSTR

*Type Alias*: `*const CHAR`



## winapi::um::winnt::LPCUWCHAR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::LPCUWSTR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::LPCWCH

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::LPCWCHAR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::LPCWSTR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::LPOSVERSIONINFOA

*Type Alias*: `*mut OSVERSIONINFOA`



## winapi::um::winnt::LPOSVERSIONINFOEXA

*Type Alias*: `*mut OSVERSIONINFOEXA`



## winapi::um::winnt::LPOSVERSIONINFOEXW

*Type Alias*: `*mut OSVERSIONINFOEXW`



## winapi::um::winnt::LPOSVERSIONINFOW

*Type Alias*: `*mut OSVERSIONINFOW`



## winapi::um::winnt::LPSECURITY_CAPABILITIES

*Type Alias*: `*mut SECURITY_CAPABILITIES`



## winapi::um::winnt::LPSTR

*Type Alias*: `*mut CHAR`



## winapi::um::winnt::LPUWSTR

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::LPWCH

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::LPWSTR

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::LTP_PC_SMT

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::LT_DONT_CARE

*Constant*: `LATENCY_TIME`



## winapi::um::winnt::LT_LOWEST_LATENCY

*Constant*: `LATENCY_TIME`



## winapi::um::winnt::LUA_TOKEN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::LUID_AND_ATTRIBUTES

*Struct*

**Fields:**
- `Luid: LUID`
- `Attributes: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LUID_AND_ATTRIBUTES`



## winapi::um::winnt::LUID_AND_ATTRIBUTES_ARRAY

*Type Alias*: `LUID_AND_ATTRIBUTES`



## winapi::um::winnt::LastResumePerformance

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::LastSleepTime

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::LastWakeTime

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::LogicalProcessorIdling

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::M128A

*Struct*

**Fields:**
- `Low: ULONGLONG`
- `High: LONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> M128A`



## winapi::um::winnt::MAILSLOT_NO_MESSAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MAILSLOT_WAIT_FOREVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MAKELANGID

*Function*

```rust
fn MAKELANGID(p: shared::minwindef::WORD, s: shared::minwindef::WORD) -> LANGID
```



## winapi::um::winnt::MAKELCID

*Function*

```rust
fn MAKELCID(lgid: LANGID, srtid: shared::minwindef::WORD) -> LCID
```



## winapi::um::winnt::MAKESORTLCID

*Function*

```rust
fn MAKESORTLCID(lgid: LANGID, srtid: shared::minwindef::WORD, ver: shared::minwindef::WORD) -> LCID
```



## winapi::um::winnt::MANDATORY_LEVEL

*Type Alias*: `u32`



## winapi::um::winnt::MANDATORY_LEVEL_TO_MANDATORY_RID

*Function*

```rust
fn MANDATORY_LEVEL_TO_MANDATORY_RID(IL: shared::minwindef::DWORD) -> shared::minwindef::DWORD
```



## winapi::um::winnt::MAXBYTE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::MAXCHAR

*Constant*: `CHAR`



## winapi::um::winnt::MAXDWORD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MAXIMUM_ALLOWED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MAXIMUM_PROCESSORS

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::MAXIMUM_PROC_PER_GROUP

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::MAXIMUM_REPARSE_DATA_BUFFER_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MAXIMUM_SUSPEND_COUNT

*Constant*: `CHAR`



## winapi::um::winnt::MAXIMUM_WAIT_OBJECTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MAXIMUM_XSTATE_FEATURES

*Constant*: `usize`



## winapi::um::winnt::MAXLOGICALLOGNAMESIZE

*Constant*: `usize`



## winapi::um::winnt::MAXLONG

*Constant*: `LONG`



## winapi::um::winnt::MAXLONGLONG

*Constant*: `LONGLONG`



## winapi::um::winnt::MAXSHORT

*Constant*: `SHORT`



## winapi::um::winnt::MAXWORD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::MAX_ACL_REVISION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::MAX_CLASS_NAME

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::MAX_HW_COUNTERS

*Constant*: `usize`



## winapi::um::winnt::MAX_NATURAL_ALIGNMENT

*Constant*: `usize`



## winapi::um::winnt::MAX_PACKAGE_NAME

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::MAX_UCSCHAR

*Constant*: `UCSCHAR`



## winapi::um::winnt::MEMORY_ALLOCATION_ALIGNMENT

*Constant*: `usize`



## winapi::um::winnt::MEMORY_BASIC_INFORMATION

*Struct*

**Fields:**
- `BaseAddress: PVOID`
- `AllocationBase: PVOID`
- `AllocationProtect: shared::minwindef::DWORD`
- `RegionSize: shared::basetsd::SIZE_T`
- `State: shared::minwindef::DWORD`
- `Protect: shared::minwindef::DWORD`
- `Type: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_BASIC_INFORMATION`



## winapi::um::winnt::MEMORY_BASIC_INFORMATION32

*Struct*

**Fields:**
- `BaseAddress: shared::minwindef::DWORD`
- `AllocationBase: shared::minwindef::DWORD`
- `AllocationProtect: shared::minwindef::DWORD`
- `RegionSize: shared::minwindef::DWORD`
- `State: shared::minwindef::DWORD`
- `Protect: shared::minwindef::DWORD`
- `Type: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_BASIC_INFORMATION32`



## winapi::um::winnt::MEMORY_BASIC_INFORMATION64

*Struct*

**Fields:**
- `BaseAddress: ULONGLONG`
- `AllocationBase: ULONGLONG`
- `AllocationProtect: shared::minwindef::DWORD`
- `__alignment1: shared::minwindef::DWORD`
- `RegionSize: ULONGLONG`
- `State: shared::minwindef::DWORD`
- `Protect: shared::minwindef::DWORD`
- `Type: shared::minwindef::DWORD`
- `__alignment2: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_BASIC_INFORMATION64`



## winapi::um::winnt::MEMORY_PARTITION_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEMORY_PARTITION_MODIFY_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEMORY_PARTITION_QUERY_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEMORY_PRIORITY_BELOW_NORMAL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::MEMORY_PRIORITY_LOW

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::MEMORY_PRIORITY_LOWEST

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::MEMORY_PRIORITY_MEDIUM

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::MEMORY_PRIORITY_NORMAL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::MEMORY_PRIORITY_VERY_LOW

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::MEM_4MB_PAGES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_64K_PAGES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_COMMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_DECOMMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_DIFFERENT_IMAGE_BASE_OK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_FREE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_IMAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_LARGE_PAGES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_MAPPED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_PHYSICAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_PRIVATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_RELEASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_RESERVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_RESET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_RESET_UNDO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_ROTATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_TOP_DOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_UNMAP_WITH_TRANSIENT_BOOST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MEM_WRITE_WATCH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MESSAGE_RESOURCE_BLOCK

*Struct*

**Fields:**
- `LowId: shared::minwindef::DWORD`
- `HighId: shared::minwindef::DWORD`
- `OffsetToEntries: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MESSAGE_RESOURCE_BLOCK`



## winapi::um::winnt::MESSAGE_RESOURCE_DATA

*Struct*

**Fields:**
- `NumberOfBlocks: shared::minwindef::DWORD`
- `Blocks: [MESSAGE_RESOURCE_BLOCK; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MESSAGE_RESOURCE_DATA`



## winapi::um::winnt::MESSAGE_RESOURCE_ENTRY

*Struct*

**Fields:**
- `Length: shared::minwindef::WORD`
- `Flags: shared::minwindef::WORD`
- `Text: [shared::minwindef::BYTE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MESSAGE_RESOURCE_ENTRY`



## winapi::um::winnt::MESSAGE_RESOURCE_UNICODE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::MINCHAR

*Constant*: `CHAR`



## winapi::um::winnt::MINLONG

*Constant*: `LONG`



## winapi::um::winnt::MINSHORT

*Constant*: `SHORT`



## winapi::um::winnt::MIN_ACL_REVISION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::MIN_UCSCHAR

*Constant*: `UCSCHAR`



## winapi::um::winnt::MONITOR_DISPLAY_STATE

*Type Alias*: `u32`



## winapi::um::winnt::MS_PPM_SOFTWARE_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MUTANT_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MUTANT_QUERY_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::MandatoryLevelCount

*Constant*: `MANDATORY_LEVEL`



## winapi::um::winnt::MandatoryLevelHigh

*Constant*: `MANDATORY_LEVEL`



## winapi::um::winnt::MandatoryLevelLow

*Constant*: `MANDATORY_LEVEL`



## winapi::um::winnt::MandatoryLevelMedium

*Constant*: `MANDATORY_LEVEL`



## winapi::um::winnt::MandatoryLevelSecureProcess

*Constant*: `MANDATORY_LEVEL`



## winapi::um::winnt::MandatoryLevelSystem

*Constant*: `MANDATORY_LEVEL`



## winapi::um::winnt::MandatoryLevelUntrusted

*Constant*: `MANDATORY_LEVEL`



## winapi::um::winnt::MaxActivationContextInfoClass

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::MaxHardwareCounterType

*Constant*: `HARDWARE_COUNTER_TYPE`



## winapi::um::winnt::MaxJobObjectInfoClass

*Constant*: `JOBOBJECTINFOCLASS`



## winapi::um::winnt::MaxProcessMitigationPolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::MaxTokenInfoClass

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::MonitorCapabilities

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::MonitorInvocation

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::MonitorRequestReasonAcDcDisplayBurst

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonAcDcDisplayBurstSuppressed

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonBatteryCountChange

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonDP

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonFullWake

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonGracePeriod

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonIdleTimeout

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonLid

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonMax

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonNearProximity

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonPdcSignal

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonPnP

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonPoSetSystemState

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonPolicyChange

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonPowerButton

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonRemoteConnection

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonResumePdc

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonResumeS4

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonScMonitorpower

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonScreenOffRequest

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonSessionUnlock

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonSetThreadExecutionState

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonSleepButton

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonSxTransition

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonSystemIdle

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonSystemStateEntered

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonTerminal

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonThermalStandby

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonUnknown

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonUserDisplayBurst

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonUserInput

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestReasonWinrt

*Constant*: `POWER_MONITOR_REQUEST_REASON`



## winapi::um::winnt::MonitorRequestTypeOff

*Constant*: `POWER_MONITOR_REQUEST_TYPE`



## winapi::um::winnt::MonitorRequestTypeOnAndPresent

*Constant*: `POWER_MONITOR_REQUEST_TYPE`



## winapi::um::winnt::MonitorRequestTypeToggleOn

*Constant*: `POWER_MONITOR_REQUEST_TYPE`



## winapi::um::winnt::NATIVE_TYPE_MAX_CB

*Constant*: `ReplacesCorHdrNumericDefines`



## winapi::um::winnt::NETWORKSERVICE_LUID

*Constant*: `LUID`



## winapi::um::winnt::NETWORK_APP_INSTANCE_CSV_FLAGS_VALID_ONLY_IF_CSV_COORDINATOR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::NETWORK_APP_INSTANCE_EA

*Struct*

**Fields:**
- `AppInstanceID: shared::guiddef::GUID`
- `CsvFlags: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NETWORK_APP_INSTANCE_EA`



## winapi::um::winnt::NLS_VALID_LOCALE_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::NON_PAGED_DEBUG_INFO

*Struct*

**Fields:**
- `Signature: shared::minwindef::WORD`
- `Flags: shared::minwindef::WORD`
- `Size: shared::minwindef::DWORD`
- `Machine: shared::minwindef::WORD`
- `Characteristics: shared::minwindef::WORD`
- `TimeDateStamp: shared::minwindef::DWORD`
- `CheckSum: shared::minwindef::DWORD`
- `SizeOfImage: shared::minwindef::DWORD`
- `ImageBase: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NON_PAGED_DEBUG_INFO`



## winapi::um::winnt::NON_PAGED_DEBUG_SIGNATURE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::NOTIFY_USER_POWER_SETTING

*Struct*

**Fields:**
- `Guid: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NOTIFY_USER_POWER_SETTING`



## winapi::um::winnt::NO_PROPAGATE_INHERIT_ACE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::NO_SUBGROUP_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::NPSTR

*Type Alias*: `*mut CHAR`



## winapi::um::winnt::NT_TIB

*Struct*

**Fields:**
- `ExceptionList: *mut EXCEPTION_REGISTRATION_RECORD`
- `StackBase: PVOID`
- `StackLimit: PVOID`
- `SubSystemTib: PVOID`
- `u: NT_TIB_u`
- `ArbitraryUserPointer: PVOID`
- `_Self: *mut NT_TIB`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NT_TIB`



## winapi::um::winnt::NT_TIB32

*Struct*

**Fields:**
- `ExceptionList: shared::minwindef::DWORD`
- `StackBase: shared::minwindef::DWORD`
- `StackLimit: shared::minwindef::DWORD`
- `SubSystemTib: shared::minwindef::DWORD`
- `u: NT_TIB32_u`
- `ArbitraryUserPointer: shared::minwindef::DWORD`
- `Self_: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NT_TIB32`



## winapi::um::winnt::NT_TIB32_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn FiberData(self: &Self) -> &DWORD`
- `fn FiberData_mut(self: & mut Self) -> & mut DWORD`
- `fn Version(self: &Self) -> &DWORD`
- `fn Version_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NT_TIB32_u`



## winapi::um::winnt::NT_TIB64

*Struct*

**Fields:**
- `ExceptionList: shared::basetsd::DWORD64`
- `StackBase: shared::basetsd::DWORD64`
- `StackLimit: shared::basetsd::DWORD64`
- `SubSystemTib: shared::basetsd::DWORD64`
- `u: NT_TIB64_u`
- `ArbitraryUserPointer: shared::basetsd::DWORD64`
- `_Self: shared::basetsd::DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NT_TIB64`



## winapi::um::winnt::NT_TIB64_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn FiberData(self: &Self) -> &DWORD64`
- `fn FiberData_mut(self: & mut Self) -> & mut DWORD64`
- `fn Version(self: &Self) -> &DWORD`
- `fn Version_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NT_TIB64_u`



## winapi::um::winnt::NT_TIB_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn FiberData(self: &Self) -> &PVOID`
- `fn FiberData_mut(self: & mut Self) -> & mut PVOID`
- `fn Version(self: &Self) -> &DWORD`
- `fn Version_mut(self: & mut Self) -> & mut DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NT_TIB_u`



## winapi::um::winnt::NUMA_NODE_RELATIONSHIP

*Struct*

**Fields:**
- `NodeNumber: shared::minwindef::DWORD`
- `Reserved: [shared::minwindef::BYTE; 20]`
- `GroupMask: GROUP_AFFINITY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NUMA_NODE_RELATIONSHIP`



## winapi::um::winnt::NUM_DISCHARGE_POLICIES

*Constant*: `usize`



## winapi::um::winnt::NV_MEMORY_RANGE

*Struct*

**Fields:**
- `BaseAddress: *mut VOID`
- `Length: shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NV_MEMORY_RANGE`



## winapi::um::winnt::NWPSTR

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::N_BTMASK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::N_BTSHFT

*Constant*: `usize`



## winapi::um::winnt::N_TMASK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::N_TMASK1

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::N_TMASK2

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::N_TSHIFT

*Constant*: `usize`



## winapi::um::winnt::NormalError

*Constant*: `SERVICE_ERROR_TYPE`



## winapi::um::winnt::NotifyUserModeLegacyPowerEvent

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::NotifyUserPowerSetting

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::OBJECTID

*Struct*

**Fields:**
- `Lineage: shared::guiddef::GUID`
- `Uniquifier: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECTID`



## winapi::um::winnt::OBJECT_INHERIT_ACE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::OBJECT_TYPE_LIST

*Struct*

**Fields:**
- `Level: shared::minwindef::WORD`
- `Sbz: shared::minwindef::WORD`
- `ObjectType: *mut shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_TYPE_LIST`



## winapi::um::winnt::OSVERSIONINFOA

*Struct*

**Fields:**
- `dwOSVersionInfoSize: shared::minwindef::DWORD`
- `dwMajorVersion: shared::minwindef::DWORD`
- `dwMinorVersion: shared::minwindef::DWORD`
- `dwBuildNumber: shared::minwindef::DWORD`
- `dwPlatformId: shared::minwindef::DWORD`
- `szCSDVersion: [CHAR; 128]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OSVERSIONINFOA`



## winapi::um::winnt::OSVERSIONINFOEXA

*Struct*

**Fields:**
- `dwOSVersionInfoSize: shared::minwindef::DWORD`
- `dwMajorVersion: shared::minwindef::DWORD`
- `dwMinorVersion: shared::minwindef::DWORD`
- `dwBuildNumber: shared::minwindef::DWORD`
- `dwPlatformId: shared::minwindef::DWORD`
- `szCSDVersion: [CHAR; 128]`
- `wServicePackMajor: shared::minwindef::WORD`
- `wServicePackMinor: shared::minwindef::WORD`
- `wSuiteMask: shared::minwindef::WORD`
- `wProductType: shared::minwindef::BYTE`
- `wReserved: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OSVERSIONINFOEXA`



## winapi::um::winnt::OSVERSIONINFOEXW

*Struct*

**Fields:**
- `dwOSVersionInfoSize: shared::minwindef::DWORD`
- `dwMajorVersion: shared::minwindef::DWORD`
- `dwMinorVersion: shared::minwindef::DWORD`
- `dwBuildNumber: shared::minwindef::DWORD`
- `dwPlatformId: shared::minwindef::DWORD`
- `szCSDVersion: [WCHAR; 128]`
- `wServicePackMajor: shared::minwindef::WORD`
- `wServicePackMinor: shared::minwindef::WORD`
- `wSuiteMask: shared::minwindef::WORD`
- `wProductType: shared::minwindef::BYTE`
- `wReserved: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OSVERSIONINFOEXW`



## winapi::um::winnt::OSVERSIONINFOW

*Struct*

**Fields:**
- `dwOSVersionInfoSize: shared::minwindef::DWORD`
- `dwMajorVersion: shared::minwindef::DWORD`
- `dwMinorVersion: shared::minwindef::DWORD`
- `dwBuildNumber: shared::minwindef::DWORD`
- `dwPlatformId: shared::minwindef::DWORD`
- `szCSDVersion: [WCHAR; 128]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OSVERSIONINFOW`



## winapi::um::winnt::OS_DEPLOYEMENT_STATE_VALUES

*Type Alias*: `u32`



## winapi::um::winnt::OS_DEPLOYMENT_COMPACT

*Constant*: `OS_DEPLOYEMENT_STATE_VALUES`



## winapi::um::winnt::OS_DEPLOYMENT_STANDARD

*Constant*: `OS_DEPLOYEMENT_STATE_VALUES`



## winapi::um::winnt::OUT_OF_PROCESS_FUNCTION_TABLE_CALLBACK_EXPORT_NAME

*Constant*: `&'static str`



## winapi::um::winnt::OWNER_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::PACCESS_ALLOWED_ACE

*Type Alias*: `*mut ACCESS_ALLOWED_ACE`



## winapi::um::winnt::PACCESS_ALLOWED_CALLBACK_ACE

*Type Alias*: `*mut ACCESS_ALLOWED_CALLBACK_ACE`



## winapi::um::winnt::PACCESS_ALLOWED_CALLBACK_OBJECT_ACE

*Type Alias*: `*mut ACCESS_ALLOWED_CALLBACK_OBJECT_ACE`



## winapi::um::winnt::PACCESS_ALLOWED_OBJECT_ACE

*Type Alias*: `*mut ACCESS_ALLOWED_OBJECT_ACE`



## winapi::um::winnt::PACCESS_DENIED_ACE

*Type Alias*: `*mut ACCESS_DENIED_ACE`



## winapi::um::winnt::PACCESS_DENIED_CALLBACK_ACE

*Type Alias*: `*mut ACCESS_DENIED_CALLBACK_ACE`



## winapi::um::winnt::PACCESS_DENIED_CALLBACK_OBJECT_ACE

*Type Alias*: `*mut ACCESS_DENIED_CALLBACK_OBJECT_ACE`



## winapi::um::winnt::PACCESS_DENIED_OBJECT_ACE

*Type Alias*: `*mut ACCESS_DENIED_OBJECT_ACE`



## winapi::um::winnt::PACCESS_MASK

*Type Alias*: `*mut ACCESS_MASK`



## winapi::um::winnt::PACCESS_REASONS

*Type Alias*: `*mut ACCESS_REASONS`



## winapi::um::winnt::PACCESS_TOKEN

*Type Alias*: `PVOID`



## winapi::um::winnt::PACE_HEADER

*Type Alias*: `*mut ACE_HEADER`



## winapi::um::winnt::PACKEDEVENTINFO

*Struct*

**Fields:**
- `ulSize: shared::minwindef::DWORD`
- `ulNumEventsForLogFile: shared::minwindef::DWORD`
- `ulOffsets: [shared::minwindef::DWORD; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PACKEDEVENTINFO`



## winapi::um::winnt::PACL

*Type Alias*: `*mut ACL`



## winapi::um::winnt::PACL_REVISION_INFORMATION

*Type Alias*: `*mut ACL_REVISION_INFORMATION`



## winapi::um::winnt::PACL_SIZE_INFORMATION

*Type Alias*: `*mut ACL_SIZE_INFORMATION`



## winapi::um::winnt::PACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION

*Type Alias*: `*mut ACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION`



## winapi::um::winnt::PACTIVATION_CONTEXT_COMPATIBILITY_INFORMATION

*Type Alias*: `*mut ACTIVATION_CONTEXT_COMPATIBILITY_INFORMATION`



## winapi::um::winnt::PACTIVATION_CONTEXT_DETAILED_INFORMATION

*Type Alias*: `*mut ACTIVATION_CONTEXT_DETAILED_INFORMATION`



## winapi::um::winnt::PACTIVATION_CONTEXT_QUERY_INDEX

*Type Alias*: `*mut ACTIVATION_CONTEXT_QUERY_INDEX`



## winapi::um::winnt::PACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION

*Type Alias*: `*mut ACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION`



## winapi::um::winnt::PADMINISTRATOR_POWER_POLICY

*Type Alias*: `*mut ADMINISTRATOR_POWER_POLICY`



## winapi::um::winnt::PAGE_ENCLAVE_DECOMMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_ENCLAVE_THREAD_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_ENCLAVE_UNVALIDATED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_EXECUTE_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_EXECUTE_READWRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_EXECUTE_WRITECOPY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_GUARD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_NOACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_NOCACHE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_READONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_READWRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_REVERT_TO_FILE_MAP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_TARGETS_INVALID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_TARGETS_NO_UPDATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_WRITECOMBINE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAGE_WRITECOPY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PAPCFUNC

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PAPPLICATIONLAUNCH_SETTING_VALUE

*Type Alias*: `*mut APPLICATIONLAUNCH_SETTING_VALUE`



## winapi::um::winnt::PASSEMBLY_DLL_REDIRECTION_DETAILED_INFORMATION

*Type Alias*: `PASSEMBLY_FILE_DETAILED_INFORMATION`



## winapi::um::winnt::PASSEMBLY_FILE_DETAILED_INFORMATION

*Type Alias*: `*mut ASSEMBLY_FILE_DETAILED_INFORMATION`



## winapi::um::winnt::PBATTERY_REPORTING_SCALE

*Type Alias*: `*mut BATTERY_REPORTING_SCALE`



## winapi::um::winnt::PBOOLEAN

*Type Alias*: `*mut BOOLEAN`



## winapi::um::winnt::PCACHE_DESCRIPTOR

*Type Alias*: `*mut CACHE_DESCRIPTOR`



## winapi::um::winnt::PCACHE_RELATIONSHIP

*Type Alias*: `*mut CACHE_RELATIONSHIP`



## winapi::um::winnt::PCACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION

*Type Alias*: `*const ACTIVATION_CONTEXT_ASSEMBLY_DETAILED_INFORMATION`



## winapi::um::winnt::PCACTIVATION_CONTEXT_COMPATIBILITY_INFORMATION

*Type Alias*: `*const ACTIVATION_CONTEXT_COMPATIBILITY_INFORMATION`



## winapi::um::winnt::PCACTIVATION_CONTEXT_DETAILED_INFORMATION

*Type Alias*: `*const ACTIVATION_CONTEXT_DETAILED_INFORMATION`



## winapi::um::winnt::PCACTIVATION_CONTEXT_QUERY_INDEX

*Type Alias*: `*const ACTIVATION_CONTEXT_QUERY_INDEX`



## winapi::um::winnt::PCACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION

*Type Alias*: `*const ACTIVATION_CONTEXT_RUN_LEVEL_INFORMATION`



## winapi::um::winnt::PCASSEMBLY_DLL_REDIRECTION_DETAILED_INFORMATION

*Type Alias*: `PCASSEMBLY_FILE_DETAILED_INFORMATION`



## winapi::um::winnt::PCASSEMBLY_FILE_DETAILED_INFORMATION

*Type Alias*: `*const ASSEMBLY_FILE_DETAILED_INFORMATION`



## winapi::um::winnt::PCCH

*Type Alias*: `*const CHAR`



## winapi::um::winnt::PCCOMPATIBILITY_CONTEXT_ELEMENT

*Type Alias*: `*const COMPATIBILITY_CONTEXT_ELEMENT`



## winapi::um::winnt::PCFG_CALL_TARGET_INFO

*Type Alias*: `*mut CFG_CALL_TARGET_INFO`



## winapi::um::winnt::PCH

*Type Alias*: `*mut CHAR`



## winapi::um::winnt::PCHAR

*Type Alias*: `*mut CHAR`



## winapi::um::winnt::PCIMAGE_DELAYLOAD_DESCRIPTOR

*Type Alias*: `*const IMAGE_DELAYLOAD_DESCRIPTOR`



## winapi::um::winnt::PCLAIMS_BLOB

*Type Alias*: `PVOID`



## winapi::um::winnt::PCLAIM_SECURITY_ATTRIBUTES_INFORMATION

*Type Alias*: `*mut CLAIM_SECURITY_ATTRIBUTES_INFORMATION`



## winapi::um::winnt::PCLAIM_SECURITY_ATTRIBUTE_FQBN_VALUE

*Type Alias*: `*mut CLAIM_SECURITY_ATTRIBUTE_FQBN_VALUE`



## winapi::um::winnt::PCLAIM_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE

*Type Alias*: `*mut CLAIM_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`



## winapi::um::winnt::PCLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1

*Type Alias*: `*mut CLAIM_SECURITY_ATTRIBUTE_RELATIVE_V1`



## winapi::um::winnt::PCLAIM_SECURITY_ATTRIBUTE_V1

*Type Alias*: `*mut CLAIM_SECURITY_ATTRIBUTE_V1`



## winapi::um::winnt::PCM_POWER_DATA

*Type Alias*: `*mut CM_POWER_DATA`



## winapi::um::winnt::PCNZCH

*Type Alias*: `*const CHAR`



## winapi::um::winnt::PCNZWCH

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::PCOMPARTMENT_ID

*Type Alias*: `*mut COMPARTMENT_ID`



## winapi::um::winnt::PCOMPATIBILITY_CONTEXT_ELEMENT

*Type Alias*: `*mut COMPATIBILITY_CONTEXT_ELEMENT`



## winapi::um::winnt::PCONTEXT

*Type Alias*: `*mut CONTEXT`



## winapi::um::winnt::PCPU_SET_INFORMATION_TYPE

*Type Alias*: `*mut CPU_SET_INFORMATION_TYPE`



## winapi::um::winnt::PCSTR

*Type Alias*: `*const CHAR`



## winapi::um::winnt::PCUCSCHAR

*Type Alias*: `*const UCSCHAR`



## winapi::um::winnt::PCUCSSTR

*Type Alias*: `*const UCSCHAR`



## winapi::um::winnt::PCUNZWCH

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::PCUUCSCHAR

*Type Alias*: `*const UCSCHAR`



## winapi::um::winnt::PCUUCSSTR

*Type Alias*: `*const UCSCHAR`



## winapi::um::winnt::PCUWCHAR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::PCUWSTR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::PCUZZWSTR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::PCWCH

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::PCWCHAR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::PCWSTR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::PCZPCSTR

*Type Alias*: `*const PCSTR`



## winapi::um::winnt::PCZPCWSTR

*Type Alias*: `*const PCWSTR`



## winapi::um::winnt::PCZPSTR

*Type Alias*: `*const PSTR`



## winapi::um::winnt::PCZPWSTR

*Type Alias*: `*const PWSTR`



## winapi::um::winnt::PCZZSTR

*Type Alias*: `*const CHAR`



## winapi::um::winnt::PCZZWSTR

*Type Alias*: `*const WCHAR`



## winapi::um::winnt::PDCAP_D0_SUPPORTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PDCAP_D1_SUPPORTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PDCAP_D2_SUPPORTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PDCAP_D3_SUPPORTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PDCAP_WAKE_FROM_D0_SUPPORTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PDCAP_WAKE_FROM_D1_SUPPORTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PDCAP_WAKE_FROM_D2_SUPPORTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PDCAP_WAKE_FROM_D3_SUPPORTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PDCAP_WARM_EJECT_SUPPORTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PDEVICE_POWER_STATE

*Type Alias*: `*mut DEVICE_POWER_STATE`



## winapi::um::winnt::PDISPATCHER_CONTEXT

*Type Alias*: `*mut DISPATCHER_CONTEXT`



## winapi::um::winnt::PDWORDLONG

*Type Alias*: `*mut DWORDLONG`



## winapi::um::winnt::PENCLAVE_CREATE_INFO_SGX

*Type Alias*: `*mut ENCLAVE_CREATE_INFO_SGX`



## winapi::um::winnt::PENCLAVE_INIT_INFO_SGX

*Type Alias*: `*mut ENCLAVE_INIT_INFO_SGX`



## winapi::um::winnt::PENLISTMENT_BASIC_INFORMATION

*Type Alias*: `*mut ENLISTMENT_BASIC_INFORMATION`



## winapi::um::winnt::PENLISTMENT_CRM_INFORMATION

*Type Alias*: `*mut ENLISTMENT_CRM_INFORMATION`



## winapi::um::winnt::PERFORMANCE_DATA

*Struct*

**Fields:**
- `Size: shared::minwindef::WORD`
- `Version: shared::minwindef::BYTE`
- `HwCountersCount: shared::minwindef::BYTE`
- `ContextSwitchCount: shared::minwindef::DWORD`
- `WaitReasonBitMap: shared::basetsd::DWORD64`
- `CycleTime: shared::basetsd::DWORD64`
- `RetryCount: shared::minwindef::DWORD`
- `Reserved: shared::minwindef::DWORD`
- `HwCounters: [HARDWARE_COUNTER_DATA; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PERFORMANCE_DATA`



## winapi::um::winnt::PERFORMANCE_DATA_VERSION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::PERFSTATE_POLICY_CHANGE_DECREASE_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PERFSTATE_POLICY_CHANGE_IDEAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PERFSTATE_POLICY_CHANGE_IDEAL_AGGRESSIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PERFSTATE_POLICY_CHANGE_INCREASE_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PERFSTATE_POLICY_CHANGE_ROCKET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PERFSTATE_POLICY_CHANGE_SINGLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PEVENTLOGRECORD

*Type Alias*: `*mut EVENTLOGRECORD`



## winapi::um::winnt::PEVENTSFORLOGFILE

*Type Alias*: `*mut EVENTSFORLOGFILE`



## winapi::um::winnt::PEXCEPTION_FILTER

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PEXCEPTION_POINTERS

*Type Alias*: `*mut EXCEPTION_POINTERS`



## winapi::um::winnt::PEXCEPTION_RECORD

*Type Alias*: `*mut EXCEPTION_RECORD`



## winapi::um::winnt::PEXCEPTION_RECORD32

*Type Alias*: `*mut EXCEPTION_RECORD32`



## winapi::um::winnt::PEXCEPTION_RECORD64

*Type Alias*: `*mut EXCEPTION_RECORD64`



## winapi::um::winnt::PEXCEPTION_REGISTRATION_RECORD

*Type Alias*: `*mut EXCEPTION_REGISTRATION_RECORD`



## winapi::um::winnt::PEXCEPTION_ROUTINE

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PEXECUTION_STATE

*Type Alias*: `*mut shared::minwindef::DWORD`



## winapi::um::winnt::PFILE_ID_128

*Type Alias*: `*mut FILE_ID_128`



## winapi::um::winnt::PFILE_SEGMENT_ELEMENT

*Type Alias*: `*mut FILE_SEGMENT_ELEMENT`



## winapi::um::winnt::PFIRMWARE_TYPE

*Type Alias*: `*mut FIRMWARE_TYPE`



## winapi::um::winnt::PFLOAT128

*Type Alias*: `*mut FLOAT128`



## winapi::um::winnt::PFLS_CALLBACK_FUNCTION

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PFPO_DATA

*Type Alias*: `*mut FPO_DATA`



## winapi::um::winnt::PF_3DNOW_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ALPHA_BYTE_INSTRUCTIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ARM_64BIT_LOADSTORE_ATOMIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ARM_DIVIDE_INSTRUCTION_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ARM_EXTERNAL_CACHE_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ARM_FMAC_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ARM_NEON_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ARM_V8_CRC32_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ARM_V8_CRYPTO_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ARM_V8_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_ARM_VFP_32_REGISTERS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_CHANNELS_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_COMPARE64_EXCHANGE128

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_COMPARE_EXCHANGE128

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_COMPARE_EXCHANGE_DOUBLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_FASTFAIL_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_FLOATING_POINT_EMULATED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_FLOATING_POINT_PRECISION_ERRATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_MMX_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_NX_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_PAE_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_PPC_MOVEMEM_64BIT_OK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_RDRAND_INSTRUCTION_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_RDTSCP_INSTRUCTION_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_RDTSC_INSTRUCTION_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_RDWRFSGSBASE_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_SECOND_LEVEL_ADDRESS_TRANSLATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_SSE3_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_SSE_DAZ_MODE_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_VIRT_FIRMWARE_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_XMMI64_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_XMMI_INSTRUCTIONS_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PF_XSAVE_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PGENERIC_MAPPING

*Type Alias*: `*mut GENERIC_MAPPING`



## winapi::um::winnt::PGET_RUNTIME_FUNCTION_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PGROUP_AFFINITY

*Type Alias*: `*mut GROUP_AFFINITY`



## winapi::um::winnt::PGROUP_RELATIONSHIP

*Type Alias*: `*mut GROUP_RELATIONSHIP`



## winapi::um::winnt::PHANDLE

*Type Alias*: `*mut HANDLE`



## winapi::um::winnt::PHARDWARE_COUNTER_DATA

*Type Alias*: `*mut HARDWARE_COUNTER_DATA`



## winapi::um::winnt::PHARDWARE_COUNTER_TYPE

*Type Alias*: `*mut HARDWARE_COUNTER_TYPE`



## winapi::um::winnt::PHEAP_OPTIMIZE_RESOURCES_INFORMATION

*Type Alias*: `*mut HEAP_OPTIMIZE_RESOURCES_INFORMATION`



## winapi::um::winnt::PHIBERFILE_BUCKET

*Type Alias*: `*mut HIBERFILE_BUCKET`



## winapi::um::winnt::PIMAGE_ALPHA64_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `*mut IMAGE_ALPHA64_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::PIMAGE_ALPHA_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `*mut IMAGE_ALPHA_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::PIMAGE_ARCHITECTURE_ENTRY

*Type Alias*: `*mut IMAGE_ARCHITECTURE_ENTRY`



## winapi::um::winnt::PIMAGE_ARCHITECTURE_HEADER

*Type Alias*: `*mut IMAGE_ARCHITECTURE_HEADER`



## winapi::um::winnt::PIMAGE_ARCHIVE_MEMBER_HEADER

*Type Alias*: `*mut IMAGE_ARCHIVE_MEMBER_HEADER`



## winapi::um::winnt::PIMAGE_ARM64_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `*mut IMAGE_ARM64_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::PIMAGE_ARM_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `*mut IMAGE_ARM_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::PIMAGE_AUX_SYMBOL

*Type Alias*: `*mut IMAGE_AUX_SYMBOL`



## winapi::um::winnt::PIMAGE_AUX_SYMBOL_EX

*Type Alias*: `*mut IMAGE_AUX_SYMBOL_EX`



## winapi::um::winnt::PIMAGE_AUX_SYMBOL_TOKEN_DEF

*Type Alias*: `*mut IMAGE_AUX_SYMBOL_TOKEN_DEF`



## winapi::um::winnt::PIMAGE_BASE_RELOCATION

*Type Alias*: `*mut IMAGE_BASE_RELOCATION`



## winapi::um::winnt::PIMAGE_BOUND_FORWARDER_REF

*Type Alias*: `*mut IMAGE_BOUND_FORWARDER_REF`



## winapi::um::winnt::PIMAGE_BOUND_IMPORT_DESCRIPTOR

*Type Alias*: `*mut IMAGE_BOUND_IMPORT_DESCRIPTOR`



## winapi::um::winnt::PIMAGE_CE_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `*mut IMAGE_CE_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::PIMAGE_COFF_SYMBOLS_HEADER

*Type Alias*: `*mut IMAGE_COFF_SYMBOLS_HEADER`



## winapi::um::winnt::PIMAGE_COR20_HEADER

*Type Alias*: `*mut IMAGE_COR20_HEADER`



## winapi::um::winnt::PIMAGE_DATA_DIRECTORY

*Type Alias*: `*mut IMAGE_DATA_DIRECTORY`



## winapi::um::winnt::PIMAGE_DEBUG_DIRECTORY

*Type Alias*: `*mut IMAGE_DEBUG_DIRECTORY`



## winapi::um::winnt::PIMAGE_DEBUG_MISC

*Type Alias*: `*mut IMAGE_DEBUG_MISC`



## winapi::um::winnt::PIMAGE_DELAYLOAD_DESCRIPTOR

*Type Alias*: `*mut IMAGE_DELAYLOAD_DESCRIPTOR`



## winapi::um::winnt::PIMAGE_DOS_HEADER

*Type Alias*: `*mut IMAGE_DOS_HEADER`



## winapi::um::winnt::PIMAGE_DYNAMIC_RELOCATION

*Type Alias*: `PIMAGE_DYNAMIC_RELOCATION64`



## winapi::um::winnt::PIMAGE_DYNAMIC_RELOCATION32

*Type Alias*: `*mut IMAGE_DYNAMIC_RELOCATION32`



## winapi::um::winnt::PIMAGE_DYNAMIC_RELOCATION32_V2

*Type Alias*: `*mut IMAGE_DYNAMIC_RELOCATION32_V2`



## winapi::um::winnt::PIMAGE_DYNAMIC_RELOCATION64

*Type Alias*: `*mut IMAGE_DYNAMIC_RELOCATION64`



## winapi::um::winnt::PIMAGE_DYNAMIC_RELOCATION64_V2

*Type Alias*: `*mut IMAGE_DYNAMIC_RELOCATION64_V2`



## winapi::um::winnt::PIMAGE_DYNAMIC_RELOCATION_TABLE

*Type Alias*: `*mut IMAGE_DYNAMIC_RELOCATION_TABLE`



## winapi::um::winnt::PIMAGE_DYNAMIC_RELOCATION_V2

*Type Alias*: `PIMAGE_DYNAMIC_RELOCATION64_V2`



## winapi::um::winnt::PIMAGE_EPILOGUE_DYNAMIC_RELOCATION_HEADER

*Type Alias*: `*mut IMAGE_EPILOGUE_DYNAMIC_RELOCATION_HEADER`



## winapi::um::winnt::PIMAGE_EXPORT_DIRECTORY

*Type Alias*: `*mut IMAGE_EXPORT_DIRECTORY`



## winapi::um::winnt::PIMAGE_FILE_HEADER

*Type Alias*: `*mut IMAGE_FILE_HEADER`



## winapi::um::winnt::PIMAGE_FUNCTION_ENTRY

*Type Alias*: `*mut IMAGE_FUNCTION_ENTRY`



## winapi::um::winnt::PIMAGE_FUNCTION_ENTRY64

*Type Alias*: `*mut IMAGE_FUNCTION_ENTRY64`



## winapi::um::winnt::PIMAGE_HOT_PATCH_BASE

*Type Alias*: `*mut IMAGE_HOT_PATCH_BASE`



## winapi::um::winnt::PIMAGE_HOT_PATCH_HASHES

*Type Alias*: `*mut IMAGE_HOT_PATCH_HASHES`



## winapi::um::winnt::PIMAGE_HOT_PATCH_INFO

*Type Alias*: `*mut IMAGE_HOT_PATCH_INFO`



## winapi::um::winnt::PIMAGE_IA64_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `_PIMAGE_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::PIMAGE_IMPORT_BY_NAME

*Type Alias*: `*mut IMAGE_IMPORT_BY_NAME`



## winapi::um::winnt::PIMAGE_IMPORT_DESCRIPTOR

*Type Alias*: `*mut IMAGE_IMPORT_DESCRIPTOR`



## winapi::um::winnt::PIMAGE_LINENUMBER

*Type Alias*: `*mut IMAGE_LINENUMBER`



## winapi::um::winnt::PIMAGE_LOAD_CONFIG_CODE_INTEGRITY

*Type Alias*: `*mut IMAGE_LOAD_CONFIG_CODE_INTEGRITY`



## winapi::um::winnt::PIMAGE_LOAD_CONFIG_DIRECTORY

*Type Alias*: `PIMAGE_LOAD_CONFIG_DIRECTORY64`



## winapi::um::winnt::PIMAGE_LOAD_CONFIG_DIRECTORY32

*Type Alias*: `*mut IMAGE_LOAD_CONFIG_DIRECTORY32`



## winapi::um::winnt::PIMAGE_LOAD_CONFIG_DIRECTORY64

*Type Alias*: `*mut IMAGE_LOAD_CONFIG_DIRECTORY64`



## winapi::um::winnt::PIMAGE_NT_HEADERS

*Type Alias*: `PIMAGE_NT_HEADERS64`



## winapi::um::winnt::PIMAGE_NT_HEADERS32

*Type Alias*: `*mut IMAGE_NT_HEADERS32`



## winapi::um::winnt::PIMAGE_NT_HEADERS64

*Type Alias*: `*mut IMAGE_NT_HEADERS64`



## winapi::um::winnt::PIMAGE_OPTIONAL_HEADER

*Type Alias*: `PIMAGE_OPTIONAL_HEADER64`



## winapi::um::winnt::PIMAGE_OPTIONAL_HEADER32

*Type Alias*: `*mut IMAGE_OPTIONAL_HEADER32`



## winapi::um::winnt::PIMAGE_OPTIONAL_HEADER64

*Type Alias*: `*mut IMAGE_OPTIONAL_HEADER64`



## winapi::um::winnt::PIMAGE_OS2_HEADER

*Type Alias*: `*mut IMAGE_OS2_HEADER`



## winapi::um::winnt::PIMAGE_PROLOGUE_DYNAMIC_RELOCATION_HEADER

*Type Alias*: `*mut IMAGE_PROLOGUE_DYNAMIC_RELOCATION_HEADER`



## winapi::um::winnt::PIMAGE_RELOCATION

*Type Alias*: `*mut IMAGE_RELOCATION`



## winapi::um::winnt::PIMAGE_RESOURCE_DATA_ENTRY

*Type Alias*: `*mut IMAGE_RESOURCE_DATA_ENTRY`



## winapi::um::winnt::PIMAGE_RESOURCE_DIRECTORY

*Type Alias*: `*mut IMAGE_RESOURCE_DIRECTORY`



## winapi::um::winnt::PIMAGE_RESOURCE_DIRECTORY_ENTRY

*Type Alias*: `*mut IMAGE_RESOURCE_DIRECTORY_ENTRY`



## winapi::um::winnt::PIMAGE_RESOURCE_DIRECTORY_STRING

*Type Alias*: `*mut IMAGE_RESOURCE_DIRECTORY_STRING`



## winapi::um::winnt::PIMAGE_RESOURCE_DIR_STRING_U

*Type Alias*: `*mut IMAGE_RESOURCE_DIR_STRING_U`



## winapi::um::winnt::PIMAGE_ROM_HEADERS

*Type Alias*: `*mut IMAGE_ROM_HEADERS`



## winapi::um::winnt::PIMAGE_ROM_OPTIONAL_HEADER

*Type Alias*: `*mut IMAGE_ROM_OPTIONAL_HEADER`



## winapi::um::winnt::PIMAGE_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `_PIMAGE_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::PIMAGE_SECTION_HEADER

*Type Alias*: `*mut IMAGE_SECTION_HEADER`



## winapi::um::winnt::PIMAGE_SEPARATE_DEBUG_HEADER

*Type Alias*: `*mut IMAGE_SEPARATE_DEBUG_HEADER`



## winapi::um::winnt::PIMAGE_SYMBOL

*Type Alias*: `*mut IMAGE_SYMBOL`



## winapi::um::winnt::PIMAGE_SYMBOL_EX

*Type Alias*: `*mut IMAGE_SYMBOL_EX`



## winapi::um::winnt::PIMAGE_THUNK_DATA

*Type Alias*: `PIMAGE_THUNK_DATA64`



## winapi::um::winnt::PIMAGE_THUNK_DATA32

*Type Alias*: `*mut IMAGE_THUNK_DATA32`



## winapi::um::winnt::PIMAGE_THUNK_DATA64

*Type Alias*: `*mut IMAGE_THUNK_DATA64`



## winapi::um::winnt::PIMAGE_TLS_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PIMAGE_TLS_DIRECTORY

*Type Alias*: `PIMAGE_TLS_DIRECTORY64`



## winapi::um::winnt::PIMAGE_TLS_DIRECTORY32

*Type Alias*: `*mut IMAGE_TLS_DIRECTORY32`



## winapi::um::winnt::PIMAGE_TLS_DIRECTORY64

*Type Alias*: `*mut IMAGE_TLS_DIRECTORY64`



## winapi::um::winnt::PIMAGE_VXD_HEADER

*Type Alias*: `*mut IMAGE_VXD_HEADER`



## winapi::um::winnt::PIO_COUNTERS

*Type Alias*: `*mut IO_COUNTERS`



## winapi::um::winnt::PISECURITY_DESCRIPTOR

*Type Alias*: `*mut SECURITY_DESCRIPTOR`



## winapi::um::winnt::PISECURITY_DESCRIPTOR_RELATIVE

*Type Alias*: `*mut SECURITY_DESCRIPTOR_RELATIVE`



## winapi::um::winnt::PISID

*Type Alias*: `*mut SID`



## winapi::um::winnt::PJOBOBJECT_ASSOCIATE_COMPLETION_PORT

*Type Alias*: `*mut JOBOBJECT_ASSOCIATE_COMPLETION_PORT`



## winapi::um::winnt::PJOBOBJECT_BASIC_ACCOUNTING_INFORMATION

*Type Alias*: `*mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION

*Type Alias*: `*mut JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_BASIC_LIMIT_INFORMATION

*Type Alias*: `*mut JOBOBJECT_BASIC_LIMIT_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_BASIC_PROCESS_ID_LIST

*Type Alias*: `*mut JOBOBJECT_BASIC_PROCESS_ID_LIST`



## winapi::um::winnt::PJOBOBJECT_BASIC_UI_RESTRICTIONS

*Type Alias*: `*mut JOBOBJECT_BASIC_UI_RESTRICTIONS`



## winapi::um::winnt::PJOBOBJECT_CPU_RATE_CONTROL_INFORMATION

*Type Alias*: `*mut JOBOBJECT_CPU_RATE_CONTROL_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_END_OF_JOB_TIME_INFORMATION

*Type Alias*: `*mut JOBOBJECT_END_OF_JOB_TIME_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_EXTENDED_LIMIT_INFORMATION

*Type Alias*: `*mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_IO_ATTRIBUTION_INFORMATION

*Type Alias*: `*mut JOBOBJECT_IO_ATTRIBUTION_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_IO_ATTRIBUTION_STATS

*Type Alias*: `*mut JOBOBJECT_IO_ATTRIBUTION_STATS`



## winapi::um::winnt::PJOBOBJECT_JOBSET_INFORMATION

*Type Alias*: `*mut JOBOBJECT_JOBSET_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_LIMIT_VIOLATION_INFORMATION

*Type Alias*: `*mut JOBOBJECT_LIMIT_VIOLATION_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_NOTIFICATION_LIMIT_INFORMATION

*Type Alias*: `*mut JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION`



## winapi::um::winnt::PJOBOBJECT_RATE_CONTROL_TOLERANCE

*Type Alias*: `*mut JOBOBJECT_RATE_CONTROL_TOLERANCE`



## winapi::um::winnt::PJOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL

*Type Alias*: `*mut JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`



## winapi::um::winnt::PJOBOBJECT_SECURITY_LIMIT_INFORMATION

*Type Alias*: `*mut JOBOBJECT_SECURITY_LIMIT_INFORMATION`



## winapi::um::winnt::PJOB_SET_ARRAY

*Type Alias*: `*mut JOB_SET_ARRAY`



## winapi::um::winnt::PKNONVOLATILE_CONTEXT_POINTERS

*Type Alias*: `*mut KNONVOLATILE_CONTEXT_POINTERS`



## winapi::um::winnt::PKSPIN_LOCK

*Type Alias*: `*mut KSPIN_LOCK`



## winapi::um::winnt::PKTMOBJECT_CURSOR

*Type Alias*: `*mut KTMOBJECT_CURSOR`



## winapi::um::winnt::PKTMOBJECT_TYPE

*Type Alias*: `*mut KTMOBJECT_TYPE`



## winapi::um::winnt::PLARGE_INTEGER

*Type Alias*: `*mut LARGE_INTEGER`



## winapi::um::winnt::PLCID

*Type Alias*: `shared::minwindef::PDWORD`



## winapi::um::winnt::PLDT_ENTRY

*Type Alias*: `*mut LDT_ENTRY`



## winapi::um::winnt::PLIST_ENTRY

*Type Alias*: `*mut LIST_ENTRY`



## winapi::um::winnt::PLIST_ENTRY32

*Type Alias*: `*mut LIST_ENTRY32`



## winapi::um::winnt::PLIST_ENTRY64

*Type Alias*: `*mut LIST_ENTRY64`



## winapi::um::winnt::PLONG

*Type Alias*: `*mut LONG`



## winapi::um::winnt::PLONGLONG

*Type Alias*: `*mut LONGLONG`



## winapi::um::winnt::PLUID

*Type Alias*: `*mut LUID`



## winapi::um::winnt::PLUID_AND_ATTRIBUTES

*Type Alias*: `*mut LUID_AND_ATTRIBUTES`



## winapi::um::winnt::PLUID_AND_ATTRIBUTES_ARRAY

*Type Alias*: `*mut LUID_AND_ATTRIBUTES`



## winapi::um::winnt::PM128A

*Type Alias*: `*mut M128A`



## winapi::um::winnt::PMANDATORY_LEVEL

*Type Alias*: `*mut MANDATORY_LEVEL`



## winapi::um::winnt::PMCCounter

*Constant*: `HARDWARE_COUNTER_TYPE`



## winapi::um::winnt::PMEMORY_BASIC_INFORMATION

*Type Alias*: `*mut MEMORY_BASIC_INFORMATION`



## winapi::um::winnt::PMEMORY_BASIC_INFORMATION32

*Type Alias*: `*mut MEMORY_BASIC_INFORMATION32`



## winapi::um::winnt::PMEMORY_BASIC_INFORMATION64

*Type Alias*: `*mut MEMORY_BASIC_INFORMATION64`



## winapi::um::winnt::PMESSAGE_RESOURCE_BLOCK

*Type Alias*: `*mut MESSAGE_RESOURCE_BLOCK`



## winapi::um::winnt::PMESSAGE_RESOURCE_DATA

*Type Alias*: `*mut MESSAGE_RESOURCE_DATA`



## winapi::um::winnt::PMESSAGE_RESOURCE_ENTRY

*Type Alias*: `*mut MESSAGE_RESOURCE_ENTRY`



## winapi::um::winnt::PMONITOR_DISPLAY_STATE

*Type Alias*: `*mut MONITOR_DISPLAY_STATE`



## winapi::um::winnt::PNETWORK_APP_INSTANCE_EA

*Type Alias*: `*mut NETWORK_APP_INSTANCE_EA`



## winapi::um::winnt::PNON_PAGED_DEBUG_INFO

*Type Alias*: `*mut NON_PAGED_DEBUG_INFO`



## winapi::um::winnt::PNOTIFY_USER_POWER_SETTING

*Type Alias*: `*mut NOTIFY_USER_POWER_SETTING`



## winapi::um::winnt::PNT_TIB

*Type Alias*: `*mut NT_TIB`



## winapi::um::winnt::PNT_TIB32

*Type Alias*: `*mut NT_TIB32`



## winapi::um::winnt::PNT_TIB64

*Type Alias*: `*mut NT_TIB64`



## winapi::um::winnt::PNUMA_NODE_RELATIONSHIP

*Type Alias*: `*mut NUMA_NODE_RELATIONSHIP`



## winapi::um::winnt::PNV_MEMORY_RANGE

*Type Alias*: `*mut NV_MEMORY_RANGE`



## winapi::um::winnt::PNZCH

*Type Alias*: `*mut CHAR`



## winapi::um::winnt::PNZWCH

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::POBJECT_TYPE_LIST

*Type Alias*: `*mut OBJECT_TYPE_LIST`



## winapi::um::winnt::POLICY_AUDIT_SUBCATEGORY_COUNT

*Constant*: `usize`



## winapi::um::winnt::POSVERSIONINFOA

*Type Alias*: `*mut OSVERSIONINFOA`



## winapi::um::winnt::POSVERSIONINFOEXA

*Type Alias*: `*mut OSVERSIONINFOEXA`



## winapi::um::winnt::POSVERSIONINFOEXW

*Type Alias*: `*mut OSVERSIONINFOEXW`



## winapi::um::winnt::POSVERSIONINFOW

*Type Alias*: `*mut OSVERSIONINFOW`



## winapi::um::winnt::POUT_OF_PROCESS_FUNCTION_TABLE_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::POWERBUTTON_ACTION_INDEX_HIBERNATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWERBUTTON_ACTION_INDEX_NOTHING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWERBUTTON_ACTION_INDEX_SHUTDOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWERBUTTON_ACTION_INDEX_SLEEP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWERBUTTON_ACTION_INDEX_TURN_OFF_THE_DISPLAY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWERBUTTON_ACTION_VALUE_HIBERNATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWERBUTTON_ACTION_VALUE_NOTHING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWERBUTTON_ACTION_VALUE_SHUTDOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWERBUTTON_ACTION_VALUE_SLEEP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWERBUTTON_ACTION_VALUE_TURN_OFF_THE_DISPLAY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION

*Type Alias*: `u32`



## winapi::um::winnt::POWER_ACTION_CRITICAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_DISABLE_WAKES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_DOZE_TO_HIBERNATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_HIBERBOOT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_LIGHTEST_FIRST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_LOCK_CONSOLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_OVERRIDE_APPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_POLICY

*Struct*

**Fields:**
- `Action: POWER_ACTION`
- `Flags: shared::minwindef::DWORD`
- `EventCode: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_ACTION_POLICY`



## winapi::um::winnt::POWER_ACTION_PSEUDO_TRANSITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_QUERY_ALLOWED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_UI_ALLOWED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_ACTION_USER_NOTIFY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_CONNECTIVITY_IN_STANDBY_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_CONNECTIVITY_IN_STANDBY_DISABLED_LID_CLOSE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_CONNECTIVITY_IN_STANDBY_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_DEVICE_IDLE_POLICY_CONSERVATIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_DEVICE_IDLE_POLICY_PERFORMANCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_DISCONNECTED_STANDBY_MODE_AGGRESSIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_DISCONNECTED_STANDBY_MODE_NORMAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_FORCE_TRIGGER_RESET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_IDLE_RESILIENCY

*Struct*

**Fields:**
- `CoalescingTimeout: shared::minwindef::DWORD`
- `IdleResiliencyPeriod: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_IDLE_RESILIENCY`



## winapi::um::winnt::POWER_INFORMATION_LEVEL

*Type Alias*: `u32`



## winapi::um::winnt::POWER_LEVEL_USER_NOTIFY_EXEC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_LEVEL_USER_NOTIFY_SOUND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_LEVEL_USER_NOTIFY_TEXT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_MONITOR_INVOCATION

*Struct*

**Fields:**
- `Console: BOOLEAN`
- `RequestReason: POWER_MONITOR_REQUEST_REASON`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_MONITOR_INVOCATION`



## winapi::um::winnt::POWER_MONITOR_REQUEST_REASON

*Type Alias*: `u32`



## winapi::um::winnt::POWER_MONITOR_REQUEST_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::POWER_PLATFORM_INFORMATION

*Struct*

**Fields:**
- `AoAc: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_PLATFORM_INFORMATION`



## winapi::um::winnt::POWER_PLATFORM_ROLE

*Type Alias*: `u32`



## winapi::um::winnt::POWER_PLATFORM_ROLE_V1

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::POWER_PLATFORM_ROLE_V1_MAX

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::POWER_PLATFORM_ROLE_V2

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::POWER_PLATFORM_ROLE_V2_MAX

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::POWER_PLATFORM_ROLE_VERSION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::POWER_PLATFORM_ROLE_VERSION_MAX

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::POWER_REQUEST_CONTEXT_DETAILED_STRING

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::POWER_REQUEST_CONTEXT_SIMPLE_STRING

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::POWER_REQUEST_CONTEXT_VERSION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::POWER_REQUEST_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::POWER_SESSION_CONNECT

*Struct*

**Fields:**
- `Connected: BOOLEAN`
- `Console: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_SESSION_CONNECT`



## winapi::um::winnt::POWER_SESSION_RIT_STATE

*Struct*

**Fields:**
- `Active: BOOLEAN`
- `LastInputTime: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_SESSION_RIT_STATE`



## winapi::um::winnt::POWER_SESSION_TIMEOUTS

*Struct*

**Fields:**
- `InputTimeout: shared::minwindef::DWORD`
- `DisplayTimeout: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_SESSION_TIMEOUTS`



## winapi::um::winnt::POWER_SESSION_WINLOGON

*Struct*

**Fields:**
- `SessionId: shared::minwindef::DWORD`
- `Console: BOOLEAN`
- `Locked: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_SESSION_WINLOGON`



## winapi::um::winnt::POWER_SYSTEM_MAXIMUM

*Constant*: `usize`



## winapi::um::winnt::POWER_USER_NOTIFY_BUTTON

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_USER_NOTIFY_FORCED_SHUTDOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_USER_NOTIFY_SHUTDOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::POWER_USER_PRESENCE

*Struct*

**Fields:**
- `UserPresence: POWER_USER_PRESENCE_TYPE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POWER_USER_PRESENCE`



## winapi::um::winnt::POWER_USER_PRESENCE_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::PO_THROTTLE_ADAPTIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PO_THROTTLE_CONSTANT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PO_THROTTLE_DEGRADE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PO_THROTTLE_MAXIMUM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PO_THROTTLE_NONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPACKEDEVENTINFO

*Type Alias*: `*mut PACKEDEVENTINFO`



## winapi::um::winnt::PPERFORMANCE_DATA

*Type Alias*: `*mut PERFORMANCE_DATA`



## winapi::um::winnt::PPM_FIRMWARE_ACPI1C2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_ACPI1C3

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_ACPI1TSTATES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_CPC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_CSD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_CST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_LPI

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_OSC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_PCCH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_PCCP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_PCT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_PDC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_PPC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_PSD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_PSS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_PTC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_TPC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_TSD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_TSS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_FIRMWARE_XPSS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_IDLESTATES_DATA_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_IDLESTATE_CHANGE_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_IDLESTATE_EVENT

*Struct*

**Fields:**
- `NewState: shared::minwindef::DWORD`
- `OldState: shared::minwindef::DWORD`
- `Processors: shared::basetsd::DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_IDLESTATE_EVENT`



## winapi::um::winnt::PPM_IDLE_ACCOUNTING

*Struct*

**Fields:**
- `StateCount: shared::minwindef::DWORD`
- `TotalTransitions: shared::minwindef::DWORD`
- `ResetCount: shared::minwindef::DWORD`
- `StartTime: shared::basetsd::DWORD64`
- `State: [PPM_IDLE_STATE_ACCOUNTING; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_IDLE_ACCOUNTING`



## winapi::um::winnt::PPM_IDLE_ACCOUNTING_EX

*Struct*

**Fields:**
- `StateCount: shared::minwindef::DWORD`
- `TotalTransitions: shared::minwindef::DWORD`
- `ResetCount: shared::minwindef::DWORD`
- `AbortCount: shared::minwindef::DWORD`
- `StartTime: shared::basetsd::DWORD64`
- `State: [PPM_IDLE_STATE_ACCOUNTING_EX; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_IDLE_ACCOUNTING_EX`



## winapi::um::winnt::PPM_IDLE_ACCOUNTING_EX_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_IDLE_ACCOUNTING_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_IDLE_IMPLEMENTATION_CSTATES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_IDLE_IMPLEMENTATION_LPISTATES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_IDLE_IMPLEMENTATION_MICROPEP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_IDLE_IMPLEMENTATION_NONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_IDLE_IMPLEMENTATION_PEP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_IDLE_STATE_ACCOUNTING

*Struct*

**Fields:**
- `IdleTransitions: shared::minwindef::DWORD`
- `FailedTransitions: shared::minwindef::DWORD`
- `InvalidBucketIndex: shared::minwindef::DWORD`
- `TotalTime: shared::basetsd::DWORD64`
- `IdleTimeBuckets: [shared::minwindef::DWORD; 6]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_IDLE_STATE_ACCOUNTING`



## winapi::um::winnt::PPM_IDLE_STATE_ACCOUNTING_EX

*Struct*

**Fields:**
- `TotalTime: shared::basetsd::DWORD64`
- `IdleTransitions: shared::minwindef::DWORD`
- `FailedTransitions: shared::minwindef::DWORD`
- `InvalidBucketIndex: shared::minwindef::DWORD`
- `MinTimeUs: shared::minwindef::DWORD`
- `MaxTimeUs: shared::minwindef::DWORD`
- `CancelledTransitions: shared::minwindef::DWORD`
- `IdleTimeBuckets: [PPM_IDLE_STATE_BUCKET_EX; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_IDLE_STATE_ACCOUNTING_EX`



## winapi::um::winnt::PPM_IDLE_STATE_BUCKET_EX

*Struct*

**Fields:**
- `TotalTimeUs: shared::basetsd::DWORD64`
- `MinTimeUs: shared::minwindef::DWORD`
- `MaxTimeUs: shared::minwindef::DWORD`
- `Count: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_IDLE_STATE_BUCKET_EX`



## winapi::um::winnt::PPM_PERFMON_PERFSTATE_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_PERFORMANCE_IMPLEMENTATION_CPPC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_PERFORMANCE_IMPLEMENTATION_NONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_PERFORMANCE_IMPLEMENTATION_PCCV1

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_PERFORMANCE_IMPLEMENTATION_PEP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_PERFORMANCE_IMPLEMENTATION_PSTATES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PPM_PERFSTATES_DATA_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_PERFSTATE_CHANGE_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_PERFSTATE_DOMAIN_CHANGE_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_PERFSTATE_DOMAIN_EVENT

*Struct*

**Fields:**
- `State: shared::minwindef::DWORD`
- `Latency: shared::minwindef::DWORD`
- `Speed: shared::minwindef::DWORD`
- `Processors: shared::basetsd::DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_PERFSTATE_DOMAIN_EVENT`



## winapi::um::winnt::PPM_PERFSTATE_EVENT

*Struct*

**Fields:**
- `State: shared::minwindef::DWORD`
- `Status: shared::minwindef::DWORD`
- `Latency: shared::minwindef::DWORD`
- `Speed: shared::minwindef::DWORD`
- `Processor: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_PERFSTATE_EVENT`



## winapi::um::winnt::PPM_THERMALCHANGE_EVENT

*Struct*

**Fields:**
- `ThermalConstraint: shared::minwindef::DWORD`
- `Processors: shared::basetsd::DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_THERMALCHANGE_EVENT`



## winapi::um::winnt::PPM_THERMALCONSTRAINT_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_THERMAL_POLICY_CHANGE_GUID

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::winnt::PPM_THERMAL_POLICY_EVENT

*Struct*

**Fields:**
- `Mode: shared::minwindef::BYTE`
- `Processors: shared::basetsd::DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_THERMAL_POLICY_EVENT`



## winapi::um::winnt::PPM_WMI_IDLE_STATE

*Struct*

**Fields:**
- `Latency: shared::minwindef::DWORD`
- `Power: shared::minwindef::DWORD`
- `TimeCheck: shared::minwindef::DWORD`
- `PromotePercent: shared::minwindef::BYTE`
- `DemotePercent: shared::minwindef::BYTE`
- `StateType: shared::minwindef::BYTE`
- `Reserved: shared::minwindef::BYTE`
- `StateFlags: shared::minwindef::DWORD`
- `Context: shared::minwindef::DWORD`
- `IdleHandler: shared::minwindef::DWORD`
- `Reserved1: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_WMI_IDLE_STATE`



## winapi::um::winnt::PPM_WMI_IDLE_STATES

*Struct*

**Fields:**
- `Type: shared::minwindef::DWORD`
- `Count: shared::minwindef::DWORD`
- `TargetState: shared::minwindef::DWORD`
- `OldState: shared::minwindef::DWORD`
- `TargetProcessors: shared::basetsd::DWORD64`
- `State: [PPM_WMI_IDLE_STATE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_WMI_IDLE_STATES`



## winapi::um::winnt::PPM_WMI_IDLE_STATES_EX

*Struct*

**Fields:**
- `Type: shared::minwindef::DWORD`
- `Count: shared::minwindef::DWORD`
- `TargetState: shared::minwindef::DWORD`
- `OldState: shared::minwindef::DWORD`
- `TargetProcessors: PVOID`
- `State: [PPM_WMI_IDLE_STATE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_WMI_IDLE_STATES_EX`



## winapi::um::winnt::PPM_WMI_LEGACY_PERFSTATE

*Struct*

**Fields:**
- `Frequency: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`
- `PercentFrequency: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_WMI_LEGACY_PERFSTATE`



## winapi::um::winnt::PPM_WMI_PERF_STATE

*Struct*

**Fields:**
- `Frequency: shared::minwindef::DWORD`
- `Power: shared::minwindef::DWORD`
- `PercentFrequency: shared::minwindef::BYTE`
- `IncreaseLevel: shared::minwindef::BYTE`
- `DecreaseLevel: shared::minwindef::BYTE`
- `Type: shared::minwindef::BYTE`
- `IncreaseTime: shared::minwindef::DWORD`
- `DecreaseTime: shared::minwindef::DWORD`
- `Control: shared::basetsd::DWORD64`
- `Status: shared::basetsd::DWORD64`
- `HitCount: shared::minwindef::DWORD`
- `Reserved1: shared::minwindef::DWORD`
- `Reserved2: shared::basetsd::DWORD64`
- `Reserved3: shared::basetsd::DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_WMI_PERF_STATE`



## winapi::um::winnt::PPM_WMI_PERF_STATES

*Struct*

**Fields:**
- `Count: shared::minwindef::DWORD`
- `MaxFrequency: shared::minwindef::DWORD`
- `CurrentState: shared::minwindef::DWORD`
- `MaxPerfState: shared::minwindef::DWORD`
- `MinPerfState: shared::minwindef::DWORD`
- `LowestPerfState: shared::minwindef::DWORD`
- `ThermalConstraint: shared::minwindef::DWORD`
- `BusyAdjThreshold: shared::minwindef::BYTE`
- `PolicyType: shared::minwindef::BYTE`
- `Type: shared::minwindef::BYTE`
- `Reserved: shared::minwindef::BYTE`
- `TimerInterval: shared::minwindef::DWORD`
- `TargetProcessors: shared::basetsd::DWORD64`
- `PStateHandler: shared::minwindef::DWORD`
- `PStateContext: shared::minwindef::DWORD`
- `TStateHandler: shared::minwindef::DWORD`
- `TStateContext: shared::minwindef::DWORD`
- `FeedbackHandler: shared::minwindef::DWORD`
- `Reserved1: shared::minwindef::DWORD`
- `Reserved2: shared::basetsd::DWORD64`
- `State: [PPM_WMI_PERF_STATE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_WMI_PERF_STATES`



## winapi::um::winnt::PPM_WMI_PERF_STATES_EX

*Struct*

**Fields:**
- `Count: shared::minwindef::DWORD`
- `MaxFrequency: shared::minwindef::DWORD`
- `CurrentState: shared::minwindef::DWORD`
- `MaxPerfState: shared::minwindef::DWORD`
- `MinPerfState: shared::minwindef::DWORD`
- `LowestPerfState: shared::minwindef::DWORD`
- `ThermalConstraint: shared::minwindef::DWORD`
- `BusyAdjThreshold: shared::minwindef::BYTE`
- `PolicyType: shared::minwindef::BYTE`
- `Type: shared::minwindef::BYTE`
- `Reserved: shared::minwindef::BYTE`
- `TimerInterval: shared::minwindef::DWORD`
- `TargetProcessors: PVOID`
- `PStateHandler: shared::minwindef::DWORD`
- `PStateContext: shared::minwindef::DWORD`
- `TStateHandler: shared::minwindef::DWORD`
- `TStateContext: shared::minwindef::DWORD`
- `FeedbackHandler: shared::minwindef::DWORD`
- `Reserved1: shared::minwindef::DWORD`
- `Reserved2: shared::basetsd::DWORD64`
- `State: [PPM_WMI_PERF_STATE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PPM_WMI_PERF_STATES_EX`



## winapi::um::winnt::PPOWER_ACTION

*Type Alias*: `*mut POWER_ACTION`



## winapi::um::winnt::PPOWER_ACTION_POLICY

*Type Alias*: `*mut POWER_ACTION_POLICY`



## winapi::um::winnt::PPOWER_IDLE_RESILIENCY

*Type Alias*: `*mut POWER_IDLE_RESILIENCY`



## winapi::um::winnt::PPOWER_MONITOR_INVOCATION

*Type Alias*: `*mut POWER_MONITOR_INVOCATION`



## winapi::um::winnt::PPOWER_PLATFORM_INFORMATION

*Type Alias*: `*mut POWER_PLATFORM_INFORMATION`



## winapi::um::winnt::PPOWER_PLATFORM_ROLE

*Type Alias*: `*mut POWER_PLATFORM_ROLE`



## winapi::um::winnt::PPOWER_REQUEST_TYPE

*Type Alias*: `*mut POWER_REQUEST_TYPE`



## winapi::um::winnt::PPOWER_SESSION_CONNECT

*Type Alias*: `*mut POWER_SESSION_CONNECT`



## winapi::um::winnt::PPOWER_SESSION_RIT_STATE

*Type Alias*: `*mut POWER_SESSION_RIT_STATE`



## winapi::um::winnt::PPOWER_SESSION_TIMEOUTS

*Type Alias*: `*mut POWER_SESSION_TIMEOUTS`



## winapi::um::winnt::PPOWER_SESSION_WINLOGON

*Type Alias*: `*mut POWER_SESSION_WINLOGON`



## winapi::um::winnt::PPOWER_USER_PRESENCE

*Type Alias*: `*mut POWER_USER_PRESENCE`



## winapi::um::winnt::PPOWER_USER_PRESENCE_TYPE

*Type Alias*: `*mut POWER_USER_PRESENCE_TYPE`



## winapi::um::winnt::PPPM_IDLESTATE_EVENT

*Type Alias*: `*mut PPM_IDLESTATE_EVENT`



## winapi::um::winnt::PPPM_IDLE_ACCOUNTING

*Type Alias*: `*mut PPM_IDLE_ACCOUNTING`



## winapi::um::winnt::PPPM_IDLE_ACCOUNTING_EX

*Type Alias*: `*mut PPM_IDLE_ACCOUNTING_EX`



## winapi::um::winnt::PPPM_IDLE_STATE_ACCOUNTING

*Type Alias*: `*mut PPM_IDLE_STATE_ACCOUNTING`



## winapi::um::winnt::PPPM_IDLE_STATE_ACCOUNTING_EX

*Type Alias*: `*mut PPM_IDLE_STATE_ACCOUNTING_EX`



## winapi::um::winnt::PPPM_IDLE_STATE_BUCKET_EX

*Type Alias*: `*mut PPM_IDLE_STATE_BUCKET_EX`



## winapi::um::winnt::PPPM_PERFSTATE_DOMAIN_EVENT

*Type Alias*: `*mut PPM_PERFSTATE_DOMAIN_EVENT`



## winapi::um::winnt::PPPM_PERFSTATE_EVENT

*Type Alias*: `*mut PPM_PERFSTATE_EVENT`



## winapi::um::winnt::PPPM_THERMALCHANGE_EVENT

*Type Alias*: `*mut PPM_THERMALCHANGE_EVENT`



## winapi::um::winnt::PPPM_THERMAL_POLICY_EVENT

*Type Alias*: `*mut PPM_THERMAL_POLICY_EVENT`



## winapi::um::winnt::PPPM_WMI_IDLE_STATE

*Type Alias*: `*mut PPM_WMI_IDLE_STATE`



## winapi::um::winnt::PPPM_WMI_IDLE_STATES

*Type Alias*: `*mut PPM_WMI_IDLE_STATES`



## winapi::um::winnt::PPPM_WMI_IDLE_STATES_EX

*Type Alias*: `*mut PPM_WMI_IDLE_STATES_EX`



## winapi::um::winnt::PPPM_WMI_LEGACY_PERFSTATE

*Type Alias*: `*mut PPM_WMI_LEGACY_PERFSTATE`



## winapi::um::winnt::PPPM_WMI_PERF_STATE

*Type Alias*: `*mut PPM_WMI_PERF_STATE`



## winapi::um::winnt::PPPM_WMI_PERF_STATES

*Type Alias*: `*mut PPM_WMI_PERF_STATES`



## winapi::um::winnt::PPPM_WMI_PERF_STATES_EX

*Type Alias*: `*mut PPM_WMI_PERF_STATES_EX`



## winapi::um::winnt::PPPROCESS_MITIGATION_SYSTEM_CALL_FILTER_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_SYSTEM_CALL_FILTER_POLICY`



## winapi::um::winnt::PPRIVILEGE_SET

*Type Alias*: `*mut PRIVILEGE_SET`



## winapi::um::winnt::PPROCESSOR_GROUP_INFO

*Type Alias*: `*mut PROCESSOR_GROUP_INFO`



## winapi::um::winnt::PPROCESSOR_IDLESTATE_INFO

*Type Alias*: `*mut PROCESSOR_IDLESTATE_INFO`



## winapi::um::winnt::PPROCESSOR_IDLESTATE_POLICY

*Type Alias*: `*mut PROCESSOR_IDLESTATE_POLICY`



## winapi::um::winnt::PPROCESSOR_NUMBER

*Type Alias*: `*mut PROCESSOR_NUMBER`



## winapi::um::winnt::PPROCESSOR_PERFSTATE_POLICY

*Type Alias*: `*mut PROCESSOR_PERFSTATE_POLICY`



## winapi::um::winnt::PPROCESSOR_POWER_POLICY

*Type Alias*: `*mut PROCESSOR_POWER_POLICY`



## winapi::um::winnt::PPROCESSOR_POWER_POLICY_INFO

*Type Alias*: `*mut PROCESSOR_POWER_POLICY_INFO`



## winapi::um::winnt::PPROCESSOR_RELATIONSHIP

*Type Alias*: `*mut PROCESSOR_RELATIONSHIP`



## winapi::um::winnt::PPROCESS_MITIGATION_ASLR_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_ASLR_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_BINARY_SIGNATURE_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_BINARY_SIGNATURE_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_CHILD_PROCESS_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_CHILD_PROCESS_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_CONTROL_FLOW_GUARD_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_CONTROL_FLOW_GUARD_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_DEP_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_DEP_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_DYNAMIC_CODE_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_DYNAMIC_CODE_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_EXTENSION_POINT_DISABLE_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_EXTENSION_POINT_DISABLE_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_FONT_DISABLE_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_FONT_DISABLE_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_IMAGE_LOAD_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_IMAGE_LOAD_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_PAYLOAD_RESTRICTION_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_PAYLOAD_RESTRICTION_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY`



## winapi::um::winnt::PPROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY

*Type Alias*: `*mut PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`



## winapi::um::winnt::PQUOTA_LIMITS

*Type Alias*: `*mut QUOTA_LIMITS`



## winapi::um::winnt::PQUOTA_LIMITS_EX

*Type Alias*: `*mut QUOTA_LIMITS_EX`



## winapi::um::winnt::PRATE_QUOTA_LIMIT

*Type Alias*: `*mut RATE_QUOTA_LIMIT`



## winapi::um::winnt::PREPARSE_GUID_DATA_BUFFER

*Type Alias*: `*mut REPARSE_GUID_DATA_BUFFER`



## winapi::um::winnt::PRESOURCEMANAGER_BASIC_INFORMATION

*Type Alias*: `*mut RESOURCEMANAGER_BASIC_INFORMATION`



## winapi::um::winnt::PRESOURCEMANAGER_COMPLETION_INFORMATION

*Type Alias*: `*mut RESOURCEMANAGER_COMPLETION_INFORMATION`



## winapi::um::winnt::PRESUME_PERFORMANCE

*Type Alias*: `*mut RESUME_PERFORMANCE`



## winapi::um::winnt::PRIMARYLANGID

*Function*

```rust
fn PRIMARYLANGID(lgid: LANGID) -> shared::minwindef::WORD
```



## winapi::um::winnt::PRIVILEGE_SET

*Struct*

**Fields:**
- `PrivilegeCount: shared::minwindef::DWORD`
- `Control: shared::minwindef::DWORD`
- `Privilege: [LUID_AND_ATTRIBUTES; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PRIVILEGE_SET`



## winapi::um::winnt::PRIVILEGE_SET_ALL_NECESSARY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRLIST_ENTRY

*Type Alias*: `*mut LIST_ENTRY`



## winapi::um::winnt::PROCESSOR_ALPHA_21064

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_AMD_X8664

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_ALPHA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_ALPHA64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_AMD64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_ARM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_ARM32_ON_WIN64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_ARM64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_IA32_ON_ARM64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_IA32_ON_WIN64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_IA64

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_INTEL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_MIPS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_MSIL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_NEUTRAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_PPC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_SHX

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARCHITECTURE_UNKNOWN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::PROCESSOR_ARM720

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_ARM820

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_ARM920

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_ARM_7TDMI

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_CACHE_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::PROCESSOR_DUTY_CYCLING_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_DUTY_CYCLING_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_GROUP_INFO

*Struct*

**Fields:**
- `MaximumProcessorCount: shared::minwindef::BYTE`
- `ActiveProcessorCount: shared::minwindef::BYTE`
- `Reserved: [shared::minwindef::BYTE; 38]`
- `ActiveProcessorMask: shared::basetsd::KAFFINITY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_GROUP_INFO`



## winapi::um::winnt::PROCESSOR_HITACHI_SH3

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_HITACHI_SH3E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_HITACHI_SH4

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_IDLESTATE_INFO

*Struct*

**Fields:**
- `TimeCheck: shared::minwindef::DWORD`
- `DemotePercent: shared::minwindef::BYTE`
- `PromotePercent: shared::minwindef::BYTE`
- `Spare: [shared::minwindef::BYTE; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_IDLESTATE_INFO`



## winapi::um::winnt::PROCESSOR_IDLESTATE_POLICY

*Struct*

**Fields:**
- `Revision: shared::minwindef::WORD`
- `Flags: PROCESSOR_IDLESTATE_POLICY_Flags`
- `PolicyCount: shared::minwindef::DWORD`
- `Policy: [PROCESSOR_IDLESTATE_INFO; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_IDLESTATE_POLICY`



## winapi::um::winnt::PROCESSOR_IDLESTATE_POLICY_COUNT

*Constant*: `usize`



## winapi::um::winnt::PROCESSOR_IDLESTATE_POLICY_Flags

*Struct*

**Fields:**
- `AsWORD: shared::minwindef::WORD`

**Methods:**

- `fn AllowScaling(self: &Self) -> WORD`
- `fn set_AllowScaling(self: & mut Self, val: WORD)`
- `fn Disabled(self: &Self) -> WORD`
- `fn set_Disabled(self: & mut Self, val: WORD)`
- `fn Reserved(self: &Self) -> WORD`
- `fn set_Reserved(self: & mut Self, val: WORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_IDLESTATE_POLICY_Flags`



## winapi::um::winnt::PROCESSOR_INTEL_386

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_INTEL_486

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_INTEL_IA64

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_INTEL_PENTIUM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_MIPS_R4000

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_MOTOROLA_821

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_NUMBER

*Struct*

**Fields:**
- `Group: shared::minwindef::WORD`
- `Number: shared::minwindef::BYTE`
- `Reserved: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_NUMBER`



## winapi::um::winnt::PROCESSOR_OPTIL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERFSTATE_POLICY

*Struct*

**Fields:**
- `Revision: shared::minwindef::DWORD`
- `MaxThrottle: shared::minwindef::BYTE`
- `MinThrottle: shared::minwindef::BYTE`
- `BusyAdjThreshold: shared::minwindef::BYTE`
- `u: PROCESSOR_PERFSTATE_POLICY_u`
- `TimeCheck: shared::minwindef::DWORD`
- `IncreaseTime: shared::minwindef::DWORD`
- `DecreaseTime: shared::minwindef::DWORD`
- `IncreasePercent: shared::minwindef::DWORD`
- `DecreasePercent: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_PERFSTATE_POLICY`



## winapi::um::winnt::PROCESSOR_PERFSTATE_POLICY_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Spare(self: &Self) -> &BYTE`
- `fn Spare_mut(self: & mut Self) -> & mut BYTE`
- `fn Flags(self: &Self) -> &PROCESSOR_PERFSTATE_POLICY_u_Flags`
- `fn Flags_mut(self: & mut Self) -> & mut PROCESSOR_PERFSTATE_POLICY_u_Flags`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_PERFSTATE_POLICY_u`



## winapi::um::winnt::PROCESSOR_PERFSTATE_POLICY_u_Flags

*Struct*

**Fields:**
- `AsBYTE: shared::minwindef::BYTE`

**Methods:**

- `fn NoDomainAccounting(self: &Self) -> BYTE`
- `fn set_NoDomainAccounting(self: & mut Self, val: BYTE)`
- `fn IncreasePolicy(self: &Self) -> BYTE`
- `fn set_IncreasePolicy(self: & mut Self, val: BYTE)`
- `fn DecreasePolicy(self: &Self) -> BYTE`
- `fn set_DecreasePolicy(self: & mut Self, val: BYTE)`
- `fn Reserved(self: &Self) -> BYTE`
- `fn set_Reserved(self: & mut Self, val: BYTE)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_PERFSTATE_POLICY_u_Flags`



## winapi::um::winnt::PROCESSOR_PERF_AUTONOMOUS_MODE_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_AUTONOMOUS_MODE_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_MODE_AGGRESSIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_MODE_AGGRESSIVE_AT_GUARANTEED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_MODE_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_MODE_EFFICIENT_AGGRESSIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_MODE_EFFICIENT_AGGRESSIVE_AT_GUARANTEED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_MODE_EFFICIENT_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_MODE_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_MODE_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_POLICY_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_BOOST_POLICY_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_ENERGY_PREFERENCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_MAXIMUM_ACTIVITY_WINDOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_MINIMUM_ACTIVITY_WINDOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PERF_PERFORMANCE_PREFERENCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_POWER_POLICY

*Struct*

**Fields:**
- `Revision: shared::minwindef::DWORD`
- `DynamicThrottle: shared::minwindef::BYTE`
- `Spare: [shared::minwindef::BYTE; 3]`
- `BitFields: shared::minwindef::DWORD`
- `PolicyCount: shared::minwindef::DWORD`
- `Policy: [PROCESSOR_POWER_POLICY_INFO; 3]`

**Methods:**

- `fn DisableCStates(self: &Self) -> DWORD`
- `fn set_DisableCStates(self: & mut Self, val: DWORD)`
- `fn Reserved(self: &Self) -> DWORD`
- `fn set_Reserved(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_POWER_POLICY`



## winapi::um::winnt::PROCESSOR_POWER_POLICY_INFO

*Struct*

**Fields:**
- `TimeCheck: shared::minwindef::DWORD`
- `DemoteLimit: shared::minwindef::DWORD`
- `PromoteLimit: shared::minwindef::DWORD`
- `DemotePercent: shared::minwindef::BYTE`
- `PromotePercent: shared::minwindef::BYTE`
- `Spare: [shared::minwindef::BYTE; 2]`
- `Reserved: shared::minwindef::DWORD`

**Methods:**

- `fn AllowDemotion(self: &Self) -> DWORD`
- `fn set_AllowDemotion(self: & mut Self, val: DWORD)`
- `fn AllowPromotion(self: &Self) -> DWORD`
- `fn set_AllowPromotion(self: & mut Self, val: DWORD)`
- `fn Reserved(self: &Self) -> DWORD`
- `fn set_Reserved(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_POWER_POLICY_INFO`



## winapi::um::winnt::PROCESSOR_PPC_601

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PPC_603

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PPC_604

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_PPC_620

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_RELATIONSHIP

*Struct*

**Fields:**
- `Flags: shared::minwindef::BYTE`
- `EfficiencyClass: shared::minwindef::BYTE`
- `Reserved: [shared::minwindef::BYTE; 20]`
- `GroupCount: shared::minwindef::WORD`
- `GroupMask: [GROUP_AFFINITY; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_RELATIONSHIP`



## winapi::um::winnt::PROCESSOR_SHx_SH3

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_SHx_SH4

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_STRONGARM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_THROTTLE_AUTOMATIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_THROTTLE_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESSOR_THROTTLE_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_CREATE_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_CREATE_THREAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_DUP_HANDLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_MITIGATION_ASLR_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn EnableBottomUpRandomization(self: &Self) -> DWORD`
- `fn set_EnableBottomUpRandomization(self: & mut Self, val: DWORD)`
- `fn EnableForceRelocateImages(self: &Self) -> DWORD`
- `fn set_EnableForceRelocateImages(self: & mut Self, val: DWORD)`
- `fn EnableHighEntropy(self: &Self) -> DWORD`
- `fn set_EnableHighEntropy(self: & mut Self, val: DWORD)`
- `fn DisallowStrippedImages(self: &Self) -> DWORD`
- `fn set_DisallowStrippedImages(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_ASLR_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_BINARY_SIGNATURE_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn MicrosoftSignedOnly(self: &Self) -> DWORD`
- `fn set_MicrosoftSignedOnly(self: & mut Self, val: DWORD)`
- `fn StoreSignedOnly(self: &Self) -> DWORD`
- `fn set_StoreSignedOnly(self: & mut Self, val: DWORD)`
- `fn MitigationOptIn(self: &Self) -> DWORD`
- `fn set_MitigationOptIn(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_BINARY_SIGNATURE_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_CHILD_PROCESS_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn NoChildProcessCreation(self: &Self) -> DWORD`
- `fn set_NoChildProcessCreation(self: & mut Self, val: DWORD)`
- `fn AuditNoChildProcessCreation(self: &Self) -> DWORD`
- `fn set_AuditNoChildProcessCreation(self: & mut Self, val: DWORD)`
- `fn AllowSecureProcessCreation(self: &Self) -> DWORD`
- `fn set_AllowSecureProcessCreation(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_CHILD_PROCESS_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_CONTROL_FLOW_GUARD_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn EnableControlFlowGuard(self: &Self) -> DWORD`
- `fn set_EnableControlFlowGuard(self: & mut Self, val: DWORD)`
- `fn EnableExportSuppression(self: &Self) -> DWORD`
- `fn set_EnableExportSuppression(self: & mut Self, val: DWORD)`
- `fn StrictMode(self: &Self) -> DWORD`
- `fn set_StrictMode(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_CONTROL_FLOW_GUARD_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_DEP_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`
- `Permanent: BOOLEAN`

**Methods:**

- `fn Enable(self: &Self) -> DWORD`
- `fn set_Enable(self: & mut Self, val: DWORD)`
- `fn DisableAtlThunkEmulation(self: &Self) -> DWORD`
- `fn set_DisableAtlThunkEmulation(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_DEP_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_DYNAMIC_CODE_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn ProhibitDynamicCode(self: &Self) -> DWORD`
- `fn set_ProhibitDynamicCode(self: & mut Self, val: DWORD)`
- `fn AllowThreadOptOut(self: &Self) -> DWORD`
- `fn set_AllowThreadOptOut(self: & mut Self, val: DWORD)`
- `fn AllowRemoteDowngrade(self: &Self) -> DWORD`
- `fn set_AllowRemoteDowngrade(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_DYNAMIC_CODE_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_EXTENSION_POINT_DISABLE_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn DisableExtensionPoints(self: &Self) -> DWORD`
- `fn set_DisableExtensionPoints(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_EXTENSION_POINT_DISABLE_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_FONT_DISABLE_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn DisableNonSystemFonts(self: &Self) -> DWORD`
- `fn set_DisableNonSystemFonts(self: & mut Self, val: DWORD)`
- `fn AuditNonSystemFontLoading(self: &Self) -> DWORD`
- `fn set_AuditNonSystemFontLoading(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_FONT_DISABLE_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_IMAGE_LOAD_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn NoRemoteImages(self: &Self) -> DWORD`
- `fn set_NoRemoteImages(self: & mut Self, val: DWORD)`
- `fn NoLowMandatoryLabelImages(self: &Self) -> DWORD`
- `fn set_NoLowMandatoryLabelImages(self: & mut Self, val: DWORD)`
- `fn PreferSystem32Images(self: &Self) -> DWORD`
- `fn set_PreferSystem32Images(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_IMAGE_LOAD_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_PAYLOAD_RESTRICTION_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn EnableExportAddressFilter(self: &Self) -> DWORD`
- `fn set_EnableExportAddressFilter(self: & mut Self, val: DWORD)`
- `fn AuditExportAddressFilter(self: &Self) -> DWORD`
- `fn set_AuditExportAddressFilter(self: & mut Self, val: DWORD)`
- `fn EnableExportAddressFilterPlus(self: &Self) -> DWORD`
- `fn set_EnableExportAddressFilterPlus(self: & mut Self, val: DWORD)`
- `fn AuditExportAddressFilterPlus(self: &Self) -> DWORD`
- `fn set_AuditExportAddressFilterPlus(self: & mut Self, val: DWORD)`
- `fn EnableImportAddressFilter(self: &Self) -> DWORD`
- `fn set_EnableImportAddressFilter(self: & mut Self, val: DWORD)`
- `fn AuditImportAddressFilter(self: &Self) -> DWORD`
- `fn set_AuditImportAddressFilter(self: & mut Self, val: DWORD)`
- `fn EnableRopStackPivot(self: &Self) -> DWORD`
- `fn set_EnableRopStackPivot(self: & mut Self, val: DWORD)`
- `fn AuditRopStackPivot(self: &Self) -> DWORD`
- `fn set_AuditRopStackPivot(self: & mut Self, val: DWORD)`
- `fn EnableRopCallerCheck(self: &Self) -> DWORD`
- `fn set_EnableRopCallerCheck(self: & mut Self, val: DWORD)`
- `fn AuditRopCallerCheck(self: &Self) -> DWORD`
- `fn set_AuditRopCallerCheck(self: & mut Self, val: DWORD)`
- `fn EnableRopSimExec(self: &Self) -> DWORD`
- `fn set_EnableRopSimExec(self: & mut Self, val: DWORD)`
- `fn AuditRopSimExec(self: &Self) -> DWORD`
- `fn set_AuditRopSimExec(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_PAYLOAD_RESTRICTION_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_POLICY

*Type Alias*: `u32`



## winapi::um::winnt::PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn RaiseExceptionOnInvalidHandleReference(self: &Self) -> DWORD`
- `fn set_RaiseExceptionOnInvalidHandleReference(self: & mut Self, val: DWORD)`
- `fn HandleExceptionsPermanentlyEnabled(self: &Self) -> DWORD`
- `fn set_HandleExceptionsPermanentlyEnabled(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn DisallowWin32kSystemCalls(self: &Self) -> DWORD`
- `fn set_DisallowWin32kSystemCalls(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`



## winapi::um::winnt::PROCESS_MITIGATION_SYSTEM_CALL_FILTER_POLICY

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`

**Methods:**

- `fn FilterId(self: &Self) -> DWORD`
- `fn set_FilterId(self: & mut Self, val: DWORD)`
- `fn ReservedFlags(self: &Self) -> DWORD`
- `fn set_ReservedFlags(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_SYSTEM_CALL_FILTER_POLICY`



## winapi::um::winnt::PROCESS_QUERY_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_QUERY_LIMITED_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_SET_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_SET_LIMITED_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_SET_QUOTA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_SET_SESSIONID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_SUSPEND_RESUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_TERMINATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_TRUST_LABEL_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::PROCESS_VM_OPERATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_VM_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROCESS_VM_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROC_IDLE_BUCKET_COUNT

*Constant*: `usize`



## winapi::um::winnt::PROC_IDLE_BUCKET_COUNT_EX

*Constant*: `usize`



## winapi::um::winnt::PRODUCT_ARM64_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_AZURE_NANO_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_AZURE_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_BUSINESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_BUSINESS_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CLOUD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CLOUDN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CLOUD_HOST_INFRASTRUCTURE_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CLOUD_STORAGE_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CLUSTER_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CLUSTER_SERVER_V

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CONNECTED_CAR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CORE_ARM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CORE_CONNECTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CORE_CONNECTED_COUNTRYSPECIFIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CORE_CONNECTED_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CORE_CONNECTED_SINGLELANGUAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CORE_COUNTRYSPECIFIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CORE_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_CORE_SINGLELANGUAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_DATACENTER_A_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_DATACENTER_EVALUATION_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_DATACENTER_EVALUATION_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_DATACENTER_NANO_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_DATACENTER_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_DATACENTER_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_DATACENTER_SERVER_CORE_V

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_DATACENTER_SERVER_V

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_DATACENTER_WS_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EDUCATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EDUCATION_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_A

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_AUTOMOTIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_EVAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_E_EVAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_INDUSTRY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_INDUSTRY_A

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_INDUSTRY_A_E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_INDUSTRY_E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_INDUSTRY_EVAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_EMBEDDED_INDUSTRY_E_EVAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISEG

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISEGN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_EVALUATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_N_EVALUATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_S

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_SERVER_CORE_V

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_SERVER_IA64

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_SERVER_V

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_SUBSCRIPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_SUBSCRIPTION_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_S_EVALUATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_S_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ENTERPRISE_S_N_EVALUATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ESSENTIALBUSINESS_SERVER_ADDL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ESSENTIALBUSINESS_SERVER_ADDLSVC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ESSENTIALBUSINESS_SERVER_MGMT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ESSENTIALBUSINESS_SERVER_MGMTSVC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HOLOGRAPHIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HOME_BASIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HOME_BASIC_E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HOME_BASIC_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HOME_PREMIUM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HOME_PREMIUM_E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HOME_PREMIUM_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HOME_PREMIUM_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HOME_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_HYPERV

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_INDUSTRY_HANDHELD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_IOTUAP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_MEDIUMBUSINESS_SERVER_MANAGEMENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_MEDIUMBUSINESS_SERVER_MESSAGING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_MEDIUMBUSINESS_SERVER_SECURITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_MOBILE_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_MULTIPOINT_PREMIUM_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_MULTIPOINT_STANDARD_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_NANO_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PPI_PRO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PROFESSIONAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PROFESSIONAL_E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PROFESSIONAL_EMBEDDED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PROFESSIONAL_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PROFESSIONAL_S

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PROFESSIONAL_STUDENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PROFESSIONAL_STUDENT_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PROFESSIONAL_S_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PROFESSIONAL_WMC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PRO_CHINA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PRO_FOR_EDUCATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PRO_FOR_EDUCATION_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PRO_SINGLE_LANGUAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PRO_WORKSTATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_PRO_WORKSTATION_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SB_SOLUTION_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SB_SOLUTION_SERVER_EM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SERVER_FOR_SB_SOLUTIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SERVER_FOR_SB_SOLUTIONS_EM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SERVER_FOR_SMALLBUSINESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SERVER_FOR_SMALLBUSINESS_V

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SERVER_FOUNDATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SMALLBUSINESS_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SMALLBUSINESS_SERVER_PREMIUM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SMALLBUSINESS_SERVER_PREMIUM_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SOLUTION_EMBEDDEDSERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_SOLUTION_EMBEDDEDSERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_A_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_EVALUATION_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_EVALUATION_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_NANO_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_SERVER_CORE_V

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_SERVER_SOLUTIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_SERVER_SOLUTIONS_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_SERVER_V

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STANDARD_WS_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STARTER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STARTER_E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STARTER_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_ENTERPRISE_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_ENTERPRISE_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_EXPRESS_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_EXPRESS_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_STANDARD_EVALUATION_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_STANDARD_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_STANDARD_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_WORKGROUP_EVALUATION_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_WORKGROUP_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_STORAGE_WORKGROUP_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_THINPC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ULTIMATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ULTIMATE_E

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_ULTIMATE_N

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_UNDEFINED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_UNLICENSED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_UTILITY_VM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_WEB_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PRODUCT_WEB_SERVER_CORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::PROTECTED_DACL_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::PROTECTED_SACL_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::PRTL_BARRIER

*Type Alias*: `*mut RTL_BARRIER`



## winapi::um::winnt::PRTL_CONDITION_VARIABLE

*Type Alias*: `*mut RTL_CONDITION_VARIABLE`



## winapi::um::winnt::PRTL_CRITICAL_SECTION

*Type Alias*: `*mut RTL_CRITICAL_SECTION`



## winapi::um::winnt::PRTL_CRITICAL_SECTION_DEBUG

*Type Alias*: `*mut RTL_CRITICAL_SECTION_DEBUG`



## winapi::um::winnt::PRTL_OSVERSIONINFOEXW

*Type Alias*: `*mut OSVERSIONINFOEXW`



## winapi::um::winnt::PRTL_OSVERSIONINFOW

*Type Alias*: `*mut OSVERSIONINFOW`



## winapi::um::winnt::PRTL_REFERENCE_COUNT

*Type Alias*: `*mut shared::basetsd::LONG_PTR`



## winapi::um::winnt::PRTL_REFERENCE_COUNT32

*Type Alias*: `*mut LONG`



## winapi::um::winnt::PRTL_RESOURCE_DEBUG

*Type Alias*: `*mut RTL_CRITICAL_SECTION_DEBUG`



## winapi::um::winnt::PRTL_RUN_ONCE

*Type Alias*: `*mut RTL_RUN_ONCE`



## winapi::um::winnt::PRTL_SRWLOCK

*Type Alias*: `*mut RTL_SRWLOCK`



## winapi::um::winnt::PRTL_UMS_SCHEDULER_ENTRY_POINT

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PRUNTIME_FUNCTION

*Type Alias*: `*mut IMAGE_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::PSCOPE_TABLE

*Type Alias*: `*mut SCOPE_TABLE_AMD64`



## winapi::um::winnt::PSCOPE_TABLE_AMD64

*Type Alias*: `*mut SCOPE_TABLE_AMD64`



## winapi::um::winnt::PSCOPE_TABLE_ARM64

*Type Alias*: `*mut SCOPE_TABLE_ARM64`



## winapi::um::winnt::PSCRUB_DATA_INPUT

*Type Alias*: `*mut SCRUB_DATA_INPUT`



## winapi::um::winnt::PSCRUB_DATA_OUTPUT

*Type Alias*: `*mut SCRUB_DATA_OUTPUT`



## winapi::um::winnt::PSCRUB_PARITY_EXTENT

*Type Alias*: `*mut SCRUB_PARITY_EXTENT`



## winapi::um::winnt::PSCRUB_PARITY_EXTENT_DATA

*Type Alias*: `*mut SCRUB_PARITY_EXTENT_DATA`



## winapi::um::winnt::PSECURE_MEMORY_CACHE_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PSECURITY_ATTRIBUTES_OPAQUE

*Type Alias*: `PVOID`



## winapi::um::winnt::PSECURITY_CAPABILITIES

*Type Alias*: `*mut SECURITY_CAPABILITIES`



## winapi::um::winnt::PSECURITY_CONTEXT_TRACKING_MODE

*Type Alias*: `*mut BOOLEAN`



## winapi::um::winnt::PSECURITY_DESCRIPTOR

*Type Alias*: `PVOID`



## winapi::um::winnt::PSECURITY_DESCRIPTOR_CONTROL

*Type Alias*: `*mut shared::minwindef::WORD`



## winapi::um::winnt::PSECURITY_IMPERSONATION_LEVEL

*Type Alias*: `*mut SECURITY_IMPERSONATION_LEVEL`



## winapi::um::winnt::PSECURITY_INFORMATION

*Type Alias*: `*mut shared::minwindef::DWORD`



## winapi::um::winnt::PSECURITY_OBJECT_AI_PARAMS

*Type Alias*: `*mut SECURITY_OBJECT_AI_PARAMS`



## winapi::um::winnt::PSECURITY_QUALITY_OF_SERVICE

*Type Alias*: `*mut SECURITY_QUALITY_OF_SERVICE`



## winapi::um::winnt::PSERVERSILO_BASIC_INFORMATION

*Type Alias*: `*mut SERVERSILO_BASIC_INFORMATION`



## winapi::um::winnt::PSERVERSILO_STATE

*Type Alias*: `*mut SERVERSILO_STATE`



## winapi::um::winnt::PSET_POWER_SETTING_VALUE

*Type Alias*: `*mut SET_POWER_SETTING_VALUE`



## winapi::um::winnt::PSE_ACCESS_REPLY

*Type Alias*: `*mut SE_ACCESS_REPLY`



## winapi::um::winnt::PSE_ACCESS_REQUEST

*Type Alias*: `*mut SE_ACCESS_REQUEST`



## winapi::um::winnt::PSE_IMAGE_SIGNATURE_TYPE

*Type Alias*: `*mut SE_IMAGE_SIGNATURE_TYPE`



## winapi::um::winnt::PSE_IMPERSONATION_STATE

*Type Alias*: `*mut SE_IMPERSONATION_STATE`



## winapi::um::winnt::PSE_SECURITY_DESCRIPTOR

*Type Alias*: `*mut SE_SECURITY_DESCRIPTOR`



## winapi::um::winnt::PSE_SID

*Type Alias*: `*mut SE_SID`



## winapi::um::winnt::PSE_SIGNING_LEVEL

*Type Alias*: `*mut shared::minwindef::BYTE`



## winapi::um::winnt::PSE_TOKEN_USER

*Type Alias*: `*mut SE_TOKEN_USER`



## winapi::um::winnt::PSHARED_VIRTUAL_DISK_SUPPORT

*Type Alias*: `*mut SHARED_VIRTUAL_DISK_SUPPORT`



## winapi::um::winnt::PSHORT

*Type Alias*: `*mut SHORT`



## winapi::um::winnt::PSID

*Type Alias*: `PVOID`



## winapi::um::winnt::PSID_AND_ATTRIBUTES

*Type Alias*: `*mut SID_AND_ATTRIBUTES`



## winapi::um::winnt::PSID_AND_ATTRIBUTES_ARRAY

*Type Alias*: `*mut SID_AND_ATTRIBUTES`



## winapi::um::winnt::PSID_AND_ATTRIBUTES_HASH

*Type Alias*: `*mut SID_AND_ATTRIBUTES_HASH`



## winapi::um::winnt::PSID_HASH_ENTRY

*Type Alias*: `*mut shared::basetsd::ULONG_PTR`



## winapi::um::winnt::PSID_IDENTIFIER_AUTHORITY

*Type Alias*: `*mut SID_IDENTIFIER_AUTHORITY`



## winapi::um::winnt::PSID_NAME_USE

*Type Alias*: `*mut SID_NAME_USE`



## winapi::um::winnt::PSILOOBJECT_BASIC_INFORMATION

*Type Alias*: `*mut SILOOBJECT_BASIC_INFORMATION`



## winapi::um::winnt::PSINGLE_LIST_ENTRY

*Type Alias*: `*mut SINGLE_LIST_ENTRY`



## winapi::um::winnt::PSLIST_ENTRY

*Type Alias*: `*mut SLIST_ENTRY`



## winapi::um::winnt::PSLIST_HEADER

*Type Alias*: `*mut SLIST_HEADER`



## winapi::um::winnt::PSTR

*Type Alias*: `*mut CHAR`



## winapi::um::winnt::PSUPPORTED_OS_INFO

*Type Alias*: `*mut SUPPORTED_OS_INFO`



## winapi::um::winnt::PSYSTEM_ACCESS_FILTER_ACE

*Type Alias*: `*mut SYSTEM_ACCESS_FILTER_ACE`



## winapi::um::winnt::PSYSTEM_ALARM_ACE

*Type Alias*: `*mut SYSTEM_ALARM_ACE`



## winapi::um::winnt::PSYSTEM_ALARM_CALLBACK_ACE

*Type Alias*: `*mut SYSTEM_ALARM_CALLBACK_ACE`



## winapi::um::winnt::PSYSTEM_ALARM_CALLBACK_OBJECT_ACE

*Type Alias*: `*mut SYSTEM_ALARM_CALLBACK_OBJECT_ACE`



## winapi::um::winnt::PSYSTEM_ALARM_OBJECT_ACE

*Type Alias*: `*mut SYSTEM_ALARM_OBJECT_ACE`



## winapi::um::winnt::PSYSTEM_AUDIT_ACE

*Type Alias*: `*mut SYSTEM_AUDIT_ACE`



## winapi::um::winnt::PSYSTEM_AUDIT_CALLBACK_ACE

*Type Alias*: `*mut SYSTEM_AUDIT_CALLBACK_ACE`



## winapi::um::winnt::PSYSTEM_AUDIT_CALLBACK_OBJECT_ACE

*Type Alias*: `*mut SYSTEM_AUDIT_CALLBACK_OBJECT_ACE`



## winapi::um::winnt::PSYSTEM_AUDIT_OBJECT_ACE

*Type Alias*: `*mut SYSTEM_AUDIT_OBJECT_ACE`



## winapi::um::winnt::PSYSTEM_BATTERY_STATE

*Type Alias*: `*mut SYSTEM_BATTERY_STATE`



## winapi::um::winnt::PSYSTEM_CPU_SET_INFORMATION

*Type Alias*: `*mut SYSTEM_CPU_SET_INFORMATION`



## winapi::um::winnt::PSYSTEM_LOGICAL_PROCESSOR_INFORMATION

*Type Alias*: `*mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION`



## winapi::um::winnt::PSYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX

*Type Alias*: `*mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX`



## winapi::um::winnt::PSYSTEM_MANDATORY_LABEL_ACE

*Type Alias*: `*mut SYSTEM_MANDATORY_LABEL_ACE`



## winapi::um::winnt::PSYSTEM_POWER_CAPABILITIES

*Type Alias*: `*mut SYSTEM_POWER_CAPABILITIES`



## winapi::um::winnt::PSYSTEM_POWER_LEVEL

*Type Alias*: `*mut SYSTEM_POWER_LEVEL`



## winapi::um::winnt::PSYSTEM_POWER_POLICY

*Type Alias*: `*mut SYSTEM_POWER_POLICY`



## winapi::um::winnt::PSYSTEM_POWER_STATE

*Type Alias*: `*mut SYSTEM_POWER_STATE`



## winapi::um::winnt::PSYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION`



## winapi::um::winnt::PSYSTEM_PROCESS_TRUST_LABEL_ACE

*Type Alias*: `*mut SYSTEM_PROCESS_TRUST_LABEL_ACE`



## winapi::um::winnt::PSYSTEM_RESOURCE_ATTRIBUTE_ACE

*Type Alias*: `*mut SYSTEM_RESOURCE_ATTRIBUTE_ACE`



## winapi::um::winnt::PSYSTEM_SCOPED_POLICY_ID_ACE

*Type Alias*: `*mut SYSTEM_SCOPED_POLICY_ID_ACE`



## winapi::um::winnt::PTAPE_CREATE_PARTITION

*Type Alias*: `*mut TAPE_CREATE_PARTITION`



## winapi::um::winnt::PTAPE_ERASE

*Type Alias*: `*mut TAPE_ERASE`



## winapi::um::winnt::PTAPE_GET_DRIVE_PARAMETERS

*Type Alias*: `*mut TAPE_GET_DRIVE_PARAMETERS`



## winapi::um::winnt::PTAPE_GET_MEDIA_PARAMETERS

*Type Alias*: `*mut TAPE_GET_MEDIA_PARAMETERS`



## winapi::um::winnt::PTAPE_GET_POSITION

*Type Alias*: `*mut TAPE_GET_POSITION`



## winapi::um::winnt::PTAPE_PREPARE

*Type Alias*: `*mut TAPE_PREPARE`



## winapi::um::winnt::PTAPE_SET_DRIVE_PARAMETERS

*Type Alias*: `*mut TAPE_SET_DRIVE_PARAMETERS`



## winapi::um::winnt::PTAPE_SET_MEDIA_PARAMETERS

*Type Alias*: `*mut TAPE_SET_MEDIA_PARAMETERS`



## winapi::um::winnt::PTAPE_SET_POSITION

*Type Alias*: `*mut TAPE_SET_POSITION`



## winapi::um::winnt::PTAPE_WMI_OPERATIONS

*Type Alias*: `*mut TAPE_WMI_OPERATIONS`



## winapi::um::winnt::PTAPE_WRITE_MARKS

*Type Alias*: `*mut TAPE_WRITE_MARKS`



## winapi::um::winnt::PTERMINATION_HANDLER

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PTOKEN_ACCESS_INFORMATION

*Type Alias*: `*mut TOKEN_ACCESS_INFORMATION`



## winapi::um::winnt::PTOKEN_APPCONTAINER_INFORMATION

*Type Alias*: `*mut TOKEN_APPCONTAINER_INFORMATION`



## winapi::um::winnt::PTOKEN_AUDIT_POLICY

*Type Alias*: `*mut TOKEN_AUDIT_POLICY`



## winapi::um::winnt::PTOKEN_BNO_ISOLATION_INFORMATION

*Type Alias*: `*mut TOKEN_BNO_ISOLATION_INFORMATION`



## winapi::um::winnt::PTOKEN_CONTROL

*Type Alias*: `*mut TOKEN_CONTROL`



## winapi::um::winnt::PTOKEN_DEFAULT_DACL

*Type Alias*: `*mut TOKEN_DEFAULT_DACL`



## winapi::um::winnt::PTOKEN_DEVICE_CLAIMS

*Type Alias*: `*mut TOKEN_DEVICE_CLAIMS`



## winapi::um::winnt::PTOKEN_ELEVATION

*Type Alias*: `*mut TOKEN_ELEVATION`



## winapi::um::winnt::PTOKEN_ELEVATION_TYPE

*Type Alias*: `*mut TOKEN_ELEVATION_TYPE`



## winapi::um::winnt::PTOKEN_GROUPS

*Type Alias*: `*mut TOKEN_GROUPS`



## winapi::um::winnt::PTOKEN_GROUPS_AND_PRIVILEGES

*Type Alias*: `*mut TOKEN_GROUPS_AND_PRIVILEGES`



## winapi::um::winnt::PTOKEN_INFORMATION_CLASS

*Type Alias*: `*mut TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::PTOKEN_LINKED_TOKEN

*Type Alias*: `*mut TOKEN_LINKED_TOKEN`



## winapi::um::winnt::PTOKEN_MANDATORY_LABEL

*Type Alias*: `*mut TOKEN_MANDATORY_LABEL`



## winapi::um::winnt::PTOKEN_MANDATORY_POLICY

*Type Alias*: `*mut TOKEN_MANDATORY_POLICY`



## winapi::um::winnt::PTOKEN_ORIGIN

*Type Alias*: `*mut TOKEN_ORIGIN`



## winapi::um::winnt::PTOKEN_OWNER

*Type Alias*: `*mut TOKEN_OWNER`



## winapi::um::winnt::PTOKEN_PRIMARY_GROUP

*Type Alias*: `*mut TOKEN_PRIMARY_GROUP`



## winapi::um::winnt::PTOKEN_PRIVILEGES

*Type Alias*: `*mut TOKEN_PRIVILEGES`



## winapi::um::winnt::PTOKEN_SID_INFORMATION

*Type Alias*: `*mut TOKEN_SID_INFORMATION`



## winapi::um::winnt::PTOKEN_SOURCE

*Type Alias*: `*mut TOKEN_SOURCE`



## winapi::um::winnt::PTOKEN_STATISTICS

*Type Alias*: `*mut TOKEN_STATISTICS`



## winapi::um::winnt::PTOKEN_TYPE

*Type Alias*: `*mut TOKEN_TYPE`



## winapi::um::winnt::PTOKEN_USER

*Type Alias*: `*mut TOKEN_USER`



## winapi::um::winnt::PTOKEN_USER_CLAIMS

*Type Alias*: `*mut TOKEN_USER_CLAIMS`



## winapi::um::winnt::PTP_CALLBACK_ENVIRON

*Type Alias*: `*mut TP_CALLBACK_ENVIRON_V3`



## winapi::um::winnt::PTP_CALLBACK_INSTANCE

*Type Alias*: `*mut TP_CALLBACK_INSTANCE`



## winapi::um::winnt::PTP_CLEANUP_GROUP

*Type Alias*: `*mut TP_CLEANUP_GROUP`



## winapi::um::winnt::PTP_CLEANUP_GROUP_CANCEL_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PTP_IO

*Type Alias*: `*mut TP_IO`



## winapi::um::winnt::PTP_POOL

*Type Alias*: `*mut TP_POOL`



## winapi::um::winnt::PTP_POOL_STACK_INFORMATION

*Type Alias*: `*mut TP_POOL_STACK_INFORMATION`



## winapi::um::winnt::PTP_SIMPLE_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PTP_TIMER

*Type Alias*: `*mut TP_TIMER`



## winapi::um::winnt::PTP_TIMER_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PTP_VERSION

*Type Alias*: `*mut shared::minwindef::DWORD`



## winapi::um::winnt::PTP_WAIT

*Type Alias*: `*mut TP_WAIT`



## winapi::um::winnt::PTP_WAIT_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PTP_WORK

*Type Alias*: `*mut TP_WORK`



## winapi::um::winnt::PTP_WORK_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PTRANSACTIONMANAGER_BASIC_INFORMATION

*Type Alias*: `*mut TRANSACTIONMANAGER_BASIC_INFORMATION`



## winapi::um::winnt::PTRANSACTIONMANAGER_LOGPATH_INFORMATION

*Type Alias*: `*mut TRANSACTIONMANAGER_LOGPATH_INFORMATION`



## winapi::um::winnt::PTRANSACTIONMANAGER_LOG_INFORMATION

*Type Alias*: `*mut TRANSACTIONMANAGER_LOG_INFORMATION`



## winapi::um::winnt::PTRANSACTIONMANAGER_OLDEST_INFORMATION

*Type Alias*: `*mut TRANSACTIONMANAGER_OLDEST_INFORMATION`



## winapi::um::winnt::PTRANSACTIONMANAGER_RECOVERY_INFORMATION

*Type Alias*: `*mut TRANSACTIONMANAGER_RECOVERY_INFORMATION`



## winapi::um::winnt::PTRANSACTION_BASIC_INFORMATION

*Type Alias*: `*mut TRANSACTION_BASIC_INFORMATION`



## winapi::um::winnt::PTRANSACTION_BIND_INFORMATION

*Type Alias*: `*mut TRANSACTION_BIND_INFORMATION`



## winapi::um::winnt::PTRANSACTION_ENLISTMENTS_INFORMATION

*Type Alias*: `*mut TRANSACTION_ENLISTMENTS_INFORMATION`



## winapi::um::winnt::PTRANSACTION_ENLISTMENT_PAIR

*Type Alias*: `*mut TRANSACTION_ENLISTMENT_PAIR`



## winapi::um::winnt::PTRANSACTION_LIST_ENTRY

*Type Alias*: `*mut TRANSACTION_LIST_ENTRY`



## winapi::um::winnt::PTRANSACTION_LIST_INFORMATION

*Type Alias*: `*mut TRANSACTION_LIST_INFORMATION`



## winapi::um::winnt::PTRANSACTION_PROPERTIES_INFORMATION

*Type Alias*: `*mut TRANSACTION_PROPERTIES_INFORMATION`



## winapi::um::winnt::PTRANSACTION_SUPERIOR_ENLISTMENT_INFORMATION

*Type Alias*: `*mut TRANSACTION_SUPERIOR_ENLISTMENT_INFORMATION`



## winapi::um::winnt::PUCSCHAR

*Type Alias*: `*mut UCSCHAR`



## winapi::um::winnt::PUCSSTR

*Type Alias*: `*mut UCSCHAR`



## winapi::um::winnt::PULARGE_INTEGER

*Type Alias*: `*mut ULARGE_INTEGER`



## winapi::um::winnt::PULONGLONG

*Type Alias*: `*mut ULONGLONG`



## winapi::um::winnt::PUMS_CREATE_THREAD_ATTRIBUTES

*Type Alias*: `*mut UMS_CREATE_THREAD_ATTRIBUTES`



## winapi::um::winnt::PUNWIND_HISTORY_TABLE

*Type Alias*: `*mut UNWIND_HISTORY_TABLE`



## winapi::um::winnt::PUNWIND_HISTORY_TABLE_ENTRY

*Type Alias*: `*mut UNWIND_HISTORY_TABLE_ENTRY`



## winapi::um::winnt::PUNZWCH

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::PUSER_ACTIVITY_PRESENCE

*Type Alias*: `*mut USER_ACTIVITY_PRESENCE`



## winapi::um::winnt::PUUCSCHAR

*Type Alias*: `*mut UCSCHAR`



## winapi::um::winnt::PUUCSSTR

*Type Alias*: `*mut UCSCHAR`



## winapi::um::winnt::PUWSTR

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::PUZZWSTR

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::PVECTORED_EXCEPTION_HANDLER

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::PVOID

*Type Alias*: `*mut ctypes::c_void`



## winapi::um::winnt::PVOID64

*Type Alias*: `u64`



## winapi::um::winnt::PWCH

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::PWCHAR

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::PWOW64_ARCHITECTURE_INFORMATION

*Type Alias*: `*mut WOW64_ARCHITECTURE_INFORMATION`



## winapi::um::winnt::PWOW64_CONTEXT

*Type Alias*: `*mut WOW64_CONTEXT`



## winapi::um::winnt::PWOW64_DESCRIPTOR_TABLE_ENTRY

*Type Alias*: `*mut WOW64_DESCRIPTOR_TABLE_ENTRY`



## winapi::um::winnt::PWOW64_FLOATING_SAVE_AREA

*Type Alias*: `*mut WOW64_FLOATING_SAVE_AREA`



## winapi::um::winnt::PWOW64_LDT_ENTRY

*Type Alias*: `*mut WOW64_LDT_ENTRY`



## winapi::um::winnt::PWSTR

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::PXMM_SAVE_AREA32

*Type Alias*: `*mut XSAVE_FORMAT`



## winapi::um::winnt::PXSAVE_AREA

*Type Alias*: `*mut XSAVE_AREA`



## winapi::um::winnt::PXSAVE_AREA_HEADER

*Type Alias*: `*mut XSAVE_AREA_HEADER`



## winapi::um::winnt::PXSAVE_FORMAT

*Type Alias*: `*mut XSAVE_FORMAT`



## winapi::um::winnt::PXSTATE_CONFIGURATION

*Type Alias*: `*mut XSTATE_CONFIGURATION`



## winapi::um::winnt::PXSTATE_CONTEXT

*Type Alias*: `*mut XSTATE_CONTEXT`



## winapi::um::winnt::PXSTATE_FEATURE

*Type Alias*: `*mut XSTATE_FEATURE`



## winapi::um::winnt::PZPCSTR

*Type Alias*: `*mut PCSTR`



## winapi::um::winnt::PZPCWSTR

*Type Alias*: `*mut PCWSTR`



## winapi::um::winnt::PZPSTR

*Type Alias*: `*mut PSTR`



## winapi::um::winnt::PZPWSTR

*Type Alias*: `*mut PWSTR`



## winapi::um::winnt::PZZSTR

*Type Alias*: `*mut CHAR`



## winapi::um::winnt::PZZWSTR

*Type Alias*: `*mut WCHAR`



## winapi::um::winnt::PdcInvocation

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PhysicalPowerButtonPress

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PlatformIdleStates

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PlatformIdleVeto

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PlatformInformation

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PlatformRole

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PlatformRoleAppliancePC

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlatformRoleDesktop

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlatformRoleEnterpriseServer

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlatformRoleMaximum

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlatformRoleMobile

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlatformRolePerformanceServer

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlatformRoleSOHOServer

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlatformRoleSlate

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlatformRoleUnspecified

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlatformRoleWorkstation

*Constant*: `POWER_PLATFORM_ROLE`



## winapi::um::winnt::PlmPowerRequestCreate

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PoAc

*Constant*: `SYSTEM_POWER_CONDITION`



## winapi::um::winnt::PoConditionMaximum

*Constant*: `SYSTEM_POWER_CONDITION`



## winapi::um::winnt::PoDc

*Constant*: `SYSTEM_POWER_CONDITION`



## winapi::um::winnt::PoHot

*Constant*: `SYSTEM_POWER_CONDITION`



## winapi::um::winnt::PowerActionDisplayOff

*Constant*: `POWER_ACTION`



## winapi::um::winnt::PowerActionHibernate

*Constant*: `POWER_ACTION`



## winapi::um::winnt::PowerActionNone

*Constant*: `POWER_ACTION`



## winapi::um::winnt::PowerActionReserved

*Constant*: `POWER_ACTION`



## winapi::um::winnt::PowerActionShutdown

*Constant*: `POWER_ACTION`



## winapi::um::winnt::PowerActionShutdownOff

*Constant*: `POWER_ACTION`



## winapi::um::winnt::PowerActionShutdownReset

*Constant*: `POWER_ACTION`



## winapi::um::winnt::PowerActionSleep

*Constant*: `POWER_ACTION`



## winapi::um::winnt::PowerActionWarmEject

*Constant*: `POWER_ACTION`



## winapi::um::winnt::PowerDeviceD0

*Constant*: `DEVICE_POWER_STATE`



## winapi::um::winnt::PowerDeviceD1

*Constant*: `DEVICE_POWER_STATE`



## winapi::um::winnt::PowerDeviceD2

*Constant*: `DEVICE_POWER_STATE`



## winapi::um::winnt::PowerDeviceD3

*Constant*: `DEVICE_POWER_STATE`



## winapi::um::winnt::PowerDeviceMaximum

*Constant*: `DEVICE_POWER_STATE`



## winapi::um::winnt::PowerDeviceUnspecified

*Constant*: `DEVICE_POWER_STATE`



## winapi::um::winnt::PowerInformationInternal

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PowerInformationLevelMaximum

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PowerInformationLevelUnused0

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PowerMonitorDim

*Constant*: `MONITOR_DISPLAY_STATE`



## winapi::um::winnt::PowerMonitorOff

*Constant*: `MONITOR_DISPLAY_STATE`



## winapi::um::winnt::PowerMonitorOn

*Constant*: `MONITOR_DISPLAY_STATE`



## winapi::um::winnt::PowerRequestAction

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PowerRequestActionInternal

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PowerRequestAwayModeRequired

*Constant*: `POWER_REQUEST_TYPE`



## winapi::um::winnt::PowerRequestCreate

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PowerRequestDisplayRequired

*Constant*: `POWER_REQUEST_TYPE`



## winapi::um::winnt::PowerRequestExecutionRequired

*Constant*: `POWER_REQUEST_TYPE`



## winapi::um::winnt::PowerRequestSystemRequired

*Constant*: `POWER_REQUEST_TYPE`



## winapi::um::winnt::PowerSettingNotificationName

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PowerShutdownNotification

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::PowerSystemHibernate

*Constant*: `SYSTEM_POWER_STATE`



## winapi::um::winnt::PowerSystemMaximum

*Constant*: `SYSTEM_POWER_STATE`



## winapi::um::winnt::PowerSystemShutdown

*Constant*: `SYSTEM_POWER_STATE`



## winapi::um::winnt::PowerSystemSleeping1

*Constant*: `SYSTEM_POWER_STATE`



## winapi::um::winnt::PowerSystemSleeping2

*Constant*: `SYSTEM_POWER_STATE`



## winapi::um::winnt::PowerSystemSleeping3

*Constant*: `SYSTEM_POWER_STATE`



## winapi::um::winnt::PowerSystemUnspecified

*Constant*: `SYSTEM_POWER_STATE`



## winapi::um::winnt::PowerSystemWorking

*Constant*: `SYSTEM_POWER_STATE`



## winapi::um::winnt::PowerUserInactive

*Constant*: `USER_ACTIVITY_PRESENCE`



## winapi::um::winnt::PowerUserInvalid

*Constant*: `USER_ACTIVITY_PRESENCE`



## winapi::um::winnt::PowerUserMaximum

*Constant*: `USER_ACTIVITY_PRESENCE`



## winapi::um::winnt::PowerUserNotPresent

*Constant*: `USER_ACTIVITY_PRESENCE`



## winapi::um::winnt::PowerUserPresent

*Constant*: `USER_ACTIVITY_PRESENCE`



## winapi::um::winnt::ProcessASLRPolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessControlFlowGuardPolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessDEPPolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessDynamicCodePolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessExtensionPointDisablePolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessFontDisablePolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessImageLoadPolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessMitigationOptionsMask

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessSignaturePolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessStrictHandleCheckPolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessSystemCallDisablePolicy

*Constant*: `PROCESS_MITIGATION_POLICY`



## winapi::um::winnt::ProcessorCap

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorIdleDomains

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorIdleStates

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorIdleStatesHv

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorIdleVeto

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorInformation

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorInformationEx

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorLoad

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorPerfCapHv

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorPerfStates

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorPerfStatesHv

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorPowerPolicyAc

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorPowerPolicyCurrent

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorPowerPolicyDc

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorSetIdle

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorStateHandler

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ProcessorStateHandler2

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::QUOTA_LIMITS

*Struct*

**Fields:**
- `PagedPoolLimit: shared::basetsd::SIZE_T`
- `NonPagedPoolLimit: shared::basetsd::SIZE_T`
- `MinimumWorkingSetSize: shared::basetsd::SIZE_T`
- `MaximumWorkingSetSize: shared::basetsd::SIZE_T`
- `PagefileLimit: shared::basetsd::SIZE_T`
- `TimeLimit: LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> QUOTA_LIMITS`



## winapi::um::winnt::QUOTA_LIMITS_EX

*Struct*

**Fields:**
- `PagedPoolLimit: shared::basetsd::SIZE_T`
- `NonPagedPoolLimit: shared::basetsd::SIZE_T`
- `MinimumWorkingSetSize: shared::basetsd::SIZE_T`
- `MaximumWorkingSetSize: shared::basetsd::SIZE_T`
- `PagefileLimit: shared::basetsd::SIZE_T`
- `TimeLimit: LARGE_INTEGER`
- `WorkingSetLimit: shared::basetsd::SIZE_T`
- `Reserved2: shared::basetsd::SIZE_T`
- `Reserved3: shared::basetsd::SIZE_T`
- `Reserved4: shared::basetsd::SIZE_T`
- `Flags: shared::minwindef::DWORD`
- `CpuRateLimit: RATE_QUOTA_LIMIT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> QUOTA_LIMITS_EX`



## winapi::um::winnt::QUOTA_LIMITS_HARDWS_MAX_DISABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::QUOTA_LIMITS_HARDWS_MAX_ENABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::QUOTA_LIMITS_HARDWS_MIN_DISABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::QUOTA_LIMITS_HARDWS_MIN_ENABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::QUOTA_LIMITS_USE_DEFAULT_LIMITS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::QueryPotentialDripsConstraint

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::RATE_QUOTA_LIMIT

*Struct*

**Fields:**
- `RateData: shared::minwindef::DWORD`

**Methods:**

- `fn RatePercent(self: &Self) -> DWORD`
- `fn set_RatePercent(self: & mut Self, val: DWORD)`
- `fn Reserved0(self: &Self) -> DWORD`
- `fn set_Reserved0(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RATE_QUOTA_LIMIT`



## winapi::um::winnt::READ_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::READ_THREAD_PROFILING_FLAG_DISPATCHING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::READ_THREAD_PROFILING_FLAG_HARDWARE_COUNTERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_APP_HIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_APP_HIVE_OPEN_READ_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_BINARY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_BOOT_HIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_CREATED_NEW_KEY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_DWORD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_DWORD_BIG_ENDIAN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_DWORD_LITTLE_ENDIAN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_EXPAND_SZ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_FLUSH_HIVE_FILE_GROWTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_FORCE_RESTORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_FORCE_UNLOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_FULL_RESOURCE_DESCRIPTOR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_HIVE_EXACT_FILE_GROWTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_HIVE_NO_RM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_HIVE_SINGLE_LOG

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_IMMUTABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_LATEST_FORMAT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_LEGAL_CHANGE_FILTER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_LEGAL_OPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_LINK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_LOAD_HIVE_OPEN_HANDLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_MULTI_SZ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_NONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_NOTIFY_CHANGE_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_NOTIFY_CHANGE_LAST_SET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_NOTIFY_CHANGE_NAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_NOTIFY_CHANGE_SECURITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_NOTIFY_THREAD_AGNOSTIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_NO_COMPRESSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_NO_LAZY_FLUSH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPENED_EXISTING_KEY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPEN_LEGAL_OPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPEN_READ_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPTION_BACKUP_RESTORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPTION_CREATE_LINK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPTION_DONT_VIRTUALIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPTION_NON_VOLATILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPTION_OPEN_LINK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPTION_RESERVED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_OPTION_VOLATILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_PROCESS_PRIVATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_QWORD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_QWORD_LITTLE_ENDIAN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_REFRESH_HIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_RESOURCE_LIST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_RESOURCE_REQUIREMENTS_LIST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_STANDARD_FORMAT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_START_JOURNAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_SZ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_UNLOAD_LEGAL_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REG_WHOLE_HIVE_VOLATILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::REPARSE_GUID_DATA_BUFFER

*Struct*

**Fields:**
- `ReparseTag: shared::minwindef::DWORD`
- `ReparseDataLength: shared::minwindef::WORD`
- `Reserved: shared::minwindef::WORD`
- `ReparseGuid: shared::guiddef::GUID`
- `GenericReparseBuffer: REPARSE_GUID_DATA_BUFFER_GenericReparseBuffer`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REPARSE_GUID_DATA_BUFFER`



## winapi::um::winnt::REPARSE_GUID_DATA_BUFFER_GenericReparseBuffer

*Struct*

**Fields:**
- `DataBuffer: [shared::minwindef::BYTE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REPARSE_GUID_DATA_BUFFER_GenericReparseBuffer`



## winapi::um::winnt::RESOURCEMANAGER_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_BASIC_INFORMATION

*Struct*

**Fields:**
- `ResourceManagerId: shared::guiddef::GUID`
- `DescriptionLength: shared::minwindef::DWORD`
- `Description: [WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RESOURCEMANAGER_BASIC_INFORMATION`



## winapi::um::winnt::RESOURCEMANAGER_COMPLETE_PROPAGATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_COMPLETION_INFORMATION

*Struct*

**Fields:**
- `IoCompletionPortHandle: HANDLE`
- `CompletionKey: shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RESOURCEMANAGER_COMPLETION_INFORMATION`



## winapi::um::winnt::RESOURCEMANAGER_ENLIST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_GENERIC_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_GENERIC_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_GENERIC_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_GET_NOTIFICATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::winnt::RESOURCEMANAGER_QUERY_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_RECOVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_REGISTER_PROTOCOL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESOURCEMANAGER_SET_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RESUME_PERFORMANCE

*Struct*

**Fields:**
- `PostTimeMs: shared::minwindef::DWORD`
- `TotalResumeTimeMs: ULONGLONG`
- `ResumeCompleteTimestamp: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RESUME_PERFORMANCE`



## winapi::um::winnt::RTL_BARRIER

*Struct*

**Fields:**
- `Reserved1: shared::minwindef::DWORD`
- `Reserved2: shared::minwindef::DWORD`
- `Reserved3: [shared::basetsd::ULONG_PTR; 2]`
- `Reserved4: shared::minwindef::DWORD`
- `Reserved5: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BARRIER`



## winapi::um::winnt::RTL_CONDITION_VARIABLE

*Struct*

**Fields:**
- `Ptr: PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_CONDITION_VARIABLE`



## winapi::um::winnt::RTL_CONDITION_VARIABLE_INIT

*Constant*: `RTL_CONDITION_VARIABLE`



## winapi::um::winnt::RTL_CONDITION_VARIABLE_LOCKMODE_SHARED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RTL_CRITICAL_SECTION

*Struct*

**Fields:**
- `DebugInfo: PRTL_CRITICAL_SECTION_DEBUG`
- `LockCount: LONG`
- `RecursionCount: LONG`
- `OwningThread: HANDLE`
- `LockSemaphore: HANDLE`
- `SpinCount: shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_CRITICAL_SECTION`



## winapi::um::winnt::RTL_CRITICAL_SECTION_ALL_FLAG_BITS

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::RTL_CRITICAL_SECTION_DEBUG

*Struct*

**Fields:**
- `Type: shared::minwindef::WORD`
- `CreatorBackTraceIndex: shared::minwindef::WORD`
- `CriticalSection: *mut RTL_CRITICAL_SECTION`
- `ProcessLocksList: LIST_ENTRY`
- `EntryCount: shared::minwindef::DWORD`
- `ContentionCount: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`
- `CreatorBackTraceIndexHigh: shared::minwindef::WORD`
- `SpareWORD: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_CRITICAL_SECTION_DEBUG`



## winapi::um::winnt::RTL_CRITICAL_SECTION_DEBUG_FLAG_STATIC_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RTL_CRITICAL_SECTION_FLAG_DYNAMIC_SPIN

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::RTL_CRITICAL_SECTION_FLAG_NO_DEBUG_INFO

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::RTL_CRITICAL_SECTION_FLAG_RESERVED

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::RTL_CRITICAL_SECTION_FLAG_RESOURCE_TYPE

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::RTL_CRITICAL_SECTION_FLAG_STATIC_INIT

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::RTL_OSVERSIONINFOEXW

*Type Alias*: `OSVERSIONINFOEXW`



## winapi::um::winnt::RTL_OSVERSIONINFOW

*Type Alias*: `OSVERSIONINFOW`



## winapi::um::winnt::RTL_REFERENCE_COUNT

*Type Alias*: `shared::basetsd::LONG_PTR`



## winapi::um::winnt::RTL_REFERENCE_COUNT32

*Type Alias*: `LONG`



## winapi::um::winnt::RTL_RESOURCE_DEBUG

*Type Alias*: `RTL_CRITICAL_SECTION_DEBUG`



## winapi::um::winnt::RTL_RUN_ONCE

*Struct*

**Fields:**
- `Ptr: PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_RUN_ONCE`



## winapi::um::winnt::RTL_RUN_ONCE_ASYNC

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::RTL_RUN_ONCE_CHECK_ONLY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::RTL_RUN_ONCE_INIT

*Constant*: `RTL_RUN_ONCE`



## winapi::um::winnt::RTL_RUN_ONCE_INIT_FAILED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::RTL_SRWLOCK

*Struct*

**Fields:**
- `Ptr: PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_SRWLOCK`



## winapi::um::winnt::RTL_SRWLOCK_INIT

*Constant*: `RTL_SRWLOCK`



## winapi::um::winnt::RTL_UMS_SCHEDULER_REASON

*Type Alias*: `u32`



## winapi::um::winnt::RTL_UMS_THREAD_INFO_CLASS

*Type Alias*: `u32`



## winapi::um::winnt::RTL_UMS_VERSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RUNTIME_FUNCTION

*Type Alias*: `IMAGE_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::RUNTIME_FUNCTION_INDIRECT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::RecognizerType

*Constant*: `SERVICE_NODE_TYPE`



## winapi::um::winnt::RegisterSpmPowerSettings

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::RelationAll

*Constant*: `LOGICAL_PROCESSOR_RELATIONSHIP`



## winapi::um::winnt::RelationCache

*Constant*: `LOGICAL_PROCESSOR_RELATIONSHIP`



## winapi::um::winnt::RelationGroup

*Constant*: `LOGICAL_PROCESSOR_RELATIONSHIP`



## winapi::um::winnt::RelationNumaNode

*Constant*: `LOGICAL_PROCESSOR_RELATIONSHIP`



## winapi::um::winnt::RelationProcessorCore

*Constant*: `LOGICAL_PROCESSOR_RELATIONSHIP`



## winapi::um::winnt::RelationProcessorPackage

*Constant*: `LOGICAL_PROCESSOR_RELATIONSHIP`



## winapi::um::winnt::ReplacesCorHdrNumericDefines

*Type Alias*: `u32`



## winapi::um::winnt::ResourceManagerBasicInformation

*Constant*: `RESOURCEMANAGER_INFORMATION_CLASS`



## winapi::um::winnt::ResourceManagerCompletionInformation

*Constant*: `RESOURCEMANAGER_INFORMATION_CLASS`



## winapi::um::winnt::RtlAddFunctionTable

*Function*

```rust
fn RtlAddFunctionTable(FunctionTable: PRUNTIME_FUNCTION, EntryCount: DWORD, BaseAddress: DWORD64) -> BOOLEAN
```



## winapi::um::winnt::RtlAddGrowableFunctionTable

*Function*

```rust
fn RtlAddGrowableFunctionTable(DynamicTable: *mut PVOID, FunctionTable: PRUNTIME_FUNCTION, EntryCount: DWORD, MaximumEntryCount: DWORD, RangeBase: ULONG_PTR, RangeEnd: ULONG_PTR) -> DWORD
```



## winapi::um::winnt::RtlCaptureContext

*Function*

```rust
fn RtlCaptureContext(ContextRecord: PCONTEXT)
```



## winapi::um::winnt::RtlCaptureStackBackTrace

*Function*

```rust
fn RtlCaptureStackBackTrace(FramesToSkip: DWORD, FramesToCapture: DWORD, BackTrace: *mut PVOID, BackTraceHash: PDWORD) -> WORD
```



## winapi::um::winnt::RtlCompareMemory

*Function*

```rust
fn RtlCompareMemory(Source1: *const VOID, Source2: *const VOID, Length: SIZE_T) -> SIZE_T
```



## winapi::um::winnt::RtlConvertDeviceFamilyInfoToString

*Function*

```rust
fn RtlConvertDeviceFamilyInfoToString(pulDeviceFamilyBufferSize: PDWORD, pulDeviceFormBufferSize: PDWORD, DeviceFamily: PWSTR, DeviceForm: PWSTR) -> DWORD
```



## winapi::um::winnt::RtlCopyMemory

*Function*

```rust
fn RtlCopyMemory(Destination: *mut ctypes::c_void, Source: *const ctypes::c_void, Length: usize)
```



## winapi::um::winnt::RtlCrc32

*Function*

```rust
fn RtlCrc32(Buffer: *const c_void, Size: size_t, InitialCrc: DWORD) -> DWORD
```



## winapi::um::winnt::RtlCrc64

*Function*

```rust
fn RtlCrc64(Buffer: *const c_void, Size: size_t, InitialCrc: ULONGLONG) -> ULONGLONG
```



## winapi::um::winnt::RtlDeleteFunctionTable

*Function*

```rust
fn RtlDeleteFunctionTable(FunctionTable: PRUNTIME_FUNCTION) -> BOOLEAN
```



## winapi::um::winnt::RtlDeleteGrowableFunctionTable

*Function*

```rust
fn RtlDeleteGrowableFunctionTable(DynamicTable: PVOID)
```



## winapi::um::winnt::RtlFillMemory

*Function*

```rust
fn RtlFillMemory(Destination: *mut ctypes::c_void, Length: usize, Fill: u8)
```



## winapi::um::winnt::RtlFirstEntrySList

*Function*

```rust
fn RtlFirstEntrySList(ListHead: *const SLIST_HEADER) -> PSLIST_ENTRY
```



## winapi::um::winnt::RtlGetDeviceFamilyInfoEnum

*Function*

```rust
fn RtlGetDeviceFamilyInfoEnum(pullUAPInfo: *mut ULONGLONG, pulDeviceFamily: *mut DWORD, pulDeviceForm: *mut DWORD)
```



## winapi::um::winnt::RtlGetProductInfo

*Function*

```rust
fn RtlGetProductInfo(OSMajorVersion: DWORD, OSMinorVersion: DWORD, SpMajorVersion: DWORD, SpMinorVersion: DWORD, ReturnedProductType: PDWORD) -> BOOLEAN
```



## winapi::um::winnt::RtlGrowFunctionTable

*Function*

```rust
fn RtlGrowFunctionTable(DynamicTable: PVOID, NewEntryCount: DWORD)
```



## winapi::um::winnt::RtlInitializeSListHead

*Function*

```rust
fn RtlInitializeSListHead(ListHead: PSLIST_HEADER)
```



## winapi::um::winnt::RtlInstallFunctionTableCallback

*Function*

```rust
fn RtlInstallFunctionTableCallback(TableIdentifier: DWORD64, BaseAddress: DWORD64, Length: DWORD, Callback: PGET_RUNTIME_FUNCTION_CALLBACK, Context: PVOID, OutOfProcessCallbackDll: PCWSTR) -> BOOLEAN
```



## winapi::um::winnt::RtlInterlockedFlushSList

*Function*

```rust
fn RtlInterlockedFlushSList(ListHead: PSLIST_HEADER) -> PSLIST_ENTRY
```



## winapi::um::winnt::RtlInterlockedPopEntrySList

*Function*

```rust
fn RtlInterlockedPopEntrySList(ListHead: PSLIST_HEADER) -> PSLIST_ENTRY
```



## winapi::um::winnt::RtlInterlockedPushEntrySList

*Function*

```rust
fn RtlInterlockedPushEntrySList(ListHead: PSLIST_HEADER, ListEntry: PSLIST_ENTRY) -> PSLIST_ENTRY
```



## winapi::um::winnt::RtlInterlockedPushListSListEx

*Function*

```rust
fn RtlInterlockedPushListSListEx(ListHead: PSLIST_HEADER, ListEntry: PSLIST_ENTRY, ListEnd: PSLIST_ENTRY, Count: DWORD) -> PSLIST_ENTRY
```



## winapi::um::winnt::RtlLookupFunctionEntry

*Function*

```rust
fn RtlLookupFunctionEntry(ControlPc: DWORD64, ImageBase: PDWORD64, HistoryTable: PUNWIND_HISTORY_TABLE) -> PRUNTIME_FUNCTION
```



## winapi::um::winnt::RtlMoveMemory

*Function*

```rust
fn RtlMoveMemory(Destination: *mut ctypes::c_void, Source: *const ctypes::c_void, Length: usize)
```



## winapi::um::winnt::RtlOsDeploymentState

*Function*

```rust
fn RtlOsDeploymentState(Flags: DWORD) -> OS_DEPLOYEMENT_STATE_VALUES
```



## winapi::um::winnt::RtlPcToFileHeader

*Function*

```rust
fn RtlPcToFileHeader(PcValue: PVOID, BaseOfImage: *mut PVOID) -> PVOID
```



## winapi::um::winnt::RtlQueryDepthSList

*Function*

```rust
fn RtlQueryDepthSList(ListHead: PSLIST_HEADER) -> WORD
```



## winapi::um::winnt::RtlRestoreContext

*Function*

```rust
fn RtlRestoreContext(ContextRecord: PCONTEXT, ExceptionRecord: *mut EXCEPTION_RECORD)
```



## winapi::um::winnt::RtlSwitchedVVI

*Function*

```rust
fn RtlSwitchedVVI(VersionInfo: PRTL_OSVERSIONINFOEXW, TypeMask: DWORD, ConditionMask: ULONGLONG) -> DWORD
```



## winapi::um::winnt::RtlUnwind

*Function*

```rust
fn RtlUnwind(TargetFrame: PVOID, TargetIp: PVOID, ExceptionRecord: PEXCEPTION_RECORD, ReturnValue: PVOID)
```



## winapi::um::winnt::RtlUnwindEx

*Function*

```rust
fn RtlUnwindEx(TargetFrame: PVOID, TargetIp: PVOID, ExceptionRecord: PEXCEPTION_RECORD, ReturnValue: PVOID, ContextRecord: PCONTEXT, HistoryTable: PUNWIND_HISTORY_TABLE)
```



## winapi::um::winnt::RtlVirtualUnwind

*Function*

```rust
fn RtlVirtualUnwind(HandlerType: DWORD, ImageBase: DWORD64, ControlPc: DWORD64, FunctionEntry: PRUNTIME_FUNCTION, ContextRecord: PCONTEXT, HandlerData: *mut PVOID, EstablisherFrame: PDWORD64, ContextPointers: PKNONVOLATILE_CONTEXT_POINTERS) -> PEXCEPTION_ROUTINE
```



## winapi::um::winnt::RtlZeroMemory

*Function*

```rust
fn RtlZeroMemory(Destination: *mut ctypes::c_void, Length: usize)
```



## winapi::um::winnt::RunlevelInformationInActivationContext

*Constant*: `ACTIVATION_CONTEXT_INFO_CLASS`



## winapi::um::winnt::SACL_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::SANDBOX_INERT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SCOPE_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::SCOPE_TABLE

*Type Alias*: `SCOPE_TABLE_AMD64`



## winapi::um::winnt::SCOPE_TABLE_AMD64

*Struct*

**Fields:**
- `Count: shared::minwindef::DWORD`
- `ScopeRecord: [SCOPE_TABLE_AMD64_ScopeRecord; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SCOPE_TABLE_AMD64`



## winapi::um::winnt::SCOPE_TABLE_AMD64_ScopeRecord

*Struct*

**Fields:**
- `BeginAddress: shared::minwindef::DWORD`
- `EndAddress: shared::minwindef::DWORD`
- `HandlerAddress: shared::minwindef::DWORD`
- `JumpTarget: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SCOPE_TABLE_AMD64_ScopeRecord`



## winapi::um::winnt::SCOPE_TABLE_ARM64

*Struct*

**Fields:**
- `Count: shared::minwindef::DWORD`
- `ScopeRecord: [SCOPE_TABLE_ARM64_ScopeRecord; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SCOPE_TABLE_ARM64`



## winapi::um::winnt::SCOPE_TABLE_ARM64_ScopeRecord

*Struct*

**Fields:**
- `BeginAddress: shared::minwindef::DWORD`
- `EndAddress: shared::minwindef::DWORD`
- `HandlerAddress: shared::minwindef::DWORD`
- `JumpTarget: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SCOPE_TABLE_ARM64_ScopeRecord`



## winapi::um::winnt::SCRUB_DATA_INPUT

*Struct*

**Fields:**
- `Size: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`
- `MaximumIos: shared::minwindef::DWORD`
- `Reserved: [shared::minwindef::DWORD; 17]`
- `ResumeContext: [shared::minwindef::BYTE; 816]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SCRUB_DATA_INPUT`



## winapi::um::winnt::SCRUB_DATA_INPUT_FLAG_RESUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SCRUB_DATA_INPUT_FLAG_SKIP_IN_SYNC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SCRUB_DATA_INPUT_FLAG_SKIP_NON_INTEGRITY_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SCRUB_DATA_OUTPUT

*Struct*

**Fields:**
- `Size: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`
- `Status: shared::minwindef::DWORD`
- `ErrorFileOffset: ULONGLONG`
- `ErrorLength: ULONGLONG`
- `NumberOfBytesRepaired: ULONGLONG`
- `NumberOfBytesFailed: ULONGLONG`
- `InternalFileReference: ULONGLONG`
- `ResumeContextLength: shared::minwindef::WORD`
- `ParityExtentDataOffset: shared::minwindef::WORD`
- `Reserved: [shared::minwindef::DWORD; 5]`
- `ResumeContext: [shared::minwindef::BYTE; 816]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SCRUB_DATA_OUTPUT`



## winapi::um::winnt::SCRUB_DATA_OUTPUT_FLAG_INCOMPLETE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SCRUB_DATA_OUTPUT_FLAG_NON_USER_DATA_RANGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SCRUB_DATA_OUTPUT_FLAG_PARITY_EXTENT_DATA_RETURNED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SCRUB_DATA_OUTPUT_FLAG_RESUME_CONTEXT_LENGTH_SPECIFIED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SCRUB_PARITY_EXTENT

*Struct*

**Fields:**
- `Offset: LONGLONG`
- `Length: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SCRUB_PARITY_EXTENT`



## winapi::um::winnt::SCRUB_PARITY_EXTENT_DATA

*Struct*

**Fields:**
- `Size: shared::minwindef::WORD`
- `Flags: shared::minwindef::WORD`
- `NumberOfParityExtents: shared::minwindef::WORD`
- `MaximumNumberOfParityExtents: shared::minwindef::WORD`
- `ParityExtents: [SCRUB_PARITY_EXTENT; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SCRUB_PARITY_EXTENT_DATA`



## winapi::um::winnt::SECTION_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECTION_EXTEND_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECTION_MAP_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECTION_MAP_EXECUTE_EXPLICIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECTION_MAP_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECTION_MAP_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECTION_QUERY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_ANONYMOUS_LOGON_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_APPPOOL_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_APPPOOL_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_APP_PACKAGE_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_APP_PACKAGE_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_APP_PACKAGE_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_AUTHENTICATED_USER_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_AUTHENTICATION_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_AUTHENTICATION_AUTHORITY_ASSERTED_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_AUTHENTICATION_AUTHORITY_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_AUTHENTICATION_FRESH_KEY_AUTH_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_AUTHENTICATION_KEY_PROPERTY_ATTESTATION_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_AUTHENTICATION_KEY_PROPERTY_MFA_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_AUTHENTICATION_KEY_TRUST_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_AUTHENTICATION_SERVICE_ASSERTED_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_BATCH_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_BUILTIN_APP_PACKAGE_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_BUILTIN_CAPABILITY_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_BUILTIN_DOMAIN_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_BUILTIN_PACKAGE_ANY_PACKAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_BUILTIN_PACKAGE_ANY_RESTRICTED_PACKAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITIES

*Struct*

**Fields:**
- `AppContainerSid: PSID`
- `Capabilities: PSID_AND_ATTRIBUTES`
- `CapabilityCount: shared::minwindef::DWORD`
- `Reserved: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECURITY_CAPABILITIES`



## winapi::um::winnt::SECURITY_CAPABILITY_APPOINTMENTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_APP_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_CONTACTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_DOCUMENTS_LIBRARY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_ENTERPRISE_AUTHENTICATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_INTERNET_CLIENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_INTERNET_CLIENT_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_INTERNET_EXPLORER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_MUSIC_LIBRARY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_PICTURES_LIBRARY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_PRIVATE_NETWORK_CLIENT_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_REMOVABLE_STORAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_SHARED_USER_CERTIFICATES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CAPABILITY_VIDEOS_LIBRARY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CCG_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CHILD_PACKAGE_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CLOUD_INFRASTRUCTURE_SERVICES_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CLOUD_INFRASTRUCTURE_SERVICES_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_COM_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CONTEXT_TRACKING_MODE

*Type Alias*: `BOOLEAN`



## winapi::um::winnt::SECURITY_CREATOR_GROUP_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CREATOR_GROUP_SERVER_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CREATOR_OWNER_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CREATOR_OWNER_RIGHTS_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CREATOR_OWNER_SERVER_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CREATOR_SID_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_CRED_TYPE_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CRED_TYPE_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_CRED_TYPE_THIS_ORG_CERT_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_DASHOST_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_DASHOST_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_DESCRIPTOR

*Struct*

**Fields:**
- `Revision: shared::minwindef::BYTE`
- `Sbz1: shared::minwindef::BYTE`
- `Control: SECURITY_DESCRIPTOR_CONTROL`
- `Owner: PSID`
- `Group: PSID`
- `Sacl: PACL`
- `Dacl: PACL`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECURITY_DESCRIPTOR`



## winapi::um::winnt::SECURITY_DESCRIPTOR_CONTROL

*Type Alias*: `shared::minwindef::WORD`



## winapi::um::winnt::SECURITY_DESCRIPTOR_MIN_LENGTH

*Constant*: `usize`



## winapi::um::winnt::SECURITY_DESCRIPTOR_RELATIVE

*Struct*

**Fields:**
- `Revision: shared::minwindef::BYTE`
- `Sbz1: shared::minwindef::BYTE`
- `Control: SECURITY_DESCRIPTOR_CONTROL`
- `Owner: shared::minwindef::DWORD`
- `Group: shared::minwindef::DWORD`
- `Sacl: shared::minwindef::DWORD`
- `Dacl: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECURITY_DESCRIPTOR_RELATIVE`



## winapi::um::winnt::SECURITY_DESCRIPTOR_REVISION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_DESCRIPTOR_REVISION1

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_DIALUP_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_DYNAMIC_TRACKING

*Constant*: `BOOLEAN`



## winapi::um::winnt::SECURITY_ENTERPRISE_CONTROLLERS_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_ENTERPRISE_READONLY_CONTROLLERS_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_IMPERSONATION_LEVEL

*Type Alias*: `u32`



## winapi::um::winnt::SECURITY_INFORMATION

*Type Alias*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_INSTALLER_CAPABILITY_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_INSTALLER_GROUP_CAPABILITY_BASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_INSTALLER_GROUP_CAPABILITY_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_INTERACTIVE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_IUSER_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_LOCAL_ACCOUNT_AND_ADMIN_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_LOCAL_ACCOUNT_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_LOCAL_LOGON_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_LOCAL_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_LOCAL_SERVICE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_LOCAL_SID_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_LOCAL_SYSTEM_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_LOGON_IDS_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_LOGON_IDS_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MANDATORY_HIGH_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MANDATORY_LABEL_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_MANDATORY_LOW_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MANDATORY_MAXIMUM_USER_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MANDATORY_MEDIUM_PLUS_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MANDATORY_MEDIUM_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MANDATORY_SYSTEM_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MANDATORY_UNTRUSTED_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MAX_ALWAYS_FILTERED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MAX_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MAX_IMPERSONATION_LEVEL

*Constant*: `SECURITY_IMPERSONATION_LEVEL`



## winapi::um::winnt::SECURITY_MAX_SID_SIZE

*Constant*: `usize`



## winapi::um::winnt::SECURITY_MAX_SID_STRING_CHARACTERS

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SECURITY_MIN_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_MIN_IMPERSONATION_LEVEL

*Constant*: `SECURITY_IMPERSONATION_LEVEL`



## winapi::um::winnt::SECURITY_MIN_NEVER_FILTERED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_NETWORK_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_NETWORK_SERVICE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_NFS_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_NON_UNIQUE_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_NT_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_NT_NON_UNIQUE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_NT_NON_UNIQUE_SUB_AUTH_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_NULL_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_NULL_SID_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_OBJECT_AI_PARAMS

*Struct*

**Fields:**
- `Size: shared::minwindef::DWORD`
- `ConstraintMask: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECURITY_OBJECT_AI_PARAMS`



## winapi::um::winnt::SECURITY_OTHER_ORGANIZATION_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PACKAGE_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PACKAGE_DIGEST_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PACKAGE_NTLM_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PACKAGE_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PACKAGE_SCHANNEL_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PARENT_PACKAGE_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PRINCIPAL_SELF_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PROCESS_PROTECTION_LEVEL_APP_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PROCESS_PROTECTION_LEVEL_NONE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PROCESS_PROTECTION_LEVEL_WINDOWS_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PROCESS_PROTECTION_LEVEL_WINTCB_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PROCESS_PROTECTION_TYPE_FULL_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PROCESS_PROTECTION_TYPE_LITE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PROCESS_PROTECTION_TYPE_NONE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PROCESS_TRUST_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_PROCESS_TRUST_AUTHORITY_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_PROXY_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_QUALITY_OF_SERVICE

*Struct*

**Fields:**
- `Length: shared::minwindef::DWORD`
- `ImpersonationLevel: SECURITY_IMPERSONATION_LEVEL`
- `ContextTrackingMode: SECURITY_CONTEXT_TRACKING_MODE`
- `EffectiveOnly: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECURITY_QUALITY_OF_SERVICE`



## winapi::um::winnt::SECURITY_RDV_GFX_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_REMOTE_LOGON_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_RESERVED_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_RESOURCE_MANAGER_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_RESTRICTED_CODE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_SCOPED_POLICY_ID_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_SERVER_LOGON_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_SERVICE_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_SERVICE_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_SERVICE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_STATIC_TRACKING

*Constant*: `BOOLEAN`



## winapi::um::winnt::SECURITY_TASK_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_TERMINAL_SERVER_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_THIS_ORGANIZATION_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_TRUSTED_INSTALLER_RID1

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_TRUSTED_INSTALLER_RID2

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_TRUSTED_INSTALLER_RID3

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_TRUSTED_INSTALLER_RID4

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_TRUSTED_INSTALLER_RID5

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_UMFD_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_USERMANAGER_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_USERMANAGER_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_USERMODEDRIVERHOST_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_USERMODEDRIVERHOST_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_VIRTUALACCOUNT_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_VIRTUALSERVER_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_VIRTUALSERVER_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_WINDOWSMOBILE_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_WINDOW_MANAGER_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_WINRM_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_WINRM_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_WMIHOST_ID_BASE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_WMIHOST_ID_RID_COUNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_WORLD_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SECURITY_WORLD_SID_AUTHORITY

*Constant*: `[shared::minwindef::BYTE; 6]`



## winapi::um::winnt::SECURITY_WRITE_RESTRICTED_CODE_RID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_64K_PAGES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_COMMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_FILE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_IMAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_IMAGE_NO_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_LARGE_PAGES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_NOCACHE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_PROTECTED_IMAGE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_RESERVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEC_WRITECOMBINE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEF_AI_USE_EXTRA_PARAMS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_AVOID_OWNER_CHECK

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_AVOID_OWNER_RESTRICTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_AVOID_PRIVILEGE_CHECK

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_DACL_AUTO_INHERIT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_DEFAULT_DESCRIPTOR_FOR_OBJECT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_DEFAULT_GROUP_FROM_PARENT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_DEFAULT_OWNER_FROM_PARENT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_MACL_NO_EXECUTE_UP

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_MACL_NO_READ_UP

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_MACL_NO_WRITE_UP

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_MACL_VALID_FLAGS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEF_SACL_AUTO_INHERIT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::SEMAPHORE_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SEMAPHORE_MODIFY_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVERSILO_BASIC_INFORMATION

*Struct*

**Fields:**
- `ServiceSessionId: shared::minwindef::DWORD`
- `State: SERVERSILO_STATE`
- `ExitStatus: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SERVERSILO_BASIC_INFORMATION`



## winapi::um::winnt::SERVERSILO_INITING

*Constant*: `SERVERSILO_STATE`



## winapi::um::winnt::SERVERSILO_SHUTTING_DOWN

*Constant*: `SERVERSILO_STATE`



## winapi::um::winnt::SERVERSILO_STARTED

*Constant*: `SERVERSILO_STATE`



## winapi::um::winnt::SERVERSILO_STATE

*Type Alias*: `u32`



## winapi::um::winnt::SERVERSILO_TERMINATED

*Constant*: `SERVERSILO_STATE`



## winapi::um::winnt::SERVERSILO_TERMINATING

*Constant*: `SERVERSILO_STATE`



## winapi::um::winnt::SERVICE_ADAPTER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_AUTO_START

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_BOOT_START

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_DEMAND_START

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_DISABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_DRIVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_ERROR_CRITICAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_ERROR_IGNORE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_ERROR_NORMAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_ERROR_SEVERE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_ERROR_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::SERVICE_FILE_SYSTEM_DRIVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_INTERACTIVE_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_KERNEL_DRIVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_LOAD_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::SERVICE_NODE_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::SERVICE_PKG_SERVICE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_RECOGNIZER_DRIVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_SYSTEM_START

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_TYPE_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_USERSERVICE_INSTANCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_USER_OWN_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_USER_SERVICE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_USER_SHARE_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_WIN32

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_WIN32_OWN_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SERVICE_WIN32_SHARE_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SESSION_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SESSION_MODIFY_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SESSION_QUERY_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SET_POWER_SETTING_VALUE

*Struct*

**Fields:**
- `Version: shared::minwindef::DWORD`
- `Guid: shared::guiddef::GUID`
- `PowerCondition: SYSTEM_POWER_CONDITION`
- `DataLength: shared::minwindef::DWORD`
- `Data: [shared::minwindef::BYTE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SET_POWER_SETTING_VALUE`



## winapi::um::winnt::SE_ACCESS_REPLY

*Struct*

**Fields:**
- `Size: shared::minwindef::DWORD`
- `ResultListCount: shared::minwindef::DWORD`
- `GrantedAccess: PACCESS_MASK`
- `AccessStatus: shared::minwindef::PDWORD`
- `AccessReason: PACCESS_REASONS`
- `Privileges: *mut PPRIVILEGE_SET`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SE_ACCESS_REPLY`



## winapi::um::winnt::SE_ACCESS_REQUEST

*Struct*

**Fields:**
- `Size: shared::minwindef::DWORD`
- `SeSecurityDescriptor: PSE_SECURITY_DESCRIPTOR`
- `DesiredAccess: ACCESS_MASK`
- `PreviouslyGrantedAccess: ACCESS_MASK`
- `PrincipalSelfSid: PSID`
- `GenericMapping: PGENERIC_MAPPING`
- `ObjectTypeListCount: shared::minwindef::DWORD`
- `ObjectTypeList: POBJECT_TYPE_LIST`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SE_ACCESS_REQUEST`



## winapi::um::winnt::SE_ACTIVATE_AS_USER_CAPABILITY

*Constant*: `&'static str`



## winapi::um::winnt::SE_ASSIGNPRIMARYTOKEN_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_AUDIT_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_BACKUP_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_CHANGE_NOTIFY_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_CONSTRAINED_IMPERSONATION_CAPABILITY

*Constant*: `&'static str`



## winapi::um::winnt::SE_CREATE_GLOBAL_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_CREATE_PAGEFILE_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_CREATE_PERMANENT_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_CREATE_SYMBOLIC_LINK_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_CREATE_TOKEN_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_DACL_AUTO_INHERITED

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_DACL_AUTO_INHERIT_REQ

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_DACL_DEFAULTED

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_DACL_PRESENT

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_DACL_PROTECTED

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_DEBUG_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_DELEGATE_SESSION_USER_IMPERSONATE_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_DEVELOPMENT_MODE_NETWORK_CAPABILITY

*Constant*: `&'static str`



## winapi::um::winnt::SE_ENABLE_DELEGATION_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_GROUP_DEFAULTED

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_GROUP_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_GROUP_ENABLED_BY_DEFAULT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_GROUP_INTEGRITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_GROUP_INTEGRITY_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_GROUP_LOGON_ID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_GROUP_MANDATORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_GROUP_OWNER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_GROUP_RESOURCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_GROUP_USE_FOR_DENY_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_GROUP_VALID_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_IMAGE_SIGNATURE_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::SE_IMPERSONATE_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_IMPERSONATION_STATE

*Struct*

**Fields:**
- `Token: PACCESS_TOKEN`
- `CopyOnOpen: BOOLEAN`
- `EffectiveOnly: BOOLEAN`
- `Level: SECURITY_IMPERSONATION_LEVEL`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SE_IMPERSONATION_STATE`



## winapi::um::winnt::SE_INCREASE_QUOTA_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_INC_BASE_PRIORITY_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_INC_WORKING_SET_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_LEARNING_MODE_DATA_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::SE_LOAD_DRIVER_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_LOCK_MEMORY_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_MACHINE_ACCOUNT_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_MANAGE_VOLUME_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_MUMA_CAPABILITY

*Constant*: `&'static str`



## winapi::um::winnt::SE_OWNER_DEFAULTED

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_PRIVILEGE_ENABLED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_PRIVILEGE_ENABLED_BY_DEFAULT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_PRIVILEGE_REMOVED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_PRIVILEGE_USED_FOR_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_PRIVILEGE_VALID_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_PROF_SINGLE_PROCESS_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_RELABEL_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_REMOTE_SHUTDOWN_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_RESTORE_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_RM_CONTROL_VALID

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_SACL_AUTO_INHERITED

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_SACL_AUTO_INHERIT_REQ

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_SACL_DEFAULTED

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_SACL_PRESENT

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_SACL_PROTECTED

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_SECURITY_DESCRIPTOR

*Struct*

**Fields:**
- `Size: shared::minwindef::DWORD`
- `Flags: shared::minwindef::DWORD`
- `SecurityDescriptor: PSECURITY_DESCRIPTOR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SE_SECURITY_DESCRIPTOR`



## winapi::um::winnt::SE_SECURITY_DESCRIPTOR_FLAG_NO_ACCESS_FILTER_ACE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_SECURITY_DESCRIPTOR_FLAG_NO_LABEL_ACE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_SECURITY_DESCRIPTOR_FLAG_NO_OWNER_ACE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_SECURITY_DESCRIPTOR_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SE_SECURITY_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_SELF_RELATIVE

*Constant*: `SECURITY_DESCRIPTOR_CONTROL`



## winapi::um::winnt::SE_SESSION_IMPERSONATION_CAPABILITY

*Constant*: `&'static str`



## winapi::um::winnt::SE_SHUTDOWN_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_SID

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Sid(self: &Self) -> &SID`
- `fn Sid_mut(self: & mut Self) -> & mut SID`
- `fn Buffer(self: &Self) -> &[BYTE; 68]`
- `fn Buffer_mut(self: & mut Self) -> & mut [BYTE; 68]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SE_SID`



## winapi::um::winnt::SE_SIGNING_LEVEL

*Type Alias*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_ANTIMALWARE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_AUTHENTICODE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_CUSTOM_1

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_CUSTOM_2

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_CUSTOM_3

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_CUSTOM_4

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_CUSTOM_5

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_CUSTOM_6

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_CUSTOM_7

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_DYNAMIC_CODEGEN

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_ENTERPRISE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_MICROSOFT

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_STORE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_UNCHECKED

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_UNSIGNED

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_WINDOWS

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SIGNING_LEVEL_WINDOWS_TCB

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SE_SYNC_AGENT_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_SYSTEMTIME_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_SYSTEM_ENVIRONMENT_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_SYSTEM_PROFILE_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_TAKE_OWNERSHIP_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_TCB_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_TIME_ZONE_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_TOKEN_USER

*Struct*

**Fields:**
- `u1: SE_TOKEN_USER_u1`
- `u2: SE_TOKEN_USER_u2`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SE_TOKEN_USER`



## winapi::um::winnt::SE_TOKEN_USER_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn TokenUser(self: &Self) -> &TOKEN_USER`
- `fn TokenUser_mut(self: & mut Self) -> & mut TOKEN_USER`
- `fn User(self: &Self) -> &SID_AND_ATTRIBUTES`
- `fn User_mut(self: & mut Self) -> & mut SID_AND_ATTRIBUTES`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SE_TOKEN_USER_u1`



## winapi::um::winnt::SE_TOKEN_USER_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Sid(self: &Self) -> &SID`
- `fn Sid_mut(self: & mut Self) -> & mut SID`
- `fn Buffer(self: &Self) -> &[BYTE; 68]`
- `fn Buffer_mut(self: & mut Self) -> & mut [BYTE; 68]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SE_TOKEN_USER_u2`



## winapi::um::winnt::SE_TRUSTED_CREDMAN_ACCESS_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_UNDOCK_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SE_UNSOLICITED_INPUT_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SHARED_VIRTUAL_DISK_SUPPORT

*Struct*

**Fields:**
- `SharedVirtualDiskSupport: SharedVirtualDiskSupportType`
- `HandleState: SharedVirtualDiskHandleState`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SHARED_VIRTUAL_DISK_SUPPORT`



## winapi::um::winnt::SHORT

*Type Alias*: `ctypes::c_short`



## winapi::um::winnt::SID

*Struct*

**Fields:**
- `Revision: shared::minwindef::BYTE`
- `SubAuthorityCount: shared::minwindef::BYTE`
- `IdentifierAuthority: SID_IDENTIFIER_AUTHORITY`
- `SubAuthority: [shared::minwindef::DWORD; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SID`



## winapi::um::winnt::SID_AND_ATTRIBUTES

*Struct*

**Fields:**
- `Sid: PSID`
- `Attributes: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SID_AND_ATTRIBUTES`



## winapi::um::winnt::SID_AND_ATTRIBUTES_ARRAY

*Type Alias*: `SID_AND_ATTRIBUTES`



## winapi::um::winnt::SID_AND_ATTRIBUTES_HASH

*Struct*

**Fields:**
- `SidCount: shared::minwindef::DWORD`
- `SidAttr: PSID_AND_ATTRIBUTES`
- `Hash: [SID_HASH_ENTRY; 32]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SID_AND_ATTRIBUTES_HASH`



## winapi::um::winnt::SID_HASH_ENTRY

*Type Alias*: `shared::basetsd::ULONG_PTR`



## winapi::um::winnt::SID_HASH_SIZE

*Constant*: `usize`



## winapi::um::winnt::SID_IDENTIFIER_AUTHORITY

*Struct*

**Fields:**
- `Value: [shared::minwindef::BYTE; 6]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SID_IDENTIFIER_AUTHORITY`



## winapi::um::winnt::SID_MAX_SUB_AUTHORITIES

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SID_NAME_USE

*Type Alias*: `u32`



## winapi::um::winnt::SID_RECOMMENDED_SUB_AUTHORITIES

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SID_REVISION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SILOOBJECT_BASIC_INFORMATION

*Struct*

**Fields:**
- `SiloId: shared::minwindef::DWORD`
- `SiloParentId: shared::minwindef::DWORD`
- `NumberOfProcesses: shared::minwindef::DWORD`
- `IsInServerSilo: BOOLEAN`
- `Reserved: [shared::minwindef::BYTE; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SILOOBJECT_BASIC_INFORMATION`



## winapi::um::winnt::SINGLE_LIST_ENTRY

*Struct*

**Fields:**
- `Next: *mut SINGLE_LIST_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SINGLE_LIST_ENTRY`



## winapi::um::winnt::SIZEOF_RFPO_DATA

*Constant*: `usize`



## winapi::um::winnt::SLIST_ENTRY

*Struct*

**Fields:**
- `Next: *mut SLIST_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SLIST_ENTRY`



## winapi::um::winnt::SLIST_HEADER

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s(self: &Self) -> &SLIST_HEADER_s`
- `fn s_mut(self: & mut Self) -> & mut SLIST_HEADER_s`
- `fn HeaderX64(self: &Self) -> &SLIST_HEADER_HeaderX64`
- `fn HeaderX64_mut(self: & mut Self) -> & mut SLIST_HEADER_HeaderX64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SLIST_HEADER`



## winapi::um::winnt::SLIST_HEADER_HeaderX64

*Struct*

**Fields:**
- `BitFields1: ULONGLONG`
- `BitFields2: ULONGLONG`

**Methods:**

- `fn Depth(self: &Self) -> ULONGLONG`
- `fn set_Depth(self: & mut Self, val: ULONGLONG)`
- `fn Sequence(self: &Self) -> ULONGLONG`
- `fn set_Sequence(self: & mut Self, val: ULONGLONG)`
- `fn Reserved(self: &Self) -> ULONGLONG`
- `fn set_Reserved(self: & mut Self, val: ULONGLONG)`
- `fn NextEntry(self: &Self) -> ULONGLONG`
- `fn set_NextEntry(self: & mut Self, val: ULONGLONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SLIST_HEADER_HeaderX64`



## winapi::um::winnt::SLIST_HEADER_s

*Struct*

**Fields:**
- `Alignment: ULONGLONG`
- `Region: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SLIST_HEADER_s`



## winapi::um::winnt::SMB_CCF_APP_INSTANCE_EA_NAME

*Constant*: `&'static str`



## winapi::um::winnt::SORTIDFROMLCID

*Function*

```rust
fn SORTIDFROMLCID(lcid: LCID) -> shared::minwindef::WORD
```



## winapi::um::winnt::SORTVERSIONFROMLCID

*Function*

```rust
fn SORTVERSIONFROMLCID(lcid: LCID) -> shared::minwindef::WORD
```



## winapi::um::winnt::SORT_CHINESE_BIG5

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_CHINESE_BOPOMOFO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_CHINESE_PRC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_CHINESE_PRCP

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_CHINESE_RADICALSTROKE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_CHINESE_UNICODE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_DEFAULT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_GEORGIAN_MODERN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_GEORGIAN_TRADITIONAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_GERMAN_PHONE_BOOK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_HUNGARIAN_DEFAULT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_HUNGARIAN_TECHNICAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_INVARIANT_MATH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_JAPANESE_RADICALSTROKE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_JAPANESE_UNICODE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_JAPANESE_XJIS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_KOREAN_KSC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SORT_KOREAN_UNICODE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SPECIFIC_RIGHTS_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STANDARD_RIGHTS_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STANDARD_RIGHTS_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STANDARD_RIGHTS_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STANDARD_RIGHTS_REQUIRED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STANDARD_RIGHTS_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_ABANDONED_WAIT_0

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_ACCESS_VIOLATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_ARRAY_BOUNDS_EXCEEDED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_ASSERTION_FAILURE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_BREAKPOINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_CONTROL_C_EXIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_DATATYPE_MISALIGNMENT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_DLL_INIT_FAILED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_DLL_NOT_FOUND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_ENTRYPOINT_NOT_FOUND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FATAL_APP_EXIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FLOAT_DENORMAL_OPERAND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FLOAT_DIVIDE_BY_ZERO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FLOAT_INEXACT_RESULT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FLOAT_INVALID_OPERATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FLOAT_MULTIPLE_FAULTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FLOAT_MULTIPLE_TRAPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FLOAT_OVERFLOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FLOAT_STACK_CHECK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_FLOAT_UNDERFLOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_GUARD_PAGE_VIOLATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_HEAP_CORRUPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_ILLEGAL_INSTRUCTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_INTEGER_DIVIDE_BY_ZERO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_INTEGER_OVERFLOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_INVALID_CRUNTIME_PARAMETER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_INVALID_DISPOSITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_INVALID_HANDLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_INVALID_PARAMETER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_IN_PAGE_ERROR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_LONGJUMP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_NONCONTINUABLE_EXCEPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_NO_MEMORY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_ORDINAL_NOT_FOUND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_PENDING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_PRIVILEGED_INSTRUCTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_REG_NAT_CONSUMPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_SEGMENT_NOTIFICATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_SINGLE_STEP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_STACK_BUFFER_OVERRUN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_STACK_OVERFLOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_SXS_EARLY_DEACTIVATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_SXS_INVALID_DEACTIVATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_TIMEOUT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_UNWIND_CONSOLIDATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_USER_APC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::STATUS_WAIT_0

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SUBLANGID

*Function*

```rust
fn SUBLANGID(lgid: LANGID) -> shared::minwindef::WORD
```



## winapi::um::winnt::SUBLANG_AFRIKAANS_SOUTH_AFRICA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ALBANIAN_ALBANIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ALSATIAN_FRANCE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_AMHARIC_ETHIOPIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_ALGERIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_BAHRAIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_EGYPT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_IRAQ

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_JORDAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_KUWAIT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_LEBANON

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_LIBYA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_MOROCCO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_OMAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_QATAR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_SAUDI_ARABIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_SYRIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_TUNISIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_UAE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARABIC_YEMEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ARMENIAN_ARMENIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ASSAMESE_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_AZERBAIJANI_AZERBAIJAN_CYRILLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_AZERBAIJANI_AZERBAIJAN_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_AZERI_CYRILLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_AZERI_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BANGLA_BANGLADESH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BANGLA_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BASHKIR_RUSSIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BASQUE_BASQUE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BELARUSIAN_BELARUS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BENGALI_BANGLADESH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BENGALI_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BOSNIAN_BOSNIA_HERZEGOVINA_CYRILLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BOSNIAN_BOSNIA_HERZEGOVINA_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BRETON_FRANCE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_BULGARIAN_BULGARIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CATALAN_CATALAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CENTRAL_KURDISH_IRAQ

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CHEROKEE_CHEROKEE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CHINESE_HONGKONG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CHINESE_MACAU

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CHINESE_SIMPLIFIED

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CHINESE_SINGAPORE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CHINESE_TRADITIONAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CORSICAN_FRANCE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CROATIAN_BOSNIA_HERZEGOVINA_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CROATIAN_CROATIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CUSTOM_DEFAULT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CUSTOM_UNSPECIFIED

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_CZECH_CZECH_REPUBLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_DANISH_DENMARK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_DARI_AFGHANISTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_DEFAULT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_DIVEHI_MALDIVES

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_DUTCH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_DUTCH_BELGIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_AUS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_BELIZE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_CAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_CARIBBEAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_EIRE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_JAMAICA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_MALAYSIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_NZ

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_PHILIPPINES

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_SINGAPORE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_SOUTH_AFRICA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_TRINIDAD

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_UK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_US

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ENGLISH_ZIMBABWE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ESTONIAN_ESTONIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FAEROESE_FAROE_ISLANDS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FILIPINO_PHILIPPINES

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FINNISH_FINLAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FRENCH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FRENCH_BELGIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FRENCH_CANADIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FRENCH_LUXEMBOURG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FRENCH_MONACO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FRENCH_SWISS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FRISIAN_NETHERLANDS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_FULAH_SENEGAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GALICIAN_GALICIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GEORGIAN_GEORGIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GERMAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GERMAN_AUSTRIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GERMAN_LIECHTENSTEIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GERMAN_LUXEMBOURG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GERMAN_SWISS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GREEK_GREECE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GREENLANDIC_GREENLAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_GUJARATI_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_HAUSA_NIGERIA_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_HAWAIIAN_US

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_HEBREW_ISRAEL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_HINDI_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_HUNGARIAN_HUNGARY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ICELANDIC_ICELAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_IGBO_NIGERIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_INDONESIAN_INDONESIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_INUKTITUT_CANADA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_INUKTITUT_CANADA_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_IRISH_IRELAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ITALIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ITALIAN_SWISS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_JAPANESE_JAPAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KANNADA_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KASHMIRI_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KASHMIRI_SASIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KAZAK_KAZAKHSTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KHMER_CAMBODIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KICHE_GUATEMALA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KINYARWANDA_RWANDA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KONKANI_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KOREAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_KYRGYZ_KYRGYZSTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_LAO_LAO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_LATVIAN_LATVIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_LITHUANIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_LOWER_SORBIAN_GERMANY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_LUXEMBOURGISH_LUXEMBOURG

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MACEDONIAN_MACEDONIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MALAYALAM_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MALAY_BRUNEI_DARUSSALAM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MALAY_MALAYSIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MALTESE_MALTA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MAORI_NEW_ZEALAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MAPUDUNGUN_CHILE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MARATHI_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MOHAWK_MOHAWK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MONGOLIAN_CYRILLIC_MONGOLIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_MONGOLIAN_PRC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_NEPALI_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_NEPALI_NEPAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_NEUTRAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_NORWEGIAN_BOKMAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_NORWEGIAN_NYNORSK

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_OCCITAN_FRANCE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ODIA_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ORIYA_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_PASHTO_AFGHANISTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_PERSIAN_IRAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_POLISH_POLAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_PORTUGUESE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_PORTUGUESE_BRAZILIAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_PULAR_SENEGAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_PUNJABI_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_PUNJABI_PAKISTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_QUECHUA_BOLIVIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_QUECHUA_ECUADOR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_QUECHUA_PERU

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ROMANIAN_ROMANIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ROMANSH_SWITZERLAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_RUSSIAN_RUSSIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAKHA_RUSSIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAMI_INARI_FINLAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAMI_LULE_NORWAY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAMI_LULE_SWEDEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAMI_NORTHERN_FINLAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAMI_NORTHERN_NORWAY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAMI_NORTHERN_SWEDEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAMI_SKOLT_FINLAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAMI_SOUTHERN_NORWAY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SAMI_SOUTHERN_SWEDEN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SANSKRIT_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SCOTTISH_GAELIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SERBIAN_BOSNIA_HERZEGOVINA_CYRILLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SERBIAN_BOSNIA_HERZEGOVINA_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SERBIAN_CROATIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SERBIAN_CYRILLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SERBIAN_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SERBIAN_MONTENEGRO_CYRILLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SERBIAN_MONTENEGRO_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SERBIAN_SERBIA_CYRILLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SERBIAN_SERBIA_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SINDHI_AFGHANISTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SINDHI_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SINDHI_PAKISTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SINHALESE_SRI_LANKA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SLOVAK_SLOVAKIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SLOVENIAN_SLOVENIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SOTHO_NORTHERN_SOUTH_AFRICA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_ARGENTINA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_BOLIVIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_CHILE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_COLOMBIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_COSTA_RICA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_DOMINICAN_REPUBLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_ECUADOR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_EL_SALVADOR

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_GUATEMALA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_HONDURAS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_MEXICAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_MODERN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_NICARAGUA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_PANAMA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_PARAGUAY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_PERU

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_PUERTO_RICO

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_URUGUAY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_US

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SPANISH_VENEZUELA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SWAHILI_KENYA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SWEDISH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SWEDISH_FINLAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SYRIAC_SYRIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_SYS_DEFAULT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TAJIK_TAJIKISTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TAMAZIGHT_ALGERIA_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TAMAZIGHT_MOROCCO_TIFINAGH

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TAMIL_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TAMIL_SRI_LANKA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TATAR_RUSSIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TELUGU_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_THAI_THAILAND

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TIBETAN_PRC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TIGRIGNA_ERITREA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TIGRINYA_ERITREA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TIGRINYA_ETHIOPIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TSWANA_BOTSWANA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TSWANA_SOUTH_AFRICA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TURKISH_TURKEY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_TURKMEN_TURKMENISTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_UIGHUR_PRC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_UI_CUSTOM_DEFAULT

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_UKRAINIAN_UKRAINE

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_UPPER_SORBIAN_GERMANY

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_URDU_INDIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_URDU_PAKISTAN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_UZBEK_CYRILLIC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_UZBEK_LATIN

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_VALENCIAN_VALENCIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_VIETNAMESE_VIETNAM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_WELSH_UNITED_KINGDOM

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_WOLOF_SENEGAL

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_XHOSA_SOUTH_AFRICA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_YAKUT_RUSSIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_YI_PRC

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_YORUBA_NIGERIA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUBLANG_ZULU_SOUTH_AFRICA

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::SUCCESSFUL_ACCESS_ACE_FLAG

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SUPPORTED_OS_INFO

*Struct*

**Fields:**
- `MajorVersion: shared::minwindef::WORD`
- `MinorVersion: shared::minwindef::WORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SUPPORTED_OS_INFO`



## winapi::um::winnt::SYNCHRONIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::SYSTEM_ACCESS_FILTER_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ACCESS_FILTER_ACE`



## winapi::um::winnt::SYSTEM_ACCESS_FILTER_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_ACCESS_FILTER_NOCONSTRAINT_MASK

*Constant*: `ACCESS_MASK`



## winapi::um::winnt::SYSTEM_ACCESS_FILTER_VALID_MASK

*Constant*: `ACCESS_MASK`



## winapi::um::winnt::SYSTEM_ALARM_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ALARM_ACE`



## winapi::um::winnt::SYSTEM_ALARM_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_ALARM_CALLBACK_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ALARM_CALLBACK_ACE`



## winapi::um::winnt::SYSTEM_ALARM_CALLBACK_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_ALARM_CALLBACK_OBJECT_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `Flags: shared::minwindef::DWORD`
- `ObjectType: shared::guiddef::GUID`
- `InheritedObjectType: shared::guiddef::GUID`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ALARM_CALLBACK_OBJECT_ACE`



## winapi::um::winnt::SYSTEM_ALARM_CALLBACK_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_ALARM_OBJECT_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `Flags: shared::minwindef::DWORD`
- `ObjectType: shared::guiddef::GUID`
- `InheritedObjectType: shared::guiddef::GUID`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ALARM_OBJECT_ACE`



## winapi::um::winnt::SYSTEM_ALARM_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_AUDIT_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_AUDIT_ACE`



## winapi::um::winnt::SYSTEM_AUDIT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_AUDIT_CALLBACK_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_AUDIT_CALLBACK_ACE`



## winapi::um::winnt::SYSTEM_AUDIT_CALLBACK_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_AUDIT_CALLBACK_OBJECT_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `Flags: shared::minwindef::DWORD`
- `ObjectType: shared::guiddef::GUID`
- `InheritedObjectType: shared::guiddef::GUID`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_AUDIT_CALLBACK_OBJECT_ACE`



## winapi::um::winnt::SYSTEM_AUDIT_CALLBACK_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_AUDIT_OBJECT_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `Flags: shared::minwindef::DWORD`
- `ObjectType: shared::guiddef::GUID`
- `InheritedObjectType: shared::guiddef::GUID`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_AUDIT_OBJECT_ACE`



## winapi::um::winnt::SYSTEM_AUDIT_OBJECT_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_BATTERY_STATE

*Struct*

**Fields:**
- `AcOnLine: BOOLEAN`
- `BatteryPresent: BOOLEAN`
- `Charging: BOOLEAN`
- `Discharging: BOOLEAN`
- `Spare1: [BOOLEAN; 3]`
- `Tag: shared::minwindef::BYTE`
- `MaxCapacity: shared::minwindef::DWORD`
- `RemainingCapacity: shared::minwindef::DWORD`
- `Rate: shared::minwindef::DWORD`
- `EstimatedTime: shared::minwindef::DWORD`
- `DefaultAlert1: shared::minwindef::DWORD`
- `DefaultAlert2: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BATTERY_STATE`



## winapi::um::winnt::SYSTEM_CACHE_ALIGNMENT_SIZE

*Constant*: `usize`



## winapi::um::winnt::SYSTEM_CPU_SET_INFORMATION

*Struct*

**Fields:**
- `Size: shared::minwindef::DWORD`
- `Type: CPU_SET_INFORMATION_TYPE`
- `CpuSet: SYSTEM_CPU_SET_INFORMATION_CpuSet`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CPU_SET_INFORMATION`



## winapi::um::winnt::SYSTEM_CPU_SET_INFORMATION_ALLOCATED

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_CPU_SET_INFORMATION_ALLOCATED_TO_TARGET_PROCESS

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_CPU_SET_INFORMATION_CpuSet

*Struct*

**Fields:**
- `Id: shared::minwindef::DWORD`
- `Group: shared::minwindef::WORD`
- `LogicalProcessorIndex: shared::minwindef::BYTE`
- `CoreIndex: shared::minwindef::BYTE`
- `LastLevelCacheIndex: shared::minwindef::BYTE`
- `NumaNodeIndex: shared::minwindef::BYTE`
- `EfficiencyClass: shared::minwindef::BYTE`
- `AllFlags: shared::minwindef::BYTE`
- `Reserved: shared::minwindef::DWORD`
- `AllocationTag: shared::basetsd::DWORD64`

**Methods:**

- `fn Parked(self: &Self) -> BYTE`
- `fn set_Parked(self: & mut Self, val: BYTE)`
- `fn Allocated(self: &Self) -> BYTE`
- `fn set_Allocated(self: & mut Self, val: BYTE)`
- `fn AllocatedToTargetProcess(self: &Self) -> BYTE`
- `fn set_AllocatedToTargetProcess(self: & mut Self, val: BYTE)`
- `fn RealTime(self: &Self) -> BYTE`
- `fn set_RealTime(self: & mut Self, val: BYTE)`
- `fn ReservedFlags(self: &Self) -> BYTE`
- `fn set_ReservedFlags(self: & mut Self, val: BYTE)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CPU_SET_INFORMATION_CpuSet`



## winapi::um::winnt::SYSTEM_CPU_SET_INFORMATION_PARKED

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_CPU_SET_INFORMATION_REALTIME

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_LOGICAL_PROCESSOR_INFORMATION

*Struct*

**Fields:**
- `ProcessorMask: shared::basetsd::ULONG_PTR`
- `Relationship: LOGICAL_PROCESSOR_RELATIONSHIP`
- `u: SYSTEM_LOGICAL_PROCESSOR_INFORMATION_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_LOGICAL_PROCESSOR_INFORMATION`



## winapi::um::winnt::SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX

*Struct*

**Fields:**
- `Relationship: LOGICAL_PROCESSOR_RELATIONSHIP`
- `Size: shared::minwindef::DWORD`
- `u: SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX`



## winapi::um::winnt::SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Processor(self: &Self) -> &PROCESSOR_RELATIONSHIP`
- `fn Processor_mut(self: & mut Self) -> & mut PROCESSOR_RELATIONSHIP`
- `fn NumaNode(self: &Self) -> &NUMA_NODE_RELATIONSHIP`
- `fn NumaNode_mut(self: & mut Self) -> & mut NUMA_NODE_RELATIONSHIP`
- `fn Cache(self: &Self) -> &CACHE_RELATIONSHIP`
- `fn Cache_mut(self: & mut Self) -> & mut CACHE_RELATIONSHIP`
- `fn Group(self: &Self) -> &GROUP_RELATIONSHIP`
- `fn Group_mut(self: & mut Self) -> & mut GROUP_RELATIONSHIP`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX_u`



## winapi::um::winnt::SYSTEM_LOGICAL_PROCESSOR_INFORMATION_NumaNode

*Struct*

**Fields:**
- `NodeNumber: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_LOGICAL_PROCESSOR_INFORMATION_NumaNode`



## winapi::um::winnt::SYSTEM_LOGICAL_PROCESSOR_INFORMATION_ProcessorCore

*Struct*

**Fields:**
- `Flags: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_LOGICAL_PROCESSOR_INFORMATION_ProcessorCore`



## winapi::um::winnt::SYSTEM_LOGICAL_PROCESSOR_INFORMATION_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn ProcessorCore(self: &Self) -> &SYSTEM_LOGICAL_PROCESSOR_INFORMATION_ProcessorCore`
- `fn ProcessorCore_mut(self: & mut Self) -> & mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION_ProcessorCore`
- `fn NumaNode(self: &Self) -> &SYSTEM_LOGICAL_PROCESSOR_INFORMATION_NumaNode`
- `fn NumaNode_mut(self: & mut Self) -> & mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION_NumaNode`
- `fn Cache(self: &Self) -> &CACHE_DESCRIPTOR`
- `fn Cache_mut(self: & mut Self) -> & mut CACHE_DESCRIPTOR`
- `fn Reserved(self: &Self) -> &[ULONGLONG; 2]`
- `fn Reserved_mut(self: & mut Self) -> & mut [ULONGLONG; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_LOGICAL_PROCESSOR_INFORMATION_u`



## winapi::um::winnt::SYSTEM_LUID

*Constant*: `LUID`



## winapi::um::winnt::SYSTEM_MANDATORY_LABEL_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_MANDATORY_LABEL_ACE`



## winapi::um::winnt::SYSTEM_MANDATORY_LABEL_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_MANDATORY_LABEL_NO_EXECUTE_UP

*Constant*: `ACCESS_MASK`



## winapi::um::winnt::SYSTEM_MANDATORY_LABEL_NO_READ_UP

*Constant*: `ACCESS_MASK`



## winapi::um::winnt::SYSTEM_MANDATORY_LABEL_NO_WRITE_UP

*Constant*: `ACCESS_MASK`



## winapi::um::winnt::SYSTEM_MANDATORY_LABEL_VALID_MASK

*Constant*: `ACCESS_MASK`



## winapi::um::winnt::SYSTEM_POWER_CAPABILITIES

*Struct*

**Fields:**
- `PowerButtonPresent: BOOLEAN`
- `SleepButtonPresent: BOOLEAN`
- `LidPresent: BOOLEAN`
- `SystemS1: BOOLEAN`
- `SystemS2: BOOLEAN`
- `SystemS3: BOOLEAN`
- `SystemS4: BOOLEAN`
- `SystemS5: BOOLEAN`
- `HiberFilePresent: BOOLEAN`
- `FullWake: BOOLEAN`
- `VideoDimPresent: BOOLEAN`
- `ApmPresent: BOOLEAN`
- `UpsPresent: BOOLEAN`
- `ThermalControl: BOOLEAN`
- `ProcessorThrottle: BOOLEAN`
- `ProcessorMinThrottle: shared::minwindef::BYTE`
- `ProcessorMaxThrottle: shared::minwindef::BYTE`
- `FastSystemS4: BOOLEAN`
- `Hiberboot: BOOLEAN`
- `WakeAlarmPresent: BOOLEAN`
- `AoAc: BOOLEAN`
- `DiskSpinDown: BOOLEAN`
- `HiberFileType: shared::minwindef::BYTE`
- `AoAcConnectivitySupported: BOOLEAN`
- `spare3: [shared::minwindef::BYTE; 6]`
- `SystemBatteriesPresent: BOOLEAN`
- `BatteriesAreShortTerm: BOOLEAN`
- `BatteryScale: [BATTERY_REPORTING_SCALE; 3]`
- `AcOnLineWake: SYSTEM_POWER_STATE`
- `SoftLidWake: SYSTEM_POWER_STATE`
- `RtcWake: SYSTEM_POWER_STATE`
- `MinDeviceWakeState: SYSTEM_POWER_STATE`
- `DefaultLowLatencyWake: SYSTEM_POWER_STATE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POWER_CAPABILITIES`



## winapi::um::winnt::SYSTEM_POWER_CONDITION

*Type Alias*: `u32`



## winapi::um::winnt::SYSTEM_POWER_LEVEL

*Struct*

**Fields:**
- `Enable: BOOLEAN`
- `Spare: [shared::minwindef::BYTE; 3]`
- `BatteryLevel: shared::minwindef::DWORD`
- `PowerPolicy: POWER_ACTION_POLICY`
- `MinSystemState: SYSTEM_POWER_STATE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POWER_LEVEL`



## winapi::um::winnt::SYSTEM_POWER_POLICY

*Struct*

**Fields:**
- `Revision: shared::minwindef::DWORD`
- `PowerButton: POWER_ACTION_POLICY`
- `SleepButton: POWER_ACTION_POLICY`
- `LidClose: POWER_ACTION_POLICY`
- `LidOpenWake: SYSTEM_POWER_STATE`
- `Reserved: shared::minwindef::DWORD`
- `Idle: POWER_ACTION_POLICY`
- `IdleTimeout: shared::minwindef::DWORD`
- `IdleSensitivity: shared::minwindef::BYTE`
- `DynamicThrottle: shared::minwindef::BYTE`
- `Spare2: [shared::minwindef::BYTE; 2]`
- `MinSleep: SYSTEM_POWER_STATE`
- `MaxSleep: SYSTEM_POWER_STATE`
- `ReducedLatencySleep: SYSTEM_POWER_STATE`
- `WinLogonFlags: shared::minwindef::DWORD`
- `Spare3: shared::minwindef::DWORD`
- `DozeS4Timeout: shared::minwindef::DWORD`
- `BroadcastCapacityResolution: shared::minwindef::DWORD`
- `DischargePolicy: [SYSTEM_POWER_LEVEL; 4]`
- `VideoTimeout: shared::minwindef::DWORD`
- `VideoDimDisplay: BOOLEAN`
- `VideoReserved: [shared::minwindef::DWORD; 3]`
- `SpindownTimeout: shared::minwindef::DWORD`
- `OptimizeForPower: BOOLEAN`
- `FanThrottleTolerance: shared::minwindef::BYTE`
- `ForcedThrottle: shared::minwindef::BYTE`
- `MinThrottle: shared::minwindef::BYTE`
- `OverThrottled: POWER_ACTION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POWER_POLICY`



## winapi::um::winnt::SYSTEM_POWER_STATE

*Type Alias*: `u32`



## winapi::um::winnt::SYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION

*Struct*

**Fields:**
- `CycleTime: shared::basetsd::DWORD64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION`



## winapi::um::winnt::SYSTEM_PROCESS_TRUST_LABEL_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESS_TRUST_LABEL_ACE`



## winapi::um::winnt::SYSTEM_PROCESS_TRUST_LABEL_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_PROCESS_TRUST_LABEL_VALID_MASK

*Constant*: `ACCESS_MASK`



## winapi::um::winnt::SYSTEM_PROCESS_TRUST_NOCONSTRAINT_MASK

*Constant*: `ACCESS_MASK`



## winapi::um::winnt::SYSTEM_RESOURCE_ATTRIBUTE_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_RESOURCE_ATTRIBUTE_ACE`



## winapi::um::winnt::SYSTEM_RESOURCE_ATTRIBUTE_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::SYSTEM_SCOPED_POLICY_ID_ACE

*Struct*

**Fields:**
- `Header: ACE_HEADER`
- `Mask: ACCESS_MASK`
- `SidStart: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SCOPED_POLICY_ID_ACE`



## winapi::um::winnt::SYSTEM_SCOPED_POLICY_ID_ACE_TYPE

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::ScreenOff

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SeImageSignatureCache

*Constant*: `SE_IMAGE_SIGNATURE_TYPE`



## winapi::um::winnt::SeImageSignatureCatalogCached

*Constant*: `SE_IMAGE_SIGNATURE_TYPE`



## winapi::um::winnt::SeImageSignatureCatalogHint

*Constant*: `SE_IMAGE_SIGNATURE_TYPE`



## winapi::um::winnt::SeImageSignatureCatalogNotCached

*Constant*: `SE_IMAGE_SIGNATURE_TYPE`



## winapi::um::winnt::SeImageSignatureEmbedded

*Constant*: `SE_IMAGE_SIGNATURE_TYPE`



## winapi::um::winnt::SeImageSignatureNone

*Constant*: `SE_IMAGE_SIGNATURE_TYPE`



## winapi::um::winnt::SeImageSignaturePackageCatalog

*Constant*: `SE_IMAGE_SIGNATURE_TYPE`



## winapi::um::winnt::SeLearningModeInvalidType

*Constant*: `SE_LEARNING_MODE_DATA_TYPE`



## winapi::um::winnt::SeLearningModeMax

*Constant*: `SE_LEARNING_MODE_DATA_TYPE`



## winapi::um::winnt::SeLearningModeSettings

*Constant*: `SE_LEARNING_MODE_DATA_TYPE`



## winapi::um::winnt::SecurityAnonymous

*Constant*: `SECURITY_IMPERSONATION_LEVEL`



## winapi::um::winnt::SecurityDelegation

*Constant*: `SECURITY_IMPERSONATION_LEVEL`



## winapi::um::winnt::SecurityIdentification

*Constant*: `SECURITY_IMPERSONATION_LEVEL`



## winapi::um::winnt::SecurityImpersonation

*Constant*: `SECURITY_IMPERSONATION_LEVEL`



## winapi::um::winnt::SessionConnectNotification

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SessionDisplayState

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SessionLockState

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SessionPowerCleanup

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SessionPowerInit

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SessionRITState

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SetPowerSettingValue

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SetShutdownSelectedTime

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SevereError

*Constant*: `SERVICE_ERROR_TYPE`



## winapi::um::winnt::SharedVirtualDiskCDPSnapshotsSupported

*Constant*: `SharedVirtualDiskSupportType`



## winapi::um::winnt::SharedVirtualDiskHandleState

*Type Alias*: `u32`



## winapi::um::winnt::SharedVirtualDiskHandleStateFileShared

*Constant*: `SharedVirtualDiskHandleState`



## winapi::um::winnt::SharedVirtualDiskHandleStateHandleShared

*Constant*: `SharedVirtualDiskHandleState`



## winapi::um::winnt::SharedVirtualDiskHandleStateNone

*Constant*: `SharedVirtualDiskHandleState`



## winapi::um::winnt::SharedVirtualDiskSnapshotsSupported

*Constant*: `SharedVirtualDiskSupportType`



## winapi::um::winnt::SharedVirtualDiskSupportType

*Type Alias*: `u32`



## winapi::um::winnt::SharedVirtualDisksSupported

*Constant*: `SharedVirtualDiskSupportType`



## winapi::um::winnt::SharedVirtualDisksUnsupported

*Constant*: `SharedVirtualDiskSupportType`



## winapi::um::winnt::SidTypeAlias

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeComputer

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeDeletedAccount

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeDomain

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeGroup

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeInvalid

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeLabel

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeLogonSession

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeUnknown

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeUser

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SidTypeWellKnownGroup

*Constant*: `SID_NAME_USE`



## winapi::um::winnt::SuspendResumeInvocation

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemBatteryState

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemBatteryStatePrecise

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemExecutionState

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemHiberFileInformation

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemHiberFileSize

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemHiberFileType

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemHiberbootState

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemLoad

*Constant*: `SERVICE_LOAD_TYPE`



## winapi::um::winnt::SystemMonitorHiberBootPowerOff

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemPowerCapabilities

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemPowerInformation

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemPowerLoggingEntry

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemPowerPolicyAc

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemPowerPolicyCurrent

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemPowerPolicyDc

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemPowerStateHandler

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemPowerStateLogging

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemPowerStateNotifyHandler

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemReserveHiberFile

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemVideoState

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::SystemWakeSource

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::TAPE_ABSOLUTE_BLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_ABSOLUTE_POSITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_CHECK_FOR_DRIVE_PROBLEM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_CREATE_PARTITION

*Struct*

**Fields:**
- `Method: shared::minwindef::DWORD`
- `Count: shared::minwindef::DWORD`
- `Size: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_CREATE_PARTITION`



## winapi::um::winnt::TAPE_DRIVE_ABSOLUTE_BLK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_ABS_BLK_IMMED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_CLEAN_REQUESTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_COMPRESSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_ECC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_EJECT_MEDIA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_END_OF_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_EOT_WZ_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_ERASE_BOP_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_ERASE_IMMEDIATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_ERASE_LONG

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_ERASE_SHORT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_FILEMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_FIXED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_FIXED_BLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_FORMAT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_FORMAT_IMMEDIATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_GET_ABSOLUTE_BLK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_GET_LOGICAL_BLK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_HIGH_FEATURES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_INITIATOR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_LOAD_UNLD_IMMED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_LOAD_UNLOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_LOCK_UNLK_IMMED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_LOCK_UNLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_LOGICAL_BLK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_LOG_BLK_IMMED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_PADDING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_PROBLEM_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::TAPE_DRIVE_RELATIVE_BLKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_REPORT_SMKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_RESERVED_BIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_REVERSE_POSITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_REWIND_IMMEDIATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SELECT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SEQUENTIAL_FMKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SEQUENTIAL_SMKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SETMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SET_BLOCK_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SET_CMP_BOP_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SET_COMPRESSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SET_ECC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SET_EOT_WZ_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SET_PADDING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SET_REPORT_SMKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_SPACE_IMMEDIATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_TAPE_CAPACITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_TAPE_REMAINING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_TENSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_TENSION_IMMED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_VARIABLE_BLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_WRITE_FILEMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_WRITE_LONG_FMKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_WRITE_MARK_IMMED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_WRITE_PROTECT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_WRITE_SETMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_DRIVE_WRITE_SHORT_FMKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_ERASE

*Struct*

**Fields:**
- `Type: shared::minwindef::DWORD`
- `Immediate: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_ERASE`



## winapi::um::winnt::TAPE_ERASE_LONG

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_ERASE_SHORT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_FILEMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_FIXED_PARTITIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_FORMAT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_GET_DRIVE_PARAMETERS

*Struct*

**Fields:**
- `ECC: BOOLEAN`
- `Compression: BOOLEAN`
- `DataPadding: BOOLEAN`
- `ReportSetmarks: BOOLEAN`
- `DefaultBlockSize: shared::minwindef::DWORD`
- `MaximumBlockSize: shared::minwindef::DWORD`
- `MinimumBlockSize: shared::minwindef::DWORD`
- `MaximumPartitionCount: shared::minwindef::DWORD`
- `FeaturesLow: shared::minwindef::DWORD`
- `FeaturesHigh: shared::minwindef::DWORD`
- `EOTWarningZoneSize: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_GET_DRIVE_PARAMETERS`



## winapi::um::winnt::TAPE_GET_MEDIA_PARAMETERS

*Struct*

**Fields:**
- `Capacity: LARGE_INTEGER`
- `Remaining: LARGE_INTEGER`
- `BlockSize: shared::minwindef::DWORD`
- `PartitionCount: shared::minwindef::DWORD`
- `WriteProtected: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_GET_MEDIA_PARAMETERS`



## winapi::um::winnt::TAPE_GET_POSITION

*Struct*

**Fields:**
- `Type: shared::minwindef::DWORD`
- `Partition: shared::minwindef::DWORD`
- `Offset: LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_GET_POSITION`



## winapi::um::winnt::TAPE_INITIATOR_PARTITIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_LOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_LOGICAL_BLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_LOGICAL_POSITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_LONG_FILEMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_PREPARE

*Struct*

**Fields:**
- `Operation: shared::minwindef::DWORD`
- `Immediate: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_PREPARE`



## winapi::um::winnt::TAPE_PSEUDO_LOGICAL_BLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_PSEUDO_LOGICAL_POSITION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_QUERY_DEVICE_ERROR_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_QUERY_DRIVE_PARAMETERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_QUERY_IO_ERROR_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_QUERY_MEDIA_CAPACITY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_REWIND

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_SELECT_PARTITIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_SETMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_SET_DRIVE_PARAMETERS

*Struct*

**Fields:**
- `ECC: BOOLEAN`
- `Compression: BOOLEAN`
- `DataPadding: BOOLEAN`
- `ReportSetmarks: BOOLEAN`
- `EOTWarningZoneSize: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_SET_DRIVE_PARAMETERS`



## winapi::um::winnt::TAPE_SET_MEDIA_PARAMETERS

*Struct*

**Fields:**
- `BlockSize: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_SET_MEDIA_PARAMETERS`



## winapi::um::winnt::TAPE_SET_POSITION

*Struct*

**Fields:**
- `Method: shared::minwindef::DWORD`
- `Partition: shared::minwindef::DWORD`
- `Offset: LARGE_INTEGER`
- `Immediate: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_SET_POSITION`



## winapi::um::winnt::TAPE_SHORT_FILEMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_SPACE_END_OF_DATA

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_SPACE_FILEMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_SPACE_RELATIVE_BLOCKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_SPACE_SEQUENTIAL_FMKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_SPACE_SEQUENTIAL_SMKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_SPACE_SETMARKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_TENSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_UNLOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_UNLOCK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TAPE_WMI_OPERATIONS

*Struct*

**Fields:**
- `Method: shared::minwindef::DWORD`
- `DataBufferSize: shared::minwindef::DWORD`
- `DataBuffer: PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_WMI_OPERATIONS`



## winapi::um::winnt::TAPE_WRITE_MARKS

*Struct*

**Fields:**
- `Type: shared::minwindef::DWORD`
- `Count: shared::minwindef::DWORD`
- `Immediate: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TAPE_WRITE_MARKS`



## winapi::um::winnt::THREAD_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_BASE_PRIORITY_IDLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_BASE_PRIORITY_LOWRT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_BASE_PRIORITY_MAX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_BASE_PRIORITY_MIN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_DIRECT_IMPERSONATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_DYNAMIC_CODE_ALLOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_GET_CONTEXT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_IMPERSONATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_PROFILING_FLAG_DISPATCH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_QUERY_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_QUERY_LIMITED_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_RESUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_SET_CONTEXT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_SET_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_SET_LIMITED_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_SET_THREAD_TOKEN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_SUSPEND_RESUME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::THREAD_TERMINATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TIMER_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TIMER_MODIFY_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TIMER_QUERY_STATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TIME_ZONE_ID_DAYLIGHT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TIME_ZONE_ID_STANDARD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TIME_ZONE_ID_UNKNOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TLS_MINIMUM_AVAILABLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ACCESS_INFORMATION

*Struct*

**Fields:**
- `SidHash: PSID_AND_ATTRIBUTES_HASH`
- `RestrictedSidHash: PSID_AND_ATTRIBUTES_HASH`
- `Privileges: PTOKEN_PRIVILEGES`
- `AuthenticationId: LUID`
- `TokenType: TOKEN_TYPE`
- `ImpersonationLevel: SECURITY_IMPERSONATION_LEVEL`
- `MandatoryPolicy: TOKEN_MANDATORY_POLICY`
- `Flags: shared::minwindef::DWORD`
- `AppContainerNumber: shared::minwindef::DWORD`
- `PackageSid: PSID`
- `CapabilitiesHash: PSID_AND_ATTRIBUTES_HASH`
- `TrustLevelSid: PSID`
- `SecurityAttributes: PSECURITY_ATTRIBUTES_OPAQUE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_ACCESS_INFORMATION`



## winapi::um::winnt::TOKEN_ACCESS_PSEUDO_HANDLE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ACCESS_PSEUDO_HANDLE_WIN8

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ADJUST_DEFAULT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ADJUST_GROUPS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ADJUST_PRIVILEGES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ADJUST_SESSIONID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ALL_ACCESS_P

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_APPCONTAINER_INFORMATION

*Struct*

**Fields:**
- `TokenAppContainer: PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_APPCONTAINER_INFORMATION`



## winapi::um::winnt::TOKEN_ASSIGN_PRIMARY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_AUDIT_POLICY

*Struct*

**Fields:**
- `PerUserPolicy: [shared::minwindef::BYTE; 30]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_AUDIT_POLICY`



## winapi::um::winnt::TOKEN_BNO_ISOLATION_INFORMATION

*Struct*

**Fields:**
- `IsolationPrefix: PWSTR`
- `IsolationEnabled: BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_BNO_ISOLATION_INFORMATION`



## winapi::um::winnt::TOKEN_CONTROL

*Struct*

**Fields:**
- `TokenId: LUID`
- `AuthenticationId: LUID`
- `ModifiedId: LUID`
- `TokenSource: TOKEN_SOURCE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_CONTROL`



## winapi::um::winnt::TOKEN_DEFAULT_DACL

*Struct*

**Fields:**
- `DefaultDacl: PACL`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_DEFAULT_DACL`



## winapi::um::winnt::TOKEN_DEVICE_CLAIMS

*Struct*

**Fields:**
- `DeviceClaims: PCLAIMS_BLOB`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_DEVICE_CLAIMS`



## winapi::um::winnt::TOKEN_DUPLICATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ELEVATION

*Struct*

**Fields:**
- `TokenIsElevated: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_ELEVATION`



## winapi::um::winnt::TOKEN_ELEVATION_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::TOKEN_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_GROUPS

*Struct*

**Fields:**
- `GroupCount: shared::minwindef::DWORD`
- `Groups: [SID_AND_ATTRIBUTES; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_GROUPS`



## winapi::um::winnt::TOKEN_GROUPS_AND_PRIVILEGES

*Struct*

**Fields:**
- `SidCount: shared::minwindef::DWORD`
- `SidLength: shared::minwindef::DWORD`
- `Sids: PSID_AND_ATTRIBUTES`
- `RestrictedSidCount: shared::minwindef::DWORD`
- `RestrictedSidLength: shared::minwindef::DWORD`
- `RestrictedSids: PSID_AND_ATTRIBUTES`
- `PrivilegeCount: shared::minwindef::DWORD`
- `PrivilegeLength: shared::minwindef::DWORD`
- `Privileges: PLUID_AND_ATTRIBUTES`
- `AuthenticationId: LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_GROUPS_AND_PRIVILEGES`



## winapi::um::winnt::TOKEN_IMPERSONATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::winnt::TOKEN_LINKED_TOKEN

*Struct*

**Fields:**
- `LinkedToken: HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_LINKED_TOKEN`



## winapi::um::winnt::TOKEN_MANDATORY_LABEL

*Struct*

**Fields:**
- `Label: SID_AND_ATTRIBUTES`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_MANDATORY_LABEL`



## winapi::um::winnt::TOKEN_MANDATORY_POLICY

*Struct*

**Fields:**
- `Policy: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_MANDATORY_POLICY`



## winapi::um::winnt::TOKEN_MANDATORY_POLICY_NEW_PROCESS_MIN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_MANDATORY_POLICY_NO_WRITE_UP

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_MANDATORY_POLICY_OFF

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_MANDATORY_POLICY_VALID_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_ORIGIN

*Struct*

**Fields:**
- `OriginatingLogonSession: LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_ORIGIN`



## winapi::um::winnt::TOKEN_OWNER

*Struct*

**Fields:**
- `Owner: PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_OWNER`



## winapi::um::winnt::TOKEN_PRIMARY_GROUP

*Struct*

**Fields:**
- `PrimaryGroup: PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_PRIMARY_GROUP`



## winapi::um::winnt::TOKEN_PRIVILEGES

*Struct*

**Fields:**
- `PrivilegeCount: shared::minwindef::DWORD`
- `Privileges: [LUID_AND_ATTRIBUTES; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_PRIVILEGES`



## winapi::um::winnt::TOKEN_QUERY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_QUERY_SOURCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_SID_INFORMATION

*Struct*

**Fields:**
- `Sid: PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_SID_INFORMATION`



## winapi::um::winnt::TOKEN_SOURCE

*Struct*

**Fields:**
- `SourceName: [CHAR; 8]`
- `SourceIdentifier: LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_SOURCE`



## winapi::um::winnt::TOKEN_SOURCE_LENGTH

*Constant*: `usize`



## winapi::um::winnt::TOKEN_STATISTICS

*Struct*

**Fields:**
- `TokenId: LUID`
- `AuthenticationId: LUID`
- `ExpirationTime: LARGE_INTEGER`
- `TokenType: TOKEN_TYPE`
- `ImpersonationLevel: SECURITY_IMPERSONATION_LEVEL`
- `DynamicCharged: shared::minwindef::DWORD`
- `DynamicAvailable: shared::minwindef::DWORD`
- `GroupCount: shared::minwindef::DWORD`
- `PrivilegeCount: shared::minwindef::DWORD`
- `ModifiedId: LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_STATISTICS`



## winapi::um::winnt::TOKEN_TRUST_CONSTRAINT_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TOKEN_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::TOKEN_USER

*Struct*

**Fields:**
- `User: SID_AND_ATTRIBUTES`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_USER`



## winapi::um::winnt::TOKEN_USER_CLAIMS

*Struct*

**Fields:**
- `UserClaims: PCLAIMS_BLOB`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_USER_CLAIMS`



## winapi::um::winnt::TOKEN_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TP_CALLBACK_ENVIRON

*Type Alias*: `TP_CALLBACK_ENVIRON_V3`



## winapi::um::winnt::TP_CALLBACK_ENVIRON_V3

*Struct*

**Fields:**
- `Version: TP_VERSION`
- `Pool: PTP_POOL`
- `CleanupGroup: PTP_CLEANUP_GROUP`
- `CleanupGroupCancelCallback: PTP_CLEANUP_GROUP_CANCEL_CALLBACK`
- `RaceDll: PVOID`
- `ActivationContext: *mut ACTIVATION_CONTEXT`
- `FinalizationCallback: PTP_SIMPLE_CALLBACK`
- `u: TP_CALLBACK_ENVIRON_V3_u`
- `CallbackPriority: TP_CALLBACK_PRIORITY`
- `Size: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_CALLBACK_ENVIRON_V3`



## winapi::um::winnt::TP_CALLBACK_ENVIRON_V3_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Flags(self: &Self) -> &DWORD`
- `fn Flags_mut(self: & mut Self) -> & mut DWORD`
- `fn s(self: &Self) -> &TP_CALLBACK_ENVIRON_V3_u_s`
- `fn s_mut(self: & mut Self) -> & mut TP_CALLBACK_ENVIRON_V3_u_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_CALLBACK_ENVIRON_V3_u`



## winapi::um::winnt::TP_CALLBACK_ENVIRON_V3_u_s

*Struct*

**Fields:**
- `BitFields: shared::minwindef::DWORD`

**Methods:**

- `fn LongFunction(self: &Self) -> DWORD`
- `fn set_LongFunction(self: & mut Self, val: DWORD)`
- `fn Persistent(self: &Self) -> DWORD`
- `fn set_Persistent(self: & mut Self, val: DWORD)`
- `fn Private(self: &Self) -> DWORD`
- `fn set_Private(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_CALLBACK_ENVIRON_V3_u_s`



## winapi::um::winnt::TP_CALLBACK_INSTANCE

*Struct*

**Fields:**
- `dummy: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_CALLBACK_INSTANCE`



## winapi::um::winnt::TP_CALLBACK_PRIORITY

*Type Alias*: `u32`



## winapi::um::winnt::TP_CALLBACK_PRIORITY_COUNT

*Constant*: `TP_CALLBACK_PRIORITY`



## winapi::um::winnt::TP_CALLBACK_PRIORITY_HIGH

*Constant*: `TP_CALLBACK_PRIORITY`



## winapi::um::winnt::TP_CALLBACK_PRIORITY_INVALID

*Constant*: `TP_CALLBACK_PRIORITY`



## winapi::um::winnt::TP_CALLBACK_PRIORITY_LOW

*Constant*: `TP_CALLBACK_PRIORITY`



## winapi::um::winnt::TP_CALLBACK_PRIORITY_NORMAL

*Constant*: `TP_CALLBACK_PRIORITY`



## winapi::um::winnt::TP_CLEANUP_GROUP

*Struct*

**Fields:**
- `dummy: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_CLEANUP_GROUP`



## winapi::um::winnt::TP_IO

*Struct*

**Fields:**
- `dummy: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_IO`



## winapi::um::winnt::TP_POOL

*Struct*

**Fields:**
- `dummy: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_POOL`



## winapi::um::winnt::TP_POOL_STACK_INFORMATION

*Struct*

**Fields:**
- `StackReserve: shared::basetsd::SIZE_T`
- `StackCommit: shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_POOL_STACK_INFORMATION`



## winapi::um::winnt::TP_TIMER

*Struct*

**Fields:**
- `dummy: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_TIMER`



## winapi::um::winnt::TP_VERSION

*Type Alias*: `shared::minwindef::DWORD`



## winapi::um::winnt::TP_WAIT

*Struct*

**Fields:**
- `dummy: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_WAIT`



## winapi::um::winnt::TP_WAIT_RESULT

*Type Alias*: `shared::minwindef::DWORD`



## winapi::um::winnt::TP_WORK

*Struct*

**Fields:**
- `dummy: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TP_WORK`



## winapi::um::winnt::TRANSACTIONMANAGER_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTIONMANAGER_BASIC_INFORMATION

*Struct*

**Fields:**
- `TmIdentity: shared::guiddef::GUID`
- `VirtualClock: LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTIONMANAGER_BASIC_INFORMATION`



## winapi::um::winnt::TRANSACTIONMANAGER_BIND_TRANSACTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTIONMANAGER_CREATE_RM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTIONMANAGER_GENERIC_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTIONMANAGER_GENERIC_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTIONMANAGER_GENERIC_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTIONMANAGER_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::winnt::TRANSACTIONMANAGER_LOGPATH_INFORMATION

*Struct*

**Fields:**
- `LogPathLength: shared::minwindef::DWORD`
- `LogPath: [WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTIONMANAGER_LOGPATH_INFORMATION`



## winapi::um::winnt::TRANSACTIONMANAGER_LOG_INFORMATION

*Struct*

**Fields:**
- `LogIdentity: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTIONMANAGER_LOG_INFORMATION`



## winapi::um::winnt::TRANSACTIONMANAGER_OLDEST_INFORMATION

*Struct*

**Fields:**
- `OldestTransactionGuid: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTIONMANAGER_OLDEST_INFORMATION`



## winapi::um::winnt::TRANSACTIONMANAGER_QUERY_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTIONMANAGER_RECOVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTIONMANAGER_RECOVERY_INFORMATION

*Struct*

**Fields:**
- `LastRecoveredLsn: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTIONMANAGER_RECOVERY_INFORMATION`



## winapi::um::winnt::TRANSACTIONMANAGER_RENAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTIONMANAGER_SET_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_ALL_ACCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_BASIC_INFORMATION

*Struct*

**Fields:**
- `TransactionId: shared::guiddef::GUID`
- `State: shared::minwindef::DWORD`
- `Outcome: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_BASIC_INFORMATION`



## winapi::um::winnt::TRANSACTION_BIND_INFORMATION

*Struct*

**Fields:**
- `TmHandle: HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_BIND_INFORMATION`



## winapi::um::winnt::TRANSACTION_COMMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_ENLIST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_ENLISTMENTS_INFORMATION

*Struct*

**Fields:**
- `NumberOfEnlistments: shared::minwindef::DWORD`
- `EnlistmentPair: [TRANSACTION_ENLISTMENT_PAIR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_ENLISTMENTS_INFORMATION`



## winapi::um::winnt::TRANSACTION_ENLISTMENT_PAIR

*Struct*

**Fields:**
- `EnlistmentId: shared::guiddef::GUID`
- `ResourceManagerId: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_ENLISTMENT_PAIR`



## winapi::um::winnt::TRANSACTION_GENERIC_EXECUTE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_GENERIC_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_GENERIC_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::winnt::TRANSACTION_LIST_ENTRY

*Struct*

**Fields:**
- `UOW: shared::ktmtypes::UOW`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_LIST_ENTRY`



## winapi::um::winnt::TRANSACTION_LIST_INFORMATION

*Struct*

**Fields:**
- `NumberOfTransactions: shared::minwindef::DWORD`
- `TransactionInformation: [TRANSACTION_LIST_ENTRY; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_LIST_INFORMATION`



## winapi::um::winnt::TRANSACTION_OUTCOME

*Type Alias*: `u32`



## winapi::um::winnt::TRANSACTION_PROPAGATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_PROPERTIES_INFORMATION

*Struct*

**Fields:**
- `IsolationLevel: shared::minwindef::DWORD`
- `IsolationFlags: shared::minwindef::DWORD`
- `Timeout: LARGE_INTEGER`
- `Outcome: shared::minwindef::DWORD`
- `DescriptionLength: shared::minwindef::DWORD`
- `Description: [WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_PROPERTIES_INFORMATION`



## winapi::um::winnt::TRANSACTION_QUERY_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_RESOURCE_MANAGER_RIGHTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_RIGHT_RESERVED1

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_ROLLBACK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_SET_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::TRANSACTION_STATE

*Type Alias*: `u32`



## winapi::um::winnt::TRANSACTION_SUPERIOR_ENLISTMENT_INFORMATION

*Struct*

**Fields:**
- `SuperiorEnlistmentPair: TRANSACTION_ENLISTMENT_PAIR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_SUPERIOR_ENLISTMENT_INFORMATION`



## winapi::um::winnt::TRUST_PROTECTED_FILTER_ACE_FLAG

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::TapeDriveCleanDriveNow

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveHardwareError

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveMediaLifeExpired

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveProblemNone

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveReadError

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveReadWarning

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveReadWriteError

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveReadWriteWarning

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveScsiConnectionError

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveSnappedTape

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveTimetoClean

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveUnsupportedMedia

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveWriteError

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::TapeDriveWriteWarning

*Constant*: `TAPE_DRIVE_PROBLEM_TYPE`



## winapi::um::winnt::ThermalEvent

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::ThermalStandby

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::TokenAccessInformation

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenAppContainerNumber

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenAppContainerSid

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenAuditPolicy

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenBnoIsolation

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenCapabilities

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenDefaultDacl

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenDeviceClaimAttributes

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenDeviceGroups

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenElevation

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenElevationType

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenElevationTypeDefault

*Constant*: `TOKEN_ELEVATION_TYPE`



## winapi::um::winnt::TokenElevationTypeFull

*Constant*: `TOKEN_ELEVATION_TYPE`



## winapi::um::winnt::TokenElevationTypeLimited

*Constant*: `TOKEN_ELEVATION_TYPE`



## winapi::um::winnt::TokenGroups

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenGroupsAndPrivileges

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenHasRestrictions

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenImpersonation

*Constant*: `TOKEN_TYPE`



## winapi::um::winnt::TokenImpersonationLevel

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenIntegrityLevel

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenIsAppContainer

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenIsRestricted

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenLinkedToken

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenLogonSid

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenMandatoryPolicy

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenOrigin

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenOwner

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenPrimary

*Constant*: `TOKEN_TYPE`



## winapi::um::winnt::TokenPrimaryGroup

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenPrivateNameSpace

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenPrivileges

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenProcessTrustLevel

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenRestrictedDeviceClaimAttributes

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenRestrictedDeviceGroups

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenRestrictedSids

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenRestrictedUserClaimAttributes

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenSandBoxInert

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenSecurityAttributes

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenSessionId

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenSessionReference

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenSingletonAttributes

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenSource

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenStatistics

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenType

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenUIAccess

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenUser

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenUserClaimAttributes

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenVirtualizationAllowed

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::TokenVirtualizationEnabled

*Constant*: `TOKEN_INFORMATION_CLASS`



## winapi::um::winnt::ToleranceHigh

*Constant*: `JOBOBJECT_RATE_CONTROL_TOLERANCE`



## winapi::um::winnt::ToleranceIntervalLong

*Constant*: `JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`



## winapi::um::winnt::ToleranceIntervalMedium

*Constant*: `JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`



## winapi::um::winnt::ToleranceIntervalShort

*Constant*: `JOBOBJECT_RATE_CONTROL_TOLERANCE_INTERVAL`



## winapi::um::winnt::ToleranceLow

*Constant*: `JOBOBJECT_RATE_CONTROL_TOLERANCE`



## winapi::um::winnt::ToleranceMedium

*Constant*: `JOBOBJECT_RATE_CONTROL_TOLERANCE`



## winapi::um::winnt::TraceApplicationPowerMessage

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::TraceApplicationPowerMessageEnd

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::TraceServicePowerMessage

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::TransactionBasicInformation

*Constant*: `TRANSACTION_INFORMATION_CLASS`



## winapi::um::winnt::TransactionBindInformation

*Constant*: `TRANSACTION_INFORMATION_CLASS`



## winapi::um::winnt::TransactionDTCPrivateInformation

*Constant*: `TRANSACTION_INFORMATION_CLASS`



## winapi::um::winnt::TransactionEnlistmentInformation

*Constant*: `TRANSACTION_INFORMATION_CLASS`



## winapi::um::winnt::TransactionManagerBasicInformation

*Constant*: `TRANSACTIONMANAGER_INFORMATION_CLASS`



## winapi::um::winnt::TransactionManagerLogInformation

*Constant*: `TRANSACTIONMANAGER_INFORMATION_CLASS`



## winapi::um::winnt::TransactionManagerLogPathInformation

*Constant*: `TRANSACTIONMANAGER_INFORMATION_CLASS`



## winapi::um::winnt::TransactionManagerOldestTransactionInformation

*Constant*: `TRANSACTIONMANAGER_INFORMATION_CLASS`



## winapi::um::winnt::TransactionManagerOnlineProbeInformation

*Constant*: `TRANSACTIONMANAGER_INFORMATION_CLASS`



## winapi::um::winnt::TransactionManagerRecoveryInformation

*Constant*: `TRANSACTIONMANAGER_INFORMATION_CLASS`



## winapi::um::winnt::TransactionOutcomeAborted

*Constant*: `TRANSACTION_OUTCOME`



## winapi::um::winnt::TransactionOutcomeCommitted

*Constant*: `TRANSACTION_OUTCOME`



## winapi::um::winnt::TransactionOutcomeUndetermined

*Constant*: `TRANSACTION_OUTCOME`



## winapi::um::winnt::TransactionPropertiesInformation

*Constant*: `TRANSACTION_INFORMATION_CLASS`



## winapi::um::winnt::TransactionStateCommittedNotify

*Constant*: `TRANSACTION_STATE`



## winapi::um::winnt::TransactionStateIndoubt

*Constant*: `TRANSACTION_STATE`



## winapi::um::winnt::TransactionStateNormal

*Constant*: `TRANSACTION_STATE`



## winapi::um::winnt::TransactionSuperiorEnlistmentInformation

*Constant*: `TRANSACTION_INFORMATION_CLASS`



## winapi::um::winnt::UCSCHAR

*Type Alias*: `ctypes::c_ulong`



## winapi::um::winnt::UCSCHAR_INVALID_CHARACTER

*Constant*: `UCSCHAR`



## winapi::um::winnt::ULONGLONG

*Type Alias*: `ctypes::__uint64`



## winapi::um::winnt::UMS_CREATE_THREAD_ATTRIBUTES

*Struct*

**Fields:**
- `UmsVersion: shared::minwindef::DWORD`
- `UmsContext: PVOID`
- `UmsCompletionList: PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UMS_CREATE_THREAD_ATTRIBUTES`



## winapi::um::winnt::UNICODE_NULL

*Constant*: `WCHAR`



## winapi::um::winnt::UNICODE_STRING_MAX_BYTES

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::UNICODE_STRING_MAX_CHARS

*Constant*: `shared::minwindef::WORD`



## winapi::um::winnt::UNIFIEDBUILDREVISION_KEY

*Constant*: `&'static str`



## winapi::um::winnt::UNIFIEDBUILDREVISION_MIN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::UNIFIEDBUILDREVISION_VALUE

*Constant*: `&'static str`



## winapi::um::winnt::UNPROTECTED_DACL_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::UNPROTECTED_SACL_SECURITY_INFORMATION

*Constant*: `SECURITY_INFORMATION`



## winapi::um::winnt::UNSPECIFIED_COMPARTMENT_ID

*Constant*: `COMPARTMENT_ID`



## winapi::um::winnt::UNWIND_HISTORY_TABLE

*Struct*

**Fields:**
- `Count: shared::minwindef::DWORD`
- `LocalHint: shared::minwindef::BYTE`
- `GlobalHint: shared::minwindef::BYTE`
- `Search: shared::minwindef::BYTE`
- `Once: shared::minwindef::BYTE`
- `LowAddress: shared::basetsd::DWORD64`
- `HighAddress: shared::basetsd::DWORD64`
- `Entry: [UNWIND_HISTORY_TABLE_ENTRY; 12]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UNWIND_HISTORY_TABLE`



## winapi::um::winnt::UNWIND_HISTORY_TABLE_ENTRY

*Struct*

**Fields:**
- `ImageBase: shared::basetsd::DWORD64`
- `FunctionEntry: PRUNTIME_FUNCTION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UNWIND_HISTORY_TABLE_ENTRY`



## winapi::um::winnt::UNWIND_HISTORY_TABLE_SIZE

*Constant*: `usize`



## winapi::um::winnt::UNW_FLAG_CHAININFO

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::UNW_FLAG_EHANDLER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::UNW_FLAG_NHANDLER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::UNW_FLAG_NO_EPILOGUE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::UNW_FLAG_UHANDLER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::USER_ACTIVITY_PRESENCE

*Type Alias*: `u32`



## winapi::um::winnt::USN

*Type Alias*: `LONGLONG`



## winapi::um::winnt::UmsSchedulerStartup

*Constant*: `RTL_UMS_SCHEDULER_REASON`



## winapi::um::winnt::UmsSchedulerThreadBlocked

*Constant*: `RTL_UMS_SCHEDULER_REASON`



## winapi::um::winnt::UmsSchedulerThreadYield

*Constant*: `RTL_UMS_SCHEDULER_REASON`



## winapi::um::winnt::UmsThreadAffinity

*Constant*: `RTL_UMS_THREAD_INFO_CLASS`



## winapi::um::winnt::UmsThreadInvalidInfoClass

*Constant*: `RTL_UMS_THREAD_INFO_CLASS`



## winapi::um::winnt::UmsThreadIsSuspended

*Constant*: `RTL_UMS_THREAD_INFO_CLASS`



## winapi::um::winnt::UmsThreadIsTerminated

*Constant*: `RTL_UMS_THREAD_INFO_CLASS`



## winapi::um::winnt::UmsThreadMaxInfoClass

*Constant*: `RTL_UMS_THREAD_INFO_CLASS`



## winapi::um::winnt::UmsThreadPriority

*Constant*: `RTL_UMS_THREAD_INFO_CLASS`



## winapi::um::winnt::UmsThreadTeb

*Constant*: `RTL_UMS_THREAD_INFO_CLASS`



## winapi::um::winnt::UmsThreadUserContext

*Constant*: `RTL_UMS_THREAD_INFO_CLASS`



## winapi::um::winnt::UpdateBlackBoxRecorder

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::UserNotPresent

*Constant*: `POWER_USER_PRESENCE_TYPE`



## winapi::um::winnt::UserPresence

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::UserPresent

*Constant*: `POWER_USER_PRESENCE_TYPE`



## winapi::um::winnt::UserUnknown

*Constant*: `POWER_USER_PRESENCE_TYPE`



## winapi::um::winnt::VALID_IMPERSONATION_LEVEL

*Function*

```rust
fn VALID_IMPERSONATION_LEVEL(L: SECURITY_IMPERSONATION_LEVEL) -> bool
```



## winapi::um::winnt::VALID_INHERIT_FLAGS

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_AND

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_BUILDNUMBER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_CONDITION_MASK

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_EQUAL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_GREATER

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_GREATER_EQUAL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_LESS

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_LESS_EQUAL

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_MAJORVERSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_MINORVERSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_NT_DOMAIN_CONTROLLER

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_NT_SERVER

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_NT_WORKSTATION

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_NUM_BITS_PER_CONDITION_MASK

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_OR

*Constant*: `shared::minwindef::BYTE`



## winapi::um::winnt::VER_PLATFORMID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_PLATFORM_WIN32_NT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_PLATFORM_WIN32_WINDOWS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_PLATFORM_WIN32s

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_PRODUCT_TYPE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SERVER_NT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SERVICEPACKMAJOR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SERVICEPACKMINOR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITENAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_BACKOFFICE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_BLADE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_COMMUNICATIONS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_COMPUTE_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_DATACENTER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_EMBEDDEDNT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_EMBEDDED_RESTRICTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_ENTERPRISE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_PERSONAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_SECURITY_APPLIANCE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_SINGLEUSERTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_SMALLBUSINESS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_SMALLBUSINESS_RESTRICTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_STORAGE_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_TERMINAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_SUITE_WH_SERVER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VER_WORKSTATION_NT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VOID

*Type Alias*: `ctypes::c_void`



## winapi::um::winnt::VRL_CLASS_CONSISTENCY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VRL_CUSTOM_CLASS_BEGIN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VRL_ENABLE_KERNEL_BREAKS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VRL_PREDEFINED_CLASS_BEGIN

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::VerSetConditionMask

*Function*

```rust
fn VerSetConditionMask(ConditionMask: ULONGLONG, TypeMask: DWORD, Condition: BYTE) -> ULONGLONG
```



## winapi::um::winnt::VerifyProcessorPowerPolicyAc

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::VerifyProcessorPowerPolicyDc

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::VerifySystemPolicyAc

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::VerifySystemPolicyDc

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::WAITORTIMERCALLBACK

*Type Alias*: `WAITORTIMERCALLBACKFUNC`



## winapi::um::winnt::WAITORTIMERCALLBACKFUNC

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::WCHAR

*Type Alias*: `ctypes::wchar_t`



## winapi::um::winnt::WELL_KNOWN_SID_TYPE

*Type Alias*: `u32`



## winapi::um::winnt::WORKERCALLBACKFUNC

*Type Alias*: `Option<fn(...)>`



## winapi::um::winnt::WOW64_ARCHITECTURE_INFORMATION

*Struct*

**Fields:**
- `BitFields: shared::minwindef::DWORD`

**Methods:**

- `fn Machine(self: &Self) -> DWORD`
- `fn set_Machine(self: & mut Self, val: DWORD)`
- `fn KernelMode(self: &Self) -> DWORD`
- `fn set_KernelMode(self: & mut Self, val: DWORD)`
- `fn UserMode(self: &Self) -> DWORD`
- `fn set_UserMode(self: & mut Self, val: DWORD)`
- `fn Native(self: &Self) -> DWORD`
- `fn set_Native(self: & mut Self, val: DWORD)`
- `fn Process(self: &Self) -> DWORD`
- `fn set_Process(self: & mut Self, val: DWORD)`
- `fn ReservedZero0(self: &Self) -> DWORD`
- `fn set_ReservedZero0(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WOW64_ARCHITECTURE_INFORMATION`



## winapi::um::winnt::WOW64_CONTEXT

*Struct*

**Fields:**
- `ContextFlags: shared::minwindef::DWORD`
- `Dr0: shared::minwindef::DWORD`
- `Dr1: shared::minwindef::DWORD`
- `Dr2: shared::minwindef::DWORD`
- `Dr3: shared::minwindef::DWORD`
- `Dr6: shared::minwindef::DWORD`
- `Dr7: shared::minwindef::DWORD`
- `FloatSave: WOW64_FLOATING_SAVE_AREA`
- `SegGs: shared::minwindef::DWORD`
- `SegFs: shared::minwindef::DWORD`
- `SegEs: shared::minwindef::DWORD`
- `SegDs: shared::minwindef::DWORD`
- `Edi: shared::minwindef::DWORD`
- `Esi: shared::minwindef::DWORD`
- `Ebx: shared::minwindef::DWORD`
- `Edx: shared::minwindef::DWORD`
- `Ecx: shared::minwindef::DWORD`
- `Eax: shared::minwindef::DWORD`
- `Ebp: shared::minwindef::DWORD`
- `Eip: shared::minwindef::DWORD`
- `SegCs: shared::minwindef::DWORD`
- `EFlags: shared::minwindef::DWORD`
- `Esp: shared::minwindef::DWORD`
- `SegSs: shared::minwindef::DWORD`
- `ExtendedRegisters: [shared::minwindef::BYTE; 512]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WOW64_CONTEXT`



## winapi::um::winnt::WOW64_CONTEXT_ALL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_CONTROL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_DEBUG_REGISTERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_EXCEPTION_ACTIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_EXCEPTION_REPORTING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_EXCEPTION_REQUEST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_EXTENDED_REGISTERS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_FLOATING_POINT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_FULL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_INTEGER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_SEGMENTS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_SERVICE_ACTIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_XSTATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_i386

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_CONTEXT_i486

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WOW64_DESCRIPTOR_TABLE_ENTRY

*Struct*

**Fields:**
- `Selector: shared::minwindef::DWORD`
- `Descriptor: WOW64_LDT_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WOW64_DESCRIPTOR_TABLE_ENTRY`



## winapi::um::winnt::WOW64_FLOATING_SAVE_AREA

*Struct*

**Fields:**
- `ControlWord: shared::minwindef::DWORD`
- `StatusWord: shared::minwindef::DWORD`
- `TagWord: shared::minwindef::DWORD`
- `ErrorOffset: shared::minwindef::DWORD`
- `ErrorSelector: shared::minwindef::DWORD`
- `DataOffset: shared::minwindef::DWORD`
- `DataSelector: shared::minwindef::DWORD`
- `RegisterArea: [shared::minwindef::BYTE; 80]`
- `Cr0NpxState: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WOW64_FLOATING_SAVE_AREA`



## winapi::um::winnt::WOW64_LDT_ENTRY

*Struct*

**Fields:**
- `LimitLow: shared::minwindef::WORD`
- `BaseLow: shared::minwindef::WORD`
- `HighWord: WOW64_LDT_ENTRY_HighWord`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WOW64_LDT_ENTRY`



## winapi::um::winnt::WOW64_LDT_ENTRY_Bits

*Struct*

**Fields:**
- `BitFields: shared::minwindef::DWORD`

**Methods:**

- `fn BaseMid(self: &Self) -> DWORD`
- `fn set_BaseMid(self: & mut Self, val: DWORD)`
- `fn Type(self: &Self) -> DWORD`
- `fn set_Type(self: & mut Self, val: DWORD)`
- `fn Dpl(self: &Self) -> DWORD`
- `fn set_Dpl(self: & mut Self, val: DWORD)`
- `fn Pres(self: &Self) -> DWORD`
- `fn set_Pres(self: & mut Self, val: DWORD)`
- `fn LimitHi(self: &Self) -> DWORD`
- `fn set_LimitHi(self: & mut Self, val: DWORD)`
- `fn Sys(self: &Self) -> DWORD`
- `fn set_Sys(self: & mut Self, val: DWORD)`
- `fn Reserved_0(self: &Self) -> DWORD`
- `fn set_Reserved_0(self: & mut Self, val: DWORD)`
- `fn Default_Big(self: &Self) -> DWORD`
- `fn set_Default_Big(self: & mut Self, val: DWORD)`
- `fn Granularity(self: &Self) -> DWORD`
- `fn set_Granularity(self: & mut Self, val: DWORD)`
- `fn BaseHi(self: &Self) -> DWORD`
- `fn set_BaseHi(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WOW64_LDT_ENTRY_Bits`



## winapi::um::winnt::WOW64_LDT_ENTRY_Bytes

*Struct*

**Fields:**
- `BaseMid: shared::minwindef::BYTE`
- `Flags1: shared::minwindef::BYTE`
- `Flags2: shared::minwindef::BYTE`
- `BaseHi: shared::minwindef::BYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WOW64_LDT_ENTRY_Bytes`



## winapi::um::winnt::WOW64_LDT_ENTRY_HighWord

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Bytes(self: &Self) -> &WOW64_LDT_ENTRY_Bytes`
- `fn Bytes_mut(self: & mut Self) -> & mut WOW64_LDT_ENTRY_Bytes`
- `fn Bits(self: &Self) -> &WOW64_LDT_ENTRY_Bits`
- `fn Bits_mut(self: & mut Self) -> & mut WOW64_LDT_ENTRY_Bits`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WOW64_LDT_ENTRY_HighWord`



## winapi::um::winnt::WOW64_MAXIMUM_SUPPORTED_EXTENSION

*Constant*: `usize`



## winapi::um::winnt::WOW64_SIZE_OF_80387_REGISTERS

*Constant*: `usize`



## winapi::um::winnt::WRITE_DAC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WRITE_OWNER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WRITE_RESTRICTED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WRITE_WATCH_FLAG_RESET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::winnt::WT_EXECUTEDEFAULT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTEDELETEWAIT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTEINIOTHREAD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTEINLONGTHREAD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTEINPERSISTENTIOTHREAD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTEINPERSISTENTTHREAD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTEINTIMERTHREAD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTEINUITHREAD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTEINWAITTHREAD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTELONGFUNCTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_EXECUTEONLYONCE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WT_SET_MAX_THREADPOOL_THREADS

*Function*

```rust
fn WT_SET_MAX_THREADPOOL_THREADS(Flags: shared::minwindef::ULONG, Limit: shared::minwindef::ULONG) -> shared::minwindef::ULONG
```



## winapi::um::winnt::WT_TRANSFER_IMPERSONATION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::winnt::WakeTimerList

*Constant*: `POWER_INFORMATION_LEVEL`



## winapi::um::winnt::Win32ServiceOwnProcess

*Constant*: `SERVICE_NODE_TYPE`



## winapi::um::winnt::Win32ServiceShareProcess

*Constant*: `SERVICE_NODE_TYPE`



## winapi::um::winnt::WinAccountAdministratorSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountCertAdminsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountCloneableControllersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountComputersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountControllersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountDefaultSystemManagedSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountDomainAdminsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountDomainGuestsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountDomainUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountEnterpriseAdminsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountEnterpriseKeyAdminsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountGuestSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountKeyAdminsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountKrbtgtSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountPolicyAdminsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountProtectedUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountRasAndIasServersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountReadonlyControllersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAccountSchemaAdminsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAnonymousSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinApplicationPackageAuthoritySid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAuthenticatedUserSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAuthenticationAuthorityAssertedSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAuthenticationFreshKeyAuthSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAuthenticationKeyPropertyAttestationSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAuthenticationKeyPropertyMFASid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAuthenticationKeyTrustSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinAuthenticationServiceAssertedSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBatchSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinAccessControlAssistanceOperatorsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinAccountOperatorsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinAdministratorsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinAnyPackageSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinAuthorizationAccessSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinBackupOperatorsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinCertSvcDComAccessGroup

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinCryptoOperatorsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinDCOMUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinDefaultSystemManagedGroupSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinDomainSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinEventLogReadersGroup

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinGuestsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinHyperVAdminsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinIUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinIncomingForestTrustBuildersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinNetworkConfigurationOperatorsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinPerfLoggingUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinPerfMonitoringUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinPowerUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinPreWindows2000CompatibleAccessSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinPrintOperatorsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinRDSEndpointServersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinRDSManagementServersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinRDSRemoteAccessServersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinRemoteDesktopUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinRemoteManagementUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinReplicatorSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinStorageReplicaAdminsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinSystemOperatorsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinTerminalServerLicenseServersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinBuiltinUsersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCacheablePrincipalsGroupSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityAppointmentsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityContactsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityDocumentsLibrarySid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityEnterpriseAuthenticationSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityInternetClientServerSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityInternetClientSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityMusicLibrarySid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityPicturesLibrarySid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityPrivateNetworkClientServerSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityRemovableStorageSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilitySharedUserCertificatesSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCapabilityVideosLibrarySid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinConsoleLogonSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCreatorGroupServerSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCreatorGroupSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCreatorOwnerRightsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCreatorOwnerServerSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinCreatorOwnerSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinDialupSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinDigestAuthenticationSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinEnterpriseControllersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinEnterpriseReadonlyControllersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinHighLabelSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinIUserSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinInteractiveSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinLocalAccountAndAdministratorSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinLocalAccountSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinLocalLogonSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinLocalServiceSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinLocalSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinLocalSystemSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinLogonIdsSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinLowLabelSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinMediumLabelSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinMediumPlusLabelSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinNTLMAuthenticationSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinNetworkServiceSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinNetworkSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinNewEnterpriseReadonlyControllersSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinNonCacheablePrincipalsGroupSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinNtAuthoritySid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinNullSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinOtherOrganizationSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinProxySid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinRemoteLogonIdSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinRestrictedCodeSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinSChannelAuthenticationSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinSelfSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinServiceSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinSystemLabelSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinTerminalServerSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinThisOrganizationCertificateSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinThisOrganizationSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinUntrustedLabelSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinUserModeDriversSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinWorldSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::WinWriteRestrictedCodeSid

*Constant*: `WELL_KNOWN_SID_TYPE`



## winapi::um::winnt::XMM_SAVE_AREA32

*Type Alias*: `XSAVE_FORMAT`



## winapi::um::winnt::XSAVE_AREA

*Struct*

**Fields:**
- `LegacyState: XSAVE_FORMAT`
- `Header: XSAVE_AREA_HEADER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> XSAVE_AREA`



## winapi::um::winnt::XSAVE_AREA_HEADER

*Struct*

**Fields:**
- `Mask: shared::basetsd::DWORD64`
- `CompactionMask: shared::basetsd::DWORD64`
- `Reserved2: [shared::basetsd::DWORD64; 6]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> XSAVE_AREA_HEADER`



## winapi::um::winnt::XSAVE_FORMAT

*Struct*

**Fields:**
- `ControlWord: shared::minwindef::WORD`
- `StatusWord: shared::minwindef::WORD`
- `TagWord: shared::minwindef::BYTE`
- `Reserved1: shared::minwindef::BYTE`
- `ErrorOpcode: shared::minwindef::WORD`
- `ErrorOffset: shared::minwindef::DWORD`
- `ErrorSelector: shared::minwindef::WORD`
- `Reserved2: shared::minwindef::WORD`
- `DataOffset: shared::minwindef::DWORD`
- `DataSelector: shared::minwindef::WORD`
- `Reserved3: shared::minwindef::WORD`
- `MxCsr: shared::minwindef::DWORD`
- `MxCsr_Mask: shared::minwindef::DWORD`
- `FloatRegisters: [M128A; 8]`
- `XmmRegisters: [M128A; 16]`
- `Reserved4: [shared::minwindef::BYTE; 96]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> XSAVE_FORMAT`



## winapi::um::winnt::XSTATE_ALIGN_BIT

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_ALIGN_MASK

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_AVX

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_AVX512_KMASK

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_AVX512_ZMM

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_AVX512_ZMM_H

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_COMPACTION_ENABLE

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_COMPACTION_ENABLE_MASK

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_CONFIGURATION

*Struct*

**Fields:**
- `EnabledFeatures: shared::basetsd::DWORD64`
- `EnabledVolatileFeatures: shared::basetsd::DWORD64`
- `Size: shared::minwindef::DWORD`
- `ControlFlags: shared::minwindef::DWORD`
- `Features: [XSTATE_FEATURE; 64]`
- `EnabledSupervisorFeatures: shared::basetsd::DWORD64`
- `AlignedFeatures: shared::basetsd::DWORD64`
- `AllFeatureSize: shared::minwindef::DWORD`
- `AllFeatures: [shared::minwindef::DWORD; 64]`

**Methods:**

- `fn OptimizedSave(self: &Self) -> DWORD`
- `fn set_OptimizedSave(self: & mut Self, val: DWORD)`
- `fn CompactionEnabled(self: &Self) -> DWORD`
- `fn set_CompactionEnabled(self: & mut Self, val: DWORD)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> XSTATE_CONFIGURATION`



## winapi::um::winnt::XSTATE_CONTEXT

*Struct*

**Fields:**
- `Mask: shared::basetsd::DWORD64`
- `Length: shared::minwindef::DWORD`
- `Reserved1: shared::minwindef::DWORD`
- `Area: PXSAVE_AREA`
- `Buffer: PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> XSTATE_CONTEXT`



## winapi::um::winnt::XSTATE_CONTROLFLAG_VALID_MASK

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_CONTROLFLAG_XSAVEC_MASK

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_CONTROLFLAG_XSAVEOPT_MASK

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_FEATURE

*Struct*

**Fields:**
- `Offset: shared::minwindef::DWORD`
- `Size: shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> XSTATE_FEATURE`



## winapi::um::winnt::XSTATE_GSSE

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_IPT

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_LEGACY_FLOATING_POINT

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_LEGACY_SSE

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_LWP

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_ALLOWED

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_AVX

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_AVX512

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_GSSE

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_IPT

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_LEGACY

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_LEGACY_FLOATING_POINT

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_LEGACY_SSE

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_LWP

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_MPX

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MASK_PERSISTENT

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MPX_BNDCSR

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::XSTATE_MPX_BNDREGS

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::winnt::_IMAGE_RUNTIME_FUNCTION_ENTRY

*Struct*

**Fields:**
- `BeginAddress: shared::minwindef::DWORD`
- `EndAddress: shared::minwindef::DWORD`
- `u: IMAGE_RUNTIME_FUNCTION_ENTRY_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> _IMAGE_RUNTIME_FUNCTION_ENTRY`



## winapi::um::winnt::_PIMAGE_RUNTIME_FUNCTION_ENTRY

*Type Alias*: `*mut _IMAGE_RUNTIME_FUNCTION_ENTRY`



