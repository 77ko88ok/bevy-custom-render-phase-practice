**ntapi > ntexapi**

# Module: ntexapi

## Contents

**Structs**

- [`ATOM_BASIC_INFORMATION`](#atom_basic_information)
- [`ATOM_TABLE_INFORMATION`](#atom_table_information)
- [`BOOT_ENTRY`](#boot_entry)
- [`BOOT_ENTRY_LIST`](#boot_entry_list)
- [`BOOT_OPTIONS`](#boot_options)
- [`EFI_DRIVER_ENTRY`](#efi_driver_entry)
- [`EFI_DRIVER_ENTRY_LIST`](#efi_driver_entry_list)
- [`EVENT_BASIC_INFORMATION`](#event_basic_information)
- [`EVENT_TRACE_COVERAGE_SAMPLER_INFORMATION`](#event_trace_coverage_sampler_information)
- [`EVENT_TRACE_EXECUTIVE_RESOURCE_INFORMATION`](#event_trace_executive_resource_information)
- [`EVENT_TRACE_GROUPMASK_INFORMATION`](#event_trace_groupmask_information)
- [`EVENT_TRACE_HEAP_TRACING_INFORMATION`](#event_trace_heap_tracing_information)
- [`EVENT_TRACE_PERFORMANCE_INFORMATION`](#event_trace_performance_information)
- [`EVENT_TRACE_PROFILE_ADD_INFORMATION`](#event_trace_profile_add_information)
- [`EVENT_TRACE_PROFILE_COUNTER_INFORMATION`](#event_trace_profile_counter_information)
- [`EVENT_TRACE_PROFILE_LIST_INFORMATION`](#event_trace_profile_list_information)
- [`EVENT_TRACE_PROFILE_REMOVE_INFORMATION`](#event_trace_profile_remove_information)
- [`EVENT_TRACE_SESSION_SECURITY_INFORMATION`](#event_trace_session_security_information)
- [`EVENT_TRACE_SOFT_RESTART_INFORMATION`](#event_trace_soft_restart_information)
- [`EVENT_TRACE_SPINLOCK_INFORMATION`](#event_trace_spinlock_information)
- [`EVENT_TRACE_STACK_CACHING_INFORMATION`](#event_trace_stack_caching_information)
- [`EVENT_TRACE_SYSTEM_EVENT_INFORMATION`](#event_trace_system_event_information)
- [`EVENT_TRACE_TAG_FILTER_INFORMATION`](#event_trace_tag_filter_information)
- [`EVENT_TRACE_TIME_PROFILE_INFORMATION`](#event_trace_time_profile_information)
- [`EVENT_TRACE_VERSION_INFORMATION`](#event_trace_version_information)
- [`FILE_PATH`](#file_path)
- [`HV_DETAILS`](#hv_details)
- [`KUSER_SHARED_DATA`](#kuser_shared_data)
- [`MEMORY_COMBINE_INFORMATION`](#memory_combine_information)
- [`MEMORY_COMBINE_INFORMATION_EX`](#memory_combine_information_ex)
- [`MEMORY_COMBINE_INFORMATION_EX2`](#memory_combine_information_ex2)
- [`MEMORY_SCRUB_INFORMATION`](#memory_scrub_information)
- [`MUTANT_BASIC_INFORMATION`](#mutant_basic_information)
- [`MUTANT_OWNER_INFORMATION`](#mutant_owner_information)
- [`PEBS_DS_SAVE_AREA`](#pebs_ds_save_area)
- [`PERFINFO_GROUPMASK`](#perfinfo_groupmask)
- [`PHYSICAL_CHANNEL_RUN`](#physical_channel_run)
- [`PROCESSOR_PROFILE_CONTROL_AREA`](#processor_profile_control_area)
- [`PROCESS_DISK_COUNTERS`](#process_disk_counters)
- [`PROCESS_ENERGY_VALUES`](#process_energy_values)
- [`PROCESS_ENERGY_VALUES_EXTENSION`](#process_energy_values_extension)
- [`PROCESS_ENERGY_VALUES_EXTENSION_Durations`](#process_energy_values_extension_durations)
- [`PROCESS_ENERGY_VALUES_EXTENSION_Timelines`](#process_energy_values_extension_timelines)
- [`PROCESS_EXTENDED_ENERGY_VALUES`](#process_extended_energy_values)
- [`QUERY_PERFORMANCE_COUNTER_FLAGS`](#query_performance_counter_flags)
- [`RTL_PROCESS_BACKTRACES`](#rtl_process_backtraces)
- [`RTL_PROCESS_BACKTRACE_INFORMATION`](#rtl_process_backtrace_information)
- [`RTL_PROCESS_LOCKS`](#rtl_process_locks)
- [`RTL_PROCESS_LOCK_INFORMATION`](#rtl_process_lock_information)
- [`SEMAPHORE_BASIC_INFORMATION`](#semaphore_basic_information)
- [`SYSDBG_BUS_DATA`](#sysdbg_bus_data)
- [`SYSDBG_CONTROL_SPACE`](#sysdbg_control_space)
- [`SYSDBG_IO_SPACE`](#sysdbg_io_space)
- [`SYSDBG_LIVEDUMP_CONTROL`](#sysdbg_livedump_control)
- [`SYSDBG_LIVEDUMP_CONTROL_ADDPAGES`](#sysdbg_livedump_control_addpages)
- [`SYSDBG_LIVEDUMP_CONTROL_FLAGS`](#sysdbg_livedump_control_flags)
- [`SYSDBG_MSR`](#sysdbg_msr)
- [`SYSDBG_PHYSICAL`](#sysdbg_physical)
- [`SYSDBG_TRIAGE_DUMP`](#sysdbg_triage_dump)
- [`SYSDBG_VIRTUAL`](#sysdbg_virtual)
- [`SYSTEM_ACPI_AUDIT_INFORMATION`](#system_acpi_audit_information)
- [`SYSTEM_ACTIVITY_MODERATION_INFO`](#system_activity_moderation_info)
- [`SYSTEM_ACTIVITY_MODERATION_USER_SETTINGS`](#system_activity_moderation_user_settings)
- [`SYSTEM_BASICPROCESS_INFORMATION`](#system_basicprocess_information)
- [`SYSTEM_BASIC_INFORMATION`](#system_basic_information)
- [`SYSTEM_BASIC_PERFORMANCE_INFORMATION`](#system_basic_performance_information)
- [`SYSTEM_BASIC_WORKING_SET_INFORMATION`](#system_basic_working_set_information)
- [`SYSTEM_BIGPOOL_ENTRY`](#system_bigpool_entry)
- [`SYSTEM_BIGPOOL_INFORMATION`](#system_bigpool_information)
- [`SYSTEM_BOOT_ENVIRONMENT_INFORMATION`](#system_boot_environment_information)
- [`SYSTEM_BOOT_GRAPHICS_INFORMATION`](#system_boot_graphics_information)
- [`SYSTEM_BOOT_LOGO_INFORMATION`](#system_boot_logo_information)
- [`SYSTEM_CALL_COUNT_INFORMATION`](#system_call_count_information)
- [`SYSTEM_CALL_TIME_INFORMATION`](#system_call_time_information)
- [`SYSTEM_CODEINTEGRITYPOLICY_INFORMATION`](#system_codeintegritypolicy_information)
- [`SYSTEM_CODEINTEGRITYVERIFICATION_INFORMATION`](#system_codeintegrityverification_information)
- [`SYSTEM_CODEINTEGRITY_CERTIFICATE_INFORMATION`](#system_codeintegrity_certificate_information)
- [`SYSTEM_CODEINTEGRITY_INFORMATION`](#system_codeintegrity_information)
- [`SYSTEM_CODEINTEGRITY_UNLOCK_INFORMATION`](#system_codeintegrity_unlock_information)
- [`SYSTEM_CONSOLE_INFORMATION`](#system_console_information)
- [`SYSTEM_CONTEXT_SWITCH_INFORMATION`](#system_context_switch_information)
- [`SYSTEM_CPU_SET_TAG_INFORMATION`](#system_cpu_set_tag_information)
- [`SYSTEM_DEVICE_DATA_INFORMATION`](#system_device_data_information)
- [`SYSTEM_DEVICE_INFORMATION`](#system_device_information)
- [`SYSTEM_DMA_GUARD_POLICY_INFORMATION`](#system_dma_guard_policy_information)
- [`SYSTEM_DPC_BEHAVIOR_INFORMATION`](#system_dpc_behavior_information)
- [`SYSTEM_ELAM_CERTIFICATE_INFORMATION`](#system_elam_certificate_information)
- [`SYSTEM_ENCLAVE_LAUNCH_CONTROL_INFORMATION`](#system_enclave_launch_control_information)
- [`SYSTEM_ENERGY_ESTIMATION_CONFIG_INFORMATION`](#system_energy_estimation_config_information)
- [`SYSTEM_EXCEPTION_INFORMATION`](#system_exception_information)
- [`SYSTEM_EXTENDED_THREAD_INFORMATION`](#system_extended_thread_information)
- [`SYSTEM_FILECACHE_INFORMATION`](#system_filecache_information)
- [`SYSTEM_FIRMWARE_TABLE_INFORMATION`](#system_firmware_table_information)
- [`SYSTEM_FLAGS_INFORMATION`](#system_flags_information)
- [`SYSTEM_FLUSH_INFORMATION`](#system_flush_information)
- [`SYSTEM_HANDLE_INFORMATION`](#system_handle_information)
- [`SYSTEM_HANDLE_INFORMATION_EX`](#system_handle_information_ex)
- [`SYSTEM_HANDLE_TABLE_ENTRY_INFO`](#system_handle_table_entry_info)
- [`SYSTEM_HANDLE_TABLE_ENTRY_INFO_EX`](#system_handle_table_entry_info_ex)
- [`SYSTEM_HYPERVISOR_DETAIL_INFORMATION`](#system_hypervisor_detail_information)
- [`SYSTEM_HYPERVISOR_PROCESSOR_COUNT_INFORMATION`](#system_hypervisor_processor_count_information)
- [`SYSTEM_HYPERVISOR_SHARED_PAGE_INFORMATION`](#system_hypervisor_shared_page_information)
- [`SYSTEM_IMAGE_FILE_EXECUTION_OPTIONS_INFORMATION`](#system_image_file_execution_options_information)
- [`SYSTEM_INTERRUPT_CPU_SET_INFORMATION`](#system_interrupt_cpu_set_information)
- [`SYSTEM_INTERRUPT_INFORMATION`](#system_interrupt_information)
- [`SYSTEM_ISOLATED_USER_MODE_INFORMATION`](#system_isolated_user_mode_information)
- [`SYSTEM_KERNEL_DEBUGGER_INFORMATION`](#system_kernel_debugger_information)
- [`SYSTEM_KERNEL_DEBUGGER_INFORMATION_EX`](#system_kernel_debugger_information_ex)
- [`SYSTEM_KERNEL_VA_SHADOW_INFORMATION`](#system_kernel_va_shadow_information)
- [`SYSTEM_LEGACY_DRIVER_INFORMATION`](#system_legacy_driver_information)
- [`SYSTEM_LOOKASIDE_INFORMATION`](#system_lookaside_information)
- [`SYSTEM_LOW_PRIORITY_IO_INFORMATION`](#system_low_priority_io_information)
- [`SYSTEM_MANUFACTURING_INFORMATION`](#system_manufacturing_information)
- [`SYSTEM_MEMORY_CHANNEL_INFORMATION`](#system_memory_channel_information)
- [`SYSTEM_MEMORY_LIST_INFORMATION`](#system_memory_list_information)
- [`SYSTEM_MEMORY_TOPOLOGY_INFORMATION`](#system_memory_topology_information)
- [`SYSTEM_MEMORY_USAGE_INFORMATION`](#system_memory_usage_information)
- [`SYSTEM_OBJECTTYPE_INFORMATION`](#system_objecttype_information)
- [`SYSTEM_OBJECT_INFORMATION`](#system_object_information)
- [`SYSTEM_PAGEFILE_INFORMATION`](#system_pagefile_information)
- [`SYSTEM_PAGEFILE_INFORMATION_EX`](#system_pagefile_information_ex)
- [`SYSTEM_PERFORMANCE_INFORMATION`](#system_performance_information)
- [`SYSTEM_PHYSICAL_MEMORY_INFORMATION`](#system_physical_memory_information)
- [`SYSTEM_PLATFORM_BINARY_INFORMATION`](#system_platform_binary_information)
- [`SYSTEM_POOLTAG`](#system_pooltag)
- [`SYSTEM_POOLTAG_INFORMATION`](#system_pooltag_information)
- [`SYSTEM_POOL_ENTRY`](#system_pool_entry)
- [`SYSTEM_POOL_INFORMATION`](#system_pool_information)
- [`SYSTEM_PORTABLE_WORKSPACE_EFI_LAUNCHER_INFORMATION`](#system_portable_workspace_efi_launcher_information)
- [`SYSTEM_PROCESSOR_CYCLE_STATS_INFORMATION`](#system_processor_cycle_stats_information)
- [`SYSTEM_PROCESSOR_FEATURES_INFORMATION`](#system_processor_features_information)
- [`SYSTEM_PROCESSOR_IDLE_CYCLE_TIME_INFORMATION`](#system_processor_idle_cycle_time_information)
- [`SYSTEM_PROCESSOR_IDLE_INFORMATION`](#system_processor_idle_information)
- [`SYSTEM_PROCESSOR_INFORMATION`](#system_processor_information)
- [`SYSTEM_PROCESSOR_PERFORMANCE_DISTRIBUTION`](#system_processor_performance_distribution)
- [`SYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT`](#system_processor_performance_hitcount)
- [`SYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT_WIN8`](#system_processor_performance_hitcount_win8)
- [`SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION`](#system_processor_performance_information)
- [`SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION_EX`](#system_processor_performance_information_ex)
- [`SYSTEM_PROCESSOR_PERFORMANCE_STATE_DISTRIBUTION`](#system_processor_performance_state_distribution)
- [`SYSTEM_PROCESSOR_POWER_INFORMATION`](#system_processor_power_information)
- [`SYSTEM_PROCESSOR_PROFILE_CONTROL_AREA`](#system_processor_profile_control_area)
- [`SYSTEM_PROCESS_ID_INFORMATION`](#system_process_id_information)
- [`SYSTEM_PROCESS_INFORMATION`](#system_process_information)
- [`SYSTEM_PROCESS_INFORMATION_EXTENSION`](#system_process_information_extension)
- [`SYSTEM_QUERY_PERFORMANCE_COUNTER_INFORMATION`](#system_query_performance_counter_information)
- [`SYSTEM_QUERY_TIME_ADJUST_INFORMATION`](#system_query_time_adjust_information)
- [`SYSTEM_QUERY_TIME_ADJUST_INFORMATION_PRECISE`](#system_query_time_adjust_information_precise)
- [`SYSTEM_RANGE_START_INFORMATION`](#system_range_start_information)
- [`SYSTEM_REF_TRACE_INFORMATION`](#system_ref_trace_information)
- [`SYSTEM_REGISTRY_APPEND_STRING_PARAMETERS`](#system_registry_append_string_parameters)
- [`SYSTEM_REGISTRY_QUOTA_INFORMATION`](#system_registry_quota_information)
- [`SYSTEM_ROOT_SILO_INFORMATION`](#system_root_silo_information)
- [`SYSTEM_SECUREBOOT_INFORMATION`](#system_secureboot_information)
- [`SYSTEM_SECUREBOOT_PLATFORM_MANIFEST_INFORMATION`](#system_secureboot_platform_manifest_information)
- [`SYSTEM_SECUREBOOT_POLICY_FULL_INFORMATION`](#system_secureboot_policy_full_information)
- [`SYSTEM_SECUREBOOT_POLICY_INFORMATION`](#system_secureboot_policy_information)
- [`SYSTEM_SECURE_KERNEL_HYPERGUARD_PROFILE_INFORMATION`](#system_secure_kernel_hyperguard_profile_information)
- [`SYSTEM_SESSION_MAPPED_VIEW_INFORMATION`](#system_session_mapped_view_information)
- [`SYSTEM_SESSION_POOLTAG_INFORMATION`](#system_session_pooltag_information)
- [`SYSTEM_SESSION_PROCESS_INFORMATION`](#system_session_process_information)
- [`SYSTEM_SET_TIME_ADJUST_INFORMATION`](#system_set_time_adjust_information)
- [`SYSTEM_SET_TIME_ADJUST_INFORMATION_PRECISE`](#system_set_time_adjust_information_precise)
- [`SYSTEM_SHADOW_STACK_INFORMATION`](#system_shadow_stack_information)
- [`SYSTEM_SINGLE_MODULE_INFORMATION`](#system_single_module_information)
- [`SYSTEM_SPECULATION_CONTROL_INFORMATION`](#system_speculation_control_information)
- [`SYSTEM_SYSTEM_DISK_INFORMATION`](#system_system_disk_information)
- [`SYSTEM_SYSTEM_PARTITION_INFORMATION`](#system_system_partition_information)
- [`SYSTEM_THREAD_CID_PRIORITY_INFORMATION`](#system_thread_cid_priority_information)
- [`SYSTEM_THREAD_INFORMATION`](#system_thread_information)
- [`SYSTEM_TIMEOFDAY_INFORMATION`](#system_timeofday_information)
- [`SYSTEM_TPM_INFORMATION`](#system_tpm_information)
- [`SYSTEM_VA_LIST_INFORMATION`](#system_va_list_information)
- [`SYSTEM_VERIFIER_COUNTERS_INFORMATION`](#system_verifier_counters_information)
- [`SYSTEM_VERIFIER_INFORMATION`](#system_verifier_information)
- [`SYSTEM_VERIFIER_INFORMATION_EX`](#system_verifier_information_ex)
- [`SYSTEM_VHD_BOOT_INFORMATION`](#system_vhd_boot_information)
- [`SYSTEM_VSM_PROTECTION_INFORMATION`](#system_vsm_protection_information)
- [`SYSTEM_WORKLOAD_ALLOWED_CPU_SET_INFORMATION`](#system_workload_allowed_cpu_set_information)
- [`SYSTEM_WRITE_CONSTRAINT_INFORMATION`](#system_write_constraint_information)
- [`T2_SET_PARAMETERS`](#t2_set_parameters)
- [`TIMELINE_BITMAP`](#timeline_bitmap)
- [`TIMER_BASIC_INFORMATION`](#timer_basic_information)
- [`TIMER_SET_COALESCABLE_TIMER_INFO`](#timer_set_coalescable_timer_info)
- [`TPM_BOOT_ENTROPY_NT_RESULT`](#tpm_boot_entropy_nt_result)
- [`WNF_DELIVERY_DESCRIPTOR`](#wnf_delivery_descriptor)
- [`WNF_TYPE_ID`](#wnf_type_id)
- [`WORKER_FACTORY_BASIC_INFORMATION`](#worker_factory_basic_information)

**Unions**

- [`ENERGY_STATE_DURATION`](#energy_state_duration)
- [`ENERGY_STATE_DURATION_u`](#energy_state_duration_u)
- [`KUSER_SHARED_DATA_u`](#kuser_shared_data_u)
- [`SYSTEM_BIGPOOL_ENTRY_u1`](#system_bigpool_entry_u1)
- [`SYSTEM_BIGPOOL_ENTRY_u2`](#system_bigpool_entry_u2)
- [`SYSTEM_POOLTAG_u`](#system_pooltag_u)
- [`SYSTEM_POOL_ENTRY_u`](#system_pool_entry_u)

**Functions**

- [`NtAddAtom`](#ntaddatom)
- [`NtAddAtomEx`](#ntaddatomex)
- [`NtAddBootEntry`](#ntaddbootentry)
- [`NtAddDriverEntry`](#ntadddriverentry)
- [`NtAllocateLocallyUniqueId`](#ntallocatelocallyuniqueid)
- [`NtAllocateUuids`](#ntallocateuuids)
- [`NtCancelTimer`](#ntcanceltimer)
- [`NtCancelTimer2`](#ntcanceltimer2)
- [`NtClearEvent`](#ntclearevent)
- [`NtCreateEvent`](#ntcreateevent)
- [`NtCreateEventPair`](#ntcreateeventpair)
- [`NtCreateIRTimer`](#ntcreateirtimer)
- [`NtCreateKeyedEvent`](#ntcreatekeyedevent)
- [`NtCreateMutant`](#ntcreatemutant)
- [`NtCreateProfile`](#ntcreateprofile)
- [`NtCreateProfileEx`](#ntcreateprofileex)
- [`NtCreateSemaphore`](#ntcreatesemaphore)
- [`NtCreateTimer`](#ntcreatetimer)
- [`NtCreateTimer2`](#ntcreatetimer2)
- [`NtCreateWnfStateName`](#ntcreatewnfstatename)
- [`NtCreateWorkerFactory`](#ntcreateworkerfactory)
- [`NtDelayExecution`](#ntdelayexecution)
- [`NtDeleteAtom`](#ntdeleteatom)
- [`NtDeleteBootEntry`](#ntdeletebootentry)
- [`NtDeleteDriverEntry`](#ntdeletedriverentry)
- [`NtDeleteWnfStateData`](#ntdeletewnfstatedata)
- [`NtDeleteWnfStateName`](#ntdeletewnfstatename)
- [`NtDisplayString`](#ntdisplaystring)
- [`NtDrawText`](#ntdrawtext)
- [`NtEnumerateBootEntries`](#ntenumeratebootentries)
- [`NtEnumerateDriverEntries`](#ntenumeratedriverentries)
- [`NtEnumerateSystemEnvironmentValuesEx`](#ntenumeratesystemenvironmentvaluesex)
- [`NtFilterBootOption`](#ntfilterbootoption)
- [`NtFindAtom`](#ntfindatom)
- [`NtFlushInstallUILanguage`](#ntflushinstalluilanguage)
- [`NtGetCompleteWnfStateSubscription`](#ntgetcompletewnfstatesubscription)
- [`NtGetMUIRegistryInfo`](#ntgetmuiregistryinfo)
- [`NtGetNlsSectionPtr`](#ntgetnlssectionptr)
- [`NtGetTickCount`](#ntgettickcount)
- [`NtGetTickCount64`](#ntgettickcount64)
- [`NtInitializeNlsFiles`](#ntinitializenlsfiles)
- [`NtIsUILanguageComitted`](#ntisuilanguagecomitted)
- [`NtMapCMFModule`](#ntmapcmfmodule)
- [`NtModifyBootEntry`](#ntmodifybootentry)
- [`NtModifyDriverEntry`](#ntmodifydriverentry)
- [`NtOpenEvent`](#ntopenevent)
- [`NtOpenEventPair`](#ntopeneventpair)
- [`NtOpenKeyedEvent`](#ntopenkeyedevent)
- [`NtOpenMutant`](#ntopenmutant)
- [`NtOpenSemaphore`](#ntopensemaphore)
- [`NtOpenTimer`](#ntopentimer)
- [`NtPulseEvent`](#ntpulseevent)
- [`NtQueryBootEntryOrder`](#ntquerybootentryorder)
- [`NtQueryBootOptions`](#ntquerybootoptions)
- [`NtQueryDefaultLocale`](#ntquerydefaultlocale)
- [`NtQueryDefaultUILanguage`](#ntquerydefaultuilanguage)
- [`NtQueryDriverEntryOrder`](#ntquerydriverentryorder)
- [`NtQueryEvent`](#ntqueryevent)
- [`NtQueryInformationAtom`](#ntqueryinformationatom)
- [`NtQueryInformationWorkerFactory`](#ntqueryinformationworkerfactory)
- [`NtQueryInstallUILanguage`](#ntqueryinstalluilanguage)
- [`NtQueryIntervalProfile`](#ntqueryintervalprofile)
- [`NtQueryLicenseValue`](#ntquerylicensevalue)
- [`NtQueryMutant`](#ntquerymutant)
- [`NtQueryPerformanceCounter`](#ntqueryperformancecounter)
- [`NtQuerySemaphore`](#ntquerysemaphore)
- [`NtQuerySystemEnvironmentValue`](#ntquerysystemenvironmentvalue)
- [`NtQuerySystemEnvironmentValueEx`](#ntquerysystemenvironmentvalueex)
- [`NtQuerySystemInformation`](#ntquerysysteminformation)
- [`NtQuerySystemInformationEx`](#ntquerysysteminformationex)
- [`NtQuerySystemTime`](#ntquerysystemtime)
- [`NtQueryTimer`](#ntquerytimer)
- [`NtQueryTimerResolution`](#ntquerytimerresolution)
- [`NtQueryWnfStateData`](#ntquerywnfstatedata)
- [`NtQueryWnfStateNameInformation`](#ntquerywnfstatenameinformation)
- [`NtRaiseHardError`](#ntraiseharderror)
- [`NtReleaseKeyedEvent`](#ntreleasekeyedevent)
- [`NtReleaseMutant`](#ntreleasemutant)
- [`NtReleaseSemaphore`](#ntreleasesemaphore)
- [`NtReleaseWorkerFactoryWorker`](#ntreleaseworkerfactoryworker)
- [`NtResetEvent`](#ntresetevent)
- [`NtSetBootEntryOrder`](#ntsetbootentryorder)
- [`NtSetBootOptions`](#ntsetbootoptions)
- [`NtSetDefaultHardErrorPort`](#ntsetdefaultharderrorport)
- [`NtSetDefaultLocale`](#ntsetdefaultlocale)
- [`NtSetDefaultUILanguage`](#ntsetdefaultuilanguage)
- [`NtSetDriverEntryOrder`](#ntsetdriverentryorder)
- [`NtSetEvent`](#ntsetevent)
- [`NtSetEventBoostPriority`](#ntseteventboostpriority)
- [`NtSetHighEventPair`](#ntsethigheventpair)
- [`NtSetHighWaitLowEventPair`](#ntsethighwaitloweventpair)
- [`NtSetIRTimer`](#ntsetirtimer)
- [`NtSetInformationWorkerFactory`](#ntsetinformationworkerfactory)
- [`NtSetIntervalProfile`](#ntsetintervalprofile)
- [`NtSetLowEventPair`](#ntsetloweventpair)
- [`NtSetLowWaitHighEventPair`](#ntsetlowwaithigheventpair)
- [`NtSetSystemEnvironmentValue`](#ntsetsystemenvironmentvalue)
- [`NtSetSystemEnvironmentValueEx`](#ntsetsystemenvironmentvalueex)
- [`NtSetSystemInformation`](#ntsetsysteminformation)
- [`NtSetSystemTime`](#ntsetsystemtime)
- [`NtSetTimer`](#ntsettimer)
- [`NtSetTimer2`](#ntsettimer2)
- [`NtSetTimerEx`](#ntsettimerex)
- [`NtSetTimerResolution`](#ntsettimerresolution)
- [`NtSetUuidSeed`](#ntsetuuidseed)
- [`NtSetWnfProcessNotificationEvent`](#ntsetwnfprocessnotificationevent)
- [`NtShutdownSystem`](#ntshutdownsystem)
- [`NtShutdownWorkerFactory`](#ntshutdownworkerfactory)
- [`NtStartProfile`](#ntstartprofile)
- [`NtStopProfile`](#ntstopprofile)
- [`NtSubscribeWnfStateChange`](#ntsubscribewnfstatechange)
- [`NtSystemDebugControl`](#ntsystemdebugcontrol)
- [`NtTranslateFilePath`](#nttranslatefilepath)
- [`NtUmsThreadYield`](#ntumsthreadyield)
- [`NtUnsubscribeWnfStateChange`](#ntunsubscribewnfstatechange)
- [`NtUpdateWnfStateData`](#ntupdatewnfstatedata)
- [`NtWaitForKeyedEvent`](#ntwaitforkeyedevent)
- [`NtWaitForWorkViaWorkerFactory`](#ntwaitforworkviaworkerfactory)
- [`NtWaitHighEventPair`](#ntwaithigheventpair)
- [`NtWaitLowEventPair`](#ntwaitloweventpair)
- [`NtWorkerFactoryWorkerReady`](#ntworkerfactoryworkerready)

**Constants**

- [`ATOM_FLAG_GLOBAL`](#atom_flag_global)
- [`AtomBasicInformation`](#atombasicinformation)
- [`AtomTableInformation`](#atomtableinformation)
- [`EVENT_PAIR_ALL_ACCESS`](#event_pair_all_access)
- [`EVENT_QUERY_STATE`](#event_query_state)
- [`EndAlternatives`](#endalternatives)
- [`EventBasicInformation`](#eventbasicinformation)
- [`EventTraceCoverageSamplerInformation`](#eventtracecoveragesamplerinformation)
- [`EventTraceExecutiveResourceInformation`](#eventtraceexecutiveresourceinformation)
- [`EventTraceGroupMaskInformation`](#eventtracegroupmaskinformation)
- [`EventTraceHeapSummaryTracingInformation`](#eventtraceheapsummarytracinginformation)
- [`EventTraceHeapTracingInformation`](#eventtraceheaptracinginformation)
- [`EventTraceKernelVersionInformation`](#eventtracekernelversioninformation)
- [`EventTraceLastBranchConfigurationInformation`](#eventtracelastbranchconfigurationinformation)
- [`EventTraceLastBranchEventListInformation`](#eventtracelastbrancheventlistinformation)
- [`EventTraceObjectTypeFilterInformation`](#eventtraceobjecttypefilterinformation)
- [`EventTracePebsTracingInformation`](#eventtracepebstracinginformation)
- [`EventTracePerformanceInformation`](#eventtraceperformanceinformation)
- [`EventTracePoolTagFilterInformation`](#eventtracepooltagfilterinformation)
- [`EventTraceProcessorTraceConfigurationInformation`](#eventtraceprocessortraceconfigurationinformation)
- [`EventTraceProcessorTraceEventListInformation`](#eventtraceprocessortraceeventlistinformation)
- [`EventTraceProfileConfigInformation`](#eventtraceprofileconfiginformation)
- [`EventTraceProfileCounterListInformation`](#eventtraceprofilecounterlistinformation)
- [`EventTraceProfileEventListInformation`](#eventtraceprofileeventlistinformation)
- [`EventTraceProfileSourceAddInformation`](#eventtraceprofilesourceaddinformation)
- [`EventTraceProfileSourceListInformation`](#eventtraceprofilesourcelistinformation)
- [`EventTraceProfileSourceRemoveInformation`](#eventtraceprofilesourceremoveinformation)
- [`EventTraceSessionSecurityInformation`](#eventtracesessionsecurityinformation)
- [`EventTraceSoftRestartInformation`](#eventtracesoftrestartinformation)
- [`EventTraceSpinlockInformation`](#eventtracespinlockinformation)
- [`EventTraceStackCachingInformation`](#eventtracestackcachinginformation)
- [`EventTraceStackTracingInformation`](#eventtracestacktracinginformation)
- [`EventTraceTimeProfileInformation`](#eventtracetimeprofileinformation)
- [`FLG_APPLICATION_VERIFIER`](#flg_application_verifier)
- [`FLG_BOOTONLY_VALID_BITS`](#flg_bootonly_valid_bits)
- [`FLG_CRITSEC_EVENT_CREATION`](#flg_critsec_event_creation)
- [`FLG_DEBUG_INITIAL_COMMAND`](#flg_debug_initial_command)
- [`FLG_DEBUG_INITIAL_COMMAND_EX`](#flg_debug_initial_command_ex)
- [`FLG_DISABLE_DBGPRINT`](#flg_disable_dbgprint)
- [`FLG_DISABLE_PAGE_KERNEL_STACKS`](#flg_disable_page_kernel_stacks)
- [`FLG_DISABLE_PROTDLLS`](#flg_disable_protdlls)
- [`FLG_DISABLE_STACK_EXTENSION`](#flg_disable_stack_extension)
- [`FLG_ENABLE_CLOSE_EXCEPTIONS`](#flg_enable_close_exceptions)
- [`FLG_ENABLE_CSRDEBUG`](#flg_enable_csrdebug)
- [`FLG_ENABLE_EXCEPTION_LOGGING`](#flg_enable_exception_logging)
- [`FLG_ENABLE_HANDLE_EXCEPTIONS`](#flg_enable_handle_exceptions)
- [`FLG_ENABLE_HANDLE_TYPE_TAGGING`](#flg_enable_handle_type_tagging)
- [`FLG_ENABLE_KDEBUG_SYMBOL_LOAD`](#flg_enable_kdebug_symbol_load)
- [`FLG_ENABLE_SYSTEM_CRIT_BREAKS`](#flg_enable_system_crit_breaks)
- [`FLG_HEAP_DISABLE_COALESCING`](#flg_heap_disable_coalescing)
- [`FLG_HEAP_ENABLE_FREE_CHECK`](#flg_heap_enable_free_check)
- [`FLG_HEAP_ENABLE_TAGGING`](#flg_heap_enable_tagging)
- [`FLG_HEAP_ENABLE_TAG_BY_DLL`](#flg_heap_enable_tag_by_dll)
- [`FLG_HEAP_ENABLE_TAIL_CHECK`](#flg_heap_enable_tail_check)
- [`FLG_HEAP_PAGE_ALLOCS`](#flg_heap_page_allocs)
- [`FLG_HEAP_VALIDATE_ALL`](#flg_heap_validate_all)
- [`FLG_HEAP_VALIDATE_PARAMETERS`](#flg_heap_validate_parameters)
- [`FLG_KERNELMODE_VALID_BITS`](#flg_kernelmode_valid_bits)
- [`FLG_KERNEL_STACK_TRACE_DB`](#flg_kernel_stack_trace_db)
- [`FLG_LDR_TOP_DOWN`](#flg_ldr_top_down)
- [`FLG_MAINTAIN_OBJECT_TYPELIST`](#flg_maintain_object_typelist)
- [`FLG_POOL_ENABLE_TAGGING`](#flg_pool_enable_tagging)
- [`FLG_SHOW_LDR_SNAPS`](#flg_show_ldr_snaps)
- [`FLG_STOP_ON_EXCEPTION`](#flg_stop_on_exception)
- [`FLG_STOP_ON_HUNG_GUI`](#flg_stop_on_hung_gui)
- [`FLG_USERMODE_VALID_BITS`](#flg_usermode_valid_bits)
- [`FLG_USER_STACK_TRACE_DB`](#flg_user_stack_trace_db)
- [`FLG_VALID_BITS`](#flg_valid_bits)
- [`FilterBootOptionOperationDeleteElement`](#filterbootoptionoperationdeleteelement)
- [`FilterBootOptionOperationMax`](#filterbootoptionoperationmax)
- [`FilterBootOptionOperationOpenSystemStore`](#filterbootoptionoperationopensystemstore)
- [`FilterBootOptionOperationSetElement`](#filterbootoptionoperationsetelement)
- [`HARDERROR_OVERRIDE_ERRORMODE`](#harderror_override_errormode)
- [`KEYEDEVENT_ALL_ACCESS`](#keyedevent_all_access)
- [`KEYEDEVENT_WAIT`](#keyedevent_wait)
- [`KEYEDEVENT_WAKE`](#keyedevent_wake)
- [`MAX_WOW64_SHARED_ENTRIES`](#max_wow64_shared_entries)
- [`MEMORY_COMBINE_FLAGS_COMMON_PAGES_ONLY`](#memory_combine_flags_common_pages_only)
- [`MM_WORKING_SET_MAX_HARD_DISABLE`](#mm_working_set_max_hard_disable)
- [`MM_WORKING_SET_MAX_HARD_ENABLE`](#mm_working_set_max_hard_enable)
- [`MM_WORKING_SET_MIN_HARD_DISABLE`](#mm_working_set_min_hard_disable)
- [`MM_WORKING_SET_MIN_HARD_ENABLE`](#mm_working_set_min_hard_enable)
- [`MaxEventTraceInfoClass`](#maxeventtraceinfoclass)
- [`MaxSystemActivityModerationAppType`](#maxsystemactivitymoderationapptype)
- [`MaxSystemActivityModerationState`](#maxsystemactivitymoderationstate)
- [`MaxTimerInfoClass`](#maxtimerinfoclass)
- [`MaxWorkerFactoryInfoClass`](#maxworkerfactoryinfoclass)
- [`MemoryCaptureAccessedBits`](#memorycaptureaccessedbits)
- [`MemoryCaptureAndResetAccessedBits`](#memorycaptureandresetaccessedbits)
- [`MemoryCommandMax`](#memorycommandmax)
- [`MemoryEmptyWorkingSets`](#memoryemptyworkingsets)
- [`MemoryFlushModifiedList`](#memoryflushmodifiedlist)
- [`MemoryPurgeLowPriorityStandbyList`](#memorypurgelowprioritystandbylist)
- [`MemoryPurgeStandbyList`](#memorypurgestandbylist)
- [`MutantBasicInformation`](#mutantbasicinformation)
- [`MutantOwnerInformation`](#mutantownerinformation)
- [`NEC98x86`](#nec98x86)
- [`NX_SUPPORT_POLICY_ALWAYSOFF`](#nx_support_policy_alwaysoff)
- [`NX_SUPPORT_POLICY_ALWAYSON`](#nx_support_policy_alwayson)
- [`NX_SUPPORT_POLICY_OPTIN`](#nx_support_policy_optin)
- [`NX_SUPPORT_POLICY_OPTOUT`](#nx_support_policy_optout)
- [`OptionAbortRetryIgnore`](#optionabortretryignore)
- [`OptionCancelTryContinue`](#optioncanceltrycontinue)
- [`OptionOk`](#optionok)
- [`OptionOkCancel`](#optionokcancel)
- [`OptionOkNoWait`](#optionoknowait)
- [`OptionRetryCancel`](#optionretrycancel)
- [`OptionShutdownSystem`](#optionshutdownsystem)
- [`OptionYesNo`](#optionyesno)
- [`OptionYesNoCancel`](#optionyesnocancel)
- [`PROCESSOR_FEATURE_MAX`](#processor_feature_max)
- [`PROFILE_ALL_ACCESS`](#profile_all_access)
- [`PROFILE_CONTROL`](#profile_control)
- [`ResponseAbort`](#responseabort)
- [`ResponseCancel`](#responsecancel)
- [`ResponseContinue`](#responsecontinue)
- [`ResponseIgnore`](#responseignore)
- [`ResponseNo`](#responseno)
- [`ResponseNotHandled`](#responsenothandled)
- [`ResponseOk`](#responseok)
- [`ResponseRetry`](#responseretry)
- [`ResponseReturnToCaller`](#responsereturntocaller)
- [`ResponseTryAgain`](#responsetryagain)
- [`ResponseYes`](#responseyes)
- [`SEMAPHORE_QUERY_STATE`](#semaphore_query_state)
- [`SYSDBG_LIVEDUMP_CONTROL_VERSION`](#sysdbg_livedump_control_version)
- [`SemaphoreBasicInformation`](#semaphorebasicinformation)
- [`ShutdownNoReboot`](#shutdownnoreboot)
- [`ShutdownPowerOff`](#shutdownpoweroff)
- [`ShutdownReboot`](#shutdownreboot)
- [`StandardDesign`](#standarddesign)
- [`SysDbgBreakPoint`](#sysdbgbreakpoint)
- [`SysDbgCheckLowMemory`](#sysdbgchecklowmemory)
- [`SysDbgClearSpecialCalls`](#sysdbgclearspecialcalls)
- [`SysDbgClearUmAttachPid`](#sysdbgclearumattachpid)
- [`SysDbgClearUmBreakPid`](#sysdbgclearumbreakpid)
- [`SysDbgDisableKernelDebugger`](#sysdbgdisablekerneldebugger)
- [`SysDbgEnableKernelDebugger`](#sysdbgenablekerneldebugger)
- [`SysDbgGetAutoKdEnable`](#sysdbggetautokdenable)
- [`SysDbgGetKdBlockEnable`](#sysdbggetkdblockenable)
- [`SysDbgGetKdUmExceptionEnable`](#sysdbggetkdumexceptionenable)
- [`SysDbgGetLiveKernelDump`](#sysdbggetlivekerneldump)
- [`SysDbgGetPrintBufferSize`](#sysdbggetprintbuffersize)
- [`SysDbgGetTriageDump`](#sysdbggettriagedump)
- [`SysDbgGetUmAttachPid`](#sysdbggetumattachpid)
- [`SysDbgGetUmBreakPid`](#sysdbggetumbreakpid)
- [`SysDbgQueryModuleInformation`](#sysdbgquerymoduleinformation)
- [`SysDbgQuerySpecialCalls`](#sysdbgqueryspecialcalls)
- [`SysDbgQueryTraceInformation`](#sysdbgquerytraceinformation)
- [`SysDbgQueryVersion`](#sysdbgqueryversion)
- [`SysDbgReadBusData`](#sysdbgreadbusdata)
- [`SysDbgReadControlSpace`](#sysdbgreadcontrolspace)
- [`SysDbgReadIoSpace`](#sysdbgreadiospace)
- [`SysDbgReadMsr`](#sysdbgreadmsr)
- [`SysDbgReadPhysical`](#sysdbgreadphysical)
- [`SysDbgReadVirtual`](#sysdbgreadvirtual)
- [`SysDbgRegisterForUmBreakInfo`](#sysdbgregisterforumbreakinfo)
- [`SysDbgSetAutoKdEnable`](#sysdbgsetautokdenable)
- [`SysDbgSetKdBlockEnable`](#sysdbgsetkdblockenable)
- [`SysDbgSetKdUmExceptionEnable`](#sysdbgsetkdumexceptionenable)
- [`SysDbgSetPrintBufferSize`](#sysdbgsetprintbuffersize)
- [`SysDbgSetSpecialCall`](#sysdbgsetspecialcall)
- [`SysDbgSetTracepoint`](#sysdbgsettracepoint)
- [`SysDbgWriteBusData`](#sysdbgwritebusdata)
- [`SysDbgWriteControlSpace`](#sysdbgwritecontrolspace)
- [`SysDbgWriteIoSpace`](#sysdbgwriteiospace)
- [`SysDbgWriteMsr`](#sysdbgwritemsr)
- [`SysDbgWritePhysical`](#sysdbgwritephysical)
- [`SysDbgWriteVirtual`](#sysdbgwritevirtual)
- [`SystemAcpiAuditInformation`](#systemacpiauditinformation)
- [`SystemActivityModerationAppTypeClassic`](#systemactivitymoderationapptypeclassic)
- [`SystemActivityModerationAppTypePackaged`](#systemactivitymoderationapptypepackaged)
- [`SystemActivityModerationExeState`](#systemactivitymoderationexestate)
- [`SystemActivityModerationStateSystemManaged`](#systemactivitymoderationstatesystemmanaged)
- [`SystemActivityModerationStateUserManagedAllowThrottling`](#systemactivitymoderationstateusermanagedallowthrottling)
- [`SystemActivityModerationStateUserManagedDisableThrottling`](#systemactivitymoderationstateusermanageddisablethrottling)
- [`SystemActivityModerationUserSettings`](#systemactivitymoderationusersettings)
- [`SystemAffinitizedInterruptProcessorInformation`](#systemaffinitizedinterruptprocessorinformation)
- [`SystemAitSamplingValue`](#systemaitsamplingvalue)
- [`SystemAllowedCpuSetsInformation`](#systemallowedcpusetsinformation)
- [`SystemBadPageInformation`](#systembadpageinformation)
- [`SystemBasicInformation`](#systembasicinformation)
- [`SystemBasicPerformanceInformation`](#systembasicperformanceinformation)
- [`SystemBasicProcessInformation`](#systembasicprocessinformation)
- [`SystemBigPoolInformation`](#systembigpoolinformation)
- [`SystemBootEnvironmentInformation`](#systembootenvironmentinformation)
- [`SystemBootGraphicsInformation`](#systembootgraphicsinformation)
- [`SystemBootLogoInformation`](#systembootlogoinformation)
- [`SystemBootMetadataInformation`](#systembootmetadatainformation)
- [`SystemCallCountInformation`](#systemcallcountinformation)
- [`SystemCallTimeInformation`](#systemcalltimeinformation)
- [`SystemCodeIntegrityCertificateInformation`](#systemcodeintegritycertificateinformation)
- [`SystemCodeIntegrityInformation`](#systemcodeintegrityinformation)
- [`SystemCodeIntegrityPlatformManifestInformation`](#systemcodeintegrityplatformmanifestinformation)
- [`SystemCodeIntegrityPoliciesFullInformation`](#systemcodeintegritypoliciesfullinformation)
- [`SystemCodeIntegrityPolicyFullInformation`](#systemcodeintegritypolicyfullinformation)
- [`SystemCodeIntegrityPolicyInformation`](#systemcodeintegritypolicyinformation)
- [`SystemCodeIntegrityUnlockInformation`](#systemcodeintegrityunlockinformation)
- [`SystemCodeIntegrityUnlockModeInformation`](#systemcodeintegrityunlockmodeinformation)
- [`SystemCodeIntegrityVerificationInformation`](#systemcodeintegrityverificationinformation)
- [`SystemComPlusPackage`](#systemcompluspackage)
- [`SystemCombinePhysicalMemoryInformation`](#systemcombinephysicalmemoryinformation)
- [`SystemConsoleInformation`](#systemconsoleinformation)
- [`SystemContextSwitchInformation`](#systemcontextswitchinformation)
- [`SystemControlFlowTransition`](#systemcontrolflowtransition)
- [`SystemCoverageInformation`](#systemcoverageinformation)
- [`SystemCpuQuotaInformation`](#systemcpuquotainformation)
- [`SystemCpuSetInformation`](#systemcpusetinformation)
- [`SystemCpuSetTagInformation`](#systemcpusettaginformation)
- [`SystemCrashDumpStateInformation`](#systemcrashdumpstateinformation)
- [`SystemCurrentTimeZoneInformation`](#systemcurrenttimezoneinformation)
- [`SystemDeviceDataEnumerationInformation`](#systemdevicedataenumerationinformation)
- [`SystemDeviceDataInformation`](#systemdevicedatainformation)
- [`SystemDeviceInformation`](#systemdeviceinformation)
- [`SystemDmaGuardPolicyInformation`](#systemdmaguardpolicyinformation)
- [`SystemDpcBehaviorInformation`](#systemdpcbehaviorinformation)
- [`SystemDynamicTimeZoneInformation`](#systemdynamictimezoneinformation)
- [`SystemEdidInformation`](#systemedidinformation)
- [`SystemElamCertificateInformation`](#systemelamcertificateinformation)
- [`SystemEmulationBasicInformation`](#systememulationbasicinformation)
- [`SystemEmulationProcessorInformation`](#systememulationprocessorinformation)
- [`SystemEnclaveLaunchControlInformation`](#systemenclavelaunchcontrolinformation)
- [`SystemEnergyEstimationConfigInformation`](#systemenergyestimationconfiginformation)
- [`SystemEntropyInterruptTimingCallback`](#systementropyinterrupttimingcallback)
- [`SystemEntropyInterruptTimingRawInformation`](#systementropyinterrupttimingrawinformation)
- [`SystemErrorPortInformation`](#systemerrorportinformation)
- [`SystemExceptionInformation`](#systemexceptioninformation)
- [`SystemExtendServiceTableInformation`](#systemextendservicetableinformation)
- [`SystemExtendedHandleInformation`](#systemextendedhandleinformation)
- [`SystemExtendedProcessInformation`](#systemextendedprocessinformation)
- [`SystemFileCacheInformation`](#systemfilecacheinformation)
- [`SystemFileCacheInformationEx`](#systemfilecacheinformationex)
- [`SystemFirmwareBootPerformanceInformation`](#systemfirmwarebootperformanceinformation)
- [`SystemFirmwarePartitionInformation`](#systemfirmwarepartitioninformation)
- [`SystemFirmwareTableEnumerate`](#systemfirmwaretableenumerate)
- [`SystemFirmwareTableGet`](#systemfirmwaretableget)
- [`SystemFirmwareTableInformation`](#systemfirmwaretableinformation)
- [`SystemFirmwareTableMax`](#systemfirmwaretablemax)
- [`SystemFlags2Information`](#systemflags2information)
- [`SystemFlagsInformation`](#systemflagsinformation)
- [`SystemFlushInformation`](#systemflushinformation)
- [`SystemFullMemoryInformation`](#systemfullmemoryinformation)
- [`SystemFullProcessInformation`](#systemfullprocessinformation)
- [`SystemHandleInformation`](#systemhandleinformation)
- [`SystemHardwareSecurityTestInterfaceResultsInformation`](#systemhardwaresecuritytestinterfaceresultsinformation)
- [`SystemHotpatchInformation`](#systemhotpatchinformation)
- [`SystemHypervisorDetailInformation`](#systemhypervisordetailinformation)
- [`SystemHypervisorInformation`](#systemhypervisorinformation)
- [`SystemHypervisorProcessorCountInformation`](#systemhypervisorprocessorcountinformation)
- [`SystemHypervisorSharedPageInformation`](#systemhypervisorsharedpageinformation)
- [`SystemImageFileExecutionOptionsInformation`](#systemimagefileexecutionoptionsinformation)
- [`SystemIntegrityQuotaInformation`](#systemintegrityquotainformation)
- [`SystemInterruptCpuSetsInformation`](#systeminterruptcpusetsinformation)
- [`SystemInterruptInformation`](#systeminterruptinformation)
- [`SystemInterruptSteeringInformation`](#systeminterruptsteeringinformation)
- [`SystemIsolatedUserModeInformation`](#systemisolatedusermodeinformation)
- [`SystemKernelDebuggerFlags`](#systemkerneldebuggerflags)
- [`SystemKernelDebuggerInformation`](#systemkerneldebuggerinformation)
- [`SystemKernelDebuggerInformationEx`](#systemkerneldebuggerinformationex)
- [`SystemKernelDebuggingAllowed`](#systemkerneldebuggingallowed)
- [`SystemKernelVaShadowInformation`](#systemkernelvashadowinformation)
- [`SystemLeapSecondInformation`](#systemleapsecondinformation)
- [`SystemLegacyDriverInformation`](#systemlegacydriverinformation)
- [`SystemLoadGdiDriverInSystemSpace`](#systemloadgdidriverinsystemspace)
- [`SystemLoadGdiDriverInformation`](#systemloadgdidriverinformation)
- [`SystemLocksInformation`](#systemlocksinformation)
- [`SystemLogicalProcessorAndGroupInformation`](#systemlogicalprocessorandgroupinformation)
- [`SystemLogicalProcessorInformation`](#systemlogicalprocessorinformation)
- [`SystemLookasideInformation`](#systemlookasideinformation)
- [`SystemLostDelayedWriteInformation`](#systemlostdelayedwriteinformation)
- [`SystemLowPriorityIoInformation`](#systemlowpriorityioinformation)
- [`SystemManufacturingInformation`](#systemmanufacturinginformation)
- [`SystemMemoryChannelInformation`](#systemmemorychannelinformation)
- [`SystemMemoryListInformation`](#systemmemorylistinformation)
- [`SystemMemoryTopologyInformation`](#systemmemorytopologyinformation)
- [`SystemMemoryUsageInformation`](#systemmemoryusageinformation)
- [`SystemMirrorMemoryInformation`](#systemmirrormemoryinformation)
- [`SystemModuleInformation`](#systemmoduleinformation)
- [`SystemModuleInformationEx`](#systemmoduleinformationex)
- [`SystemNativeBasicInformation`](#systemnativebasicinformation)
- [`SystemNodeDistanceInformation`](#systemnodedistanceinformation)
- [`SystemNonPagedPoolInformation`](#systemnonpagedpoolinformation)
- [`SystemNumaAvailableMemory`](#systemnumaavailablememory)
- [`SystemNumaProcessorMap`](#systemnumaprocessormap)
- [`SystemNumaProximityNodeInformation`](#systemnumaproximitynodeinformation)
- [`SystemObjectInformation`](#systemobjectinformation)
- [`SystemObjectSecurityMode`](#systemobjectsecuritymode)
- [`SystemObsolete0`](#systemobsolete0)
- [`SystemOfflineDumpConfigInformation`](#systemofflinedumpconfiginformation)
- [`SystemPageFileInformation`](#systempagefileinformation)
- [`SystemPageFileInformationEx`](#systempagefileinformationex)
- [`SystemPagedPoolInformation`](#systempagedpoolinformation)
- [`SystemPagedPoolInformationEx`](#systempagedpoolinformationex)
- [`SystemPathInformation`](#systempathinformation)
- [`SystemPerformanceInformation`](#systemperformanceinformation)
- [`SystemPerformanceTraceInformation`](#systemperformancetraceinformation)
- [`SystemPhysicalMemoryInformation`](#systemphysicalmemoryinformation)
- [`SystemPixelFormatB8G8R8`](#systempixelformatb8g8r8)
- [`SystemPixelFormatB8G8R8X8`](#systempixelformatb8g8r8x8)
- [`SystemPixelFormatR8G8B8`](#systempixelformatr8g8b8)
- [`SystemPixelFormatR8G8B8X8`](#systempixelformatr8g8b8x8)
- [`SystemPixelFormatUnknown`](#systempixelformatunknown)
- [`SystemPlatformBinaryInformation`](#systemplatformbinaryinformation)
- [`SystemPoolTagInformation`](#systempooltaginformation)
- [`SystemPortableWorkspaceEfiLauncherInformation`](#systemportableworkspaceefilauncherinformation)
- [`SystemPrefetchPatchInformation`](#systemprefetchpatchinformation)
- [`SystemPrefetcherInformation`](#systemprefetcherinformation)
- [`SystemPrioritySeperation`](#systempriorityseperation)
- [`SystemProcessClassificationMaximum`](#systemprocessclassificationmaximum)
- [`SystemProcessClassificationMemCompression`](#systemprocessclassificationmemcompression)
- [`SystemProcessClassificationNormal`](#systemprocessclassificationnormal)
- [`SystemProcessClassificationRegistry`](#systemprocessclassificationregistry)
- [`SystemProcessClassificationSecureSystem`](#systemprocessclassificationsecuresystem)
- [`SystemProcessClassificationSystem`](#systemprocessclassificationsystem)
- [`SystemProcessIdInformation`](#systemprocessidinformation)
- [`SystemProcessInformation`](#systemprocessinformation)
- [`SystemProcessorBrandString`](#systemprocessorbrandstring)
- [`SystemProcessorCycleStatsInformation`](#systemprocessorcyclestatsinformation)
- [`SystemProcessorCycleTimeInformation`](#systemprocessorcycletimeinformation)
- [`SystemProcessorFeaturesInformation`](#systemprocessorfeaturesinformation)
- [`SystemProcessorIdleCycleTimeInformation`](#systemprocessoridlecycletimeinformation)
- [`SystemProcessorIdleInformation`](#systemprocessoridleinformation)
- [`SystemProcessorIdleMaskInformation`](#systemprocessoridlemaskinformation)
- [`SystemProcessorInformation`](#systemprocessorinformation)
- [`SystemProcessorMicrocodeUpdateInformation`](#systemprocessormicrocodeupdateinformation)
- [`SystemProcessorPerformanceDistribution`](#systemprocessorperformancedistribution)
- [`SystemProcessorPerformanceInformation`](#systemprocessorperformanceinformation)
- [`SystemProcessorPerformanceInformationEx`](#systemprocessorperformanceinformationex)
- [`SystemProcessorPowerInformation`](#systemprocessorpowerinformation)
- [`SystemProcessorPowerInformationEx`](#systemprocessorpowerinformationex)
- [`SystemProcessorProfileControlArea`](#systemprocessorprofilecontrolarea)
- [`SystemQueryPerformanceCounterInformation`](#systemqueryperformancecounterinformation)
- [`SystemRangeStartInformation`](#systemrangestartinformation)
- [`SystemRecommendedSharedDataAlignment`](#systemrecommendedshareddataalignment)
- [`SystemRefTraceInformation`](#systemreftraceinformation)
- [`SystemRegisterFirmwareTableInformationHandler`](#systemregisterfirmwaretableinformationhandler)
- [`SystemRegistryAppendString`](#systemregistryappendstring)
- [`SystemRegistryQuotaInformation`](#systemregistryquotainformation)
- [`SystemRegistryReconciliationInformation`](#systemregistryreconciliationinformation)
- [`SystemRootSiloInformation`](#systemrootsiloinformation)
- [`SystemScrubPhysicalMemoryInformation`](#systemscrubphysicalmemoryinformation)
- [`SystemSecureBootInformation`](#systemsecurebootinformation)
- [`SystemSecureBootPolicyFullInformation`](#systemsecurebootpolicyfullinformation)
- [`SystemSecureBootPolicyInformation`](#systemsecurebootpolicyinformation)
- [`SystemSecureDumpEncryptionInformation`](#systemsecuredumpencryptioninformation)
- [`SystemSecureKernelProfileInformation`](#systemsecurekernelprofileinformation)
- [`SystemSessionBigPoolInformation`](#systemsessionbigpoolinformation)
- [`SystemSessionCreate`](#systemsessioncreate)
- [`SystemSessionDetach`](#systemsessiondetach)
- [`SystemSessionInformation`](#systemsessioninformation)
- [`SystemSessionMappedViewInformation`](#systemsessionmappedviewinformation)
- [`SystemSessionPoolTagInformation`](#systemsessionpooltaginformation)
- [`SystemSessionProcessInformation`](#systemsessionprocessinformation)
- [`SystemShadowStackInformation`](#systemshadowstackinformation)
- [`SystemSingleModuleInformation`](#systemsinglemoduleinformation)
- [`SystemSoftRebootInformation`](#systemsoftrebootinformation)
- [`SystemSpare0`](#systemspare0)
- [`SystemSpare1`](#systemspare1)
- [`SystemSpecialPoolInformation`](#systemspecialpoolinformation)
- [`SystemSpeculationControlInformation`](#systemspeculationcontrolinformation)
- [`SystemStackTraceInformation`](#systemstacktraceinformation)
- [`SystemStoreInformation`](#systemstoreinformation)
- [`SystemSummaryMemoryInformation`](#systemsummarymemoryinformation)
- [`SystemSuperfetchInformation`](#systemsuperfetchinformation)
- [`SystemSupportedProcessorArchitectures`](#systemsupportedprocessorarchitectures)
- [`SystemSystemDiskInformation`](#systemsystemdiskinformation)
- [`SystemSystemPartitionInformation`](#systemsystempartitioninformation)
- [`SystemSystemPtesInformationEx`](#systemsystemptesinformationex)
- [`SystemThreadPriorityClientIdInformation`](#systemthreadpriorityclientidinformation)
- [`SystemThrottleNotificationInformation`](#systemthrottlenotificationinformation)
- [`SystemTimeAdjustmentInformation`](#systemtimeadjustmentinformation)
- [`SystemTimeOfDayInformation`](#systemtimeofdayinformation)
- [`SystemTimeSlipNotification`](#systemtimeslipnotification)
- [`SystemTimeZoneInformation`](#systemtimezoneinformation)
- [`SystemTpmBootEntropyInformation`](#systemtpmbootentropyinformation)
- [`SystemTrustedPlatformModuleInformation`](#systemtrustedplatformmoduleinformation)
- [`SystemUnloadGdiDriverInformation`](#systemunloadgdidriverinformation)
- [`SystemVaTypeAll`](#systemvatypeall)
- [`SystemVaTypeMax`](#systemvatypemax)
- [`SystemVaTypeNonPagedPool`](#systemvatypenonpagedpool)
- [`SystemVaTypePagedPool`](#systemvatypepagedpool)
- [`SystemVaTypeSessionSpace`](#systemvatypesessionspace)
- [`SystemVaTypeSystemCache`](#systemvatypesystemcache)
- [`SystemVaTypeSystemPtes`](#systemvatypesystemptes)
- [`SystemVdmBopInformation`](#systemvdmbopinformation)
- [`SystemVdmInstemulInformation`](#systemvdminstemulinformation)
- [`SystemVerifierAddDriverInformation`](#systemverifieradddriverinformation)
- [`SystemVerifierCancellationInformation`](#systemverifiercancellationinformation)
- [`SystemVerifierCountersInformation`](#systemverifiercountersinformation)
- [`SystemVerifierFaultsInformation`](#systemverifierfaultsinformation)
- [`SystemVerifierInformation`](#systemverifierinformation)
- [`SystemVerifierInformationEx`](#systemverifierinformationex)
- [`SystemVerifierRemoveDriverInformation`](#systemverifierremovedriverinformation)
- [`SystemVerifierThunkExtend`](#systemverifierthunkextend)
- [`SystemVerifierTriageInformation`](#systemverifiertriageinformation)
- [`SystemVhdBootInformation`](#systemvhdbootinformation)
- [`SystemVirtualAddressInformation`](#systemvirtualaddressinformation)
- [`SystemVmGenerationCountInformation`](#systemvmgenerationcountinformation)
- [`SystemVsmProtectionInformation`](#systemvsmprotectioninformation)
- [`SystemWatchdogTimerHandler`](#systemwatchdogtimerhandler)
- [`SystemWatchdogTimerInformation`](#systemwatchdogtimerinformation)
- [`SystemWin32WerStartCallout`](#systemwin32werstartcallout)
- [`SystemWorkloadAllowedCpuSetsInformation`](#systemworkloadallowedcpusetsinformation)
- [`SystemWow64SharedInformationObsolete`](#systemwow64sharedinformationobsolete)
- [`SystemWriteConstraintInformation`](#systemwriteconstraintinformation)
- [`TimerBasicInformation`](#timerbasicinformation)
- [`TimerSetCoalescableTimer`](#timersetcoalescabletimer)
- [`TpmBootEntropyDisabledByPolicy`](#tpmbootentropydisabledbypolicy)
- [`TpmBootEntropyNoTpmFound`](#tpmbootentropynotpmfound)
- [`TpmBootEntropyStructureUninitialized`](#tpmbootentropystructureuninitialized)
- [`TpmBootEntropySuccess`](#tpmbootentropysuccess)
- [`TpmBootEntropyTpmError`](#tpmbootentropytpmerror)
- [`USER_SHARED_DATA`](#user_shared_data)
- [`WORKER_FACTORY_ALL_ACCESS`](#worker_factory_all_access)
- [`WORKER_FACTORY_QUERY_INFORMATION`](#worker_factory_query_information)
- [`WORKER_FACTORY_READY_WORKER`](#worker_factory_ready_worker)
- [`WORKER_FACTORY_RELEASE_WORKER`](#worker_factory_release_worker)
- [`WORKER_FACTORY_SET_INFORMATION`](#worker_factory_set_information)
- [`WORKER_FACTORY_SHUTDOWN`](#worker_factory_shutdown)
- [`WORKER_FACTORY_WAIT`](#worker_factory_wait)
- [`WnfDataScopeMachine`](#wnfdatascopemachine)
- [`WnfDataScopeProcess`](#wnfdatascopeprocess)
- [`WnfDataScopeSession`](#wnfdatascopesession)
- [`WnfDataScopeSystem`](#wnfdatascopesystem)
- [`WnfDataScopeUser`](#wnfdatascopeuser)
- [`WnfInfoIsQuiescent`](#wnfinfoisquiescent)
- [`WnfInfoStateNameExist`](#wnfinfostatenameexist)
- [`WnfInfoSubscribersPresent`](#wnfinfosubscriberspresent)
- [`WnfPermanentStateName`](#wnfpermanentstatename)
- [`WnfPersistentStateName`](#wnfpersistentstatename)
- [`WnfTemporaryStateName`](#wnftemporarystatename)
- [`WnfWellKnownStateName`](#wnfwellknownstatename)
- [`WorkerFactoryAdjustThreadGoal`](#workerfactoryadjustthreadgoal)
- [`WorkerFactoryBasicInformation`](#workerfactorybasicinformation)
- [`WorkerFactoryBindingCount`](#workerfactorybindingcount)
- [`WorkerFactoryCallbackType`](#workerfactorycallbacktype)
- [`WorkerFactoryFlags`](#workerfactoryflags)
- [`WorkerFactoryIdleTimeout`](#workerfactoryidletimeout)
- [`WorkerFactoryPaused`](#workerfactorypaused)
- [`WorkerFactoryRetryTimeout`](#workerfactoryretrytimeout)
- [`WorkerFactoryStackInformation`](#workerfactorystackinformation)
- [`WorkerFactoryThreadBasePriority`](#workerfactorythreadbasepriority)
- [`WorkerFactoryThreadMaximum`](#workerfactorythreadmaximum)
- [`WorkerFactoryThreadMinimum`](#workerfactorythreadminimum)
- [`WorkerFactoryThreadSoftMaximum`](#workerfactorythreadsoftmaximum)
- [`WorkerFactoryTimeout`](#workerfactorytimeout)
- [`WorkerFactoryTimeoutWaiters`](#workerfactorytimeoutwaiters)

**Type Aliases**

- [`ALTERNATIVE_ARCHITECTURE_TYPE`](#alternative_architecture_type)
- [`ATOM_INFORMATION_CLASS`](#atom_information_class)
- [`EVENT_INFORMATION_CLASS`](#event_information_class)
- [`EVENT_TRACE_INFORMATION_CLASS`](#event_trace_information_class)
- [`FILTER_BOOT_OPTION_OPERATION`](#filter_boot_option_operation)
- [`HARDERROR_RESPONSE`](#harderror_response)
- [`HARDERROR_RESPONSE_OPTION`](#harderror_response_option)
- [`MUTANT_INFORMATION_CLASS`](#mutant_information_class)
- [`PATOM_BASIC_INFORMATION`](#patom_basic_information)
- [`PATOM_TABLE_INFORMATION`](#patom_table_information)
- [`PBOOT_ENTRY`](#pboot_entry)
- [`PBOOT_ENTRY_LIST`](#pboot_entry_list)
- [`PBOOT_OPTIONS`](#pboot_options)
- [`PCWNF_TYPE_ID`](#pcwnf_type_id)
- [`PEFI_DRIVER_ENTRY`](#pefi_driver_entry)
- [`PEFI_DRIVER_ENTRY_LIST`](#pefi_driver_entry_list)
- [`PENERGY_STATE_DURATION`](#penergy_state_duration)
- [`PEVENT_BASIC_INFORMATION`](#pevent_basic_information)
- [`PEVENT_TRACE_COVERAGE_SAMPLER_INFORMATION`](#pevent_trace_coverage_sampler_information)
- [`PEVENT_TRACE_EXECUTIVE_RESOURCE_INFORMATION`](#pevent_trace_executive_resource_information)
- [`PEVENT_TRACE_GROUPMASK_INFORMATION`](#pevent_trace_groupmask_information)
- [`PEVENT_TRACE_HEAP_TRACING_INFORMATION`](#pevent_trace_heap_tracing_information)
- [`PEVENT_TRACE_PERFORMANCE_INFORMATION`](#pevent_trace_performance_information)
- [`PEVENT_TRACE_PROFILE_ADD_INFORMATION`](#pevent_trace_profile_add_information)
- [`PEVENT_TRACE_PROFILE_COUNTER_INFORMATION`](#pevent_trace_profile_counter_information)
- [`PEVENT_TRACE_PROFILE_LIST_INFORMATION`](#pevent_trace_profile_list_information)
- [`PEVENT_TRACE_PROFILE_REMOVE_INFORMATION`](#pevent_trace_profile_remove_information)
- [`PEVENT_TRACE_SESSION_SECURITY_INFORMATION`](#pevent_trace_session_security_information)
- [`PEVENT_TRACE_SOFT_RESTART_INFORMATION`](#pevent_trace_soft_restart_information)
- [`PEVENT_TRACE_SPINLOCK_INFORMATION`](#pevent_trace_spinlock_information)
- [`PEVENT_TRACE_STACK_CACHING_INFORMATION`](#pevent_trace_stack_caching_information)
- [`PEVENT_TRACE_SYSTEM_EVENT_INFORMATION`](#pevent_trace_system_event_information)
- [`PEVENT_TRACE_TAG_FILTER_INFORMATION`](#pevent_trace_tag_filter_information)
- [`PEVENT_TRACE_TIME_PROFILE_INFORMATION`](#pevent_trace_time_profile_information)
- [`PEVENT_TRACE_VERSION_INFORMATION`](#pevent_trace_version_information)
- [`PFILE_PATH`](#pfile_path)
- [`PHV_DETAILS`](#phv_details)
- [`PKUSER_SHARED_DATA`](#pkuser_shared_data)
- [`PMEMORY_COMBINE_INFORMATION`](#pmemory_combine_information)
- [`PMEMORY_COMBINE_INFORMATION_EX`](#pmemory_combine_information_ex)
- [`PMEMORY_COMBINE_INFORMATION_EX2`](#pmemory_combine_information_ex2)
- [`PMEMORY_SCRUB_INFORMATION`](#pmemory_scrub_information)
- [`PMUTANT_BASIC_INFORMATION`](#pmutant_basic_information)
- [`PMUTANT_OWNER_INFORMATION`](#pmutant_owner_information)
- [`PPEBS_DS_SAVE_AREA`](#ppebs_ds_save_area)
- [`PPERFINFO_GROUPMASK`](#pperfinfo_groupmask)
- [`PPHYSICAL_CHANNEL_RUN`](#pphysical_channel_run)
- [`PPROCESSOR_PROFILE_CONTROL_AREA`](#pprocessor_profile_control_area)
- [`PPROCESS_DISK_COUNTERS`](#pprocess_disk_counters)
- [`PPROCESS_ENERGY_VALUES`](#pprocess_energy_values)
- [`PPROCESS_ENERGY_VALUES_EXTENSION`](#pprocess_energy_values_extension)
- [`PPROCESS_EXTENDED_ENERGY_VALUES`](#pprocess_extended_energy_values)
- [`PRTL_PROCESS_BACKTRACES`](#prtl_process_backtraces)
- [`PRTL_PROCESS_BACKTRACE_INFORMATION`](#prtl_process_backtrace_information)
- [`PRTL_PROCESS_LOCKS`](#prtl_process_locks)
- [`PRTL_PROCESS_LOCK_INFORMATION`](#prtl_process_lock_information)
- [`PSEMAPHORE_BASIC_INFORMATION`](#psemaphore_basic_information)
- [`PSYSDBG_BUS_DATA`](#psysdbg_bus_data)
- [`PSYSDBG_COMMAND`](#psysdbg_command)
- [`PSYSDBG_CONTROL_SPACE`](#psysdbg_control_space)
- [`PSYSDBG_IO_SPACE`](#psysdbg_io_space)
- [`PSYSDBG_LIVEDUMP_CONTROL`](#psysdbg_livedump_control)
- [`PSYSDBG_LIVEDUMP_CONTROL_ADDPAGES`](#psysdbg_livedump_control_addpages)
- [`PSYSDBG_LIVEDUMP_CONTROL_FLAGS`](#psysdbg_livedump_control_flags)
- [`PSYSDBG_MSR`](#psysdbg_msr)
- [`PSYSDBG_PHYSICAL`](#psysdbg_physical)
- [`PSYSDBG_TRIAGE_DUMP`](#psysdbg_triage_dump)
- [`PSYSDBG_VIRTUAL`](#psysdbg_virtual)
- [`PSYSTEM_ACPI_AUDIT_INFORMATION`](#psystem_acpi_audit_information)
- [`PSYSTEM_ACTIVITY_MODERATION_INFO`](#psystem_activity_moderation_info)
- [`PSYSTEM_ACTIVITY_MODERATION_USER_SETTINGS`](#psystem_activity_moderation_user_settings)
- [`PSYSTEM_BASICPROCESS_INFORMATION`](#psystem_basicprocess_information)
- [`PSYSTEM_BASIC_INFORMATION`](#psystem_basic_information)
- [`PSYSTEM_BASIC_PERFORMANCE_INFORMATION`](#psystem_basic_performance_information)
- [`PSYSTEM_BASIC_WORKING_SET_INFORMATION`](#psystem_basic_working_set_information)
- [`PSYSTEM_BIGPOOL_ENTRY`](#psystem_bigpool_entry)
- [`PSYSTEM_BIGPOOL_INFORMATION`](#psystem_bigpool_information)
- [`PSYSTEM_BOOT_ENVIRONMENT_INFORMATION`](#psystem_boot_environment_information)
- [`PSYSTEM_BOOT_GRAPHICS_INFORMATION`](#psystem_boot_graphics_information)
- [`PSYSTEM_BOOT_LOGO_INFORMATION`](#psystem_boot_logo_information)
- [`PSYSTEM_CALL_COUNT_INFORMATION`](#psystem_call_count_information)
- [`PSYSTEM_CALL_TIME_INFORMATION`](#psystem_call_time_information)
- [`PSYSTEM_CODEINTEGRITYPOLICY_INFORMATION`](#psystem_codeintegritypolicy_information)
- [`PSYSTEM_CODEINTEGRITYVERIFICATION_INFORMATION`](#psystem_codeintegrityverification_information)
- [`PSYSTEM_CODEINTEGRITY_CERTIFICATE_INFORMATION`](#psystem_codeintegrity_certificate_information)
- [`PSYSTEM_CODEINTEGRITY_INFORMATION`](#psystem_codeintegrity_information)
- [`PSYSTEM_CODEINTEGRITY_UNLOCK_INFORMATION`](#psystem_codeintegrity_unlock_information)
- [`PSYSTEM_CONSOLE_INFORMATION`](#psystem_console_information)
- [`PSYSTEM_CONTEXT_SWITCH_INFORMATION`](#psystem_context_switch_information)
- [`PSYSTEM_CPU_SET_TAG_INFORMATION`](#psystem_cpu_set_tag_information)
- [`PSYSTEM_DEVICE_DATA_INFORMATION`](#psystem_device_data_information)
- [`PSYSTEM_DEVICE_INFORMATION`](#psystem_device_information)
- [`PSYSTEM_DMA_GUARD_POLICY_INFORMATION`](#psystem_dma_guard_policy_information)
- [`PSYSTEM_DPC_BEHAVIOR_INFORMATION`](#psystem_dpc_behavior_information)
- [`PSYSTEM_ELAM_CERTIFICATE_INFORMATION`](#psystem_elam_certificate_information)
- [`PSYSTEM_ENCLAVE_LAUNCH_CONTROL_INFORMATION`](#psystem_enclave_launch_control_information)
- [`PSYSTEM_ENERGY_ESTIMATION_CONFIG_INFORMATION`](#psystem_energy_estimation_config_information)
- [`PSYSTEM_EXCEPTION_INFORMATION`](#psystem_exception_information)
- [`PSYSTEM_EXTENDED_THREAD_INFORMATION`](#psystem_extended_thread_information)
- [`PSYSTEM_FILECACHE_INFORMATION`](#psystem_filecache_information)
- [`PSYSTEM_FIRMWARE_TABLE_INFORMATION`](#psystem_firmware_table_information)
- [`PSYSTEM_FLAGS_INFORMATION`](#psystem_flags_information)
- [`PSYSTEM_FLUSH_INFORMATION`](#psystem_flush_information)
- [`PSYSTEM_HANDLE_INFORMATION`](#psystem_handle_information)
- [`PSYSTEM_HANDLE_INFORMATION_EX`](#psystem_handle_information_ex)
- [`PSYSTEM_HANDLE_TABLE_ENTRY_INFO`](#psystem_handle_table_entry_info)
- [`PSYSTEM_HANDLE_TABLE_ENTRY_INFO_EX`](#psystem_handle_table_entry_info_ex)
- [`PSYSTEM_HYPERVISOR_DETAIL_INFORMATION`](#psystem_hypervisor_detail_information)
- [`PSYSTEM_HYPERVISOR_PROCESSOR_COUNT_INFORMATION`](#psystem_hypervisor_processor_count_information)
- [`PSYSTEM_HYPERVISOR_SHARED_PAGE_INFORMATION`](#psystem_hypervisor_shared_page_information)
- [`PSYSTEM_IMAGE_FILE_EXECUTION_OPTIONS_INFORMATION`](#psystem_image_file_execution_options_information)
- [`PSYSTEM_INTERRUPT_CPU_SET_INFORMATION`](#psystem_interrupt_cpu_set_information)
- [`PSYSTEM_INTERRUPT_INFORMATION`](#psystem_interrupt_information)
- [`PSYSTEM_ISOLATED_USER_MODE_INFORMATION`](#psystem_isolated_user_mode_information)
- [`PSYSTEM_KERNEL_DEBUGGER_INFORMATION`](#psystem_kernel_debugger_information)
- [`PSYSTEM_KERNEL_DEBUGGER_INFORMATION_EX`](#psystem_kernel_debugger_information_ex)
- [`PSYSTEM_KERNEL_VA_SHADOW_INFORMATION`](#psystem_kernel_va_shadow_information)
- [`PSYSTEM_LEGACY_DRIVER_INFORMATION`](#psystem_legacy_driver_information)
- [`PSYSTEM_LOOKASIDE_INFORMATION`](#psystem_lookaside_information)
- [`PSYSTEM_LOW_PRIORITY_IO_INFORMATION`](#psystem_low_priority_io_information)
- [`PSYSTEM_MANUFACTURING_INFORMATION`](#psystem_manufacturing_information)
- [`PSYSTEM_MEMORY_CHANNEL_INFORMATION`](#psystem_memory_channel_information)
- [`PSYSTEM_MEMORY_LIST_INFORMATION`](#psystem_memory_list_information)
- [`PSYSTEM_MEMORY_TOPOLOGY_INFORMATION`](#psystem_memory_topology_information)
- [`PSYSTEM_MEMORY_USAGE_INFORMATION`](#psystem_memory_usage_information)
- [`PSYSTEM_OBJECTTYPE_INFORMATION`](#psystem_objecttype_information)
- [`PSYSTEM_OBJECT_INFORMATION`](#psystem_object_information)
- [`PSYSTEM_PAGEFILE_INFORMATION`](#psystem_pagefile_information)
- [`PSYSTEM_PAGEFILE_INFORMATION_EX`](#psystem_pagefile_information_ex)
- [`PSYSTEM_PERFORMANCE_INFORMATION`](#psystem_performance_information)
- [`PSYSTEM_PHYSICAL_MEMORY_INFORMATION`](#psystem_physical_memory_information)
- [`PSYSTEM_PLATFORM_BINARY_INFORMATION`](#psystem_platform_binary_information)
- [`PSYSTEM_POOLTAG`](#psystem_pooltag)
- [`PSYSTEM_POOLTAG_INFORMATION`](#psystem_pooltag_information)
- [`PSYSTEM_POOL_ENTRY`](#psystem_pool_entry)
- [`PSYSTEM_POOL_INFORMATION`](#psystem_pool_information)
- [`PSYSTEM_PORTABLE_WORKSPACE_EFI_LAUNCHER_INFORMATION`](#psystem_portable_workspace_efi_launcher_information)
- [`PSYSTEM_PROCESSOR_CYCLE_STATS_INFORMATION`](#psystem_processor_cycle_stats_information)
- [`PSYSTEM_PROCESSOR_FEATURES_INFORMATION`](#psystem_processor_features_information)
- [`PSYSTEM_PROCESSOR_IDLE_CYCLE_TIME_INFORMATION`](#psystem_processor_idle_cycle_time_information)
- [`PSYSTEM_PROCESSOR_IDLE_INFORMATION`](#psystem_processor_idle_information)
- [`PSYSTEM_PROCESSOR_INFORMATION`](#psystem_processor_information)
- [`PSYSTEM_PROCESSOR_PERFORMANCE_DISTRIBUTION`](#psystem_processor_performance_distribution)
- [`PSYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT`](#psystem_processor_performance_hitcount)
- [`PSYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT_WIN8`](#psystem_processor_performance_hitcount_win8)
- [`PSYSTEM_PROCESSOR_PERFORMANCE_INFORMATION`](#psystem_processor_performance_information)
- [`PSYSTEM_PROCESSOR_PERFORMANCE_INFORMATION_EX`](#psystem_processor_performance_information_ex)
- [`PSYSTEM_PROCESSOR_PERFORMANCE_STATE_DISTRIBUTION`](#psystem_processor_performance_state_distribution)
- [`PSYSTEM_PROCESSOR_POWER_INFORMATION`](#psystem_processor_power_information)
- [`PSYSTEM_PROCESSOR_PROFILE_CONTROL_AREA`](#psystem_processor_profile_control_area)
- [`PSYSTEM_PROCESS_ID_INFORMATION`](#psystem_process_id_information)
- [`PSYSTEM_PROCESS_INFORMATION`](#psystem_process_information)
- [`PSYSTEM_PROCESS_INFORMATION_EXTENSION`](#psystem_process_information_extension)
- [`PSYSTEM_QUERY_PERFORMANCE_COUNTER_INFORMATION`](#psystem_query_performance_counter_information)
- [`PSYSTEM_QUERY_TIME_ADJUST_INFORMATION`](#psystem_query_time_adjust_information)
- [`PSYSTEM_QUERY_TIME_ADJUST_INFORMATION_PRECISE`](#psystem_query_time_adjust_information_precise)
- [`PSYSTEM_RANGE_START_INFORMATION`](#psystem_range_start_information)
- [`PSYSTEM_REF_TRACE_INFORMATION`](#psystem_ref_trace_information)
- [`PSYSTEM_REGISTRY_APPEND_STRING_PARAMETERS`](#psystem_registry_append_string_parameters)
- [`PSYSTEM_REGISTRY_QUOTA_INFORMATION`](#psystem_registry_quota_information)
- [`PSYSTEM_ROOT_SILO_INFORMATION`](#psystem_root_silo_information)
- [`PSYSTEM_SECUREBOOT_INFORMATION`](#psystem_secureboot_information)
- [`PSYSTEM_SECUREBOOT_PLATFORM_MANIFEST_INFORMATION`](#psystem_secureboot_platform_manifest_information)
- [`PSYSTEM_SECUREBOOT_POLICY_FULL_INFORMATION`](#psystem_secureboot_policy_full_information)
- [`PSYSTEM_SECUREBOOT_POLICY_INFORMATION`](#psystem_secureboot_policy_information)
- [`PSYSTEM_SECURE_KERNEL_HYPERGUARD_PROFILE_INFORMATION`](#psystem_secure_kernel_hyperguard_profile_information)
- [`PSYSTEM_SESSION_MAPPED_VIEW_INFORMATION`](#psystem_session_mapped_view_information)
- [`PSYSTEM_SESSION_POOLTAG_INFORMATION`](#psystem_session_pooltag_information)
- [`PSYSTEM_SESSION_PROCESS_INFORMATION`](#psystem_session_process_information)
- [`PSYSTEM_SET_TIME_ADJUST_INFORMATION`](#psystem_set_time_adjust_information)
- [`PSYSTEM_SET_TIME_ADJUST_INFORMATION_PRECISE`](#psystem_set_time_adjust_information_precise)
- [`PSYSTEM_SHADOW_STACK_INFORMATION`](#psystem_shadow_stack_information)
- [`PSYSTEM_SINGLE_MODULE_INFORMATION`](#psystem_single_module_information)
- [`PSYSTEM_SPECULATION_CONTROL_INFORMATION`](#psystem_speculation_control_information)
- [`PSYSTEM_SYSTEM_DISK_INFORMATION`](#psystem_system_disk_information)
- [`PSYSTEM_SYSTEM_PARTITION_INFORMATION`](#psystem_system_partition_information)
- [`PSYSTEM_THREAD_CID_PRIORITY_INFORMATION`](#psystem_thread_cid_priority_information)
- [`PSYSTEM_THREAD_INFORMATION`](#psystem_thread_information)
- [`PSYSTEM_TIMEOFDAY_INFORMATION`](#psystem_timeofday_information)
- [`PSYSTEM_TPM_INFORMATION`](#psystem_tpm_information)
- [`PSYSTEM_VA_LIST_INFORMATION`](#psystem_va_list_information)
- [`PSYSTEM_VA_TYPE`](#psystem_va_type)
- [`PSYSTEM_VERIFIER_COUNTERS_INFORMATION`](#psystem_verifier_counters_information)
- [`PSYSTEM_VERIFIER_INFORMATION`](#psystem_verifier_information)
- [`PSYSTEM_VERIFIER_INFORMATION_EX`](#psystem_verifier_information_ex)
- [`PSYSTEM_VHD_BOOT_INFORMATION`](#psystem_vhd_boot_information)
- [`PSYSTEM_VSM_PROTECTION_INFORMATION`](#psystem_vsm_protection_information)
- [`PSYSTEM_WORKLOAD_ALLOWED_CPU_SET_INFORMATION`](#psystem_workload_allowed_cpu_set_information)
- [`PSYSTEM_WRITE_CONSTRAINT_INFORMATION`](#psystem_write_constraint_information)
- [`PT2_CANCEL_PARAMETERS`](#pt2_cancel_parameters)
- [`PT2_SET_PARAMETERS`](#pt2_set_parameters)
- [`PTIMELINE_BITMAP`](#ptimeline_bitmap)
- [`PTIMER_APC_ROUTINE`](#ptimer_apc_routine)
- [`PTIMER_BASIC_INFORMATION`](#ptimer_basic_information)
- [`PTIMER_SET_COALESCABLE_TIMER_INFO`](#ptimer_set_coalescable_timer_info)
- [`PTPM_BOOT_ENTROPY_NT_RESULT`](#ptpm_boot_entropy_nt_result)
- [`PWNF_CHANGE_STAMP`](#pwnf_change_stamp)
- [`PWNF_DELIVERY_DESCRIPTOR`](#pwnf_delivery_descriptor)
- [`PWNF_TYPE_ID`](#pwnf_type_id)
- [`PWORKERFACTORYINFOCLASS`](#pworkerfactoryinfoclass)
- [`PWORKER_FACTORY_BASIC_INFORMATION`](#pworker_factory_basic_information)
- [`SEMAPHORE_INFORMATION_CLASS`](#semaphore_information_class)
- [`SHUTDOWN_ACTION`](#shutdown_action)
- [`SYSDBG_COMMAND`](#sysdbg_command)
- [`SYSTEM_ACTIVITY_MODERATION_APP_TYPE`](#system_activity_moderation_app_type)
- [`SYSTEM_ACTIVITY_MODERATION_STATE`](#system_activity_moderation_state)
- [`SYSTEM_FIRMWARE_TABLE_ACTION`](#system_firmware_table_action)
- [`SYSTEM_INFORMATION_CLASS`](#system_information_class)
- [`SYSTEM_MEMORY_LIST_COMMAND`](#system_memory_list_command)
- [`SYSTEM_PIXEL_FORMAT`](#system_pixel_format)
- [`SYSTEM_PROCESS_CLASSIFICATION`](#system_process_classification)
- [`SYSTEM_VA_TYPE`](#system_va_type)
- [`TIMER_INFORMATION_CLASS`](#timer_information_class)
- [`TIMER_SET_INFORMATION_CLASS`](#timer_set_information_class)
- [`TPM_BOOT_ENTROPY_RESULT_CODE`](#tpm_boot_entropy_result_code)
- [`WNF_CHANGE_STAMP`](#wnf_change_stamp)
- [`WNF_DATA_SCOPE`](#wnf_data_scope)
- [`WNF_STATE_NAME_INFORMATION`](#wnf_state_name_information)
- [`WNF_STATE_NAME_LIFETIME`](#wnf_state_name_lifetime)
- [`WORKERFACTORYINFOCLASS`](#workerfactoryinfoclass)

---

## ntapi::ntexapi::ALTERNATIVE_ARCHITECTURE_TYPE

*Type Alias*: `u32`



## ntapi::ntexapi::ATOM_BASIC_INFORMATION

*Struct*

**Fields:**
- `UsageCount: winapi::shared::ntdef::USHORT`
- `Flags: winapi::shared::ntdef::USHORT`
- `NameLength: winapi::shared::ntdef::USHORT`
- `Name: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ATOM_BASIC_INFORMATION`



## ntapi::ntexapi::ATOM_FLAG_GLOBAL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::ATOM_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntexapi::ATOM_TABLE_INFORMATION

*Struct*

**Fields:**
- `NumberOfAtoms: winapi::shared::ntdef::ULONG`
- `Atoms: [crate::ntapi_base::RTL_ATOM; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ATOM_TABLE_INFORMATION`



## ntapi::ntexapi::AtomBasicInformation

*Constant*: `ATOM_INFORMATION_CLASS`



## ntapi::ntexapi::AtomTableInformation

*Constant*: `ATOM_INFORMATION_CLASS`



## ntapi::ntexapi::BOOT_ENTRY

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Length: winapi::shared::ntdef::ULONG`
- `Id: winapi::shared::ntdef::ULONG`
- `Attributes: winapi::shared::ntdef::ULONG`
- `FriendlyNameOffset: winapi::shared::ntdef::ULONG`
- `BootFilePathOffset: winapi::shared::ntdef::ULONG`
- `OsOptionsLength: winapi::shared::ntdef::ULONG`
- `OsOptions: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> BOOT_ENTRY`



## ntapi::ntexapi::BOOT_ENTRY_LIST

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `BootEntry: BOOT_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> BOOT_ENTRY_LIST`



## ntapi::ntexapi::BOOT_OPTIONS

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Length: winapi::shared::ntdef::ULONG`
- `Timeout: winapi::shared::ntdef::ULONG`
- `CurrentBootEntryId: winapi::shared::ntdef::ULONG`
- `NextBootEntryId: winapi::shared::ntdef::ULONG`
- `HeadlessRedirection: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> BOOT_OPTIONS`



## ntapi::ntexapi::EFI_DRIVER_ENTRY

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Length: winapi::shared::ntdef::ULONG`
- `Id: winapi::shared::ntdef::ULONG`
- `FriendlyNameOffset: winapi::shared::ntdef::ULONG`
- `DriverFilePathOffset: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EFI_DRIVER_ENTRY`



## ntapi::ntexapi::EFI_DRIVER_ENTRY_LIST

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `DriverEntry: EFI_DRIVER_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EFI_DRIVER_ENTRY_LIST`



## ntapi::ntexapi::ENERGY_STATE_DURATION

*Union*

**Fields:**
- `u: ENERGY_STATE_DURATION_u`
- `BitFields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn Duration(self: &Self) -> ULONG`
- `fn set_Duration(self: & mut Self, val: ULONG)`
- `fn IsInState(self: &Self) -> ULONG`
- `fn set_IsInState(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ENERGY_STATE_DURATION`



## ntapi::ntexapi::ENERGY_STATE_DURATION_u

*Union*

**Fields:**
- `Value: winapi::shared::ntdef::ULONGLONG`
- `LastChangeTime: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ENERGY_STATE_DURATION_u`



## ntapi::ntexapi::EVENT_BASIC_INFORMATION

*Struct*

**Fields:**
- `EventType: winapi::shared::ntdef::EVENT_TYPE`
- `EventState: winapi::shared::ntdef::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_BASIC_INFORMATION`



## ntapi::ntexapi::EVENT_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntexapi::EVENT_PAIR_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntexapi::EVENT_QUERY_STATE

*Constant*: `u32`



## ntapi::ntexapi::EVENT_TRACE_COVERAGE_SAMPLER_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `CoverageSamplerInformationClass: winapi::shared::ntdef::BOOLEAN`
- `MajorVersion: winapi::shared::ntdef::UCHAR`
- `MinorVersion: winapi::shared::ntdef::UCHAR`
- `Reserved: winapi::shared::ntdef::UCHAR`
- `SamplerHandle: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_COVERAGE_SAMPLER_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_EXECUTIVE_RESOURCE_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `ReleaseSamplingRate: winapi::shared::ntdef::ULONG`
- `ContentionSamplingRate: winapi::shared::ntdef::ULONG`
- `NumberOfExcessiveTimeouts: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_EXECUTIVE_RESOURCE_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_GROUPMASK_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `TraceHandle: winapi::shared::ntdef::HANDLE`
- `EventTraceGroupMasks: PERFINFO_GROUPMASK`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_GROUPMASK_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_HEAP_TRACING_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `ProcessId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEAP_TRACING_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntexapi::EVENT_TRACE_PERFORMANCE_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `LogfileBytesWritten: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PERFORMANCE_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_PROFILE_ADD_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `PerfEvtEventSelect: winapi::shared::ntdef::BOOLEAN`
- `PerfEvtUnitSelect: winapi::shared::ntdef::BOOLEAN`
- `PerfEvtType: winapi::shared::ntdef::ULONG`
- `CpuInfoHierarchy: [winapi::shared::ntdef::ULONG; 3]`
- `InitialInterval: winapi::shared::ntdef::ULONG`
- `AllowsHalt: winapi::shared::ntdef::BOOLEAN`
- `Persist: winapi::shared::ntdef::BOOLEAN`
- `ProfileSourceDescription: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROFILE_ADD_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_PROFILE_COUNTER_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `TraceHandle: winapi::shared::ntdef::HANDLE`
- `ProfileSource: [winapi::shared::ntdef::ULONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROFILE_COUNTER_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_PROFILE_LIST_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `Spare: winapi::shared::ntdef::ULONG`
- `Profile: [*mut winapi::shared::evntrace::PROFILE_SOURCE_INFO; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROFILE_LIST_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_PROFILE_REMOVE_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `ProfileSource: crate::ntkeapi::KPROFILE_SOURCE`
- `CpuInfoHierarchy: [winapi::shared::ntdef::ULONG; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROFILE_REMOVE_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_SESSION_SECURITY_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `SecurityInformation: winapi::shared::ntdef::ULONG`
- `TraceHandle: winapi::shared::ntdef::HANDLE`
- `SecurityDescriptor: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_SESSION_SECURITY_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_SOFT_RESTART_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `TraceHandle: winapi::shared::ntdef::HANDLE`
- `PersistTraceBuffers: winapi::shared::ntdef::BOOLEAN`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_SOFT_RESTART_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_SPINLOCK_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `SpinLockSpinThreshold: winapi::shared::ntdef::ULONG`
- `SpinLockAcquireSampleRate: winapi::shared::ntdef::ULONG`
- `SpinLockContentionSampleRate: winapi::shared::ntdef::ULONG`
- `SpinLockHoldThreshold: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_SPINLOCK_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_STACK_CACHING_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `TraceHandle: winapi::shared::ntdef::HANDLE`
- `Enabled: winapi::shared::ntdef::BOOLEAN`
- `Reserved: [winapi::shared::ntdef::UCHAR; 3]`
- `CacheSize: winapi::shared::ntdef::ULONG`
- `BucketCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_STACK_CACHING_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_SYSTEM_EVENT_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `TraceHandle: winapi::shared::ntdef::HANDLE`
- `HookId: [winapi::shared::ntdef::ULONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_SYSTEM_EVENT_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_TAG_FILTER_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `TraceHandle: winapi::shared::ntdef::HANDLE`
- `Filter: [winapi::shared::ntdef::ULONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_TAG_FILTER_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_TIME_PROFILE_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `ProfileInterval: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_TIME_PROFILE_INFORMATION`



## ntapi::ntexapi::EVENT_TRACE_VERSION_INFORMATION

*Struct*

**Fields:**
- `EventTraceInformationClass: EVENT_TRACE_INFORMATION_CLASS`
- `EventTraceKernelVersion: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_VERSION_INFORMATION`



## ntapi::ntexapi::EndAlternatives

*Constant*: `ALTERNATIVE_ARCHITECTURE_TYPE`



## ntapi::ntexapi::EventBasicInformation

*Constant*: `EVENT_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceCoverageSamplerInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceExecutiveResourceInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceGroupMaskInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceHeapSummaryTracingInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceHeapTracingInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceKernelVersionInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceLastBranchConfigurationInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceLastBranchEventListInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceObjectTypeFilterInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTracePebsTracingInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTracePerformanceInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTracePoolTagFilterInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceProcessorTraceConfigurationInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceProcessorTraceEventListInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceProfileConfigInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceProfileCounterListInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceProfileEventListInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceProfileSourceAddInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceProfileSourceListInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceProfileSourceRemoveInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceSessionSecurityInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceSoftRestartInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceSpinlockInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceStackCachingInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceStackTracingInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::EventTraceTimeProfileInformation

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::FILE_PATH

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Length: winapi::shared::ntdef::ULONG`
- `Type: winapi::shared::ntdef::ULONG`
- `FilePath: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PATH`



## ntapi::ntexapi::FILTER_BOOT_OPTION_OPERATION

*Type Alias*: `u32`



## ntapi::ntexapi::FLG_APPLICATION_VERIFIER

*Constant*: `u32`



## ntapi::ntexapi::FLG_BOOTONLY_VALID_BITS

*Constant*: `u32`



## ntapi::ntexapi::FLG_CRITSEC_EVENT_CREATION

*Constant*: `u32`



## ntapi::ntexapi::FLG_DEBUG_INITIAL_COMMAND

*Constant*: `u32`



## ntapi::ntexapi::FLG_DEBUG_INITIAL_COMMAND_EX

*Constant*: `u32`



## ntapi::ntexapi::FLG_DISABLE_DBGPRINT

*Constant*: `u32`



## ntapi::ntexapi::FLG_DISABLE_PAGE_KERNEL_STACKS

*Constant*: `u32`



## ntapi::ntexapi::FLG_DISABLE_PROTDLLS

*Constant*: `u32`



## ntapi::ntexapi::FLG_DISABLE_STACK_EXTENSION

*Constant*: `u32`



## ntapi::ntexapi::FLG_ENABLE_CLOSE_EXCEPTIONS

*Constant*: `u32`



## ntapi::ntexapi::FLG_ENABLE_CSRDEBUG

*Constant*: `u32`



## ntapi::ntexapi::FLG_ENABLE_EXCEPTION_LOGGING

*Constant*: `u32`



## ntapi::ntexapi::FLG_ENABLE_HANDLE_EXCEPTIONS

*Constant*: `u32`



## ntapi::ntexapi::FLG_ENABLE_HANDLE_TYPE_TAGGING

*Constant*: `u32`



## ntapi::ntexapi::FLG_ENABLE_KDEBUG_SYMBOL_LOAD

*Constant*: `u32`



## ntapi::ntexapi::FLG_ENABLE_SYSTEM_CRIT_BREAKS

*Constant*: `u32`



## ntapi::ntexapi::FLG_HEAP_DISABLE_COALESCING

*Constant*: `u32`



## ntapi::ntexapi::FLG_HEAP_ENABLE_FREE_CHECK

*Constant*: `u32`



## ntapi::ntexapi::FLG_HEAP_ENABLE_TAGGING

*Constant*: `u32`



## ntapi::ntexapi::FLG_HEAP_ENABLE_TAG_BY_DLL

*Constant*: `u32`



## ntapi::ntexapi::FLG_HEAP_ENABLE_TAIL_CHECK

*Constant*: `u32`



## ntapi::ntexapi::FLG_HEAP_PAGE_ALLOCS

*Constant*: `u32`



## ntapi::ntexapi::FLG_HEAP_VALIDATE_ALL

*Constant*: `u32`



## ntapi::ntexapi::FLG_HEAP_VALIDATE_PARAMETERS

*Constant*: `u32`



## ntapi::ntexapi::FLG_KERNELMODE_VALID_BITS

*Constant*: `u32`



## ntapi::ntexapi::FLG_KERNEL_STACK_TRACE_DB

*Constant*: `u32`



## ntapi::ntexapi::FLG_LDR_TOP_DOWN

*Constant*: `u32`



## ntapi::ntexapi::FLG_MAINTAIN_OBJECT_TYPELIST

*Constant*: `u32`



## ntapi::ntexapi::FLG_POOL_ENABLE_TAGGING

*Constant*: `u32`



## ntapi::ntexapi::FLG_SHOW_LDR_SNAPS

*Constant*: `u32`



## ntapi::ntexapi::FLG_STOP_ON_EXCEPTION

*Constant*: `u32`



## ntapi::ntexapi::FLG_STOP_ON_HUNG_GUI

*Constant*: `u32`



## ntapi::ntexapi::FLG_USERMODE_VALID_BITS

*Constant*: `u32`



## ntapi::ntexapi::FLG_USER_STACK_TRACE_DB

*Constant*: `u32`



## ntapi::ntexapi::FLG_VALID_BITS

*Constant*: `u32`



## ntapi::ntexapi::FilterBootOptionOperationDeleteElement

*Constant*: `FILTER_BOOT_OPTION_OPERATION`



## ntapi::ntexapi::FilterBootOptionOperationMax

*Constant*: `FILTER_BOOT_OPTION_OPERATION`



## ntapi::ntexapi::FilterBootOptionOperationOpenSystemStore

*Constant*: `FILTER_BOOT_OPTION_OPERATION`



## ntapi::ntexapi::FilterBootOptionOperationSetElement

*Constant*: `FILTER_BOOT_OPTION_OPERATION`



## ntapi::ntexapi::HARDERROR_OVERRIDE_ERRORMODE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::HARDERROR_RESPONSE

*Type Alias*: `u32`



## ntapi::ntexapi::HARDERROR_RESPONSE_OPTION

*Type Alias*: `u32`



## ntapi::ntexapi::HV_DETAILS

*Struct*

**Fields:**
- `Data: [winapi::shared::ntdef::ULONG; 4]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> HV_DETAILS`



## ntapi::ntexapi::KEYEDEVENT_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntexapi::KEYEDEVENT_WAIT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::KEYEDEVENT_WAKE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::KUSER_SHARED_DATA

*Struct*

**Fields:**
- `TickCountLowDeprecated: winapi::shared::ntdef::ULONG`
- `TickCountMultiplier: winapi::shared::ntdef::ULONG`
- `InterruptTime: crate::ntapi_base::KSYSTEM_TIME`
- `SystemTime: crate::ntapi_base::KSYSTEM_TIME`
- `TimeZoneBias: crate::ntapi_base::KSYSTEM_TIME`
- `ImageNumberLow: winapi::shared::ntdef::USHORT`
- `ImageNumberHigh: winapi::shared::ntdef::USHORT`
- `NtSystemRoot: [winapi::shared::ntdef::WCHAR; 260]`
- `MaxStackTraceDepth: winapi::shared::ntdef::ULONG`
- `CryptoExponent: winapi::shared::ntdef::ULONG`
- `TimeZoneId: winapi::shared::ntdef::ULONG`
- `LargePageMinimum: winapi::shared::ntdef::ULONG`
- `AitSamplingValue: winapi::shared::ntdef::ULONG`
- `AppCompatFlag: winapi::shared::ntdef::ULONG`
- `RNGSeedVersion: winapi::shared::ntdef::ULONGLONG`
- `GlobalValidationRunlevel: winapi::shared::ntdef::ULONG`
- `TimeZoneBiasStamp: winapi::shared::ntdef::LONG`
- `NtBuildNumber: winapi::shared::ntdef::ULONG`
- `NtProductType: winapi::shared::ntdef::NT_PRODUCT_TYPE`
- `ProductTypeIsValid: winapi::shared::ntdef::BOOLEAN`
- `Reserved0: [winapi::shared::ntdef::UCHAR; 1]`
- `NativeProcessorArchitecture: winapi::shared::ntdef::USHORT`
- `NtMajorVersion: winapi::shared::ntdef::ULONG`
- `NtMinorVersion: winapi::shared::ntdef::ULONG`
- `ProcessorFeatures: [winapi::shared::ntdef::BOOLEAN; 64]`
- `Reserved1: winapi::shared::ntdef::ULONG`
- `Reserved3: winapi::shared::ntdef::ULONG`
- `TimeSlip: winapi::shared::ntdef::ULONG`
- `AlternativeArchitecture: ALTERNATIVE_ARCHITECTURE_TYPE`
- `BootId: winapi::shared::ntdef::ULONG`
- `SystemExpirationDate: winapi::shared::ntdef::LARGE_INTEGER`
- `SuiteMask: winapi::shared::ntdef::ULONG`
- `KdDebuggerEnabled: winapi::shared::ntdef::BOOLEAN`
- `MitigationPolicies: winapi::shared::ntdef::UCHAR`
- `Reserved6: [winapi::shared::ntdef::UCHAR; 2]`
- `ActiveConsoleId: winapi::shared::ntdef::ULONG`
- `DismountCount: winapi::shared::ntdef::ULONG`
- `ComPlusPackage: winapi::shared::ntdef::ULONG`
- `LastSystemRITEventTickCount: winapi::shared::ntdef::ULONG`
- `NumberOfPhysicalPages: winapi::shared::ntdef::ULONG`
- `SafeBootMode: winapi::shared::ntdef::BOOLEAN`
- `VirtualizationFlags: winapi::shared::ntdef::UCHAR`
- `Reserved12: [winapi::shared::ntdef::UCHAR; 2]`
- `SharedDataFlags: winapi::shared::ntdef::ULONG`
- `DataFlagsPad: [winapi::shared::ntdef::ULONG; 1]`
- `TestRetInstruction: winapi::shared::ntdef::ULONGLONG`
- `QpcFrequency: winapi::shared::ntdef::LONGLONG`
- `SystemCall: winapi::shared::ntdef::ULONG`
- `SystemCallPad0: winapi::shared::ntdef::ULONG`
- `SystemCallPad: [winapi::shared::ntdef::ULONGLONG; 2]`
- `u: KUSER_SHARED_DATA_u`
- `Cookie: winapi::shared::ntdef::ULONG`
- `CookiePad: [winapi::shared::ntdef::ULONG; 1]`
- `ConsoleSessionForegroundProcessId: winapi::shared::ntdef::LONGLONG`
- `TimeUpdateLock: winapi::shared::ntdef::ULONGLONG`
- `BaselineSystemTimeQpc: winapi::shared::ntdef::ULONGLONG`
- `BaselineInterruptTimeQpc: winapi::shared::ntdef::ULONGLONG`
- `QpcSystemTimeIncrement: winapi::shared::ntdef::ULONGLONG`
- `QpcInterruptTimeIncrement: winapi::shared::ntdef::ULONGLONG`
- `QpcSystemTimeIncrementShift: winapi::shared::ntdef::UCHAR`
- `QpcInterruptTimeIncrementShift: winapi::shared::ntdef::UCHAR`
- `UnparkedProcessorCount: winapi::shared::ntdef::USHORT`
- `EnclaveFeatureMask: [winapi::shared::ntdef::ULONG; 4]`
- `TelemetryCoverageRound: winapi::shared::ntdef::ULONG`
- `UserModeGlobalLogger: [winapi::shared::ntdef::USHORT; 16]`
- `ImageFileExecutionOptions: winapi::shared::ntdef::ULONG`
- `LangGenerationCount: winapi::shared::ntdef::ULONG`
- `Reserved4: winapi::shared::ntdef::ULONGLONG`
- `InterruptTimeBias: winapi::shared::basetsd::ULONG64`
- `QpcBias: winapi::shared::basetsd::ULONG64`
- `ActiveProcessorCount: winapi::shared::ntdef::ULONG`
- `ActiveGroupCount: winapi::shared::ntdef::UCHAR`
- `Reserved9: winapi::shared::ntdef::UCHAR`
- `QpcData: winapi::shared::ntdef::UCHAR`
- `TimeZoneBiasEffectiveStart: winapi::shared::ntdef::LARGE_INTEGER`
- `TimeZoneBiasEffectiveEnd: winapi::shared::ntdef::LARGE_INTEGER`
- `XState: winapi::um::winnt::XSTATE_CONFIGURATION`

**Methods:**

- `fn QpcBypassEnabled(self: &Self) -> UCHAR`
- `fn set_QpcBypassEnabled(self: & mut Self, val: UCHAR)`
- `fn QpcShift(self: &Self) -> UCHAR`
- `fn set_QpcShift(self: & mut Self, val: UCHAR)`
- `fn DbgErrorPortPresent(self: &Self) -> ULONG`
- `fn set_DbgErrorPortPresent(self: & mut Self, val: ULONG)`
- `fn DbgElevationEnabled(self: &Self) -> ULONG`
- `fn set_DbgElevationEnabled(self: & mut Self, val: ULONG)`
- `fn DbgVirtEnabled(self: &Self) -> ULONG`
- `fn set_DbgVirtEnabled(self: & mut Self, val: ULONG)`
- `fn DbgInstallerDetectEnabled(self: &Self) -> ULONG`
- `fn set_DbgInstallerDetectEnabled(self: & mut Self, val: ULONG)`
- `fn DbgLkgEnabled(self: &Self) -> ULONG`
- `fn set_DbgLkgEnabled(self: & mut Self, val: ULONG)`
- `fn DbgDynProcessorEnabled(self: &Self) -> ULONG`
- `fn set_DbgDynProcessorEnabled(self: & mut Self, val: ULONG)`
- `fn DbgConsoleBrokerEnabled(self: &Self) -> ULONG`
- `fn set_DbgConsoleBrokerEnabled(self: & mut Self, val: ULONG)`
- `fn DbgSecureBootEnabled(self: &Self) -> ULONG`
- `fn set_DbgSecureBootEnabled(self: & mut Self, val: ULONG)`
- `fn DbgMultiSessionSku(self: &Self) -> ULONG`
- `fn set_DbgMultiSessionSku(self: & mut Self, val: ULONG)`
- `fn DbgMultiUsersInSessionSku(self: &Self) -> ULONG`
- `fn set_DbgMultiUsersInSessionSku(self: & mut Self, val: ULONG)`
- `fn DbgStateSeparationEnabled(self: &Self) -> ULONG`
- `fn set_DbgStateSeparationEnabled(self: & mut Self, val: ULONG)`
- `fn SpareBits(self: &Self) -> ULONG`
- `fn set_SpareBits(self: & mut Self, val: ULONG)`
- `fn NXSupportPolicy(self: &Self) -> UCHAR`
- `fn set_NXSupportPolicy(self: & mut Self, val: UCHAR)`
- `fn SEHValidationPolicy(self: &Self) -> UCHAR`
- `fn set_SEHValidationPolicy(self: & mut Self, val: UCHAR)`
- `fn CurDirDevicesSkippedForDlls(self: &Self) -> UCHAR`
- `fn set_CurDirDevicesSkippedForDlls(self: & mut Self, val: UCHAR)`
- `fn Reserved(self: &Self) -> UCHAR`
- `fn set_Reserved(self: & mut Self, val: UCHAR)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KUSER_SHARED_DATA`



## ntapi::ntexapi::KUSER_SHARED_DATA_u

*Union*

**Fields:**
- `TickCount: crate::ntapi_base::KSYSTEM_TIME`
- `TickCountQuad: winapi::shared::basetsd::ULONG64`
- `ReservedTickCountOverlay: [winapi::shared::ntdef::ULONG; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KUSER_SHARED_DATA_u`



## ntapi::ntexapi::MAX_WOW64_SHARED_ENTRIES

*Constant*: `u32`



## ntapi::ntexapi::MEMORY_COMBINE_FLAGS_COMMON_PAGES_ONLY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::MEMORY_COMBINE_INFORMATION

*Struct*

**Fields:**
- `Handle: winapi::shared::ntdef::HANDLE`
- `PagesCombined: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_COMBINE_INFORMATION`



## ntapi::ntexapi::MEMORY_COMBINE_INFORMATION_EX

*Struct*

**Fields:**
- `Handle: winapi::shared::ntdef::HANDLE`
- `PagesCombined: winapi::shared::basetsd::ULONG_PTR`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_COMBINE_INFORMATION_EX`



## ntapi::ntexapi::MEMORY_COMBINE_INFORMATION_EX2

*Struct*

**Fields:**
- `Handle: winapi::shared::ntdef::HANDLE`
- `PagesCombined: winapi::shared::basetsd::ULONG_PTR`
- `Flags: winapi::shared::ntdef::ULONG`
- `ProcessHandle: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_COMBINE_INFORMATION_EX2`



## ntapi::ntexapi::MEMORY_SCRUB_INFORMATION

*Struct*

**Fields:**
- `Handle: winapi::shared::ntdef::HANDLE`
- `PagesScrubbed: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_SCRUB_INFORMATION`



## ntapi::ntexapi::MM_WORKING_SET_MAX_HARD_DISABLE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::MM_WORKING_SET_MAX_HARD_ENABLE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::MM_WORKING_SET_MIN_HARD_DISABLE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::MM_WORKING_SET_MIN_HARD_ENABLE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::MUTANT_BASIC_INFORMATION

*Struct*

**Fields:**
- `CurrentCount: winapi::shared::ntdef::LONG`
- `OwnedByCaller: winapi::shared::ntdef::BOOLEAN`
- `AbandonedState: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MUTANT_BASIC_INFORMATION`



## ntapi::ntexapi::MUTANT_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntexapi::MUTANT_OWNER_INFORMATION

*Struct*

**Fields:**
- `ClientId: crate::ntapi_base::CLIENT_ID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MUTANT_OWNER_INFORMATION`



## ntapi::ntexapi::MaxEventTraceInfoClass

*Constant*: `EVENT_TRACE_INFORMATION_CLASS`



## ntapi::ntexapi::MaxSystemActivityModerationAppType

*Constant*: `SYSTEM_ACTIVITY_MODERATION_APP_TYPE`



## ntapi::ntexapi::MaxSystemActivityModerationState

*Constant*: `SYSTEM_ACTIVITY_MODERATION_STATE`



## ntapi::ntexapi::MaxTimerInfoClass

*Constant*: `TIMER_SET_INFORMATION_CLASS`



## ntapi::ntexapi::MaxWorkerFactoryInfoClass

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::MemoryCaptureAccessedBits

*Constant*: `SYSTEM_MEMORY_LIST_COMMAND`



## ntapi::ntexapi::MemoryCaptureAndResetAccessedBits

*Constant*: `SYSTEM_MEMORY_LIST_COMMAND`



## ntapi::ntexapi::MemoryCommandMax

*Constant*: `SYSTEM_MEMORY_LIST_COMMAND`



## ntapi::ntexapi::MemoryEmptyWorkingSets

*Constant*: `SYSTEM_MEMORY_LIST_COMMAND`



## ntapi::ntexapi::MemoryFlushModifiedList

*Constant*: `SYSTEM_MEMORY_LIST_COMMAND`



## ntapi::ntexapi::MemoryPurgeLowPriorityStandbyList

*Constant*: `SYSTEM_MEMORY_LIST_COMMAND`



## ntapi::ntexapi::MemoryPurgeStandbyList

*Constant*: `SYSTEM_MEMORY_LIST_COMMAND`



## ntapi::ntexapi::MutantBasicInformation

*Constant*: `MUTANT_INFORMATION_CLASS`



## ntapi::ntexapi::MutantOwnerInformation

*Constant*: `MUTANT_INFORMATION_CLASS`



## ntapi::ntexapi::NEC98x86

*Constant*: `ALTERNATIVE_ARCHITECTURE_TYPE`



## ntapi::ntexapi::NX_SUPPORT_POLICY_ALWAYSOFF

*Constant*: `u32`



## ntapi::ntexapi::NX_SUPPORT_POLICY_ALWAYSON

*Constant*: `u32`



## ntapi::ntexapi::NX_SUPPORT_POLICY_OPTIN

*Constant*: `u32`



## ntapi::ntexapi::NX_SUPPORT_POLICY_OPTOUT

*Constant*: `u32`



## ntapi::ntexapi::NtAddAtom

*Function*

```rust
fn NtAddAtom(AtomName: PWSTR, Length: ULONG, Atom: PRTL_ATOM) -> NTSTATUS
```



## ntapi::ntexapi::NtAddAtomEx

*Function*

```rust
fn NtAddAtomEx(AtomName: PWSTR, Length: ULONG, Atom: PRTL_ATOM, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtAddBootEntry

*Function*

```rust
fn NtAddBootEntry(BootEntry: PBOOT_ENTRY, Id: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtAddDriverEntry

*Function*

```rust
fn NtAddDriverEntry(DriverEntry: PEFI_DRIVER_ENTRY, Id: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtAllocateLocallyUniqueId

*Function*

```rust
fn NtAllocateLocallyUniqueId(Luid: PLUID) -> NTSTATUS
```



## ntapi::ntexapi::NtAllocateUuids

*Function*

```rust
fn NtAllocateUuids(Time: PULARGE_INTEGER, Range: PULONG, Sequence: PULONG, Seed: PCHAR) -> NTSTATUS
```



## ntapi::ntexapi::NtCancelTimer

*Function*

```rust
fn NtCancelTimer(TimerHandle: HANDLE, CurrentState: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntexapi::NtCancelTimer2

*Function*

```rust
fn NtCancelTimer2(TimerHandle: HANDLE, Parameters: PT2_CANCEL_PARAMETERS) -> NTSTATUS
```



## ntapi::ntexapi::NtClearEvent

*Function*

```rust
fn NtClearEvent(EventHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateEvent

*Function*

```rust
fn NtCreateEvent(EventHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, EventType: EVENT_TYPE, InitialState: BOOLEAN) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateEventPair

*Function*

```rust
fn NtCreateEventPair(EventPairHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateIRTimer

*Function*

```rust
fn NtCreateIRTimer(TimerHandle: PHANDLE, DesiredAccess: ACCESS_MASK) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateKeyedEvent

*Function*

```rust
fn NtCreateKeyedEvent(KeyedEventHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateMutant

*Function*

```rust
fn NtCreateMutant(MutantHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, InitialOwner: BOOLEAN) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateProfile

*Function*

```rust
fn NtCreateProfile(ProfileHandle: PHANDLE, Process: HANDLE, ProfileBase: PVOID, ProfileSize: SIZE_T, BucketSize: ULONG, Buffer: PULONG, BufferSize: ULONG, ProfileSource: KPROFILE_SOURCE, Affinity: KAFFINITY) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateProfileEx

*Function*

```rust
fn NtCreateProfileEx(ProfileHandle: PHANDLE, Process: HANDLE, ProfileBase: PVOID, ProfileSize: SIZE_T, BucketSize: ULONG, Buffer: PULONG, BufferSize: ULONG, ProfileSource: KPROFILE_SOURCE, GroupCount: USHORT, GroupAffinity: PGROUP_AFFINITY) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateSemaphore

*Function*

```rust
fn NtCreateSemaphore(SemaphoreHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, InitialCount: LONG, MaximumCount: LONG) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateTimer

*Function*

```rust
fn NtCreateTimer(TimerHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TimerType: TIMER_TYPE) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateTimer2

*Function*

```rust
fn NtCreateTimer2(TimerHandle: PHANDLE, Reserved1: PVOID, Reserved2: PVOID, Attributes: ULONG, DesiredAccess: ACCESS_MASK) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateWnfStateName

*Function*

```rust
fn NtCreateWnfStateName(StateName: PWNF_STATE_NAME, NameLifetime: WNF_STATE_NAME_LIFETIME, DataScope: WNF_DATA_SCOPE, PersistData: BOOLEAN, TypeId: PCWNF_TYPE_ID, MaximumStateSize: ULONG, SecurityDescriptor: PSECURITY_DESCRIPTOR) -> NTSTATUS
```



## ntapi::ntexapi::NtCreateWorkerFactory

*Function*

```rust
fn NtCreateWorkerFactory(WorkerFactoryHandleReturn: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, CompletionPortHandle: HANDLE, WorkerProcessHandle: HANDLE, StartRoutine: PVOID, StartParameter: PVOID, MaxThreadCount: ULONG, StackReserve: SIZE_T, StackCommit: SIZE_T) -> NTSTATUS
```



## ntapi::ntexapi::NtDelayExecution

*Function*

```rust
fn NtDelayExecution(Alertable: BOOLEAN, DelayInterval: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntexapi::NtDeleteAtom

*Function*

```rust
fn NtDeleteAtom(Atom: RTL_ATOM) -> NTSTATUS
```



## ntapi::ntexapi::NtDeleteBootEntry

*Function*

```rust
fn NtDeleteBootEntry(Id: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtDeleteDriverEntry

*Function*

```rust
fn NtDeleteDriverEntry(Id: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtDeleteWnfStateData

*Function*

```rust
fn NtDeleteWnfStateData(StateName: PCWNF_STATE_NAME, ExplicitScope: *const VOID) -> NTSTATUS
```



## ntapi::ntexapi::NtDeleteWnfStateName

*Function*

```rust
fn NtDeleteWnfStateName(StateName: PCWNF_STATE_NAME) -> NTSTATUS
```



## ntapi::ntexapi::NtDisplayString

*Function*

```rust
fn NtDisplayString(String: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntexapi::NtDrawText

*Function*

```rust
fn NtDrawText(Text: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntexapi::NtEnumerateBootEntries

*Function*

```rust
fn NtEnumerateBootEntries(Buffer: PVOID, BufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtEnumerateDriverEntries

*Function*

```rust
fn NtEnumerateDriverEntries(Buffer: PVOID, BufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtEnumerateSystemEnvironmentValuesEx

*Function*

```rust
fn NtEnumerateSystemEnvironmentValuesEx(InformationClass: ULONG, Buffer: PVOID, BufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtFilterBootOption

*Function*

```rust
fn NtFilterBootOption(FilterOperation: FILTER_BOOT_OPTION_OPERATION, ObjectType: ULONG, ElementType: ULONG, Data: PVOID, DataSize: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtFindAtom

*Function*

```rust
fn NtFindAtom(AtomName: PWSTR, Length: ULONG, Atom: PRTL_ATOM) -> NTSTATUS
```



## ntapi::ntexapi::NtFlushInstallUILanguage

*Function*

```rust
fn NtFlushInstallUILanguage(InstallUILanguage: LANGID, SetComittedFlag: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtGetCompleteWnfStateSubscription

*Function*

```rust
fn NtGetCompleteWnfStateSubscription(OldDescriptorStateName: PWNF_STATE_NAME, OldSubscriptionId: *mut ULONG64, OldDescriptorEventMask: ULONG, OldDescriptorStatus: ULONG, NewDeliveryDescriptor: PWNF_DELIVERY_DESCRIPTOR, DescriptorSize: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtGetMUIRegistryInfo

*Function*

```rust
fn NtGetMUIRegistryInfo(Flags: ULONG, DataSize: PULONG, Data: PVOID) -> NTSTATUS
```



## ntapi::ntexapi::NtGetNlsSectionPtr

*Function*

```rust
fn NtGetNlsSectionPtr(SectionType: ULONG, SectionData: ULONG, ContextData: PVOID, SectionPointer: *mut PVOID, SectionSize: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtGetTickCount

*Function*

```rust
fn NtGetTickCount() -> winapi::shared::ntdef::ULONG
```



## ntapi::ntexapi::NtGetTickCount64

*Function*

```rust
fn NtGetTickCount64() -> winapi::shared::ntdef::ULONGLONG
```



## ntapi::ntexapi::NtInitializeNlsFiles

*Function*

```rust
fn NtInitializeNlsFiles(BaseAddress: *mut PVOID, DefaultLocaleId: PLCID, DefaultCasingTableSize: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntexapi::NtIsUILanguageComitted

*Function*

```rust
fn NtIsUILanguageComitted() -> NTSTATUS
```



## ntapi::ntexapi::NtMapCMFModule

*Function*

```rust
fn NtMapCMFModule(What: ULONG, Index: ULONG, CacheIndexOut: PULONG, CacheFlagsOut: PULONG, ViewSizeOut: PULONG, BaseAddress: *mut PVOID) -> NTSTATUS
```



## ntapi::ntexapi::NtModifyBootEntry

*Function*

```rust
fn NtModifyBootEntry(BootEntry: PBOOT_ENTRY) -> NTSTATUS
```



## ntapi::ntexapi::NtModifyDriverEntry

*Function*

```rust
fn NtModifyDriverEntry(DriverEntry: PEFI_DRIVER_ENTRY) -> NTSTATUS
```



## ntapi::ntexapi::NtOpenEvent

*Function*

```rust
fn NtOpenEvent(EventHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntexapi::NtOpenEventPair

*Function*

```rust
fn NtOpenEventPair(EventPairHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntexapi::NtOpenKeyedEvent

*Function*

```rust
fn NtOpenKeyedEvent(KeyedEventHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntexapi::NtOpenMutant

*Function*

```rust
fn NtOpenMutant(MutantHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntexapi::NtOpenSemaphore

*Function*

```rust
fn NtOpenSemaphore(SemaphoreHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntexapi::NtOpenTimer

*Function*

```rust
fn NtOpenTimer(TimerHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntexapi::NtPulseEvent

*Function*

```rust
fn NtPulseEvent(EventHandle: HANDLE, PreviousState: PLONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryBootEntryOrder

*Function*

```rust
fn NtQueryBootEntryOrder(Ids: PULONG, Count: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryBootOptions

*Function*

```rust
fn NtQueryBootOptions(BootOptions: PBOOT_OPTIONS, BootOptionsLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryDefaultLocale

*Function*

```rust
fn NtQueryDefaultLocale(UserProfile: BOOLEAN, DefaultLocaleId: PLCID) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryDefaultUILanguage

*Function*

```rust
fn NtQueryDefaultUILanguage(DefaultUILanguageId: *mut LANGID) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryDriverEntryOrder

*Function*

```rust
fn NtQueryDriverEntryOrder(Ids: PULONG, Count: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryEvent

*Function*

```rust
fn NtQueryEvent(EventHandle: HANDLE, EventInformationClass: EVENT_INFORMATION_CLASS, EventInformation: PVOID, EventInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryInformationAtom

*Function*

```rust
fn NtQueryInformationAtom(Atom: RTL_ATOM, AtomInformationClass: ATOM_INFORMATION_CLASS, AtomInformation: PVOID, AtomInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryInformationWorkerFactory

*Function*

```rust
fn NtQueryInformationWorkerFactory(WorkerFactoryHandle: HANDLE, WorkerFactoryInformationClass: WORKERFACTORYINFOCLASS, WorkerFactoryInformation: PVOID, WorkerFactoryInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryInstallUILanguage

*Function*

```rust
fn NtQueryInstallUILanguage(InstallUILanguageId: *mut LANGID) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryIntervalProfile

*Function*

```rust
fn NtQueryIntervalProfile(ProfileSource: KPROFILE_SOURCE, Interval: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryLicenseValue

*Function*

```rust
fn NtQueryLicenseValue(ValueName: PUNICODE_STRING, Type: PULONG, Data: PVOID, DataSize: ULONG, ResultDataSize: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryMutant

*Function*

```rust
fn NtQueryMutant(MutantHandle: HANDLE, MutantInformationClass: MUTANT_INFORMATION_CLASS, MutantInformation: PVOID, MutantInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryPerformanceCounter

*Function*

```rust
fn NtQueryPerformanceCounter(PerformanceCounter: PLARGE_INTEGER, PerformanceFrequency: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntexapi::NtQuerySemaphore

*Function*

```rust
fn NtQuerySemaphore(SemaphoreHandle: HANDLE, SemaphoreInformationClass: SEMAPHORE_INFORMATION_CLASS, SemaphoreInformation: PVOID, SemaphoreInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQuerySystemEnvironmentValue

*Function*

```rust
fn NtQuerySystemEnvironmentValue(VariableName: PUNICODE_STRING, VariableValue: PWSTR, ValueLength: USHORT, ReturnLength: PUSHORT) -> NTSTATUS
```



## ntapi::ntexapi::NtQuerySystemEnvironmentValueEx

*Function*

```rust
fn NtQuerySystemEnvironmentValueEx(VariableName: PUNICODE_STRING, VendorGuid: LPGUID, Value: PVOID, ValueLength: PULONG, Attributes: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQuerySystemInformation

*Function*

```rust
fn NtQuerySystemInformation(SystemInformationClass: SYSTEM_INFORMATION_CLASS, SystemInformation: PVOID, SystemInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQuerySystemInformationEx

*Function*

```rust
fn NtQuerySystemInformationEx(SystemInformationClass: SYSTEM_INFORMATION_CLASS, InputBuffer: PVOID, InputBufferLength: ULONG, SystemInformation: PVOID, SystemInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQuerySystemTime

*Function*

```rust
fn NtQuerySystemTime(SystemTime: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryTimer

*Function*

```rust
fn NtQueryTimer(TimerHandle: HANDLE, TimerInformationClass: TIMER_INFORMATION_CLASS, TimerInformation: PVOID, TimerInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryTimerResolution

*Function*

```rust
fn NtQueryTimerResolution(MaximumTime: PULONG, MinimumTime: PULONG, CurrentTime: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryWnfStateData

*Function*

```rust
fn NtQueryWnfStateData(StateName: PCWNF_STATE_NAME, TypeId: PCWNF_TYPE_ID, ExplicitScope: *const VOID, ChangeStamp: PWNF_CHANGE_STAMP, Buffer: PVOID, BufferSize: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtQueryWnfStateNameInformation

*Function*

```rust
fn NtQueryWnfStateNameInformation(StateName: PCWNF_STATE_NAME, NameInfoClass: WNF_STATE_NAME_INFORMATION, ExplicitScope: *const VOID, InfoBuffer: PVOID, InfoBufferSize: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtRaiseHardError

*Function*

```rust
fn NtRaiseHardError(ErrorStatus: NTSTATUS, NumberOfParameters: ULONG, UnicodeStringParameterMask: ULONG, Parameters: PULONG_PTR, ValidResponseOptions: ULONG, Response: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtReleaseKeyedEvent

*Function*

```rust
fn NtReleaseKeyedEvent(KeyedEventHandle: HANDLE, KeyValue: PVOID, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntexapi::NtReleaseMutant

*Function*

```rust
fn NtReleaseMutant(MutantHandle: HANDLE, PreviousCount: PLONG) -> NTSTATUS
```



## ntapi::ntexapi::NtReleaseSemaphore

*Function*

```rust
fn NtReleaseSemaphore(SemaphoreHandle: HANDLE, ReleaseCount: LONG, PreviousCount: PLONG) -> NTSTATUS
```



## ntapi::ntexapi::NtReleaseWorkerFactoryWorker

*Function*

```rust
fn NtReleaseWorkerFactoryWorker(WorkerFactoryHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtResetEvent

*Function*

```rust
fn NtResetEvent(EventHandle: HANDLE, PreviousState: PLONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetBootEntryOrder

*Function*

```rust
fn NtSetBootEntryOrder(Ids: PULONG, Count: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetBootOptions

*Function*

```rust
fn NtSetBootOptions(BootOptions: PBOOT_OPTIONS, FieldsToChange: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetDefaultHardErrorPort

*Function*

```rust
fn NtSetDefaultHardErrorPort(DefaultHardErrorPort: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtSetDefaultLocale

*Function*

```rust
fn NtSetDefaultLocale(UserProfile: BOOLEAN, DefaultLocaleId: LCID) -> NTSTATUS
```



## ntapi::ntexapi::NtSetDefaultUILanguage

*Function*

```rust
fn NtSetDefaultUILanguage(DefaultUILanguageId: LANGID) -> NTSTATUS
```



## ntapi::ntexapi::NtSetDriverEntryOrder

*Function*

```rust
fn NtSetDriverEntryOrder(Ids: PULONG, Count: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetEvent

*Function*

```rust
fn NtSetEvent(EventHandle: HANDLE, PreviousState: PLONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetEventBoostPriority

*Function*

```rust
fn NtSetEventBoostPriority(EventHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtSetHighEventPair

*Function*

```rust
fn NtSetHighEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtSetHighWaitLowEventPair

*Function*

```rust
fn NtSetHighWaitLowEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtSetIRTimer

*Function*

```rust
fn NtSetIRTimer(TimerHandle: HANDLE, DueTime: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntexapi::NtSetInformationWorkerFactory

*Function*

```rust
fn NtSetInformationWorkerFactory(WorkerFactoryHandle: HANDLE, WorkerFactoryInformationClass: WORKERFACTORYINFOCLASS, WorkerFactoryInformation: PVOID, WorkerFactoryInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetIntervalProfile

*Function*

```rust
fn NtSetIntervalProfile(Interval: ULONG, Source: KPROFILE_SOURCE) -> NTSTATUS
```



## ntapi::ntexapi::NtSetLowEventPair

*Function*

```rust
fn NtSetLowEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtSetLowWaitHighEventPair

*Function*

```rust
fn NtSetLowWaitHighEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtSetSystemEnvironmentValue

*Function*

```rust
fn NtSetSystemEnvironmentValue(VariableName: PUNICODE_STRING, VariableValue: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntexapi::NtSetSystemEnvironmentValueEx

*Function*

```rust
fn NtSetSystemEnvironmentValueEx(VariableName: PUNICODE_STRING, VendorGuid: LPGUID, Value: PVOID, ValueLength: ULONG, Attributes: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetSystemInformation

*Function*

```rust
fn NtSetSystemInformation(SystemInformationClass: SYSTEM_INFORMATION_CLASS, SystemInformation: PVOID, SystemInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetSystemTime

*Function*

```rust
fn NtSetSystemTime(SystemTime: PLARGE_INTEGER, PreviousTime: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntexapi::NtSetTimer

*Function*

```rust
fn NtSetTimer(TimerHandle: HANDLE, DueTime: PLARGE_INTEGER, TimerApcRoutine: PTIMER_APC_ROUTINE, TimerContext: PVOID, ResumeTimer: BOOLEAN, Period: LONG, PreviousState: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntexapi::NtSetTimer2

*Function*

```rust
fn NtSetTimer2(TimerHandle: HANDLE, DueTime: PLARGE_INTEGER, Period: PLARGE_INTEGER, Parameters: PT2_SET_PARAMETERS) -> NTSTATUS
```



## ntapi::ntexapi::NtSetTimerEx

*Function*

```rust
fn NtSetTimerEx(TimerHandle: HANDLE, TimerSetInformationClass: TIMER_SET_INFORMATION_CLASS, TimerSetInformation: PVOID, TimerSetInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetTimerResolution

*Function*

```rust
fn NtSetTimerResolution(DesiredTime: ULONG, SetResolution: BOOLEAN, ActualTime: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtSetUuidSeed

*Function*

```rust
fn NtSetUuidSeed(Seed: PCHAR) -> NTSTATUS
```



## ntapi::ntexapi::NtSetWnfProcessNotificationEvent

*Function*

```rust
fn NtSetWnfProcessNotificationEvent(NotificationEvent: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtShutdownSystem

*Function*

```rust
fn NtShutdownSystem(Action: SHUTDOWN_ACTION) -> NTSTATUS
```



## ntapi::ntexapi::NtShutdownWorkerFactory

*Function*

```rust
fn NtShutdownWorkerFactory(WorkerFactoryHandle: HANDLE, PendingWorkerCount: *mut LONG) -> NTSTATUS
```



## ntapi::ntexapi::NtStartProfile

*Function*

```rust
fn NtStartProfile(ProfileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtStopProfile

*Function*

```rust
fn NtStopProfile(ProfileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtSubscribeWnfStateChange

*Function*

```rust
fn NtSubscribeWnfStateChange(StateName: PCWNF_STATE_NAME, ChangeStamp: WNF_CHANGE_STAMP, EventMask: ULONG, SubscriptionId: PULONG64) -> NTSTATUS
```



## ntapi::ntexapi::NtSystemDebugControl

*Function*

```rust
fn NtSystemDebugControl(Command: SYSDBG_COMMAND, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtTranslateFilePath

*Function*

```rust
fn NtTranslateFilePath(InputFilePath: PFILE_PATH, OutputType: ULONG, OutputFilePath: PFILE_PATH, OutputFilePathLength: PULONG) -> NTSTATUS
```



## ntapi::ntexapi::NtUmsThreadYield

*Function*

```rust
fn NtUmsThreadYield(SchedulerParam: PVOID) -> NTSTATUS
```



## ntapi::ntexapi::NtUnsubscribeWnfStateChange

*Function*

```rust
fn NtUnsubscribeWnfStateChange(StateName: PCWNF_STATE_NAME) -> NTSTATUS
```



## ntapi::ntexapi::NtUpdateWnfStateData

*Function*

```rust
fn NtUpdateWnfStateData(StateName: PCWNF_STATE_NAME, Buffer: *const VOID, Length: ULONG, TypeId: PCWNF_TYPE_ID, ExplicitScope: *const VOID, MatchingChangeStamp: WNF_CHANGE_STAMP, CheckStamp: LOGICAL) -> NTSTATUS
```



## ntapi::ntexapi::NtWaitForKeyedEvent

*Function*

```rust
fn NtWaitForKeyedEvent(KeyedEventHandle: HANDLE, KeyValue: PVOID, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntexapi::NtWaitForWorkViaWorkerFactory

*Function*

```rust
fn NtWaitForWorkViaWorkerFactory(WorkerFactoryHandle: HANDLE, MiniPacket: *mut FILE_IO_COMPLETION_INFORMATION) -> NTSTATUS
```



## ntapi::ntexapi::NtWaitHighEventPair

*Function*

```rust
fn NtWaitHighEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtWaitLowEventPair

*Function*

```rust
fn NtWaitLowEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::NtWorkerFactoryWorkerReady

*Function*

```rust
fn NtWorkerFactoryWorkerReady(WorkerFactoryHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntexapi::OptionAbortRetryIgnore

*Constant*: `HARDERROR_RESPONSE_OPTION`



## ntapi::ntexapi::OptionCancelTryContinue

*Constant*: `HARDERROR_RESPONSE_OPTION`



## ntapi::ntexapi::OptionOk

*Constant*: `HARDERROR_RESPONSE_OPTION`



## ntapi::ntexapi::OptionOkCancel

*Constant*: `HARDERROR_RESPONSE_OPTION`



## ntapi::ntexapi::OptionOkNoWait

*Constant*: `HARDERROR_RESPONSE_OPTION`



## ntapi::ntexapi::OptionRetryCancel

*Constant*: `HARDERROR_RESPONSE_OPTION`



## ntapi::ntexapi::OptionShutdownSystem

*Constant*: `HARDERROR_RESPONSE_OPTION`



## ntapi::ntexapi::OptionYesNo

*Constant*: `HARDERROR_RESPONSE_OPTION`



## ntapi::ntexapi::OptionYesNoCancel

*Constant*: `HARDERROR_RESPONSE_OPTION`



## ntapi::ntexapi::PATOM_BASIC_INFORMATION

*Type Alias*: `*mut ATOM_BASIC_INFORMATION`



## ntapi::ntexapi::PATOM_TABLE_INFORMATION

*Type Alias*: `*mut ATOM_TABLE_INFORMATION`



## ntapi::ntexapi::PBOOT_ENTRY

*Type Alias*: `*mut BOOT_ENTRY`



## ntapi::ntexapi::PBOOT_ENTRY_LIST

*Type Alias*: `*mut BOOT_ENTRY_LIST`



## ntapi::ntexapi::PBOOT_OPTIONS

*Type Alias*: `*mut BOOT_OPTIONS`



## ntapi::ntexapi::PCWNF_TYPE_ID

*Type Alias*: `*const WNF_TYPE_ID`



## ntapi::ntexapi::PEBS_DS_SAVE_AREA

*Struct*

**Fields:**
- `BtsBufferBase: winapi::shared::ntdef::ULONGLONG`
- `BtsIndex: winapi::shared::ntdef::ULONGLONG`
- `BtsAbsoluteMaximum: winapi::shared::ntdef::ULONGLONG`
- `BtsInterruptThreshold: winapi::shared::ntdef::ULONGLONG`
- `PebsBufferBase: winapi::shared::ntdef::ULONGLONG`
- `PebsIndex: winapi::shared::ntdef::ULONGLONG`
- `PebsAbsoluteMaximum: winapi::shared::ntdef::ULONGLONG`
- `PebsInterruptThreshold: winapi::shared::ntdef::ULONGLONG`
- `PebsCounterReset0: winapi::shared::ntdef::ULONGLONG`
- `PebsCounterReset1: winapi::shared::ntdef::ULONGLONG`
- `PebsCounterReset2: winapi::shared::ntdef::ULONGLONG`
- `PebsCounterReset3: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PEBS_DS_SAVE_AREA`



## ntapi::ntexapi::PEFI_DRIVER_ENTRY

*Type Alias*: `*mut EFI_DRIVER_ENTRY`



## ntapi::ntexapi::PEFI_DRIVER_ENTRY_LIST

*Type Alias*: `*mut EFI_DRIVER_ENTRY_LIST`



## ntapi::ntexapi::PENERGY_STATE_DURATION

*Type Alias*: `*mut ENERGY_STATE_DURATION`



## ntapi::ntexapi::PERFINFO_GROUPMASK

*Struct*

**Fields:**
- `Masks: [winapi::shared::ntdef::ULONG; 8]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PERFINFO_GROUPMASK`



## ntapi::ntexapi::PEVENT_BASIC_INFORMATION

*Type Alias*: `*mut EVENT_BASIC_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_COVERAGE_SAMPLER_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_COVERAGE_SAMPLER_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_EXECUTIVE_RESOURCE_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_EXECUTIVE_RESOURCE_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_GROUPMASK_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_GROUPMASK_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_HEAP_TRACING_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_HEAP_TRACING_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_PERFORMANCE_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_PERFORMANCE_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_PROFILE_ADD_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_PROFILE_ADD_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_PROFILE_COUNTER_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_PROFILE_COUNTER_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_PROFILE_LIST_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_PROFILE_LIST_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_PROFILE_REMOVE_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_PROFILE_REMOVE_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_SESSION_SECURITY_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_SESSION_SECURITY_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_SOFT_RESTART_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_SOFT_RESTART_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_SPINLOCK_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_SPINLOCK_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_STACK_CACHING_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_STACK_CACHING_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_SYSTEM_EVENT_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_SYSTEM_EVENT_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_TAG_FILTER_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_TAG_FILTER_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_TIME_PROFILE_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_TIME_PROFILE_INFORMATION`



## ntapi::ntexapi::PEVENT_TRACE_VERSION_INFORMATION

*Type Alias*: `*mut EVENT_TRACE_VERSION_INFORMATION`



## ntapi::ntexapi::PFILE_PATH

*Type Alias*: `*mut FILE_PATH`



## ntapi::ntexapi::PHV_DETAILS

*Type Alias*: `*mut HV_DETAILS`



## ntapi::ntexapi::PHYSICAL_CHANNEL_RUN

*Struct*

**Fields:**
- `NodeNumber: winapi::shared::ntdef::ULONG`
- `ChannelNumber: winapi::shared::ntdef::ULONG`
- `BasePage: winapi::shared::ntdef::ULONGLONG`
- `PageCount: winapi::shared::ntdef::ULONGLONG`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PHYSICAL_CHANNEL_RUN`



## ntapi::ntexapi::PKUSER_SHARED_DATA

*Type Alias*: `*mut KUSER_SHARED_DATA`



## ntapi::ntexapi::PMEMORY_COMBINE_INFORMATION

*Type Alias*: `*mut MEMORY_COMBINE_INFORMATION`



## ntapi::ntexapi::PMEMORY_COMBINE_INFORMATION_EX

*Type Alias*: `*mut MEMORY_COMBINE_INFORMATION_EX`



## ntapi::ntexapi::PMEMORY_COMBINE_INFORMATION_EX2

*Type Alias*: `*mut MEMORY_COMBINE_INFORMATION_EX2`



## ntapi::ntexapi::PMEMORY_SCRUB_INFORMATION

*Type Alias*: `*mut MEMORY_SCRUB_INFORMATION`



## ntapi::ntexapi::PMUTANT_BASIC_INFORMATION

*Type Alias*: `*mut MUTANT_BASIC_INFORMATION`



## ntapi::ntexapi::PMUTANT_OWNER_INFORMATION

*Type Alias*: `*mut MUTANT_OWNER_INFORMATION`



## ntapi::ntexapi::PPEBS_DS_SAVE_AREA

*Type Alias*: `*mut PEBS_DS_SAVE_AREA`



## ntapi::ntexapi::PPERFINFO_GROUPMASK

*Type Alias*: `*mut PERFINFO_GROUPMASK`



## ntapi::ntexapi::PPHYSICAL_CHANNEL_RUN

*Type Alias*: `*mut PHYSICAL_CHANNEL_RUN`



## ntapi::ntexapi::PPROCESSOR_PROFILE_CONTROL_AREA

*Type Alias*: `*mut PROCESSOR_PROFILE_CONTROL_AREA`



## ntapi::ntexapi::PPROCESS_DISK_COUNTERS

*Type Alias*: `*mut PROCESS_DISK_COUNTERS`



## ntapi::ntexapi::PPROCESS_ENERGY_VALUES

*Type Alias*: `*mut PROCESS_ENERGY_VALUES`



## ntapi::ntexapi::PPROCESS_ENERGY_VALUES_EXTENSION

*Type Alias*: `*mut PROCESS_ENERGY_VALUES_EXTENSION`



## ntapi::ntexapi::PPROCESS_EXTENDED_ENERGY_VALUES

*Type Alias*: `*mut PROCESS_EXTENDED_ENERGY_VALUES`



## ntapi::ntexapi::PROCESSOR_FEATURE_MAX

*Constant*: `usize`



## ntapi::ntexapi::PROCESSOR_PROFILE_CONTROL_AREA

*Struct*

**Fields:**
- `PebsDsSaveArea: PEBS_DS_SAVE_AREA`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_PROFILE_CONTROL_AREA`



## ntapi::ntexapi::PROCESS_DISK_COUNTERS

*Struct*

**Fields:**
- `BytesRead: winapi::shared::ntdef::ULONGLONG`
- `BytesWritten: winapi::shared::ntdef::ULONGLONG`
- `ReadOperationCount: winapi::shared::ntdef::ULONGLONG`
- `WriteOperationCount: winapi::shared::ntdef::ULONGLONG`
- `FlushOperationCount: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_DISK_COUNTERS`



## ntapi::ntexapi::PROCESS_ENERGY_VALUES

*Struct*

**Fields:**
- `Cycles: [[winapi::shared::ntdef::ULONGLONG; 4]; 2]`
- `DiskEnergy: winapi::shared::ntdef::ULONGLONG`
- `NetworkTailEnergy: winapi::shared::ntdef::ULONGLONG`
- `MBBTailEnergy: winapi::shared::ntdef::ULONGLONG`
- `NetworkTxRxBytes: winapi::shared::ntdef::ULONGLONG`
- `MBBTxRxBytes: winapi::shared::ntdef::ULONGLONG`
- `ForegroundDuration: ENERGY_STATE_DURATION`
- `DesktopVisibleDuration: ENERGY_STATE_DURATION`
- `PSMForegroundDuration: ENERGY_STATE_DURATION`
- `CompositionRendered: winapi::shared::ntdef::ULONG`
- `CompositionDirtyGenerated: winapi::shared::ntdef::ULONG`
- `CompositionDirtyPropagated: winapi::shared::ntdef::ULONG`
- `Reserved1: winapi::shared::ntdef::ULONG`
- `AttributedCycles: [[winapi::shared::ntdef::ULONGLONG; 2]; 4]`
- `WorkOnBehalfCycles: [[winapi::shared::ntdef::ULONGLONG; 2]; 4]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_ENERGY_VALUES`



## ntapi::ntexapi::PROCESS_ENERGY_VALUES_EXTENSION

*Struct*

**Fields:**
- `Timelines: PROCESS_ENERGY_VALUES_EXTENSION_Timelines`
- `Durations: PROCESS_ENERGY_VALUES_EXTENSION_Durations`
- `KeyboardInput: winapi::shared::ntdef::ULONG`
- `MouseInput: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_ENERGY_VALUES_EXTENSION`



## ntapi::ntexapi::PROCESS_ENERGY_VALUES_EXTENSION_Durations

*Struct*

**Fields:**
- `InputDuration: ENERGY_STATE_DURATION`
- `AudioInDuration: ENERGY_STATE_DURATION`
- `AudioOutDuration: ENERGY_STATE_DURATION`
- `DisplayRequiredDuration: ENERGY_STATE_DURATION`
- `PSMBackgroundDuration: ENERGY_STATE_DURATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_ENERGY_VALUES_EXTENSION_Durations`



## ntapi::ntexapi::PROCESS_ENERGY_VALUES_EXTENSION_Timelines

*Struct*

**Fields:**
- `CpuTimeline: TIMELINE_BITMAP`
- `DiskTimeline: TIMELINE_BITMAP`
- `NetworkTimeline: TIMELINE_BITMAP`
- `MBBTimeline: TIMELINE_BITMAP`
- `ForegroundTimeline: TIMELINE_BITMAP`
- `DesktopVisibleTimeline: TIMELINE_BITMAP`
- `CompositionRenderedTimeline: TIMELINE_BITMAP`
- `CompositionDirtyGeneratedTimeline: TIMELINE_BITMAP`
- `CompositionDirtyPropagatedTimeline: TIMELINE_BITMAP`
- `InputTimeline: TIMELINE_BITMAP`
- `AudioInTimeline: TIMELINE_BITMAP`
- `AudioOutTimeline: TIMELINE_BITMAP`
- `DisplayRequiredTimeline: TIMELINE_BITMAP`
- `KeyboardInputTimeline: TIMELINE_BITMAP`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_ENERGY_VALUES_EXTENSION_Timelines`



## ntapi::ntexapi::PROCESS_EXTENDED_ENERGY_VALUES

*Struct*

**Fields:**
- `Base: PROCESS_ENERGY_VALUES`
- `Extension: PROCESS_ENERGY_VALUES_EXTENSION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_EXTENDED_ENERGY_VALUES`



## ntapi::ntexapi::PROFILE_ALL_ACCESS

*Constant*: `u32`



## ntapi::ntexapi::PROFILE_CONTROL

*Constant*: `u32`



## ntapi::ntexapi::PRTL_PROCESS_BACKTRACES

*Type Alias*: `*mut RTL_PROCESS_BACKTRACES`



## ntapi::ntexapi::PRTL_PROCESS_BACKTRACE_INFORMATION

*Type Alias*: `*mut RTL_PROCESS_BACKTRACE_INFORMATION`



## ntapi::ntexapi::PRTL_PROCESS_LOCKS

*Type Alias*: `*mut RTL_PROCESS_LOCKS`



## ntapi::ntexapi::PRTL_PROCESS_LOCK_INFORMATION

*Type Alias*: `*mut RTL_PROCESS_LOCK_INFORMATION`



## ntapi::ntexapi::PSEMAPHORE_BASIC_INFORMATION

*Type Alias*: `*mut SEMAPHORE_BASIC_INFORMATION`



## ntapi::ntexapi::PSYSDBG_BUS_DATA

*Type Alias*: `*mut SYSDBG_BUS_DATA`



## ntapi::ntexapi::PSYSDBG_COMMAND

*Type Alias*: `*mut SYSDBG_COMMAND`



## ntapi::ntexapi::PSYSDBG_CONTROL_SPACE

*Type Alias*: `*mut SYSDBG_CONTROL_SPACE`



## ntapi::ntexapi::PSYSDBG_IO_SPACE

*Type Alias*: `*mut SYSDBG_IO_SPACE`



## ntapi::ntexapi::PSYSDBG_LIVEDUMP_CONTROL

*Type Alias*: `*mut SYSDBG_LIVEDUMP_CONTROL`



## ntapi::ntexapi::PSYSDBG_LIVEDUMP_CONTROL_ADDPAGES

*Type Alias*: `*mut SYSDBG_LIVEDUMP_CONTROL_ADDPAGES`



## ntapi::ntexapi::PSYSDBG_LIVEDUMP_CONTROL_FLAGS

*Type Alias*: `*mut SYSDBG_LIVEDUMP_CONTROL_FLAGS`



## ntapi::ntexapi::PSYSDBG_MSR

*Type Alias*: `*mut SYSDBG_MSR`



## ntapi::ntexapi::PSYSDBG_PHYSICAL

*Type Alias*: `*mut SYSDBG_PHYSICAL`



## ntapi::ntexapi::PSYSDBG_TRIAGE_DUMP

*Type Alias*: `*mut SYSDBG_TRIAGE_DUMP`



## ntapi::ntexapi::PSYSDBG_VIRTUAL

*Type Alias*: `*mut SYSDBG_VIRTUAL`



## ntapi::ntexapi::PSYSTEM_ACPI_AUDIT_INFORMATION

*Type Alias*: `*mut SYSTEM_ACPI_AUDIT_INFORMATION`



## ntapi::ntexapi::PSYSTEM_ACTIVITY_MODERATION_INFO

*Type Alias*: `*mut SYSTEM_ACTIVITY_MODERATION_INFO`



## ntapi::ntexapi::PSYSTEM_ACTIVITY_MODERATION_USER_SETTINGS

*Type Alias*: `*mut SYSTEM_ACTIVITY_MODERATION_USER_SETTINGS`



## ntapi::ntexapi::PSYSTEM_BASICPROCESS_INFORMATION

*Type Alias*: `*mut SYSTEM_BASICPROCESS_INFORMATION`



## ntapi::ntexapi::PSYSTEM_BASIC_INFORMATION

*Type Alias*: `*mut SYSTEM_BASIC_INFORMATION`



## ntapi::ntexapi::PSYSTEM_BASIC_PERFORMANCE_INFORMATION

*Type Alias*: `*mut SYSTEM_BASIC_PERFORMANCE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_BASIC_WORKING_SET_INFORMATION

*Type Alias*: `*mut SYSTEM_BASIC_WORKING_SET_INFORMATION`



## ntapi::ntexapi::PSYSTEM_BIGPOOL_ENTRY

*Type Alias*: `*mut SYSTEM_BIGPOOL_ENTRY`



## ntapi::ntexapi::PSYSTEM_BIGPOOL_INFORMATION

*Type Alias*: `*mut SYSTEM_BIGPOOL_INFORMATION`



## ntapi::ntexapi::PSYSTEM_BOOT_ENVIRONMENT_INFORMATION

*Type Alias*: `*mut SYSTEM_BOOT_ENVIRONMENT_INFORMATION`



## ntapi::ntexapi::PSYSTEM_BOOT_GRAPHICS_INFORMATION

*Type Alias*: `*mut SYSTEM_BOOT_GRAPHICS_INFORMATION`



## ntapi::ntexapi::PSYSTEM_BOOT_LOGO_INFORMATION

*Type Alias*: `*mut SYSTEM_BOOT_LOGO_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CALL_COUNT_INFORMATION

*Type Alias*: `*mut SYSTEM_CALL_COUNT_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CALL_TIME_INFORMATION

*Type Alias*: `*mut SYSTEM_CALL_TIME_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CODEINTEGRITYPOLICY_INFORMATION

*Type Alias*: `*mut SYSTEM_CODEINTEGRITYPOLICY_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CODEINTEGRITYVERIFICATION_INFORMATION

*Type Alias*: `*mut SYSTEM_CODEINTEGRITYVERIFICATION_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CODEINTEGRITY_CERTIFICATE_INFORMATION

*Type Alias*: `*mut SYSTEM_CODEINTEGRITY_CERTIFICATE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CODEINTEGRITY_INFORMATION

*Type Alias*: `*mut SYSTEM_CODEINTEGRITY_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CODEINTEGRITY_UNLOCK_INFORMATION

*Type Alias*: `*mut SYSTEM_CODEINTEGRITY_UNLOCK_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CONSOLE_INFORMATION

*Type Alias*: `*mut SYSTEM_CONSOLE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CONTEXT_SWITCH_INFORMATION

*Type Alias*: `*mut SYSTEM_CONTEXT_SWITCH_INFORMATION`



## ntapi::ntexapi::PSYSTEM_CPU_SET_TAG_INFORMATION

*Type Alias*: `*mut SYSTEM_CPU_SET_TAG_INFORMATION`



## ntapi::ntexapi::PSYSTEM_DEVICE_DATA_INFORMATION

*Type Alias*: `*mut SYSTEM_DEVICE_DATA_INFORMATION`



## ntapi::ntexapi::PSYSTEM_DEVICE_INFORMATION

*Type Alias*: `*mut SYSTEM_DEVICE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_DMA_GUARD_POLICY_INFORMATION

*Type Alias*: `*mut SYSTEM_DMA_GUARD_POLICY_INFORMATION`



## ntapi::ntexapi::PSYSTEM_DPC_BEHAVIOR_INFORMATION

*Type Alias*: `*mut SYSTEM_DPC_BEHAVIOR_INFORMATION`



## ntapi::ntexapi::PSYSTEM_ELAM_CERTIFICATE_INFORMATION

*Type Alias*: `*mut SYSTEM_ELAM_CERTIFICATE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_ENCLAVE_LAUNCH_CONTROL_INFORMATION

*Type Alias*: `*mut SYSTEM_ENCLAVE_LAUNCH_CONTROL_INFORMATION`



## ntapi::ntexapi::PSYSTEM_ENERGY_ESTIMATION_CONFIG_INFORMATION

*Type Alias*: `*mut SYSTEM_ENERGY_ESTIMATION_CONFIG_INFORMATION`



## ntapi::ntexapi::PSYSTEM_EXCEPTION_INFORMATION

*Type Alias*: `*mut SYSTEM_EXCEPTION_INFORMATION`



## ntapi::ntexapi::PSYSTEM_EXTENDED_THREAD_INFORMATION

*Type Alias*: `*mut SYSTEM_EXTENDED_THREAD_INFORMATION`



## ntapi::ntexapi::PSYSTEM_FILECACHE_INFORMATION

*Type Alias*: `*mut SYSTEM_FILECACHE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_FIRMWARE_TABLE_INFORMATION

*Type Alias*: `*mut SYSTEM_FIRMWARE_TABLE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_FLAGS_INFORMATION

*Type Alias*: `*mut SYSTEM_FLAGS_INFORMATION`



## ntapi::ntexapi::PSYSTEM_FLUSH_INFORMATION

*Type Alias*: `*mut SYSTEM_FLUSH_INFORMATION`



## ntapi::ntexapi::PSYSTEM_HANDLE_INFORMATION

*Type Alias*: `*mut SYSTEM_HANDLE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_HANDLE_INFORMATION_EX

*Type Alias*: `*mut SYSTEM_HANDLE_INFORMATION_EX`



## ntapi::ntexapi::PSYSTEM_HANDLE_TABLE_ENTRY_INFO

*Type Alias*: `*mut SYSTEM_HANDLE_TABLE_ENTRY_INFO`



## ntapi::ntexapi::PSYSTEM_HANDLE_TABLE_ENTRY_INFO_EX

*Type Alias*: `*mut SYSTEM_HANDLE_TABLE_ENTRY_INFO_EX`



## ntapi::ntexapi::PSYSTEM_HYPERVISOR_DETAIL_INFORMATION

*Type Alias*: `*mut SYSTEM_HYPERVISOR_DETAIL_INFORMATION`



## ntapi::ntexapi::PSYSTEM_HYPERVISOR_PROCESSOR_COUNT_INFORMATION

*Type Alias*: `*mut SYSTEM_HYPERVISOR_PROCESSOR_COUNT_INFORMATION`



## ntapi::ntexapi::PSYSTEM_HYPERVISOR_SHARED_PAGE_INFORMATION

*Type Alias*: `*mut SYSTEM_HYPERVISOR_SHARED_PAGE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_IMAGE_FILE_EXECUTION_OPTIONS_INFORMATION

*Type Alias*: `*mut SYSTEM_IMAGE_FILE_EXECUTION_OPTIONS_INFORMATION`



## ntapi::ntexapi::PSYSTEM_INTERRUPT_CPU_SET_INFORMATION

*Type Alias*: `*mut SYSTEM_INTERRUPT_CPU_SET_INFORMATION`



## ntapi::ntexapi::PSYSTEM_INTERRUPT_INFORMATION

*Type Alias*: `*mut SYSTEM_INTERRUPT_INFORMATION`



## ntapi::ntexapi::PSYSTEM_ISOLATED_USER_MODE_INFORMATION

*Type Alias*: `*mut SYSTEM_ISOLATED_USER_MODE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_KERNEL_DEBUGGER_INFORMATION

*Type Alias*: `*mut SYSTEM_KERNEL_DEBUGGER_INFORMATION`



## ntapi::ntexapi::PSYSTEM_KERNEL_DEBUGGER_INFORMATION_EX

*Type Alias*: `*mut SYSTEM_KERNEL_DEBUGGER_INFORMATION_EX`



## ntapi::ntexapi::PSYSTEM_KERNEL_VA_SHADOW_INFORMATION

*Type Alias*: `*mut SYSTEM_KERNEL_VA_SHADOW_INFORMATION`



## ntapi::ntexapi::PSYSTEM_LEGACY_DRIVER_INFORMATION

*Type Alias*: `*mut SYSTEM_LEGACY_DRIVER_INFORMATION`



## ntapi::ntexapi::PSYSTEM_LOOKASIDE_INFORMATION

*Type Alias*: `*mut SYSTEM_LOOKASIDE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_LOW_PRIORITY_IO_INFORMATION

*Type Alias*: `*mut SYSTEM_LOW_PRIORITY_IO_INFORMATION`



## ntapi::ntexapi::PSYSTEM_MANUFACTURING_INFORMATION

*Type Alias*: `*mut SYSTEM_MANUFACTURING_INFORMATION`



## ntapi::ntexapi::PSYSTEM_MEMORY_CHANNEL_INFORMATION

*Type Alias*: `*mut SYSTEM_MEMORY_CHANNEL_INFORMATION`



## ntapi::ntexapi::PSYSTEM_MEMORY_LIST_INFORMATION

*Type Alias*: `*mut SYSTEM_MEMORY_LIST_INFORMATION`



## ntapi::ntexapi::PSYSTEM_MEMORY_TOPOLOGY_INFORMATION

*Type Alias*: `*mut SYSTEM_MEMORY_TOPOLOGY_INFORMATION`



## ntapi::ntexapi::PSYSTEM_MEMORY_USAGE_INFORMATION

*Type Alias*: `*mut SYSTEM_MEMORY_USAGE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_OBJECTTYPE_INFORMATION

*Type Alias*: `*mut SYSTEM_OBJECTTYPE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_OBJECT_INFORMATION

*Type Alias*: `*mut SYSTEM_OBJECT_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PAGEFILE_INFORMATION

*Type Alias*: `*mut SYSTEM_PAGEFILE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PAGEFILE_INFORMATION_EX

*Type Alias*: `*mut SYSTEM_PAGEFILE_INFORMATION_EX`



## ntapi::ntexapi::PSYSTEM_PERFORMANCE_INFORMATION

*Type Alias*: `*mut SYSTEM_PERFORMANCE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PHYSICAL_MEMORY_INFORMATION

*Type Alias*: `*mut SYSTEM_PHYSICAL_MEMORY_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PLATFORM_BINARY_INFORMATION

*Type Alias*: `*mut SYSTEM_PLATFORM_BINARY_INFORMATION`



## ntapi::ntexapi::PSYSTEM_POOLTAG

*Type Alias*: `*mut SYSTEM_POOLTAG`



## ntapi::ntexapi::PSYSTEM_POOLTAG_INFORMATION

*Type Alias*: `*mut SYSTEM_POOLTAG_INFORMATION`



## ntapi::ntexapi::PSYSTEM_POOL_ENTRY

*Type Alias*: `*mut SYSTEM_POOL_ENTRY`



## ntapi::ntexapi::PSYSTEM_POOL_INFORMATION

*Type Alias*: `*mut SYSTEM_POOL_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PORTABLE_WORKSPACE_EFI_LAUNCHER_INFORMATION

*Type Alias*: `*mut SYSTEM_PORTABLE_WORKSPACE_EFI_LAUNCHER_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_CYCLE_STATS_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESSOR_CYCLE_STATS_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_FEATURES_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESSOR_FEATURES_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_IDLE_CYCLE_TIME_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESSOR_IDLE_CYCLE_TIME_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_IDLE_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESSOR_IDLE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESSOR_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_PERFORMANCE_DISTRIBUTION

*Type Alias*: `*mut SYSTEM_PROCESSOR_PERFORMANCE_DISTRIBUTION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT

*Type Alias*: `*mut SYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT_WIN8

*Type Alias*: `*mut SYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT_WIN8`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_PERFORMANCE_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_PERFORMANCE_INFORMATION_EX

*Type Alias*: `*mut SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION_EX`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_PERFORMANCE_STATE_DISTRIBUTION

*Type Alias*: `*mut SYSTEM_PROCESSOR_PERFORMANCE_STATE_DISTRIBUTION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_POWER_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESSOR_POWER_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESSOR_PROFILE_CONTROL_AREA

*Type Alias*: `*mut SYSTEM_PROCESSOR_PROFILE_CONTROL_AREA`



## ntapi::ntexapi::PSYSTEM_PROCESS_ID_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESS_ID_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESS_INFORMATION

*Type Alias*: `*mut SYSTEM_PROCESS_INFORMATION`



## ntapi::ntexapi::PSYSTEM_PROCESS_INFORMATION_EXTENSION

*Type Alias*: `*mut SYSTEM_PROCESS_INFORMATION_EXTENSION`



## ntapi::ntexapi::PSYSTEM_QUERY_PERFORMANCE_COUNTER_INFORMATION

*Type Alias*: `*mut SYSTEM_QUERY_PERFORMANCE_COUNTER_INFORMATION`



## ntapi::ntexapi::PSYSTEM_QUERY_TIME_ADJUST_INFORMATION

*Type Alias*: `*mut SYSTEM_QUERY_TIME_ADJUST_INFORMATION`



## ntapi::ntexapi::PSYSTEM_QUERY_TIME_ADJUST_INFORMATION_PRECISE

*Type Alias*: `*mut SYSTEM_QUERY_TIME_ADJUST_INFORMATION_PRECISE`



## ntapi::ntexapi::PSYSTEM_RANGE_START_INFORMATION

*Type Alias*: `*mut SYSTEM_RANGE_START_INFORMATION`



## ntapi::ntexapi::PSYSTEM_REF_TRACE_INFORMATION

*Type Alias*: `*mut SYSTEM_REF_TRACE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_REGISTRY_APPEND_STRING_PARAMETERS

*Type Alias*: `*mut SYSTEM_REGISTRY_APPEND_STRING_PARAMETERS`



## ntapi::ntexapi::PSYSTEM_REGISTRY_QUOTA_INFORMATION

*Type Alias*: `*mut SYSTEM_REGISTRY_QUOTA_INFORMATION`



## ntapi::ntexapi::PSYSTEM_ROOT_SILO_INFORMATION

*Type Alias*: `*mut SYSTEM_ROOT_SILO_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SECUREBOOT_INFORMATION

*Type Alias*: `*mut SYSTEM_SECUREBOOT_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SECUREBOOT_PLATFORM_MANIFEST_INFORMATION

*Type Alias*: `*mut SYSTEM_SECUREBOOT_PLATFORM_MANIFEST_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SECUREBOOT_POLICY_FULL_INFORMATION

*Type Alias*: `*mut SYSTEM_SECUREBOOT_POLICY_FULL_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SECUREBOOT_POLICY_INFORMATION

*Type Alias*: `*mut SYSTEM_SECUREBOOT_POLICY_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SECURE_KERNEL_HYPERGUARD_PROFILE_INFORMATION

*Type Alias*: `*mut SYSTEM_SECURE_KERNEL_HYPERGUARD_PROFILE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SESSION_MAPPED_VIEW_INFORMATION

*Type Alias*: `*mut SYSTEM_SESSION_MAPPED_VIEW_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SESSION_POOLTAG_INFORMATION

*Type Alias*: `*mut SYSTEM_SESSION_POOLTAG_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SESSION_PROCESS_INFORMATION

*Type Alias*: `*mut SYSTEM_SESSION_PROCESS_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SET_TIME_ADJUST_INFORMATION

*Type Alias*: `*mut SYSTEM_SET_TIME_ADJUST_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SET_TIME_ADJUST_INFORMATION_PRECISE

*Type Alias*: `*mut SYSTEM_SET_TIME_ADJUST_INFORMATION_PRECISE`



## ntapi::ntexapi::PSYSTEM_SHADOW_STACK_INFORMATION

*Type Alias*: `*mut SYSTEM_SHADOW_STACK_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SINGLE_MODULE_INFORMATION

*Type Alias*: `*mut SYSTEM_SINGLE_MODULE_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SPECULATION_CONTROL_INFORMATION

*Type Alias*: `*mut SYSTEM_SPECULATION_CONTROL_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SYSTEM_DISK_INFORMATION

*Type Alias*: `*mut SYSTEM_SYSTEM_DISK_INFORMATION`



## ntapi::ntexapi::PSYSTEM_SYSTEM_PARTITION_INFORMATION

*Type Alias*: `*mut SYSTEM_SYSTEM_PARTITION_INFORMATION`



## ntapi::ntexapi::PSYSTEM_THREAD_CID_PRIORITY_INFORMATION

*Type Alias*: `*mut SYSTEM_THREAD_CID_PRIORITY_INFORMATION`



## ntapi::ntexapi::PSYSTEM_THREAD_INFORMATION

*Type Alias*: `*mut SYSTEM_THREAD_INFORMATION`



## ntapi::ntexapi::PSYSTEM_TIMEOFDAY_INFORMATION

*Type Alias*: `*mut SYSTEM_TIMEOFDAY_INFORMATION`



## ntapi::ntexapi::PSYSTEM_TPM_INFORMATION

*Type Alias*: `*mut SYSTEM_TPM_INFORMATION`



## ntapi::ntexapi::PSYSTEM_VA_LIST_INFORMATION

*Type Alias*: `*mut SYSTEM_VA_LIST_INFORMATION`



## ntapi::ntexapi::PSYSTEM_VA_TYPE

*Type Alias*: `*mut SYSTEM_VA_TYPE`



## ntapi::ntexapi::PSYSTEM_VERIFIER_COUNTERS_INFORMATION

*Type Alias*: `*mut SYSTEM_VERIFIER_COUNTERS_INFORMATION`



## ntapi::ntexapi::PSYSTEM_VERIFIER_INFORMATION

*Type Alias*: `*mut SYSTEM_VERIFIER_INFORMATION`



## ntapi::ntexapi::PSYSTEM_VERIFIER_INFORMATION_EX

*Type Alias*: `*mut SYSTEM_VERIFIER_INFORMATION_EX`



## ntapi::ntexapi::PSYSTEM_VHD_BOOT_INFORMATION

*Type Alias*: `*mut SYSTEM_VHD_BOOT_INFORMATION`



## ntapi::ntexapi::PSYSTEM_VSM_PROTECTION_INFORMATION

*Type Alias*: `*mut SYSTEM_VSM_PROTECTION_INFORMATION`



## ntapi::ntexapi::PSYSTEM_WORKLOAD_ALLOWED_CPU_SET_INFORMATION

*Type Alias*: `*mut SYSTEM_WORKLOAD_ALLOWED_CPU_SET_INFORMATION`



## ntapi::ntexapi::PSYSTEM_WRITE_CONSTRAINT_INFORMATION

*Type Alias*: `*mut SYSTEM_WRITE_CONSTRAINT_INFORMATION`



## ntapi::ntexapi::PT2_CANCEL_PARAMETERS

*Type Alias*: `winapi::shared::ntdef::PVOID`



## ntapi::ntexapi::PT2_SET_PARAMETERS

*Type Alias*: `*mut T2_SET_PARAMETERS`



## ntapi::ntexapi::PTIMELINE_BITMAP

*Type Alias*: `*mut TIMELINE_BITMAP`



## ntapi::ntexapi::PTIMER_APC_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntexapi::PTIMER_BASIC_INFORMATION

*Type Alias*: `*mut TIMER_BASIC_INFORMATION`



## ntapi::ntexapi::PTIMER_SET_COALESCABLE_TIMER_INFO

*Type Alias*: `*mut TIMER_SET_COALESCABLE_TIMER_INFO`



## ntapi::ntexapi::PTPM_BOOT_ENTROPY_NT_RESULT

*Type Alias*: `*mut TPM_BOOT_ENTROPY_NT_RESULT`



## ntapi::ntexapi::PWNF_CHANGE_STAMP

*Type Alias*: `*mut winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::PWNF_DELIVERY_DESCRIPTOR

*Type Alias*: `*mut WNF_DELIVERY_DESCRIPTOR`



## ntapi::ntexapi::PWNF_TYPE_ID

*Type Alias*: `*mut WNF_TYPE_ID`



## ntapi::ntexapi::PWORKERFACTORYINFOCLASS

*Type Alias*: `*mut WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::PWORKER_FACTORY_BASIC_INFORMATION

*Type Alias*: `*mut WORKER_FACTORY_BASIC_INFORMATION`



## ntapi::ntexapi::QUERY_PERFORMANCE_COUNTER_FLAGS

*Struct*

**Fields:**
- `ul: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn KernelTransition(self: &Self) -> ULONG`
- `fn set_KernelTransition(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> QUERY_PERFORMANCE_COUNTER_FLAGS`



## ntapi::ntexapi::RTL_PROCESS_BACKTRACES

*Struct*

**Fields:**
- `CommittedMemory: winapi::shared::ntdef::ULONG`
- `ReservedMemory: winapi::shared::ntdef::ULONG`
- `NumberOfBackTraceLookups: winapi::shared::ntdef::ULONG`
- `NumberOfBackTraces: winapi::shared::ntdef::ULONG`
- `BackTraces: [RTL_PROCESS_BACKTRACE_INFORMATION; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_PROCESS_BACKTRACES`



## ntapi::ntexapi::RTL_PROCESS_BACKTRACE_INFORMATION

*Struct*

**Fields:**
- `SymbolicBackTrace: winapi::shared::ntdef::PCHAR`
- `TraceCount: winapi::shared::ntdef::ULONG`
- `Index: winapi::shared::ntdef::USHORT`
- `Depth: winapi::shared::ntdef::USHORT`
- `BackTrace: [winapi::shared::ntdef::PVOID; 32]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_PROCESS_BACKTRACE_INFORMATION`



## ntapi::ntexapi::RTL_PROCESS_LOCKS

*Struct*

**Fields:**
- `NumberOfLocks: winapi::shared::ntdef::ULONG`
- `Locks: [RTL_PROCESS_LOCK_INFORMATION; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_PROCESS_LOCKS`



## ntapi::ntexapi::RTL_PROCESS_LOCK_INFORMATION

*Struct*

**Fields:**
- `Address: winapi::shared::ntdef::PVOID`
- `Type: winapi::shared::ntdef::USHORT`
- `CreatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `OwningThread: winapi::shared::ntdef::HANDLE`
- `LockCount: winapi::shared::ntdef::LONG`
- `ContentionCount: winapi::shared::ntdef::ULONG`
- `EntryCount: winapi::shared::ntdef::ULONG`
- `RecursionCount: winapi::shared::ntdef::LONG`
- `NumberOfWaitingShared: winapi::shared::ntdef::ULONG`
- `NumberOfWaitingExclusive: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_PROCESS_LOCK_INFORMATION`



## ntapi::ntexapi::ResponseAbort

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseCancel

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseContinue

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseIgnore

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseNo

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseNotHandled

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseOk

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseRetry

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseReturnToCaller

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseTryAgain

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::ResponseYes

*Constant*: `HARDERROR_RESPONSE`



## ntapi::ntexapi::SEMAPHORE_BASIC_INFORMATION

*Struct*

**Fields:**
- `CurrentCount: winapi::shared::ntdef::LONG`
- `MaximumCount: winapi::shared::ntdef::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEMAPHORE_BASIC_INFORMATION`



## ntapi::ntexapi::SEMAPHORE_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntexapi::SEMAPHORE_QUERY_STATE

*Constant*: `u32`



## ntapi::ntexapi::SHUTDOWN_ACTION

*Type Alias*: `u32`



## ntapi::ntexapi::SYSDBG_BUS_DATA

*Struct*

**Fields:**
- `Address: winapi::shared::ntdef::ULONG`
- `Buffer: winapi::shared::ntdef::PVOID`
- `Request: winapi::shared::ntdef::ULONG`
- `BusDataType: crate::ntioapi::BUS_DATA_TYPE`
- `BusNumber: winapi::shared::ntdef::ULONG`
- `SlotNumber: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_BUS_DATA`



## ntapi::ntexapi::SYSDBG_COMMAND

*Type Alias*: `u32`



## ntapi::ntexapi::SYSDBG_CONTROL_SPACE

*Struct*

**Fields:**
- `Address: winapi::shared::basetsd::ULONG64`
- `Buffer: winapi::shared::ntdef::PVOID`
- `Request: winapi::shared::ntdef::ULONG`
- `Processor: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_CONTROL_SPACE`



## ntapi::ntexapi::SYSDBG_IO_SPACE

*Struct*

**Fields:**
- `Address: winapi::shared::basetsd::ULONG64`
- `Buffer: winapi::shared::ntdef::PVOID`
- `Request: winapi::shared::ntdef::ULONG`
- `InterfaceType: crate::ntioapi::INTERFACE_TYPE`
- `BusNumber: winapi::shared::ntdef::ULONG`
- `AddressSpace: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_IO_SPACE`



## ntapi::ntexapi::SYSDBG_LIVEDUMP_CONTROL

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `BugCheckCode: winapi::shared::ntdef::ULONG`
- `BugCheckParam1: winapi::shared::basetsd::ULONG_PTR`
- `BugCheckParam2: winapi::shared::basetsd::ULONG_PTR`
- `BugCheckParam3: winapi::shared::basetsd::ULONG_PTR`
- `BugCheckParam4: winapi::shared::basetsd::ULONG_PTR`
- `DumpFileHandle: winapi::shared::ntdef::HANDLE`
- `CancelEventHandle: winapi::shared::ntdef::HANDLE`
- `Flags: SYSDBG_LIVEDUMP_CONTROL_FLAGS`
- `AddPagesControl: SYSDBG_LIVEDUMP_CONTROL_ADDPAGES`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_LIVEDUMP_CONTROL`



## ntapi::ntexapi::SYSDBG_LIVEDUMP_CONTROL_ADDPAGES

*Struct*

**Fields:**
- `AsUlong: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn HypervisorPages(self: &Self) -> ULONG`
- `fn set_HypervisorPages(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_LIVEDUMP_CONTROL_ADDPAGES`



## ntapi::ntexapi::SYSDBG_LIVEDUMP_CONTROL_FLAGS

*Struct*

**Fields:**
- `AsUlong: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn UseDumpStorageStack(self: &Self) -> ULONG`
- `fn set_UseDumpStorageStack(self: & mut Self, val: ULONG)`
- `fn CompressMemoryPagesData(self: &Self) -> ULONG`
- `fn set_CompressMemoryPagesData(self: & mut Self, val: ULONG)`
- `fn IncludeUserSpaceMemoryPages(self: &Self) -> ULONG`
- `fn set_IncludeUserSpaceMemoryPages(self: & mut Self, val: ULONG)`
- `fn AbortIfMemoryPressure(self: &Self) -> ULONG`
- `fn set_AbortIfMemoryPressure(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_LIVEDUMP_CONTROL_FLAGS`



## ntapi::ntexapi::SYSDBG_LIVEDUMP_CONTROL_VERSION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::SYSDBG_MSR

*Struct*

**Fields:**
- `Msr: winapi::shared::ntdef::ULONG`
- `Data: winapi::shared::basetsd::ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_MSR`



## ntapi::ntexapi::SYSDBG_PHYSICAL

*Struct*

**Fields:**
- `Address: winapi::shared::ntdef::PHYSICAL_ADDRESS`
- `Buffer: winapi::shared::ntdef::PVOID`
- `Request: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_PHYSICAL`



## ntapi::ntexapi::SYSDBG_TRIAGE_DUMP

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `BugCheckCode: winapi::shared::ntdef::ULONG`
- `BugCheckParam1: winapi::shared::basetsd::ULONG_PTR`
- `BugCheckParam2: winapi::shared::basetsd::ULONG_PTR`
- `BugCheckParam3: winapi::shared::basetsd::ULONG_PTR`
- `BugCheckParam4: winapi::shared::basetsd::ULONG_PTR`
- `ProcessHandles: winapi::shared::ntdef::ULONG`
- `ThreadHandles: winapi::shared::ntdef::ULONG`
- `Handles: winapi::shared::ntdef::PHANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_TRIAGE_DUMP`



## ntapi::ntexapi::SYSDBG_VIRTUAL

*Struct*

**Fields:**
- `Address: winapi::shared::ntdef::PVOID`
- `Buffer: winapi::shared::ntdef::PVOID`
- `Request: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSDBG_VIRTUAL`



## ntapi::ntexapi::SYSTEM_ACPI_AUDIT_INFORMATION

*Struct*

**Fields:**
- `RsdpCount: winapi::shared::ntdef::ULONG`
- `Bitfields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn SameRsdt(self: &Self) -> ULONG`
- `fn set_SameRsdt(self: & mut Self, val: ULONG)`
- `fn SlicPresent(self: &Self) -> ULONG`
- `fn set_SlicPresent(self: & mut Self, val: ULONG)`
- `fn SlicDifferent(self: &Self) -> ULONG`
- `fn set_SlicDifferent(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ACPI_AUDIT_INFORMATION`



## ntapi::ntexapi::SYSTEM_ACTIVITY_MODERATION_APP_TYPE

*Type Alias*: `u32`



## ntapi::ntexapi::SYSTEM_ACTIVITY_MODERATION_INFO

*Struct*

**Fields:**
- `Identifier: winapi::shared::ntdef::UNICODE_STRING`
- `ModerationState: SYSTEM_ACTIVITY_MODERATION_STATE`
- `AppType: SYSTEM_ACTIVITY_MODERATION_APP_TYPE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ACTIVITY_MODERATION_INFO`



## ntapi::ntexapi::SYSTEM_ACTIVITY_MODERATION_STATE

*Type Alias*: `u32`



## ntapi::ntexapi::SYSTEM_ACTIVITY_MODERATION_USER_SETTINGS

*Struct*

**Fields:**
- `UserKeyHandle: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ACTIVITY_MODERATION_USER_SETTINGS`



## ntapi::ntexapi::SYSTEM_BASICPROCESS_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `UniqueProcessId: winapi::shared::ntdef::HANDLE`
- `InheritedFromUniqueProcessId: winapi::shared::ntdef::HANDLE`
- `SequenceNumber: winapi::shared::basetsd::ULONG64`
- `ImageName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BASICPROCESS_INFORMATION`



## ntapi::ntexapi::SYSTEM_BASIC_INFORMATION

*Struct*

**Fields:**
- `Reserved: winapi::shared::ntdef::ULONG`
- `TimerResolution: winapi::shared::ntdef::ULONG`
- `PageSize: winapi::shared::ntdef::ULONG`
- `NumberOfPhysicalPages: winapi::shared::ntdef::ULONG`
- `LowestPhysicalPageNumber: winapi::shared::ntdef::ULONG`
- `HighestPhysicalPageNumber: winapi::shared::ntdef::ULONG`
- `AllocationGranularity: winapi::shared::ntdef::ULONG`
- `MinimumUserModeAddress: winapi::shared::basetsd::ULONG_PTR`
- `MaximumUserModeAddress: winapi::shared::basetsd::ULONG_PTR`
- `ActiveProcessorsAffinityMask: winapi::shared::basetsd::ULONG_PTR`
- `NumberOfProcessors: winapi::shared::ntdef::CCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BASIC_INFORMATION`



## ntapi::ntexapi::SYSTEM_BASIC_PERFORMANCE_INFORMATION

*Struct*

**Fields:**
- `AvailablePages: winapi::shared::basetsd::SIZE_T`
- `CommittedPages: winapi::shared::basetsd::SIZE_T`
- `CommitLimit: winapi::shared::basetsd::SIZE_T`
- `PeakCommitment: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BASIC_PERFORMANCE_INFORMATION`



## ntapi::ntexapi::SYSTEM_BASIC_WORKING_SET_INFORMATION

*Struct*

**Fields:**
- `CurrentSize: winapi::shared::basetsd::SIZE_T`
- `PeakSize: winapi::shared::basetsd::SIZE_T`
- `PageFaultCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BASIC_WORKING_SET_INFORMATION`



## ntapi::ntexapi::SYSTEM_BIGPOOL_ENTRY

*Struct*

**Fields:**
- `u1: SYSTEM_BIGPOOL_ENTRY_u1`
- `SizeInBytes: winapi::shared::basetsd::SIZE_T`
- `u2: SYSTEM_BIGPOOL_ENTRY_u2`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BIGPOOL_ENTRY`



## ntapi::ntexapi::SYSTEM_BIGPOOL_ENTRY_u1

*Union*

**Fields:**
- `VirtualAddress: winapi::shared::ntdef::PVOID`
- `Bitfields: winapi::shared::basetsd::ULONG_PTR`

**Methods:**

- `fn NonPaged(self: &Self) -> ULONG_PTR`
- `fn set_NonPaged(self: & mut Self, val: ULONG_PTR)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BIGPOOL_ENTRY_u1`



## ntapi::ntexapi::SYSTEM_BIGPOOL_ENTRY_u2

*Union*

**Fields:**
- `Tag: [winapi::shared::ntdef::UCHAR; 4]`
- `TagUlong: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BIGPOOL_ENTRY_u2`



## ntapi::ntexapi::SYSTEM_BIGPOOL_INFORMATION

*Struct*

**Fields:**
- `Count: winapi::shared::ntdef::ULONG`
- `AllocatedInfo: [SYSTEM_BIGPOOL_ENTRY; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BIGPOOL_INFORMATION`



## ntapi::ntexapi::SYSTEM_BOOT_ENVIRONMENT_INFORMATION

*Struct*

**Fields:**
- `BootIdentifier: winapi::shared::guiddef::GUID`
- `FirmwareType: winapi::um::winnt::FIRMWARE_TYPE`
- `BootFlags: winapi::shared::ntdef::ULONGLONG`

**Methods:**

- `fn DbgMenuOsSelection(self: &Self) -> ULONGLONG`
- `fn set_DbgMenuOsSelection(self: & mut Self, val: ULONGLONG)`
- `fn DbgHiberBoot(self: &Self) -> ULONGLONG`
- `fn set_DbgHiberBoot(self: & mut Self, val: ULONGLONG)`
- `fn DbgSoftBoot(self: &Self) -> ULONGLONG`
- `fn set_DbgSoftBoot(self: & mut Self, val: ULONGLONG)`
- `fn DbgMeasuredLaunch(self: &Self) -> ULONGLONG`
- `fn set_DbgMeasuredLaunch(self: & mut Self, val: ULONGLONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BOOT_ENVIRONMENT_INFORMATION`



## ntapi::ntexapi::SYSTEM_BOOT_GRAPHICS_INFORMATION

*Struct*

**Fields:**
- `FrameBuffer: winapi::shared::ntdef::LARGE_INTEGER`
- `Width: winapi::shared::ntdef::ULONG`
- `Height: winapi::shared::ntdef::ULONG`
- `PixelStride: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `Format: SYSTEM_PIXEL_FORMAT`
- `DisplayRotation: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BOOT_GRAPHICS_INFORMATION`



## ntapi::ntexapi::SYSTEM_BOOT_LOGO_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `BitmapOffset: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_BOOT_LOGO_INFORMATION`



## ntapi::ntexapi::SYSTEM_CALL_COUNT_INFORMATION

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `NumberOfTables: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CALL_COUNT_INFORMATION`



## ntapi::ntexapi::SYSTEM_CALL_TIME_INFORMATION

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `TotalCalls: winapi::shared::ntdef::ULONG`
- `TimeOfCalls: [winapi::shared::ntdef::LARGE_INTEGER; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CALL_TIME_INFORMATION`



## ntapi::ntexapi::SYSTEM_CODEINTEGRITYPOLICY_INFORMATION

*Struct*

**Fields:**
- `Options: winapi::shared::ntdef::ULONG`
- `HVCIOptions: winapi::shared::ntdef::ULONG`
- `Version: winapi::shared::ntdef::ULONGLONG`
- `PolicyGuid: winapi::shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CODEINTEGRITYPOLICY_INFORMATION`



## ntapi::ntexapi::SYSTEM_CODEINTEGRITYVERIFICATION_INFORMATION

*Struct*

**Fields:**
- `FileHandle: winapi::shared::ntdef::HANDLE`
- `ImageSize: winapi::shared::ntdef::ULONG`
- `Image: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CODEINTEGRITYVERIFICATION_INFORMATION`



## ntapi::ntexapi::SYSTEM_CODEINTEGRITY_CERTIFICATE_INFORMATION

*Struct*

**Fields:**
- `ImageFile: winapi::shared::ntdef::HANDLE`
- `Type: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CODEINTEGRITY_CERTIFICATE_INFORMATION`



## ntapi::ntexapi::SYSTEM_CODEINTEGRITY_INFORMATION

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `CodeIntegrityOptions: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CODEINTEGRITY_INFORMATION`



## ntapi::ntexapi::SYSTEM_CODEINTEGRITY_UNLOCK_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `UnlockId: [winapi::shared::ntdef::UCHAR; 32]`

**Methods:**

- `fn Locked(self: &Self) -> ULONG`
- `fn set_Locked(self: & mut Self, val: ULONG)`
- `fn Unlockable(self: &Self) -> ULONG`
- `fn set_Unlockable(self: & mut Self, val: ULONG)`
- `fn UnlockApplied(self: &Self) -> ULONG`
- `fn set_UnlockApplied(self: & mut Self, val: ULONG)`
- `fn UnlockIdValid(self: &Self) -> ULONG`
- `fn set_UnlockIdValid(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CODEINTEGRITY_UNLOCK_INFORMATION`



## ntapi::ntexapi::SYSTEM_CONSOLE_INFORMATION

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn DriverLoaded(self: &Self) -> ULONG`
- `fn set_DriverLoaded(self: & mut Self, val: ULONG)`
- `fn Spare(self: &Self) -> ULONG`
- `fn set_Spare(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CONSOLE_INFORMATION`



## ntapi::ntexapi::SYSTEM_CONTEXT_SWITCH_INFORMATION

*Struct*

**Fields:**
- `ContextSwitches: winapi::shared::ntdef::ULONG`
- `FindAny: winapi::shared::ntdef::ULONG`
- `FindLast: winapi::shared::ntdef::ULONG`
- `FindIdeal: winapi::shared::ntdef::ULONG`
- `IdleAny: winapi::shared::ntdef::ULONG`
- `IdleCurrent: winapi::shared::ntdef::ULONG`
- `IdleLast: winapi::shared::ntdef::ULONG`
- `IdleIdeal: winapi::shared::ntdef::ULONG`
- `PreemptAny: winapi::shared::ntdef::ULONG`
- `PreemptCurrent: winapi::shared::ntdef::ULONG`
- `PreemptLast: winapi::shared::ntdef::ULONG`
- `SwitchToIdle: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CONTEXT_SWITCH_INFORMATION`



## ntapi::ntexapi::SYSTEM_CPU_SET_TAG_INFORMATION

*Struct*

**Fields:**
- `Tag: winapi::shared::ntdef::ULONGLONG`
- `CpuSets: [winapi::shared::ntdef::ULONGLONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_CPU_SET_TAG_INFORMATION`



## ntapi::ntexapi::SYSTEM_DEVICE_DATA_INFORMATION

*Struct*

**Fields:**
- `DeviceId: winapi::shared::ntdef::UNICODE_STRING`
- `DataName: winapi::shared::ntdef::UNICODE_STRING`
- `DataType: winapi::shared::ntdef::ULONG`
- `DataBufferLength: winapi::shared::ntdef::ULONG`
- `DataBuffer: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_DEVICE_DATA_INFORMATION`



## ntapi::ntexapi::SYSTEM_DEVICE_INFORMATION

*Struct*

**Fields:**
- `NumberOfDisks: winapi::shared::ntdef::ULONG`
- `NumberOfFloppies: winapi::shared::ntdef::ULONG`
- `NumberOfCdRoms: winapi::shared::ntdef::ULONG`
- `NumberOfTapes: winapi::shared::ntdef::ULONG`
- `NumberOfSerialPorts: winapi::shared::ntdef::ULONG`
- `NumberOfParallelPorts: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_DEVICE_INFORMATION`



## ntapi::ntexapi::SYSTEM_DMA_GUARD_POLICY_INFORMATION

*Struct*

**Fields:**
- `DmaGuardPolicyEnabled: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_DMA_GUARD_POLICY_INFORMATION`



## ntapi::ntexapi::SYSTEM_DPC_BEHAVIOR_INFORMATION

*Struct*

**Fields:**
- `Spare: winapi::shared::ntdef::ULONG`
- `DpcQueueDepth: winapi::shared::ntdef::ULONG`
- `MinimumDpcRate: winapi::shared::ntdef::ULONG`
- `AdjustDpcThreshold: winapi::shared::ntdef::ULONG`
- `IdealDpcRate: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_DPC_BEHAVIOR_INFORMATION`



## ntapi::ntexapi::SYSTEM_ELAM_CERTIFICATE_INFORMATION

*Struct*

**Fields:**
- `ElamDriverFile: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ELAM_CERTIFICATE_INFORMATION`



## ntapi::ntexapi::SYSTEM_ENCLAVE_LAUNCH_CONTROL_INFORMATION

*Struct*

**Fields:**
- `EnclaveLaunchSigner: [winapi::shared::ntdef::UCHAR; 32]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ENCLAVE_LAUNCH_CONTROL_INFORMATION`



## ntapi::ntexapi::SYSTEM_ENERGY_ESTIMATION_CONFIG_INFORMATION

*Struct*

**Fields:**
- `Enabled: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ENERGY_ESTIMATION_CONFIG_INFORMATION`



## ntapi::ntexapi::SYSTEM_EXCEPTION_INFORMATION

*Struct*

**Fields:**
- `AlignmentFixupCount: winapi::shared::ntdef::ULONG`
- `ExceptionDispatchCount: winapi::shared::ntdef::ULONG`
- `FloatingEmulationCount: winapi::shared::ntdef::ULONG`
- `ByteWordEmulationCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_EXCEPTION_INFORMATION`



## ntapi::ntexapi::SYSTEM_EXTENDED_THREAD_INFORMATION

*Struct*

**Fields:**
- `ThreadInfo: SYSTEM_THREAD_INFORMATION`
- `StackBase: winapi::shared::ntdef::PVOID`
- `StackLimit: winapi::shared::ntdef::PVOID`
- `Win32StartAddress: winapi::shared::ntdef::PVOID`
- `TebBase: crate::ntpebteb::PTEB`
- `Reserved2: winapi::shared::basetsd::ULONG_PTR`
- `Reserved3: winapi::shared::basetsd::ULONG_PTR`
- `Reserved4: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_EXTENDED_THREAD_INFORMATION`



## ntapi::ntexapi::SYSTEM_FILECACHE_INFORMATION

*Struct*

**Fields:**
- `CurrentSize: winapi::shared::basetsd::SIZE_T`
- `PeakSize: winapi::shared::basetsd::SIZE_T`
- `PageFaultCount: winapi::shared::ntdef::ULONG`
- `MinimumWorkingSet: winapi::shared::basetsd::SIZE_T`
- `MaximumWorkingSet: winapi::shared::basetsd::SIZE_T`
- `CurrentSizeIncludingTransitionInPages: winapi::shared::basetsd::SIZE_T`
- `PeakSizeIncludingTransitionInPages: winapi::shared::basetsd::SIZE_T`
- `TransitionRePurposeCount: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_FILECACHE_INFORMATION`



## ntapi::ntexapi::SYSTEM_FIRMWARE_TABLE_ACTION

*Type Alias*: `u32`



## ntapi::ntexapi::SYSTEM_FIRMWARE_TABLE_INFORMATION

*Struct*

**Fields:**
- `ProviderSignature: winapi::shared::ntdef::ULONG`
- `Action: SYSTEM_FIRMWARE_TABLE_ACTION`
- `TableID: winapi::shared::ntdef::ULONG`
- `TableBufferLength: winapi::shared::ntdef::ULONG`
- `TableBuffer: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_FIRMWARE_TABLE_INFORMATION`



## ntapi::ntexapi::SYSTEM_FLAGS_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_FLAGS_INFORMATION`



## ntapi::ntexapi::SYSTEM_FLUSH_INFORMATION

*Struct*

**Fields:**
- `SupportedFlushMethods: winapi::shared::ntdef::ULONG`
- `ProcessorCacheFlushSize: winapi::shared::ntdef::ULONG`
- `SystemFlushCapabilities: winapi::shared::ntdef::ULONGLONG`
- `Reserved: [winapi::shared::ntdef::ULONGLONG; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_FLUSH_INFORMATION`



## ntapi::ntexapi::SYSTEM_HANDLE_INFORMATION

*Struct*

**Fields:**
- `NumberOfHandles: winapi::shared::ntdef::ULONG`
- `Handles: [SYSTEM_HANDLE_TABLE_ENTRY_INFO; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_HANDLE_INFORMATION`



## ntapi::ntexapi::SYSTEM_HANDLE_INFORMATION_EX

*Struct*

**Fields:**
- `NumberOfHandles: winapi::shared::basetsd::ULONG_PTR`
- `Reserved: winapi::shared::basetsd::ULONG_PTR`
- `Handles: [SYSTEM_HANDLE_TABLE_ENTRY_INFO_EX; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_HANDLE_INFORMATION_EX`



## ntapi::ntexapi::SYSTEM_HANDLE_TABLE_ENTRY_INFO

*Struct*

**Fields:**
- `UniqueProcessId: winapi::shared::ntdef::USHORT`
- `CreatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `ObjectTypeIndex: winapi::shared::ntdef::UCHAR`
- `HandleAttributes: winapi::shared::ntdef::UCHAR`
- `HandleValue: winapi::shared::ntdef::USHORT`
- `Object: winapi::shared::ntdef::PVOID`
- `GrantedAccess: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_HANDLE_TABLE_ENTRY_INFO`



## ntapi::ntexapi::SYSTEM_HANDLE_TABLE_ENTRY_INFO_EX

*Struct*

**Fields:**
- `Object: winapi::shared::ntdef::PVOID`
- `UniqueProcessId: winapi::shared::basetsd::ULONG_PTR`
- `HandleValue: winapi::shared::basetsd::ULONG_PTR`
- `GrantedAccess: winapi::shared::ntdef::ULONG`
- `CreatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `ObjectTypeIndex: winapi::shared::ntdef::USHORT`
- `HandleAttributes: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_HANDLE_TABLE_ENTRY_INFO_EX`



## ntapi::ntexapi::SYSTEM_HYPERVISOR_DETAIL_INFORMATION

*Struct*

**Fields:**
- `HvVendorAndMaxFunction: HV_DETAILS`
- `HypervisorInterface: HV_DETAILS`
- `HypervisorVersion: HV_DETAILS`
- `HvFeatures: HV_DETAILS`
- `HwFeatures: HV_DETAILS`
- `EnlightenmentInfo: HV_DETAILS`
- `ImplementationLimits: HV_DETAILS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_HYPERVISOR_DETAIL_INFORMATION`



## ntapi::ntexapi::SYSTEM_HYPERVISOR_PROCESSOR_COUNT_INFORMATION

*Struct*

**Fields:**
- `NumberOfLogicalProcessors: winapi::shared::ntdef::ULONG`
- `NumberOfCores: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_HYPERVISOR_PROCESSOR_COUNT_INFORMATION`



## ntapi::ntexapi::SYSTEM_HYPERVISOR_SHARED_PAGE_INFORMATION

*Struct*

**Fields:**
- `HypervisorSharedUserVa: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_HYPERVISOR_SHARED_PAGE_INFORMATION`



## ntapi::ntexapi::SYSTEM_IMAGE_FILE_EXECUTION_OPTIONS_INFORMATION

*Struct*

**Fields:**
- `FlagsToEnable: winapi::shared::ntdef::ULONG`
- `FlagsToDisable: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_IMAGE_FILE_EXECUTION_OPTIONS_INFORMATION`



## ntapi::ntexapi::SYSTEM_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntexapi::SYSTEM_INTERRUPT_CPU_SET_INFORMATION

*Struct*

**Fields:**
- `Gsiv: winapi::shared::ntdef::ULONG`
- `Group: winapi::shared::ntdef::USHORT`
- `CpuSets: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_INTERRUPT_CPU_SET_INFORMATION`



## ntapi::ntexapi::SYSTEM_INTERRUPT_INFORMATION

*Struct*

**Fields:**
- `ContextSwitches: winapi::shared::ntdef::ULONG`
- `DpcCount: winapi::shared::ntdef::ULONG`
- `DpcRate: winapi::shared::ntdef::ULONG`
- `TimeIncrement: winapi::shared::ntdef::ULONG`
- `DpcBypassCount: winapi::shared::ntdef::ULONG`
- `ApcBypassCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_INTERRUPT_INFORMATION`



## ntapi::ntexapi::SYSTEM_ISOLATED_USER_MODE_INFORMATION

*Struct*

**Fields:**
- `Bitfields1: winapi::shared::ntdef::BOOLEAN`
- `Bitfields2: winapi::shared::ntdef::BOOLEAN`
- `Spare0: [winapi::shared::ntdef::BOOLEAN; 6]`
- `Spare1: winapi::shared::ntdef::ULONGLONG`

**Methods:**

- `fn SecureKernelRunning(self: &Self) -> BOOLEAN`
- `fn set_SecureKernelRunning(self: & mut Self, val: BOOLEAN)`
- `fn HvciEnabled(self: &Self) -> BOOLEAN`
- `fn set_HvciEnabled(self: & mut Self, val: BOOLEAN)`
- `fn HvciStrictMode(self: &Self) -> BOOLEAN`
- `fn set_HvciStrictMode(self: & mut Self, val: BOOLEAN)`
- `fn DebugEnabled(self: &Self) -> BOOLEAN`
- `fn set_DebugEnabled(self: & mut Self, val: BOOLEAN)`
- `fn FirmwarePageProtection(self: &Self) -> BOOLEAN`
- `fn set_FirmwarePageProtection(self: & mut Self, val: BOOLEAN)`
- `fn EncryptionKeyAvailable(self: &Self) -> BOOLEAN`
- `fn set_EncryptionKeyAvailable(self: & mut Self, val: BOOLEAN)`
- `fn SpareFlags(self: &Self) -> BOOLEAN`
- `fn set_SpareFlags(self: & mut Self, val: BOOLEAN)`
- `fn TrustletRunning(self: &Self) -> BOOLEAN`
- `fn set_TrustletRunning(self: & mut Self, val: BOOLEAN)`
- `fn SpareFlags2(self: &Self) -> BOOLEAN`
- `fn set_SpareFlags2(self: & mut Self, val: BOOLEAN)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ISOLATED_USER_MODE_INFORMATION`



## ntapi::ntexapi::SYSTEM_KERNEL_DEBUGGER_INFORMATION

*Struct*

**Fields:**
- `KernelDebuggerEnabled: winapi::shared::ntdef::BOOLEAN`
- `KernelDebuggerNotPresent: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_KERNEL_DEBUGGER_INFORMATION`



## ntapi::ntexapi::SYSTEM_KERNEL_DEBUGGER_INFORMATION_EX

*Struct*

**Fields:**
- `DebuggerAllowed: winapi::shared::ntdef::BOOLEAN`
- `DebuggerEnabled: winapi::shared::ntdef::BOOLEAN`
- `DebuggerPresent: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_KERNEL_DEBUGGER_INFORMATION_EX`



## ntapi::ntexapi::SYSTEM_KERNEL_VA_SHADOW_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn KvaShadowEnabled(self: &Self) -> ULONG`
- `fn set_KvaShadowEnabled(self: & mut Self, val: ULONG)`
- `fn KvaShadowUserGlobal(self: &Self) -> ULONG`
- `fn set_KvaShadowUserGlobal(self: & mut Self, val: ULONG)`
- `fn KvaShadowPcid(self: &Self) -> ULONG`
- `fn set_KvaShadowPcid(self: & mut Self, val: ULONG)`
- `fn KvaShadowInvpcid(self: &Self) -> ULONG`
- `fn set_KvaShadowInvpcid(self: & mut Self, val: ULONG)`
- `fn KvaShadowRequired(self: &Self) -> ULONG`
- `fn set_KvaShadowRequired(self: & mut Self, val: ULONG)`
- `fn KvaShadowRequiredAvailable(self: &Self) -> ULONG`
- `fn set_KvaShadowRequiredAvailable(self: & mut Self, val: ULONG)`
- `fn InvalidPteBit(self: &Self) -> ULONG`
- `fn set_InvalidPteBit(self: & mut Self, val: ULONG)`
- `fn L1DataCacheFlushSupported(self: &Self) -> ULONG`
- `fn set_L1DataCacheFlushSupported(self: & mut Self, val: ULONG)`
- `fn L1TerminalFaultMitigationPresent(self: &Self) -> ULONG`
- `fn set_L1TerminalFaultMitigationPresent(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_KERNEL_VA_SHADOW_INFORMATION`



## ntapi::ntexapi::SYSTEM_LEGACY_DRIVER_INFORMATION

*Struct*

**Fields:**
- `VetoType: winapi::shared::ntdef::ULONG`
- `VetoList: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_LEGACY_DRIVER_INFORMATION`



## ntapi::ntexapi::SYSTEM_LOOKASIDE_INFORMATION

*Struct*

**Fields:**
- `CurrentDepth: winapi::shared::ntdef::USHORT`
- `MaximumDepth: winapi::shared::ntdef::USHORT`
- `TotalAllocates: winapi::shared::ntdef::ULONG`
- `AllocateMisses: winapi::shared::ntdef::ULONG`
- `TotalFrees: winapi::shared::ntdef::ULONG`
- `FreeMisses: winapi::shared::ntdef::ULONG`
- `Type: winapi::shared::ntdef::ULONG`
- `Tag: winapi::shared::ntdef::ULONG`
- `Size: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_LOOKASIDE_INFORMATION`



## ntapi::ntexapi::SYSTEM_LOW_PRIORITY_IO_INFORMATION

*Struct*

**Fields:**
- `LowPriReadOperations: winapi::shared::ntdef::ULONG`
- `LowPriWriteOperations: winapi::shared::ntdef::ULONG`
- `KernelBumpedToNormalOperations: winapi::shared::ntdef::ULONG`
- `LowPriPagingReadOperations: winapi::shared::ntdef::ULONG`
- `KernelPagingReadsBumpedToNormal: winapi::shared::ntdef::ULONG`
- `LowPriPagingWriteOperations: winapi::shared::ntdef::ULONG`
- `KernelPagingWritesBumpedToNormal: winapi::shared::ntdef::ULONG`
- `BoostedIrpCount: winapi::shared::ntdef::ULONG`
- `BoostedPagingIrpCount: winapi::shared::ntdef::ULONG`
- `BlanketBoostCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_LOW_PRIORITY_IO_INFORMATION`



## ntapi::ntexapi::SYSTEM_MANUFACTURING_INFORMATION

*Struct*

**Fields:**
- `Options: winapi::shared::ntdef::ULONG`
- `ProfileName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_MANUFACTURING_INFORMATION`



## ntapi::ntexapi::SYSTEM_MEMORY_CHANNEL_INFORMATION

*Struct*

**Fields:**
- `ChannelNumber: winapi::shared::ntdef::ULONG`
- `ChannelHeatIndex: winapi::shared::ntdef::ULONG`
- `TotalPageCount: winapi::shared::ntdef::ULONGLONG`
- `ZeroPageCount: winapi::shared::ntdef::ULONGLONG`
- `FreePageCount: winapi::shared::ntdef::ULONGLONG`
- `StandbyPageCount: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_MEMORY_CHANNEL_INFORMATION`



## ntapi::ntexapi::SYSTEM_MEMORY_LIST_COMMAND

*Type Alias*: `u32`



## ntapi::ntexapi::SYSTEM_MEMORY_LIST_INFORMATION

*Struct*

**Fields:**
- `ZeroPageCount: winapi::shared::basetsd::ULONG_PTR`
- `FreePageCount: winapi::shared::basetsd::ULONG_PTR`
- `ModifiedPageCount: winapi::shared::basetsd::ULONG_PTR`
- `ModifiedNoWritePageCount: winapi::shared::basetsd::ULONG_PTR`
- `BadPageCount: winapi::shared::basetsd::ULONG_PTR`
- `PageCountByPriority: [winapi::shared::basetsd::ULONG_PTR; 8]`
- `RepurposedPagesByPriority: [winapi::shared::basetsd::ULONG_PTR; 8]`
- `ModifiedPageCountPageFile: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_MEMORY_LIST_INFORMATION`



## ntapi::ntexapi::SYSTEM_MEMORY_TOPOLOGY_INFORMATION

*Struct*

**Fields:**
- `NumberOfRuns: winapi::shared::ntdef::ULONGLONG`
- `NumberOfNodes: winapi::shared::ntdef::ULONG`
- `NumberOfChannels: winapi::shared::ntdef::ULONG`
- `Run: [PHYSICAL_CHANNEL_RUN; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_MEMORY_TOPOLOGY_INFORMATION`



## ntapi::ntexapi::SYSTEM_MEMORY_USAGE_INFORMATION

*Struct*

**Fields:**
- `TotalPhysicalBytes: winapi::shared::ntdef::ULONGLONG`
- `AvailableBytes: winapi::shared::ntdef::ULONGLONG`
- `ResidentAvailableBytes: winapi::shared::ntdef::LONGLONG`
- `CommittedBytes: winapi::shared::ntdef::ULONGLONG`
- `SharedCommittedBytes: winapi::shared::ntdef::ULONGLONG`
- `CommitLimitBytes: winapi::shared::ntdef::ULONGLONG`
- `PeakCommitmentBytes: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_MEMORY_USAGE_INFORMATION`



## ntapi::ntexapi::SYSTEM_OBJECTTYPE_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `NumberOfObjects: winapi::shared::ntdef::ULONG`
- `NumberOfHandles: winapi::shared::ntdef::ULONG`
- `TypeIndex: winapi::shared::ntdef::ULONG`
- `InvalidAttributes: winapi::shared::ntdef::ULONG`
- `GenericMapping: winapi::um::winnt::GENERIC_MAPPING`
- `ValidAccessMask: winapi::shared::ntdef::ULONG`
- `PoolType: winapi::shared::ntdef::ULONG`
- `SecurityRequired: winapi::shared::ntdef::BOOLEAN`
- `WaitableObject: winapi::shared::ntdef::BOOLEAN`
- `TypeName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_OBJECTTYPE_INFORMATION`



## ntapi::ntexapi::SYSTEM_OBJECT_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `Object: winapi::shared::ntdef::PVOID`
- `CreatorUniqueProcess: winapi::shared::ntdef::HANDLE`
- `CreatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `Flags: winapi::shared::ntdef::USHORT`
- `PointerCount: winapi::shared::ntdef::LONG`
- `HandleCount: winapi::shared::ntdef::LONG`
- `PagedPoolCharge: winapi::shared::ntdef::ULONG`
- `NonPagedPoolCharge: winapi::shared::ntdef::ULONG`
- `ExclusiveProcessId: winapi::shared::ntdef::HANDLE`
- `SecurityDescriptor: winapi::shared::ntdef::PVOID`
- `NameInfo: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_OBJECT_INFORMATION`



## ntapi::ntexapi::SYSTEM_PAGEFILE_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `TotalSize: winapi::shared::ntdef::ULONG`
- `TotalInUse: winapi::shared::ntdef::ULONG`
- `PeakUsage: winapi::shared::ntdef::ULONG`
- `PageFileName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PAGEFILE_INFORMATION`



## ntapi::ntexapi::SYSTEM_PAGEFILE_INFORMATION_EX

*Struct*

**Fields:**
- `Info: SYSTEM_PAGEFILE_INFORMATION`
- `MinimumSize: winapi::shared::ntdef::ULONG`
- `MaximumSize: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PAGEFILE_INFORMATION_EX`



## ntapi::ntexapi::SYSTEM_PERFORMANCE_INFORMATION

*Struct*

**Fields:**
- `IdleProcessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `IoReadTransferCount: winapi::shared::ntdef::LARGE_INTEGER`
- `IoWriteTransferCount: winapi::shared::ntdef::LARGE_INTEGER`
- `IoOtherTransferCount: winapi::shared::ntdef::LARGE_INTEGER`
- `IoReadOperationCount: winapi::shared::ntdef::ULONG`
- `IoWriteOperationCount: winapi::shared::ntdef::ULONG`
- `IoOtherOperationCount: winapi::shared::ntdef::ULONG`
- `AvailablePages: winapi::shared::ntdef::ULONG`
- `CommittedPages: winapi::shared::ntdef::ULONG`
- `CommitLimit: winapi::shared::ntdef::ULONG`
- `PeakCommitment: winapi::shared::ntdef::ULONG`
- `PageFaultCount: winapi::shared::ntdef::ULONG`
- `CopyOnWriteCount: winapi::shared::ntdef::ULONG`
- `TransitionCount: winapi::shared::ntdef::ULONG`
- `CacheTransitionCount: winapi::shared::ntdef::ULONG`
- `DemandZeroCount: winapi::shared::ntdef::ULONG`
- `PageReadCount: winapi::shared::ntdef::ULONG`
- `PageReadIoCount: winapi::shared::ntdef::ULONG`
- `CacheReadCount: winapi::shared::ntdef::ULONG`
- `CacheIoCount: winapi::shared::ntdef::ULONG`
- `DirtyPagesWriteCount: winapi::shared::ntdef::ULONG`
- `DirtyWriteIoCount: winapi::shared::ntdef::ULONG`
- `MappedPagesWriteCount: winapi::shared::ntdef::ULONG`
- `MappedWriteIoCount: winapi::shared::ntdef::ULONG`
- `PagedPoolPages: winapi::shared::ntdef::ULONG`
- `NonPagedPoolPages: winapi::shared::ntdef::ULONG`
- `PagedPoolAllocs: winapi::shared::ntdef::ULONG`
- `PagedPoolFrees: winapi::shared::ntdef::ULONG`
- `NonPagedPoolAllocs: winapi::shared::ntdef::ULONG`
- `NonPagedPoolFrees: winapi::shared::ntdef::ULONG`
- `FreeSystemPtes: winapi::shared::ntdef::ULONG`
- `ResidentSystemCodePage: winapi::shared::ntdef::ULONG`
- `TotalSystemDriverPages: winapi::shared::ntdef::ULONG`
- `TotalSystemCodePages: winapi::shared::ntdef::ULONG`
- `NonPagedPoolLookasideHits: winapi::shared::ntdef::ULONG`
- `PagedPoolLookasideHits: winapi::shared::ntdef::ULONG`
- `AvailablePagedPoolPages: winapi::shared::ntdef::ULONG`
- `ResidentSystemCachePage: winapi::shared::ntdef::ULONG`
- `ResidentPagedPoolPage: winapi::shared::ntdef::ULONG`
- `ResidentSystemDriverPage: winapi::shared::ntdef::ULONG`
- `CcFastReadNoWait: winapi::shared::ntdef::ULONG`
- `CcFastReadWait: winapi::shared::ntdef::ULONG`
- `CcFastReadResourceMiss: winapi::shared::ntdef::ULONG`
- `CcFastReadNotPossible: winapi::shared::ntdef::ULONG`
- `CcFastMdlReadNoWait: winapi::shared::ntdef::ULONG`
- `CcFastMdlReadWait: winapi::shared::ntdef::ULONG`
- `CcFastMdlReadResourceMiss: winapi::shared::ntdef::ULONG`
- `CcFastMdlReadNotPossible: winapi::shared::ntdef::ULONG`
- `CcMapDataNoWait: winapi::shared::ntdef::ULONG`
- `CcMapDataWait: winapi::shared::ntdef::ULONG`
- `CcMapDataNoWaitMiss: winapi::shared::ntdef::ULONG`
- `CcMapDataWaitMiss: winapi::shared::ntdef::ULONG`
- `CcPinMappedDataCount: winapi::shared::ntdef::ULONG`
- `CcPinReadNoWait: winapi::shared::ntdef::ULONG`
- `CcPinReadWait: winapi::shared::ntdef::ULONG`
- `CcPinReadNoWaitMiss: winapi::shared::ntdef::ULONG`
- `CcPinReadWaitMiss: winapi::shared::ntdef::ULONG`
- `CcCopyReadNoWait: winapi::shared::ntdef::ULONG`
- `CcCopyReadWait: winapi::shared::ntdef::ULONG`
- `CcCopyReadNoWaitMiss: winapi::shared::ntdef::ULONG`
- `CcCopyReadWaitMiss: winapi::shared::ntdef::ULONG`
- `CcMdlReadNoWait: winapi::shared::ntdef::ULONG`
- `CcMdlReadWait: winapi::shared::ntdef::ULONG`
- `CcMdlReadNoWaitMiss: winapi::shared::ntdef::ULONG`
- `CcMdlReadWaitMiss: winapi::shared::ntdef::ULONG`
- `CcReadAheadIos: winapi::shared::ntdef::ULONG`
- `CcLazyWriteIos: winapi::shared::ntdef::ULONG`
- `CcLazyWritePages: winapi::shared::ntdef::ULONG`
- `CcDataFlushes: winapi::shared::ntdef::ULONG`
- `CcDataPages: winapi::shared::ntdef::ULONG`
- `ContextSwitches: winapi::shared::ntdef::ULONG`
- `FirstLevelTbFills: winapi::shared::ntdef::ULONG`
- `SecondLevelTbFills: winapi::shared::ntdef::ULONG`
- `SystemCalls: winapi::shared::ntdef::ULONG`
- `CcTotalDirtyPages: winapi::shared::ntdef::ULONGLONG`
- `CcDirtyPageThreshold: winapi::shared::ntdef::ULONGLONG`
- `ResidentAvailablePages: winapi::shared::ntdef::LONGLONG`
- `SharedCommittedPages: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PERFORMANCE_INFORMATION`



## ntapi::ntexapi::SYSTEM_PHYSICAL_MEMORY_INFORMATION

*Struct*

**Fields:**
- `TotalPhysicalBytes: winapi::shared::ntdef::ULONGLONG`
- `LowestPhysicalAddress: winapi::shared::ntdef::ULONGLONG`
- `HighestPhysicalAddress: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PHYSICAL_MEMORY_INFORMATION`



## ntapi::ntexapi::SYSTEM_PIXEL_FORMAT

*Type Alias*: `u32`



## ntapi::ntexapi::SYSTEM_PLATFORM_BINARY_INFORMATION

*Struct*

**Fields:**
- `PhysicalAddress: winapi::shared::basetsd::ULONG64`
- `HandoffBuffer: winapi::shared::ntdef::PVOID`
- `CommandLineBuffer: winapi::shared::ntdef::PVOID`
- `HandoffBufferSize: winapi::shared::ntdef::ULONG`
- `CommandLineBufferSize: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PLATFORM_BINARY_INFORMATION`



## ntapi::ntexapi::SYSTEM_POOLTAG

*Struct*

**Fields:**
- `u: SYSTEM_POOLTAG_u`
- `PagedAllocs: winapi::shared::ntdef::ULONG`
- `PagedFrees: winapi::shared::ntdef::ULONG`
- `PagedUsed: winapi::shared::basetsd::SIZE_T`
- `NonPagedAllocs: winapi::shared::ntdef::ULONG`
- `NonPagedFrees: winapi::shared::ntdef::ULONG`
- `NonPagedUsed: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POOLTAG`



## ntapi::ntexapi::SYSTEM_POOLTAG_INFORMATION

*Struct*

**Fields:**
- `Count: winapi::shared::ntdef::ULONG`
- `TagInfo: [SYSTEM_POOLTAG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POOLTAG_INFORMATION`



## ntapi::ntexapi::SYSTEM_POOLTAG_u

*Union*

**Fields:**
- `Tag: [winapi::shared::ntdef::UCHAR; 4]`
- `TagUlong: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POOLTAG_u`



## ntapi::ntexapi::SYSTEM_POOL_ENTRY

*Struct*

**Fields:**
- `Allocated: winapi::shared::ntdef::BOOLEAN`
- `Spare0: winapi::shared::ntdef::BOOLEAN`
- `AllocatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `Size: winapi::shared::ntdef::ULONG`
- `u: SYSTEM_POOL_ENTRY_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POOL_ENTRY`



## ntapi::ntexapi::SYSTEM_POOL_ENTRY_u

*Union*

**Fields:**
- `Tag: [winapi::shared::ntdef::UCHAR; 4]`
- `TagUlong: winapi::shared::ntdef::ULONG`
- `ProcessChargedQuota: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POOL_ENTRY_u`



## ntapi::ntexapi::SYSTEM_POOL_INFORMATION

*Struct*

**Fields:**
- `TotalSize: winapi::shared::basetsd::SIZE_T`
- `FirstEntry: winapi::shared::ntdef::PVOID`
- `EntryOverhead: winapi::shared::ntdef::USHORT`
- `PoolTagPresent: winapi::shared::ntdef::BOOLEAN`
- `Spare0: winapi::shared::ntdef::BOOLEAN`
- `NumberOfEntries: winapi::shared::ntdef::ULONG`
- `Entries: [SYSTEM_POOL_ENTRY; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_POOL_INFORMATION`



## ntapi::ntexapi::SYSTEM_PORTABLE_WORKSPACE_EFI_LAUNCHER_INFORMATION

*Struct*

**Fields:**
- `EfiLauncherEnabled: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PORTABLE_WORKSPACE_EFI_LAUNCHER_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_CYCLE_STATS_INFORMATION

*Struct*

**Fields:**
- `Cycles: [[winapi::shared::ntdef::ULONGLONG; 4]; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_CYCLE_STATS_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_FEATURES_INFORMATION

*Struct*

**Fields:**
- `ProcessorFeatureBits: winapi::shared::ntdef::ULONGLONG`
- `Reserved: [winapi::shared::ntdef::ULONGLONG; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_FEATURES_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_IDLE_CYCLE_TIME_INFORMATION

*Struct*

**Fields:**
- `CycleTime: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_IDLE_CYCLE_TIME_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_IDLE_INFORMATION

*Struct*

**Fields:**
- `IdleTime: winapi::shared::ntdef::ULONGLONG`
- `C1Time: winapi::shared::ntdef::ULONGLONG`
- `C2Time: winapi::shared::ntdef::ULONGLONG`
- `C3Time: winapi::shared::ntdef::ULONGLONG`
- `C1Transitions: winapi::shared::ntdef::ULONG`
- `C2Transitions: winapi::shared::ntdef::ULONG`
- `C3Transitions: winapi::shared::ntdef::ULONG`
- `Padding: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_IDLE_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_INFORMATION

*Struct*

**Fields:**
- `ProcessorArchitecture: winapi::shared::ntdef::USHORT`
- `ProcessorLevel: winapi::shared::ntdef::USHORT`
- `ProcessorRevision: winapi::shared::ntdef::USHORT`
- `MaximumProcessors: winapi::shared::ntdef::USHORT`
- `ProcessorFeatureBits: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_PERFORMANCE_DISTRIBUTION

*Struct*

**Fields:**
- `ProcessorCount: winapi::shared::ntdef::ULONG`
- `Offsets: [winapi::shared::ntdef::ULONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_PERFORMANCE_DISTRIBUTION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT

*Struct*

**Fields:**
- `Hits: winapi::shared::ntdef::ULONGLONG`
- `PercentFrequency: winapi::shared::ntdef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT`



## ntapi::ntexapi::SYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT_WIN8

*Struct*

**Fields:**
- `Hits: winapi::shared::ntdef::ULONG`
- `PercentFrequency: winapi::shared::ntdef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT_WIN8`



## ntapi::ntexapi::SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION

*Struct*

**Fields:**
- `IdleTime: winapi::shared::ntdef::LARGE_INTEGER`
- `KernelTime: winapi::shared::ntdef::LARGE_INTEGER`
- `UserTime: winapi::shared::ntdef::LARGE_INTEGER`
- `DpcTime: winapi::shared::ntdef::LARGE_INTEGER`
- `InterruptTime: winapi::shared::ntdef::LARGE_INTEGER`
- `InterruptCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION_EX

*Struct*

**Fields:**
- `IdleTime: winapi::shared::ntdef::LARGE_INTEGER`
- `KernelTime: winapi::shared::ntdef::LARGE_INTEGER`
- `UserTime: winapi::shared::ntdef::LARGE_INTEGER`
- `DpcTime: winapi::shared::ntdef::LARGE_INTEGER`
- `InterruptTime: winapi::shared::ntdef::LARGE_INTEGER`
- `InterruptCount: winapi::shared::ntdef::ULONG`
- `Spare0: winapi::shared::ntdef::ULONG`
- `AvailableTime: winapi::shared::ntdef::LARGE_INTEGER`
- `Spare1: winapi::shared::ntdef::LARGE_INTEGER`
- `Spare2: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION_EX`



## ntapi::ntexapi::SYSTEM_PROCESSOR_PERFORMANCE_STATE_DISTRIBUTION

*Struct*

**Fields:**
- `ProcessorNumber: winapi::shared::ntdef::ULONG`
- `StateCount: winapi::shared::ntdef::ULONG`
- `States: [SYSTEM_PROCESSOR_PERFORMANCE_HITCOUNT; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_PERFORMANCE_STATE_DISTRIBUTION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_POWER_INFORMATION

*Struct*

**Fields:**
- `CurrentFrequency: winapi::shared::ntdef::UCHAR`
- `ThermalLimitFrequency: winapi::shared::ntdef::UCHAR`
- `ConstantThrottleFrequency: winapi::shared::ntdef::UCHAR`
- `DegradedThrottleFrequency: winapi::shared::ntdef::UCHAR`
- `LastBusyFrequency: winapi::shared::ntdef::UCHAR`
- `LastC3Frequency: winapi::shared::ntdef::UCHAR`
- `LastAdjustedBusyFrequency: winapi::shared::ntdef::UCHAR`
- `ProcessorMinThrottle: winapi::shared::ntdef::UCHAR`
- `ProcessorMaxThrottle: winapi::shared::ntdef::UCHAR`
- `NumberOfFrequencies: winapi::shared::ntdef::ULONG`
- `PromotionCount: winapi::shared::ntdef::ULONG`
- `DemotionCount: winapi::shared::ntdef::ULONG`
- `ErrorCount: winapi::shared::ntdef::ULONG`
- `RetryCount: winapi::shared::ntdef::ULONG`
- `CurrentFrequencyTime: winapi::shared::ntdef::ULONGLONG`
- `CurrentProcessorTime: winapi::shared::ntdef::ULONGLONG`
- `CurrentProcessorIdleTime: winapi::shared::ntdef::ULONGLONG`
- `LastProcessorTime: winapi::shared::ntdef::ULONGLONG`
- `LastProcessorIdleTime: winapi::shared::ntdef::ULONGLONG`
- `Energy: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_POWER_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESSOR_PROFILE_CONTROL_AREA

*Struct*

**Fields:**
- `ProcessorProfileControlArea: PROCESSOR_PROFILE_CONTROL_AREA`
- `Allocate: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESSOR_PROFILE_CONTROL_AREA`



## ntapi::ntexapi::SYSTEM_PROCESS_CLASSIFICATION

*Type Alias*: `u32`



## ntapi::ntexapi::SYSTEM_PROCESS_ID_INFORMATION

*Struct*

**Fields:**
- `ProcessId: winapi::shared::ntdef::HANDLE`
- `ImageName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESS_ID_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESS_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `NumberOfThreads: winapi::shared::ntdef::ULONG`
- `WorkingSetPrivateSize: winapi::shared::ntdef::LARGE_INTEGER`
- `HardFaultCount: winapi::shared::ntdef::ULONG`
- `NumberOfThreadsHighWatermark: winapi::shared::ntdef::ULONG`
- `CycleTime: winapi::shared::ntdef::ULONGLONG`
- `CreateTime: winapi::shared::ntdef::LARGE_INTEGER`
- `UserTime: winapi::shared::ntdef::LARGE_INTEGER`
- `KernelTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ImageName: winapi::shared::ntdef::UNICODE_STRING`
- `BasePriority: crate::ntapi_base::KPRIORITY`
- `UniqueProcessId: winapi::shared::ntdef::HANDLE`
- `InheritedFromUniqueProcessId: winapi::shared::ntdef::HANDLE`
- `HandleCount: winapi::shared::ntdef::ULONG`
- `SessionId: winapi::shared::ntdef::ULONG`
- `UniqueProcessKey: winapi::shared::basetsd::ULONG_PTR`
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
- `PrivatePageCount: winapi::shared::basetsd::SIZE_T`
- `ReadOperationCount: winapi::shared::ntdef::LARGE_INTEGER`
- `WriteOperationCount: winapi::shared::ntdef::LARGE_INTEGER`
- `OtherOperationCount: winapi::shared::ntdef::LARGE_INTEGER`
- `ReadTransferCount: winapi::shared::ntdef::LARGE_INTEGER`
- `WriteTransferCount: winapi::shared::ntdef::LARGE_INTEGER`
- `OtherTransferCount: winapi::shared::ntdef::LARGE_INTEGER`
- `Threads: [SYSTEM_THREAD_INFORMATION; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESS_INFORMATION`



## ntapi::ntexapi::SYSTEM_PROCESS_INFORMATION_EXTENSION

*Struct*

**Fields:**
- `DiskCounters: PROCESS_DISK_COUNTERS`
- `ContextSwitches: winapi::shared::ntdef::ULONGLONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `UserSidOffset: winapi::shared::ntdef::ULONG`
- `PackageFullNameOffset: winapi::shared::ntdef::ULONG`
- `EnergyValues: PROCESS_ENERGY_VALUES`
- `AppIdOffset: winapi::shared::ntdef::ULONG`
- `SharedCommitCharge: winapi::shared::basetsd::SIZE_T`
- `JobObjectId: winapi::shared::ntdef::ULONG`
- `SpareUlong: winapi::shared::ntdef::ULONG`
- `ProcessSequenceNumber: winapi::shared::ntdef::ULONGLONG`

**Methods:**

- `fn HasStrongId(self: &Self) -> ULONG`
- `fn set_HasStrongId(self: & mut Self, val: ULONG)`
- `fn Classification(self: &Self) -> ULONG`
- `fn set_Classification(self: & mut Self, val: ULONG)`
- `fn BackgroundActivityModerated(self: &Self) -> ULONG`
- `fn set_BackgroundActivityModerated(self: & mut Self, val: ULONG)`
- `fn Spare(self: &Self) -> ULONG`
- `fn set_Spare(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_PROCESS_INFORMATION_EXTENSION`



## ntapi::ntexapi::SYSTEM_QUERY_PERFORMANCE_COUNTER_INFORMATION

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Flags: QUERY_PERFORMANCE_COUNTER_FLAGS`
- `ValidFlags: QUERY_PERFORMANCE_COUNTER_FLAGS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_QUERY_PERFORMANCE_COUNTER_INFORMATION`



## ntapi::ntexapi::SYSTEM_QUERY_TIME_ADJUST_INFORMATION

*Struct*

**Fields:**
- `TimeAdjustment: winapi::shared::ntdef::ULONG`
- `TimeIncrement: winapi::shared::ntdef::ULONG`
- `Enable: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_QUERY_TIME_ADJUST_INFORMATION`



## ntapi::ntexapi::SYSTEM_QUERY_TIME_ADJUST_INFORMATION_PRECISE

*Struct*

**Fields:**
- `TimeAdjustment: winapi::shared::ntdef::ULONGLONG`
- `TimeIncrement: winapi::shared::ntdef::ULONGLONG`
- `Enable: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_QUERY_TIME_ADJUST_INFORMATION_PRECISE`



## ntapi::ntexapi::SYSTEM_RANGE_START_INFORMATION

*Struct*

**Fields:**
- `SystemRangeStart: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_RANGE_START_INFORMATION`



## ntapi::ntexapi::SYSTEM_REF_TRACE_INFORMATION

*Struct*

**Fields:**
- `TraceEnable: winapi::shared::ntdef::BOOLEAN`
- `TracePermanent: winapi::shared::ntdef::BOOLEAN`
- `TraceProcessName: winapi::shared::ntdef::UNICODE_STRING`
- `TracePoolTags: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_REF_TRACE_INFORMATION`



## ntapi::ntexapi::SYSTEM_REGISTRY_APPEND_STRING_PARAMETERS

*Struct*

**Fields:**
- `KeyHandle: winapi::shared::ntdef::HANDLE`
- `ValueNamePointer: winapi::shared::ntdef::PUNICODE_STRING`
- `RequiredLengthPointer: winapi::shared::ntdef::PULONG`
- `Buffer: winapi::shared::ntdef::PUCHAR`
- `BufferLength: winapi::shared::ntdef::ULONG`
- `Type: winapi::shared::ntdef::ULONG`
- `AppendBuffer: winapi::shared::ntdef::PUCHAR`
- `AppendBufferLength: winapi::shared::ntdef::ULONG`
- `CreateIfDoesntExist: winapi::shared::ntdef::BOOLEAN`
- `TruncateExistingValue: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_REGISTRY_APPEND_STRING_PARAMETERS`



## ntapi::ntexapi::SYSTEM_REGISTRY_QUOTA_INFORMATION

*Struct*

**Fields:**
- `RegistryQuotaAllowed: winapi::shared::ntdef::ULONG`
- `RegistryQuotaUsed: winapi::shared::ntdef::ULONG`
- `PagedPoolSize: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_REGISTRY_QUOTA_INFORMATION`



## ntapi::ntexapi::SYSTEM_ROOT_SILO_INFORMATION

*Struct*

**Fields:**
- `NumberOfSilos: winapi::shared::ntdef::ULONG`
- `SiloIdList: [winapi::shared::ntdef::ULONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_ROOT_SILO_INFORMATION`



## ntapi::ntexapi::SYSTEM_SECUREBOOT_INFORMATION

*Struct*

**Fields:**
- `SecureBootEnabled: winapi::shared::ntdef::BOOLEAN`
- `SecureBootCapable: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SECUREBOOT_INFORMATION`



## ntapi::ntexapi::SYSTEM_SECUREBOOT_PLATFORM_MANIFEST_INFORMATION

*Struct*

**Fields:**
- `PlatformManifestSize: winapi::shared::ntdef::ULONG`
- `PlatformManifest: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SECUREBOOT_PLATFORM_MANIFEST_INFORMATION`



## ntapi::ntexapi::SYSTEM_SECUREBOOT_POLICY_FULL_INFORMATION

*Struct*

**Fields:**
- `PolicyInformation: SYSTEM_SECUREBOOT_POLICY_INFORMATION`
- `PolicySize: winapi::shared::ntdef::ULONG`
- `Policy: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SECUREBOOT_POLICY_FULL_INFORMATION`



## ntapi::ntexapi::SYSTEM_SECUREBOOT_POLICY_INFORMATION

*Struct*

**Fields:**
- `PolicyPublisher: winapi::shared::guiddef::GUID`
- `PolicyVersion: winapi::shared::ntdef::ULONG`
- `PolicyOptions: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SECUREBOOT_POLICY_INFORMATION`



## ntapi::ntexapi::SYSTEM_SECURE_KERNEL_HYPERGUARD_PROFILE_INFORMATION

*Struct*

**Fields:**
- `ExtentCount: winapi::shared::ntdef::ULONG`
- `ValidStructureSize: winapi::shared::ntdef::ULONG`
- `NextExtentIndex: winapi::shared::ntdef::ULONG`
- `ExtentRestart: winapi::shared::ntdef::ULONG`
- `CycleCount: winapi::shared::ntdef::ULONG`
- `TimeoutCount: winapi::shared::ntdef::ULONG`
- `CycleTime: winapi::shared::ntdef::ULONGLONG`
- `CycleTimeMax: winapi::shared::ntdef::ULONGLONG`
- `ExtentTime: winapi::shared::ntdef::ULONGLONG`
- `ExtentTimeIndex: winapi::shared::ntdef::ULONG`
- `ExtentTimeMaxIndex: winapi::shared::ntdef::ULONG`
- `ExtentTimeMax: winapi::shared::ntdef::ULONGLONG`
- `HyperFlushTimeMax: winapi::shared::ntdef::ULONGLONG`
- `TranslateVaTimeMax: winapi::shared::ntdef::ULONGLONG`
- `DebugExemptionCount: winapi::shared::ntdef::ULONGLONG`
- `TbHitCount: winapi::shared::ntdef::ULONGLONG`
- `TbMissCount: winapi::shared::ntdef::ULONGLONG`
- `VinaPendingYield: winapi::shared::ntdef::ULONGLONG`
- `HashCycles: winapi::shared::ntdef::ULONGLONG`
- `HistogramOffset: winapi::shared::ntdef::ULONG`
- `HistogramBuckets: winapi::shared::ntdef::ULONG`
- `HistogramShift: winapi::shared::ntdef::ULONG`
- `Reserved1: winapi::shared::ntdef::ULONG`
- `PageNotPresentCount: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SECURE_KERNEL_HYPERGUARD_PROFILE_INFORMATION`



## ntapi::ntexapi::SYSTEM_SESSION_MAPPED_VIEW_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::basetsd::SIZE_T`
- `SessionId: winapi::shared::ntdef::ULONG`
- `ViewFailures: winapi::shared::ntdef::ULONG`
- `NumberOfBytesAvailable: winapi::shared::basetsd::SIZE_T`
- `NumberOfBytesAvailableContiguous: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SESSION_MAPPED_VIEW_INFORMATION`



## ntapi::ntexapi::SYSTEM_SESSION_POOLTAG_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::basetsd::SIZE_T`
- `SessionId: winapi::shared::ntdef::ULONG`
- `Count: winapi::shared::ntdef::ULONG`
- `TagInfo: [SYSTEM_POOLTAG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SESSION_POOLTAG_INFORMATION`



## ntapi::ntexapi::SYSTEM_SESSION_PROCESS_INFORMATION

*Struct*

**Fields:**
- `SessionId: winapi::shared::ntdef::ULONG`
- `SizeOfBuf: winapi::shared::ntdef::ULONG`
- `Buffer: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SESSION_PROCESS_INFORMATION`



## ntapi::ntexapi::SYSTEM_SET_TIME_ADJUST_INFORMATION

*Struct*

**Fields:**
- `TimeAdjustment: winapi::shared::ntdef::ULONG`
- `Enable: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SET_TIME_ADJUST_INFORMATION`



## ntapi::ntexapi::SYSTEM_SET_TIME_ADJUST_INFORMATION_PRECISE

*Struct*

**Fields:**
- `TimeAdjustment: winapi::shared::ntdef::ULONGLONG`
- `Enable: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SET_TIME_ADJUST_INFORMATION_PRECISE`



## ntapi::ntexapi::SYSTEM_SHADOW_STACK_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SHADOW_STACK_INFORMATION`



## ntapi::ntexapi::SYSTEM_SINGLE_MODULE_INFORMATION

*Struct*

**Fields:**
- `TargetModuleAddress: winapi::shared::ntdef::PVOID`
- `ExInfo: crate::ntldr::RTL_PROCESS_MODULE_INFORMATION_EX`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SINGLE_MODULE_INFORMATION`



## ntapi::ntexapi::SYSTEM_SPECULATION_CONTROL_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn BpbEnabled(self: &Self) -> ULONG`
- `fn set_BpbEnabled(self: & mut Self, val: ULONG)`
- `fn BpbDisabledSystemPolicy(self: &Self) -> ULONG`
- `fn set_BpbDisabledSystemPolicy(self: & mut Self, val: ULONG)`
- `fn BpbDisabledNoHardwareSupport(self: &Self) -> ULONG`
- `fn set_BpbDisabledNoHardwareSupport(self: & mut Self, val: ULONG)`
- `fn SpecCtrlEnumerated(self: &Self) -> ULONG`
- `fn set_SpecCtrlEnumerated(self: & mut Self, val: ULONG)`
- `fn SpecCmdEnumerated(self: &Self) -> ULONG`
- `fn set_SpecCmdEnumerated(self: & mut Self, val: ULONG)`
- `fn IbrsPresent(self: &Self) -> ULONG`
- `fn set_IbrsPresent(self: & mut Self, val: ULONG)`
- `fn StibpPresent(self: &Self) -> ULONG`
- `fn set_StibpPresent(self: & mut Self, val: ULONG)`
- `fn SmepPresent(self: &Self) -> ULONG`
- `fn set_SmepPresent(self: & mut Self, val: ULONG)`
- `fn SpeculativeStoreBypassDisableAvailable(self: &Self) -> ULONG`
- `fn set_SpeculativeStoreBypassDisableAvailable(self: & mut Self, val: ULONG)`
- `fn SpeculativeStoreBypassDisableSupported(self: &Self) -> ULONG`
- `fn set_SpeculativeStoreBypassDisableSupported(self: & mut Self, val: ULONG)`
- `fn SpeculativeStoreBypassDisabledSystemWide(self: &Self) -> ULONG`
- `fn set_SpeculativeStoreBypassDisabledSystemWide(self: & mut Self, val: ULONG)`
- `fn SpeculativeStoreBypassDisabledKernel(self: &Self) -> ULONG`
- `fn set_SpeculativeStoreBypassDisabledKernel(self: & mut Self, val: ULONG)`
- `fn SpeculativeStoreBypassDisableRequired(self: &Self) -> ULONG`
- `fn set_SpeculativeStoreBypassDisableRequired(self: & mut Self, val: ULONG)`
- `fn BpbDisabledKernelToUser(self: &Self) -> ULONG`
- `fn set_BpbDisabledKernelToUser(self: & mut Self, val: ULONG)`
- `fn SpecCtrlRetpolineEnabled(self: &Self) -> ULONG`
- `fn set_SpecCtrlRetpolineEnabled(self: & mut Self, val: ULONG)`
- `fn SpecCtrlImportOptimizationEnabled(self: &Self) -> ULONG`
- `fn set_SpecCtrlImportOptimizationEnabled(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SPECULATION_CONTROL_INFORMATION`



## ntapi::ntexapi::SYSTEM_SYSTEM_DISK_INFORMATION

*Struct*

**Fields:**
- `SystemDisk: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SYSTEM_DISK_INFORMATION`



## ntapi::ntexapi::SYSTEM_SYSTEM_PARTITION_INFORMATION

*Struct*

**Fields:**
- `SystemPartition: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_SYSTEM_PARTITION_INFORMATION`



## ntapi::ntexapi::SYSTEM_THREAD_CID_PRIORITY_INFORMATION

*Struct*

**Fields:**
- `ClientId: crate::ntapi_base::CLIENT_ID`
- `Priority: crate::ntapi_base::KPRIORITY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_THREAD_CID_PRIORITY_INFORMATION`



## ntapi::ntexapi::SYSTEM_THREAD_INFORMATION

*Struct*

**Fields:**
- `KernelTime: winapi::shared::ntdef::LARGE_INTEGER`
- `UserTime: winapi::shared::ntdef::LARGE_INTEGER`
- `CreateTime: winapi::shared::ntdef::LARGE_INTEGER`
- `WaitTime: winapi::shared::ntdef::ULONG`
- `StartAddress: winapi::shared::ntdef::PVOID`
- `ClientId: crate::ntapi_base::CLIENT_ID`
- `Priority: crate::ntapi_base::KPRIORITY`
- `BasePriority: winapi::shared::ntdef::LONG`
- `ContextSwitches: winapi::shared::ntdef::ULONG`
- `ThreadState: crate::ntkeapi::KTHREAD_STATE`
- `WaitReason: crate::ntkeapi::KWAIT_REASON`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_THREAD_INFORMATION`



## ntapi::ntexapi::SYSTEM_TIMEOFDAY_INFORMATION

*Struct*

**Fields:**
- `BootTime: winapi::shared::ntdef::LARGE_INTEGER`
- `CurrentTime: winapi::shared::ntdef::LARGE_INTEGER`
- `TimeZoneBias: winapi::shared::ntdef::LARGE_INTEGER`
- `TimeZoneId: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`
- `BootTimeBias: winapi::shared::ntdef::ULONGLONG`
- `SleepTimeBias: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_TIMEOFDAY_INFORMATION`



## ntapi::ntexapi::SYSTEM_TPM_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_TPM_INFORMATION`



## ntapi::ntexapi::SYSTEM_VA_LIST_INFORMATION

*Struct*

**Fields:**
- `VirtualSize: winapi::shared::basetsd::SIZE_T`
- `VirtualPeak: winapi::shared::basetsd::SIZE_T`
- `VirtualLimit: winapi::shared::basetsd::SIZE_T`
- `AllocationFailures: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_VA_LIST_INFORMATION`



## ntapi::ntexapi::SYSTEM_VA_TYPE

*Type Alias*: `u32`



## ntapi::ntexapi::SYSTEM_VERIFIER_COUNTERS_INFORMATION

*Struct*

**Fields:**
- `Legacy: SYSTEM_VERIFIER_INFORMATION`
- `RaiseIrqls: winapi::shared::ntdef::ULONG`
- `AcquireSpinLocks: winapi::shared::ntdef::ULONG`
- `SynchronizeExecutions: winapi::shared::ntdef::ULONG`
- `AllocationsWithNoTag: winapi::shared::ntdef::ULONG`
- `AllocationsFailed: winapi::shared::ntdef::ULONG`
- `AllocationsFailedDeliberately: winapi::shared::ntdef::ULONG`
- `LockedBytes: winapi::shared::basetsd::SIZE_T`
- `PeakLockedBytes: winapi::shared::basetsd::SIZE_T`
- `MappedLockedBytes: winapi::shared::basetsd::SIZE_T`
- `PeakMappedLockedBytes: winapi::shared::basetsd::SIZE_T`
- `MappedIoSpaceBytes: winapi::shared::basetsd::SIZE_T`
- `PeakMappedIoSpaceBytes: winapi::shared::basetsd::SIZE_T`
- `PagesForMdlBytes: winapi::shared::basetsd::SIZE_T`
- `PeakPagesForMdlBytes: winapi::shared::basetsd::SIZE_T`
- `ContiguousMemoryBytes: winapi::shared::basetsd::SIZE_T`
- `PeakContiguousMemoryBytes: winapi::shared::basetsd::SIZE_T`
- `ExecutePoolTypes: winapi::shared::ntdef::ULONG`
- `ExecutePageProtections: winapi::shared::ntdef::ULONG`
- `ExecutePageMappings: winapi::shared::ntdef::ULONG`
- `ExecuteWriteSections: winapi::shared::ntdef::ULONG`
- `SectionAlignmentFailures: winapi::shared::ntdef::ULONG`
- `UnsupportedRelocs: winapi::shared::ntdef::ULONG`
- `IATInExecutableSection: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_VERIFIER_COUNTERS_INFORMATION`



## ntapi::ntexapi::SYSTEM_VERIFIER_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `Level: winapi::shared::ntdef::ULONG`
- `DriverName: winapi::shared::ntdef::UNICODE_STRING`
- `RaiseIrqls: winapi::shared::ntdef::ULONG`
- `AcquireSpinLocks: winapi::shared::ntdef::ULONG`
- `SynchronizeExecutions: winapi::shared::ntdef::ULONG`
- `AllocationsAttempted: winapi::shared::ntdef::ULONG`
- `AllocationsSucceeded: winapi::shared::ntdef::ULONG`
- `AllocationsSucceededSpecialPool: winapi::shared::ntdef::ULONG`
- `AllocationsWithNoTag: winapi::shared::ntdef::ULONG`
- `TrimRequests: winapi::shared::ntdef::ULONG`
- `Trims: winapi::shared::ntdef::ULONG`
- `AllocationsFailed: winapi::shared::ntdef::ULONG`
- `AllocationsFailedDeliberately: winapi::shared::ntdef::ULONG`
- `Loads: winapi::shared::ntdef::ULONG`
- `Unloads: winapi::shared::ntdef::ULONG`
- `UnTrackedPool: winapi::shared::ntdef::ULONG`
- `CurrentPagedPoolAllocations: winapi::shared::ntdef::ULONG`
- `CurrentNonPagedPoolAllocations: winapi::shared::ntdef::ULONG`
- `PeakPagedPoolAllocations: winapi::shared::ntdef::ULONG`
- `PeakNonPagedPoolAllocations: winapi::shared::ntdef::ULONG`
- `PagedPoolUsageInBytes: winapi::shared::basetsd::SIZE_T`
- `NonPagedPoolUsageInBytes: winapi::shared::basetsd::SIZE_T`
- `PeakPagedPoolUsageInBytes: winapi::shared::basetsd::SIZE_T`
- `PeakNonPagedPoolUsageInBytes: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_VERIFIER_INFORMATION`



## ntapi::ntexapi::SYSTEM_VERIFIER_INFORMATION_EX

*Struct*

**Fields:**
- `VerifyMode: winapi::shared::ntdef::ULONG`
- `OptionChanges: winapi::shared::ntdef::ULONG`
- `PreviousBucketName: winapi::shared::ntdef::UNICODE_STRING`
- `IrpCancelTimeoutMsec: winapi::shared::ntdef::ULONG`
- `VerifierExtensionEnabled: winapi::shared::ntdef::ULONG`
- `Reserved: [winapi::shared::ntdef::ULONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_VERIFIER_INFORMATION_EX`



## ntapi::ntexapi::SYSTEM_VHD_BOOT_INFORMATION

*Struct*

**Fields:**
- `OsDiskIsVhd: winapi::shared::ntdef::BOOLEAN`
- `OsVhdFilePathOffset: winapi::shared::ntdef::ULONG`
- `OsVhdParentVolume: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_VHD_BOOT_INFORMATION`



## ntapi::ntexapi::SYSTEM_VSM_PROTECTION_INFORMATION

*Struct*

**Fields:**
- `DmaProtectionsAvailable: winapi::shared::ntdef::BOOLEAN`
- `DmaProtectionsInUse: winapi::shared::ntdef::BOOLEAN`
- `HardwareMbecAvailable: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_VSM_PROTECTION_INFORMATION`



## ntapi::ntexapi::SYSTEM_WORKLOAD_ALLOWED_CPU_SET_INFORMATION

*Struct*

**Fields:**
- `WorkloadClass: winapi::shared::ntdef::ULONGLONG`
- `CpuSets: [winapi::shared::ntdef::ULONGLONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_WORKLOAD_ALLOWED_CPU_SET_INFORMATION`



## ntapi::ntexapi::SYSTEM_WRITE_CONSTRAINT_INFORMATION

*Struct*

**Fields:**
- `WriteConstraintPolicy: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SYSTEM_WRITE_CONSTRAINT_INFORMATION`



## ntapi::ntexapi::SemaphoreBasicInformation

*Constant*: `SEMAPHORE_INFORMATION_CLASS`



## ntapi::ntexapi::ShutdownNoReboot

*Constant*: `SHUTDOWN_ACTION`



## ntapi::ntexapi::ShutdownPowerOff

*Constant*: `SHUTDOWN_ACTION`



## ntapi::ntexapi::ShutdownReboot

*Constant*: `SHUTDOWN_ACTION`



## ntapi::ntexapi::StandardDesign

*Constant*: `ALTERNATIVE_ARCHITECTURE_TYPE`



## ntapi::ntexapi::SysDbgBreakPoint

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgCheckLowMemory

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgClearSpecialCalls

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgClearUmAttachPid

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgClearUmBreakPid

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgDisableKernelDebugger

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgEnableKernelDebugger

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgGetAutoKdEnable

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgGetKdBlockEnable

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgGetKdUmExceptionEnable

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgGetLiveKernelDump

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgGetPrintBufferSize

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgGetTriageDump

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgGetUmAttachPid

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgGetUmBreakPid

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgQueryModuleInformation

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgQuerySpecialCalls

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgQueryTraceInformation

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgQueryVersion

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgReadBusData

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgReadControlSpace

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgReadIoSpace

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgReadMsr

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgReadPhysical

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgReadVirtual

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgRegisterForUmBreakInfo

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgSetAutoKdEnable

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgSetKdBlockEnable

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgSetKdUmExceptionEnable

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgSetPrintBufferSize

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgSetSpecialCall

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgSetTracepoint

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgWriteBusData

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgWriteControlSpace

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgWriteIoSpace

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgWriteMsr

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgWritePhysical

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SysDbgWriteVirtual

*Constant*: `SYSDBG_COMMAND`



## ntapi::ntexapi::SystemAcpiAuditInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemActivityModerationAppTypeClassic

*Constant*: `SYSTEM_ACTIVITY_MODERATION_APP_TYPE`



## ntapi::ntexapi::SystemActivityModerationAppTypePackaged

*Constant*: `SYSTEM_ACTIVITY_MODERATION_APP_TYPE`



## ntapi::ntexapi::SystemActivityModerationExeState

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemActivityModerationStateSystemManaged

*Constant*: `SYSTEM_ACTIVITY_MODERATION_STATE`



## ntapi::ntexapi::SystemActivityModerationStateUserManagedAllowThrottling

*Constant*: `SYSTEM_ACTIVITY_MODERATION_STATE`



## ntapi::ntexapi::SystemActivityModerationStateUserManagedDisableThrottling

*Constant*: `SYSTEM_ACTIVITY_MODERATION_STATE`



## ntapi::ntexapi::SystemActivityModerationUserSettings

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemAffinitizedInterruptProcessorInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemAitSamplingValue

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemAllowedCpuSetsInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemBadPageInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemBasicInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemBasicPerformanceInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemBasicProcessInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemBigPoolInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemBootEnvironmentInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemBootGraphicsInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemBootLogoInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemBootMetadataInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCallCountInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCallTimeInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCodeIntegrityCertificateInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCodeIntegrityInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCodeIntegrityPlatformManifestInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCodeIntegrityPoliciesFullInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCodeIntegrityPolicyFullInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCodeIntegrityPolicyInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCodeIntegrityUnlockInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCodeIntegrityUnlockModeInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCodeIntegrityVerificationInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemComPlusPackage

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCombinePhysicalMemoryInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemConsoleInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemContextSwitchInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemControlFlowTransition

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCoverageInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCpuQuotaInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCpuSetInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCpuSetTagInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCrashDumpStateInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemCurrentTimeZoneInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemDeviceDataEnumerationInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemDeviceDataInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemDeviceInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemDmaGuardPolicyInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemDpcBehaviorInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemDynamicTimeZoneInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemEdidInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemElamCertificateInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemEmulationBasicInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemEmulationProcessorInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemEnclaveLaunchControlInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemEnergyEstimationConfigInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemEntropyInterruptTimingCallback

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemEntropyInterruptTimingRawInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemErrorPortInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemExceptionInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemExtendServiceTableInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemExtendedHandleInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemExtendedProcessInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFileCacheInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFileCacheInformationEx

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFirmwareBootPerformanceInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFirmwarePartitionInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFirmwareTableEnumerate

*Constant*: `SYSTEM_FIRMWARE_TABLE_ACTION`



## ntapi::ntexapi::SystemFirmwareTableGet

*Constant*: `SYSTEM_FIRMWARE_TABLE_ACTION`



## ntapi::ntexapi::SystemFirmwareTableInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFirmwareTableMax

*Constant*: `SYSTEM_FIRMWARE_TABLE_ACTION`



## ntapi::ntexapi::SystemFlags2Information

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFlagsInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFlushInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFullMemoryInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemFullProcessInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemHandleInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemHardwareSecurityTestInterfaceResultsInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemHotpatchInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemHypervisorDetailInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemHypervisorInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemHypervisorProcessorCountInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemHypervisorSharedPageInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemImageFileExecutionOptionsInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemIntegrityQuotaInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemInterruptCpuSetsInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemInterruptInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemInterruptSteeringInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemIsolatedUserModeInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemKernelDebuggerFlags

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemKernelDebuggerInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemKernelDebuggerInformationEx

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemKernelDebuggingAllowed

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemKernelVaShadowInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLeapSecondInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLegacyDriverInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLoadGdiDriverInSystemSpace

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLoadGdiDriverInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLocksInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLogicalProcessorAndGroupInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLogicalProcessorInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLookasideInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLostDelayedWriteInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemLowPriorityIoInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemManufacturingInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemMemoryChannelInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemMemoryListInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemMemoryTopologyInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemMemoryUsageInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemMirrorMemoryInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemModuleInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemModuleInformationEx

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemNativeBasicInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemNodeDistanceInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemNonPagedPoolInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemNumaAvailableMemory

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemNumaProcessorMap

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemNumaProximityNodeInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemObjectInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemObjectSecurityMode

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemObsolete0

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemOfflineDumpConfigInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPageFileInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPageFileInformationEx

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPagedPoolInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPagedPoolInformationEx

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPathInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPerformanceInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPerformanceTraceInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPhysicalMemoryInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPixelFormatB8G8R8

*Constant*: `SYSTEM_PIXEL_FORMAT`



## ntapi::ntexapi::SystemPixelFormatB8G8R8X8

*Constant*: `SYSTEM_PIXEL_FORMAT`



## ntapi::ntexapi::SystemPixelFormatR8G8B8

*Constant*: `SYSTEM_PIXEL_FORMAT`



## ntapi::ntexapi::SystemPixelFormatR8G8B8X8

*Constant*: `SYSTEM_PIXEL_FORMAT`



## ntapi::ntexapi::SystemPixelFormatUnknown

*Constant*: `SYSTEM_PIXEL_FORMAT`



## ntapi::ntexapi::SystemPlatformBinaryInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPoolTagInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPortableWorkspaceEfiLauncherInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPrefetchPatchInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPrefetcherInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemPrioritySeperation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessClassificationMaximum

*Constant*: `SYSTEM_PROCESS_CLASSIFICATION`



## ntapi::ntexapi::SystemProcessClassificationMemCompression

*Constant*: `SYSTEM_PROCESS_CLASSIFICATION`



## ntapi::ntexapi::SystemProcessClassificationNormal

*Constant*: `SYSTEM_PROCESS_CLASSIFICATION`



## ntapi::ntexapi::SystemProcessClassificationRegistry

*Constant*: `SYSTEM_PROCESS_CLASSIFICATION`



## ntapi::ntexapi::SystemProcessClassificationSecureSystem

*Constant*: `SYSTEM_PROCESS_CLASSIFICATION`



## ntapi::ntexapi::SystemProcessClassificationSystem

*Constant*: `SYSTEM_PROCESS_CLASSIFICATION`



## ntapi::ntexapi::SystemProcessIdInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorBrandString

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorCycleStatsInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorCycleTimeInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorFeaturesInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorIdleCycleTimeInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorIdleInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorIdleMaskInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorMicrocodeUpdateInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorPerformanceDistribution

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorPerformanceInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorPerformanceInformationEx

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorPowerInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorPowerInformationEx

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemProcessorProfileControlArea

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemQueryPerformanceCounterInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemRangeStartInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemRecommendedSharedDataAlignment

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemRefTraceInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemRegisterFirmwareTableInformationHandler

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemRegistryAppendString

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemRegistryQuotaInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemRegistryReconciliationInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemRootSiloInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemScrubPhysicalMemoryInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSecureBootInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSecureBootPolicyFullInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSecureBootPolicyInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSecureDumpEncryptionInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSecureKernelProfileInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSessionBigPoolInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSessionCreate

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSessionDetach

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSessionInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSessionMappedViewInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSessionPoolTagInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSessionProcessInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemShadowStackInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSingleModuleInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSoftRebootInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSpare0

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSpare1

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSpecialPoolInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSpeculationControlInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemStackTraceInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemStoreInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSummaryMemoryInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSuperfetchInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSupportedProcessorArchitectures

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSystemDiskInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSystemPartitionInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemSystemPtesInformationEx

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemThreadPriorityClientIdInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemThrottleNotificationInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemTimeAdjustmentInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemTimeOfDayInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemTimeSlipNotification

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemTimeZoneInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemTpmBootEntropyInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemTrustedPlatformModuleInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemUnloadGdiDriverInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVaTypeAll

*Constant*: `SYSTEM_VA_TYPE`



## ntapi::ntexapi::SystemVaTypeMax

*Constant*: `SYSTEM_VA_TYPE`



## ntapi::ntexapi::SystemVaTypeNonPagedPool

*Constant*: `SYSTEM_VA_TYPE`



## ntapi::ntexapi::SystemVaTypePagedPool

*Constant*: `SYSTEM_VA_TYPE`



## ntapi::ntexapi::SystemVaTypeSessionSpace

*Constant*: `SYSTEM_VA_TYPE`



## ntapi::ntexapi::SystemVaTypeSystemCache

*Constant*: `SYSTEM_VA_TYPE`



## ntapi::ntexapi::SystemVaTypeSystemPtes

*Constant*: `SYSTEM_VA_TYPE`



## ntapi::ntexapi::SystemVdmBopInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVdmInstemulInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVerifierAddDriverInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVerifierCancellationInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVerifierCountersInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVerifierFaultsInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVerifierInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVerifierInformationEx

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVerifierRemoveDriverInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVerifierThunkExtend

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVerifierTriageInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVhdBootInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVirtualAddressInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVmGenerationCountInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemVsmProtectionInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemWatchdogTimerHandler

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemWatchdogTimerInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemWin32WerStartCallout

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemWorkloadAllowedCpuSetsInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemWow64SharedInformationObsolete

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::SystemWriteConstraintInformation

*Constant*: `SYSTEM_INFORMATION_CLASS`



## ntapi::ntexapi::T2_SET_PARAMETERS

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`
- `NoWakeTolerance: winapi::shared::ntdef::LONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> T2_SET_PARAMETERS`



## ntapi::ntexapi::TIMELINE_BITMAP

*Struct*

**Fields:**
- `Value: winapi::shared::ntdef::ULONGLONG`
- `EndTime: winapi::shared::ntdef::ULONG`
- `Bitmap: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TIMELINE_BITMAP`



## ntapi::ntexapi::TIMER_BASIC_INFORMATION

*Struct*

**Fields:**
- `RemainingTime: winapi::shared::ntdef::LARGE_INTEGER`
- `TimerState: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TIMER_BASIC_INFORMATION`



## ntapi::ntexapi::TIMER_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntexapi::TIMER_SET_COALESCABLE_TIMER_INFO

*Struct*

**Fields:**
- `DueTime: winapi::shared::ntdef::LARGE_INTEGER`
- `TimerApcRoutine: PTIMER_APC_ROUTINE`
- `TimerContext: winapi::shared::ntdef::PVOID`
- `WakeContext: *mut crate::ntpoapi::COUNTED_REASON_CONTEXT`
- `Period: winapi::shared::ntdef::ULONG`
- `TolerableDelay: winapi::shared::ntdef::ULONG`
- `PreviousState: winapi::shared::ntdef::PBOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TIMER_SET_COALESCABLE_TIMER_INFO`



## ntapi::ntexapi::TIMER_SET_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntexapi::TPM_BOOT_ENTROPY_NT_RESULT

*Struct*

**Fields:**
- `Policy: winapi::shared::ntdef::ULONGLONG`
- `ResultCode: TPM_BOOT_ENTROPY_RESULT_CODE`
- `ResultStatus: winapi::shared::ntdef::NTSTATUS`
- `Time: winapi::shared::ntdef::ULONGLONG`
- `EntropyLength: winapi::shared::ntdef::ULONG`
- `EntropyData: [winapi::shared::ntdef::UCHAR; 40]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TPM_BOOT_ENTROPY_NT_RESULT`



## ntapi::ntexapi::TPM_BOOT_ENTROPY_RESULT_CODE

*Type Alias*: `u32`



## ntapi::ntexapi::TimerBasicInformation

*Constant*: `TIMER_INFORMATION_CLASS`



## ntapi::ntexapi::TimerSetCoalescableTimer

*Constant*: `TIMER_SET_INFORMATION_CLASS`



## ntapi::ntexapi::TpmBootEntropyDisabledByPolicy

*Constant*: `TPM_BOOT_ENTROPY_RESULT_CODE`



## ntapi::ntexapi::TpmBootEntropyNoTpmFound

*Constant*: `TPM_BOOT_ENTROPY_RESULT_CODE`



## ntapi::ntexapi::TpmBootEntropyStructureUninitialized

*Constant*: `TPM_BOOT_ENTROPY_RESULT_CODE`



## ntapi::ntexapi::TpmBootEntropySuccess

*Constant*: `TPM_BOOT_ENTROPY_RESULT_CODE`



## ntapi::ntexapi::TpmBootEntropyTpmError

*Constant*: `TPM_BOOT_ENTROPY_RESULT_CODE`



## ntapi::ntexapi::USER_SHARED_DATA

*Constant*: `*const KUSER_SHARED_DATA`



## ntapi::ntexapi::WNF_CHANGE_STAMP

*Type Alias*: `winapi::shared::ntdef::ULONG`



## ntapi::ntexapi::WNF_DATA_SCOPE

*Type Alias*: `u32`



## ntapi::ntexapi::WNF_DELIVERY_DESCRIPTOR

*Struct*

**Fields:**
- `SubscriptionId: winapi::shared::ntdef::ULONGLONG`
- `StateName: winapi::shared::ntdef::WNF_STATE_NAME`
- `ChangeStamp: WNF_CHANGE_STAMP`
- `StateDataSize: winapi::shared::ntdef::ULONG`
- `EventMask: winapi::shared::ntdef::ULONG`
- `TypeId: WNF_TYPE_ID`
- `StateDataOffset: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNF_DELIVERY_DESCRIPTOR`



## ntapi::ntexapi::WNF_STATE_NAME_INFORMATION

*Type Alias*: `u32`



## ntapi::ntexapi::WNF_STATE_NAME_LIFETIME

*Type Alias*: `u32`



## ntapi::ntexapi::WNF_TYPE_ID

*Struct*

**Fields:**
- `TypeId: winapi::shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNF_TYPE_ID`



## ntapi::ntexapi::WORKERFACTORYINFOCLASS

*Type Alias*: `u32`



## ntapi::ntexapi::WORKER_FACTORY_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntexapi::WORKER_FACTORY_BASIC_INFORMATION

*Struct*

**Fields:**
- `Timeout: winapi::shared::ntdef::LARGE_INTEGER`
- `RetryTimeout: winapi::shared::ntdef::LARGE_INTEGER`
- `IdleTimeout: winapi::shared::ntdef::LARGE_INTEGER`
- `Paused: winapi::shared::ntdef::BOOLEAN`
- `TimerSet: winapi::shared::ntdef::BOOLEAN`
- `QueuedToExWorker: winapi::shared::ntdef::BOOLEAN`
- `MayCreate: winapi::shared::ntdef::BOOLEAN`
- `CreateInProgress: winapi::shared::ntdef::BOOLEAN`
- `InsertedIntoQueue: winapi::shared::ntdef::BOOLEAN`
- `Shutdown: winapi::shared::ntdef::BOOLEAN`
- `BindingCount: winapi::shared::ntdef::ULONG`
- `ThreadMinimum: winapi::shared::ntdef::ULONG`
- `ThreadMaximum: winapi::shared::ntdef::ULONG`
- `PendingWorkerCount: winapi::shared::ntdef::ULONG`
- `WaitingWorkerCount: winapi::shared::ntdef::ULONG`
- `TotalWorkerCount: winapi::shared::ntdef::ULONG`
- `ReleaseCount: winapi::shared::ntdef::ULONG`
- `InfiniteWaitGoal: winapi::shared::ntdef::LONGLONG`
- `StartRoutine: winapi::shared::ntdef::PVOID`
- `StartParameter: winapi::shared::ntdef::PVOID`
- `ProcessId: winapi::shared::ntdef::HANDLE`
- `StackReserve: winapi::shared::basetsd::SIZE_T`
- `StackCommit: winapi::shared::basetsd::SIZE_T`
- `LastThreadCreationStatus: winapi::shared::ntdef::NTSTATUS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WORKER_FACTORY_BASIC_INFORMATION`



## ntapi::ntexapi::WORKER_FACTORY_QUERY_INFORMATION

*Constant*: `u32`



## ntapi::ntexapi::WORKER_FACTORY_READY_WORKER

*Constant*: `u32`



## ntapi::ntexapi::WORKER_FACTORY_RELEASE_WORKER

*Constant*: `u32`



## ntapi::ntexapi::WORKER_FACTORY_SET_INFORMATION

*Constant*: `u32`



## ntapi::ntexapi::WORKER_FACTORY_SHUTDOWN

*Constant*: `u32`



## ntapi::ntexapi::WORKER_FACTORY_WAIT

*Constant*: `u32`



## ntapi::ntexapi::WnfDataScopeMachine

*Constant*: `WNF_DATA_SCOPE`



## ntapi::ntexapi::WnfDataScopeProcess

*Constant*: `WNF_DATA_SCOPE`



## ntapi::ntexapi::WnfDataScopeSession

*Constant*: `WNF_DATA_SCOPE`



## ntapi::ntexapi::WnfDataScopeSystem

*Constant*: `WNF_DATA_SCOPE`



## ntapi::ntexapi::WnfDataScopeUser

*Constant*: `WNF_DATA_SCOPE`



## ntapi::ntexapi::WnfInfoIsQuiescent

*Constant*: `WNF_STATE_NAME_INFORMATION`



## ntapi::ntexapi::WnfInfoStateNameExist

*Constant*: `WNF_STATE_NAME_INFORMATION`



## ntapi::ntexapi::WnfInfoSubscribersPresent

*Constant*: `WNF_STATE_NAME_INFORMATION`



## ntapi::ntexapi::WnfPermanentStateName

*Constant*: `WNF_STATE_NAME_LIFETIME`



## ntapi::ntexapi::WnfPersistentStateName

*Constant*: `WNF_STATE_NAME_LIFETIME`



## ntapi::ntexapi::WnfTemporaryStateName

*Constant*: `WNF_STATE_NAME_LIFETIME`



## ntapi::ntexapi::WnfWellKnownStateName

*Constant*: `WNF_STATE_NAME_LIFETIME`



## ntapi::ntexapi::WorkerFactoryAdjustThreadGoal

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryBasicInformation

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryBindingCount

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryCallbackType

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryFlags

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryIdleTimeout

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryPaused

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryRetryTimeout

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryStackInformation

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryThreadBasePriority

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryThreadMaximum

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryThreadMinimum

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryThreadSoftMaximum

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryTimeout

*Constant*: `WORKERFACTORYINFOCLASS`



## ntapi::ntexapi::WorkerFactoryTimeoutWaiters

*Constant*: `WORKERFACTORYINFOCLASS`



