**ntapi > ntpsapi**

# Module: ntpsapi

## Contents

**Structs**

- [`COUNTER_READING`](#counter_reading)
- [`INITIAL_TEB`](#initial_teb)
- [`INITIAL_TEB_OldInitialTeb`](#initial_teb_oldinitialteb)
- [`JOBOBJECT_ENERGY_TRACKING_STATE`](#jobobject_energy_tracking_state)
- [`JOBOBJECT_EXTENDED_ACCOUNTING_INFORMATION`](#jobobject_extended_accounting_information)
- [`JOBOBJECT_FREEZE_INFORMATION`](#jobobject_freeze_information)
- [`JOBOBJECT_INTERFERENCE_INFORMATION`](#jobobject_interference_information)
- [`JOBOBJECT_MEMORY_USAGE_INFORMATION`](#jobobject_memory_usage_information)
- [`JOBOBJECT_MEMORY_USAGE_INFORMATION_V2`](#jobobject_memory_usage_information_v2)
- [`JOBOBJECT_WAKE_FILTER`](#jobobject_wake_filter)
- [`JOBOBJECT_WAKE_INFORMATION`](#jobobject_wake_information)
- [`JOBOBJECT_WAKE_INFORMATION_V1`](#jobobject_wake_information_v1)
- [`KERNEL_USER_TIMES`](#kernel_user_times)
- [`MANAGE_WRITES_TO_EXECUTABLE_MEMORY`](#manage_writes_to_executable_memory)
- [`PAGE_PRIORITY_INFORMATION`](#page_priority_information)
- [`PEB_LDR_DATA`](#peb_ldr_data)
- [`POOLED_USAGE_AND_LIMITS`](#pooled_usage_and_limits)
- [`PROCESS_ACCESS_TOKEN`](#process_access_token)
- [`PROCESS_AFFINITY_UPDATE_MODE`](#process_affinity_update_mode)
- [`PROCESS_BASIC_INFORMATION`](#process_basic_information)
- [`PROCESS_CHILD_PROCESS_INFORMATION`](#process_child_process_information)
- [`PROCESS_COMBINE_SECURITY_DOMAINS_INFORMATION`](#process_combine_security_domains_information)
- [`PROCESS_COMMIT_RELEASE_INFORMATION`](#process_commit_release_information)
- [`PROCESS_CYCLE_TIME_INFORMATION`](#process_cycle_time_information)
- [`PROCESS_DEVICEMAP_INFORMATION_EX`](#process_devicemap_information_ex)
- [`PROCESS_DEVICEMAP_INFORMATION_EX_u_Query`](#process_devicemap_information_ex_u_query)
- [`PROCESS_DEVICEMAP_INFORMATION_EX_u_Set`](#process_devicemap_information_ex_u_set)
- [`PROCESS_DEVICEMAP_INFORMATION_Query`](#process_devicemap_information_query)
- [`PROCESS_DEVICEMAP_INFORMATION_Set`](#process_devicemap_information_set)
- [`PROCESS_ENERGY_TRACKING_STATE`](#process_energy_tracking_state)
- [`PROCESS_EXCEPTION_PORT`](#process_exception_port)
- [`PROCESS_EXTENDED_BASIC_INFORMATION`](#process_extended_basic_information)
- [`PROCESS_FAULT_INFORMATION`](#process_fault_information)
- [`PROCESS_FOREGROUND_BACKGROUND`](#process_foreground_background)
- [`PROCESS_HANDLE_INFORMATION`](#process_handle_information)
- [`PROCESS_HANDLE_SNAPSHOT_INFORMATION`](#process_handle_snapshot_information)
- [`PROCESS_HANDLE_TABLE_ENTRY_INFO`](#process_handle_table_entry_info)
- [`PROCESS_HANDLE_TRACING_ENABLE`](#process_handle_tracing_enable)
- [`PROCESS_HANDLE_TRACING_ENABLE_EX`](#process_handle_tracing_enable_ex)
- [`PROCESS_HANDLE_TRACING_ENTRY`](#process_handle_tracing_entry)
- [`PROCESS_HANDLE_TRACING_QUERY`](#process_handle_tracing_query)
- [`PROCESS_INSTRUMENTATION_CALLBACK_INFORMATION`](#process_instrumentation_callback_information)
- [`PROCESS_JOB_MEMORY_INFO`](#process_job_memory_info)
- [`PROCESS_KEEPALIVE_COUNT_INFORMATION`](#process_keepalive_count_information)
- [`PROCESS_LDT_INFORMATION`](#process_ldt_information)
- [`PROCESS_LDT_SIZE`](#process_ldt_size)
- [`PROCESS_LEAP_SECOND_INFORMATION`](#process_leap_second_information)
- [`PROCESS_LOGGING_INFORMATION`](#process_logging_information)
- [`PROCESS_MEMORY_ALLOCATION_MODE`](#process_memory_allocation_mode)
- [`PROCESS_MITIGATION_POLICY_INFORMATION`](#process_mitigation_policy_information)
- [`PROCESS_PRIORITY_CLASS`](#process_priority_class)
- [`PROCESS_READWRITEVM_LOGGING_INFORMATION`](#process_readwritevm_logging_information)
- [`PROCESS_REVOKE_FILE_HANDLES_INFORMATION`](#process_revoke_file_handles_information)
- [`PROCESS_SECURITY_DOMAIN_INFORMATION`](#process_security_domain_information)
- [`PROCESS_SESSION_INFORMATION`](#process_session_information)
- [`PROCESS_STACK_ALLOCATION_INFORMATION`](#process_stack_allocation_information)
- [`PROCESS_STACK_ALLOCATION_INFORMATION_EX`](#process_stack_allocation_information_ex)
- [`PROCESS_SYSTEM_RESOURCE_MANAGEMENT`](#process_system_resource_management)
- [`PROCESS_TELEMETRY_ID_INFORMATION`](#process_telemetry_id_information)
- [`PROCESS_TLS_INFORMATION`](#process_tls_information)
- [`PROCESS_UPTIME_INFORMATION`](#process_uptime_information)
- [`PROCESS_WAKE_INFORMATION`](#process_wake_information)
- [`PROCESS_WINDOW_INFORMATION`](#process_window_information)
- [`PROCESS_WORKING_SET_CONTROL`](#process_working_set_control)
- [`PROCESS_WS_WATCH_INFORMATION`](#process_ws_watch_information)
- [`PROCESS_WS_WATCH_INFORMATION_EX`](#process_ws_watch_information_ex)
- [`PS_ATTRIBUTE`](#ps_attribute)
- [`PS_ATTRIBUTE_LIST`](#ps_attribute_list)
- [`PS_BNO_ISOLATION_PARAMETERS`](#ps_bno_isolation_parameters)
- [`PS_CREATE_INFO`](#ps_create_info)
- [`PS_CREATE_INFO_u_InitState`](#ps_create_info_u_initstate)
- [`PS_CREATE_INFO_u_SuccessState`](#ps_create_info_u_successstate)
- [`PS_MEMORY_RESERVE`](#ps_memory_reserve)
- [`PS_PROTECTION`](#ps_protection)
- [`PS_STD_HANDLE_INFO`](#ps_std_handle_info)
- [`RTL_UMS_COMPLETION_LIST`](#rtl_ums_completion_list)
- [`RTL_UMS_CONTEXT`](#rtl_ums_context)
- [`SILOOBJECT_ROOT_DIRECTORY`](#siloobject_root_directory)
- [`SILO_USER_SHARED_DATA`](#silo_user_shared_data)
- [`THREAD_BASIC_INFORMATION`](#thread_basic_information)
- [`THREAD_CYCLE_TIME_INFORMATION`](#thread_cycle_time_information)
- [`THREAD_LAST_SYSCALL_INFORMATION`](#thread_last_syscall_information)
- [`THREAD_NAME_INFORMATION`](#thread_name_information)
- [`THREAD_PERFORMANCE_DATA`](#thread_performance_data)
- [`THREAD_PROFILING_INFORMATION`](#thread_profiling_information)
- [`THREAD_TEB_INFORMATION`](#thread_teb_information)
- [`THREAD_TLS_INFORMATION`](#thread_tls_information)
- [`THREAD_UMS_INFORMATION`](#thread_ums_information)
- [`VM_COUNTERS`](#vm_counters)
- [`VM_COUNTERS_EX`](#vm_counters_ex)
- [`VM_COUNTERS_EX2`](#vm_counters_ex2)
- [`WOW64_PROCESS`](#wow64_process)

**Unions**

- [`PROCESS_DEVICEMAP_INFORMATION`](#process_devicemap_information)
- [`PROCESS_DEVICEMAP_INFORMATION_EX_u`](#process_devicemap_information_ex_u)
- [`PROCESS_MITIGATION_POLICY_INFORMATION_u`](#process_mitigation_policy_information_u)
- [`PROCESS_UPTIME_INFORMATION_u`](#process_uptime_information_u)
- [`PS_ATTRIBUTE_u`](#ps_attribute_u)
- [`PS_CREATE_INFO_u`](#ps_create_info_u)

**Functions**

- [`InitializePsProtection`](#initializepsprotection)
- [`NtAlertResumeThread`](#ntalertresumethread)
- [`NtAlertThread`](#ntalertthread)
- [`NtAlertThreadByThreadId`](#ntalertthreadbythreadid)
- [`NtAllocateReserveObject`](#ntallocatereserveobject)
- [`NtAssignProcessToJobObject`](#ntassignprocesstojobobject)
- [`NtCreateJobObject`](#ntcreatejobobject)
- [`NtCreateJobSet`](#ntcreatejobset)
- [`NtCreateProcess`](#ntcreateprocess)
- [`NtCreateProcessEx`](#ntcreateprocessex)
- [`NtCreateThread`](#ntcreatethread)
- [`NtCreateThreadEx`](#ntcreatethreadex)
- [`NtCreateUserProcess`](#ntcreateuserprocess)
- [`NtCurrentPeb`](#ntcurrentpeb)
- [`NtCurrentProcessId`](#ntcurrentprocessid)
- [`NtCurrentThreadId`](#ntcurrentthreadid)
- [`NtGetContextThread`](#ntgetcontextthread)
- [`NtGetCurrentProcessorNumber`](#ntgetcurrentprocessornumber)
- [`NtGetNextProcess`](#ntgetnextprocess)
- [`NtGetNextThread`](#ntgetnextthread)
- [`NtImpersonateThread`](#ntimpersonatethread)
- [`NtIsProcessInJob`](#ntisprocessinjob)
- [`NtOpenJobObject`](#ntopenjobobject)
- [`NtOpenProcess`](#ntopenprocess)
- [`NtOpenThread`](#ntopenthread)
- [`NtQueryInformationJobObject`](#ntqueryinformationjobobject)
- [`NtQueryInformationProcess`](#ntqueryinformationprocess)
- [`NtQueryInformationThread`](#ntqueryinformationthread)
- [`NtQueryPortInformationProcess`](#ntqueryportinformationprocess)
- [`NtQueueApcThread`](#ntqueueapcthread)
- [`NtQueueApcThreadEx`](#ntqueueapcthreadex)
- [`NtRegisterThreadTerminatePort`](#ntregisterthreadterminateport)
- [`NtResumeProcess`](#ntresumeprocess)
- [`NtResumeThread`](#ntresumethread)
- [`NtRevertContainerImpersonation`](#ntrevertcontainerimpersonation)
- [`NtSetContextThread`](#ntsetcontextthread)
- [`NtSetInformationJobObject`](#ntsetinformationjobobject)
- [`NtSetInformationProcess`](#ntsetinformationprocess)
- [`NtSetInformationThread`](#ntsetinformationthread)
- [`NtSetLdtEntries`](#ntsetldtentries)
- [`NtSuspendProcess`](#ntsuspendprocess)
- [`NtSuspendThread`](#ntsuspendthread)
- [`NtTerminateJobObject`](#ntterminatejobobject)
- [`NtTerminateProcess`](#ntterminateprocess)
- [`NtTerminateThread`](#ntterminatethread)
- [`NtTestAlert`](#nttestalert)
- [`NtWaitForAlertByThreadId`](#ntwaitforalertbythreadid)
- [`PsAttributeValue`](#psattributevalue)
- [`PsProtectedValue`](#psprotectedvalue)

**Constants**

- [`APC_FORCE_THREAD_SIGNAL`](#apc_force_thread_signal)
- [`GDI_HANDLE_BUFFER_SIZE`](#gdi_handle_buffer_size)
- [`GDI_HANDLE_BUFFER_SIZE32`](#gdi_handle_buffer_size32)
- [`GDI_HANDLE_BUFFER_SIZE64`](#gdi_handle_buffer_size64)
- [`MaxProcessInfoClass`](#maxprocessinfoclass)
- [`MaxProcessTlsOperation`](#maxprocesstlsoperation)
- [`MaxSubsystemInformationType`](#maxsubsysteminformationtype)
- [`MaxThreadInfoClass`](#maxthreadinfoclass)
- [`MaxThreadWorkloadClass`](#maxthreadworkloadclass)
- [`MemoryReserveIoCompletion`](#memoryreserveiocompletion)
- [`MemoryReserveTypeMax`](#memoryreservetypemax)
- [`MemoryReserveUserApc`](#memoryreserveuserapc)
- [`NtCurrentEffectiveToken`](#ntcurrenteffectivetoken)
- [`NtCurrentProcess`](#ntcurrentprocess)
- [`NtCurrentProcessToken`](#ntcurrentprocesstoken)
- [`NtCurrentSession`](#ntcurrentsession)
- [`NtCurrentSilo`](#ntcurrentsilo)
- [`NtCurrentThread`](#ntcurrentthread)
- [`NtCurrentThreadToken`](#ntcurrentthreadtoken)
- [`PROCESS_CREATE_FLAGS_BREAKAWAY`](#process_create_flags_breakaway)
- [`PROCESS_CREATE_FLAGS_CREATE_SESSION`](#process_create_flags_create_session)
- [`PROCESS_CREATE_FLAGS_EXTENDED_UNKNOWN`](#process_create_flags_extended_unknown)
- [`PROCESS_CREATE_FLAGS_INHERIT_FROM_PARENT`](#process_create_flags_inherit_from_parent)
- [`PROCESS_CREATE_FLAGS_INHERIT_HANDLES`](#process_create_flags_inherit_handles)
- [`PROCESS_CREATE_FLAGS_LARGE_PAGES`](#process_create_flags_large_pages)
- [`PROCESS_CREATE_FLAGS_LARGE_PAGE_SYSTEM_DLL`](#process_create_flags_large_page_system_dll)
- [`PROCESS_CREATE_FLAGS_NO_DEBUG_INHERIT`](#process_create_flags_no_debug_inherit)
- [`PROCESS_CREATE_FLAGS_OVERRIDE_ADDRESS_SPACE`](#process_create_flags_override_address_space)
- [`PROCESS_CREATE_FLAGS_PROTECTED_PROCESS`](#process_create_flags_protected_process)
- [`PROCESS_CREATE_FLAGS_SUSPENDED`](#process_create_flags_suspended)
- [`PROCESS_EXCEPTION_PORT_ALL_STATE_BITS`](#process_exception_port_all_state_bits)
- [`PROCESS_EXCEPTION_PORT_ALL_STATE_FLAGS`](#process_exception_port_all_state_flags)
- [`PROCESS_HANDLE_EXCEPTIONS_ENABLED`](#process_handle_exceptions_enabled)
- [`PROCESS_HANDLE_RAISE_EXCEPTION_ON_INVALID_HANDLE_CLOSE_DISABLED`](#process_handle_raise_exception_on_invalid_handle_close_disabled)
- [`PROCESS_HANDLE_RAISE_EXCEPTION_ON_INVALID_HANDLE_CLOSE_ENABLED`](#process_handle_raise_exception_on_invalid_handle_close_enabled)
- [`PROCESS_HANDLE_TRACE_TYPE_BADREF`](#process_handle_trace_type_badref)
- [`PROCESS_HANDLE_TRACE_TYPE_CLOSE`](#process_handle_trace_type_close)
- [`PROCESS_HANDLE_TRACE_TYPE_OPEN`](#process_handle_trace_type_open)
- [`PROCESS_HANDLE_TRACING_MAX_SLOTS`](#process_handle_tracing_max_slots)
- [`PROCESS_HANDLE_TRACING_MAX_STACKS`](#process_handle_tracing_max_stacks)
- [`PROCESS_LUID_DOSDEVICES_ONLY`](#process_luid_dosdevices_only)
- [`PROCESS_PRIORITY_CLASS_ABOVE_NORMAL`](#process_priority_class_above_normal)
- [`PROCESS_PRIORITY_CLASS_BELOW_NORMAL`](#process_priority_class_below_normal)
- [`PROCESS_PRIORITY_CLASS_HIGH`](#process_priority_class_high)
- [`PROCESS_PRIORITY_CLASS_IDLE`](#process_priority_class_idle)
- [`PROCESS_PRIORITY_CLASS_NORMAL`](#process_priority_class_normal)
- [`PROCESS_PRIORITY_CLASS_REALTIME`](#process_priority_class_realtime)
- [`PROCESS_PRIORITY_CLASS_UNKNOWN`](#process_priority_class_unknown)
- [`PROCESS_READWRITEVM_LOGGING_ENABLE_READVM`](#process_readwritevm_logging_enable_readvm)
- [`PROCESS_READWRITEVM_LOGGING_ENABLE_READVM_V`](#process_readwritevm_logging_enable_readvm_v)
- [`PROCESS_READWRITEVM_LOGGING_ENABLE_WRITEVM`](#process_readwritevm_logging_enable_writevm)
- [`PROCESS_READWRITEVM_LOGGING_ENABLE_WRITEVM_V`](#process_readwritevm_logging_enable_writevm_v)
- [`PS_ATTRIBUTE_ADDITIVE`](#ps_attribute_additive)
- [`PS_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY`](#ps_attribute_all_application_packages_policy)
- [`PS_ATTRIBUTE_BNO_ISOLATION`](#ps_attribute_bno_isolation)
- [`PS_ATTRIBUTE_CHILD_PROCESS_POLICY`](#ps_attribute_child_process_policy)
- [`PS_ATTRIBUTE_CLIENT_ID`](#ps_attribute_client_id)
- [`PS_ATTRIBUTE_DEBUG_PORT`](#ps_attribute_debug_port)
- [`PS_ATTRIBUTE_DESKTOP_APP_POLICY`](#ps_attribute_desktop_app_policy)
- [`PS_ATTRIBUTE_ERROR_MODE`](#ps_attribute_error_mode)
- [`PS_ATTRIBUTE_GROUP_AFFINITY`](#ps_attribute_group_affinity)
- [`PS_ATTRIBUTE_HANDLE_LIST`](#ps_attribute_handle_list)
- [`PS_ATTRIBUTE_IDEAL_PROCESSOR`](#ps_attribute_ideal_processor)
- [`PS_ATTRIBUTE_IMAGE_INFO`](#ps_attribute_image_info)
- [`PS_ATTRIBUTE_IMAGE_NAME`](#ps_attribute_image_name)
- [`PS_ATTRIBUTE_INPUT`](#ps_attribute_input)
- [`PS_ATTRIBUTE_JOB_LIST`](#ps_attribute_job_list)
- [`PS_ATTRIBUTE_MEMORY_RESERVE`](#ps_attribute_memory_reserve)
- [`PS_ATTRIBUTE_MITIGATION_OPTIONS`](#ps_attribute_mitigation_options)
- [`PS_ATTRIBUTE_NUMBER_MASK`](#ps_attribute_number_mask)
- [`PS_ATTRIBUTE_PARENT_PROCESS`](#ps_attribute_parent_process)
- [`PS_ATTRIBUTE_PREFERRED_NODE`](#ps_attribute_preferred_node)
- [`PS_ATTRIBUTE_PRIORITY_CLASS`](#ps_attribute_priority_class)
- [`PS_ATTRIBUTE_PROTECTION_LEVEL`](#ps_attribute_protection_level)
- [`PS_ATTRIBUTE_SAFE_OPEN_PROMPT_ORIGIN_CLAIM`](#ps_attribute_safe_open_prompt_origin_claim)
- [`PS_ATTRIBUTE_SECURE_PROCESS`](#ps_attribute_secure_process)
- [`PS_ATTRIBUTE_STD_HANDLE_INFO`](#ps_attribute_std_handle_info)
- [`PS_ATTRIBUTE_TEB_ADDRESS`](#ps_attribute_teb_address)
- [`PS_ATTRIBUTE_THREAD`](#ps_attribute_thread)
- [`PS_ATTRIBUTE_TOKEN`](#ps_attribute_token)
- [`PS_ATTRIBUTE_UMS_THREAD`](#ps_attribute_ums_thread)
- [`PS_ATTRIBUTE_WIN32K_FILTER`](#ps_attribute_win32k_filter)
- [`PS_MITIGATION_OPTION_ALLOW_DOWNGRADE_DYNAMIC_CODE_POLICY`](#ps_mitigation_option_allow_downgrade_dynamic_code_policy)
- [`PS_MITIGATION_OPTION_BLOCK_NON_MICROSOFT_BINARIES`](#ps_mitigation_option_block_non_microsoft_binaries)
- [`PS_MITIGATION_OPTION_BOTTOM_UP_ASLR`](#ps_mitigation_option_bottom_up_aslr)
- [`PS_MITIGATION_OPTION_CET_SHADOW_STACKS`](#ps_mitigation_option_cet_shadow_stacks)
- [`PS_MITIGATION_OPTION_CONTROL_FLOW_GUARD`](#ps_mitigation_option_control_flow_guard)
- [`PS_MITIGATION_OPTION_EXPORT_ADDRESS_FILTER`](#ps_mitigation_option_export_address_filter)
- [`PS_MITIGATION_OPTION_EXPORT_ADDRESS_FILTER_PLUS`](#ps_mitigation_option_export_address_filter_plus)
- [`PS_MITIGATION_OPTION_EXTENSION_POINT_DISABLE`](#ps_mitigation_option_extension_point_disable)
- [`PS_MITIGATION_OPTION_FONT_DISABLE`](#ps_mitigation_option_font_disable)
- [`PS_MITIGATION_OPTION_FORCE_RELOCATE_IMAGES`](#ps_mitigation_option_force_relocate_images)
- [`PS_MITIGATION_OPTION_HEAP_TERMINATE`](#ps_mitigation_option_heap_terminate)
- [`PS_MITIGATION_OPTION_HIGH_ENTROPY_ASLR`](#ps_mitigation_option_high_entropy_aslr)
- [`PS_MITIGATION_OPTION_IMAGE_LOAD_NO_LOW_LABEL`](#ps_mitigation_option_image_load_no_low_label)
- [`PS_MITIGATION_OPTION_IMAGE_LOAD_NO_REMOTE`](#ps_mitigation_option_image_load_no_remote)
- [`PS_MITIGATION_OPTION_IMAGE_LOAD_PREFER_SYSTEM32`](#ps_mitigation_option_image_load_prefer_system32)
- [`PS_MITIGATION_OPTION_IMPORT_ADDRESS_FILTER`](#ps_mitigation_option_import_address_filter)
- [`PS_MITIGATION_OPTION_LOADER_INTEGRITY_CONTINUITY`](#ps_mitigation_option_loader_integrity_continuity)
- [`PS_MITIGATION_OPTION_MODULE_TAMPERING_PROTECTION`](#ps_mitigation_option_module_tampering_protection)
- [`PS_MITIGATION_OPTION_NX`](#ps_mitigation_option_nx)
- [`PS_MITIGATION_OPTION_PROHIBIT_DYNAMIC_CODE`](#ps_mitigation_option_prohibit_dynamic_code)
- [`PS_MITIGATION_OPTION_RESTRICT_CHILD_PROCESS_CREATION`](#ps_mitigation_option_restrict_child_process_creation)
- [`PS_MITIGATION_OPTION_RESTRICT_INDIRECT_BRANCH_PREDICTION`](#ps_mitigation_option_restrict_indirect_branch_prediction)
- [`PS_MITIGATION_OPTION_RESTRICT_SET_THREAD_CONTEXT`](#ps_mitigation_option_restrict_set_thread_context)
- [`PS_MITIGATION_OPTION_RETURN_FLOW_GUARD`](#ps_mitigation_option_return_flow_guard)
- [`PS_MITIGATION_OPTION_ROP_CALLER_CHECK`](#ps_mitigation_option_rop_caller_check)
- [`PS_MITIGATION_OPTION_ROP_SIMEXEC`](#ps_mitigation_option_rop_simexec)
- [`PS_MITIGATION_OPTION_ROP_STACKPIVOT`](#ps_mitigation_option_rop_stackpivot)
- [`PS_MITIGATION_OPTION_SEHOP`](#ps_mitigation_option_sehop)
- [`PS_MITIGATION_OPTION_SPECULATIVE_STORE_BYPASS_DISABLE`](#ps_mitigation_option_speculative_store_bypass_disable)
- [`PS_MITIGATION_OPTION_STRICT_CONTROL_FLOW_GUARD`](#ps_mitigation_option_strict_control_flow_guard)
- [`PS_MITIGATION_OPTION_STRICT_HANDLE_CHECKS`](#ps_mitigation_option_strict_handle_checks)
- [`PS_MITIGATION_OPTION_WIN32K_SYSTEM_CALL_DISABLE`](#ps_mitigation_option_win32k_system_call_disable)
- [`PS_PROTECTED_AUDIT_MASK`](#ps_protected_audit_mask)
- [`PS_PROTECTED_SIGNER_MASK`](#ps_protected_signer_mask)
- [`PS_PROTECTED_TYPE_MASK`](#ps_protected_type_mask)
- [`PS_STD_ERROR_HANDLE`](#ps_std_error_handle)
- [`PS_STD_INPUT_HANDLE`](#ps_std_input_handle)
- [`PS_STD_OUTPUT_HANDLE`](#ps_std_output_handle)
- [`ProcessAccessToken`](#processaccesstoken)
- [`ProcessActivityThrottlePolicy`](#processactivitythrottlepolicy)
- [`ProcessActivityThrottleState`](#processactivitythrottlestate)
- [`ProcessAffinityMask`](#processaffinitymask)
- [`ProcessAffinityUpdateMode`](#processaffinityupdatemode)
- [`ProcessAllowedCpuSetsInformation`](#processallowedcpusetsinformation)
- [`ProcessBasePriority`](#processbasepriority)
- [`ProcessBasicInformation`](#processbasicinformation)
- [`ProcessBreakOnTermination`](#processbreakontermination)
- [`ProcessCaptureTrustletLiveDump`](#processcapturetrustletlivedump)
- [`ProcessCheckStackExtentsMode`](#processcheckstackextentsmode)
- [`ProcessChildProcessInformation`](#processchildprocessinformation)
- [`ProcessCombineSecurityDomainsInformation`](#processcombinesecuritydomainsinformation)
- [`ProcessCommandLineInformation`](#processcommandlineinformation)
- [`ProcessCommitReleaseInformation`](#processcommitreleaseinformation)
- [`ProcessConsoleHostProcess`](#processconsolehostprocess)
- [`ProcessCookie`](#processcookie)
- [`ProcessCycleTime`](#processcycletime)
- [`ProcessDebugAuthInformation`](#processdebugauthinformation)
- [`ProcessDebugFlags`](#processdebugflags)
- [`ProcessDebugObjectHandle`](#processdebugobjecthandle)
- [`ProcessDebugPort`](#processdebugport)
- [`ProcessDefaultCpuSetsInformation`](#processdefaultcpusetsinformation)
- [`ProcessDefaultHardErrorMode`](#processdefaultharderrormode)
- [`ProcessDeviceMap`](#processdevicemap)
- [`ProcessDisableSystemAllowedCpuSets`](#processdisablesystemallowedcpusets)
- [`ProcessDynamicFunctionTableInformation`](#processdynamicfunctiontableinformation)
- [`ProcessEnableAlignmentFaultFixup`](#processenablealignmentfaultfixup)
- [`ProcessEnableLogging`](#processenablelogging)
- [`ProcessEnableReadWriteVmLogging`](#processenablereadwritevmlogging)
- [`ProcessEnclaveInformation`](#processenclaveinformation)
- [`ProcessEnergyTrackingState`](#processenergytrackingstate)
- [`ProcessEnergyValues`](#processenergyvalues)
- [`ProcessExceptionPort`](#processexceptionport)
- [`ProcessExecuteFlags`](#processexecuteflags)
- [`ProcessFaultInformation`](#processfaultinformation)
- [`ProcessForegroundInformation`](#processforegroundinformation)
- [`ProcessGroupInformation`](#processgroupinformation)
- [`ProcessHandleCheckingMode`](#processhandlecheckingmode)
- [`ProcessHandleCount`](#processhandlecount)
- [`ProcessHandleInformation`](#processhandleinformation)
- [`ProcessHandleTable`](#processhandletable)
- [`ProcessHandleTracing`](#processhandletracing)
- [`ProcessHighGraphicsPriorityInformation`](#processhighgraphicspriorityinformation)
- [`ProcessImageFileMapping`](#processimagefilemapping)
- [`ProcessImageFileName`](#processimagefilename)
- [`ProcessImageFileNameWin32`](#processimagefilenamewin32)
- [`ProcessImageInformation`](#processimageinformation)
- [`ProcessImageSection`](#processimagesection)
- [`ProcessInPrivate`](#processinprivate)
- [`ProcessInstrumentationCallback`](#processinstrumentationcallback)
- [`ProcessIoCounters`](#processiocounters)
- [`ProcessIoPortHandlers`](#processioporthandlers)
- [`ProcessIoPriority`](#processiopriority)
- [`ProcessIumChallengeResponse`](#processiumchallengeresponse)
- [`ProcessJobMemoryInformation`](#processjobmemoryinformation)
- [`ProcessKeepAliveCount`](#processkeepalivecount)
- [`ProcessLUIDDeviceMapsEnabled`](#processluiddevicemapsenabled)
- [`ProcessLdtInformation`](#processldtinformation)
- [`ProcessLdtSize`](#processldtsize)
- [`ProcessLeapSecondInformation`](#processleapsecondinformation)
- [`ProcessLoaderDetour`](#processloaderdetour)
- [`ProcessManageWritesToExecutableMemory`](#processmanagewritestoexecutablememory)
- [`ProcessMemoryAllocationMode`](#processmemoryallocationmode)
- [`ProcessMemoryExhaustion`](#processmemoryexhaustion)
- [`ProcessMitigationPolicy`](#processmitigationpolicy)
- [`ProcessPagePriority`](#processpagepriority)
- [`ProcessPooledUsageAndLimits`](#processpooledusageandlimits)
- [`ProcessPriorityBoost`](#processpriorityboost)
- [`ProcessPriorityClass`](#processpriorityclass)
- [`ProcessProtectionInformation`](#processprotectioninformation)
- [`ProcessQuotaLimits`](#processquotalimits)
- [`ProcessRaisePriority`](#processraisepriority)
- [`ProcessRaiseUMExceptionOnInvalidHandleClose`](#processraiseumexceptiononinvalidhandleclose)
- [`ProcessResourceManagement`](#processresourcemanagement)
- [`ProcessRevokeFileHandles`](#processrevokefilehandles)
- [`ProcessSecurityDomainInformation`](#processsecuritydomaininformation)
- [`ProcessSequenceNumber`](#processsequencenumber)
- [`ProcessSessionInformation`](#processsessioninformation)
- [`ProcessSubsystemInformation`](#processsubsysteminformation)
- [`ProcessSubsystemProcess`](#processsubsystemprocess)
- [`ProcessSystemResourceManagement`](#processsystemresourcemanagement)
- [`ProcessTelemetryCoverage`](#processtelemetrycoverage)
- [`ProcessTelemetryIdInformation`](#processtelemetryidinformation)
- [`ProcessThreadStackAllocation`](#processthreadstackallocation)
- [`ProcessTimes`](#processtimes)
- [`ProcessTlsReplaceIndex`](#processtlsreplaceindex)
- [`ProcessTlsReplaceVector`](#processtlsreplacevector)
- [`ProcessTokenVirtualizationEnabled`](#processtokenvirtualizationenabled)
- [`ProcessUptimeInformation`](#processuptimeinformation)
- [`ProcessUserModeIOPL`](#processusermodeiopl)
- [`ProcessVmCounters`](#processvmcounters)
- [`ProcessWakeInformation`](#processwakeinformation)
- [`ProcessWin32kSyscallFilterInformation`](#processwin32ksyscallfilterinformation)
- [`ProcessWindowInformation`](#processwindowinformation)
- [`ProcessWorkingSetControl`](#processworkingsetcontrol)
- [`ProcessWorkingSetEmpty`](#processworkingsetempty)
- [`ProcessWorkingSetOperationMax`](#processworkingsetoperationmax)
- [`ProcessWorkingSetSwap`](#processworkingsetswap)
- [`ProcessWorkingSetWatch`](#processworkingsetwatch)
- [`ProcessWorkingSetWatchEx`](#processworkingsetwatchex)
- [`ProcessWow64Information`](#processwow64information)
- [`ProcessWx86Information`](#processwx86information)
- [`PsAlwaysDuplicate`](#psalwaysduplicate)
- [`PsAttributeAllApplicationPackagesPolicy`](#psattributeallapplicationpackagespolicy)
- [`PsAttributeBnoIsolation`](#psattributebnoisolation)
- [`PsAttributeChildProcessPolicy`](#psattributechildprocesspolicy)
- [`PsAttributeChpe`](#psattributechpe)
- [`PsAttributeClientId`](#psattributeclientid)
- [`PsAttributeDebugPort`](#psattributedebugport)
- [`PsAttributeDesktopAppPolicy`](#psattributedesktopapppolicy)
- [`PsAttributeErrorMode`](#psattributeerrormode)
- [`PsAttributeGroupAffinity`](#psattributegroupaffinity)
- [`PsAttributeHandleList`](#psattributehandlelist)
- [`PsAttributeIdealProcessor`](#psattributeidealprocessor)
- [`PsAttributeImageInfo`](#psattributeimageinfo)
- [`PsAttributeImageName`](#psattributeimagename)
- [`PsAttributeJobList`](#psattributejoblist)
- [`PsAttributeMax`](#psattributemax)
- [`PsAttributeMemoryReserve`](#psattributememoryreserve)
- [`PsAttributeMitigationOptions`](#psattributemitigationoptions)
- [`PsAttributeParentProcess`](#psattributeparentprocess)
- [`PsAttributePreferredNode`](#psattributepreferrednode)
- [`PsAttributePriorityClass`](#psattributepriorityclass)
- [`PsAttributeProtectionLevel`](#psattributeprotectionlevel)
- [`PsAttributeSafeOpenPromptOriginClaim`](#psattributesafeopenpromptoriginclaim)
- [`PsAttributeSecureProcess`](#psattributesecureprocess)
- [`PsAttributeStdHandleInfo`](#psattributestdhandleinfo)
- [`PsAttributeTebAddress`](#psattributetebaddress)
- [`PsAttributeToken`](#psattributetoken)
- [`PsAttributeUmsThread`](#psattributeumsthread)
- [`PsAttributeWin32kFilter`](#psattributewin32kfilter)
- [`PsCreateFailExeFormat`](#pscreatefailexeformat)
- [`PsCreateFailExeName`](#pscreatefailexename)
- [`PsCreateFailMachineMismatch`](#pscreatefailmachinemismatch)
- [`PsCreateFailOnFileOpen`](#pscreatefailonfileopen)
- [`PsCreateFailOnSectionCreate`](#pscreatefailonsectioncreate)
- [`PsCreateInitialState`](#pscreateinitialstate)
- [`PsCreateMaximumStates`](#pscreatemaximumstates)
- [`PsCreateSuccess`](#pscreatesuccess)
- [`PsMaxStdHandleStates`](#psmaxstdhandlestates)
- [`PsNeverDuplicate`](#psneverduplicate)
- [`PsProtectedSignerAntimalware`](#psprotectedsignerantimalware)
- [`PsProtectedSignerApp`](#psprotectedsignerapp)
- [`PsProtectedSignerAuthenticode`](#psprotectedsignerauthenticode)
- [`PsProtectedSignerCodeGen`](#psprotectedsignercodegen)
- [`PsProtectedSignerLsa`](#psprotectedsignerlsa)
- [`PsProtectedSignerMax`](#psprotectedsignermax)
- [`PsProtectedSignerNone`](#psprotectedsignernone)
- [`PsProtectedSignerWinSystem`](#psprotectedsignerwinsystem)
- [`PsProtectedSignerWinTcb`](#psprotectedsignerwintcb)
- [`PsProtectedSignerWindows`](#psprotectedsignerwindows)
- [`PsProtectedTypeMax`](#psprotectedtypemax)
- [`PsProtectedTypeNone`](#psprotectedtypenone)
- [`PsProtectedTypeProtected`](#psprotectedtypeprotected)
- [`PsProtectedTypeProtectedLight`](#psprotectedtypeprotectedlight)
- [`PsRequestDuplicate`](#psrequestduplicate)
- [`SubsystemInformationTypeWSL`](#subsysteminformationtypewsl)
- [`SubsystemInformationTypeWin32`](#subsysteminformationtypewin32)
- [`THREAD_CREATE_FLAGS_ACCESS_CHECK_IN_TARGET`](#thread_create_flags_access_check_in_target)
- [`THREAD_CREATE_FLAGS_CREATE_SUSPENDED`](#thread_create_flags_create_suspended)
- [`THREAD_CREATE_FLAGS_HAS_SECURITY_DESCRIPTOR`](#thread_create_flags_has_security_descriptor)
- [`THREAD_CREATE_FLAGS_HIDE_FROM_DEBUGGER`](#thread_create_flags_hide_from_debugger)
- [`THREAD_CREATE_FLAGS_INITIAL_THREAD`](#thread_create_flags_initial_thread)
- [`THREAD_CREATE_FLAGS_SKIP_THREAD_ATTACH`](#thread_create_flags_skip_thread_attach)
- [`TLS_EXPANSION_SLOTS`](#tls_expansion_slots)
- [`ThreadActualBasePriority`](#threadactualbasepriority)
- [`ThreadActualGroupAffinity`](#threadactualgroupaffinity)
- [`ThreadAffinityMask`](#threadaffinitymask)
- [`ThreadAmILastThread`](#threadamilastthread)
- [`ThreadAttachContainer`](#threadattachcontainer)
- [`ThreadBasePriority`](#threadbasepriority)
- [`ThreadBasicInformation`](#threadbasicinformation)
- [`ThreadBreakOnTermination`](#threadbreakontermination)
- [`ThreadCSwitchMon`](#threadcswitchmon)
- [`ThreadCSwitchPmu`](#threadcswitchpmu)
- [`ThreadContainerId`](#threadcontainerid)
- [`ThreadCounterProfiling`](#threadcounterprofiling)
- [`ThreadCpuAccountingInformation`](#threadcpuaccountinginformation)
- [`ThreadCycleTime`](#threadcycletime)
- [`ThreadDbgkWerReportActive`](#threaddbgkwerreportactive)
- [`ThreadDescriptorTableEntry`](#threaddescriptortableentry)
- [`ThreadDynamicCodePolicyInfo`](#threaddynamiccodepolicyinfo)
- [`ThreadEnableAlignmentFaultFixup`](#threadenablealignmentfaultfixup)
- [`ThreadEventPair`](#threadeventpair)
- [`ThreadExplicitCaseSensitivity`](#threadexplicitcasesensitivity)
- [`ThreadGroupInformation`](#threadgroupinformation)
- [`ThreadHeterogeneousCpuPolicy`](#threadheterogeneouscpupolicy)
- [`ThreadHideFromDebugger`](#threadhidefromdebugger)
- [`ThreadIdealProcessor`](#threadidealprocessor)
- [`ThreadIdealProcessorEx`](#threadidealprocessorex)
- [`ThreadImpersonationToken`](#threadimpersonationtoken)
- [`ThreadIoPriority`](#threadiopriority)
- [`ThreadIsIoPending`](#threadisiopending)
- [`ThreadIsTerminated`](#threadisterminated)
- [`ThreadLastSystemCall`](#threadlastsystemcall)
- [`ThreadManageWritesToExecutableMemory`](#threadmanagewritestoexecutablememory)
- [`ThreadNameInformation`](#threadnameinformation)
- [`ThreadPagePriority`](#threadpagepriority)
- [`ThreadPerformanceCount`](#threadperformancecount)
- [`ThreadPowerThrottlingState`](#threadpowerthrottlingstate)
- [`ThreadPriority`](#threadpriority)
- [`ThreadPriorityBoost`](#threadpriorityboost)
- [`ThreadQuerySetWin32StartAddress`](#threadquerysetwin32startaddress)
- [`ThreadSelectedCpuSets`](#threadselectedcpusets)
- [`ThreadSetTlsArrayAddress`](#threadsettlsarrayaddress)
- [`ThreadSubsystemInformation`](#threadsubsysteminformation)
- [`ThreadSuspendCount`](#threadsuspendcount)
- [`ThreadSwitchLegacyState`](#threadswitchlegacystate)
- [`ThreadSystemThreadInformation`](#threadsystemthreadinformation)
- [`ThreadTebInformation`](#threadtebinformation)
- [`ThreadTimes`](#threadtimes)
- [`ThreadUmsInformation`](#threadumsinformation)
- [`ThreadWorkOnBehalfTicket`](#threadworkonbehalfticket)
- [`ThreadWorkloadClass`](#threadworkloadclass)
- [`ThreadWorkloadClassDefault`](#threadworkloadclassdefault)
- [`ThreadWorkloadClassGraphics`](#threadworkloadclassgraphics)
- [`ThreadWow64Context`](#threadwow64context)
- [`ThreadZeroTlsCell`](#threadzerotlscell)
- [`UmsInformationCommandAttach`](#umsinformationcommandattach)
- [`UmsInformationCommandDetach`](#umsinformationcommanddetach)
- [`UmsInformationCommandInvalid`](#umsinformationcommandinvalid)
- [`UmsInformationCommandQuery`](#umsinformationcommandquery)
- [`ZwCurrentProcess`](#zwcurrentprocess)
- [`ZwCurrentSession`](#zwcurrentsession)
- [`ZwCurrentThread`](#zwcurrentthread)

**Type Aliases**

- [`GDI_HANDLE_BUFFER`](#gdi_handle_buffer)
- [`GDI_HANDLE_BUFFER32`](#gdi_handle_buffer32)
- [`GDI_HANDLE_BUFFER64`](#gdi_handle_buffer64)
- [`MEMORY_RESERVE_TYPE`](#memory_reserve_type)
- [`PCOUNTER_READING`](#pcounter_reading)
- [`PINITIAL_TEB`](#pinitial_teb)
- [`PJOBOBJECT_ENERGY_TRACKING_STATE`](#pjobobject_energy_tracking_state)
- [`PJOBOBJECT_EXTENDED_ACCOUNTING_INFORMATION`](#pjobobject_extended_accounting_information)
- [`PJOBOBJECT_FREEZE_INFORMATION`](#pjobobject_freeze_information)
- [`PJOBOBJECT_INTERFERENCE_INFORMATION`](#pjobobject_interference_information)
- [`PJOBOBJECT_MEMORY_USAGE_INFORMATION`](#pjobobject_memory_usage_information)
- [`PJOBOBJECT_MEMORY_USAGE_INFORMATION_V2`](#pjobobject_memory_usage_information_v2)
- [`PJOBOBJECT_WAKE_FILTER`](#pjobobject_wake_filter)
- [`PJOBOBJECT_WAKE_INFORMATION`](#pjobobject_wake_information)
- [`PJOBOBJECT_WAKE_INFORMATION_V1`](#pjobobject_wake_information_v1)
- [`PKERNEL_USER_TIMES`](#pkernel_user_times)
- [`PMANAGE_WRITES_TO_EXECUTABLE_MEMORY`](#pmanage_writes_to_executable_memory)
- [`PPAGE_PRIORITY_INFORMATION`](#ppage_priority_information)
- [`PPEB_LDR_DATA`](#ppeb_ldr_data)
- [`PPOOLED_USAGE_AND_LIMITS`](#ppooled_usage_and_limits)
- [`PPROCESS_ACCESS_TOKEN`](#pprocess_access_token)
- [`PPROCESS_AFFINITY_UPDATE_MODE`](#pprocess_affinity_update_mode)
- [`PPROCESS_BASIC_INFORMATION`](#pprocess_basic_information)
- [`PPROCESS_CHILD_PROCESS_INFORMATION`](#pprocess_child_process_information)
- [`PPROCESS_COMBINE_SECURITY_DOMAINS_INFORMATION`](#pprocess_combine_security_domains_information)
- [`PPROCESS_COMMIT_RELEASE_INFORMATION`](#pprocess_commit_release_information)
- [`PPROCESS_CYCLE_TIME_INFORMATION`](#pprocess_cycle_time_information)
- [`PPROCESS_DEVICEMAP_INFORMATION`](#pprocess_devicemap_information)
- [`PPROCESS_DEVICEMAP_INFORMATION_EX`](#pprocess_devicemap_information_ex)
- [`PPROCESS_ENERGY_TRACKING_STATE`](#pprocess_energy_tracking_state)
- [`PPROCESS_EXCEPTION_PORT`](#pprocess_exception_port)
- [`PPROCESS_EXTENDED_BASIC_INFORMATION`](#pprocess_extended_basic_information)
- [`PPROCESS_FAULT_INFORMATION`](#pprocess_fault_information)
- [`PPROCESS_FOREGROUND_BACKGROUND`](#pprocess_foreground_background)
- [`PPROCESS_HANDLE_INFORMATION`](#pprocess_handle_information)
- [`PPROCESS_HANDLE_SNAPSHOT_INFORMATION`](#pprocess_handle_snapshot_information)
- [`PPROCESS_HANDLE_TABLE_ENTRY_INFO`](#pprocess_handle_table_entry_info)
- [`PPROCESS_HANDLE_TRACING_ENABLE`](#pprocess_handle_tracing_enable)
- [`PPROCESS_HANDLE_TRACING_ENABLE_EX`](#pprocess_handle_tracing_enable_ex)
- [`PPROCESS_HANDLE_TRACING_ENTRY`](#pprocess_handle_tracing_entry)
- [`PPROCESS_HANDLE_TRACING_QUERY`](#pprocess_handle_tracing_query)
- [`PPROCESS_INSTRUMENTATION_CALLBACK_INFORMATION`](#pprocess_instrumentation_callback_information)
- [`PPROCESS_JOB_MEMORY_INFO`](#pprocess_job_memory_info)
- [`PPROCESS_KEEPALIVE_COUNT_INFORMATION`](#pprocess_keepalive_count_information)
- [`PPROCESS_LDT_INFORMATION`](#pprocess_ldt_information)
- [`PPROCESS_LDT_SIZE`](#pprocess_ldt_size)
- [`PPROCESS_LEAP_SECOND_INFORMATION`](#pprocess_leap_second_information)
- [`PPROCESS_LOGGING_INFORMATION`](#pprocess_logging_information)
- [`PPROCESS_MEMORY_ALLOCATION_MODE`](#pprocess_memory_allocation_mode)
- [`PPROCESS_MITIGATION_POLICY_INFORMATION`](#pprocess_mitigation_policy_information)
- [`PPROCESS_PRIORITY_CLASS`](#pprocess_priority_class)
- [`PPROCESS_READWRITEVM_LOGGING_INFORMATION`](#pprocess_readwritevm_logging_information)
- [`PPROCESS_REVOKE_FILE_HANDLES_INFORMATION`](#pprocess_revoke_file_handles_information)
- [`PPROCESS_SECURITY_DOMAIN_INFORMATION`](#pprocess_security_domain_information)
- [`PPROCESS_SESSION_INFORMATION`](#pprocess_session_information)
- [`PPROCESS_STACK_ALLOCATION_INFORMATION`](#pprocess_stack_allocation_information)
- [`PPROCESS_STACK_ALLOCATION_INFORMATION_EX`](#pprocess_stack_allocation_information_ex)
- [`PPROCESS_SYSTEM_RESOURCE_MANAGEMENT`](#pprocess_system_resource_management)
- [`PPROCESS_TELEMETRY_ID_INFORMATION`](#pprocess_telemetry_id_information)
- [`PPROCESS_TLS_INFORMATION`](#pprocess_tls_information)
- [`PPROCESS_TLS_INFORMATION_TYPE`](#pprocess_tls_information_type)
- [`PPROCESS_UPTIME_INFORMATION`](#pprocess_uptime_information)
- [`PPROCESS_WAKE_INFORMATION`](#pprocess_wake_information)
- [`PPROCESS_WINDOW_INFORMATION`](#pprocess_window_information)
- [`PPROCESS_WORKING_SET_CONTROL`](#pprocess_working_set_control)
- [`PPROCESS_WS_WATCH_INFORMATION`](#pprocess_ws_watch_information)
- [`PPROCESS_WS_WATCH_INFORMATION_EX`](#pprocess_ws_watch_information_ex)
- [`PPS_APC_ROUTINE`](#pps_apc_routine)
- [`PPS_ATTRIBUTE`](#pps_attribute)
- [`PPS_ATTRIBUTE_LIST`](#pps_attribute_list)
- [`PPS_BNO_ISOLATION_PARAMETERS`](#pps_bno_isolation_parameters)
- [`PPS_CREATE_INFO`](#pps_create_info)
- [`PPS_MEMORY_RESERVE`](#pps_memory_reserve)
- [`PPS_PROTECTION`](#pps_protection)
- [`PPS_STD_HANDLE_INFO`](#pps_std_handle_info)
- [`PROCESSINFOCLASS`](#processinfoclass)
- [`PROCESS_TLS_INFORMATION_TYPE`](#process_tls_information_type)
- [`PROCESS_WORKING_SET_OPERATION`](#process_working_set_operation)
- [`PRTL_UMS_COMPLETION_LIST`](#prtl_ums_completion_list)
- [`PRTL_UMS_CONTEXT`](#prtl_ums_context)
- [`PSILOOBJECT_ROOT_DIRECTORY`](#psiloobject_root_directory)
- [`PSILO_USER_SHARED_DATA`](#psilo_user_shared_data)
- [`PS_ATTRIBUTE_NUM`](#ps_attribute_num)
- [`PS_CREATE_STATE`](#ps_create_state)
- [`PS_MITIGATION_OPTION`](#ps_mitigation_option)
- [`PS_PROTECTED_SIGNER`](#ps_protected_signer)
- [`PS_PROTECTED_TYPE`](#ps_protected_type)
- [`PS_STD_HANDLE_STATE`](#ps_std_handle_state)
- [`PTHREAD_BASIC_INFORMATION`](#pthread_basic_information)
- [`PTHREAD_CYCLE_TIME_INFORMATION`](#pthread_cycle_time_information)
- [`PTHREAD_LAST_SYSCALL_INFORMATION`](#pthread_last_syscall_information)
- [`PTHREAD_NAME_INFORMATION`](#pthread_name_information)
- [`PTHREAD_PERFORMANCE_DATA`](#pthread_performance_data)
- [`PTHREAD_PROFILING_INFORMATION`](#pthread_profiling_information)
- [`PTHREAD_TEB_INFORMATION`](#pthread_teb_information)
- [`PTHREAD_TLS_INFORMATION`](#pthread_tls_information)
- [`PTHREAD_UMS_INFORMATION`](#pthread_ums_information)
- [`PVM_COUNTERS`](#pvm_counters)
- [`PVM_COUNTERS_EX`](#pvm_counters_ex)
- [`PVM_COUNTERS_EX2`](#pvm_counters_ex2)
- [`PWOW64_PROCESS`](#pwow64_process)
- [`SUBSYSTEM_INFORMATION_TYPE`](#subsystem_information_type)
- [`THREADINFOCLASS`](#threadinfoclass)
- [`THREAD_UMS_INFORMATION_COMMAND`](#thread_ums_information_command)
- [`THREAD_WORKLOAD_CLASS`](#thread_workload_class)

---

## ntapi::ntpsapi::APC_FORCE_THREAD_SIGNAL

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::COUNTER_READING

*Struct*

**Fields:**
- `Type: winapi::um::winnt::HARDWARE_COUNTER_TYPE`
- `Index: winapi::shared::ntdef::ULONG`
- `Start: winapi::shared::basetsd::ULONG64`
- `Total: winapi::shared::basetsd::ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> COUNTER_READING`



## ntapi::ntpsapi::GDI_HANDLE_BUFFER

*Type Alias*: `[winapi::shared::ntdef::ULONG; 60]`



## ntapi::ntpsapi::GDI_HANDLE_BUFFER32

*Type Alias*: `[winapi::shared::ntdef::ULONG; 34]`



## ntapi::ntpsapi::GDI_HANDLE_BUFFER64

*Type Alias*: `[winapi::shared::ntdef::ULONG; 60]`



## ntapi::ntpsapi::GDI_HANDLE_BUFFER_SIZE

*Constant*: `usize`



## ntapi::ntpsapi::GDI_HANDLE_BUFFER_SIZE32

*Constant*: `usize`



## ntapi::ntpsapi::GDI_HANDLE_BUFFER_SIZE64

*Constant*: `usize`



## ntapi::ntpsapi::INITIAL_TEB

*Struct*

**Fields:**
- `OldInitialTeb: INITIAL_TEB_OldInitialTeb`
- `StackBase: winapi::shared::ntdef::PVOID`
- `StackLimit: winapi::shared::ntdef::PVOID`
- `StackAllocationBase: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> INITIAL_TEB`



## ntapi::ntpsapi::INITIAL_TEB_OldInitialTeb

*Struct*

**Fields:**
- `OldStackBase: winapi::shared::ntdef::PVOID`
- `OldStackLimit: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> INITIAL_TEB_OldInitialTeb`



## ntapi::ntpsapi::InitializePsProtection

*Function*

```rust
fn InitializePsProtection(aProtectionLevelPtr: & mut PS_PROTECTION, aSigner: PS_PROTECTED_SIGNER, aAudit: u8, aType: PS_PROTECTED_TYPE)
```



## ntapi::ntpsapi::JOBOBJECT_ENERGY_TRACKING_STATE

*Struct*

**Fields:**
- `Value: winapi::shared::basetsd::ULONG64`
- `UpdateMask: winapi::shared::ntdef::ULONG`
- `DesiredState: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_ENERGY_TRACKING_STATE`



## ntapi::ntpsapi::JOBOBJECT_EXTENDED_ACCOUNTING_INFORMATION

*Struct*

**Fields:**
- `BasicInfo: winapi::um::winnt::JOBOBJECT_BASIC_ACCOUNTING_INFORMATION`
- `IoInfo: winapi::um::winnt::IO_COUNTERS`
- `DiskIoInfo: crate::ntexapi::PROCESS_DISK_COUNTERS`
- `ContextSwitches: winapi::shared::basetsd::ULONG64`
- `TotalCycleTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ReadyTime: winapi::shared::basetsd::ULONG64`
- `EnergyValues: crate::ntexapi::PROCESS_ENERGY_VALUES`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_EXTENDED_ACCOUNTING_INFORMATION`



## ntapi::ntpsapi::JOBOBJECT_FREEZE_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `Freeze: winapi::shared::ntdef::BOOLEAN`
- `Swap: winapi::shared::ntdef::BOOLEAN`
- `Reserved0: [winapi::shared::ntdef::UCHAR; 2]`
- `WakeFilter: JOBOBJECT_WAKE_FILTER`

**Methods:**

- `fn FreezeOperation(self: &Self) -> ULONG`
- `fn set_FreezeOperation(self: & mut Self, val: ULONG)`
- `fn FilterOperation(self: &Self) -> ULONG`
- `fn set_FilterOperation(self: & mut Self, val: ULONG)`
- `fn SwapOperation(self: &Self) -> ULONG`
- `fn set_SwapOperation(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_FREEZE_INFORMATION`



## ntapi::ntpsapi::JOBOBJECT_INTERFERENCE_INFORMATION

*Struct*

**Fields:**
- `Count: winapi::shared::basetsd::ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_INTERFERENCE_INFORMATION`



## ntapi::ntpsapi::JOBOBJECT_MEMORY_USAGE_INFORMATION

*Struct*

**Fields:**
- `JobMemory: winapi::shared::basetsd::ULONG64`
- `PeakJobMemoryUsed: winapi::shared::basetsd::ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_MEMORY_USAGE_INFORMATION`



## ntapi::ntpsapi::JOBOBJECT_MEMORY_USAGE_INFORMATION_V2

*Struct*

**Fields:**
- `BasicInfo: JOBOBJECT_MEMORY_USAGE_INFORMATION`
- `JobSharedMemory: winapi::shared::basetsd::ULONG64`
- `Reserved: [winapi::shared::basetsd::ULONG64; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_MEMORY_USAGE_INFORMATION_V2`



## ntapi::ntpsapi::JOBOBJECT_WAKE_FILTER

*Struct*

**Fields:**
- `HighEdgeFilter: winapi::shared::ntdef::ULONG`
- `LowEdgeFilter: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_WAKE_FILTER`



## ntapi::ntpsapi::JOBOBJECT_WAKE_INFORMATION

*Struct*

**Fields:**
- `NotificationChannel: winapi::shared::ntdef::HANDLE`
- `WakeCounters: [winapi::shared::basetsd::ULONG64; 7]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_WAKE_INFORMATION`



## ntapi::ntpsapi::JOBOBJECT_WAKE_INFORMATION_V1

*Struct*

**Fields:**
- `NotificationChannel: winapi::shared::ntdef::HANDLE`
- `WakeCounters: [winapi::shared::basetsd::ULONG64; 4]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> JOBOBJECT_WAKE_INFORMATION_V1`



## ntapi::ntpsapi::KERNEL_USER_TIMES

*Struct*

**Fields:**
- `CreateTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ExitTime: winapi::shared::ntdef::LARGE_INTEGER`
- `KernelTime: winapi::shared::ntdef::LARGE_INTEGER`
- `UserTime: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERNEL_USER_TIMES`



## ntapi::ntpsapi::MANAGE_WRITES_TO_EXECUTABLE_MEMORY

*Struct*

**Fields:**
- `BitFields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn Machine(self: &Self) -> ULONG`
- `fn set_Machine(self: & mut Self, val: ULONG)`
- `fn KernelMode(self: &Self) -> ULONG`
- `fn set_KernelMode(self: & mut Self, val: ULONG)`
- `fn UserMode(self: &Self) -> ULONG`
- `fn set_UserMode(self: & mut Self, val: ULONG)`
- `fn Native(self: &Self) -> ULONG`
- `fn set_Native(self: & mut Self, val: ULONG)`
- `fn Process(self: &Self) -> ULONG`
- `fn set_Process(self: & mut Self, val: ULONG)`
- `fn ReservedZero0(self: &Self) -> ULONG`
- `fn set_ReservedZero0(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MANAGE_WRITES_TO_EXECUTABLE_MEMORY`



## ntapi::ntpsapi::MEMORY_RESERVE_TYPE

*Type Alias*: `u32`



## ntapi::ntpsapi::MaxProcessInfoClass

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::MaxProcessTlsOperation

*Constant*: `PROCESS_TLS_INFORMATION_TYPE`



## ntapi::ntpsapi::MaxSubsystemInformationType

*Constant*: `SUBSYSTEM_INFORMATION_TYPE`



## ntapi::ntpsapi::MaxThreadInfoClass

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::MaxThreadWorkloadClass

*Constant*: `THREAD_WORKLOAD_CLASS`



## ntapi::ntpsapi::MemoryReserveIoCompletion

*Constant*: `MEMORY_RESERVE_TYPE`



## ntapi::ntpsapi::MemoryReserveTypeMax

*Constant*: `MEMORY_RESERVE_TYPE`



## ntapi::ntpsapi::MemoryReserveUserApc

*Constant*: `MEMORY_RESERVE_TYPE`



## ntapi::ntpsapi::NtAlertResumeThread

*Function*

```rust
fn NtAlertResumeThread(ThreadHandle: HANDLE, PreviousSuspendCount: PULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtAlertThread

*Function*

```rust
fn NtAlertThread(ThreadHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtAlertThreadByThreadId

*Function*

```rust
fn NtAlertThreadByThreadId(ThreadId: HANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtAllocateReserveObject

*Function*

```rust
fn NtAllocateReserveObject(MemoryReserveHandle: PHANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, Type: MEMORY_RESERVE_TYPE) -> NTSTATUS
```



## ntapi::ntpsapi::NtAssignProcessToJobObject

*Function*

```rust
fn NtAssignProcessToJobObject(JobHandle: HANDLE, ProcessHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtCreateJobObject

*Function*

```rust
fn NtCreateJobObject(JobHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntpsapi::NtCreateJobSet

*Function*

```rust
fn NtCreateJobSet(NumJob: ULONG, UserJobSet: PJOB_SET_ARRAY, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtCreateProcess

*Function*

```rust
fn NtCreateProcess(ProcessHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ParentProcess: HANDLE, InheritObjectTable: BOOLEAN, SectionHandle: HANDLE, DebugPort: HANDLE, ExceptionPort: HANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtCreateProcessEx

*Function*

```rust
fn NtCreateProcessEx(ProcessHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ParentProcess: HANDLE, Flags: ULONG, SectionHandle: HANDLE, DebugPort: HANDLE, ExceptionPort: HANDLE, JobMemberLevel: ULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtCreateThread

*Function*

```rust
fn NtCreateThread(ThreadHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ProcessHandle: HANDLE, ClientId: PCLIENT_ID, ThreadContext: PCONTEXT, InitialTeb: PINITIAL_TEB, CreateSuspended: BOOLEAN) -> NTSTATUS
```



## ntapi::ntpsapi::NtCreateThreadEx

*Function*

```rust
fn NtCreateThreadEx(ThreadHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ProcessHandle: HANDLE, StartRoutine: PVOID, Argument: PVOID, CreateFlags: ULONG, ZeroBits: SIZE_T, StackSize: SIZE_T, MaximumStackSize: SIZE_T, AttributeList: PPS_ATTRIBUTE_LIST) -> NTSTATUS
```



## ntapi::ntpsapi::NtCreateUserProcess

*Function*

```rust
fn NtCreateUserProcess(ProcessHandle: PHANDLE, ThreadHandle: PHANDLE, ProcessDesiredAccess: ACCESS_MASK, ThreadDesiredAccess: ACCESS_MASK, ProcessObjectAttributes: POBJECT_ATTRIBUTES, ThreadObjectAttributes: POBJECT_ATTRIBUTES, ProcessFlags: ULONG, ThreadFlags: ULONG, ProcessParameters: PVOID, CreateInfo: PPS_CREATE_INFO, AttributeList: PPS_ATTRIBUTE_LIST) -> NTSTATUS
```



## ntapi::ntpsapi::NtCurrentEffectiveToken

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::NtCurrentPeb

*Function*

```rust
fn NtCurrentPeb() -> crate::ntpebteb::PPEB
```



## ntapi::ntpsapi::NtCurrentProcess

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::NtCurrentProcessId

*Function*

```rust
fn NtCurrentProcessId() -> winapi::shared::ntdef::HANDLE
```



## ntapi::ntpsapi::NtCurrentProcessToken

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::NtCurrentSession

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::NtCurrentSilo

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::NtCurrentThread

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::NtCurrentThreadId

*Function*

```rust
fn NtCurrentThreadId() -> winapi::shared::ntdef::HANDLE
```



## ntapi::ntpsapi::NtCurrentThreadToken

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::NtGetContextThread

*Function*

```rust
fn NtGetContextThread(ThreadHandle: HANDLE, ThreadContext: PCONTEXT) -> NTSTATUS
```



## ntapi::ntpsapi::NtGetCurrentProcessorNumber

*Function*

```rust
fn NtGetCurrentProcessorNumber() -> ULONG
```



## ntapi::ntpsapi::NtGetNextProcess

*Function*

```rust
fn NtGetNextProcess(ProcessHandle: HANDLE, DesiredAccess: ACCESS_MASK, HandleAttributes: ULONG, Flags: ULONG, NewProcessHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtGetNextThread

*Function*

```rust
fn NtGetNextThread(ProcessHandle: HANDLE, ThreadHandle: HANDLE, DesiredAccess: ACCESS_MASK, HandleAttributes: ULONG, Flags: ULONG, NewThreadHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtImpersonateThread

*Function*

```rust
fn NtImpersonateThread(ServerThreadHandle: HANDLE, ClientThreadHandle: HANDLE, SecurityQos: PSECURITY_QUALITY_OF_SERVICE) -> NTSTATUS
```



## ntapi::ntpsapi::NtIsProcessInJob

*Function*

```rust
fn NtIsProcessInJob(ProcessHandle: HANDLE, JobHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtOpenJobObject

*Function*

```rust
fn NtOpenJobObject(JobHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntpsapi::NtOpenProcess

*Function*

```rust
fn NtOpenProcess(ProcessHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ClientId: PCLIENT_ID) -> NTSTATUS
```



## ntapi::ntpsapi::NtOpenThread

*Function*

```rust
fn NtOpenThread(ThreadHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ClientId: PCLIENT_ID) -> NTSTATUS
```



## ntapi::ntpsapi::NtQueryInformationJobObject

*Function*

```rust
fn NtQueryInformationJobObject(JobHandle: HANDLE, JobObjectInformationClass: JOBOBJECTINFOCLASS, JobObjectInformation: PVOID, JobObjectInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtQueryInformationProcess

*Function*

```rust
fn NtQueryInformationProcess(ProcessHandle: HANDLE, ProcessInformationClass: PROCESSINFOCLASS, ProcessInformation: PVOID, ProcessInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtQueryInformationThread

*Function*

```rust
fn NtQueryInformationThread(ThreadHandle: HANDLE, ThreadInformationClass: THREADINFOCLASS, ThreadInformation: PVOID, ThreadInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtQueryPortInformationProcess

*Function*

```rust
fn NtQueryPortInformationProcess() -> NTSTATUS
```



## ntapi::ntpsapi::NtQueueApcThread

*Function*

```rust
fn NtQueueApcThread(ThreadHandle: HANDLE, ApcRoutine: PPS_APC_ROUTINE, ApcArgument1: PVOID, ApcArgument2: PVOID, ApcArgument3: PVOID) -> NTSTATUS
```



## ntapi::ntpsapi::NtQueueApcThreadEx

*Function*

```rust
fn NtQueueApcThreadEx(ThreadHandle: HANDLE, UserApcReserveHandle: HANDLE, ApcRoutine: PPS_APC_ROUTINE, ApcArgument1: PVOID, ApcArgument2: PVOID, ApcArgument3: PVOID) -> NTSTATUS
```



## ntapi::ntpsapi::NtRegisterThreadTerminatePort

*Function*

```rust
fn NtRegisterThreadTerminatePort(PortHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtResumeProcess

*Function*

```rust
fn NtResumeProcess(ProcessHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtResumeThread

*Function*

```rust
fn NtResumeThread(ThreadHandle: HANDLE, PreviousSuspendCount: PULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtRevertContainerImpersonation

*Function*

```rust
fn NtRevertContainerImpersonation() -> NTSTATUS
```



## ntapi::ntpsapi::NtSetContextThread

*Function*

```rust
fn NtSetContextThread(ThreadHandle: HANDLE, ThreadContext: PCONTEXT) -> NTSTATUS
```



## ntapi::ntpsapi::NtSetInformationJobObject

*Function*

```rust
fn NtSetInformationJobObject(JobHandle: HANDLE, JobObjectInformationClass: JOBOBJECTINFOCLASS, JobObjectInformation: PVOID, JobObjectInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtSetInformationProcess

*Function*

```rust
fn NtSetInformationProcess(ProcessHandle: HANDLE, ProcessInformationClass: PROCESSINFOCLASS, ProcessInformation: PVOID, ProcessInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtSetInformationThread

*Function*

```rust
fn NtSetInformationThread(ThreadHandle: HANDLE, ThreadInformationClass: THREADINFOCLASS, ThreadInformation: PVOID, ThreadInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtSetLdtEntries

*Function*

```rust
fn NtSetLdtEntries(Selector0: ULONG, Entry0Low: ULONG, Entry0Hi: ULONG, Selector1: ULONG, Entry1Low: ULONG, Entry1Hi: ULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtSuspendProcess

*Function*

```rust
fn NtSuspendProcess(ProcessHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntpsapi::NtSuspendThread

*Function*

```rust
fn NtSuspendThread(ThreadHandle: HANDLE, PreviousSuspendCount: PULONG) -> NTSTATUS
```



## ntapi::ntpsapi::NtTerminateJobObject

*Function*

```rust
fn NtTerminateJobObject(JobHandle: HANDLE, ExitStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntpsapi::NtTerminateProcess

*Function*

```rust
fn NtTerminateProcess(ProcessHandle: HANDLE, ExitStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntpsapi::NtTerminateThread

*Function*

```rust
fn NtTerminateThread(ThreadHandle: HANDLE, ExitStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntpsapi::NtTestAlert

*Function*

```rust
fn NtTestAlert() -> NTSTATUS
```



## ntapi::ntpsapi::NtWaitForAlertByThreadId

*Function*

```rust
fn NtWaitForAlertByThreadId(Address: PVOID, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntpsapi::PAGE_PRIORITY_INFORMATION

*Struct*

**Fields:**
- `PagePriority: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PAGE_PRIORITY_INFORMATION`



## ntapi::ntpsapi::PCOUNTER_READING

*Type Alias*: `*mut COUNTER_READING`



## ntapi::ntpsapi::PEB_LDR_DATA

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `Initialized: winapi::shared::ntdef::BOOLEAN`
- `SsHandle: winapi::shared::ntdef::HANDLE`
- `InLoadOrderModuleList: winapi::shared::ntdef::LIST_ENTRY`
- `InMemoryOrderModuleList: winapi::shared::ntdef::LIST_ENTRY`
- `InInitializationOrderModuleList: winapi::shared::ntdef::LIST_ENTRY`
- `EntryInProgress: winapi::shared::ntdef::PVOID`
- `ShutdownInProgress: winapi::shared::ntdef::BOOLEAN`
- `ShutdownThreadId: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PEB_LDR_DATA`



## ntapi::ntpsapi::PINITIAL_TEB

*Type Alias*: `*mut INITIAL_TEB`



## ntapi::ntpsapi::PJOBOBJECT_ENERGY_TRACKING_STATE

*Type Alias*: `*mut JOBOBJECT_ENERGY_TRACKING_STATE`



## ntapi::ntpsapi::PJOBOBJECT_EXTENDED_ACCOUNTING_INFORMATION

*Type Alias*: `*mut JOBOBJECT_EXTENDED_ACCOUNTING_INFORMATION`



## ntapi::ntpsapi::PJOBOBJECT_FREEZE_INFORMATION

*Type Alias*: `*mut JOBOBJECT_FREEZE_INFORMATION`



## ntapi::ntpsapi::PJOBOBJECT_INTERFERENCE_INFORMATION

*Type Alias*: `*mut JOBOBJECT_INTERFERENCE_INFORMATION`



## ntapi::ntpsapi::PJOBOBJECT_MEMORY_USAGE_INFORMATION

*Type Alias*: `*mut JOBOBJECT_MEMORY_USAGE_INFORMATION`



## ntapi::ntpsapi::PJOBOBJECT_MEMORY_USAGE_INFORMATION_V2

*Type Alias*: `*mut JOBOBJECT_MEMORY_USAGE_INFORMATION_V2`



## ntapi::ntpsapi::PJOBOBJECT_WAKE_FILTER

*Type Alias*: `*mut JOBOBJECT_WAKE_FILTER`



## ntapi::ntpsapi::PJOBOBJECT_WAKE_INFORMATION

*Type Alias*: `*mut JOBOBJECT_WAKE_INFORMATION`



## ntapi::ntpsapi::PJOBOBJECT_WAKE_INFORMATION_V1

*Type Alias*: `*mut JOBOBJECT_WAKE_INFORMATION_V1`



## ntapi::ntpsapi::PKERNEL_USER_TIMES

*Type Alias*: `*mut KERNEL_USER_TIMES`



## ntapi::ntpsapi::PMANAGE_WRITES_TO_EXECUTABLE_MEMORY

*Type Alias*: `*mut MANAGE_WRITES_TO_EXECUTABLE_MEMORY`



## ntapi::ntpsapi::POOLED_USAGE_AND_LIMITS

*Struct*

**Fields:**
- `PeakPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `PagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `PagedPoolLimit: winapi::shared::basetsd::SIZE_T`
- `PeakNonPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `NonPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `NonPagedPoolLimit: winapi::shared::basetsd::SIZE_T`
- `PeakPagefileUsage: winapi::shared::basetsd::SIZE_T`
- `PagefileUsage: winapi::shared::basetsd::SIZE_T`
- `PagefileLimit: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POOLED_USAGE_AND_LIMITS`



## ntapi::ntpsapi::PPAGE_PRIORITY_INFORMATION

*Type Alias*: `*mut PAGE_PRIORITY_INFORMATION`



## ntapi::ntpsapi::PPEB_LDR_DATA

*Type Alias*: `*mut PEB_LDR_DATA`



## ntapi::ntpsapi::PPOOLED_USAGE_AND_LIMITS

*Type Alias*: `*mut POOLED_USAGE_AND_LIMITS`



## ntapi::ntpsapi::PPROCESS_ACCESS_TOKEN

*Type Alias*: `*mut PROCESS_ACCESS_TOKEN`



## ntapi::ntpsapi::PPROCESS_AFFINITY_UPDATE_MODE

*Type Alias*: `*mut PROCESS_AFFINITY_UPDATE_MODE`



## ntapi::ntpsapi::PPROCESS_BASIC_INFORMATION

*Type Alias*: `*mut PROCESS_BASIC_INFORMATION`



## ntapi::ntpsapi::PPROCESS_CHILD_PROCESS_INFORMATION

*Type Alias*: `*mut PROCESS_CHILD_PROCESS_INFORMATION`



## ntapi::ntpsapi::PPROCESS_COMBINE_SECURITY_DOMAINS_INFORMATION

*Type Alias*: `*mut PROCESS_COMBINE_SECURITY_DOMAINS_INFORMATION`



## ntapi::ntpsapi::PPROCESS_COMMIT_RELEASE_INFORMATION

*Type Alias*: `*mut PROCESS_COMMIT_RELEASE_INFORMATION`



## ntapi::ntpsapi::PPROCESS_CYCLE_TIME_INFORMATION

*Type Alias*: `*mut PROCESS_CYCLE_TIME_INFORMATION`



## ntapi::ntpsapi::PPROCESS_DEVICEMAP_INFORMATION

*Type Alias*: `*mut PROCESS_DEVICEMAP_INFORMATION`



## ntapi::ntpsapi::PPROCESS_DEVICEMAP_INFORMATION_EX

*Type Alias*: `*mut PROCESS_DEVICEMAP_INFORMATION_EX`



## ntapi::ntpsapi::PPROCESS_ENERGY_TRACKING_STATE

*Type Alias*: `*mut PROCESS_ENERGY_TRACKING_STATE`



## ntapi::ntpsapi::PPROCESS_EXCEPTION_PORT

*Type Alias*: `*mut PROCESS_EXCEPTION_PORT`



## ntapi::ntpsapi::PPROCESS_EXTENDED_BASIC_INFORMATION

*Type Alias*: `*mut PROCESS_EXTENDED_BASIC_INFORMATION`



## ntapi::ntpsapi::PPROCESS_FAULT_INFORMATION

*Type Alias*: `*mut PROCESS_FAULT_INFORMATION`



## ntapi::ntpsapi::PPROCESS_FOREGROUND_BACKGROUND

*Type Alias*: `*mut PROCESS_FOREGROUND_BACKGROUND`



## ntapi::ntpsapi::PPROCESS_HANDLE_INFORMATION

*Type Alias*: `*mut PROCESS_HANDLE_INFORMATION`



## ntapi::ntpsapi::PPROCESS_HANDLE_SNAPSHOT_INFORMATION

*Type Alias*: `*mut PROCESS_HANDLE_SNAPSHOT_INFORMATION`



## ntapi::ntpsapi::PPROCESS_HANDLE_TABLE_ENTRY_INFO

*Type Alias*: `*mut PROCESS_HANDLE_TABLE_ENTRY_INFO`



## ntapi::ntpsapi::PPROCESS_HANDLE_TRACING_ENABLE

*Type Alias*: `*mut PROCESS_HANDLE_TRACING_ENABLE`



## ntapi::ntpsapi::PPROCESS_HANDLE_TRACING_ENABLE_EX

*Type Alias*: `*mut PROCESS_HANDLE_TRACING_ENABLE_EX`



## ntapi::ntpsapi::PPROCESS_HANDLE_TRACING_ENTRY

*Type Alias*: `*mut PROCESS_HANDLE_TRACING_ENTRY`



## ntapi::ntpsapi::PPROCESS_HANDLE_TRACING_QUERY

*Type Alias*: `*mut PROCESS_HANDLE_TRACING_QUERY`



## ntapi::ntpsapi::PPROCESS_INSTRUMENTATION_CALLBACK_INFORMATION

*Type Alias*: `*mut PROCESS_INSTRUMENTATION_CALLBACK_INFORMATION`



## ntapi::ntpsapi::PPROCESS_JOB_MEMORY_INFO

*Type Alias*: `*mut PROCESS_JOB_MEMORY_INFO`



## ntapi::ntpsapi::PPROCESS_KEEPALIVE_COUNT_INFORMATION

*Type Alias*: `*mut PROCESS_KEEPALIVE_COUNT_INFORMATION`



## ntapi::ntpsapi::PPROCESS_LDT_INFORMATION

*Type Alias*: `*mut PROCESS_LDT_INFORMATION`



## ntapi::ntpsapi::PPROCESS_LDT_SIZE

*Type Alias*: `*mut PROCESS_LDT_SIZE`



## ntapi::ntpsapi::PPROCESS_LEAP_SECOND_INFORMATION

*Type Alias*: `*mut PROCESS_LEAP_SECOND_INFORMATION`



## ntapi::ntpsapi::PPROCESS_LOGGING_INFORMATION

*Type Alias*: `*mut PROCESS_LOGGING_INFORMATION`



## ntapi::ntpsapi::PPROCESS_MEMORY_ALLOCATION_MODE

*Type Alias*: `*mut PROCESS_MEMORY_ALLOCATION_MODE`



## ntapi::ntpsapi::PPROCESS_MITIGATION_POLICY_INFORMATION

*Type Alias*: `*mut PROCESS_MITIGATION_POLICY_INFORMATION`



## ntapi::ntpsapi::PPROCESS_PRIORITY_CLASS

*Type Alias*: `*mut PROCESS_PRIORITY_CLASS`



## ntapi::ntpsapi::PPROCESS_READWRITEVM_LOGGING_INFORMATION

*Type Alias*: `*mut PROCESS_READWRITEVM_LOGGING_INFORMATION`



## ntapi::ntpsapi::PPROCESS_REVOKE_FILE_HANDLES_INFORMATION

*Type Alias*: `*mut PROCESS_REVOKE_FILE_HANDLES_INFORMATION`



## ntapi::ntpsapi::PPROCESS_SECURITY_DOMAIN_INFORMATION

*Type Alias*: `*mut PROCESS_SECURITY_DOMAIN_INFORMATION`



## ntapi::ntpsapi::PPROCESS_SESSION_INFORMATION

*Type Alias*: `*mut PROCESS_SESSION_INFORMATION`



## ntapi::ntpsapi::PPROCESS_STACK_ALLOCATION_INFORMATION

*Type Alias*: `*mut PROCESS_STACK_ALLOCATION_INFORMATION`



## ntapi::ntpsapi::PPROCESS_STACK_ALLOCATION_INFORMATION_EX

*Type Alias*: `*mut PROCESS_STACK_ALLOCATION_INFORMATION_EX`



## ntapi::ntpsapi::PPROCESS_SYSTEM_RESOURCE_MANAGEMENT

*Type Alias*: `*mut PROCESS_SYSTEM_RESOURCE_MANAGEMENT`



## ntapi::ntpsapi::PPROCESS_TELEMETRY_ID_INFORMATION

*Type Alias*: `*mut PROCESS_TELEMETRY_ID_INFORMATION`



## ntapi::ntpsapi::PPROCESS_TLS_INFORMATION

*Type Alias*: `*mut PROCESS_TLS_INFORMATION`



## ntapi::ntpsapi::PPROCESS_TLS_INFORMATION_TYPE

*Type Alias*: `*mut PROCESS_TLS_INFORMATION_TYPE`



## ntapi::ntpsapi::PPROCESS_UPTIME_INFORMATION

*Type Alias*: `*mut PROCESS_UPTIME_INFORMATION`



## ntapi::ntpsapi::PPROCESS_WAKE_INFORMATION

*Type Alias*: `*mut PROCESS_WAKE_INFORMATION`



## ntapi::ntpsapi::PPROCESS_WINDOW_INFORMATION

*Type Alias*: `*mut PROCESS_WINDOW_INFORMATION`



## ntapi::ntpsapi::PPROCESS_WORKING_SET_CONTROL

*Type Alias*: `*mut PROCESS_WORKING_SET_CONTROL`



## ntapi::ntpsapi::PPROCESS_WS_WATCH_INFORMATION

*Type Alias*: `*mut PROCESS_WS_WATCH_INFORMATION`



## ntapi::ntpsapi::PPROCESS_WS_WATCH_INFORMATION_EX

*Type Alias*: `*mut PROCESS_WS_WATCH_INFORMATION_EX`



## ntapi::ntpsapi::PPS_APC_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntpsapi::PPS_ATTRIBUTE

*Type Alias*: `*mut PS_ATTRIBUTE`



## ntapi::ntpsapi::PPS_ATTRIBUTE_LIST

*Type Alias*: `*mut PS_ATTRIBUTE_LIST`



## ntapi::ntpsapi::PPS_BNO_ISOLATION_PARAMETERS

*Type Alias*: `*mut PS_BNO_ISOLATION_PARAMETERS`



## ntapi::ntpsapi::PPS_CREATE_INFO

*Type Alias*: `*mut PS_CREATE_INFO`



## ntapi::ntpsapi::PPS_MEMORY_RESERVE

*Type Alias*: `*mut PS_MEMORY_RESERVE`



## ntapi::ntpsapi::PPS_PROTECTION

*Type Alias*: `*mut PS_PROTECTION`



## ntapi::ntpsapi::PPS_STD_HANDLE_INFO

*Type Alias*: `*mut PS_STD_HANDLE_INFO`



## ntapi::ntpsapi::PROCESSINFOCLASS

*Type Alias*: `u32`



## ntapi::ntpsapi::PROCESS_ACCESS_TOKEN

*Struct*

**Fields:**
- `Token: winapi::shared::ntdef::HANDLE`
- `Thread: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_ACCESS_TOKEN`



## ntapi::ntpsapi::PROCESS_AFFINITY_UPDATE_MODE

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn EnableAutoUpdate(self: &Self) -> ULONG`
- `fn set_EnableAutoUpdate(self: & mut Self, val: ULONG)`
- `fn Permanent(self: &Self) -> ULONG`
- `fn set_Permanent(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_AFFINITY_UPDATE_MODE`



## ntapi::ntpsapi::PROCESS_BASIC_INFORMATION

*Struct*

**Fields:**
- `ExitStatus: winapi::shared::ntdef::NTSTATUS`
- `PebBaseAddress: crate::ntpebteb::PPEB`
- `AffinityMask: winapi::shared::basetsd::ULONG_PTR`
- `BasePriority: crate::ntapi_base::KPRIORITY`
- `UniqueProcessId: winapi::shared::ntdef::HANDLE`
- `InheritedFromUniqueProcessId: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_BASIC_INFORMATION`



## ntapi::ntpsapi::PROCESS_CHILD_PROCESS_INFORMATION

*Struct*

**Fields:**
- `ProhibitChildProcesses: winapi::shared::ntdef::BOOLEAN`
- `AlwaysAllowSecureChildProcess: winapi::shared::ntdef::BOOLEAN`
- `AuditProhibitChildProcesses: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_CHILD_PROCESS_INFORMATION`



## ntapi::ntpsapi::PROCESS_COMBINE_SECURITY_DOMAINS_INFORMATION

*Struct*

**Fields:**
- `ProcessHandle: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_COMBINE_SECURITY_DOMAINS_INFORMATION`



## ntapi::ntpsapi::PROCESS_COMMIT_RELEASE_INFORMATION

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `s: winapi::shared::ntdef::ULONG`
- `CommitDebt: winapi::shared::basetsd::SIZE_T`
- `CommittedMemResetSize: winapi::shared::basetsd::SIZE_T`
- `RepurposedMemResetSize: winapi::shared::basetsd::SIZE_T`

**Methods:**

- `fn Eligible(self: &Self) -> ULONG`
- `fn set_Eligible(self: & mut Self, val: ULONG)`
- `fn ReleaseRepurposedMemResetCommit(self: &Self) -> ULONG`
- `fn set_ReleaseRepurposedMemResetCommit(self: & mut Self, val: ULONG)`
- `fn ForceReleaseMemResetCommit(self: &Self) -> ULONG`
- `fn set_ForceReleaseMemResetCommit(self: & mut Self, val: ULONG)`
- `fn Spare(self: &Self) -> ULONG`
- `fn set_Spare(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_COMMIT_RELEASE_INFORMATION`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_BREAKAWAY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_CREATE_SESSION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_EXTENDED_UNKNOWN

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_INHERIT_FROM_PARENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_INHERIT_HANDLES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_LARGE_PAGES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_LARGE_PAGE_SYSTEM_DLL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_NO_DEBUG_INHERIT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_OVERRIDE_ADDRESS_SPACE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_PROTECTED_PROCESS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CREATE_FLAGS_SUSPENDED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_CYCLE_TIME_INFORMATION

*Struct*

**Fields:**
- `AccumulatedCycles: winapi::shared::ntdef::ULONGLONG`
- `CurrentCycleCount: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_CYCLE_TIME_INFORMATION`



## ntapi::ntpsapi::PROCESS_DEVICEMAP_INFORMATION

*Union*

**Fields:**
- `Set: PROCESS_DEVICEMAP_INFORMATION_Set`
- `Query: PROCESS_DEVICEMAP_INFORMATION_Query`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_DEVICEMAP_INFORMATION`



## ntapi::ntpsapi::PROCESS_DEVICEMAP_INFORMATION_EX

*Struct*

**Fields:**
- `u: PROCESS_DEVICEMAP_INFORMATION_EX_u`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_DEVICEMAP_INFORMATION_EX`



## ntapi::ntpsapi::PROCESS_DEVICEMAP_INFORMATION_EX_u

*Union*

**Fields:**
- `Set: PROCESS_DEVICEMAP_INFORMATION_EX_u_Set`
- `Query: PROCESS_DEVICEMAP_INFORMATION_EX_u_Query`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_DEVICEMAP_INFORMATION_EX_u`



## ntapi::ntpsapi::PROCESS_DEVICEMAP_INFORMATION_EX_u_Query

*Struct*

**Fields:**
- `DriveMap: winapi::shared::ntdef::ULONG`
- `DriveType: [winapi::shared::ntdef::UCHAR; 32]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_DEVICEMAP_INFORMATION_EX_u_Query`



## ntapi::ntpsapi::PROCESS_DEVICEMAP_INFORMATION_EX_u_Set

*Struct*

**Fields:**
- `DirectoryHandle: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_DEVICEMAP_INFORMATION_EX_u_Set`



## ntapi::ntpsapi::PROCESS_DEVICEMAP_INFORMATION_Query

*Struct*

**Fields:**
- `DriveMap: winapi::shared::ntdef::ULONG`
- `DriveType: [winapi::shared::ntdef::UCHAR; 32]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_DEVICEMAP_INFORMATION_Query`



## ntapi::ntpsapi::PROCESS_DEVICEMAP_INFORMATION_Set

*Struct*

**Fields:**
- `DirectoryHandle: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_DEVICEMAP_INFORMATION_Set`



## ntapi::ntpsapi::PROCESS_ENERGY_TRACKING_STATE

*Struct*

**Fields:**
- `StateUpdateMask: winapi::shared::ntdef::ULONG`
- `StateDesiredValue: winapi::shared::ntdef::ULONG`
- `StateSequence: winapi::shared::ntdef::ULONG`
- `UpdateTag: winapi::shared::ntdef::ULONG`
- `Tag: [winapi::shared::ntdef::WCHAR; 64]`

**Methods:**

- `fn UpdateTag(self: &Self) -> ULONG`
- `fn set_UpdateTag(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_ENERGY_TRACKING_STATE`



## ntapi::ntpsapi::PROCESS_EXCEPTION_PORT

*Struct*

**Fields:**
- `ExceptionPortHandle: winapi::shared::ntdef::HANDLE`
- `StateFlags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_EXCEPTION_PORT`



## ntapi::ntpsapi::PROCESS_EXCEPTION_PORT_ALL_STATE_BITS

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PROCESS_EXCEPTION_PORT_ALL_STATE_FLAGS

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PROCESS_EXTENDED_BASIC_INFORMATION

*Struct*

**Fields:**
- `Size: winapi::shared::basetsd::SIZE_T`
- `BasicInfo: PROCESS_BASIC_INFORMATION`
- `Flags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn IsProtectedProcess(self: &Self) -> ULONG`
- `fn set_IsProtectedProcess(self: & mut Self, val: ULONG)`
- `fn IsWow64Process(self: &Self) -> ULONG`
- `fn set_IsWow64Process(self: & mut Self, val: ULONG)`
- `fn IsProcessDeleting(self: &Self) -> ULONG`
- `fn set_IsProcessDeleting(self: & mut Self, val: ULONG)`
- `fn IsCrossSessionCreate(self: &Self) -> ULONG`
- `fn set_IsCrossSessionCreate(self: & mut Self, val: ULONG)`
- `fn IsFrozen(self: &Self) -> ULONG`
- `fn set_IsFrozen(self: & mut Self, val: ULONG)`
- `fn IsBackground(self: &Self) -> ULONG`
- `fn set_IsBackground(self: & mut Self, val: ULONG)`
- `fn IsStronglyNamed(self: &Self) -> ULONG`
- `fn set_IsStronglyNamed(self: & mut Self, val: ULONG)`
- `fn IsSecureProcess(self: &Self) -> ULONG`
- `fn set_IsSecureProcess(self: & mut Self, val: ULONG)`
- `fn IsSubsystemProcess(self: &Self) -> ULONG`
- `fn set_IsSubsystemProcess(self: & mut Self, val: ULONG)`
- `fn SpareBits(self: &Self) -> ULONG`
- `fn set_SpareBits(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_EXTENDED_BASIC_INFORMATION`



## ntapi::ntpsapi::PROCESS_FAULT_INFORMATION

*Struct*

**Fields:**
- `FaultFlags: winapi::shared::ntdef::ULONG`
- `AdditionalInfo: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_FAULT_INFORMATION`



## ntapi::ntpsapi::PROCESS_FOREGROUND_BACKGROUND

*Struct*

**Fields:**
- `Foreground: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_FOREGROUND_BACKGROUND`



## ntapi::ntpsapi::PROCESS_HANDLE_EXCEPTIONS_ENABLED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_HANDLE_INFORMATION

*Struct*

**Fields:**
- `HandleCount: winapi::shared::ntdef::ULONG`
- `HandleCountHighWatermark: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HANDLE_INFORMATION`



## ntapi::ntpsapi::PROCESS_HANDLE_RAISE_EXCEPTION_ON_INVALID_HANDLE_CLOSE_DISABLED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_HANDLE_RAISE_EXCEPTION_ON_INVALID_HANDLE_CLOSE_ENABLED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_HANDLE_SNAPSHOT_INFORMATION

*Struct*

**Fields:**
- `NumberOfHandles: winapi::shared::basetsd::ULONG_PTR`
- `Reserved: winapi::shared::basetsd::ULONG_PTR`
- `Handles: [PROCESS_HANDLE_TABLE_ENTRY_INFO; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HANDLE_SNAPSHOT_INFORMATION`



## ntapi::ntpsapi::PROCESS_HANDLE_TABLE_ENTRY_INFO

*Struct*

**Fields:**
- `HandleValue: winapi::shared::ntdef::HANDLE`
- `HandleCount: winapi::shared::basetsd::ULONG_PTR`
- `PointerCount: winapi::shared::basetsd::ULONG_PTR`
- `GrantedAccess: winapi::shared::ntdef::ULONG`
- `ObjectTypeIndex: winapi::shared::ntdef::ULONG`
- `HandleAttributes: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HANDLE_TABLE_ENTRY_INFO`



## ntapi::ntpsapi::PROCESS_HANDLE_TRACE_TYPE_BADREF

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_HANDLE_TRACE_TYPE_CLOSE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_HANDLE_TRACE_TYPE_OPEN

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_HANDLE_TRACING_ENABLE

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HANDLE_TRACING_ENABLE`



## ntapi::ntpsapi::PROCESS_HANDLE_TRACING_ENABLE_EX

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `TotalSlots: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HANDLE_TRACING_ENABLE_EX`



## ntapi::ntpsapi::PROCESS_HANDLE_TRACING_ENTRY

*Struct*

**Fields:**
- `Handle: winapi::shared::ntdef::HANDLE`
- `ClientId: crate::ntapi_base::CLIENT_ID`
- `Type: winapi::shared::ntdef::ULONG`
- `Stacks: [winapi::shared::ntdef::PVOID; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HANDLE_TRACING_ENTRY`



## ntapi::ntpsapi::PROCESS_HANDLE_TRACING_MAX_SLOTS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_HANDLE_TRACING_MAX_STACKS

*Constant*: `usize`



## ntapi::ntpsapi::PROCESS_HANDLE_TRACING_QUERY

*Struct*

**Fields:**
- `Handle: winapi::shared::ntdef::HANDLE`
- `TotalTraces: winapi::shared::ntdef::ULONG`
- `HandleTrace: [PROCESS_HANDLE_TRACING_ENTRY; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HANDLE_TRACING_QUERY`



## ntapi::ntpsapi::PROCESS_INSTRUMENTATION_CALLBACK_INFORMATION

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`
- `Callback: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_INSTRUMENTATION_CALLBACK_INFORMATION`



## ntapi::ntpsapi::PROCESS_JOB_MEMORY_INFO

*Struct*

**Fields:**
- `SharedCommitUsage: winapi::shared::ntdef::ULONGLONG`
- `PrivateCommitUsage: winapi::shared::ntdef::ULONGLONG`
- `PeakPrivateCommitUsage: winapi::shared::ntdef::ULONGLONG`
- `PrivateCommitLimit: winapi::shared::ntdef::ULONGLONG`
- `TotalCommitLimit: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_JOB_MEMORY_INFO`



## ntapi::ntpsapi::PROCESS_KEEPALIVE_COUNT_INFORMATION

*Struct*

**Fields:**
- `WakeCount: winapi::shared::ntdef::ULONG`
- `NoWakeCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_KEEPALIVE_COUNT_INFORMATION`



## ntapi::ntpsapi::PROCESS_LDT_INFORMATION

*Struct*

**Fields:**
- `Start: winapi::shared::ntdef::ULONG`
- `Length: winapi::shared::ntdef::ULONG`
- `LdtEntries: [winapi::um::winnt::LDT_ENTRY; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_LDT_INFORMATION`



## ntapi::ntpsapi::PROCESS_LDT_SIZE

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_LDT_SIZE`



## ntapi::ntpsapi::PROCESS_LEAP_SECOND_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_LEAP_SECOND_INFORMATION`



## ntapi::ntpsapi::PROCESS_LOGGING_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `BitFields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn EnableReadVmLogging(self: &Self) -> ULONG`
- `fn set_EnableReadVmLogging(self: & mut Self, val: ULONG)`
- `fn EnableWriteVmLogging(self: &Self) -> ULONG`
- `fn set_EnableWriteVmLogging(self: & mut Self, val: ULONG)`
- `fn EnableProcessSuspendResumeLogging(self: &Self) -> ULONG`
- `fn set_EnableProcessSuspendResumeLogging(self: & mut Self, val: ULONG)`
- `fn EnableThreadSuspendResumeLogging(self: &Self) -> ULONG`
- `fn set_EnableThreadSuspendResumeLogging(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_LOGGING_INFORMATION`



## ntapi::ntpsapi::PROCESS_LUID_DOSDEVICES_ONLY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::PROCESS_MEMORY_ALLOCATION_MODE

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn TopDown(self: &Self) -> ULONG`
- `fn set_TopDown(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MEMORY_ALLOCATION_MODE`



## ntapi::ntpsapi::PROCESS_MITIGATION_POLICY_INFORMATION

*Struct*

**Fields:**
- `Policy: winapi::um::winnt::PROCESS_MITIGATION_POLICY`
- `u: PROCESS_MITIGATION_POLICY_INFORMATION_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_POLICY_INFORMATION`



## ntapi::ntpsapi::PROCESS_MITIGATION_POLICY_INFORMATION_u

*Union*

**Fields:**
- `ASLRPolicy: winapi::um::winnt::PROCESS_MITIGATION_ASLR_POLICY`
- `StrictHandleCheckPolicy: winapi::um::winnt::PROCESS_MITIGATION_STRICT_HANDLE_CHECK_POLICY`
- `SystemCallDisablePolicy: winapi::um::winnt::PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`
- `ExtensionPointDisablePolicy: winapi::um::winnt::PROCESS_MITIGATION_EXTENSION_POINT_DISABLE_POLICY`
- `DynamicCodePolicy: winapi::um::winnt::PROCESS_MITIGATION_DYNAMIC_CODE_POLICY`
- `ControlFlowGuardPolicy: winapi::um::winnt::PROCESS_MITIGATION_CONTROL_FLOW_GUARD_POLICY`
- `SignaturePolicy: winapi::um::winnt::PROCESS_MITIGATION_BINARY_SIGNATURE_POLICY`
- `FontDisablePolicy: winapi::um::winnt::PROCESS_MITIGATION_FONT_DISABLE_POLICY`
- `ImageLoadPolicy: winapi::um::winnt::PROCESS_MITIGATION_IMAGE_LOAD_POLICY`
- `SystemCallFilterPolicy: winapi::um::winnt::PROCESS_MITIGATION_SYSTEM_CALL_FILTER_POLICY`
- `PayloadRestrictionPolicy: winapi::um::winnt::PROCESS_MITIGATION_PAYLOAD_RESTRICTION_POLICY`
- `ChildProcessPolicy: winapi::um::winnt::PROCESS_MITIGATION_CHILD_PROCESS_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_MITIGATION_POLICY_INFORMATION_u`



## ntapi::ntpsapi::PROCESS_PRIORITY_CLASS

*Struct*

**Fields:**
- `Foreground: winapi::shared::ntdef::BOOLEAN`
- `PriorityClass: winapi::shared::ntdef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_PRIORITY_CLASS`



## ntapi::ntpsapi::PROCESS_PRIORITY_CLASS_ABOVE_NORMAL

*Constant*: `u32`



## ntapi::ntpsapi::PROCESS_PRIORITY_CLASS_BELOW_NORMAL

*Constant*: `u32`



## ntapi::ntpsapi::PROCESS_PRIORITY_CLASS_HIGH

*Constant*: `u32`



## ntapi::ntpsapi::PROCESS_PRIORITY_CLASS_IDLE

*Constant*: `u32`



## ntapi::ntpsapi::PROCESS_PRIORITY_CLASS_NORMAL

*Constant*: `u32`



## ntapi::ntpsapi::PROCESS_PRIORITY_CLASS_REALTIME

*Constant*: `u32`



## ntapi::ntpsapi::PROCESS_PRIORITY_CLASS_UNKNOWN

*Constant*: `u32`



## ntapi::ntpsapi::PROCESS_READWRITEVM_LOGGING_ENABLE_READVM

*Constant*: `winapi::shared::ntdef::UCHAR`



## ntapi::ntpsapi::PROCESS_READWRITEVM_LOGGING_ENABLE_READVM_V

*Constant*: `winapi::shared::ntdef::UCHAR`



## ntapi::ntpsapi::PROCESS_READWRITEVM_LOGGING_ENABLE_WRITEVM

*Constant*: `winapi::shared::ntdef::UCHAR`



## ntapi::ntpsapi::PROCESS_READWRITEVM_LOGGING_ENABLE_WRITEVM_V

*Constant*: `winapi::shared::ntdef::UCHAR`



## ntapi::ntpsapi::PROCESS_READWRITEVM_LOGGING_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::UCHAR`

**Methods:**

- `fn EnableReadVmLogging(self: &Self) -> UCHAR`
- `fn set_EnableReadVmLogging(self: & mut Self, val: UCHAR)`
- `fn EnableWriteVmLogging(self: &Self) -> UCHAR`
- `fn set_EnableWriteVmLogging(self: & mut Self, val: UCHAR)`
- `fn Unused(self: &Self) -> UCHAR`
- `fn set_Unused(self: & mut Self, val: UCHAR)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_READWRITEVM_LOGGING_INFORMATION`



## ntapi::ntpsapi::PROCESS_REVOKE_FILE_HANDLES_INFORMATION

*Struct*

**Fields:**
- `TargetDevicePath: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_REVOKE_FILE_HANDLES_INFORMATION`



## ntapi::ntpsapi::PROCESS_SECURITY_DOMAIN_INFORMATION

*Struct*

**Fields:**
- `SecurityDomain: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_SECURITY_DOMAIN_INFORMATION`



## ntapi::ntpsapi::PROCESS_SESSION_INFORMATION

*Struct*

**Fields:**
- `SessionId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_SESSION_INFORMATION`



## ntapi::ntpsapi::PROCESS_STACK_ALLOCATION_INFORMATION

*Struct*

**Fields:**
- `ReserveSize: winapi::shared::basetsd::SIZE_T`
- `ZeroBits: winapi::shared::basetsd::SIZE_T`
- `StackBase: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_STACK_ALLOCATION_INFORMATION`



## ntapi::ntpsapi::PROCESS_STACK_ALLOCATION_INFORMATION_EX

*Struct*

**Fields:**
- `PreferredNode: winapi::shared::ntdef::ULONG`
- `Reserved0: winapi::shared::ntdef::ULONG`
- `Reserved1: winapi::shared::ntdef::ULONG`
- `Reserved2: winapi::shared::ntdef::ULONG`
- `AllocInfo: PROCESS_STACK_ALLOCATION_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_STACK_ALLOCATION_INFORMATION_EX`



## ntapi::ntpsapi::PROCESS_SYSTEM_RESOURCE_MANAGEMENT

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn Foreground(self: &Self) -> ULONG`
- `fn set_Foreground(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_SYSTEM_RESOURCE_MANAGEMENT`



## ntapi::ntpsapi::PROCESS_TELEMETRY_ID_INFORMATION

*Struct*

**Fields:**
- `HeaderSize: winapi::shared::ntdef::ULONG`
- `ProcessId: winapi::shared::ntdef::ULONG`
- `ProcessStartKey: winapi::shared::ntdef::ULONGLONG`
- `CreateTime: winapi::shared::ntdef::ULONGLONG`
- `CreateInterruptTime: winapi::shared::ntdef::ULONGLONG`
- `CreateUnbiasedInterruptTime: winapi::shared::ntdef::ULONGLONG`
- `ProcessSequenceNumber: winapi::shared::ntdef::ULONGLONG`
- `SessionCreateTime: winapi::shared::ntdef::ULONGLONG`
- `SessionId: winapi::shared::ntdef::ULONG`
- `BootId: winapi::shared::ntdef::ULONG`
- `ImageChecksum: winapi::shared::ntdef::ULONG`
- `ImageTimeDateStamp: winapi::shared::ntdef::ULONG`
- `UserSidOffset: winapi::shared::ntdef::ULONG`
- `ImagePathOffset: winapi::shared::ntdef::ULONG`
- `PackageNameOffset: winapi::shared::ntdef::ULONG`
- `RelativeAppNameOffset: winapi::shared::ntdef::ULONG`
- `CommandLineOffset: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_TELEMETRY_ID_INFORMATION`



## ntapi::ntpsapi::PROCESS_TLS_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `OperationType: winapi::shared::ntdef::ULONG`
- `ThreadDataCount: winapi::shared::ntdef::ULONG`
- `TlsIndex: winapi::shared::ntdef::ULONG`
- `PreviousCount: winapi::shared::ntdef::ULONG`
- `ThreadData: [THREAD_TLS_INFORMATION; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_TLS_INFORMATION`



## ntapi::ntpsapi::PROCESS_TLS_INFORMATION_TYPE

*Type Alias*: `u32`



## ntapi::ntpsapi::PROCESS_UPTIME_INFORMATION

*Struct*

**Fields:**
- `QueryInterruptTime: winapi::shared::ntdef::ULONGLONG`
- `QueryUnbiasedTime: winapi::shared::ntdef::ULONGLONG`
- `EndInterruptTime: winapi::shared::ntdef::ULONGLONG`
- `TimeSinceCreation: winapi::shared::ntdef::ULONGLONG`
- `Uptime: winapi::shared::ntdef::ULONGLONG`
- `SuspendedTime: winapi::shared::ntdef::ULONGLONG`
- `u: PROCESS_UPTIME_INFORMATION_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_UPTIME_INFORMATION`



## ntapi::ntpsapi::PROCESS_UPTIME_INFORMATION_u

*Union*

**Fields:**
- `HangCount: winapi::shared::ntdef::ULONG`
- `GhostCount: winapi::shared::ntdef::ULONG`
- `Crashed: winapi::shared::ntdef::ULONG`
- `Terminated: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_UPTIME_INFORMATION_u`



## ntapi::ntpsapi::PROCESS_WAKE_INFORMATION

*Struct*

**Fields:**
- `NotificationChannel: winapi::shared::ntdef::ULONGLONG`
- `WakeCounters: [winapi::shared::ntdef::ULONG; 7]`
- `WakeFilter: *mut JOBOBJECT_WAKE_FILTER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_WAKE_INFORMATION`



## ntapi::ntpsapi::PROCESS_WINDOW_INFORMATION

*Struct*

**Fields:**
- `WindowFlags: winapi::shared::ntdef::ULONG`
- `WindowTitleLength: winapi::shared::ntdef::USHORT`
- `WindowTitle: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_WINDOW_INFORMATION`



## ntapi::ntpsapi::PROCESS_WORKING_SET_CONTROL

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Operation: PROCESS_WORKING_SET_OPERATION`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_WORKING_SET_CONTROL`



## ntapi::ntpsapi::PROCESS_WORKING_SET_OPERATION

*Type Alias*: `u32`



## ntapi::ntpsapi::PROCESS_WS_WATCH_INFORMATION

*Struct*

**Fields:**
- `FaultingPc: winapi::shared::ntdef::PVOID`
- `FaultingVa: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_WS_WATCH_INFORMATION`



## ntapi::ntpsapi::PROCESS_WS_WATCH_INFORMATION_EX

*Struct*

**Fields:**
- `BasicInfo: PROCESS_WS_WATCH_INFORMATION`
- `FaultingThreadId: winapi::shared::basetsd::ULONG_PTR`
- `Flags: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_WS_WATCH_INFORMATION_EX`



## ntapi::ntpsapi::PRTL_UMS_COMPLETION_LIST

*Type Alias*: `*mut RTL_UMS_COMPLETION_LIST`



## ntapi::ntpsapi::PRTL_UMS_CONTEXT

*Type Alias*: `*mut RTL_UMS_CONTEXT`



## ntapi::ntpsapi::PSILOOBJECT_ROOT_DIRECTORY

*Type Alias*: `*mut SILOOBJECT_ROOT_DIRECTORY`



## ntapi::ntpsapi::PSILO_USER_SHARED_DATA

*Type Alias*: `*mut SILO_USER_SHARED_DATA`



## ntapi::ntpsapi::PS_ATTRIBUTE

*Struct*

**Fields:**
- `Attribute: winapi::shared::basetsd::ULONG_PTR`
- `Size: winapi::shared::basetsd::SIZE_T`
- `u: PS_ATTRIBUTE_u`
- `ReturnLength: winapi::shared::basetsd::PSIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_ATTRIBUTE`



## ntapi::ntpsapi::PS_ATTRIBUTE_ADDITIVE

*Constant*: `u32`



## ntapi::ntpsapi::PS_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_BNO_ISOLATION

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_CHILD_PROCESS_POLICY

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_CLIENT_ID

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_DEBUG_PORT

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_DESKTOP_APP_POLICY

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_ERROR_MODE

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_GROUP_AFFINITY

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_HANDLE_LIST

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_IDEAL_PROCESSOR

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_IMAGE_INFO

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_IMAGE_NAME

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_INPUT

*Constant*: `u32`



## ntapi::ntpsapi::PS_ATTRIBUTE_JOB_LIST

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_LIST

*Struct*

**Fields:**
- `TotalLength: winapi::shared::basetsd::SIZE_T`
- `Attributes: [PS_ATTRIBUTE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_ATTRIBUTE_LIST`



## ntapi::ntpsapi::PS_ATTRIBUTE_MEMORY_RESERVE

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_MITIGATION_OPTIONS

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_NUM

*Type Alias*: `u32`



## ntapi::ntpsapi::PS_ATTRIBUTE_NUMBER_MASK

*Constant*: `u32`



## ntapi::ntpsapi::PS_ATTRIBUTE_PARENT_PROCESS

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_PREFERRED_NODE

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_PRIORITY_CLASS

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_PROTECTION_LEVEL

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_SAFE_OPEN_PROMPT_ORIGIN_CLAIM

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_SECURE_PROCESS

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_STD_HANDLE_INFO

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_TEB_ADDRESS

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_THREAD

*Constant*: `u32`



## ntapi::ntpsapi::PS_ATTRIBUTE_TOKEN

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_UMS_THREAD

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_WIN32K_FILTER

*Constant*: `winapi::shared::basetsd::ULONG_PTR`



## ntapi::ntpsapi::PS_ATTRIBUTE_u

*Union*

**Fields:**
- `Value: winapi::shared::basetsd::ULONG_PTR`
- `ValuePtr: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_ATTRIBUTE_u`



## ntapi::ntpsapi::PS_BNO_ISOLATION_PARAMETERS

*Struct*

**Fields:**
- `IsolationPrefix: winapi::shared::ntdef::UNICODE_STRING`
- `HandleCount: winapi::shared::ntdef::ULONG`
- `Handles: *mut winapi::shared::ntdef::PVOID`
- `IsolationEnabled: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_BNO_ISOLATION_PARAMETERS`



## ntapi::ntpsapi::PS_CREATE_INFO

*Struct*

**Fields:**
- `Size: winapi::shared::basetsd::SIZE_T`
- `State: PS_CREATE_STATE`
- `u: PS_CREATE_INFO_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_CREATE_INFO`



## ntapi::ntpsapi::PS_CREATE_INFO_u

*Union*

**Fields:**
- `InitState: PS_CREATE_INFO_u_InitState`
- `FileHandle: winapi::shared::ntdef::HANDLE`
- `DllCharacteristics: winapi::shared::ntdef::USHORT`
- `IFEOKey: winapi::shared::ntdef::HANDLE`
- `SuccessState: PS_CREATE_INFO_u_SuccessState`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_CREATE_INFO_u`



## ntapi::ntpsapi::PS_CREATE_INFO_u_InitState

*Struct*

**Fields:**
- `InitFlags: winapi::shared::ntdef::ULONG`
- `AdditionalFileAccess: winapi::um::winnt::ACCESS_MASK`

**Methods:**

- `fn WriteOutputOnExit(self: &Self) -> ULONG`
- `fn set_WriteOutputOnExit(self: & mut Self, val: ULONG)`
- `fn DetectManifest(self: &Self) -> ULONG`
- `fn set_DetectManifest(self: & mut Self, val: ULONG)`
- `fn IFEOSkipDebugger(self: &Self) -> ULONG`
- `fn set_IFEOSkipDebugger(self: & mut Self, val: ULONG)`
- `fn IFEODoNotPropagateKeyState(self: &Self) -> ULONG`
- `fn set_IFEODoNotPropagateKeyState(self: & mut Self, val: ULONG)`
- `fn SpareBits1(self: &Self) -> ULONG`
- `fn set_SpareBits1(self: & mut Self, val: ULONG)`
- `fn SpareBits2(self: &Self) -> ULONG`
- `fn set_SpareBits2(self: & mut Self, val: ULONG)`
- `fn ProhibitedImageCharacteristics(self: &Self) -> ULONG`
- `fn set_ProhibitedImageCharacteristics(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_CREATE_INFO_u_InitState`



## ntapi::ntpsapi::PS_CREATE_INFO_u_SuccessState

*Struct*

**Fields:**
- `OutputFlags: winapi::shared::ntdef::ULONG`
- `FileHandle: winapi::shared::ntdef::HANDLE`
- `SectionHandle: winapi::shared::ntdef::HANDLE`
- `UserProcessParametersNative: winapi::shared::ntdef::ULONGLONG`
- `UserProcessParametersWow64: winapi::shared::ntdef::ULONG`
- `CurrentParameterFlags: winapi::shared::ntdef::ULONG`
- `PebAddressNative: winapi::shared::ntdef::ULONGLONG`
- `PebAddressWow64: winapi::shared::ntdef::ULONG`
- `ManifestAddress: winapi::shared::ntdef::ULONGLONG`
- `ManifestSize: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn ProtectedProcess(self: &Self) -> ULONG`
- `fn set_ProtectedProcess(self: & mut Self, val: ULONG)`
- `fn AddressSpaceOverride(self: &Self) -> ULONG`
- `fn set_AddressSpaceOverride(self: & mut Self, val: ULONG)`
- `fn DevOverrideEnabled(self: &Self) -> ULONG`
- `fn set_DevOverrideEnabled(self: & mut Self, val: ULONG)`
- `fn ManifestDetected(self: &Self) -> ULONG`
- `fn set_ManifestDetected(self: & mut Self, val: ULONG)`
- `fn ProtectedProcessLight(self: &Self) -> ULONG`
- `fn set_ProtectedProcessLight(self: & mut Self, val: ULONG)`
- `fn SpareBits1(self: &Self) -> ULONG`
- `fn set_SpareBits1(self: & mut Self, val: ULONG)`
- `fn SpareBits2(self: &Self) -> ULONG`
- `fn set_SpareBits2(self: & mut Self, val: ULONG)`
- `fn SpareBits3(self: &Self) -> ULONG`
- `fn set_SpareBits3(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_CREATE_INFO_u_SuccessState`



## ntapi::ntpsapi::PS_CREATE_STATE

*Type Alias*: `u32`



## ntapi::ntpsapi::PS_MEMORY_RESERVE

*Struct*

**Fields:**
- `ReserveAddress: winapi::shared::ntdef::PVOID`
- `ReserveSize: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_MEMORY_RESERVE`



## ntapi::ntpsapi::PS_MITIGATION_OPTION

*Type Alias*: `u32`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_ALLOW_DOWNGRADE_DYNAMIC_CODE_POLICY

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_BLOCK_NON_MICROSOFT_BINARIES

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_BOTTOM_UP_ASLR

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_CET_SHADOW_STACKS

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_CONTROL_FLOW_GUARD

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_EXPORT_ADDRESS_FILTER

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_EXPORT_ADDRESS_FILTER_PLUS

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_EXTENSION_POINT_DISABLE

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_FONT_DISABLE

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_FORCE_RELOCATE_IMAGES

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_HEAP_TERMINATE

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_HIGH_ENTROPY_ASLR

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_IMAGE_LOAD_NO_LOW_LABEL

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_IMAGE_LOAD_NO_REMOTE

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_IMAGE_LOAD_PREFER_SYSTEM32

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_IMPORT_ADDRESS_FILTER

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_LOADER_INTEGRITY_CONTINUITY

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_MODULE_TAMPERING_PROTECTION

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_NX

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_PROHIBIT_DYNAMIC_CODE

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_RESTRICT_CHILD_PROCESS_CREATION

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_RESTRICT_INDIRECT_BRANCH_PREDICTION

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_RESTRICT_SET_THREAD_CONTEXT

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_RETURN_FLOW_GUARD

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_ROP_CALLER_CHECK

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_ROP_SIMEXEC

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_ROP_STACKPIVOT

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_SEHOP

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_SPECULATIVE_STORE_BYPASS_DISABLE

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_STRICT_CONTROL_FLOW_GUARD

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_STRICT_HANDLE_CHECKS

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_MITIGATION_OPTION_WIN32K_SYSTEM_CALL_DISABLE

*Constant*: `PS_MITIGATION_OPTION`



## ntapi::ntpsapi::PS_PROTECTED_AUDIT_MASK

*Constant*: `winapi::shared::ntdef::UCHAR`



## ntapi::ntpsapi::PS_PROTECTED_SIGNER

*Type Alias*: `u32`



## ntapi::ntpsapi::PS_PROTECTED_SIGNER_MASK

*Constant*: `winapi::shared::ntdef::UCHAR`



## ntapi::ntpsapi::PS_PROTECTED_TYPE

*Type Alias*: `u32`



## ntapi::ntpsapi::PS_PROTECTED_TYPE_MASK

*Constant*: `winapi::shared::ntdef::UCHAR`



## ntapi::ntpsapi::PS_PROTECTION

*Struct*

**Fields:**
- `Level: winapi::shared::ntdef::UCHAR`

**Methods:**

- `fn Type(self: &Self) -> UCHAR`
- `fn set_Type(self: & mut Self, val: UCHAR)`
- `fn Audit(self: &Self) -> UCHAR`
- `fn set_Audit(self: & mut Self, val: UCHAR)`
- `fn Signer(self: &Self) -> UCHAR`
- `fn set_Signer(self: & mut Self, val: UCHAR)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_PROTECTION`



## ntapi::ntpsapi::PS_STD_ERROR_HANDLE

*Constant*: `u32`



## ntapi::ntpsapi::PS_STD_HANDLE_INFO

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `StdHandleSubsystemType: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn StdHandleState(self: &Self) -> ULONG`
- `fn set_StdHandleState(self: & mut Self, val: ULONG)`
- `fn PseudoHandleMask(self: &Self) -> ULONG`
- `fn set_PseudoHandleMask(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_STD_HANDLE_INFO`



## ntapi::ntpsapi::PS_STD_HANDLE_STATE

*Type Alias*: `u32`



## ntapi::ntpsapi::PS_STD_INPUT_HANDLE

*Constant*: `u32`



## ntapi::ntpsapi::PS_STD_OUTPUT_HANDLE

*Constant*: `u32`



## ntapi::ntpsapi::PTHREAD_BASIC_INFORMATION

*Type Alias*: `*mut THREAD_BASIC_INFORMATION`



## ntapi::ntpsapi::PTHREAD_CYCLE_TIME_INFORMATION

*Type Alias*: `*mut THREAD_CYCLE_TIME_INFORMATION`



## ntapi::ntpsapi::PTHREAD_LAST_SYSCALL_INFORMATION

*Type Alias*: `*mut THREAD_LAST_SYSCALL_INFORMATION`



## ntapi::ntpsapi::PTHREAD_NAME_INFORMATION

*Type Alias*: `*mut THREAD_NAME_INFORMATION`



## ntapi::ntpsapi::PTHREAD_PERFORMANCE_DATA

*Type Alias*: `*mut THREAD_PERFORMANCE_DATA`



## ntapi::ntpsapi::PTHREAD_PROFILING_INFORMATION

*Type Alias*: `*mut THREAD_PROFILING_INFORMATION`



## ntapi::ntpsapi::PTHREAD_TEB_INFORMATION

*Type Alias*: `*mut THREAD_TEB_INFORMATION`



## ntapi::ntpsapi::PTHREAD_TLS_INFORMATION

*Type Alias*: `*mut THREAD_TLS_INFORMATION`



## ntapi::ntpsapi::PTHREAD_UMS_INFORMATION

*Type Alias*: `*mut THREAD_UMS_INFORMATION`



## ntapi::ntpsapi::PVM_COUNTERS

*Type Alias*: `*mut VM_COUNTERS`



## ntapi::ntpsapi::PVM_COUNTERS_EX

*Type Alias*: `*mut VM_COUNTERS_EX`



## ntapi::ntpsapi::PVM_COUNTERS_EX2

*Type Alias*: `*mut VM_COUNTERS_EX2`



## ntapi::ntpsapi::PWOW64_PROCESS

*Type Alias*: `*mut WOW64_PROCESS`



## ntapi::ntpsapi::ProcessAccessToken

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessActivityThrottlePolicy

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessActivityThrottleState

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessAffinityMask

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessAffinityUpdateMode

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessAllowedCpuSetsInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessBasePriority

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessBasicInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessBreakOnTermination

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessCaptureTrustletLiveDump

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessCheckStackExtentsMode

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessChildProcessInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessCombineSecurityDomainsInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessCommandLineInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessCommitReleaseInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessConsoleHostProcess

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessCookie

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessCycleTime

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessDebugAuthInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessDebugFlags

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessDebugObjectHandle

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessDebugPort

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessDefaultCpuSetsInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessDefaultHardErrorMode

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessDeviceMap

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessDisableSystemAllowedCpuSets

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessDynamicFunctionTableInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessEnableAlignmentFaultFixup

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessEnableLogging

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessEnableReadWriteVmLogging

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessEnclaveInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessEnergyTrackingState

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessEnergyValues

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessExceptionPort

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessExecuteFlags

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessFaultInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessForegroundInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessGroupInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessHandleCheckingMode

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessHandleCount

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessHandleInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessHandleTable

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessHandleTracing

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessHighGraphicsPriorityInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessImageFileMapping

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessImageFileName

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessImageFileNameWin32

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessImageInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessImageSection

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessInPrivate

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessInstrumentationCallback

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessIoCounters

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessIoPortHandlers

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessIoPriority

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessIumChallengeResponse

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessJobMemoryInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessKeepAliveCount

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessLUIDDeviceMapsEnabled

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessLdtInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessLdtSize

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessLeapSecondInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessLoaderDetour

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessManageWritesToExecutableMemory

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessMemoryAllocationMode

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessMemoryExhaustion

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessMitigationPolicy

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessPagePriority

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessPooledUsageAndLimits

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessPriorityBoost

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessPriorityClass

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessProtectionInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessQuotaLimits

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessRaisePriority

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessRaiseUMExceptionOnInvalidHandleClose

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessResourceManagement

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessRevokeFileHandles

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessSecurityDomainInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessSequenceNumber

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessSessionInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessSubsystemInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessSubsystemProcess

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessSystemResourceManagement

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessTelemetryCoverage

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessTelemetryIdInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessThreadStackAllocation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessTimes

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessTlsReplaceIndex

*Constant*: `PROCESS_TLS_INFORMATION_TYPE`



## ntapi::ntpsapi::ProcessTlsReplaceVector

*Constant*: `PROCESS_TLS_INFORMATION_TYPE`



## ntapi::ntpsapi::ProcessTokenVirtualizationEnabled

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessUptimeInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessUserModeIOPL

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessVmCounters

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessWakeInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessWin32kSyscallFilterInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessWindowInformation

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessWorkingSetControl

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessWorkingSetEmpty

*Constant*: `PROCESS_WORKING_SET_OPERATION`



## ntapi::ntpsapi::ProcessWorkingSetOperationMax

*Constant*: `PROCESS_WORKING_SET_OPERATION`



## ntapi::ntpsapi::ProcessWorkingSetSwap

*Constant*: `PROCESS_WORKING_SET_OPERATION`



## ntapi::ntpsapi::ProcessWorkingSetWatch

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessWorkingSetWatchEx

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessWow64Information

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::ProcessWx86Information

*Constant*: `PROCESSINFOCLASS`



## ntapi::ntpsapi::PsAlwaysDuplicate

*Constant*: `PS_STD_HANDLE_STATE`



## ntapi::ntpsapi::PsAttributeAllApplicationPackagesPolicy

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeBnoIsolation

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeChildProcessPolicy

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeChpe

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeClientId

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeDebugPort

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeDesktopAppPolicy

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeErrorMode

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeGroupAffinity

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeHandleList

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeIdealProcessor

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeImageInfo

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeImageName

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeJobList

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeMax

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeMemoryReserve

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeMitigationOptions

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeParentProcess

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributePreferredNode

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributePriorityClass

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeProtectionLevel

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeSafeOpenPromptOriginClaim

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeSecureProcess

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeStdHandleInfo

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeTebAddress

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeToken

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeUmsThread

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsAttributeValue

*Function*

```rust
fn PsAttributeValue(Number: PS_ATTRIBUTE_NUM, Thread: bool, Input: bool, Additive: bool) -> winapi::shared::basetsd::ULONG_PTR
```



## ntapi::ntpsapi::PsAttributeWin32kFilter

*Constant*: `PS_ATTRIBUTE_NUM`



## ntapi::ntpsapi::PsCreateFailExeFormat

*Constant*: `PS_CREATE_STATE`



## ntapi::ntpsapi::PsCreateFailExeName

*Constant*: `PS_CREATE_STATE`



## ntapi::ntpsapi::PsCreateFailMachineMismatch

*Constant*: `PS_CREATE_STATE`



## ntapi::ntpsapi::PsCreateFailOnFileOpen

*Constant*: `PS_CREATE_STATE`



## ntapi::ntpsapi::PsCreateFailOnSectionCreate

*Constant*: `PS_CREATE_STATE`



## ntapi::ntpsapi::PsCreateInitialState

*Constant*: `PS_CREATE_STATE`



## ntapi::ntpsapi::PsCreateMaximumStates

*Constant*: `PS_CREATE_STATE`



## ntapi::ntpsapi::PsCreateSuccess

*Constant*: `PS_CREATE_STATE`



## ntapi::ntpsapi::PsMaxStdHandleStates

*Constant*: `PS_STD_HANDLE_STATE`



## ntapi::ntpsapi::PsNeverDuplicate

*Constant*: `PS_STD_HANDLE_STATE`



## ntapi::ntpsapi::PsProtectedSignerAntimalware

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedSignerApp

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedSignerAuthenticode

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedSignerCodeGen

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedSignerLsa

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedSignerMax

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedSignerNone

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedSignerWinSystem

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedSignerWinTcb

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedSignerWindows

*Constant*: `PS_PROTECTED_SIGNER`



## ntapi::ntpsapi::PsProtectedTypeMax

*Constant*: `PS_PROTECTED_TYPE`



## ntapi::ntpsapi::PsProtectedTypeNone

*Constant*: `PS_PROTECTED_TYPE`



## ntapi::ntpsapi::PsProtectedTypeProtected

*Constant*: `PS_PROTECTED_TYPE`



## ntapi::ntpsapi::PsProtectedTypeProtectedLight

*Constant*: `PS_PROTECTED_TYPE`



## ntapi::ntpsapi::PsProtectedValue

*Function*

```rust
fn PsProtectedValue(aSigner: PS_PROTECTED_SIGNER, aAudit: u8, aType: PS_PROTECTED_TYPE) -> winapi::shared::ntdef::UCHAR
```



## ntapi::ntpsapi::PsRequestDuplicate

*Constant*: `PS_STD_HANDLE_STATE`



## ntapi::ntpsapi::RTL_UMS_COMPLETION_LIST

*Struct*

**Fields:**
- `ThreadListHead: winapi::shared::ntdef::PSINGLE_LIST_ENTRY`
- `CompletionEvent: winapi::shared::ntdef::PVOID`
- `CompletionFlags: winapi::shared::ntdef::ULONG`
- `InternalListHead: winapi::shared::ntdef::SINGLE_LIST_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_UMS_COMPLETION_LIST`



## ntapi::ntpsapi::RTL_UMS_CONTEXT

*Struct*

**Fields:**
- `Link: winapi::shared::ntdef::SINGLE_LIST_ENTRY`
- `__padding: u64`
- `Context: winapi::um::winnt::CONTEXT`
- `Teb: winapi::shared::ntdef::PVOID`
- `UserContext: winapi::shared::ntdef::PVOID`
- `ScheduledThread: winapi::shared::ntdef::ULONG`
- `Suspended: winapi::shared::ntdef::ULONG`
- `VolatileContext: winapi::shared::ntdef::ULONG`
- `Terminated: winapi::shared::ntdef::ULONG`
- `DebugActive: winapi::shared::ntdef::ULONG`
- `RunningOnSelfThread: winapi::shared::ntdef::ULONG`
- `DenyRunningOnSelfThread: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::LONG`
- `KernelUpdateLock: winapi::shared::basetsd::ULONG64`
- `PrimaryClientID: winapi::shared::basetsd::ULONG64`
- `ContextLock: winapi::shared::basetsd::ULONG64`
- `PrimaryUmsContext: *mut RTL_UMS_CONTEXT`
- `SwitchCount: winapi::shared::ntdef::ULONG`
- `KernelYieldCount: winapi::shared::ntdef::ULONG`
- `MixedYieldCount: winapi::shared::ntdef::ULONG`
- `YieldCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_UMS_CONTEXT`



## ntapi::ntpsapi::SILOOBJECT_ROOT_DIRECTORY

*Struct*

**Fields:**
- `ControlFlags: winapi::shared::ntdef::ULONG`
- `Path: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SILOOBJECT_ROOT_DIRECTORY`



## ntapi::ntpsapi::SILO_USER_SHARED_DATA

*Struct*

**Fields:**
- `ServiceSessionId: winapi::shared::basetsd::ULONG64`
- `ActiveConsoleId: winapi::shared::ntdef::ULONG`
- `ConsoleSessionForegroundProcessId: winapi::shared::ntdef::LONGLONG`
- `NtProductType: winapi::shared::ntdef::NT_PRODUCT_TYPE`
- `SuiteMask: winapi::shared::ntdef::ULONG`
- `SharedUserSessionId: winapi::shared::ntdef::ULONG`
- `IsMultiSessionSku: winapi::shared::ntdef::BOOLEAN`
- `NtSystemRoot: [winapi::shared::ntdef::WCHAR; 260]`
- `UserModeGlobalLogger: [winapi::shared::ntdef::USHORT; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SILO_USER_SHARED_DATA`



## ntapi::ntpsapi::SUBSYSTEM_INFORMATION_TYPE

*Type Alias*: `u32`



## ntapi::ntpsapi::SubsystemInformationTypeWSL

*Constant*: `SUBSYSTEM_INFORMATION_TYPE`



## ntapi::ntpsapi::SubsystemInformationTypeWin32

*Constant*: `SUBSYSTEM_INFORMATION_TYPE`



## ntapi::ntpsapi::THREADINFOCLASS

*Type Alias*: `u32`



## ntapi::ntpsapi::THREAD_BASIC_INFORMATION

*Struct*

**Fields:**
- `ExitStatus: winapi::shared::ntdef::NTSTATUS`
- `TebBaseAddress: crate::ntpebteb::PTEB`
- `ClientId: crate::ntapi_base::CLIENT_ID`
- `AffinityMask: winapi::shared::basetsd::ULONG_PTR`
- `Priority: crate::ntapi_base::KPRIORITY`
- `BasePriority: winapi::shared::ntdef::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THREAD_BASIC_INFORMATION`



## ntapi::ntpsapi::THREAD_CREATE_FLAGS_ACCESS_CHECK_IN_TARGET

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::THREAD_CREATE_FLAGS_CREATE_SUSPENDED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::THREAD_CREATE_FLAGS_HAS_SECURITY_DESCRIPTOR

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::THREAD_CREATE_FLAGS_HIDE_FROM_DEBUGGER

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::THREAD_CREATE_FLAGS_INITIAL_THREAD

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::THREAD_CREATE_FLAGS_SKIP_THREAD_ATTACH

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpsapi::THREAD_CYCLE_TIME_INFORMATION

*Struct*

**Fields:**
- `AccumulatedCycles: winapi::shared::ntdef::ULONGLONG`
- `CurrentCycleCount: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THREAD_CYCLE_TIME_INFORMATION`



## ntapi::ntpsapi::THREAD_LAST_SYSCALL_INFORMATION

*Struct*

**Fields:**
- `FirstArgument: winapi::shared::ntdef::PVOID`
- `SystemCallNumber: winapi::shared::ntdef::USHORT`
- `Pad: [winapi::shared::ntdef::USHORT; 1]`
- `WaitTime: winapi::shared::basetsd::ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THREAD_LAST_SYSCALL_INFORMATION`



## ntapi::ntpsapi::THREAD_NAME_INFORMATION

*Struct*

**Fields:**
- `ThreadName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THREAD_NAME_INFORMATION`



## ntapi::ntpsapi::THREAD_PERFORMANCE_DATA

*Struct*

**Fields:**
- `Size: winapi::shared::ntdef::USHORT`
- `Version: winapi::shared::ntdef::USHORT`
- `ProcessorNumber: winapi::shared::ntdef::PROCESSOR_NUMBER`
- `ContextSwitches: winapi::shared::ntdef::ULONG`
- `HwCountersCount: winapi::shared::ntdef::ULONG`
- `UpdateCount: winapi::shared::basetsd::ULONG64`
- `WaitReasonBitMap: winapi::shared::basetsd::ULONG64`
- `HardwareCounters: winapi::shared::basetsd::ULONG64`
- `CycleTime: COUNTER_READING`
- `HwCounters: [COUNTER_READING; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THREAD_PERFORMANCE_DATA`



## ntapi::ntpsapi::THREAD_PROFILING_INFORMATION

*Struct*

**Fields:**
- `HardwareCounters: winapi::shared::basetsd::ULONG64`
- `Flags: winapi::shared::ntdef::ULONG`
- `Enable: winapi::shared::ntdef::ULONG`
- `PerformanceData: PTHREAD_PERFORMANCE_DATA`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THREAD_PROFILING_INFORMATION`



## ntapi::ntpsapi::THREAD_TEB_INFORMATION

*Struct*

**Fields:**
- `TebInformation: winapi::shared::ntdef::PVOID`
- `TebOffset: winapi::shared::ntdef::ULONG`
- `BytesToRead: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THREAD_TEB_INFORMATION`



## ntapi::ntpsapi::THREAD_TLS_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `NewTlsData: winapi::shared::ntdef::PVOID`
- `OldTlsData: winapi::shared::ntdef::PVOID`
- `ThreadId: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THREAD_TLS_INFORMATION`



## ntapi::ntpsapi::THREAD_UMS_INFORMATION

*Struct*

**Fields:**
- `Command: THREAD_UMS_INFORMATION_COMMAND`
- `CompletionList: PRTL_UMS_COMPLETION_LIST`
- `UmsContext: PRTL_UMS_CONTEXT`
- `Flags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn IsUmsSchedulerThread(self: &Self) -> ULONG`
- `fn set_IsUmsSchedulerThread(self: & mut Self, val: ULONG)`
- `fn IsUmsWorkerThread(self: &Self) -> ULONG`
- `fn set_IsUmsWorkerThread(self: & mut Self, val: ULONG)`
- `fn SpareBits(self: &Self) -> ULONG`
- `fn set_SpareBits(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THREAD_UMS_INFORMATION`



## ntapi::ntpsapi::THREAD_UMS_INFORMATION_COMMAND

*Type Alias*: `u32`



## ntapi::ntpsapi::THREAD_WORKLOAD_CLASS

*Type Alias*: `u32`



## ntapi::ntpsapi::TLS_EXPANSION_SLOTS

*Constant*: `usize`



## ntapi::ntpsapi::ThreadActualBasePriority

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadActualGroupAffinity

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadAffinityMask

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadAmILastThread

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadAttachContainer

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadBasePriority

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadBasicInformation

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadBreakOnTermination

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadCSwitchMon

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadCSwitchPmu

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadContainerId

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadCounterProfiling

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadCpuAccountingInformation

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadCycleTime

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadDbgkWerReportActive

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadDescriptorTableEntry

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadDynamicCodePolicyInfo

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadEnableAlignmentFaultFixup

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadEventPair

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadExplicitCaseSensitivity

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadGroupInformation

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadHeterogeneousCpuPolicy

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadHideFromDebugger

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadIdealProcessor

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadIdealProcessorEx

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadImpersonationToken

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadIoPriority

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadIsIoPending

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadIsTerminated

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadLastSystemCall

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadManageWritesToExecutableMemory

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadNameInformation

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadPagePriority

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadPerformanceCount

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadPowerThrottlingState

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadPriority

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadPriorityBoost

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadQuerySetWin32StartAddress

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadSelectedCpuSets

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadSetTlsArrayAddress

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadSubsystemInformation

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadSuspendCount

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadSwitchLegacyState

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadSystemThreadInformation

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadTebInformation

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadTimes

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadUmsInformation

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadWorkOnBehalfTicket

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadWorkloadClass

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadWorkloadClassDefault

*Constant*: `THREAD_WORKLOAD_CLASS`



## ntapi::ntpsapi::ThreadWorkloadClassGraphics

*Constant*: `THREAD_WORKLOAD_CLASS`



## ntapi::ntpsapi::ThreadWow64Context

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::ThreadZeroTlsCell

*Constant*: `THREADINFOCLASS`



## ntapi::ntpsapi::UmsInformationCommandAttach

*Constant*: `THREAD_UMS_INFORMATION_COMMAND`



## ntapi::ntpsapi::UmsInformationCommandDetach

*Constant*: `THREAD_UMS_INFORMATION_COMMAND`



## ntapi::ntpsapi::UmsInformationCommandInvalid

*Constant*: `THREAD_UMS_INFORMATION_COMMAND`



## ntapi::ntpsapi::UmsInformationCommandQuery

*Constant*: `THREAD_UMS_INFORMATION_COMMAND`



## ntapi::ntpsapi::VM_COUNTERS

*Struct*

**Fields:**
- `PeakVirtualSize: winapi::shared::basetsd::SIZE_T`
- `VirtualSize: winapi::shared::basetsd::SIZE_T`
- `PageFaultCount: winapi::shared::ntdef::ULONG`
- `PeakWorkingSetSize: winapi::shared::basetsd::SIZE_T`
- `WorkingSetSize: winapi::shared::basetsd::SIZE_T`
- `QuotaPeakPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `QuotaPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `QuotaPeakNonPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `QuotaNonPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `PagefileUsage: winapi::shared::basetsd::SIZE_T`
- `PeakPagefileUsage: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> VM_COUNTERS`



## ntapi::ntpsapi::VM_COUNTERS_EX

*Struct*

**Fields:**
- `PeakVirtualSize: winapi::shared::basetsd::SIZE_T`
- `VirtualSize: winapi::shared::basetsd::SIZE_T`
- `PageFaultCount: winapi::shared::ntdef::ULONG`
- `PeakWorkingSetSize: winapi::shared::basetsd::SIZE_T`
- `WorkingSetSize: winapi::shared::basetsd::SIZE_T`
- `QuotaPeakPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `QuotaPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `QuotaPeakNonPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `QuotaNonPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `PagefileUsage: winapi::shared::basetsd::SIZE_T`
- `PeakPagefileUsage: winapi::shared::basetsd::SIZE_T`
- `PrivateUsage: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> VM_COUNTERS_EX`



## ntapi::ntpsapi::VM_COUNTERS_EX2

*Struct*

**Fields:**
- `CountersEx: VM_COUNTERS_EX`
- `PrivateWorkingSetSize: winapi::shared::basetsd::SIZE_T`
- `SharedCommitUsage: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> VM_COUNTERS_EX2`



## ntapi::ntpsapi::WOW64_PROCESS

*Struct*

**Fields:**
- `Wow64: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WOW64_PROCESS`



## ntapi::ntpsapi::ZwCurrentProcess

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::ZwCurrentSession

*Constant*: `winapi::shared::ntdef::HANDLE`



## ntapi::ntpsapi::ZwCurrentThread

*Constant*: `winapi::shared::ntdef::HANDLE`



