**winapi > shared > evntrace**

# Module: shared::evntrace

## Contents

**Structs**

- [`CLASSIC_EVENT_ID`](#classic_event_id)
- [`ENABLE_TRACE_PARAMETERS`](#enable_trace_parameters)
- [`ENABLE_TRACE_PARAMETERS_V1`](#enable_trace_parameters_v1)
- [`ETW_BUFFER_CONTEXT`](#etw_buffer_context)
- [`ETW_BUFFER_CONTEXT_u`](#etw_buffer_context_u)
- [`ETW_BUFFER_CONTEXT_u_s`](#etw_buffer_context_u_s)
- [`ETW_TRACE_PARTITION_INFORMATION`](#etw_trace_partition_information)
- [`EVENT_INSTANCE_HEADER`](#event_instance_header)
- [`EVENT_INSTANCE_HEADER_u1`](#event_instance_header_u1)
- [`EVENT_INSTANCE_HEADER_u1_s`](#event_instance_header_u1_s)
- [`EVENT_INSTANCE_HEADER_u2`](#event_instance_header_u2)
- [`EVENT_INSTANCE_HEADER_u2_CLASS`](#event_instance_header_u2_class)
- [`EVENT_INSTANCE_HEADER_u3`](#event_instance_header_u3)
- [`EVENT_INSTANCE_HEADER_u3_s1`](#event_instance_header_u3_s1)
- [`EVENT_INSTANCE_HEADER_u3_s2`](#event_instance_header_u3_s2)
- [`EVENT_INSTANCE_INFO`](#event_instance_info)
- [`EVENT_TRACE`](#event_trace)
- [`EVENT_TRACE_HEADER`](#event_trace_header)
- [`EVENT_TRACE_HEADER_u1`](#event_trace_header_u1)
- [`EVENT_TRACE_HEADER_u1_s`](#event_trace_header_u1_s)
- [`EVENT_TRACE_HEADER_u2`](#event_trace_header_u2)
- [`EVENT_TRACE_HEADER_u2_CLASS`](#event_trace_header_u2_class)
- [`EVENT_TRACE_HEADER_u3`](#event_trace_header_u3)
- [`EVENT_TRACE_HEADER_u4`](#event_trace_header_u4)
- [`EVENT_TRACE_HEADER_u4_s1`](#event_trace_header_u4_s1)
- [`EVENT_TRACE_HEADER_u4_s2`](#event_trace_header_u4_s2)
- [`EVENT_TRACE_LOGFILEA`](#event_trace_logfilea)
- [`EVENT_TRACE_LOGFILEW`](#event_trace_logfilew)
- [`EVENT_TRACE_LOGFILE_u1`](#event_trace_logfile_u1)
- [`EVENT_TRACE_LOGFILE_u2`](#event_trace_logfile_u2)
- [`EVENT_TRACE_PROPERTIES`](#event_trace_properties)
- [`EVENT_TRACE_PROPERTIES_V2`](#event_trace_properties_v2)
- [`EVENT_TRACE_PROPERTIES_V2_u1`](#event_trace_properties_v2_u1)
- [`EVENT_TRACE_PROPERTIES_V2_u2`](#event_trace_properties_v2_u2)
- [`EVENT_TRACE_PROPERTIES_V2_u2_s`](#event_trace_properties_v2_u2_s)
- [`EVENT_TRACE_PROPERTIES_V2_u3`](#event_trace_properties_v2_u3)
- [`EVENT_TRACE_PROPERTIES_V2_u3_s`](#event_trace_properties_v2_u3_s)
- [`EVENT_TRACE_PROPERTIES_u`](#event_trace_properties_u)
- [`EVENT_TRACE_u`](#event_trace_u)
- [`MOF_FIELD`](#mof_field)
- [`PROFILE_SOURCE_INFO`](#profile_source_info)
- [`TRACE_ENABLE_INFO`](#trace_enable_info)
- [`TRACE_GUID_INFO`](#trace_guid_info)
- [`TRACE_GUID_PROPERTIES`](#trace_guid_properties)
- [`TRACE_GUID_REGISTRATION`](#trace_guid_registration)
- [`TRACE_LOGFILE_HEADER`](#trace_logfile_header)
- [`TRACE_LOGFILE_HEADER32`](#trace_logfile_header32)
- [`TRACE_LOGFILE_HEADER64`](#trace_logfile_header64)
- [`TRACE_LOGFILE_HEADER_u1`](#trace_logfile_header_u1)
- [`TRACE_LOGFILE_HEADER_u1_VERSIONDETAIL`](#trace_logfile_header_u1_versiondetail)
- [`TRACE_LOGFILE_HEADER_u2`](#trace_logfile_header_u2)
- [`TRACE_LOGFILE_HEADER_u2_s`](#trace_logfile_header_u2_s)
- [`TRACE_PERIODIC_CAPTURE_STATE_INFO`](#trace_periodic_capture_state_info)
- [`TRACE_PROFILE_INTERVAL`](#trace_profile_interval)
- [`TRACE_PROVIDER_INSTANCE_INFO`](#trace_provider_instance_info)
- [`TRACE_VERSION_INFO`](#trace_version_info)

**Enums**

- [`__TRACEHANDLE`](#__tracehandle)

**Functions**

- [`CloseTrace`](#closetrace)
- [`ControlTraceA`](#controltracea)
- [`ControlTraceW`](#controltracew)
- [`CreateTraceInstanceId`](#createtraceinstanceid)
- [`EnableTrace`](#enabletrace)
- [`EnableTraceEx`](#enabletraceex)
- [`EnableTraceEx2`](#enabletraceex2)
- [`EnumerateTraceGuids`](#enumeratetraceguids)
- [`EnumerateTraceGuidsEx`](#enumeratetraceguidsex)
- [`FlushTraceA`](#flushtracea)
- [`FlushTraceW`](#flushtracew)
- [`GetTraceEnableFlags`](#gettraceenableflags)
- [`GetTraceEnableLevel`](#gettraceenablelevel)
- [`GetTraceLoggerHandle`](#gettraceloggerhandle)
- [`OpenTraceA`](#opentracea)
- [`OpenTraceW`](#opentracew)
- [`ProcessTrace`](#processtrace)
- [`QueryAllTracesA`](#queryalltracesa)
- [`QueryAllTracesW`](#queryalltracesw)
- [`QueryTraceA`](#querytracea)
- [`QueryTraceProcessingHandle`](#querytraceprocessinghandle)
- [`QueryTraceW`](#querytracew)
- [`RegisterTraceGuidsA`](#registertraceguidsa)
- [`RegisterTraceGuidsW`](#registertraceguidsw)
- [`RemoveTraceCallback`](#removetracecallback)
- [`SetTraceCallback`](#settracecallback)
- [`StartTraceA`](#starttracea)
- [`StartTraceW`](#starttracew)
- [`StopTraceA`](#stoptracea)
- [`StopTraceW`](#stoptracew)
- [`TraceEvent`](#traceevent)
- [`TraceEventInstance`](#traceeventinstance)
- [`TraceMessage`](#tracemessage)
- [`TraceMessageVa`](#tracemessageva)
- [`TraceQueryInformation`](#tracequeryinformation)
- [`TraceSetInformation`](#tracesetinformation)
- [`UnregisterTraceGuids`](#unregistertraceguids)
- [`UpdateTraceA`](#updatetracea)
- [`UpdateTraceW`](#updatetracew)

**Constants**

- [`DIAG_LOGGER_NAME`](#diag_logger_name)
- [`DefaultTraceSecurityGuid`](#defaulttracesecurityguid)
- [`ENABLE_TRACE_PARAMETERS_VERSION`](#enable_trace_parameters_version)
- [`ENABLE_TRACE_PARAMETERS_VERSION_2`](#enable_trace_parameters_version_2)
- [`ETW_ASCIICHAR_TYPE_VALUE`](#etw_asciichar_type_value)
- [`ETW_ASCIISTRING_TYPE_VALUE`](#etw_asciistring_type_value)
- [`ETW_BOOLEAN_TYPE_VALUE`](#etw_boolean_type_value)
- [`ETW_BOOL_TYPE_VALUE`](#etw_bool_type_value)
- [`ETW_BYTE_TYPE_VALUE`](#etw_byte_type_value)
- [`ETW_CHAR_TYPE_VALUE`](#etw_char_type_value)
- [`ETW_COUNTED_ANSISTRING_TYPE_VALUE`](#etw_counted_ansistring_type_value)
- [`ETW_COUNTED_STRING_TYPE_VALUE`](#etw_counted_string_type_value)
- [`ETW_DATETIME_TYPE_VALUE`](#etw_datetime_type_value)
- [`ETW_DECIMAL_TYPE_VALUE`](#etw_decimal_type_value)
- [`ETW_DOUBLE_TYPE_VALUE`](#etw_double_type_value)
- [`ETW_GUID_TYPE_VALUE`](#etw_guid_type_value)
- [`ETW_HIDDEN_TYPE_VALUE`](#etw_hidden_type_value)
- [`ETW_INT16_TYPE_VALUE`](#etw_int16_type_value)
- [`ETW_INT32_TYPE_VALUE`](#etw_int32_type_value)
- [`ETW_INT64_TYPE_VALUE`](#etw_int64_type_value)
- [`ETW_NON_NULL_TERMINATED_STRING_TYPE_VALUE`](#etw_non_null_terminated_string_type_value)
- [`ETW_NULL_TYPE_VALUE`](#etw_null_type_value)
- [`ETW_OBJECT_TYPE_VALUE`](#etw_object_type_value)
- [`ETW_POINTER_TYPE_VALUE`](#etw_pointer_type_value)
- [`ETW_PTVECTOR_TYPE_VALUE`](#etw_ptvector_type_value)
- [`ETW_REDUCED_ANSISTRING_TYPE_VALUE`](#etw_reduced_ansistring_type_value)
- [`ETW_REDUCED_STRING_TYPE_VALUE`](#etw_reduced_string_type_value)
- [`ETW_REFRENCE_TYPE_VALUE`](#etw_refrence_type_value)
- [`ETW_REVERSED_COUNTED_ANSISTRING_TYPE_VALUE`](#etw_reversed_counted_ansistring_type_value)
- [`ETW_REVERSED_COUNTED_STRING_TYPE_VALUE`](#etw_reversed_counted_string_type_value)
- [`ETW_SBYTE_TYPE_VALUE`](#etw_sbyte_type_value)
- [`ETW_SID_TYPE_VALUE`](#etw_sid_type_value)
- [`ETW_SINGLE_TYPE_VALUE`](#etw_single_type_value)
- [`ETW_SIZET_TYPE_VALUE`](#etw_sizet_type_value)
- [`ETW_STRING_TYPE_VALUE`](#etw_string_type_value)
- [`ETW_UINT16_TYPE_VALUE`](#etw_uint16_type_value)
- [`ETW_UINT32_TYPE_VALUE`](#etw_uint32_type_value)
- [`ETW_UINT64_TYPE_VALUE`](#etw_uint64_type_value)
- [`ETW_VARIANT_TYPE_VALUE`](#etw_variant_type_value)
- [`ETW_WMITIME_TYPE_VALUE`](#etw_wmitime_type_value)
- [`EVENT_CONTROL_CODE_CAPTURE_STATE`](#event_control_code_capture_state)
- [`EVENT_CONTROL_CODE_DISABLE_PROVIDER`](#event_control_code_disable_provider)
- [`EVENT_CONTROL_CODE_ENABLE_PROVIDER`](#event_control_code_enable_provider)
- [`EVENT_LOGGER_NAME`](#event_logger_name)
- [`EVENT_TRACE_ADDTO_TRIAGE_DUMP`](#event_trace_addto_triage_dump)
- [`EVENT_TRACE_ADD_HEADER_MODE`](#event_trace_add_header_mode)
- [`EVENT_TRACE_BUFFERING_MODE`](#event_trace_buffering_mode)
- [`EVENT_TRACE_COMPRESSED_MODE`](#event_trace_compressed_mode)
- [`EVENT_TRACE_CONTROL_FLUSH`](#event_trace_control_flush)
- [`EVENT_TRACE_CONTROL_QUERY`](#event_trace_control_query)
- [`EVENT_TRACE_CONTROL_STOP`](#event_trace_control_stop)
- [`EVENT_TRACE_CONTROL_UPDATE`](#event_trace_control_update)
- [`EVENT_TRACE_DELAY_OPEN_FILE_MODE`](#event_trace_delay_open_file_mode)
- [`EVENT_TRACE_FILE_MODE_APPEND`](#event_trace_file_mode_append)
- [`EVENT_TRACE_FILE_MODE_CIRCULAR`](#event_trace_file_mode_circular)
- [`EVENT_TRACE_FILE_MODE_NEWFILE`](#event_trace_file_mode_newfile)
- [`EVENT_TRACE_FILE_MODE_NONE`](#event_trace_file_mode_none)
- [`EVENT_TRACE_FILE_MODE_PREALLOCATE`](#event_trace_file_mode_preallocate)
- [`EVENT_TRACE_FILE_MODE_SEQUENTIAL`](#event_trace_file_mode_sequential)
- [`EVENT_TRACE_FLAG_ALPC`](#event_trace_flag_alpc)
- [`EVENT_TRACE_FLAG_CSWITCH`](#event_trace_flag_cswitch)
- [`EVENT_TRACE_FLAG_DBGPRINT`](#event_trace_flag_dbgprint)
- [`EVENT_TRACE_FLAG_DEBUG_EVENTS`](#event_trace_flag_debug_events)
- [`EVENT_TRACE_FLAG_DISK_FILE_IO`](#event_trace_flag_disk_file_io)
- [`EVENT_TRACE_FLAG_DISK_IO`](#event_trace_flag_disk_io)
- [`EVENT_TRACE_FLAG_DISK_IO_INIT`](#event_trace_flag_disk_io_init)
- [`EVENT_TRACE_FLAG_DISPATCHER`](#event_trace_flag_dispatcher)
- [`EVENT_TRACE_FLAG_DPC`](#event_trace_flag_dpc)
- [`EVENT_TRACE_FLAG_DRIVER`](#event_trace_flag_driver)
- [`EVENT_TRACE_FLAG_ENABLE_RESERVE`](#event_trace_flag_enable_reserve)
- [`EVENT_TRACE_FLAG_EXTENSION`](#event_trace_flag_extension)
- [`EVENT_TRACE_FLAG_FILE_IO`](#event_trace_flag_file_io)
- [`EVENT_TRACE_FLAG_FILE_IO_INIT`](#event_trace_flag_file_io_init)
- [`EVENT_TRACE_FLAG_FORWARD_WMI`](#event_trace_flag_forward_wmi)
- [`EVENT_TRACE_FLAG_IMAGE_LOAD`](#event_trace_flag_image_load)
- [`EVENT_TRACE_FLAG_INTERRUPT`](#event_trace_flag_interrupt)
- [`EVENT_TRACE_FLAG_JOB`](#event_trace_flag_job)
- [`EVENT_TRACE_FLAG_MEMORY_HARD_FAULTS`](#event_trace_flag_memory_hard_faults)
- [`EVENT_TRACE_FLAG_MEMORY_PAGE_FAULTS`](#event_trace_flag_memory_page_faults)
- [`EVENT_TRACE_FLAG_NETWORK_TCPIP`](#event_trace_flag_network_tcpip)
- [`EVENT_TRACE_FLAG_NO_SYSCONFIG`](#event_trace_flag_no_sysconfig)
- [`EVENT_TRACE_FLAG_PROCESS`](#event_trace_flag_process)
- [`EVENT_TRACE_FLAG_PROCESS_COUNTERS`](#event_trace_flag_process_counters)
- [`EVENT_TRACE_FLAG_PROFILE`](#event_trace_flag_profile)
- [`EVENT_TRACE_FLAG_REGISTRY`](#event_trace_flag_registry)
- [`EVENT_TRACE_FLAG_SPLIT_IO`](#event_trace_flag_split_io)
- [`EVENT_TRACE_FLAG_SYSTEMCALL`](#event_trace_flag_systemcall)
- [`EVENT_TRACE_FLAG_THREAD`](#event_trace_flag_thread)
- [`EVENT_TRACE_FLAG_VAMAP`](#event_trace_flag_vamap)
- [`EVENT_TRACE_FLAG_VIRTUAL_ALLOC`](#event_trace_flag_virtual_alloc)
- [`EVENT_TRACE_INDEPENDENT_SESSION_MODE`](#event_trace_independent_session_mode)
- [`EVENT_TRACE_MODE_RESERVED`](#event_trace_mode_reserved)
- [`EVENT_TRACE_NONSTOPPABLE_MODE`](#event_trace_nonstoppable_mode)
- [`EVENT_TRACE_NO_PER_PROCESSOR_BUFFERING`](#event_trace_no_per_processor_buffering)
- [`EVENT_TRACE_PERSIST_ON_HYBRID_SHUTDOWN`](#event_trace_persist_on_hybrid_shutdown)
- [`EVENT_TRACE_PRIVATE_IN_PROC`](#event_trace_private_in_proc)
- [`EVENT_TRACE_PRIVATE_LOGGER_MODE`](#event_trace_private_logger_mode)
- [`EVENT_TRACE_REAL_TIME_MODE`](#event_trace_real_time_mode)
- [`EVENT_TRACE_RELOG_MODE`](#event_trace_relog_mode)
- [`EVENT_TRACE_SECURE_MODE`](#event_trace_secure_mode)
- [`EVENT_TRACE_STOP_ON_HYBRID_SHUTDOWN`](#event_trace_stop_on_hybrid_shutdown)
- [`EVENT_TRACE_SYSTEM_LOGGER_MODE`](#event_trace_system_logger_mode)
- [`EVENT_TRACE_TYPE_ACCEPT`](#event_trace_type_accept)
- [`EVENT_TRACE_TYPE_ACKDUP`](#event_trace_type_ackdup)
- [`EVENT_TRACE_TYPE_ACKFULL`](#event_trace_type_ackfull)
- [`EVENT_TRACE_TYPE_ACKPART`](#event_trace_type_ackpart)
- [`EVENT_TRACE_TYPE_CHECKPOINT`](#event_trace_type_checkpoint)
- [`EVENT_TRACE_TYPE_CONFIG`](#event_trace_type_config)
- [`EVENT_TRACE_TYPE_CONFIG_CI_INFO`](#event_trace_type_config_ci_info)
- [`EVENT_TRACE_TYPE_CONFIG_CPU`](#event_trace_type_config_cpu)
- [`EVENT_TRACE_TYPE_CONFIG_DEFRAG`](#event_trace_type_config_defrag)
- [`EVENT_TRACE_TYPE_CONFIG_DEVICEFAMILY`](#event_trace_type_config_devicefamily)
- [`EVENT_TRACE_TYPE_CONFIG_DPI`](#event_trace_type_config_dpi)
- [`EVENT_TRACE_TYPE_CONFIG_FLIGHTID`](#event_trace_type_config_flightid)
- [`EVENT_TRACE_TYPE_CONFIG_IDECHANNEL`](#event_trace_type_config_idechannel)
- [`EVENT_TRACE_TYPE_CONFIG_IRQ`](#event_trace_type_config_irq)
- [`EVENT_TRACE_TYPE_CONFIG_LOGICALDISK`](#event_trace_type_config_logicaldisk)
- [`EVENT_TRACE_TYPE_CONFIG_MACHINEID`](#event_trace_type_config_machineid)
- [`EVENT_TRACE_TYPE_CONFIG_MOBILEPLATFORM`](#event_trace_type_config_mobileplatform)
- [`EVENT_TRACE_TYPE_CONFIG_NETINFO`](#event_trace_type_config_netinfo)
- [`EVENT_TRACE_TYPE_CONFIG_NIC`](#event_trace_type_config_nic)
- [`EVENT_TRACE_TYPE_CONFIG_NUMANODE`](#event_trace_type_config_numanode)
- [`EVENT_TRACE_TYPE_CONFIG_OPTICALMEDIA`](#event_trace_type_config_opticalmedia)
- [`EVENT_TRACE_TYPE_CONFIG_PHYSICALDISK`](#event_trace_type_config_physicaldisk)
- [`EVENT_TRACE_TYPE_CONFIG_PLATFORM`](#event_trace_type_config_platform)
- [`EVENT_TRACE_TYPE_CONFIG_PNP`](#event_trace_type_config_pnp)
- [`EVENT_TRACE_TYPE_CONFIG_POWER`](#event_trace_type_config_power)
- [`EVENT_TRACE_TYPE_CONFIG_PROCESSOR`](#event_trace_type_config_processor)
- [`EVENT_TRACE_TYPE_CONFIG_PROCESSORGROUP`](#event_trace_type_config_processorgroup)
- [`EVENT_TRACE_TYPE_CONFIG_PROCESSORNUMBER`](#event_trace_type_config_processornumber)
- [`EVENT_TRACE_TYPE_CONFIG_SERVICES`](#event_trace_type_config_services)
- [`EVENT_TRACE_TYPE_CONFIG_VIDEO`](#event_trace_type_config_video)
- [`EVENT_TRACE_TYPE_CONNECT`](#event_trace_type_connect)
- [`EVENT_TRACE_TYPE_CONNFAIL`](#event_trace_type_connfail)
- [`EVENT_TRACE_TYPE_COPY_ARP`](#event_trace_type_copy_arp)
- [`EVENT_TRACE_TYPE_COPY_TCP`](#event_trace_type_copy_tcp)
- [`EVENT_TRACE_TYPE_DBGID_RSDS`](#event_trace_type_dbgid_rsds)
- [`EVENT_TRACE_TYPE_DC_END`](#event_trace_type_dc_end)
- [`EVENT_TRACE_TYPE_DC_START`](#event_trace_type_dc_start)
- [`EVENT_TRACE_TYPE_DEQUEUE`](#event_trace_type_dequeue)
- [`EVENT_TRACE_TYPE_DISCONNECT`](#event_trace_type_disconnect)
- [`EVENT_TRACE_TYPE_END`](#event_trace_type_end)
- [`EVENT_TRACE_TYPE_EXTENSION`](#event_trace_type_extension)
- [`EVENT_TRACE_TYPE_FLT_POSTOP_COMPLETION`](#event_trace_type_flt_postop_completion)
- [`EVENT_TRACE_TYPE_FLT_POSTOP_FAILURE`](#event_trace_type_flt_postop_failure)
- [`EVENT_TRACE_TYPE_FLT_POSTOP_INIT`](#event_trace_type_flt_postop_init)
- [`EVENT_TRACE_TYPE_FLT_PREOP_COMPLETION`](#event_trace_type_flt_preop_completion)
- [`EVENT_TRACE_TYPE_FLT_PREOP_FAILURE`](#event_trace_type_flt_preop_failure)
- [`EVENT_TRACE_TYPE_FLT_PREOP_INIT`](#event_trace_type_flt_preop_init)
- [`EVENT_TRACE_TYPE_GUIDMAP`](#event_trace_type_guidmap)
- [`EVENT_TRACE_TYPE_INFO`](#event_trace_type_info)
- [`EVENT_TRACE_TYPE_IO_FLUSH`](#event_trace_type_io_flush)
- [`EVENT_TRACE_TYPE_IO_FLUSH_INIT`](#event_trace_type_io_flush_init)
- [`EVENT_TRACE_TYPE_IO_READ`](#event_trace_type_io_read)
- [`EVENT_TRACE_TYPE_IO_READ_INIT`](#event_trace_type_io_read_init)
- [`EVENT_TRACE_TYPE_IO_REDIRECTED_INIT`](#event_trace_type_io_redirected_init)
- [`EVENT_TRACE_TYPE_IO_WRITE`](#event_trace_type_io_write)
- [`EVENT_TRACE_TYPE_IO_WRITE_INIT`](#event_trace_type_io_write_init)
- [`EVENT_TRACE_TYPE_LOAD`](#event_trace_type_load)
- [`EVENT_TRACE_TYPE_MM_AV`](#event_trace_type_mm_av)
- [`EVENT_TRACE_TYPE_MM_COW`](#event_trace_type_mm_cow)
- [`EVENT_TRACE_TYPE_MM_DZF`](#event_trace_type_mm_dzf)
- [`EVENT_TRACE_TYPE_MM_GPF`](#event_trace_type_mm_gpf)
- [`EVENT_TRACE_TYPE_MM_HPF`](#event_trace_type_mm_hpf)
- [`EVENT_TRACE_TYPE_MM_TF`](#event_trace_type_mm_tf)
- [`EVENT_TRACE_TYPE_OPTICAL_IO_FLUSH`](#event_trace_type_optical_io_flush)
- [`EVENT_TRACE_TYPE_OPTICAL_IO_FLUSH_INIT`](#event_trace_type_optical_io_flush_init)
- [`EVENT_TRACE_TYPE_OPTICAL_IO_READ`](#event_trace_type_optical_io_read)
- [`EVENT_TRACE_TYPE_OPTICAL_IO_READ_INIT`](#event_trace_type_optical_io_read_init)
- [`EVENT_TRACE_TYPE_OPTICAL_IO_WRITE`](#event_trace_type_optical_io_write)
- [`EVENT_TRACE_TYPE_OPTICAL_IO_WRITE_INIT`](#event_trace_type_optical_io_write_init)
- [`EVENT_TRACE_TYPE_RECEIVE`](#event_trace_type_receive)
- [`EVENT_TRACE_TYPE_RECONNECT`](#event_trace_type_reconnect)
- [`EVENT_TRACE_TYPE_REGCLOSE`](#event_trace_type_regclose)
- [`EVENT_TRACE_TYPE_REGCOMMIT`](#event_trace_type_regcommit)
- [`EVENT_TRACE_TYPE_REGCREATE`](#event_trace_type_regcreate)
- [`EVENT_TRACE_TYPE_REGDELETE`](#event_trace_type_regdelete)
- [`EVENT_TRACE_TYPE_REGDELETEVALUE`](#event_trace_type_regdeletevalue)
- [`EVENT_TRACE_TYPE_REGENUMERATEKEY`](#event_trace_type_regenumeratekey)
- [`EVENT_TRACE_TYPE_REGENUMERATEVALUEKEY`](#event_trace_type_regenumeratevaluekey)
- [`EVENT_TRACE_TYPE_REGFLUSH`](#event_trace_type_regflush)
- [`EVENT_TRACE_TYPE_REGKCBCREATE`](#event_trace_type_regkcbcreate)
- [`EVENT_TRACE_TYPE_REGKCBDELETE`](#event_trace_type_regkcbdelete)
- [`EVENT_TRACE_TYPE_REGKCBRUNDOWNBEGIN`](#event_trace_type_regkcbrundownbegin)
- [`EVENT_TRACE_TYPE_REGKCBRUNDOWNEND`](#event_trace_type_regkcbrundownend)
- [`EVENT_TRACE_TYPE_REGMOUNTHIVE`](#event_trace_type_regmounthive)
- [`EVENT_TRACE_TYPE_REGOPEN`](#event_trace_type_regopen)
- [`EVENT_TRACE_TYPE_REGPREPARE`](#event_trace_type_regprepare)
- [`EVENT_TRACE_TYPE_REGQUERY`](#event_trace_type_regquery)
- [`EVENT_TRACE_TYPE_REGQUERYMULTIPLEVALUE`](#event_trace_type_regquerymultiplevalue)
- [`EVENT_TRACE_TYPE_REGQUERYSECURITY`](#event_trace_type_regquerysecurity)
- [`EVENT_TRACE_TYPE_REGQUERYVALUE`](#event_trace_type_regqueryvalue)
- [`EVENT_TRACE_TYPE_REGROLLBACK`](#event_trace_type_regrollback)
- [`EVENT_TRACE_TYPE_REGSETINFORMATION`](#event_trace_type_regsetinformation)
- [`EVENT_TRACE_TYPE_REGSETSECURITY`](#event_trace_type_regsetsecurity)
- [`EVENT_TRACE_TYPE_REGSETVALUE`](#event_trace_type_regsetvalue)
- [`EVENT_TRACE_TYPE_REGVIRTUALIZE`](#event_trace_type_regvirtualize)
- [`EVENT_TRACE_TYPE_REPLY`](#event_trace_type_reply)
- [`EVENT_TRACE_TYPE_RESUME`](#event_trace_type_resume)
- [`EVENT_TRACE_TYPE_RETRANSMIT`](#event_trace_type_retransmit)
- [`EVENT_TRACE_TYPE_SECURITY`](#event_trace_type_security)
- [`EVENT_TRACE_TYPE_SEND`](#event_trace_type_send)
- [`EVENT_TRACE_TYPE_SIDINFO`](#event_trace_type_sidinfo)
- [`EVENT_TRACE_TYPE_START`](#event_trace_type_start)
- [`EVENT_TRACE_TYPE_STOP`](#event_trace_type_stop)
- [`EVENT_TRACE_TYPE_SUSPEND`](#event_trace_type_suspend)
- [`EVENT_TRACE_TYPE_TERMINATE`](#event_trace_type_terminate)
- [`EVENT_TRACE_TYPE_WINEVT_RECEIVE`](#event_trace_type_winevt_receive)
- [`EVENT_TRACE_TYPE_WINEVT_SEND`](#event_trace_type_winevt_send)
- [`EVENT_TRACE_USE_GLOBAL_SEQUENCE`](#event_trace_use_global_sequence)
- [`EVENT_TRACE_USE_KBYTES_FOR_SIZE`](#event_trace_use_kbytes_for_size)
- [`EVENT_TRACE_USE_LOCAL_SEQUENCE`](#event_trace_use_local_sequence)
- [`EVENT_TRACE_USE_NOCPUTIME`](#event_trace_use_nocputime)
- [`EVENT_TRACE_USE_PAGED_MEMORY`](#event_trace_use_paged_memory)
- [`EVENT_TRACE_USE_PROCTIME`](#event_trace_use_proctime)
- [`EtwCompressionModeNoDisable`](#etwcompressionmodenodisable)
- [`EtwCompressionModeNoRestart`](#etwcompressionmodenorestart)
- [`EtwCompressionModeRestart`](#etwcompressionmoderestart)
- [`EtwQueryPartitionInformation`](#etwquerypartitioninformation)
- [`EtwQueryProcessHandleInfoMax`](#etwqueryprocesshandleinfomax)
- [`EventTraceConfigGuid`](#eventtraceconfigguid)
- [`EventTraceGuid`](#eventtraceguid)
- [`GLOBAL_LOGGER_NAME`](#global_logger_name)
- [`INVALID_PROCESSTRACE_HANDLE`](#invalid_processtrace_handle)
- [`KERNEL_LOGGER_NAME`](#kernel_logger_name)
- [`MAX_MOF_FIELDS`](#max_mof_fields)
- [`MaxTraceSetInfoClass`](#maxtracesetinfoclass)
- [`PrivateLoggerNotificationGuid`](#privateloggernotificationguid)
- [`SystemTraceControlGuid`](#systemtracecontrolguid)
- [`TRACE_HEADER_FLAG_LOG_WNODE`](#trace_header_flag_log_wnode)
- [`TRACE_HEADER_FLAG_TRACED_GUID`](#trace_header_flag_traced_guid)
- [`TRACE_HEADER_FLAG_USE_GUID_PTR`](#trace_header_flag_use_guid_ptr)
- [`TRACE_HEADER_FLAG_USE_MOF_PTR`](#trace_header_flag_use_mof_ptr)
- [`TRACE_HEADER_FLAG_USE_TIMESTAMP`](#trace_header_flag_use_timestamp)
- [`TRACE_LEVEL_CRITICAL`](#trace_level_critical)
- [`TRACE_LEVEL_ERROR`](#trace_level_error)
- [`TRACE_LEVEL_INFORMATION`](#trace_level_information)
- [`TRACE_LEVEL_RESERVED6`](#trace_level_reserved6)
- [`TRACE_LEVEL_RESERVED7`](#trace_level_reserved7)
- [`TRACE_LEVEL_RESERVED8`](#trace_level_reserved8)
- [`TRACE_LEVEL_RESERVED9`](#trace_level_reserved9)
- [`TRACE_LEVEL_VERBOSE`](#trace_level_verbose)
- [`TRACE_LEVEL_WARNING`](#trace_level_warning)
- [`TRACE_MESSAGE_COMPONENTID`](#trace_message_componentid)
- [`TRACE_MESSAGE_FLAG_MASK`](#trace_message_flag_mask)
- [`TRACE_MESSAGE_GUID`](#trace_message_guid)
- [`TRACE_MESSAGE_MAXIMUM_SIZE`](#trace_message_maximum_size)
- [`TRACE_MESSAGE_PERFORMANCE_TIMESTAMP`](#trace_message_performance_timestamp)
- [`TRACE_MESSAGE_POINTER32`](#trace_message_pointer32)
- [`TRACE_MESSAGE_POINTER64`](#trace_message_pointer64)
- [`TRACE_MESSAGE_SEQUENCE`](#trace_message_sequence)
- [`TRACE_MESSAGE_SYSTEMINFO`](#trace_message_systeminfo)
- [`TRACE_MESSAGE_TIMESTAMP`](#trace_message_timestamp)
- [`TRACE_PROVIDER_FLAG_LEGACY`](#trace_provider_flag_legacy)
- [`TRACE_PROVIDER_FLAG_PRE_ENABLE`](#trace_provider_flag_pre_enable)
- [`TraceCompressionInfo`](#tracecompressioninfo)
- [`TraceDisallowListQuery`](#tracedisallowlistquery)
- [`TraceGroupQueryInfo`](#tracegroupqueryinfo)
- [`TraceGroupQueryList`](#tracegroupquerylist)
- [`TraceGuidQueryInfo`](#traceguidqueryinfo)
- [`TraceGuidQueryList`](#traceguidquerylist)
- [`TraceGuidQueryProcess`](#traceguidqueryprocess)
- [`TraceMaxLoggersQuery`](#tracemaxloggersquery)
- [`TracePeriodicCaptureStateInfo`](#traceperiodiccapturestateinfo)
- [`TracePeriodicCaptureStateListInfo`](#traceperiodiccapturestatelistinfo)
- [`TracePmcCounterListInfo`](#tracepmccounterlistinfo)
- [`TracePmcEventListInfo`](#tracepmceventlistinfo)
- [`TraceProfileSourceConfigInfo`](#traceprofilesourceconfiginfo)
- [`TraceProfileSourceListInfo`](#traceprofilesourcelistinfo)
- [`TraceProviderBinaryTracking`](#traceproviderbinarytracking)
- [`TraceSampledProfileIntervalInfo`](#tracesampledprofileintervalinfo)
- [`TraceSetDisallowList`](#tracesetdisallowlist)
- [`TraceStackTracingInfo`](#tracestacktracinginfo)
- [`TraceSystemTraceEnableFlagsInfo`](#tracesystemtraceenableflagsinfo)
- [`TraceVersionInfo`](#traceversioninfo)

**Type Aliases**

- [`ETW_COMPRESSION_RESUMPTION_MODE`](#etw_compression_resumption_mode)
- [`ETW_PROCESS_HANDLE_INFO_TYPE`](#etw_process_handle_info_type)
- [`PCLASSIC_EVENT_ID`](#pclassic_event_id)
- [`PENABLE_TRACE_PARAMETERS`](#penable_trace_parameters)
- [`PENABLE_TRACE_PARAMETERS_V1`](#penable_trace_parameters_v1)
- [`PETW_BUFFER_CONTEXT`](#petw_buffer_context)
- [`PETW_TRACE_PARTITION_INFORMATION`](#petw_trace_partition_information)
- [`PEVENT_CALLBACK`](#pevent_callback)
- [`PEVENT_INSTANCE_HEADER`](#pevent_instance_header)
- [`PEVENT_INSTANCE_INFO`](#pevent_instance_info)
- [`PEVENT_RECORD_CALLBACK`](#pevent_record_callback)
- [`PEVENT_TRACE`](#pevent_trace)
- [`PEVENT_TRACE_BUFFER_CALLBACKA`](#pevent_trace_buffer_callbacka)
- [`PEVENT_TRACE_BUFFER_CALLBACKW`](#pevent_trace_buffer_callbackw)
- [`PEVENT_TRACE_HEADER`](#pevent_trace_header)
- [`PEVENT_TRACE_LOGFILEA`](#pevent_trace_logfilea)
- [`PEVENT_TRACE_LOGFILEW`](#pevent_trace_logfilew)
- [`PEVENT_TRACE_PROPERTIES`](#pevent_trace_properties)
- [`PEVENT_TRACE_PROPERTIES_V2`](#pevent_trace_properties_v2)
- [`PMOF_FIELD`](#pmof_field)
- [`PPROFILE_SOURCE_INFO`](#pprofile_source_info)
- [`PTRACEHANDLE`](#ptracehandle)
- [`PTRACE_ENABLE_INFO`](#ptrace_enable_info)
- [`PTRACE_GUID_INFO`](#ptrace_guid_info)
- [`PTRACE_GUID_PROPERTIES`](#ptrace_guid_properties)
- [`PTRACE_GUID_REGISTRATION`](#ptrace_guid_registration)
- [`PTRACE_LOGFILE_HEADER`](#ptrace_logfile_header)
- [`PTRACE_LOGFILE_HEADER32`](#ptrace_logfile_header32)
- [`PTRACE_LOGFILE_HEADER64`](#ptrace_logfile_header64)
- [`PTRACE_PERIODIC_CAPTURE_STATE_INFO`](#ptrace_periodic_capture_state_info)
- [`PTRACE_PROFILE_INTERVAL`](#ptrace_profile_interval)
- [`PTRACE_PROVIDER_INSTANCE_INFO`](#ptrace_provider_instance_info)
- [`PTRACE_VERSION_INFO`](#ptrace_version_info)
- [`TRACEHANDLE`](#tracehandle)
- [`TRACE_INFO_CLASS`](#trace_info_class)
- [`TRACE_QUERY_INFO_CLASS`](#trace_query_info_class)
- [`WMIDPREQUEST`](#wmidprequest)

---

## winapi::shared::evntrace::CLASSIC_EVENT_ID

*Struct*

**Fields:**
- `EventGuid: shared::guiddef::GUID`
- `Type: shared::minwindef::UCHAR`
- `Reserved: [shared::minwindef::UCHAR; 7]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLASSIC_EVENT_ID`



## winapi::shared::evntrace::CloseTrace

*Function*

```rust
fn CloseTrace(TraceHandle: TRACEHANDLE) -> ULONG
```



## winapi::shared::evntrace::ControlTraceA

*Function*

```rust
fn ControlTraceA(SessionHandle: TRACEHANDLE, SessionName: LPCSTR, Properties: PEVENT_TRACE_PROPERTIES, ControlCode: ULONG) -> ULONG
```



## winapi::shared::evntrace::ControlTraceW

*Function*

```rust
fn ControlTraceW(SessionHandle: TRACEHANDLE, SessionName: LPCWSTR, Properties: PEVENT_TRACE_PROPERTIES, ControlCode: ULONG) -> ULONG
```



## winapi::shared::evntrace::CreateTraceInstanceId

*Function*

```rust
fn CreateTraceInstanceId(RegHandle: HANDLE, pInstInfo: PEVENT_INSTANCE_INFO) -> ULONG
```



## winapi::shared::evntrace::DIAG_LOGGER_NAME

*Constant*: `&'static str`



## winapi::shared::evntrace::DefaultTraceSecurityGuid

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::shared::evntrace::ENABLE_TRACE_PARAMETERS

*Struct*

**Fields:**
- `Version: shared::minwindef::ULONG`
- `EnableProperty: shared::minwindef::ULONG`
- `ControlFlags: shared::minwindef::ULONG`
- `SourceId: shared::guiddef::GUID`
- `EnableFilterDesc: shared::evntprov::PEVENT_FILTER_DESCRIPTOR`
- `FilterDescCount: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ENABLE_TRACE_PARAMETERS`



## winapi::shared::evntrace::ENABLE_TRACE_PARAMETERS_V1

*Struct*

**Fields:**
- `Version: shared::minwindef::ULONG`
- `EnableProperty: shared::minwindef::ULONG`
- `ControlFlags: shared::minwindef::ULONG`
- `SourceId: shared::guiddef::GUID`
- `EnableFilterDesc: shared::evntprov::PEVENT_FILTER_DESCRIPTOR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ENABLE_TRACE_PARAMETERS_V1`



## winapi::shared::evntrace::ENABLE_TRACE_PARAMETERS_VERSION

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ENABLE_TRACE_PARAMETERS_VERSION_2

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_ASCIICHAR_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_ASCIISTRING_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_BOOLEAN_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_BOOL_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_BUFFER_CONTEXT

*Struct*

**Fields:**
- `u: ETW_BUFFER_CONTEXT_u`
- `LoggerId: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ETW_BUFFER_CONTEXT`



## winapi::shared::evntrace::ETW_BUFFER_CONTEXT_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s(self: &Self) -> &ETW_BUFFER_CONTEXT_u_s`
- `fn s_mut(self: & mut Self) -> & mut ETW_BUFFER_CONTEXT_u_s`
- `fn ProcessorIndex(self: &Self) -> &USHORT`
- `fn ProcessorIndex_mut(self: & mut Self) -> & mut USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ETW_BUFFER_CONTEXT_u`



## winapi::shared::evntrace::ETW_BUFFER_CONTEXT_u_s

*Struct*

**Fields:**
- `ProcessorNumber: shared::minwindef::UCHAR`
- `Alignment: shared::minwindef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ETW_BUFFER_CONTEXT_u_s`



## winapi::shared::evntrace::ETW_BYTE_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_CHAR_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_COMPRESSION_RESUMPTION_MODE

*Type Alias*: `u32`



## winapi::shared::evntrace::ETW_COUNTED_ANSISTRING_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_COUNTED_STRING_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_DATETIME_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_DECIMAL_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_DOUBLE_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_GUID_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_HIDDEN_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_INT16_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_INT32_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_INT64_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_NON_NULL_TERMINATED_STRING_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_NULL_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_OBJECT_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_POINTER_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_PROCESS_HANDLE_INFO_TYPE

*Type Alias*: `u32`



## winapi::shared::evntrace::ETW_PTVECTOR_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_REDUCED_ANSISTRING_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_REDUCED_STRING_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_REFRENCE_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_REVERSED_COUNTED_ANSISTRING_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_REVERSED_COUNTED_STRING_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_SBYTE_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_SID_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_SINGLE_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_SIZET_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_STRING_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_TRACE_PARTITION_INFORMATION

*Struct*

**Fields:**
- `PartitionId: shared::guiddef::GUID`
- `ParentId: shared::guiddef::GUID`
- `Reserved: shared::basetsd::ULONG64`
- `PartitionType: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ETW_TRACE_PARTITION_INFORMATION`



## winapi::shared::evntrace::ETW_UINT16_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_UINT32_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_UINT64_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_VARIANT_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::ETW_WMITIME_TYPE_VALUE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::EVENT_CONTROL_CODE_CAPTURE_STATE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::EVENT_CONTROL_CODE_DISABLE_PROVIDER

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::EVENT_CONTROL_CODE_ENABLE_PROVIDER

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::EVENT_INSTANCE_HEADER

*Struct*

**Fields:**
- `Size: shared::minwindef::USHORT`
- `u1: EVENT_INSTANCE_HEADER_u1`
- `u2: EVENT_INSTANCE_HEADER_u2`
- `ThreadId: shared::minwindef::ULONG`
- `ProcessId: shared::minwindef::ULONG`
- `TimeStamp: um::winnt::LARGE_INTEGER`
- `RegHandle: um::winnt::ULONGLONG`
- `InstanceId: shared::minwindef::ULONG`
- `ParentInstanceId: shared::minwindef::ULONG`
- `u3: EVENT_INSTANCE_HEADER_u3`
- `ParentRegHandle: um::winnt::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_INSTANCE_HEADER`



## winapi::shared::evntrace::EVENT_INSTANCE_HEADER_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn FieldTypeFlags(self: &Self) -> &USHORT`
- `fn FieldTypeFlags_mut(self: & mut Self) -> & mut USHORT`
- `fn s(self: &Self) -> &EVENT_INSTANCE_HEADER_u1_s`
- `fn s_mut(self: & mut Self) -> & mut EVENT_INSTANCE_HEADER_u1_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_INSTANCE_HEADER_u1`



## winapi::shared::evntrace::EVENT_INSTANCE_HEADER_u1_s

*Struct*

**Fields:**
- `HeaderType: shared::minwindef::UCHAR`
- `MarkerFlags: shared::minwindef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_INSTANCE_HEADER_u1_s`



## winapi::shared::evntrace::EVENT_INSTANCE_HEADER_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Version(self: &Self) -> &ULONG`
- `fn Version_mut(self: & mut Self) -> & mut ULONG`
- `fn Class(self: &Self) -> &EVENT_INSTANCE_HEADER_u2_CLASS`
- `fn Class_mut(self: & mut Self) -> & mut EVENT_INSTANCE_HEADER_u2_CLASS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_INSTANCE_HEADER_u2`



## winapi::shared::evntrace::EVENT_INSTANCE_HEADER_u2_CLASS

*Struct*

**Fields:**
- `Type: shared::minwindef::UCHAR`
- `Level: shared::minwindef::UCHAR`
- `Version: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_INSTANCE_HEADER_u2_CLASS`



## winapi::shared::evntrace::EVENT_INSTANCE_HEADER_u3

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s1(self: &Self) -> &EVENT_INSTANCE_HEADER_u3_s1`
- `fn s1_mut(self: & mut Self) -> & mut EVENT_INSTANCE_HEADER_u3_s1`
- `fn ProcessorTime(self: &Self) -> &ULONG64`
- `fn ProcessorTime_mut(self: & mut Self) -> & mut ULONG64`
- `fn s2(self: &Self) -> &EVENT_INSTANCE_HEADER_u3_s2`
- `fn s2_mut(self: & mut Self) -> & mut EVENT_INSTANCE_HEADER_u3_s2`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_INSTANCE_HEADER_u3`



## winapi::shared::evntrace::EVENT_INSTANCE_HEADER_u3_s1

*Struct*

**Fields:**
- `KernelTime: shared::minwindef::ULONG`
- `UserTime: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_INSTANCE_HEADER_u3_s1`



## winapi::shared::evntrace::EVENT_INSTANCE_HEADER_u3_s2

*Struct*

**Fields:**
- `EventId: shared::minwindef::ULONG`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_INSTANCE_HEADER_u3_s2`



## winapi::shared::evntrace::EVENT_INSTANCE_INFO

*Struct*

**Fields:**
- `RegHandle: um::winnt::HANDLE`
- `InstanceId: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_INSTANCE_INFO`



## winapi::shared::evntrace::EVENT_LOGGER_NAME

*Constant*: `&'static str`



## winapi::shared::evntrace::EVENT_TRACE

*Struct*

**Fields:**
- `Header: EVENT_TRACE_HEADER`
- `InstanceId: shared::minwindef::ULONG`
- `ParentInstanceId: shared::minwindef::ULONG`
- `ParentGuid: shared::guiddef::GUID`
- `MofData: um::winnt::PVOID`
- `MofLength: shared::minwindef::ULONG`
- `u: EVENT_TRACE_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE`



## winapi::shared::evntrace::EVENT_TRACE_ADDTO_TRIAGE_DUMP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_ADD_HEADER_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_BUFFERING_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_COMPRESSED_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_CONTROL_FLUSH

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_CONTROL_QUERY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_CONTROL_STOP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_CONTROL_UPDATE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_DELAY_OPEN_FILE_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FILE_MODE_APPEND

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FILE_MODE_CIRCULAR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FILE_MODE_NEWFILE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FILE_MODE_NONE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FILE_MODE_PREALLOCATE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FILE_MODE_SEQUENTIAL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_ALPC

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_CSWITCH

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_DBGPRINT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_DEBUG_EVENTS

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_DISK_FILE_IO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_DISK_IO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_DISK_IO_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_DISPATCHER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_DPC

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_DRIVER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_ENABLE_RESERVE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_EXTENSION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_FILE_IO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_FILE_IO_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_FORWARD_WMI

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_IMAGE_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_INTERRUPT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_JOB

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_MEMORY_HARD_FAULTS

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_MEMORY_PAGE_FAULTS

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_NETWORK_TCPIP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_NO_SYSCONFIG

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_PROCESS

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_PROCESS_COUNTERS

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_PROFILE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_REGISTRY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_SPLIT_IO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_SYSTEMCALL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_THREAD

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_VAMAP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_FLAG_VIRTUAL_ALLOC

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_HEADER

*Struct*

**Fields:**
- `Size: shared::minwindef::USHORT`
- `u1: EVENT_TRACE_HEADER_u1`
- `u2: EVENT_TRACE_HEADER_u2`
- `ThreadId: shared::minwindef::ULONG`
- `ProcessId: shared::minwindef::ULONG`
- `TimeStamp: um::winnt::LARGE_INTEGER`
- `u3: EVENT_TRACE_HEADER_u3`
- `u4: EVENT_TRACE_HEADER_u4`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEADER`



## winapi::shared::evntrace::EVENT_TRACE_HEADER_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn FieldTypeFlags(self: &Self) -> &USHORT`
- `fn FieldTypeFlags_mut(self: & mut Self) -> & mut USHORT`
- `fn s(self: &Self) -> &EVENT_TRACE_HEADER_u1_s`
- `fn s_mut(self: & mut Self) -> & mut EVENT_TRACE_HEADER_u1_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEADER_u1`



## winapi::shared::evntrace::EVENT_TRACE_HEADER_u1_s

*Struct*

**Fields:**
- `HeaderType: shared::minwindef::UCHAR`
- `MarkerFlags: shared::minwindef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEADER_u1_s`



## winapi::shared::evntrace::EVENT_TRACE_HEADER_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Version(self: &Self) -> &ULONG`
- `fn Version_mut(self: & mut Self) -> & mut ULONG`
- `fn Class(self: &Self) -> &EVENT_TRACE_HEADER_u2_CLASS`
- `fn Class_mut(self: & mut Self) -> & mut EVENT_TRACE_HEADER_u2_CLASS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEADER_u2`



## winapi::shared::evntrace::EVENT_TRACE_HEADER_u2_CLASS

*Struct*

**Fields:**
- `Type: shared::minwindef::UCHAR`
- `Level: shared::minwindef::UCHAR`
- `Version: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEADER_u2_CLASS`



## winapi::shared::evntrace::EVENT_TRACE_HEADER_u3

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Guid(self: &Self) -> &GUID`
- `fn Guid_mut(self: & mut Self) -> & mut GUID`
- `fn GuidPtr(self: &Self) -> &ULONGLONG`
- `fn GuidPtr_mut(self: & mut Self) -> & mut ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEADER_u3`



## winapi::shared::evntrace::EVENT_TRACE_HEADER_u4

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s1(self: &Self) -> &EVENT_TRACE_HEADER_u4_s1`
- `fn s1_mut(self: & mut Self) -> & mut EVENT_TRACE_HEADER_u4_s1`
- `fn s2(self: &Self) -> &EVENT_TRACE_HEADER_u4_s2`
- `fn s2_mut(self: & mut Self) -> & mut EVENT_TRACE_HEADER_u4_s2`
- `fn ProcessorTime(self: &Self) -> &ULONG64`
- `fn ProcessorTime_mut(self: & mut Self) -> & mut ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEADER_u4`



## winapi::shared::evntrace::EVENT_TRACE_HEADER_u4_s1

*Struct*

**Fields:**
- `ClientContext: shared::minwindef::ULONG`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEADER_u4_s1`



## winapi::shared::evntrace::EVENT_TRACE_HEADER_u4_s2

*Struct*

**Fields:**
- `KernelTime: shared::minwindef::ULONG`
- `UserTime: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_HEADER_u4_s2`



## winapi::shared::evntrace::EVENT_TRACE_INDEPENDENT_SESSION_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_LOGFILEA

*Struct*

**Fields:**
- `LogFileName: um::winnt::LPSTR`
- `LoggerName: um::winnt::LPSTR`
- `CurrentTime: um::winnt::LONGLONG`
- `BuffersRead: shared::minwindef::ULONG`
- `u1: EVENT_TRACE_LOGFILE_u1`
- `CurrentEvent: EVENT_TRACE`
- `LogfileHeader: TRACE_LOGFILE_HEADER`
- `BufferCallback: PEVENT_TRACE_BUFFER_CALLBACKA`
- `BufferSize: shared::minwindef::ULONG`
- `Filled: shared::minwindef::ULONG`
- `EventsLost: shared::minwindef::ULONG`
- `u2: EVENT_TRACE_LOGFILE_u2`
- `IsKernelTrace: shared::minwindef::ULONG`
- `Context: um::winnt::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_LOGFILEA`



## winapi::shared::evntrace::EVENT_TRACE_LOGFILEW

*Struct*

**Fields:**
- `LogFileName: um::winnt::LPWSTR`
- `LoggerName: um::winnt::LPWSTR`
- `CurrentTime: um::winnt::LONGLONG`
- `BuffersRead: shared::minwindef::ULONG`
- `u1: EVENT_TRACE_LOGFILE_u1`
- `CurrentEvent: EVENT_TRACE`
- `LogfileHeader: TRACE_LOGFILE_HEADER`
- `BufferCallback: PEVENT_TRACE_BUFFER_CALLBACKW`
- `BufferSize: shared::minwindef::ULONG`
- `Filled: shared::minwindef::ULONG`
- `EventsLost: shared::minwindef::ULONG`
- `u2: EVENT_TRACE_LOGFILE_u2`
- `IsKernelTrace: shared::minwindef::ULONG`
- `Context: um::winnt::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_LOGFILEW`



## winapi::shared::evntrace::EVENT_TRACE_LOGFILE_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn LogFileMode(self: &Self) -> &ULONG`
- `fn LogFileMode_mut(self: & mut Self) -> & mut ULONG`
- `fn ProcessTraceMode(self: &Self) -> &ULONG`
- `fn ProcessTraceMode_mut(self: & mut Self) -> & mut ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_LOGFILE_u1`



## winapi::shared::evntrace::EVENT_TRACE_LOGFILE_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn EventCallback(self: &Self) -> &PEVENT_CALLBACK`
- `fn EventCallback_mut(self: & mut Self) -> & mut PEVENT_CALLBACK`
- `fn EventRecordCallback(self: &Self) -> &PEVENT_RECORD_CALLBACK`
- `fn EventRecordCallback_mut(self: & mut Self) -> & mut PEVENT_RECORD_CALLBACK`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_LOGFILE_u2`



## winapi::shared::evntrace::EVENT_TRACE_MODE_RESERVED

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_NONSTOPPABLE_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_NO_PER_PROCESSOR_BUFFERING

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_PERSIST_ON_HYBRID_SHUTDOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_PRIVATE_IN_PROC

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_PRIVATE_LOGGER_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_PROPERTIES

*Struct*

**Fields:**
- `Wnode: shared::wmistr::WNODE_HEADER`
- `BufferSize: shared::minwindef::ULONG`
- `MinimumBuffers: shared::minwindef::ULONG`
- `MaximumBuffers: shared::minwindef::ULONG`
- `MaximumFileSize: shared::minwindef::ULONG`
- `LogFileMode: shared::minwindef::ULONG`
- `FlushTimer: shared::minwindef::ULONG`
- `EnableFlags: shared::minwindef::ULONG`
- `u: EVENT_TRACE_PROPERTIES_u`
- `NumberOfBuffers: shared::minwindef::ULONG`
- `FreeBuffers: shared::minwindef::ULONG`
- `EventsLost: shared::minwindef::ULONG`
- `BuffersWritten: shared::minwindef::ULONG`
- `LogBuffersLost: shared::minwindef::ULONG`
- `RealTimeBuffersLost: shared::minwindef::ULONG`
- `LoggerThreadId: um::winnt::HANDLE`
- `LogFileNameOffset: shared::minwindef::ULONG`
- `LoggerNameOffset: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROPERTIES`



## winapi::shared::evntrace::EVENT_TRACE_PROPERTIES_V2

*Struct*

**Fields:**
- `Wnode: shared::wmistr::WNODE_HEADER`
- `BufferSize: shared::minwindef::ULONG`
- `MinimumBuffers: shared::minwindef::ULONG`
- `MaximumBuffers: shared::minwindef::ULONG`
- `MaximumFileSize: shared::minwindef::ULONG`
- `LogFileMode: shared::minwindef::ULONG`
- `FlushTimer: shared::minwindef::ULONG`
- `EnableFlags: shared::minwindef::ULONG`
- `u1: EVENT_TRACE_PROPERTIES_u`
- `NumberOfBuffers: shared::minwindef::ULONG`
- `FreeBuffers: shared::minwindef::ULONG`
- `EventsLost: shared::minwindef::ULONG`
- `BuffersWritten: shared::minwindef::ULONG`
- `LogBuffersLost: shared::minwindef::ULONG`
- `RealTimeBuffersLost: shared::minwindef::ULONG`
- `LoggerThreadId: um::winnt::HANDLE`
- `LogFileNameOffset: shared::minwindef::ULONG`
- `LoggerNameOffset: shared::minwindef::ULONG`
- `u2: EVENT_TRACE_PROPERTIES_V2_u2`
- `FilterDescCount: shared::minwindef::ULONG`
- `FilterDesc: shared::evntprov::PEVENT_FILTER_DESCRIPTOR`
- `u3: EVENT_TRACE_PROPERTIES_V2_u3`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROPERTIES_V2`



## winapi::shared::evntrace::EVENT_TRACE_PROPERTIES_V2_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn AgeLimit(self: &Self) -> &LONG`
- `fn AgeLimit_mut(self: & mut Self) -> & mut LONG`
- `fn FlushThreshold(self: &Self) -> &LONG`
- `fn FlushThreshold_mut(self: & mut Self) -> & mut LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROPERTIES_V2_u1`



## winapi::shared::evntrace::EVENT_TRACE_PROPERTIES_V2_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s(self: &Self) -> &EVENT_TRACE_PROPERTIES_V2_u2_s`
- `fn s_mut(self: & mut Self) -> & mut EVENT_TRACE_PROPERTIES_V2_u2_s`
- `fn V2Control(self: &Self) -> &ULONG`
- `fn V2Control_mut(self: & mut Self) -> & mut ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROPERTIES_V2_u2`



## winapi::shared::evntrace::EVENT_TRACE_PROPERTIES_V2_u2_s

*Struct*

**Fields:**
- `bitfield: shared::minwindef::ULONG`

**Methods:**

- `fn VersionNumber(self: &Self) -> ULONG`
- `fn set_VersionNumber(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROPERTIES_V2_u2_s`



## winapi::shared::evntrace::EVENT_TRACE_PROPERTIES_V2_u3

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s(self: &Self) -> &EVENT_TRACE_PROPERTIES_V2_u3_s`
- `fn s_mut(self: & mut Self) -> & mut EVENT_TRACE_PROPERTIES_V2_u3_s`
- `fn V2Options(self: &Self) -> &ULONG64`
- `fn V2Options_mut(self: & mut Self) -> & mut ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROPERTIES_V2_u3`



## winapi::shared::evntrace::EVENT_TRACE_PROPERTIES_V2_u3_s

*Struct*

**Fields:**
- `bitfield: shared::minwindef::ULONG`

**Methods:**

- `fn Wow(self: &Self) -> ULONG`
- `fn set_Wow(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROPERTIES_V2_u3_s`



## winapi::shared::evntrace::EVENT_TRACE_PROPERTIES_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn AgeLimit(self: &Self) -> &LONG`
- `fn AgeLimit_mut(self: & mut Self) -> & mut LONG`
- `fn FlushThreshold(self: &Self) -> &LONG`
- `fn FlushThreshold_mut(self: & mut Self) -> & mut LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_PROPERTIES_u`



## winapi::shared::evntrace::EVENT_TRACE_REAL_TIME_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_RELOG_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_SECURE_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_STOP_ON_HYBRID_SHUTDOWN

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_SYSTEM_LOGGER_MODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_ACCEPT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_ACKDUP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_ACKFULL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_ACKPART

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CHECKPOINT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_CI_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_CPU

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_DEFRAG

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_DEVICEFAMILY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_DPI

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_FLIGHTID

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_IDECHANNEL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_IRQ

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_LOGICALDISK

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_MACHINEID

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_MOBILEPLATFORM

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_NETINFO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_NIC

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_NUMANODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_OPTICALMEDIA

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_PHYSICALDISK

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_PLATFORM

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_PNP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_POWER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_PROCESSOR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_PROCESSORGROUP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_PROCESSORNUMBER

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_SERVICES

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONFIG_VIDEO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONNECT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_CONNFAIL

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_COPY_ARP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_COPY_TCP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_DBGID_RSDS

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_DC_END

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_DC_START

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_DEQUEUE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_DISCONNECT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_END

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_EXTENSION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_FLT_POSTOP_COMPLETION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_FLT_POSTOP_FAILURE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_FLT_POSTOP_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_FLT_PREOP_COMPLETION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_FLT_PREOP_FAILURE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_FLT_PREOP_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_GUIDMAP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_IO_FLUSH

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_IO_FLUSH_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_IO_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_IO_READ_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_IO_REDIRECTED_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_IO_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_IO_WRITE_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_LOAD

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_MM_AV

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_MM_COW

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_MM_DZF

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_MM_GPF

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_MM_HPF

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_MM_TF

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_OPTICAL_IO_FLUSH

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_OPTICAL_IO_FLUSH_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_OPTICAL_IO_READ

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_OPTICAL_IO_READ_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_OPTICAL_IO_WRITE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_OPTICAL_IO_WRITE_INIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_RECEIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_RECONNECT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGCLOSE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGCOMMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGCREATE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGDELETE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGDELETEVALUE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGENUMERATEKEY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGENUMERATEVALUEKEY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGFLUSH

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGKCBCREATE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGKCBDELETE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGKCBRUNDOWNBEGIN

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGKCBRUNDOWNEND

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGMOUNTHIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGOPEN

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGPREPARE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGQUERY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGQUERYMULTIPLEVALUE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGQUERYSECURITY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGQUERYVALUE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGROLLBACK

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGSETINFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGSETSECURITY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGSETVALUE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REGVIRTUALIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_REPLY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_RESUME

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_RETRANSMIT

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_SECURITY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_SEND

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_SIDINFO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_START

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_STOP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_SUSPEND

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_TERMINATE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_WINEVT_RECEIVE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_TYPE_WINEVT_SEND

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_USE_GLOBAL_SEQUENCE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_USE_KBYTES_FOR_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_USE_LOCAL_SEQUENCE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_USE_NOCPUTIME

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_USE_PAGED_MEMORY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_USE_PROCTIME

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::EVENT_TRACE_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn ClientContext(self: &Self) -> &ULONG`
- `fn ClientContext_mut(self: & mut Self) -> & mut ULONG`
- `fn BufferContext(self: &Self) -> &ETW_BUFFER_CONTEXT`
- `fn BufferContext_mut(self: & mut Self) -> & mut ETW_BUFFER_CONTEXT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> EVENT_TRACE_u`



## winapi::shared::evntrace::EnableTrace

*Function*

```rust
fn EnableTrace(Enable: ULONG, EnableFlag: ULONG, EnableLevel: ULONG, ControlGuid: LPCGUID, SessionHandle: TRACEHANDLE) -> ULONG
```



## winapi::shared::evntrace::EnableTraceEx

*Function*

```rust
fn EnableTraceEx(ProviderId: LPCGUID, SourceId: LPCGUID, TraceHandle: TRACEHANDLE, IsEnabled: ULONG, Level: UCHAR, MatchAnyKeyword: ULONGLONG, MatchAllKeyword: ULONGLONG, EnableProperty: ULONG, EnableFilterDesc: PEVENT_FILTER_DESCRIPTOR) -> ULONG
```



## winapi::shared::evntrace::EnableTraceEx2

*Function*

```rust
fn EnableTraceEx2(TraceHandle: TRACEHANDLE, ProviderId: LPCGUID, ControlCode: ULONG, Level: UCHAR, MatchAnyKeyword: ULONGLONG, MatchAllKeyword: ULONGLONG, Timeout: ULONG, EnableParameters: PENABLE_TRACE_PARAMETERS) -> ULONG
```



## winapi::shared::evntrace::EnumerateTraceGuids

*Function*

```rust
fn EnumerateTraceGuids(GuidPropertiesArray: *mut PTRACE_GUID_PROPERTIES, PropertyArrayCount: ULONG, GuidCount: PULONG) -> ULONG
```



## winapi::shared::evntrace::EnumerateTraceGuidsEx

*Function*

```rust
fn EnumerateTraceGuidsEx(TraceQueryInfoClass: TRACE_QUERY_INFO_CLASS, InBuffer: PVOID, InBufferSize: ULONG, OutBuffer: PVOID, OutBufferSize: ULONG, ReturnLength: PULONG) -> ULONG
```



## winapi::shared::evntrace::EtwCompressionModeNoDisable

*Constant*: `ETW_COMPRESSION_RESUMPTION_MODE`



## winapi::shared::evntrace::EtwCompressionModeNoRestart

*Constant*: `ETW_COMPRESSION_RESUMPTION_MODE`



## winapi::shared::evntrace::EtwCompressionModeRestart

*Constant*: `ETW_COMPRESSION_RESUMPTION_MODE`



## winapi::shared::evntrace::EtwQueryPartitionInformation

*Constant*: `ETW_PROCESS_HANDLE_INFO_TYPE`



## winapi::shared::evntrace::EtwQueryProcessHandleInfoMax

*Constant*: `ETW_PROCESS_HANDLE_INFO_TYPE`



## winapi::shared::evntrace::EventTraceConfigGuid

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::shared::evntrace::EventTraceGuid

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::shared::evntrace::FlushTraceA

*Function*

```rust
fn FlushTraceA(SessionHandle: TRACEHANDLE, SessionName: LPCSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::FlushTraceW

*Function*

```rust
fn FlushTraceW(SessionHandle: TRACEHANDLE, SessionName: LPCWSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::GLOBAL_LOGGER_NAME

*Constant*: `&'static str`



## winapi::shared::evntrace::GetTraceEnableFlags

*Function*

```rust
fn GetTraceEnableFlags(SessionHandle: TRACEHANDLE) -> ULONG
```



## winapi::shared::evntrace::GetTraceEnableLevel

*Function*

```rust
fn GetTraceEnableLevel(SessionHandle: TRACEHANDLE) -> UCHAR
```



## winapi::shared::evntrace::GetTraceLoggerHandle

*Function*

```rust
fn GetTraceLoggerHandle(Buffer: PVOID) -> TRACEHANDLE
```



## winapi::shared::evntrace::INVALID_PROCESSTRACE_HANDLE

*Constant*: `TRACEHANDLE`



## winapi::shared::evntrace::KERNEL_LOGGER_NAME

*Constant*: `&'static str`



## winapi::shared::evntrace::MAX_MOF_FIELDS

*Constant*: `shared::basetsd::SIZE_T`



## winapi::shared::evntrace::MOF_FIELD

*Struct*

**Fields:**
- `DataPtr: shared::basetsd::ULONG64`
- `Length: shared::minwindef::ULONG`
- `DataType: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MOF_FIELD`



## winapi::shared::evntrace::MaxTraceSetInfoClass

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::OpenTraceA

*Function*

```rust
fn OpenTraceA(Logfile: PEVENT_TRACE_LOGFILEA) -> TRACEHANDLE
```



## winapi::shared::evntrace::OpenTraceW

*Function*

```rust
fn OpenTraceW(Logfile: PEVENT_TRACE_LOGFILEW) -> TRACEHANDLE
```



## winapi::shared::evntrace::PCLASSIC_EVENT_ID

*Type Alias*: `*mut CLASSIC_EVENT_ID`



## winapi::shared::evntrace::PENABLE_TRACE_PARAMETERS

*Type Alias*: `*mut ENABLE_TRACE_PARAMETERS`



## winapi::shared::evntrace::PENABLE_TRACE_PARAMETERS_V1

*Type Alias*: `*mut ENABLE_TRACE_PARAMETERS_V1`



## winapi::shared::evntrace::PETW_BUFFER_CONTEXT

*Type Alias*: `*mut ETW_BUFFER_CONTEXT`



## winapi::shared::evntrace::PETW_TRACE_PARTITION_INFORMATION

*Type Alias*: `*mut ETW_TRACE_PARTITION_INFORMATION`



## winapi::shared::evntrace::PEVENT_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::shared::evntrace::PEVENT_INSTANCE_HEADER

*Type Alias*: `*mut EVENT_INSTANCE_HEADER`



## winapi::shared::evntrace::PEVENT_INSTANCE_INFO

*Type Alias*: `*mut EVENT_INSTANCE_INFO`



## winapi::shared::evntrace::PEVENT_RECORD_CALLBACK

*Type Alias*: `Option<fn(...)>`



## winapi::shared::evntrace::PEVENT_TRACE

*Type Alias*: `*mut EVENT_TRACE`



## winapi::shared::evntrace::PEVENT_TRACE_BUFFER_CALLBACKA

*Type Alias*: `Option<fn(...)>`



## winapi::shared::evntrace::PEVENT_TRACE_BUFFER_CALLBACKW

*Type Alias*: `Option<fn(...)>`



## winapi::shared::evntrace::PEVENT_TRACE_HEADER

*Type Alias*: `*mut EVENT_TRACE_HEADER`



## winapi::shared::evntrace::PEVENT_TRACE_LOGFILEA

*Type Alias*: `*mut EVENT_TRACE_LOGFILEA`



## winapi::shared::evntrace::PEVENT_TRACE_LOGFILEW

*Type Alias*: `*mut EVENT_TRACE_LOGFILEW`



## winapi::shared::evntrace::PEVENT_TRACE_PROPERTIES

*Type Alias*: `*mut EVENT_TRACE_PROPERTIES`



## winapi::shared::evntrace::PEVENT_TRACE_PROPERTIES_V2

*Type Alias*: `*mut EVENT_TRACE_PROPERTIES_V2`



## winapi::shared::evntrace::PMOF_FIELD

*Type Alias*: `*mut MOF_FIELD`



## winapi::shared::evntrace::PPROFILE_SOURCE_INFO

*Type Alias*: `*mut PROFILE_SOURCE_INFO`



## winapi::shared::evntrace::PROFILE_SOURCE_INFO

*Struct*

**Fields:**
- `NextEntryOffset: shared::minwindef::ULONG`
- `Source: shared::minwindef::ULONG`
- `MinInterval: shared::minwindef::ULONG`
- `MaxInterval: shared::minwindef::ULONG`
- `Reserved: shared::basetsd::ULONG64`
- `Description: [um::winnt::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROFILE_SOURCE_INFO`



## winapi::shared::evntrace::PTRACEHANDLE

*Type Alias*: `*mut TRACEHANDLE`



## winapi::shared::evntrace::PTRACE_ENABLE_INFO

*Type Alias*: `*mut TRACE_ENABLE_INFO`



## winapi::shared::evntrace::PTRACE_GUID_INFO

*Type Alias*: `*mut TRACE_GUID_INFO`



## winapi::shared::evntrace::PTRACE_GUID_PROPERTIES

*Type Alias*: `*mut TRACE_GUID_PROPERTIES`



## winapi::shared::evntrace::PTRACE_GUID_REGISTRATION

*Type Alias*: `*mut TRACE_GUID_REGISTRATION`



## winapi::shared::evntrace::PTRACE_LOGFILE_HEADER

*Type Alias*: `*mut TRACE_LOGFILE_HEADER`



## winapi::shared::evntrace::PTRACE_LOGFILE_HEADER32

*Type Alias*: `*mut TRACE_LOGFILE_HEADER32`



## winapi::shared::evntrace::PTRACE_LOGFILE_HEADER64

*Type Alias*: `*mut TRACE_LOGFILE_HEADER64`



## winapi::shared::evntrace::PTRACE_PERIODIC_CAPTURE_STATE_INFO

*Type Alias*: `*mut TRACE_PERIODIC_CAPTURE_STATE_INFO`



## winapi::shared::evntrace::PTRACE_PROFILE_INTERVAL

*Type Alias*: `*mut TRACE_PROFILE_INTERVAL`



## winapi::shared::evntrace::PTRACE_PROVIDER_INSTANCE_INFO

*Type Alias*: `*mut TRACE_PROVIDER_INSTANCE_INFO`



## winapi::shared::evntrace::PTRACE_VERSION_INFO

*Type Alias*: `*mut TRACE_VERSION_INFO`



## winapi::shared::evntrace::PrivateLoggerNotificationGuid

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::shared::evntrace::ProcessTrace

*Function*

```rust
fn ProcessTrace(HandleArray: PTRACEHANDLE, HandleCount: ULONG, StartTime: LPFILETIME, EndTime: LPFILETIME) -> ULONG
```



## winapi::shared::evntrace::QueryAllTracesA

*Function*

```rust
fn QueryAllTracesA(PropertyArray: *mut PEVENT_TRACE_PROPERTIES, PropertyArrayCount: ULONG, SessionCount: PULONG) -> ULONG
```



## winapi::shared::evntrace::QueryAllTracesW

*Function*

```rust
fn QueryAllTracesW(PropertyArray: *mut PEVENT_TRACE_PROPERTIES, PropertyArrayCount: ULONG, SessionCount: PULONG) -> ULONG
```



## winapi::shared::evntrace::QueryTraceA

*Function*

```rust
fn QueryTraceA(SessionHandle: TRACEHANDLE, SessionName: LPCSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::QueryTraceProcessingHandle

*Function*

```rust
fn QueryTraceProcessingHandle(ProcessingHandle: TRACEHANDLE, InformationClass: ETW_PROCESS_HANDLE_INFO_TYPE, InBuffer: PVOID, InBufferSize: ULONG, OutBuffer: PVOID, OutBufferSize: ULONG, ReturnLength: PULONG) -> ULONG
```



## winapi::shared::evntrace::QueryTraceW

*Function*

```rust
fn QueryTraceW(SessionHandle: TRACEHANDLE, SessionName: LPCWSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::RegisterTraceGuidsA

*Function*

```rust
fn RegisterTraceGuidsA(RequestAddress: WMIDPREQUEST, RequestContext: PVOID, ControlGuid: LPCGUID, GuidCount: ULONG, TraceGuidReg: PTRACE_GUID_REGISTRATION, MofImagePath: LPCSTR, MofResourceName: LPCSTR, RegistrationHandle: PTRACEHANDLE) -> ULONG
```



## winapi::shared::evntrace::RegisterTraceGuidsW

*Function*

```rust
fn RegisterTraceGuidsW(RequestAddress: WMIDPREQUEST, RequestContext: PVOID, ControlGuid: LPCGUID, GuidCount: ULONG, TraceGuidReg: PTRACE_GUID_REGISTRATION, MofImagePath: LPCWSTR, MofResourceName: LPCWSTR, RegistrationHandle: PTRACEHANDLE) -> ULONG
```



## winapi::shared::evntrace::RemoveTraceCallback

*Function*

```rust
fn RemoveTraceCallback(pGuid: LPCGUID) -> ULONG
```



## winapi::shared::evntrace::SetTraceCallback

*Function*

```rust
fn SetTraceCallback(pGuid: LPCGUID, EventCallback: PEVENT_CALLBACK) -> ULONG
```



## winapi::shared::evntrace::StartTraceA

*Function*

```rust
fn StartTraceA(SessionHandle: PTRACEHANDLE, SessionName: LPCSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::StartTraceW

*Function*

```rust
fn StartTraceW(SessionHandle: PTRACEHANDLE, SessionName: LPCWSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::StopTraceA

*Function*

```rust
fn StopTraceA(SessionHandle: TRACEHANDLE, SessionName: LPCSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::StopTraceW

*Function*

```rust
fn StopTraceW(SessionHandle: TRACEHANDLE, SessionName: LPCWSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::SystemTraceControlGuid

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::shared::evntrace::TRACEHANDLE

*Type Alias*: `*mut __TRACEHANDLE`



## winapi::shared::evntrace::TRACE_ENABLE_INFO

*Struct*

**Fields:**
- `IsEnabled: shared::minwindef::ULONG`
- `Level: shared::minwindef::UCHAR`
- `Reserved1: shared::minwindef::UCHAR`
- `LoggerId: shared::minwindef::USHORT`
- `EnabledProperty: shared::minwindef::ULONG`
- `Reserved2: shared::minwindef::ULONG`
- `MatchAnyKeyword: um::winnt::ULONGLONG`
- `MatchAllKeyword: um::winnt::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_ENABLE_INFO`



## winapi::shared::evntrace::TRACE_GUID_INFO

*Struct*

**Fields:**
- `InstanceCount: shared::minwindef::ULONG`
- `Reserved: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_GUID_INFO`



## winapi::shared::evntrace::TRACE_GUID_PROPERTIES

*Struct*

**Fields:**
- `Guid: shared::guiddef::GUID`
- `GuidType: shared::minwindef::ULONG`
- `LoggerId: shared::minwindef::ULONG`
- `EnableLevel: shared::minwindef::ULONG`
- `EnableFlags: shared::minwindef::ULONG`
- `IsEnable: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_GUID_PROPERTIES`



## winapi::shared::evntrace::TRACE_GUID_REGISTRATION

*Struct*

**Fields:**
- `Guid: shared::guiddef::LPCGUID`
- `RegHandle: um::winnt::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_GUID_REGISTRATION`



## winapi::shared::evntrace::TRACE_HEADER_FLAG_LOG_WNODE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_HEADER_FLAG_TRACED_GUID

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_HEADER_FLAG_USE_GUID_PTR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_HEADER_FLAG_USE_MOF_PTR

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_HEADER_FLAG_USE_TIMESTAMP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_INFO_CLASS

*Type Alias*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TRACE_LEVEL_CRITICAL

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntrace::TRACE_LEVEL_ERROR

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntrace::TRACE_LEVEL_INFORMATION

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntrace::TRACE_LEVEL_RESERVED6

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntrace::TRACE_LEVEL_RESERVED7

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntrace::TRACE_LEVEL_RESERVED8

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntrace::TRACE_LEVEL_RESERVED9

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntrace::TRACE_LEVEL_VERBOSE

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntrace::TRACE_LEVEL_WARNING

*Constant*: `shared::minwindef::UCHAR`



## winapi::shared::evntrace::TRACE_LOGFILE_HEADER

*Struct*

**Fields:**
- `BufferSize: shared::minwindef::ULONG`
- `u1: TRACE_LOGFILE_HEADER_u1`
- `ProviderVersion: shared::minwindef::ULONG`
- `NumberOfProcessors: shared::minwindef::ULONG`
- `EndTime: um::winnt::LARGE_INTEGER`
- `TimerResolution: shared::minwindef::ULONG`
- `MaximumFileSize: shared::minwindef::ULONG`
- `LogFileMode: shared::minwindef::ULONG`
- `BuffersWritten: shared::minwindef::ULONG`
- `u2: TRACE_LOGFILE_HEADER_u2`
- `LoggerName: um::winnt::LPWSTR`
- `LogFileName: um::winnt::LPWSTR`
- `TimeZone: um::timezoneapi::TIME_ZONE_INFORMATION`
- `BootTime: um::winnt::LARGE_INTEGER`
- `PrefFreq: um::winnt::LARGE_INTEGER`
- `StartTime: um::winnt::LARGE_INTEGER`
- `ReservedFlags: shared::minwindef::ULONG`
- `BuffersLost: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_LOGFILE_HEADER`



## winapi::shared::evntrace::TRACE_LOGFILE_HEADER32

*Struct*

**Fields:**
- `BufferSize: shared::minwindef::ULONG`
- `u1: TRACE_LOGFILE_HEADER_u1`
- `ProviderVersion: shared::minwindef::ULONG`
- `NumberOfProcessors: shared::minwindef::ULONG`
- `EndTime: um::winnt::LARGE_INTEGER`
- `TimerResolution: shared::minwindef::ULONG`
- `MaximumFileSize: shared::minwindef::ULONG`
- `LogFileMode: shared::minwindef::ULONG`
- `BuffersWritten: shared::minwindef::ULONG`
- `u2: TRACE_LOGFILE_HEADER_u2`
- `LoggerName: shared::basetsd::ULONG32`
- `LogFileName: shared::basetsd::ULONG32`
- `TimeZone: um::timezoneapi::TIME_ZONE_INFORMATION`
- `BootTime: um::winnt::LARGE_INTEGER`
- `PrefFreq: um::winnt::LARGE_INTEGER`
- `StartTime: um::winnt::LARGE_INTEGER`
- `ReservedFlags: shared::minwindef::ULONG`
- `BuffersLost: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_LOGFILE_HEADER32`



## winapi::shared::evntrace::TRACE_LOGFILE_HEADER64

*Struct*

**Fields:**
- `BufferSize: shared::minwindef::ULONG`
- `u1: TRACE_LOGFILE_HEADER_u1`
- `ProviderVersion: shared::minwindef::ULONG`
- `NumberOfProcessors: shared::minwindef::ULONG`
- `EndTime: um::winnt::LARGE_INTEGER`
- `TimerResolution: shared::minwindef::ULONG`
- `MaximumFileSize: shared::minwindef::ULONG`
- `LogFileMode: shared::minwindef::ULONG`
- `BuffersWritten: shared::minwindef::ULONG`
- `u2: TRACE_LOGFILE_HEADER_u2`
- `LoggerName: shared::basetsd::ULONG64`
- `LogFileName: shared::basetsd::ULONG64`
- `TimeZone: um::timezoneapi::TIME_ZONE_INFORMATION`
- `BootTime: um::winnt::LARGE_INTEGER`
- `PrefFreq: um::winnt::LARGE_INTEGER`
- `StartTime: um::winnt::LARGE_INTEGER`
- `ReservedFlags: shared::minwindef::ULONG`
- `BuffersLost: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_LOGFILE_HEADER64`



## winapi::shared::evntrace::TRACE_LOGFILE_HEADER_u1

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Version(self: &Self) -> &ULONG`
- `fn Version_mut(self: & mut Self) -> & mut ULONG`
- `fn VersionDetail(self: &Self) -> &TRACE_LOGFILE_HEADER_u1_VERSIONDETAIL`
- `fn VersionDetail_mut(self: & mut Self) -> & mut TRACE_LOGFILE_HEADER_u1_VERSIONDETAIL`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_LOGFILE_HEADER_u1`



## winapi::shared::evntrace::TRACE_LOGFILE_HEADER_u1_VERSIONDETAIL

*Struct*

**Fields:**
- `MajorVersion: shared::minwindef::UCHAR`
- `MinorVersion: shared::minwindef::UCHAR`
- `SubVersion: shared::minwindef::UCHAR`
- `SubMinorVersion: shared::minwindef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_LOGFILE_HEADER_u1_VERSIONDETAIL`



## winapi::shared::evntrace::TRACE_LOGFILE_HEADER_u2

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn LogInstanceGuid(self: &Self) -> &GUID`
- `fn LogInstanceGuid_mut(self: & mut Self) -> & mut GUID`
- `fn s(self: &Self) -> &TRACE_LOGFILE_HEADER_u2_s`
- `fn s_mut(self: & mut Self) -> & mut TRACE_LOGFILE_HEADER_u2_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_LOGFILE_HEADER_u2`



## winapi::shared::evntrace::TRACE_LOGFILE_HEADER_u2_s

*Struct*

**Fields:**
- `StartBuffers: shared::minwindef::ULONG`
- `PointerSize: shared::minwindef::ULONG`
- `EventsLost: shared::minwindef::ULONG`
- `CpuSpeedInMHz: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_LOGFILE_HEADER_u2_s`



## winapi::shared::evntrace::TRACE_MESSAGE_COMPONENTID

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_MESSAGE_FLAG_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_MESSAGE_GUID

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_MESSAGE_MAXIMUM_SIZE

*Constant*: `shared::basetsd::SIZE_T`



## winapi::shared::evntrace::TRACE_MESSAGE_PERFORMANCE_TIMESTAMP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_MESSAGE_POINTER32

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_MESSAGE_POINTER64

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_MESSAGE_SEQUENCE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_MESSAGE_SYSTEMINFO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_MESSAGE_TIMESTAMP

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::evntrace::TRACE_PERIODIC_CAPTURE_STATE_INFO

*Struct*

**Fields:**
- `CaptureStateFrequencyInSeconds: shared::minwindef::ULONG`
- `ProviderCount: shared::minwindef::USHORT`
- `Reserved: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_PERIODIC_CAPTURE_STATE_INFO`



## winapi::shared::evntrace::TRACE_PROFILE_INTERVAL

*Struct*

**Fields:**
- `Source: shared::minwindef::ULONG`
- `Interval: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_PROFILE_INTERVAL`



## winapi::shared::evntrace::TRACE_PROVIDER_FLAG_LEGACY

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::TRACE_PROVIDER_FLAG_PRE_ENABLE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::evntrace::TRACE_PROVIDER_INSTANCE_INFO

*Struct*

**Fields:**
- `NameOffset: shared::minwindef::ULONG`
- `EnableCount: shared::minwindef::ULONG`
- `Pid: shared::minwindef::ULONG`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_PROVIDER_INSTANCE_INFO`



## winapi::shared::evntrace::TRACE_QUERY_INFO_CLASS

*Type Alias*: `u32`



## winapi::shared::evntrace::TRACE_VERSION_INFO

*Struct*

**Fields:**
- `EtwTraceProcessingVersion: shared::minwindef::UINT`
- `Reserved: shared::minwindef::UINT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRACE_VERSION_INFO`



## winapi::shared::evntrace::TraceCompressionInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceDisallowListQuery

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceEvent

*Function*

```rust
fn TraceEvent(SessionHandle: TRACEHANDLE, EventTrace: PEVENT_TRACE_HEADER) -> ULONG
```



## winapi::shared::evntrace::TraceEventInstance

*Function*

```rust
fn TraceEventInstance(SessionHandle: TRACEHANDLE, EventTrace: PEVENT_TRACE_HEADER, pInstInfo: PEVENT_INSTANCE_INFO, pParentInstInfo: PEVENT_INSTANCE_INFO) -> ULONG
```



## winapi::shared::evntrace::TraceGroupQueryInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceGroupQueryList

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceGuidQueryInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceGuidQueryList

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceGuidQueryProcess

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceMaxLoggersQuery

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceMessage

*Function*

```rust
fn TraceMessage(SessionHandle: TRACEHANDLE, MessageFlags: ULONG, MessageGuid: LPGUID, MessageNumber: USHORT) -> ULONG
```



## winapi::shared::evntrace::TraceMessageVa

*Function*

```rust
fn TraceMessageVa(SessionHandle: TRACEHANDLE, MessageFlags: ULONG, MessageGuid: LPGUID, MessageNumber: USHORT, MessageArgList: va_list)
```



## winapi::shared::evntrace::TracePeriodicCaptureStateInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TracePeriodicCaptureStateListInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TracePmcCounterListInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TracePmcEventListInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceProfileSourceConfigInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceProfileSourceListInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceProviderBinaryTracking

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceQueryInformation

*Function*

```rust
fn TraceQueryInformation(SessionHandle: TRACEHANDLE, InformationClass: TRACE_QUERY_INFO_CLASS, TraceInformation: PVOID, InformationLength: ULONG, ReturnLength: PULONG) -> ULONG
```



## winapi::shared::evntrace::TraceSampledProfileIntervalInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceSetDisallowList

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceSetInformation

*Function*

```rust
fn TraceSetInformation(SessionHandle: TRACEHANDLE, InformationClass: TRACE_INFO_CLASS, TraceInformation: PVOID, InformationLength: ULONG) -> ULONG
```



## winapi::shared::evntrace::TraceStackTracingInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceSystemTraceEnableFlagsInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::TraceVersionInfo

*Constant*: `TRACE_QUERY_INFO_CLASS`



## winapi::shared::evntrace::UnregisterTraceGuids

*Function*

```rust
fn UnregisterTraceGuids(RegistrationHandle: TRACEHANDLE) -> ULONG
```



## winapi::shared::evntrace::UpdateTraceA

*Function*

```rust
fn UpdateTraceA(SessionHandle: TRACEHANDLE, SessionName: LPCSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::UpdateTraceW

*Function*

```rust
fn UpdateTraceW(SessionHandle: TRACEHANDLE, SessionName: LPCWSTR, Properties: PEVENT_TRACE_PROPERTIES) -> ULONG
```



## winapi::shared::evntrace::WMIDPREQUEST

*Type Alias*: `Option<fn(...)>`



## winapi::shared::evntrace::__TRACEHANDLE

*Enum*



