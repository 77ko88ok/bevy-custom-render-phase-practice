**winapi > shared > ntstatus**

# Module: shared::ntstatus

## Contents

**Constants**

- [`DBG_APP_NOT_IDLE`](#dbg_app_not_idle)
- [`DBG_COMMAND_EXCEPTION`](#dbg_command_exception)
- [`DBG_CONTINUE`](#dbg_continue)
- [`DBG_CONTROL_BREAK`](#dbg_control_break)
- [`DBG_CONTROL_C`](#dbg_control_c)
- [`DBG_EXCEPTION_HANDLED`](#dbg_exception_handled)
- [`DBG_EXCEPTION_NOT_HANDLED`](#dbg_exception_not_handled)
- [`DBG_NO_STATE_CHANGE`](#dbg_no_state_change)
- [`DBG_PRINTEXCEPTION_C`](#dbg_printexception_c)
- [`DBG_PRINTEXCEPTION_WIDE_C`](#dbg_printexception_wide_c)
- [`DBG_REPLY_LATER`](#dbg_reply_later)
- [`DBG_RIPEXCEPTION`](#dbg_ripexception)
- [`DBG_TERMINATE_PROCESS`](#dbg_terminate_process)
- [`DBG_TERMINATE_THREAD`](#dbg_terminate_thread)
- [`DBG_UNABLE_TO_PROVIDE_HANDLE`](#dbg_unable_to_provide_handle)
- [`EPT_NT_CANT_CREATE`](#ept_nt_cant_create)
- [`EPT_NT_CANT_PERFORM_OP`](#ept_nt_cant_perform_op)
- [`EPT_NT_INVALID_ENTRY`](#ept_nt_invalid_entry)
- [`EPT_NT_NOT_REGISTERED`](#ept_nt_not_registered)
- [`FACILITY_ACPI_ERROR_CODE`](#facility_acpi_error_code)
- [`FACILITY_AUDIO_KERNEL`](#facility_audio_kernel)
- [`FACILITY_BCD_ERROR_CODE`](#facility_bcd_error_code)
- [`FACILITY_BTH_ATT`](#facility_bth_att)
- [`FACILITY_CLUSTER_ERROR_CODE`](#facility_cluster_error_code)
- [`FACILITY_CODCLASS_ERROR_CODE`](#facility_codclass_error_code)
- [`FACILITY_COMMONLOG`](#facility_commonlog)
- [`FACILITY_DEBUGGER`](#facility_debugger)
- [`FACILITY_DRIVER_FRAMEWORK`](#facility_driver_framework)
- [`FACILITY_FILTER_MANAGER`](#facility_filter_manager)
- [`FACILITY_FIREWIRE_ERROR_CODE`](#facility_firewire_error_code)
- [`FACILITY_FVE_ERROR_CODE`](#facility_fve_error_code)
- [`FACILITY_FWP_ERROR_CODE`](#facility_fwp_error_code)
- [`FACILITY_GRAPHICS_KERNEL`](#facility_graphics_kernel)
- [`FACILITY_HID_ERROR_CODE`](#facility_hid_error_code)
- [`FACILITY_HYPERVISOR`](#facility_hypervisor)
- [`FACILITY_INTERIX`](#facility_interix)
- [`FACILITY_IO_ERROR_CODE`](#facility_io_error_code)
- [`FACILITY_IPSEC`](#facility_ipsec)
- [`FACILITY_LICENSING`](#facility_licensing)
- [`FACILITY_MAXIMUM_VALUE`](#facility_maximum_value)
- [`FACILITY_MONITOR`](#facility_monitor)
- [`FACILITY_NDIS_ERROR_CODE`](#facility_ndis_error_code)
- [`FACILITY_NTCERT`](#facility_ntcert)
- [`FACILITY_NTSSPI`](#facility_ntsspi)
- [`FACILITY_NTWIN32`](#facility_ntwin32)
- [`FACILITY_PLATFORM_MANIFEST`](#facility_platform_manifest)
- [`FACILITY_RDBSS`](#facility_rdbss)
- [`FACILITY_RESUME_KEY_FILTER`](#facility_resume_key_filter)
- [`FACILITY_RPC_RUNTIME`](#facility_rpc_runtime)
- [`FACILITY_RPC_STUBS`](#facility_rpc_stubs)
- [`FACILITY_RTPM`](#facility_rtpm)
- [`FACILITY_SDBUS`](#facility_sdbus)
- [`FACILITY_SECUREBOOT`](#facility_secureboot)
- [`FACILITY_SECURITY_CORE`](#facility_security_core)
- [`FACILITY_SHARED_VHDX`](#facility_shared_vhdx)
- [`FACILITY_SMB`](#facility_smb)
- [`FACILITY_SPACES`](#facility_spaces)
- [`FACILITY_SXS_ERROR_CODE`](#facility_sxs_error_code)
- [`FACILITY_SYSTEM_INTEGRITY`](#facility_system_integrity)
- [`FACILITY_TERMINAL_SERVER`](#facility_terminal_server)
- [`FACILITY_TPM`](#facility_tpm)
- [`FACILITY_TRANSACTION`](#facility_transaction)
- [`FACILITY_USB_ERROR_CODE`](#facility_usb_error_code)
- [`FACILITY_VIDEO`](#facility_video)
- [`FACILITY_VIRTUALIZATION`](#facility_virtualization)
- [`FACILITY_VOLMGR`](#facility_volmgr)
- [`FACILITY_VOLSNAP`](#facility_volsnap)
- [`FACILITY_VSM`](#facility_vsm)
- [`FACILITY_WIN32K_NTGDI`](#facility_win32k_ntgdi)
- [`FACILITY_WIN32K_NTUSER`](#facility_win32k_ntuser)
- [`FACILTIY_MUI_ERROR_CODE`](#faciltiy_mui_error_code)
- [`RPC_NT_ADDRESS_ERROR`](#rpc_nt_address_error)
- [`RPC_NT_ALREADY_LISTENING`](#rpc_nt_already_listening)
- [`RPC_NT_ALREADY_REGISTERED`](#rpc_nt_already_registered)
- [`RPC_NT_BAD_STUB_DATA`](#rpc_nt_bad_stub_data)
- [`RPC_NT_BINDING_HAS_NO_AUTH`](#rpc_nt_binding_has_no_auth)
- [`RPC_NT_BINDING_INCOMPLETE`](#rpc_nt_binding_incomplete)
- [`RPC_NT_BYTE_COUNT_TOO_SMALL`](#rpc_nt_byte_count_too_small)
- [`RPC_NT_CALL_CANCELLED`](#rpc_nt_call_cancelled)
- [`RPC_NT_CALL_FAILED`](#rpc_nt_call_failed)
- [`RPC_NT_CALL_FAILED_DNE`](#rpc_nt_call_failed_dne)
- [`RPC_NT_CALL_IN_PROGRESS`](#rpc_nt_call_in_progress)
- [`RPC_NT_CANNOT_SUPPORT`](#rpc_nt_cannot_support)
- [`RPC_NT_CANT_CREATE_ENDPOINT`](#rpc_nt_cant_create_endpoint)
- [`RPC_NT_COMM_FAILURE`](#rpc_nt_comm_failure)
- [`RPC_NT_COOKIE_AUTH_FAILED`](#rpc_nt_cookie_auth_failed)
- [`RPC_NT_DUPLICATE_ENDPOINT`](#rpc_nt_duplicate_endpoint)
- [`RPC_NT_ENTRY_ALREADY_EXISTS`](#rpc_nt_entry_already_exists)
- [`RPC_NT_ENTRY_NOT_FOUND`](#rpc_nt_entry_not_found)
- [`RPC_NT_ENUM_VALUE_OUT_OF_RANGE`](#rpc_nt_enum_value_out_of_range)
- [`RPC_NT_FP_DIV_ZERO`](#rpc_nt_fp_div_zero)
- [`RPC_NT_FP_OVERFLOW`](#rpc_nt_fp_overflow)
- [`RPC_NT_FP_UNDERFLOW`](#rpc_nt_fp_underflow)
- [`RPC_NT_GROUP_MEMBER_NOT_FOUND`](#rpc_nt_group_member_not_found)
- [`RPC_NT_INCOMPLETE_NAME`](#rpc_nt_incomplete_name)
- [`RPC_NT_INTERFACE_NOT_FOUND`](#rpc_nt_interface_not_found)
- [`RPC_NT_INTERNAL_ERROR`](#rpc_nt_internal_error)
- [`RPC_NT_INVALID_ASYNC_CALL`](#rpc_nt_invalid_async_call)
- [`RPC_NT_INVALID_ASYNC_HANDLE`](#rpc_nt_invalid_async_handle)
- [`RPC_NT_INVALID_AUTH_IDENTITY`](#rpc_nt_invalid_auth_identity)
- [`RPC_NT_INVALID_BINDING`](#rpc_nt_invalid_binding)
- [`RPC_NT_INVALID_BOUND`](#rpc_nt_invalid_bound)
- [`RPC_NT_INVALID_ENDPOINT_FORMAT`](#rpc_nt_invalid_endpoint_format)
- [`RPC_NT_INVALID_ES_ACTION`](#rpc_nt_invalid_es_action)
- [`RPC_NT_INVALID_NAF_ID`](#rpc_nt_invalid_naf_id)
- [`RPC_NT_INVALID_NAME_SYNTAX`](#rpc_nt_invalid_name_syntax)
- [`RPC_NT_INVALID_NETWORK_OPTIONS`](#rpc_nt_invalid_network_options)
- [`RPC_NT_INVALID_NET_ADDR`](#rpc_nt_invalid_net_addr)
- [`RPC_NT_INVALID_OBJECT`](#rpc_nt_invalid_object)
- [`RPC_NT_INVALID_PIPE_OBJECT`](#rpc_nt_invalid_pipe_object)
- [`RPC_NT_INVALID_PIPE_OPERATION`](#rpc_nt_invalid_pipe_operation)
- [`RPC_NT_INVALID_RPC_PROTSEQ`](#rpc_nt_invalid_rpc_protseq)
- [`RPC_NT_INVALID_STRING_BINDING`](#rpc_nt_invalid_string_binding)
- [`RPC_NT_INVALID_STRING_UUID`](#rpc_nt_invalid_string_uuid)
- [`RPC_NT_INVALID_TAG`](#rpc_nt_invalid_tag)
- [`RPC_NT_INVALID_TIMEOUT`](#rpc_nt_invalid_timeout)
- [`RPC_NT_INVALID_VERS_OPTION`](#rpc_nt_invalid_vers_option)
- [`RPC_NT_MAX_CALLS_TOO_SMALL`](#rpc_nt_max_calls_too_small)
- [`RPC_NT_NAME_SERVICE_UNAVAILABLE`](#rpc_nt_name_service_unavailable)
- [`RPC_NT_NOTHING_TO_EXPORT`](#rpc_nt_nothing_to_export)
- [`RPC_NT_NOT_ALL_OBJS_UNEXPORTED`](#rpc_nt_not_all_objs_unexported)
- [`RPC_NT_NOT_CANCELLED`](#rpc_nt_not_cancelled)
- [`RPC_NT_NOT_LISTENING`](#rpc_nt_not_listening)
- [`RPC_NT_NOT_RPC_ERROR`](#rpc_nt_not_rpc_error)
- [`RPC_NT_NO_BINDINGS`](#rpc_nt_no_bindings)
- [`RPC_NT_NO_CALL_ACTIVE`](#rpc_nt_no_call_active)
- [`RPC_NT_NO_CONTEXT_AVAILABLE`](#rpc_nt_no_context_available)
- [`RPC_NT_NO_ENDPOINT_FOUND`](#rpc_nt_no_endpoint_found)
- [`RPC_NT_NO_ENTRY_NAME`](#rpc_nt_no_entry_name)
- [`RPC_NT_NO_INTERFACES`](#rpc_nt_no_interfaces)
- [`RPC_NT_NO_MORE_BINDINGS`](#rpc_nt_no_more_bindings)
- [`RPC_NT_NO_MORE_ENTRIES`](#rpc_nt_no_more_entries)
- [`RPC_NT_NO_MORE_MEMBERS`](#rpc_nt_no_more_members)
- [`RPC_NT_NO_PRINC_NAME`](#rpc_nt_no_princ_name)
- [`RPC_NT_NO_PROTSEQS`](#rpc_nt_no_protseqs)
- [`RPC_NT_NO_PROTSEQS_REGISTERED`](#rpc_nt_no_protseqs_registered)
- [`RPC_NT_NULL_REF_POINTER`](#rpc_nt_null_ref_pointer)
- [`RPC_NT_OBJECT_NOT_FOUND`](#rpc_nt_object_not_found)
- [`RPC_NT_OUT_OF_RESOURCES`](#rpc_nt_out_of_resources)
- [`RPC_NT_PIPE_CLOSED`](#rpc_nt_pipe_closed)
- [`RPC_NT_PIPE_DISCIPLINE_ERROR`](#rpc_nt_pipe_discipline_error)
- [`RPC_NT_PIPE_EMPTY`](#rpc_nt_pipe_empty)
- [`RPC_NT_PROCNUM_OUT_OF_RANGE`](#rpc_nt_procnum_out_of_range)
- [`RPC_NT_PROTOCOL_ERROR`](#rpc_nt_protocol_error)
- [`RPC_NT_PROTSEQ_NOT_FOUND`](#rpc_nt_protseq_not_found)
- [`RPC_NT_PROTSEQ_NOT_SUPPORTED`](#rpc_nt_protseq_not_supported)
- [`RPC_NT_PROXY_ACCESS_DENIED`](#rpc_nt_proxy_access_denied)
- [`RPC_NT_SEC_PKG_ERROR`](#rpc_nt_sec_pkg_error)
- [`RPC_NT_SEND_INCOMPLETE`](#rpc_nt_send_incomplete)
- [`RPC_NT_SERVER_TOO_BUSY`](#rpc_nt_server_too_busy)
- [`RPC_NT_SERVER_UNAVAILABLE`](#rpc_nt_server_unavailable)
- [`RPC_NT_SS_CANNOT_GET_CALL_HANDLE`](#rpc_nt_ss_cannot_get_call_handle)
- [`RPC_NT_SS_CHAR_TRANS_OPEN_FAIL`](#rpc_nt_ss_char_trans_open_fail)
- [`RPC_NT_SS_CHAR_TRANS_SHORT_FILE`](#rpc_nt_ss_char_trans_short_file)
- [`RPC_NT_SS_CONTEXT_DAMAGED`](#rpc_nt_ss_context_damaged)
- [`RPC_NT_SS_CONTEXT_MISMATCH`](#rpc_nt_ss_context_mismatch)
- [`RPC_NT_SS_HANDLES_MISMATCH`](#rpc_nt_ss_handles_mismatch)
- [`RPC_NT_SS_IN_NULL_CONTEXT`](#rpc_nt_ss_in_null_context)
- [`RPC_NT_STRING_TOO_LONG`](#rpc_nt_string_too_long)
- [`RPC_NT_TYPE_ALREADY_REGISTERED`](#rpc_nt_type_already_registered)
- [`RPC_NT_UNKNOWN_AUTHN_LEVEL`](#rpc_nt_unknown_authn_level)
- [`RPC_NT_UNKNOWN_AUTHN_SERVICE`](#rpc_nt_unknown_authn_service)
- [`RPC_NT_UNKNOWN_AUTHN_TYPE`](#rpc_nt_unknown_authn_type)
- [`RPC_NT_UNKNOWN_AUTHZ_SERVICE`](#rpc_nt_unknown_authz_service)
- [`RPC_NT_UNKNOWN_IF`](#rpc_nt_unknown_if)
- [`RPC_NT_UNKNOWN_MGR_TYPE`](#rpc_nt_unknown_mgr_type)
- [`RPC_NT_UNSUPPORTED_AUTHN_LEVEL`](#rpc_nt_unsupported_authn_level)
- [`RPC_NT_UNSUPPORTED_NAME_SYNTAX`](#rpc_nt_unsupported_name_syntax)
- [`RPC_NT_UNSUPPORTED_TRANS_SYN`](#rpc_nt_unsupported_trans_syn)
- [`RPC_NT_UNSUPPORTED_TYPE`](#rpc_nt_unsupported_type)
- [`RPC_NT_UUID_LOCAL_ONLY`](#rpc_nt_uuid_local_only)
- [`RPC_NT_UUID_NO_ADDRESS`](#rpc_nt_uuid_no_address)
- [`RPC_NT_WRONG_ES_VERSION`](#rpc_nt_wrong_es_version)
- [`RPC_NT_WRONG_KIND_OF_BINDING`](#rpc_nt_wrong_kind_of_binding)
- [`RPC_NT_WRONG_PIPE_VERSION`](#rpc_nt_wrong_pipe_version)
- [`RPC_NT_WRONG_STUB_VERSION`](#rpc_nt_wrong_stub_version)
- [`RPC_NT_ZERO_DIVIDE`](#rpc_nt_zero_divide)
- [`STATUS_ABANDONED`](#status_abandoned)
- [`STATUS_ABANDONED_WAIT_0`](#status_abandoned_wait_0)
- [`STATUS_ABANDONED_WAIT_63`](#status_abandoned_wait_63)
- [`STATUS_ABANDON_HIBERFILE`](#status_abandon_hiberfile)
- [`STATUS_ABIOS_INVALID_COMMAND`](#status_abios_invalid_command)
- [`STATUS_ABIOS_INVALID_LID`](#status_abios_invalid_lid)
- [`STATUS_ABIOS_INVALID_SELECTOR`](#status_abios_invalid_selector)
- [`STATUS_ABIOS_LID_ALREADY_OWNED`](#status_abios_lid_already_owned)
- [`STATUS_ABIOS_LID_NOT_EXIST`](#status_abios_lid_not_exist)
- [`STATUS_ABIOS_NOT_LID_OWNER`](#status_abios_not_lid_owner)
- [`STATUS_ABIOS_NOT_PRESENT`](#status_abios_not_present)
- [`STATUS_ABIOS_SELECTOR_NOT_AVAILABLE`](#status_abios_selector_not_available)
- [`STATUS_ACCESS_AUDIT_BY_POLICY`](#status_access_audit_by_policy)
- [`STATUS_ACCESS_DENIED`](#status_access_denied)
- [`STATUS_ACCESS_DISABLED_BY_POLICY_DEFAULT`](#status_access_disabled_by_policy_default)
- [`STATUS_ACCESS_DISABLED_BY_POLICY_OTHER`](#status_access_disabled_by_policy_other)
- [`STATUS_ACCESS_DISABLED_BY_POLICY_PATH`](#status_access_disabled_by_policy_path)
- [`STATUS_ACCESS_DISABLED_BY_POLICY_PUBLISHER`](#status_access_disabled_by_policy_publisher)
- [`STATUS_ACCESS_DISABLED_NO_SAFER_UI_BY_POLICY`](#status_access_disabled_no_safer_ui_by_policy)
- [`STATUS_ACCESS_VIOLATION`](#status_access_violation)
- [`STATUS_ACCOUNT_DISABLED`](#status_account_disabled)
- [`STATUS_ACCOUNT_EXPIRED`](#status_account_expired)
- [`STATUS_ACCOUNT_LOCKED_OUT`](#status_account_locked_out)
- [`STATUS_ACCOUNT_RESTRICTION`](#status_account_restriction)
- [`STATUS_ACPI_ACQUIRE_GLOBAL_LOCK`](#status_acpi_acquire_global_lock)
- [`STATUS_ACPI_ADDRESS_NOT_MAPPED`](#status_acpi_address_not_mapped)
- [`STATUS_ACPI_ALREADY_INITIALIZED`](#status_acpi_already_initialized)
- [`STATUS_ACPI_ASSERT_FAILED`](#status_acpi_assert_failed)
- [`STATUS_ACPI_FATAL`](#status_acpi_fatal)
- [`STATUS_ACPI_HANDLER_COLLISION`](#status_acpi_handler_collision)
- [`STATUS_ACPI_INCORRECT_ARGUMENT_COUNT`](#status_acpi_incorrect_argument_count)
- [`STATUS_ACPI_INVALID_ACCESS_SIZE`](#status_acpi_invalid_access_size)
- [`STATUS_ACPI_INVALID_ARGTYPE`](#status_acpi_invalid_argtype)
- [`STATUS_ACPI_INVALID_ARGUMENT`](#status_acpi_invalid_argument)
- [`STATUS_ACPI_INVALID_DATA`](#status_acpi_invalid_data)
- [`STATUS_ACPI_INVALID_EVENTTYPE`](#status_acpi_invalid_eventtype)
- [`STATUS_ACPI_INVALID_INDEX`](#status_acpi_invalid_index)
- [`STATUS_ACPI_INVALID_MUTEX_LEVEL`](#status_acpi_invalid_mutex_level)
- [`STATUS_ACPI_INVALID_OBJTYPE`](#status_acpi_invalid_objtype)
- [`STATUS_ACPI_INVALID_OPCODE`](#status_acpi_invalid_opcode)
- [`STATUS_ACPI_INVALID_REGION`](#status_acpi_invalid_region)
- [`STATUS_ACPI_INVALID_SUPERNAME`](#status_acpi_invalid_supername)
- [`STATUS_ACPI_INVALID_TABLE`](#status_acpi_invalid_table)
- [`STATUS_ACPI_INVALID_TARGETTYPE`](#status_acpi_invalid_targettype)
- [`STATUS_ACPI_MUTEX_NOT_OWNED`](#status_acpi_mutex_not_owned)
- [`STATUS_ACPI_MUTEX_NOT_OWNER`](#status_acpi_mutex_not_owner)
- [`STATUS_ACPI_NOT_INITIALIZED`](#status_acpi_not_initialized)
- [`STATUS_ACPI_POWER_REQUEST_FAILED`](#status_acpi_power_request_failed)
- [`STATUS_ACPI_REG_HANDLER_FAILED`](#status_acpi_reg_handler_failed)
- [`STATUS_ACPI_RS_ACCESS`](#status_acpi_rs_access)
- [`STATUS_ACPI_STACK_OVERFLOW`](#status_acpi_stack_overflow)
- [`STATUS_ADAPTER_HARDWARE_ERROR`](#status_adapter_hardware_error)
- [`STATUS_ADDRESS_ALREADY_ASSOCIATED`](#status_address_already_associated)
- [`STATUS_ADDRESS_ALREADY_EXISTS`](#status_address_already_exists)
- [`STATUS_ADDRESS_CLOSED`](#status_address_closed)
- [`STATUS_ADDRESS_NOT_ASSOCIATED`](#status_address_not_associated)
- [`STATUS_ADVANCED_INSTALLER_FAILED`](#status_advanced_installer_failed)
- [`STATUS_AGENTS_EXHAUSTED`](#status_agents_exhausted)
- [`STATUS_ALERTED`](#status_alerted)
- [`STATUS_ALIAS_EXISTS`](#status_alias_exists)
- [`STATUS_ALLOCATE_BUCKET`](#status_allocate_bucket)
- [`STATUS_ALLOTTED_SPACE_EXCEEDED`](#status_allotted_space_exceeded)
- [`STATUS_ALL_SIDS_FILTERED`](#status_all_sids_filtered)
- [`STATUS_ALL_USER_TRUST_QUOTA_EXCEEDED`](#status_all_user_trust_quota_exceeded)
- [`STATUS_ALPC_CHECK_COMPLETION_LIST`](#status_alpc_check_completion_list)
- [`STATUS_ALREADY_COMMITTED`](#status_already_committed)
- [`STATUS_ALREADY_COMPLETE`](#status_already_complete)
- [`STATUS_ALREADY_DISCONNECTED`](#status_already_disconnected)
- [`STATUS_ALREADY_REGISTERED`](#status_already_registered)
- [`STATUS_ALREADY_WIN32`](#status_already_win32)
- [`STATUS_AMBIGUOUS_SYSTEM_DEVICE`](#status_ambiguous_system_device)
- [`STATUS_APC_RETURNED_WHILE_IMPERSONATING`](#status_apc_returned_while_impersonating)
- [`STATUS_APISET_NOT_HOSTED`](#status_apiset_not_hosted)
- [`STATUS_APISET_NOT_PRESENT`](#status_apiset_not_present)
- [`STATUS_APPHELP_BLOCK`](#status_apphelp_block)
- [`STATUS_APPX_INTEGRITY_FAILURE_CLR_NGEN`](#status_appx_integrity_failure_clr_ngen)
- [`STATUS_APP_DATA_CORRUPT`](#status_app_data_corrupt)
- [`STATUS_APP_DATA_EXPIRED`](#status_app_data_expired)
- [`STATUS_APP_DATA_LIMIT_EXCEEDED`](#status_app_data_limit_exceeded)
- [`STATUS_APP_DATA_NOT_FOUND`](#status_app_data_not_found)
- [`STATUS_APP_DATA_REBOOT_REQUIRED`](#status_app_data_reboot_required)
- [`STATUS_APP_INIT_FAILURE`](#status_app_init_failure)
- [`STATUS_ARBITRATION_UNHANDLED`](#status_arbitration_unhandled)
- [`STATUS_ARRAY_BOUNDS_EXCEEDED`](#status_array_bounds_exceeded)
- [`STATUS_ASSERTION_FAILURE`](#status_assertion_failure)
- [`STATUS_AUDIO_ENGINE_NODE_NOT_FOUND`](#status_audio_engine_node_not_found)
- [`STATUS_AUDITING_DISABLED`](#status_auditing_disabled)
- [`STATUS_AUDIT_FAILED`](#status_audit_failed)
- [`STATUS_AUTHENTICATION_FIREWALL_FAILED`](#status_authentication_firewall_failed)
- [`STATUS_AUTHIP_FAILURE`](#status_authip_failure)
- [`STATUS_AUTH_TAG_MISMATCH`](#status_auth_tag_mismatch)
- [`STATUS_BACKUP_CONTROLLER`](#status_backup_controller)
- [`STATUS_BAD_BINDINGS`](#status_bad_bindings)
- [`STATUS_BAD_CLUSTERS`](#status_bad_clusters)
- [`STATUS_BAD_COMPRESSION_BUFFER`](#status_bad_compression_buffer)
- [`STATUS_BAD_CURRENT_DIRECTORY`](#status_bad_current_directory)
- [`STATUS_BAD_DATA`](#status_bad_data)
- [`STATUS_BAD_DESCRIPTOR_FORMAT`](#status_bad_descriptor_format)
- [`STATUS_BAD_DEVICE_TYPE`](#status_bad_device_type)
- [`STATUS_BAD_DLL_ENTRYPOINT`](#status_bad_dll_entrypoint)
- [`STATUS_BAD_FILE_TYPE`](#status_bad_file_type)
- [`STATUS_BAD_FUNCTION_TABLE`](#status_bad_function_table)
- [`STATUS_BAD_IMPERSONATION_LEVEL`](#status_bad_impersonation_level)
- [`STATUS_BAD_INHERITANCE_ACL`](#status_bad_inheritance_acl)
- [`STATUS_BAD_INITIAL_PC`](#status_bad_initial_pc)
- [`STATUS_BAD_INITIAL_STACK`](#status_bad_initial_stack)
- [`STATUS_BAD_KEY`](#status_bad_key)
- [`STATUS_BAD_LOGON_SESSION_STATE`](#status_bad_logon_session_state)
- [`STATUS_BAD_MASTER_BOOT_RECORD`](#status_bad_master_boot_record)
- [`STATUS_BAD_MCFG_TABLE`](#status_bad_mcfg_table)
- [`STATUS_BAD_NETWORK_NAME`](#status_bad_network_name)
- [`STATUS_BAD_NETWORK_PATH`](#status_bad_network_path)
- [`STATUS_BAD_REMOTE_ADAPTER`](#status_bad_remote_adapter)
- [`STATUS_BAD_SERVICE_ENTRYPOINT`](#status_bad_service_entrypoint)
- [`STATUS_BAD_STACK`](#status_bad_stack)
- [`STATUS_BAD_TOKEN_TYPE`](#status_bad_token_type)
- [`STATUS_BAD_VALIDATION_CLASS`](#status_bad_validation_class)
- [`STATUS_BAD_WORKING_SET_LIMIT`](#status_bad_working_set_limit)
- [`STATUS_BCD_NOT_ALL_ENTRIES_IMPORTED`](#status_bcd_not_all_entries_imported)
- [`STATUS_BCD_NOT_ALL_ENTRIES_SYNCHRONIZED`](#status_bcd_not_all_entries_synchronized)
- [`STATUS_BCD_TOO_MANY_ELEMENTS`](#status_bcd_too_many_elements)
- [`STATUS_BEGINNING_OF_MEDIA`](#status_beginning_of_media)
- [`STATUS_BEYOND_VDL`](#status_beyond_vdl)
- [`STATUS_BIOS_FAILED_TO_CONNECT_INTERRUPT`](#status_bios_failed_to_connect_interrupt)
- [`STATUS_BIZRULES_NOT_ENABLED`](#status_bizrules_not_enabled)
- [`STATUS_BLOCKED_BY_PARENTAL_CONTROLS`](#status_blocked_by_parental_controls)
- [`STATUS_BLOCK_TOO_MANY_REFERENCES`](#status_block_too_many_references)
- [`STATUS_BREAKPOINT`](#status_breakpoint)
- [`STATUS_BTH_ATT_ATTRIBUTE_NOT_FOUND`](#status_bth_att_attribute_not_found)
- [`STATUS_BTH_ATT_ATTRIBUTE_NOT_LONG`](#status_bth_att_attribute_not_long)
- [`STATUS_BTH_ATT_INSUFFICIENT_AUTHENTICATION`](#status_bth_att_insufficient_authentication)
- [`STATUS_BTH_ATT_INSUFFICIENT_AUTHORIZATION`](#status_bth_att_insufficient_authorization)
- [`STATUS_BTH_ATT_INSUFFICIENT_ENCRYPTION`](#status_bth_att_insufficient_encryption)
- [`STATUS_BTH_ATT_INSUFFICIENT_ENCRYPTION_KEY_SIZE`](#status_bth_att_insufficient_encryption_key_size)
- [`STATUS_BTH_ATT_INSUFFICIENT_RESOURCES`](#status_bth_att_insufficient_resources)
- [`STATUS_BTH_ATT_INVALID_ATTRIBUTE_VALUE_LENGTH`](#status_bth_att_invalid_attribute_value_length)
- [`STATUS_BTH_ATT_INVALID_HANDLE`](#status_bth_att_invalid_handle)
- [`STATUS_BTH_ATT_INVALID_OFFSET`](#status_bth_att_invalid_offset)
- [`STATUS_BTH_ATT_INVALID_PDU`](#status_bth_att_invalid_pdu)
- [`STATUS_BTH_ATT_PREPARE_QUEUE_FULL`](#status_bth_att_prepare_queue_full)
- [`STATUS_BTH_ATT_READ_NOT_PERMITTED`](#status_bth_att_read_not_permitted)
- [`STATUS_BTH_ATT_REQUEST_NOT_SUPPORTED`](#status_bth_att_request_not_supported)
- [`STATUS_BTH_ATT_UNKNOWN_ERROR`](#status_bth_att_unknown_error)
- [`STATUS_BTH_ATT_UNLIKELY`](#status_bth_att_unlikely)
- [`STATUS_BTH_ATT_UNSUPPORTED_GROUP_TYPE`](#status_bth_att_unsupported_group_type)
- [`STATUS_BTH_ATT_WRITE_NOT_PERMITTED`](#status_bth_att_write_not_permitted)
- [`STATUS_BUFFER_ALL_ZEROS`](#status_buffer_all_zeros)
- [`STATUS_BUFFER_OVERFLOW`](#status_buffer_overflow)
- [`STATUS_BUFFER_TOO_SMALL`](#status_buffer_too_small)
- [`STATUS_BUS_RESET`](#status_bus_reset)
- [`STATUS_CACHE_PAGE_LOCKED`](#status_cache_page_locked)
- [`STATUS_CALLBACK_BYPASS`](#status_callback_bypass)
- [`STATUS_CALLBACK_INVOKE_INLINE`](#status_callback_invoke_inline)
- [`STATUS_CALLBACK_POP_STACK`](#status_callback_pop_stack)
- [`STATUS_CALLBACK_RETURNED_LANG`](#status_callback_returned_lang)
- [`STATUS_CALLBACK_RETURNED_LDR_LOCK`](#status_callback_returned_ldr_lock)
- [`STATUS_CALLBACK_RETURNED_PRI_BACK`](#status_callback_returned_pri_back)
- [`STATUS_CALLBACK_RETURNED_THREAD_AFFINITY`](#status_callback_returned_thread_affinity)
- [`STATUS_CALLBACK_RETURNED_THREAD_PRIORITY`](#status_callback_returned_thread_priority)
- [`STATUS_CALLBACK_RETURNED_TRANSACTION`](#status_callback_returned_transaction)
- [`STATUS_CALLBACK_RETURNED_WHILE_IMPERSONATING`](#status_callback_returned_while_impersonating)
- [`STATUS_CANCELLED`](#status_cancelled)
- [`STATUS_CANNOT_ABORT_TRANSACTIONS`](#status_cannot_abort_transactions)
- [`STATUS_CANNOT_ACCEPT_TRANSACTED_WORK`](#status_cannot_accept_transacted_work)
- [`STATUS_CANNOT_BREAK_OPLOCK`](#status_cannot_break_oplock)
- [`STATUS_CANNOT_DELETE`](#status_cannot_delete)
- [`STATUS_CANNOT_EXECUTE_FILE_IN_TRANSACTION`](#status_cannot_execute_file_in_transaction)
- [`STATUS_CANNOT_GRANT_REQUESTED_OPLOCK`](#status_cannot_grant_requested_oplock)
- [`STATUS_CANNOT_IMPERSONATE`](#status_cannot_impersonate)
- [`STATUS_CANNOT_LOAD_REGISTRY_FILE`](#status_cannot_load_registry_file)
- [`STATUS_CANNOT_MAKE`](#status_cannot_make)
- [`STATUS_CANNOT_SWITCH_RUNLEVEL`](#status_cannot_switch_runlevel)
- [`STATUS_CANT_ACCESS_DOMAIN_INFO`](#status_cant_access_domain_info)
- [`STATUS_CANT_BREAK_TRANSACTIONAL_DEPENDENCY`](#status_cant_break_transactional_dependency)
- [`STATUS_CANT_CREATE_MORE_STREAM_MINIVERSIONS`](#status_cant_create_more_stream_miniversions)
- [`STATUS_CANT_CROSS_RM_BOUNDARY`](#status_cant_cross_rm_boundary)
- [`STATUS_CANT_DISABLE_MANDATORY`](#status_cant_disable_mandatory)
- [`STATUS_CANT_ENABLE_DENY_ONLY`](#status_cant_enable_deny_only)
- [`STATUS_CANT_OPEN_ANONYMOUS`](#status_cant_open_anonymous)
- [`STATUS_CANT_OPEN_MINIVERSION_WITH_MODIFY_INTENT`](#status_cant_open_miniversion_with_modify_intent)
- [`STATUS_CANT_RECOVER_WITH_HANDLE_OPEN`](#status_cant_recover_with_handle_open)
- [`STATUS_CANT_TERMINATE_SELF`](#status_cant_terminate_self)
- [`STATUS_CANT_WAIT`](#status_cant_wait)
- [`STATUS_CARDBUS_NOT_SUPPORTED`](#status_cardbus_not_supported)
- [`STATUS_CERTIFICATE_MAPPING_NOT_UNIQUE`](#status_certificate_mapping_not_unique)
- [`STATUS_CHECKING_FILE_SYSTEM`](#status_checking_file_system)
- [`STATUS_CHECKOUT_REQUIRED`](#status_checkout_required)
- [`STATUS_CHILD_MUST_BE_VOLATILE`](#status_child_must_be_volatile)
- [`STATUS_CHILD_PROCESS_BLOCKED`](#status_child_process_blocked)
- [`STATUS_CLEANER_CARTRIDGE_INSTALLED`](#status_cleaner_cartridge_installed)
- [`STATUS_CLIENT_SERVER_PARAMETERS_INVALID`](#status_client_server_parameters_invalid)
- [`STATUS_CLIP_DEVICE_LICENSE_MISSING`](#status_clip_device_license_missing)
- [`STATUS_CLIP_KEYHOLDER_LICENSE_MISSING_OR_INVALID`](#status_clip_keyholder_license_missing_or_invalid)
- [`STATUS_CLIP_LICENSE_DEVICE_ID_MISMATCH`](#status_clip_license_device_id_mismatch)
- [`STATUS_CLIP_LICENSE_EXPIRED`](#status_clip_license_expired)
- [`STATUS_CLIP_LICENSE_HARDWARE_ID_OUT_OF_TOLERANCE`](#status_clip_license_hardware_id_out_of_tolerance)
- [`STATUS_CLIP_LICENSE_INVALID_SIGNATURE`](#status_clip_license_invalid_signature)
- [`STATUS_CLIP_LICENSE_NOT_FOUND`](#status_clip_license_not_found)
- [`STATUS_CLIP_LICENSE_NOT_SIGNED`](#status_clip_license_not_signed)
- [`STATUS_CLIP_LICENSE_SIGNED_BY_UNKNOWN_SOURCE`](#status_clip_license_signed_by_unknown_source)
- [`STATUS_CLOUD_FILE_METADATA_CORRUPT`](#status_cloud_file_metadata_corrupt)
- [`STATUS_CLOUD_FILE_METADATA_TOO_LARGE`](#status_cloud_file_metadata_too_large)
- [`STATUS_CLOUD_FILE_PROPERTY_BLOB_CHECKSUM_MISMATCH`](#status_cloud_file_property_blob_checksum_mismatch)
- [`STATUS_CLOUD_FILE_PROPERTY_BLOB_TOO_LARGE`](#status_cloud_file_property_blob_too_large)
- [`STATUS_CLOUD_FILE_PROVIDER_NOT_RUNNING`](#status_cloud_file_provider_not_running)
- [`STATUS_CLOUD_FILE_PROVIDER_UNKNOWN`](#status_cloud_file_provider_unknown)
- [`STATUS_CLUSTER_CSV_AUTO_PAUSE_ERROR`](#status_cluster_csv_auto_pause_error)
- [`STATUS_CLUSTER_CSV_INVALID_HANDLE`](#status_cluster_csv_invalid_handle)
- [`STATUS_CLUSTER_CSV_NOT_REDIRECTED`](#status_cluster_csv_not_redirected)
- [`STATUS_CLUSTER_CSV_NO_SNAPSHOTS`](#status_cluster_csv_no_snapshots)
- [`STATUS_CLUSTER_CSV_READ_OPLOCK_BREAK_IN_PROGRESS`](#status_cluster_csv_read_oplock_break_in_progress)
- [`STATUS_CLUSTER_CSV_REDIRECTED`](#status_cluster_csv_redirected)
- [`STATUS_CLUSTER_CSV_SNAPSHOT_CREATION_IN_PROGRESS`](#status_cluster_csv_snapshot_creation_in_progress)
- [`STATUS_CLUSTER_CSV_SUPPORTED_ONLY_ON_COORDINATOR`](#status_cluster_csv_supported_only_on_coordinator)
- [`STATUS_CLUSTER_CSV_VOLUME_DRAINING`](#status_cluster_csv_volume_draining)
- [`STATUS_CLUSTER_CSV_VOLUME_DRAINING_SUCCEEDED_DOWNLEVEL`](#status_cluster_csv_volume_draining_succeeded_downlevel)
- [`STATUS_CLUSTER_CSV_VOLUME_NOT_LOCAL`](#status_cluster_csv_volume_not_local)
- [`STATUS_CLUSTER_INVALID_NETWORK`](#status_cluster_invalid_network)
- [`STATUS_CLUSTER_INVALID_NETWORK_PROVIDER`](#status_cluster_invalid_network_provider)
- [`STATUS_CLUSTER_INVALID_NODE`](#status_cluster_invalid_node)
- [`STATUS_CLUSTER_INVALID_REQUEST`](#status_cluster_invalid_request)
- [`STATUS_CLUSTER_JOIN_IN_PROGRESS`](#status_cluster_join_in_progress)
- [`STATUS_CLUSTER_JOIN_NOT_IN_PROGRESS`](#status_cluster_join_not_in_progress)
- [`STATUS_CLUSTER_LOCAL_NODE_NOT_FOUND`](#status_cluster_local_node_not_found)
- [`STATUS_CLUSTER_NETINTERFACE_EXISTS`](#status_cluster_netinterface_exists)
- [`STATUS_CLUSTER_NETINTERFACE_NOT_FOUND`](#status_cluster_netinterface_not_found)
- [`STATUS_CLUSTER_NETWORK_ALREADY_OFFLINE`](#status_cluster_network_already_offline)
- [`STATUS_CLUSTER_NETWORK_ALREADY_ONLINE`](#status_cluster_network_already_online)
- [`STATUS_CLUSTER_NETWORK_EXISTS`](#status_cluster_network_exists)
- [`STATUS_CLUSTER_NETWORK_NOT_FOUND`](#status_cluster_network_not_found)
- [`STATUS_CLUSTER_NETWORK_NOT_INTERNAL`](#status_cluster_network_not_internal)
- [`STATUS_CLUSTER_NODE_ALREADY_DOWN`](#status_cluster_node_already_down)
- [`STATUS_CLUSTER_NODE_ALREADY_MEMBER`](#status_cluster_node_already_member)
- [`STATUS_CLUSTER_NODE_ALREADY_UP`](#status_cluster_node_already_up)
- [`STATUS_CLUSTER_NODE_DOWN`](#status_cluster_node_down)
- [`STATUS_CLUSTER_NODE_EXISTS`](#status_cluster_node_exists)
- [`STATUS_CLUSTER_NODE_NOT_FOUND`](#status_cluster_node_not_found)
- [`STATUS_CLUSTER_NODE_NOT_MEMBER`](#status_cluster_node_not_member)
- [`STATUS_CLUSTER_NODE_NOT_PAUSED`](#status_cluster_node_not_paused)
- [`STATUS_CLUSTER_NODE_PAUSED`](#status_cluster_node_paused)
- [`STATUS_CLUSTER_NODE_UNREACHABLE`](#status_cluster_node_unreachable)
- [`STATUS_CLUSTER_NODE_UP`](#status_cluster_node_up)
- [`STATUS_CLUSTER_NON_CSV_PATH`](#status_cluster_non_csv_path)
- [`STATUS_CLUSTER_NO_NET_ADAPTERS`](#status_cluster_no_net_adapters)
- [`STATUS_CLUSTER_NO_SECURITY_CONTEXT`](#status_cluster_no_security_context)
- [`STATUS_CLUSTER_POISONED`](#status_cluster_poisoned)
- [`STATUS_COMMITMENT_LIMIT`](#status_commitment_limit)
- [`STATUS_COMMITMENT_MINIMUM`](#status_commitment_minimum)
- [`STATUS_COMPRESSED_FILE_NOT_SUPPORTED`](#status_compressed_file_not_supported)
- [`STATUS_COMPRESSION_DISABLED`](#status_compression_disabled)
- [`STATUS_COMPRESSION_NOT_ALLOWED_IN_TRANSACTION`](#status_compression_not_allowed_in_transaction)
- [`STATUS_COMPRESSION_NOT_BENEFICIAL`](#status_compression_not_beneficial)
- [`STATUS_CONFLICTING_ADDRESSES`](#status_conflicting_addresses)
- [`STATUS_CONNECTION_ABORTED`](#status_connection_aborted)
- [`STATUS_CONNECTION_ACTIVE`](#status_connection_active)
- [`STATUS_CONNECTION_COUNT_LIMIT`](#status_connection_count_limit)
- [`STATUS_CONNECTION_DISCONNECTED`](#status_connection_disconnected)
- [`STATUS_CONNECTION_INVALID`](#status_connection_invalid)
- [`STATUS_CONNECTION_IN_USE`](#status_connection_in_use)
- [`STATUS_CONNECTION_REFUSED`](#status_connection_refused)
- [`STATUS_CONNECTION_RESET`](#status_connection_reset)
- [`STATUS_CONTAINER_ASSIGNED`](#status_container_assigned)
- [`STATUS_CONTENT_BLOCKED`](#status_content_blocked)
- [`STATUS_CONTEXT_MISMATCH`](#status_context_mismatch)
- [`STATUS_CONTROL_C_EXIT`](#status_control_c_exit)
- [`STATUS_CONVERT_TO_LARGE`](#status_convert_to_large)
- [`STATUS_COPY_PROTECTION_FAILURE`](#status_copy_protection_failure)
- [`STATUS_CORRUPT_LOG_CLEARED`](#status_corrupt_log_cleared)
- [`STATUS_CORRUPT_LOG_CORRUPTED`](#status_corrupt_log_corrupted)
- [`STATUS_CORRUPT_LOG_DELETED_FULL`](#status_corrupt_log_deleted_full)
- [`STATUS_CORRUPT_LOG_OVERFULL`](#status_corrupt_log_overfull)
- [`STATUS_CORRUPT_LOG_UNAVAILABLE`](#status_corrupt_log_unavailable)
- [`STATUS_CORRUPT_LOG_UPLEVEL_RECORDS`](#status_corrupt_log_uplevel_records)
- [`STATUS_CORRUPT_SYSTEM_FILE`](#status_corrupt_system_file)
- [`STATUS_COULD_NOT_INTERPRET`](#status_could_not_interpret)
- [`STATUS_COULD_NOT_RESIZE_LOG`](#status_could_not_resize_log)
- [`STATUS_CPU_SET_INVALID`](#status_cpu_set_invalid)
- [`STATUS_CRASH_DUMP`](#status_crash_dump)
- [`STATUS_CRC_ERROR`](#status_crc_error)
- [`STATUS_CRED_REQUIRES_CONFIRMATION`](#status_cred_requires_confirmation)
- [`STATUS_CRM_PROTOCOL_ALREADY_EXISTS`](#status_crm_protocol_already_exists)
- [`STATUS_CRM_PROTOCOL_NOT_FOUND`](#status_crm_protocol_not_found)
- [`STATUS_CROSSREALM_DELEGATION_FAILURE`](#status_crossrealm_delegation_failure)
- [`STATUS_CRYPTO_SYSTEM_INVALID`](#status_crypto_system_invalid)
- [`STATUS_CSS_AUTHENTICATION_FAILURE`](#status_css_authentication_failure)
- [`STATUS_CSS_KEY_NOT_ESTABLISHED`](#status_css_key_not_established)
- [`STATUS_CSS_KEY_NOT_PRESENT`](#status_css_key_not_present)
- [`STATUS_CSS_REGION_MISMATCH`](#status_css_region_mismatch)
- [`STATUS_CSS_RESETS_EXHAUSTED`](#status_css_resets_exhausted)
- [`STATUS_CSS_SCRAMBLED_SECTOR`](#status_css_scrambled_sector)
- [`STATUS_CSV_IO_PAUSE_TIMEOUT`](#status_csv_io_pause_timeout)
- [`STATUS_CS_ENCRYPTION_EXISTING_ENCRYPTED_FILE`](#status_cs_encryption_existing_encrypted_file)
- [`STATUS_CS_ENCRYPTION_FILE_NOT_CSE`](#status_cs_encryption_file_not_cse)
- [`STATUS_CS_ENCRYPTION_INVALID_SERVER_RESPONSE`](#status_cs_encryption_invalid_server_response)
- [`STATUS_CS_ENCRYPTION_NEW_ENCRYPTED_FILE`](#status_cs_encryption_new_encrypted_file)
- [`STATUS_CS_ENCRYPTION_UNSUPPORTED_SERVER`](#status_cs_encryption_unsupported_server)
- [`STATUS_CTLOG_INCONSISTENT_TRACKING_FILE`](#status_ctlog_inconsistent_tracking_file)
- [`STATUS_CTLOG_INVALID_TRACKING_STATE`](#status_ctlog_invalid_tracking_state)
- [`STATUS_CTLOG_LOGFILE_SIZE_EXCEEDED_MAXSIZE`](#status_ctlog_logfile_size_exceeded_maxsize)
- [`STATUS_CTLOG_TRACKING_NOT_INITIALIZED`](#status_ctlog_tracking_not_initialized)
- [`STATUS_CTLOG_VHD_CHANGED_OFFLINE`](#status_ctlog_vhd_changed_offline)
- [`STATUS_CTL_FILE_NOT_SUPPORTED`](#status_ctl_file_not_supported)
- [`STATUS_CTX_BAD_VIDEO_MODE`](#status_ctx_bad_video_mode)
- [`STATUS_CTX_CDM_CONNECT`](#status_ctx_cdm_connect)
- [`STATUS_CTX_CDM_DISCONNECT`](#status_ctx_cdm_disconnect)
- [`STATUS_CTX_CLIENT_LICENSE_IN_USE`](#status_ctx_client_license_in_use)
- [`STATUS_CTX_CLIENT_LICENSE_NOT_SET`](#status_ctx_client_license_not_set)
- [`STATUS_CTX_CLIENT_QUERY_TIMEOUT`](#status_ctx_client_query_timeout)
- [`STATUS_CTX_CLOSE_PENDING`](#status_ctx_close_pending)
- [`STATUS_CTX_CONSOLE_CONNECT`](#status_ctx_console_connect)
- [`STATUS_CTX_CONSOLE_DISCONNECT`](#status_ctx_console_disconnect)
- [`STATUS_CTX_GRAPHICS_INVALID`](#status_ctx_graphics_invalid)
- [`STATUS_CTX_INVALID_MODEMNAME`](#status_ctx_invalid_modemname)
- [`STATUS_CTX_INVALID_PD`](#status_ctx_invalid_pd)
- [`STATUS_CTX_INVALID_WD`](#status_ctx_invalid_wd)
- [`STATUS_CTX_LICENSE_CLIENT_INVALID`](#status_ctx_license_client_invalid)
- [`STATUS_CTX_LICENSE_EXPIRED`](#status_ctx_license_expired)
- [`STATUS_CTX_LICENSE_NOT_AVAILABLE`](#status_ctx_license_not_available)
- [`STATUS_CTX_LOGON_DISABLED`](#status_ctx_logon_disabled)
- [`STATUS_CTX_MODEM_INF_NOT_FOUND`](#status_ctx_modem_inf_not_found)
- [`STATUS_CTX_MODEM_RESPONSE_BUSY`](#status_ctx_modem_response_busy)
- [`STATUS_CTX_MODEM_RESPONSE_NO_CARRIER`](#status_ctx_modem_response_no_carrier)
- [`STATUS_CTX_MODEM_RESPONSE_NO_DIALTONE`](#status_ctx_modem_response_no_dialtone)
- [`STATUS_CTX_MODEM_RESPONSE_TIMEOUT`](#status_ctx_modem_response_timeout)
- [`STATUS_CTX_MODEM_RESPONSE_VOICE`](#status_ctx_modem_response_voice)
- [`STATUS_CTX_NOT_CONSOLE`](#status_ctx_not_console)
- [`STATUS_CTX_NO_OUTBUF`](#status_ctx_no_outbuf)
- [`STATUS_CTX_PD_NOT_FOUND`](#status_ctx_pd_not_found)
- [`STATUS_CTX_RESPONSE_ERROR`](#status_ctx_response_error)
- [`STATUS_CTX_SECURITY_LAYER_ERROR`](#status_ctx_security_layer_error)
- [`STATUS_CTX_SHADOW_DENIED`](#status_ctx_shadow_denied)
- [`STATUS_CTX_SHADOW_DISABLED`](#status_ctx_shadow_disabled)
- [`STATUS_CTX_SHADOW_ENDED_BY_MODE_CHANGE`](#status_ctx_shadow_ended_by_mode_change)
- [`STATUS_CTX_SHADOW_INVALID`](#status_ctx_shadow_invalid)
- [`STATUS_CTX_SHADOW_NOT_RUNNING`](#status_ctx_shadow_not_running)
- [`STATUS_CTX_TD_ERROR`](#status_ctx_td_error)
- [`STATUS_CTX_WD_NOT_FOUND`](#status_ctx_wd_not_found)
- [`STATUS_CTX_WINSTATION_ACCESS_DENIED`](#status_ctx_winstation_access_denied)
- [`STATUS_CTX_WINSTATION_BUSY`](#status_ctx_winstation_busy)
- [`STATUS_CTX_WINSTATION_NAME_COLLISION`](#status_ctx_winstation_name_collision)
- [`STATUS_CTX_WINSTATION_NAME_INVALID`](#status_ctx_winstation_name_invalid)
- [`STATUS_CTX_WINSTATION_NOT_FOUND`](#status_ctx_winstation_not_found)
- [`STATUS_CURRENT_DOMAIN_NOT_ALLOWED`](#status_current_domain_not_allowed)
- [`STATUS_CURRENT_TRANSACTION_NOT_VALID`](#status_current_transaction_not_valid)
- [`STATUS_DATATYPE_MISALIGNMENT`](#status_datatype_misalignment)
- [`STATUS_DATATYPE_MISALIGNMENT_ERROR`](#status_datatype_misalignment_error)
- [`STATUS_DATA_CHECKSUM_ERROR`](#status_data_checksum_error)
- [`STATUS_DATA_ERROR`](#status_data_error)
- [`STATUS_DATA_LATE_ERROR`](#status_data_late_error)
- [`STATUS_DATA_LOST_REPAIR`](#status_data_lost_repair)
- [`STATUS_DATA_NOT_ACCEPTED`](#status_data_not_accepted)
- [`STATUS_DATA_OVERRUN`](#status_data_overrun)
- [`STATUS_DAX_MAPPING_EXISTS`](#status_dax_mapping_exists)
- [`STATUS_DEBUGGER_INACTIVE`](#status_debugger_inactive)
- [`STATUS_DEBUG_ATTACH_FAILED`](#status_debug_attach_failed)
- [`STATUS_DECRYPTION_FAILED`](#status_decryption_failed)
- [`STATUS_DELAY_LOAD_FAILED`](#status_delay_load_failed)
- [`STATUS_DELETE_PENDING`](#status_delete_pending)
- [`STATUS_DESTINATION_ELEMENT_FULL`](#status_destination_element_full)
- [`STATUS_DEVICE_ALREADY_ATTACHED`](#status_device_already_attached)
- [`STATUS_DEVICE_BUSY`](#status_device_busy)
- [`STATUS_DEVICE_CONFIGURATION_ERROR`](#status_device_configuration_error)
- [`STATUS_DEVICE_DATA_ERROR`](#status_device_data_error)
- [`STATUS_DEVICE_DOES_NOT_EXIST`](#status_device_does_not_exist)
- [`STATUS_DEVICE_DOOR_OPEN`](#status_device_door_open)
- [`STATUS_DEVICE_ENUMERATION_ERROR`](#status_device_enumeration_error)
- [`STATUS_DEVICE_FEATURE_NOT_SUPPORTED`](#status_device_feature_not_supported)
- [`STATUS_DEVICE_HARDWARE_ERROR`](#status_device_hardware_error)
- [`STATUS_DEVICE_HINT_NAME_BUFFER_TOO_SMALL`](#status_device_hint_name_buffer_too_small)
- [`STATUS_DEVICE_HUNG`](#status_device_hung)
- [`STATUS_DEVICE_INSUFFICIENT_RESOURCES`](#status_device_insufficient_resources)
- [`STATUS_DEVICE_IN_MAINTENANCE`](#status_device_in_maintenance)
- [`STATUS_DEVICE_NOT_CONNECTED`](#status_device_not_connected)
- [`STATUS_DEVICE_NOT_PARTITIONED`](#status_device_not_partitioned)
- [`STATUS_DEVICE_NOT_READY`](#status_device_not_ready)
- [`STATUS_DEVICE_OFF_LINE`](#status_device_off_line)
- [`STATUS_DEVICE_PAPER_EMPTY`](#status_device_paper_empty)
- [`STATUS_DEVICE_POWERED_OFF`](#status_device_powered_off)
- [`STATUS_DEVICE_POWER_CYCLE_REQUIRED`](#status_device_power_cycle_required)
- [`STATUS_DEVICE_POWER_FAILURE`](#status_device_power_failure)
- [`STATUS_DEVICE_PROTOCOL_ERROR`](#status_device_protocol_error)
- [`STATUS_DEVICE_REMOVED`](#status_device_removed)
- [`STATUS_DEVICE_REQUIRES_CLEANING`](#status_device_requires_cleaning)
- [`STATUS_DEVICE_SUPPORT_IN_PROGRESS`](#status_device_support_in_progress)
- [`STATUS_DEVICE_UNREACHABLE`](#status_device_unreachable)
- [`STATUS_DEVICE_UNRESPONSIVE`](#status_device_unresponsive)
- [`STATUS_DFS_EXIT_PATH_FOUND`](#status_dfs_exit_path_found)
- [`STATUS_DFS_UNAVAILABLE`](#status_dfs_unavailable)
- [`STATUS_DIRECTORY_IS_A_REPARSE_POINT`](#status_directory_is_a_reparse_point)
- [`STATUS_DIRECTORY_NOT_EMPTY`](#status_directory_not_empty)
- [`STATUS_DIRECTORY_NOT_RM`](#status_directory_not_rm)
- [`STATUS_DIRECTORY_NOT_SUPPORTED`](#status_directory_not_supported)
- [`STATUS_DIRECTORY_SERVICE_REQUIRED`](#status_directory_service_required)
- [`STATUS_DISK_CORRUPT_ERROR`](#status_disk_corrupt_error)
- [`STATUS_DISK_FULL`](#status_disk_full)
- [`STATUS_DISK_OPERATION_FAILED`](#status_disk_operation_failed)
- [`STATUS_DISK_QUOTA_EXCEEDED`](#status_disk_quota_exceeded)
- [`STATUS_DISK_RECALIBRATE_FAILED`](#status_disk_recalibrate_failed)
- [`STATUS_DISK_REPAIR_DISABLED`](#status_disk_repair_disabled)
- [`STATUS_DISK_REPAIR_REDIRECTED`](#status_disk_repair_redirected)
- [`STATUS_DISK_REPAIR_UNSUCCESSFUL`](#status_disk_repair_unsuccessful)
- [`STATUS_DISK_RESET_FAILED`](#status_disk_reset_failed)
- [`STATUS_DISK_RESOURCES_EXHAUSTED`](#status_disk_resources_exhausted)
- [`STATUS_DLL_INIT_FAILED`](#status_dll_init_failed)
- [`STATUS_DLL_INIT_FAILED_LOGOFF`](#status_dll_init_failed_logoff)
- [`STATUS_DLL_MIGHT_BE_INCOMPATIBLE`](#status_dll_might_be_incompatible)
- [`STATUS_DLL_MIGHT_BE_INSECURE`](#status_dll_might_be_insecure)
- [`STATUS_DLL_NOT_FOUND`](#status_dll_not_found)
- [`STATUS_DOMAIN_CONTROLLER_NOT_FOUND`](#status_domain_controller_not_found)
- [`STATUS_DOMAIN_CTRLR_CONFIG_ERROR`](#status_domain_ctrlr_config_error)
- [`STATUS_DOMAIN_EXISTS`](#status_domain_exists)
- [`STATUS_DOMAIN_LIMIT_EXCEEDED`](#status_domain_limit_exceeded)
- [`STATUS_DOMAIN_TRUST_INCONSISTENT`](#status_domain_trust_inconsistent)
- [`STATUS_DOWNGRADE_DETECTED`](#status_downgrade_detected)
- [`STATUS_DRIVERS_LEAKING_LOCKED_PAGES`](#status_drivers_leaking_locked_pages)
- [`STATUS_DRIVER_BLOCKED`](#status_driver_blocked)
- [`STATUS_DRIVER_BLOCKED_CRITICAL`](#status_driver_blocked_critical)
- [`STATUS_DRIVER_CANCEL_TIMEOUT`](#status_driver_cancel_timeout)
- [`STATUS_DRIVER_DATABASE_ERROR`](#status_driver_database_error)
- [`STATUS_DRIVER_ENTRYPOINT_NOT_FOUND`](#status_driver_entrypoint_not_found)
- [`STATUS_DRIVER_FAILED_PRIOR_UNLOAD`](#status_driver_failed_prior_unload)
- [`STATUS_DRIVER_FAILED_SLEEP`](#status_driver_failed_sleep)
- [`STATUS_DRIVER_INTERNAL_ERROR`](#status_driver_internal_error)
- [`STATUS_DRIVER_ORDINAL_NOT_FOUND`](#status_driver_ordinal_not_found)
- [`STATUS_DRIVER_PROCESS_TERMINATED`](#status_driver_process_terminated)
- [`STATUS_DRIVER_UNABLE_TO_LOAD`](#status_driver_unable_to_load)
- [`STATUS_DS_ADMIN_LIMIT_EXCEEDED`](#status_ds_admin_limit_exceeded)
- [`STATUS_DS_AG_CANT_HAVE_UNIVERSAL_MEMBER`](#status_ds_ag_cant_have_universal_member)
- [`STATUS_DS_ATTRIBUTE_OR_VALUE_EXISTS`](#status_ds_attribute_or_value_exists)
- [`STATUS_DS_ATTRIBUTE_TYPE_UNDEFINED`](#status_ds_attribute_type_undefined)
- [`STATUS_DS_BUSY`](#status_ds_busy)
- [`STATUS_DS_CANT_MOD_OBJ_CLASS`](#status_ds_cant_mod_obj_class)
- [`STATUS_DS_CANT_MOD_PRIMARYGROUPID`](#status_ds_cant_mod_primarygroupid)
- [`STATUS_DS_CANT_ON_NON_LEAF`](#status_ds_cant_on_non_leaf)
- [`STATUS_DS_CANT_ON_RDN`](#status_ds_cant_on_rdn)
- [`STATUS_DS_CANT_START`](#status_ds_cant_start)
- [`STATUS_DS_CROSS_DOM_MOVE_FAILED`](#status_ds_cross_dom_move_failed)
- [`STATUS_DS_DOMAIN_NAME_EXISTS_IN_FOREST`](#status_ds_domain_name_exists_in_forest)
- [`STATUS_DS_DOMAIN_RENAME_IN_PROGRESS`](#status_ds_domain_rename_in_progress)
- [`STATUS_DS_DUPLICATE_ID_FOUND`](#status_ds_duplicate_id_found)
- [`STATUS_DS_FLAT_NAME_EXISTS_IN_FOREST`](#status_ds_flat_name_exists_in_forest)
- [`STATUS_DS_GC_NOT_AVAILABLE`](#status_ds_gc_not_available)
- [`STATUS_DS_GC_REQUIRED`](#status_ds_gc_required)
- [`STATUS_DS_GLOBAL_CANT_HAVE_CROSSDOMAIN_MEMBER`](#status_ds_global_cant_have_crossdomain_member)
- [`STATUS_DS_GLOBAL_CANT_HAVE_LOCAL_MEMBER`](#status_ds_global_cant_have_local_member)
- [`STATUS_DS_GLOBAL_CANT_HAVE_UNIVERSAL_MEMBER`](#status_ds_global_cant_have_universal_member)
- [`STATUS_DS_GROUP_CONVERSION_ERROR`](#status_ds_group_conversion_error)
- [`STATUS_DS_HAVE_PRIMARY_MEMBERS`](#status_ds_have_primary_members)
- [`STATUS_DS_INCORRECT_ROLE_OWNER`](#status_ds_incorrect_role_owner)
- [`STATUS_DS_INIT_FAILURE`](#status_ds_init_failure)
- [`STATUS_DS_INIT_FAILURE_CONSOLE`](#status_ds_init_failure_console)
- [`STATUS_DS_INVALID_ATTRIBUTE_SYNTAX`](#status_ds_invalid_attribute_syntax)
- [`STATUS_DS_INVALID_GROUP_TYPE`](#status_ds_invalid_group_type)
- [`STATUS_DS_LOCAL_CANT_HAVE_CROSSDOMAIN_LOCAL_MEMBER`](#status_ds_local_cant_have_crossdomain_local_member)
- [`STATUS_DS_LOCAL_MEMBER_OF_LOCAL_ONLY`](#status_ds_local_member_of_local_only)
- [`STATUS_DS_MACHINE_ACCOUNT_QUOTA_EXCEEDED`](#status_ds_machine_account_quota_exceeded)
- [`STATUS_DS_MEMBERSHIP_EVALUATED_LOCALLY`](#status_ds_membership_evaluated_locally)
- [`STATUS_DS_NAME_NOT_UNIQUE`](#status_ds_name_not_unique)
- [`STATUS_DS_NO_ATTRIBUTE_OR_VALUE`](#status_ds_no_attribute_or_value)
- [`STATUS_DS_NO_FPO_IN_UNIVERSAL_GROUPS`](#status_ds_no_fpo_in_universal_groups)
- [`STATUS_DS_NO_MORE_RIDS`](#status_ds_no_more_rids)
- [`STATUS_DS_NO_NEST_GLOBALGROUP_IN_MIXEDDOMAIN`](#status_ds_no_nest_globalgroup_in_mixeddomain)
- [`STATUS_DS_NO_NEST_LOCALGROUP_IN_MIXEDDOMAIN`](#status_ds_no_nest_localgroup_in_mixeddomain)
- [`STATUS_DS_NO_RIDS_ALLOCATED`](#status_ds_no_rids_allocated)
- [`STATUS_DS_OBJ_CLASS_VIOLATION`](#status_ds_obj_class_violation)
- [`STATUS_DS_OID_MAPPED_GROUP_CANT_HAVE_MEMBERS`](#status_ds_oid_mapped_group_cant_have_members)
- [`STATUS_DS_OID_NOT_FOUND`](#status_ds_oid_not_found)
- [`STATUS_DS_RIDMGR_DISABLED`](#status_ds_ridmgr_disabled)
- [`STATUS_DS_RIDMGR_INIT_ERROR`](#status_ds_ridmgr_init_error)
- [`STATUS_DS_SAM_INIT_FAILURE`](#status_ds_sam_init_failure)
- [`STATUS_DS_SAM_INIT_FAILURE_CONSOLE`](#status_ds_sam_init_failure_console)
- [`STATUS_DS_SENSITIVE_GROUP_VIOLATION`](#status_ds_sensitive_group_violation)
- [`STATUS_DS_SHUTTING_DOWN`](#status_ds_shutting_down)
- [`STATUS_DS_SRC_SID_EXISTS_IN_FOREST`](#status_ds_src_sid_exists_in_forest)
- [`STATUS_DS_UNAVAILABLE`](#status_ds_unavailable)
- [`STATUS_DS_UNIVERSAL_CANT_HAVE_LOCAL_MEMBER`](#status_ds_universal_cant_have_local_member)
- [`STATUS_DS_VERSION_CHECK_FAILURE`](#status_ds_version_check_failure)
- [`STATUS_DUPLICATE_NAME`](#status_duplicate_name)
- [`STATUS_DUPLICATE_OBJECTID`](#status_duplicate_objectid)
- [`STATUS_DUPLICATE_PRIVILEGES`](#status_duplicate_privileges)
- [`STATUS_DYNAMIC_CODE_BLOCKED`](#status_dynamic_code_blocked)
- [`STATUS_EAS_NOT_SUPPORTED`](#status_eas_not_supported)
- [`STATUS_EA_CORRUPT_ERROR`](#status_ea_corrupt_error)
- [`STATUS_EA_LIST_INCONSISTENT`](#status_ea_list_inconsistent)
- [`STATUS_EA_TOO_LARGE`](#status_ea_too_large)
- [`STATUS_EFS_ALG_BLOB_TOO_BIG`](#status_efs_alg_blob_too_big)
- [`STATUS_EFS_NOT_ALLOWED_IN_TRANSACTION`](#status_efs_not_allowed_in_transaction)
- [`STATUS_ELEVATION_REQUIRED`](#status_elevation_required)
- [`STATUS_ENCLAVE_FAILURE`](#status_enclave_failure)
- [`STATUS_ENCOUNTERED_WRITE_IN_PROGRESS`](#status_encountered_write_in_progress)
- [`STATUS_ENCRYPTED_IO_NOT_POSSIBLE`](#status_encrypted_io_not_possible)
- [`STATUS_ENCRYPTION_FAILED`](#status_encryption_failed)
- [`STATUS_END_OF_FILE`](#status_end_of_file)
- [`STATUS_END_OF_MEDIA`](#status_end_of_media)
- [`STATUS_ENLISTMENT_NOT_FOUND`](#status_enlistment_not_found)
- [`STATUS_ENLISTMENT_NOT_SUPERIOR`](#status_enlistment_not_superior)
- [`STATUS_ENTRYPOINT_NOT_FOUND`](#status_entrypoint_not_found)
- [`STATUS_EOF_ON_GHOSTED_RANGE`](#status_eof_on_ghosted_range)
- [`STATUS_EOM_OVERFLOW`](#status_eom_overflow)
- [`STATUS_ERROR_PROCESS_NOT_IN_JOB`](#status_error_process_not_in_job)
- [`STATUS_EVALUATION_EXPIRATION`](#status_evaluation_expiration)
- [`STATUS_EVENTLOG_CANT_START`](#status_eventlog_cant_start)
- [`STATUS_EVENTLOG_FILE_CHANGED`](#status_eventlog_file_changed)
- [`STATUS_EVENTLOG_FILE_CORRUPT`](#status_eventlog_file_corrupt)
- [`STATUS_EVENT_DONE`](#status_event_done)
- [`STATUS_EVENT_PENDING`](#status_event_pending)
- [`STATUS_EXPIRED_HANDLE`](#status_expired_handle)
- [`STATUS_EXTERNAL_BACKING_PROVIDER_UNKNOWN`](#status_external_backing_provider_unknown)
- [`STATUS_EXTRANEOUS_INFORMATION`](#status_extraneous_information)
- [`STATUS_FAILED_DRIVER_ENTRY`](#status_failed_driver_entry)
- [`STATUS_FAILED_STACK_SWITCH`](#status_failed_stack_switch)
- [`STATUS_FAIL_CHECK`](#status_fail_check)
- [`STATUS_FAIL_FAST_EXCEPTION`](#status_fail_fast_exception)
- [`STATUS_FASTPATH_REJECTED`](#status_fastpath_rejected)
- [`STATUS_FATAL_APP_EXIT`](#status_fatal_app_exit)
- [`STATUS_FATAL_MEMORY_EXHAUSTION`](#status_fatal_memory_exhaustion)
- [`STATUS_FATAL_USER_CALLBACK_EXCEPTION`](#status_fatal_user_callback_exception)
- [`STATUS_FILEMARK_DETECTED`](#status_filemark_detected)
- [`STATUS_FILES_OPEN`](#status_files_open)
- [`STATUS_FILE_CHECKED_OUT`](#status_file_checked_out)
- [`STATUS_FILE_CLOSED`](#status_file_closed)
- [`STATUS_FILE_CORRUPT_ERROR`](#status_file_corrupt_error)
- [`STATUS_FILE_DELETED`](#status_file_deleted)
- [`STATUS_FILE_ENCRYPTED`](#status_file_encrypted)
- [`STATUS_FILE_FORCED_CLOSED`](#status_file_forced_closed)
- [`STATUS_FILE_HANDLE_REVOKED`](#status_file_handle_revoked)
- [`STATUS_FILE_IDENTITY_NOT_PERSISTENT`](#status_file_identity_not_persistent)
- [`STATUS_FILE_INVALID`](#status_file_invalid)
- [`STATUS_FILE_IS_A_DIRECTORY`](#status_file_is_a_directory)
- [`STATUS_FILE_IS_OFFLINE`](#status_file_is_offline)
- [`STATUS_FILE_LOCKED_WITH_ONLY_READERS`](#status_file_locked_with_only_readers)
- [`STATUS_FILE_LOCKED_WITH_WRITERS`](#status_file_locked_with_writers)
- [`STATUS_FILE_LOCK_CONFLICT`](#status_file_lock_conflict)
- [`STATUS_FILE_METADATA_OPTIMIZATION_IN_PROGRESS`](#status_file_metadata_optimization_in_progress)
- [`STATUS_FILE_NOT_AVAILABLE`](#status_file_not_available)
- [`STATUS_FILE_NOT_ENCRYPTED`](#status_file_not_encrypted)
- [`STATUS_FILE_RENAMED`](#status_file_renamed)
- [`STATUS_FILE_SYSTEM_LIMITATION`](#status_file_system_limitation)
- [`STATUS_FILE_TOO_LARGE`](#status_file_too_large)
- [`STATUS_FIRMWARE_IMAGE_INVALID`](#status_firmware_image_invalid)
- [`STATUS_FIRMWARE_SLOT_INVALID`](#status_firmware_slot_invalid)
- [`STATUS_FIRMWARE_UPDATED`](#status_firmware_updated)
- [`STATUS_FLOATED_SECTION`](#status_floated_section)
- [`STATUS_FLOAT_DENORMAL_OPERAND`](#status_float_denormal_operand)
- [`STATUS_FLOAT_DIVIDE_BY_ZERO`](#status_float_divide_by_zero)
- [`STATUS_FLOAT_INEXACT_RESULT`](#status_float_inexact_result)
- [`STATUS_FLOAT_INVALID_OPERATION`](#status_float_invalid_operation)
- [`STATUS_FLOAT_MULTIPLE_FAULTS`](#status_float_multiple_faults)
- [`STATUS_FLOAT_MULTIPLE_TRAPS`](#status_float_multiple_traps)
- [`STATUS_FLOAT_OVERFLOW`](#status_float_overflow)
- [`STATUS_FLOAT_STACK_CHECK`](#status_float_stack_check)
- [`STATUS_FLOAT_UNDERFLOW`](#status_float_underflow)
- [`STATUS_FLOPPY_BAD_REGISTERS`](#status_floppy_bad_registers)
- [`STATUS_FLOPPY_ID_MARK_NOT_FOUND`](#status_floppy_id_mark_not_found)
- [`STATUS_FLOPPY_UNKNOWN_ERROR`](#status_floppy_unknown_error)
- [`STATUS_FLOPPY_VOLUME`](#status_floppy_volume)
- [`STATUS_FLOPPY_WRONG_CYLINDER`](#status_floppy_wrong_cylinder)
- [`STATUS_FLT_ALREADY_ENLISTED`](#status_flt_already_enlisted)
- [`STATUS_FLT_BUFFER_TOO_SMALL`](#status_flt_buffer_too_small)
- [`STATUS_FLT_CBDQ_DISABLED`](#status_flt_cbdq_disabled)
- [`STATUS_FLT_CONTEXT_ALLOCATION_NOT_FOUND`](#status_flt_context_allocation_not_found)
- [`STATUS_FLT_CONTEXT_ALREADY_DEFINED`](#status_flt_context_already_defined)
- [`STATUS_FLT_CONTEXT_ALREADY_LINKED`](#status_flt_context_already_linked)
- [`STATUS_FLT_DELETING_OBJECT`](#status_flt_deleting_object)
- [`STATUS_FLT_DISALLOW_FAST_IO`](#status_flt_disallow_fast_io)
- [`STATUS_FLT_DO_NOT_ATTACH`](#status_flt_do_not_attach)
- [`STATUS_FLT_DO_NOT_DETACH`](#status_flt_do_not_detach)
- [`STATUS_FLT_DUPLICATE_ENTRY`](#status_flt_duplicate_entry)
- [`STATUS_FLT_FILTER_NOT_FOUND`](#status_flt_filter_not_found)
- [`STATUS_FLT_FILTER_NOT_READY`](#status_flt_filter_not_ready)
- [`STATUS_FLT_INSTANCE_ALTITUDE_COLLISION`](#status_flt_instance_altitude_collision)
- [`STATUS_FLT_INSTANCE_NAME_COLLISION`](#status_flt_instance_name_collision)
- [`STATUS_FLT_INSTANCE_NOT_FOUND`](#status_flt_instance_not_found)
- [`STATUS_FLT_INTERNAL_ERROR`](#status_flt_internal_error)
- [`STATUS_FLT_INVALID_ASYNCHRONOUS_REQUEST`](#status_flt_invalid_asynchronous_request)
- [`STATUS_FLT_INVALID_CONTEXT_REGISTRATION`](#status_flt_invalid_context_registration)
- [`STATUS_FLT_INVALID_NAME_REQUEST`](#status_flt_invalid_name_request)
- [`STATUS_FLT_IO_COMPLETE`](#status_flt_io_complete)
- [`STATUS_FLT_MUST_BE_NONPAGED_POOL`](#status_flt_must_be_nonpaged_pool)
- [`STATUS_FLT_NAME_CACHE_MISS`](#status_flt_name_cache_miss)
- [`STATUS_FLT_NOT_INITIALIZED`](#status_flt_not_initialized)
- [`STATUS_FLT_NOT_SAFE_TO_POST_OPERATION`](#status_flt_not_safe_to_post_operation)
- [`STATUS_FLT_NO_DEVICE_OBJECT`](#status_flt_no_device_object)
- [`STATUS_FLT_NO_HANDLER_DEFINED`](#status_flt_no_handler_defined)
- [`STATUS_FLT_NO_WAITER_FOR_REPLY`](#status_flt_no_waiter_for_reply)
- [`STATUS_FLT_POST_OPERATION_CLEANUP`](#status_flt_post_operation_cleanup)
- [`STATUS_FLT_REGISTRATION_BUSY`](#status_flt_registration_busy)
- [`STATUS_FLT_VOLUME_ALREADY_MOUNTED`](#status_flt_volume_already_mounted)
- [`STATUS_FLT_VOLUME_NOT_FOUND`](#status_flt_volume_not_found)
- [`STATUS_FORMS_AUTH_REQUIRED`](#status_forms_auth_required)
- [`STATUS_FOUND_OUT_OF_SCOPE`](#status_found_out_of_scope)
- [`STATUS_FREE_SPACE_TOO_FRAGMENTED`](#status_free_space_too_fragmented)
- [`STATUS_FREE_VM_NOT_AT_BASE`](#status_free_vm_not_at_base)
- [`STATUS_FSFILTER_OP_COMPLETED_SUCCESSFULLY`](#status_fsfilter_op_completed_successfully)
- [`STATUS_FS_DRIVER_REQUIRED`](#status_fs_driver_required)
- [`STATUS_FT_DI_SCAN_REQUIRED`](#status_ft_di_scan_required)
- [`STATUS_FT_MISSING_MEMBER`](#status_ft_missing_member)
- [`STATUS_FT_ORPHANING`](#status_ft_orphaning)
- [`STATUS_FT_READ_FROM_COPY`](#status_ft_read_from_copy)
- [`STATUS_FT_READ_RECOVERY_FROM_BACKUP`](#status_ft_read_recovery_from_backup)
- [`STATUS_FT_WRITE_FAILURE`](#status_ft_write_failure)
- [`STATUS_FT_WRITE_RECOVERY`](#status_ft_write_recovery)
- [`STATUS_FULLSCREEN_MODE`](#status_fullscreen_mode)
- [`STATUS_FVE_ACTION_NOT_ALLOWED`](#status_fve_action_not_allowed)
- [`STATUS_FVE_AUTH_INVALID_APPLICATION`](#status_fve_auth_invalid_application)
- [`STATUS_FVE_AUTH_INVALID_CONFIG`](#status_fve_auth_invalid_config)
- [`STATUS_FVE_BAD_DATA`](#status_fve_bad_data)
- [`STATUS_FVE_BAD_INFORMATION`](#status_fve_bad_information)
- [`STATUS_FVE_BAD_METADATA_POINTER`](#status_fve_bad_metadata_pointer)
- [`STATUS_FVE_BAD_PARTITION_SIZE`](#status_fve_bad_partition_size)
- [`STATUS_FVE_CONV_READ_ERROR`](#status_fve_conv_read_error)
- [`STATUS_FVE_CONV_RECOVERY_FAILED`](#status_fve_conv_recovery_failed)
- [`STATUS_FVE_CONV_WRITE_ERROR`](#status_fve_conv_write_error)
- [`STATUS_FVE_DEBUGGER_ENABLED`](#status_fve_debugger_enabled)
- [`STATUS_FVE_DEVICE_LOCKEDOUT`](#status_fve_device_lockedout)
- [`STATUS_FVE_DRY_RUN_FAILED`](#status_fve_dry_run_failed)
- [`STATUS_FVE_EDRIVE_DRY_RUN_FAILED`](#status_fve_edrive_dry_run_failed)
- [`STATUS_FVE_ENH_PIN_INVALID`](#status_fve_enh_pin_invalid)
- [`STATUS_FVE_FAILED_AUTHENTICATION`](#status_fve_failed_authentication)
- [`STATUS_FVE_FAILED_SECTOR_SIZE`](#status_fve_failed_sector_size)
- [`STATUS_FVE_FAILED_WRONG_FS`](#status_fve_failed_wrong_fs)
- [`STATUS_FVE_FS_MOUNTED`](#status_fve_fs_mounted)
- [`STATUS_FVE_FS_NOT_EXTENDED`](#status_fve_fs_not_extended)
- [`STATUS_FVE_FULL_ENCRYPTION_NOT_ALLOWED_ON_TP_STORAGE`](#status_fve_full_encryption_not_allowed_on_tp_storage)
- [`STATUS_FVE_INVALID_DATUM_TYPE`](#status_fve_invalid_datum_type)
- [`STATUS_FVE_KEYFILE_INVALID`](#status_fve_keyfile_invalid)
- [`STATUS_FVE_KEYFILE_NOT_FOUND`](#status_fve_keyfile_not_found)
- [`STATUS_FVE_KEYFILE_NO_VMK`](#status_fve_keyfile_no_vmk)
- [`STATUS_FVE_LOCKED_VOLUME`](#status_fve_locked_volume)
- [`STATUS_FVE_MOR_FAILED`](#status_fve_mor_failed)
- [`STATUS_FVE_NOT_ALLOWED_ON_CLUSTER`](#status_fve_not_allowed_on_cluster)
- [`STATUS_FVE_NOT_ALLOWED_ON_CSV_STACK`](#status_fve_not_allowed_on_csv_stack)
- [`STATUS_FVE_NOT_ALLOWED_TO_UPGRADE_WHILE_CONVERTING`](#status_fve_not_allowed_to_upgrade_while_converting)
- [`STATUS_FVE_NOT_DATA_VOLUME`](#status_fve_not_data_volume)
- [`STATUS_FVE_NOT_DE_VOLUME`](#status_fve_not_de_volume)
- [`STATUS_FVE_NOT_ENCRYPTED`](#status_fve_not_encrypted)
- [`STATUS_FVE_NOT_OS_VOLUME`](#status_fve_not_os_volume)
- [`STATUS_FVE_NO_AUTOUNLOCK_MASTER_KEY`](#status_fve_no_autounlock_master_key)
- [`STATUS_FVE_NO_FEATURE_LICENSE`](#status_fve_no_feature_license)
- [`STATUS_FVE_NO_LICENSE`](#status_fve_no_license)
- [`STATUS_FVE_OLD_METADATA_COPY`](#status_fve_old_metadata_copy)
- [`STATUS_FVE_OVERLAPPED_UPDATE`](#status_fve_overlapped_update)
- [`STATUS_FVE_PARTIAL_METADATA`](#status_fve_partial_metadata)
- [`STATUS_FVE_PIN_INVALID`](#status_fve_pin_invalid)
- [`STATUS_FVE_POLICY_USER_DISABLE_RDV_NOT_ALLOWED`](#status_fve_policy_user_disable_rdv_not_allowed)
- [`STATUS_FVE_PROTECTION_CANNOT_BE_DISABLED`](#status_fve_protection_cannot_be_disabled)
- [`STATUS_FVE_PROTECTION_DISABLED`](#status_fve_protection_disabled)
- [`STATUS_FVE_RAW_ACCESS`](#status_fve_raw_access)
- [`STATUS_FVE_RAW_BLOCKED`](#status_fve_raw_blocked)
- [`STATUS_FVE_REBOOT_REQUIRED`](#status_fve_reboot_required)
- [`STATUS_FVE_SECUREBOOT_CONFIG_CHANGE`](#status_fve_secureboot_config_change)
- [`STATUS_FVE_SECUREBOOT_DISABLED`](#status_fve_secureboot_disabled)
- [`STATUS_FVE_TOO_SMALL`](#status_fve_too_small)
- [`STATUS_FVE_TPM_DISABLED`](#status_fve_tpm_disabled)
- [`STATUS_FVE_TPM_INVALID_PCR`](#status_fve_tpm_invalid_pcr)
- [`STATUS_FVE_TPM_NO_VMK`](#status_fve_tpm_no_vmk)
- [`STATUS_FVE_TPM_SRK_AUTH_NOT_ZERO`](#status_fve_tpm_srk_auth_not_zero)
- [`STATUS_FVE_TRANSIENT_STATE`](#status_fve_transient_state)
- [`STATUS_FVE_VIRTUALIZED_SPACE_TOO_BIG`](#status_fve_virtualized_space_too_big)
- [`STATUS_FVE_VOLUME_EXTEND_PREVENTS_EOW_DECRYPT`](#status_fve_volume_extend_prevents_eow_decrypt)
- [`STATUS_FVE_VOLUME_NOT_BOUND`](#status_fve_volume_not_bound)
- [`STATUS_FVE_VOLUME_TOO_SMALL`](#status_fve_volume_too_small)
- [`STATUS_FVE_WIPE_CANCEL_NOT_APPLICABLE`](#status_fve_wipe_cancel_not_applicable)
- [`STATUS_FVE_WIPE_NOT_ALLOWED_ON_TP_STORAGE`](#status_fve_wipe_not_allowed_on_tp_storage)
- [`STATUS_FWP_ACTION_INCOMPATIBLE_WITH_LAYER`](#status_fwp_action_incompatible_with_layer)
- [`STATUS_FWP_ACTION_INCOMPATIBLE_WITH_SUBLAYER`](#status_fwp_action_incompatible_with_sublayer)
- [`STATUS_FWP_ALREADY_EXISTS`](#status_fwp_already_exists)
- [`STATUS_FWP_BUILTIN_OBJECT`](#status_fwp_builtin_object)
- [`STATUS_FWP_CALLOUT_NOTIFICATION_FAILED`](#status_fwp_callout_notification_failed)
- [`STATUS_FWP_CALLOUT_NOT_FOUND`](#status_fwp_callout_not_found)
- [`STATUS_FWP_CANNOT_PEND`](#status_fwp_cannot_pend)
- [`STATUS_FWP_CONDITION_NOT_FOUND`](#status_fwp_condition_not_found)
- [`STATUS_FWP_CONNECTIONS_DISABLED`](#status_fwp_connections_disabled)
- [`STATUS_FWP_CONTEXT_INCOMPATIBLE_WITH_CALLOUT`](#status_fwp_context_incompatible_with_callout)
- [`STATUS_FWP_CONTEXT_INCOMPATIBLE_WITH_LAYER`](#status_fwp_context_incompatible_with_layer)
- [`STATUS_FWP_DROP_NOICMP`](#status_fwp_drop_noicmp)
- [`STATUS_FWP_DUPLICATE_AUTH_METHOD`](#status_fwp_duplicate_auth_method)
- [`STATUS_FWP_DUPLICATE_CONDITION`](#status_fwp_duplicate_condition)
- [`STATUS_FWP_DUPLICATE_KEYMOD`](#status_fwp_duplicate_keymod)
- [`STATUS_FWP_DYNAMIC_SESSION_IN_PROGRESS`](#status_fwp_dynamic_session_in_progress)
- [`STATUS_FWP_EM_NOT_SUPPORTED`](#status_fwp_em_not_supported)
- [`STATUS_FWP_FILTER_NOT_FOUND`](#status_fwp_filter_not_found)
- [`STATUS_FWP_IKEEXT_NOT_RUNNING`](#status_fwp_ikeext_not_running)
- [`STATUS_FWP_INCOMPATIBLE_AUTH_METHOD`](#status_fwp_incompatible_auth_method)
- [`STATUS_FWP_INCOMPATIBLE_CIPHER_TRANSFORM`](#status_fwp_incompatible_cipher_transform)
- [`STATUS_FWP_INCOMPATIBLE_DH_GROUP`](#status_fwp_incompatible_dh_group)
- [`STATUS_FWP_INCOMPATIBLE_LAYER`](#status_fwp_incompatible_layer)
- [`STATUS_FWP_INCOMPATIBLE_SA_STATE`](#status_fwp_incompatible_sa_state)
- [`STATUS_FWP_INCOMPATIBLE_TXN`](#status_fwp_incompatible_txn)
- [`STATUS_FWP_INJECT_HANDLE_CLOSING`](#status_fwp_inject_handle_closing)
- [`STATUS_FWP_INJECT_HANDLE_STALE`](#status_fwp_inject_handle_stale)
- [`STATUS_FWP_INVALID_ACTION_TYPE`](#status_fwp_invalid_action_type)
- [`STATUS_FWP_INVALID_AUTH_TRANSFORM`](#status_fwp_invalid_auth_transform)
- [`STATUS_FWP_INVALID_CIPHER_TRANSFORM`](#status_fwp_invalid_cipher_transform)
- [`STATUS_FWP_INVALID_DNS_NAME`](#status_fwp_invalid_dns_name)
- [`STATUS_FWP_INVALID_ENUMERATOR`](#status_fwp_invalid_enumerator)
- [`STATUS_FWP_INVALID_FLAGS`](#status_fwp_invalid_flags)
- [`STATUS_FWP_INVALID_INTERVAL`](#status_fwp_invalid_interval)
- [`STATUS_FWP_INVALID_NET_MASK`](#status_fwp_invalid_net_mask)
- [`STATUS_FWP_INVALID_PARAMETER`](#status_fwp_invalid_parameter)
- [`STATUS_FWP_INVALID_RANGE`](#status_fwp_invalid_range)
- [`STATUS_FWP_INVALID_TRANSFORM_COMBINATION`](#status_fwp_invalid_transform_combination)
- [`STATUS_FWP_INVALID_TUNNEL_ENDPOINT`](#status_fwp_invalid_tunnel_endpoint)
- [`STATUS_FWP_INVALID_WEIGHT`](#status_fwp_invalid_weight)
- [`STATUS_FWP_IN_USE`](#status_fwp_in_use)
- [`STATUS_FWP_KEY_DICTATION_INVALID_KEYING_MATERIAL`](#status_fwp_key_dictation_invalid_keying_material)
- [`STATUS_FWP_KEY_DICTATOR_ALREADY_REGISTERED`](#status_fwp_key_dictator_already_registered)
- [`STATUS_FWP_KM_CLIENTS_ONLY`](#status_fwp_km_clients_only)
- [`STATUS_FWP_L2_DRIVER_NOT_READY`](#status_fwp_l2_driver_not_ready)
- [`STATUS_FWP_LAYER_NOT_FOUND`](#status_fwp_layer_not_found)
- [`STATUS_FWP_LIFETIME_MISMATCH`](#status_fwp_lifetime_mismatch)
- [`STATUS_FWP_MATCH_TYPE_MISMATCH`](#status_fwp_match_type_mismatch)
- [`STATUS_FWP_NET_EVENTS_DISABLED`](#status_fwp_net_events_disabled)
- [`STATUS_FWP_NEVER_MATCH`](#status_fwp_never_match)
- [`STATUS_FWP_NOTIFICATION_DROPPED`](#status_fwp_notification_dropped)
- [`STATUS_FWP_NOT_FOUND`](#status_fwp_not_found)
- [`STATUS_FWP_NO_TXN_IN_PROGRESS`](#status_fwp_no_txn_in_progress)
- [`STATUS_FWP_NULL_DISPLAY_NAME`](#status_fwp_null_display_name)
- [`STATUS_FWP_NULL_POINTER`](#status_fwp_null_pointer)
- [`STATUS_FWP_OUT_OF_BOUNDS`](#status_fwp_out_of_bounds)
- [`STATUS_FWP_PROVIDER_CONTEXT_MISMATCH`](#status_fwp_provider_context_mismatch)
- [`STATUS_FWP_PROVIDER_CONTEXT_NOT_FOUND`](#status_fwp_provider_context_not_found)
- [`STATUS_FWP_PROVIDER_NOT_FOUND`](#status_fwp_provider_not_found)
- [`STATUS_FWP_RESERVED`](#status_fwp_reserved)
- [`STATUS_FWP_SESSION_ABORTED`](#status_fwp_session_aborted)
- [`STATUS_FWP_STILL_ON`](#status_fwp_still_on)
- [`STATUS_FWP_SUBLAYER_NOT_FOUND`](#status_fwp_sublayer_not_found)
- [`STATUS_FWP_TCPIP_NOT_READY`](#status_fwp_tcpip_not_ready)
- [`STATUS_FWP_TIMEOUT`](#status_fwp_timeout)
- [`STATUS_FWP_TOO_MANY_CALLOUTS`](#status_fwp_too_many_callouts)
- [`STATUS_FWP_TOO_MANY_SUBLAYERS`](#status_fwp_too_many_sublayers)
- [`STATUS_FWP_TRAFFIC_MISMATCH`](#status_fwp_traffic_mismatch)
- [`STATUS_FWP_TXN_ABORTED`](#status_fwp_txn_aborted)
- [`STATUS_FWP_TXN_IN_PROGRESS`](#status_fwp_txn_in_progress)
- [`STATUS_FWP_TYPE_MISMATCH`](#status_fwp_type_mismatch)
- [`STATUS_FWP_WRONG_SESSION`](#status_fwp_wrong_session)
- [`STATUS_FWP_ZERO_LENGTH_ARRAY`](#status_fwp_zero_length_array)
- [`STATUS_GENERIC_COMMAND_FAILED`](#status_generic_command_failed)
- [`STATUS_GENERIC_NOT_MAPPED`](#status_generic_not_mapped)
- [`STATUS_GHOSTED`](#status_ghosted)
- [`STATUS_GPIO_CLIENT_INFORMATION_INVALID`](#status_gpio_client_information_invalid)
- [`STATUS_GPIO_INCOMPATIBLE_CONNECT_MODE`](#status_gpio_incompatible_connect_mode)
- [`STATUS_GPIO_INTERRUPT_ALREADY_UNMASKED`](#status_gpio_interrupt_already_unmasked)
- [`STATUS_GPIO_INVALID_REGISTRATION_PACKET`](#status_gpio_invalid_registration_packet)
- [`STATUS_GPIO_OPERATION_DENIED`](#status_gpio_operation_denied)
- [`STATUS_GPIO_VERSION_NOT_SUPPORTED`](#status_gpio_version_not_supported)
- [`STATUS_GRACEFUL_DISCONNECT`](#status_graceful_disconnect)
- [`STATUS_GRAPHICS_ADAPTER_ACCESS_NOT_EXCLUDED`](#status_graphics_adapter_access_not_excluded)
- [`STATUS_GRAPHICS_ADAPTER_CHAIN_NOT_READY`](#status_graphics_adapter_chain_not_ready)
- [`STATUS_GRAPHICS_ADAPTER_MUST_HAVE_AT_LEAST_ONE_SOURCE`](#status_graphics_adapter_must_have_at_least_one_source)
- [`STATUS_GRAPHICS_ADAPTER_MUST_HAVE_AT_LEAST_ONE_TARGET`](#status_graphics_adapter_must_have_at_least_one_target)
- [`STATUS_GRAPHICS_ADAPTER_WAS_RESET`](#status_graphics_adapter_was_reset)
- [`STATUS_GRAPHICS_ALLOCATION_BUSY`](#status_graphics_allocation_busy)
- [`STATUS_GRAPHICS_ALLOCATION_CLOSED`](#status_graphics_allocation_closed)
- [`STATUS_GRAPHICS_ALLOCATION_CONTENT_LOST`](#status_graphics_allocation_content_lost)
- [`STATUS_GRAPHICS_ALLOCATION_INVALID`](#status_graphics_allocation_invalid)
- [`STATUS_GRAPHICS_CANCEL_VIDPN_TOPOLOGY_AUGMENTATION`](#status_graphics_cancel_vidpn_topology_augmentation)
- [`STATUS_GRAPHICS_CANNOTCOLORCONVERT`](#status_graphics_cannotcolorconvert)
- [`STATUS_GRAPHICS_CANT_ACCESS_ACTIVE_VIDPN`](#status_graphics_cant_access_active_vidpn)
- [`STATUS_GRAPHICS_CANT_EVICT_PINNED_ALLOCATION`](#status_graphics_cant_evict_pinned_allocation)
- [`STATUS_GRAPHICS_CANT_LOCK_MEMORY`](#status_graphics_cant_lock_memory)
- [`STATUS_GRAPHICS_CANT_RENDER_LOCKED_ALLOCATION`](#status_graphics_cant_render_locked_allocation)
- [`STATUS_GRAPHICS_CHAINLINKS_NOT_ENUMERATED`](#status_graphics_chainlinks_not_enumerated)
- [`STATUS_GRAPHICS_CHAINLINKS_NOT_POWERED_ON`](#status_graphics_chainlinks_not_powered_on)
- [`STATUS_GRAPHICS_CHAINLINKS_NOT_STARTED`](#status_graphics_chainlinks_not_started)
- [`STATUS_GRAPHICS_CHILD_DESCRIPTOR_NOT_SUPPORTED`](#status_graphics_child_descriptor_not_supported)
- [`STATUS_GRAPHICS_CLIENTVIDPN_NOT_SET`](#status_graphics_clientvidpn_not_set)
- [`STATUS_GRAPHICS_COPP_NOT_SUPPORTED`](#status_graphics_copp_not_supported)
- [`STATUS_GRAPHICS_DATASET_IS_EMPTY`](#status_graphics_dataset_is_empty)
- [`STATUS_GRAPHICS_DDCCI_INVALID_CAPABILITIES_STRING`](#status_graphics_ddcci_invalid_capabilities_string)
- [`STATUS_GRAPHICS_DDCCI_INVALID_DATA`](#status_graphics_ddcci_invalid_data)
- [`STATUS_GRAPHICS_DDCCI_INVALID_MESSAGE_CHECKSUM`](#status_graphics_ddcci_invalid_message_checksum)
- [`STATUS_GRAPHICS_DDCCI_INVALID_MESSAGE_COMMAND`](#status_graphics_ddcci_invalid_message_command)
- [`STATUS_GRAPHICS_DDCCI_INVALID_MESSAGE_LENGTH`](#status_graphics_ddcci_invalid_message_length)
- [`STATUS_GRAPHICS_DDCCI_MONITOR_RETURNED_INVALID_TIMING_STATUS_BYTE`](#status_graphics_ddcci_monitor_returned_invalid_timing_status_byte)
- [`STATUS_GRAPHICS_DDCCI_VCP_NOT_SUPPORTED`](#status_graphics_ddcci_vcp_not_supported)
- [`STATUS_GRAPHICS_DEPENDABLE_CHILD_STATUS`](#status_graphics_dependable_child_status)
- [`STATUS_GRAPHICS_DISPLAY_DEVICE_NOT_ATTACHED_TO_DESKTOP`](#status_graphics_display_device_not_attached_to_desktop)
- [`STATUS_GRAPHICS_DRIVER_MISMATCH`](#status_graphics_driver_mismatch)
- [`STATUS_GRAPHICS_EMPTY_ADAPTER_MONITOR_MODE_SUPPORT_INTERSECTION`](#status_graphics_empty_adapter_monitor_mode_support_intersection)
- [`STATUS_GRAPHICS_FREQUENCYRANGE_ALREADY_IN_SET`](#status_graphics_frequencyrange_already_in_set)
- [`STATUS_GRAPHICS_FREQUENCYRANGE_NOT_IN_SET`](#status_graphics_frequencyrange_not_in_set)
- [`STATUS_GRAPHICS_GAMMA_RAMP_NOT_SUPPORTED`](#status_graphics_gamma_ramp_not_supported)
- [`STATUS_GRAPHICS_GPU_EXCEPTION_ON_DEVICE`](#status_graphics_gpu_exception_on_device)
- [`STATUS_GRAPHICS_I2C_DEVICE_DOES_NOT_EXIST`](#status_graphics_i2c_device_does_not_exist)
- [`STATUS_GRAPHICS_I2C_ERROR_RECEIVING_DATA`](#status_graphics_i2c_error_receiving_data)
- [`STATUS_GRAPHICS_I2C_ERROR_TRANSMITTING_DATA`](#status_graphics_i2c_error_transmitting_data)
- [`STATUS_GRAPHICS_I2C_NOT_SUPPORTED`](#status_graphics_i2c_not_supported)
- [`STATUS_GRAPHICS_INCOMPATIBLE_PRIVATE_FORMAT`](#status_graphics_incompatible_private_format)
- [`STATUS_GRAPHICS_INCONSISTENT_DEVICE_LINK_STATE`](#status_graphics_inconsistent_device_link_state)
- [`STATUS_GRAPHICS_INSUFFICIENT_DMA_BUFFER`](#status_graphics_insufficient_dma_buffer)
- [`STATUS_GRAPHICS_INTERNAL_ERROR`](#status_graphics_internal_error)
- [`STATUS_GRAPHICS_INVALID_ACTIVE_REGION`](#status_graphics_invalid_active_region)
- [`STATUS_GRAPHICS_INVALID_ALLOCATION_HANDLE`](#status_graphics_invalid_allocation_handle)
- [`STATUS_GRAPHICS_INVALID_ALLOCATION_INSTANCE`](#status_graphics_invalid_allocation_instance)
- [`STATUS_GRAPHICS_INVALID_ALLOCATION_USAGE`](#status_graphics_invalid_allocation_usage)
- [`STATUS_GRAPHICS_INVALID_CLIENT_TYPE`](#status_graphics_invalid_client_type)
- [`STATUS_GRAPHICS_INVALID_COLORBASIS`](#status_graphics_invalid_colorbasis)
- [`STATUS_GRAPHICS_INVALID_COPYPROTECTION_TYPE`](#status_graphics_invalid_copyprotection_type)
- [`STATUS_GRAPHICS_INVALID_DISPLAY_ADAPTER`](#status_graphics_invalid_display_adapter)
- [`STATUS_GRAPHICS_INVALID_DRIVER_MODEL`](#status_graphics_invalid_driver_model)
- [`STATUS_GRAPHICS_INVALID_FREQUENCY`](#status_graphics_invalid_frequency)
- [`STATUS_GRAPHICS_INVALID_GAMMA_RAMP`](#status_graphics_invalid_gamma_ramp)
- [`STATUS_GRAPHICS_INVALID_MODE_PRUNING_ALGORITHM`](#status_graphics_invalid_mode_pruning_algorithm)
- [`STATUS_GRAPHICS_INVALID_MONITORDESCRIPTOR`](#status_graphics_invalid_monitordescriptor)
- [`STATUS_GRAPHICS_INVALID_MONITORDESCRIPTORSET`](#status_graphics_invalid_monitordescriptorset)
- [`STATUS_GRAPHICS_INVALID_MONITOR_CAPABILITY_ORIGIN`](#status_graphics_invalid_monitor_capability_origin)
- [`STATUS_GRAPHICS_INVALID_MONITOR_FREQUENCYRANGE`](#status_graphics_invalid_monitor_frequencyrange)
- [`STATUS_GRAPHICS_INVALID_MONITOR_FREQUENCYRANGESET`](#status_graphics_invalid_monitor_frequencyrangeset)
- [`STATUS_GRAPHICS_INVALID_MONITOR_FREQUENCYRANGE_CONSTRAINT`](#status_graphics_invalid_monitor_frequencyrange_constraint)
- [`STATUS_GRAPHICS_INVALID_MONITOR_SOURCEMODESET`](#status_graphics_invalid_monitor_sourcemodeset)
- [`STATUS_GRAPHICS_INVALID_MONITOR_SOURCE_MODE`](#status_graphics_invalid_monitor_source_mode)
- [`STATUS_GRAPHICS_INVALID_PATH_CONTENT_GEOMETRY_TRANSFORMATION`](#status_graphics_invalid_path_content_geometry_transformation)
- [`STATUS_GRAPHICS_INVALID_PATH_CONTENT_TYPE`](#status_graphics_invalid_path_content_type)
- [`STATUS_GRAPHICS_INVALID_PATH_IMPORTANCE_ORDINAL`](#status_graphics_invalid_path_importance_ordinal)
- [`STATUS_GRAPHICS_INVALID_PHYSICAL_MONITOR_HANDLE`](#status_graphics_invalid_physical_monitor_handle)
- [`STATUS_GRAPHICS_INVALID_PIXELFORMAT`](#status_graphics_invalid_pixelformat)
- [`STATUS_GRAPHICS_INVALID_PIXELVALUEACCESSMODE`](#status_graphics_invalid_pixelvalueaccessmode)
- [`STATUS_GRAPHICS_INVALID_POINTER`](#status_graphics_invalid_pointer)
- [`STATUS_GRAPHICS_INVALID_PRIMARYSURFACE_SIZE`](#status_graphics_invalid_primarysurface_size)
- [`STATUS_GRAPHICS_INVALID_SCANLINE_ORDERING`](#status_graphics_invalid_scanline_ordering)
- [`STATUS_GRAPHICS_INVALID_STRIDE`](#status_graphics_invalid_stride)
- [`STATUS_GRAPHICS_INVALID_TOTAL_REGION`](#status_graphics_invalid_total_region)
- [`STATUS_GRAPHICS_INVALID_VIDEOPRESENTSOURCESET`](#status_graphics_invalid_videopresentsourceset)
- [`STATUS_GRAPHICS_INVALID_VIDEOPRESENTTARGETSET`](#status_graphics_invalid_videopresenttargetset)
- [`STATUS_GRAPHICS_INVALID_VIDEO_PRESENT_SOURCE`](#status_graphics_invalid_video_present_source)
- [`STATUS_GRAPHICS_INVALID_VIDEO_PRESENT_SOURCE_MODE`](#status_graphics_invalid_video_present_source_mode)
- [`STATUS_GRAPHICS_INVALID_VIDEO_PRESENT_TARGET`](#status_graphics_invalid_video_present_target)
- [`STATUS_GRAPHICS_INVALID_VIDEO_PRESENT_TARGET_MODE`](#status_graphics_invalid_video_present_target_mode)
- [`STATUS_GRAPHICS_INVALID_VIDPN`](#status_graphics_invalid_vidpn)
- [`STATUS_GRAPHICS_INVALID_VIDPN_PRESENT_PATH`](#status_graphics_invalid_vidpn_present_path)
- [`STATUS_GRAPHICS_INVALID_VIDPN_SOURCEMODESET`](#status_graphics_invalid_vidpn_sourcemodeset)
- [`STATUS_GRAPHICS_INVALID_VIDPN_TARGETMODESET`](#status_graphics_invalid_vidpn_targetmodeset)
- [`STATUS_GRAPHICS_INVALID_VIDPN_TARGET_SUBSET_TYPE`](#status_graphics_invalid_vidpn_target_subset_type)
- [`STATUS_GRAPHICS_INVALID_VIDPN_TOPOLOGY`](#status_graphics_invalid_vidpn_topology)
- [`STATUS_GRAPHICS_INVALID_VIDPN_TOPOLOGY_RECOMMENDATION_REASON`](#status_graphics_invalid_vidpn_topology_recommendation_reason)
- [`STATUS_GRAPHICS_INVALID_VISIBLEREGION_SIZE`](#status_graphics_invalid_visibleregion_size)
- [`STATUS_GRAPHICS_LEADLINK_NOT_ENUMERATED`](#status_graphics_leadlink_not_enumerated)
- [`STATUS_GRAPHICS_LEADLINK_START_DEFERRED`](#status_graphics_leadlink_start_deferred)
- [`STATUS_GRAPHICS_MAX_NUM_PATHS_REACHED`](#status_graphics_max_num_paths_reached)
- [`STATUS_GRAPHICS_MCA_INTERNAL_ERROR`](#status_graphics_mca_internal_error)
- [`STATUS_GRAPHICS_MIRRORING_DEVICES_NOT_SUPPORTED`](#status_graphics_mirroring_devices_not_supported)
- [`STATUS_GRAPHICS_MODE_ALREADY_IN_MODESET`](#status_graphics_mode_already_in_modeset)
- [`STATUS_GRAPHICS_MODE_ID_MUST_BE_UNIQUE`](#status_graphics_mode_id_must_be_unique)
- [`STATUS_GRAPHICS_MODE_NOT_IN_MODESET`](#status_graphics_mode_not_in_modeset)
- [`STATUS_GRAPHICS_MODE_NOT_PINNED`](#status_graphics_mode_not_pinned)
- [`STATUS_GRAPHICS_MONITORDESCRIPTOR_ALREADY_IN_SET`](#status_graphics_monitordescriptor_already_in_set)
- [`STATUS_GRAPHICS_MONITORDESCRIPTOR_ID_MUST_BE_UNIQUE`](#status_graphics_monitordescriptor_id_must_be_unique)
- [`STATUS_GRAPHICS_MONITORDESCRIPTOR_NOT_IN_SET`](#status_graphics_monitordescriptor_not_in_set)
- [`STATUS_GRAPHICS_MONITOR_COULD_NOT_BE_ASSOCIATED_WITH_ADAPTER`](#status_graphics_monitor_could_not_be_associated_with_adapter)
- [`STATUS_GRAPHICS_MONITOR_NOT_CONNECTED`](#status_graphics_monitor_not_connected)
- [`STATUS_GRAPHICS_MONITOR_NO_LONGER_EXISTS`](#status_graphics_monitor_no_longer_exists)
- [`STATUS_GRAPHICS_MULTISAMPLING_NOT_SUPPORTED`](#status_graphics_multisampling_not_supported)
- [`STATUS_GRAPHICS_NOT_A_LINKED_ADAPTER`](#status_graphics_not_a_linked_adapter)
- [`STATUS_GRAPHICS_NOT_EXCLUSIVE_MODE_OWNER`](#status_graphics_not_exclusive_mode_owner)
- [`STATUS_GRAPHICS_NOT_POST_DEVICE_DRIVER`](#status_graphics_not_post_device_driver)
- [`STATUS_GRAPHICS_NO_ACTIVE_VIDPN`](#status_graphics_no_active_vidpn)
- [`STATUS_GRAPHICS_NO_AVAILABLE_IMPORTANCE_ORDINALS`](#status_graphics_no_available_importance_ordinals)
- [`STATUS_GRAPHICS_NO_AVAILABLE_VIDPN_TARGET`](#status_graphics_no_available_vidpn_target)
- [`STATUS_GRAPHICS_NO_DISPLAY_DEVICE_CORRESPONDS_TO_NAME`](#status_graphics_no_display_device_corresponds_to_name)
- [`STATUS_GRAPHICS_NO_DISPLAY_MODE_MANAGEMENT_SUPPORT`](#status_graphics_no_display_mode_management_support)
- [`STATUS_GRAPHICS_NO_MONITORS_CORRESPOND_TO_DISPLAY_DEVICE`](#status_graphics_no_monitors_correspond_to_display_device)
- [`STATUS_GRAPHICS_NO_MORE_ELEMENTS_IN_DATASET`](#status_graphics_no_more_elements_in_dataset)
- [`STATUS_GRAPHICS_NO_PREFERRED_MODE`](#status_graphics_no_preferred_mode)
- [`STATUS_GRAPHICS_NO_RECOMMENDED_FUNCTIONAL_VIDPN`](#status_graphics_no_recommended_functional_vidpn)
- [`STATUS_GRAPHICS_NO_RECOMMENDED_VIDPN_TOPOLOGY`](#status_graphics_no_recommended_vidpn_topology)
- [`STATUS_GRAPHICS_NO_VIDEO_MEMORY`](#status_graphics_no_video_memory)
- [`STATUS_GRAPHICS_NO_VIDPNMGR`](#status_graphics_no_vidpnmgr)
- [`STATUS_GRAPHICS_ONLY_CONSOLE_SESSION_SUPPORTED`](#status_graphics_only_console_session_supported)
- [`STATUS_GRAPHICS_OPM_ALL_HDCP_HARDWARE_ALREADY_IN_USE`](#status_graphics_opm_all_hdcp_hardware_already_in_use)
- [`STATUS_GRAPHICS_OPM_DRIVER_INTERNAL_ERROR`](#status_graphics_opm_driver_internal_error)
- [`STATUS_GRAPHICS_OPM_HDCP_SRM_NEVER_SET`](#status_graphics_opm_hdcp_srm_never_set)
- [`STATUS_GRAPHICS_OPM_INTERNAL_ERROR`](#status_graphics_opm_internal_error)
- [`STATUS_GRAPHICS_OPM_INVALID_CONFIGURATION_REQUEST`](#status_graphics_opm_invalid_configuration_request)
- [`STATUS_GRAPHICS_OPM_INVALID_ENCRYPTED_PARAMETERS`](#status_graphics_opm_invalid_encrypted_parameters)
- [`STATUS_GRAPHICS_OPM_INVALID_HANDLE`](#status_graphics_opm_invalid_handle)
- [`STATUS_GRAPHICS_OPM_INVALID_INFORMATION_REQUEST`](#status_graphics_opm_invalid_information_request)
- [`STATUS_GRAPHICS_OPM_INVALID_SRM`](#status_graphics_opm_invalid_srm)
- [`STATUS_GRAPHICS_OPM_NOT_SUPPORTED`](#status_graphics_opm_not_supported)
- [`STATUS_GRAPHICS_OPM_NO_PROTECTED_OUTPUTS_EXIST`](#status_graphics_opm_no_protected_outputs_exist)
- [`STATUS_GRAPHICS_OPM_OUTPUT_DOES_NOT_SUPPORT_ACP`](#status_graphics_opm_output_does_not_support_acp)
- [`STATUS_GRAPHICS_OPM_OUTPUT_DOES_NOT_SUPPORT_CGMSA`](#status_graphics_opm_output_does_not_support_cgmsa)
- [`STATUS_GRAPHICS_OPM_OUTPUT_DOES_NOT_SUPPORT_HDCP`](#status_graphics_opm_output_does_not_support_hdcp)
- [`STATUS_GRAPHICS_OPM_PROTECTED_OUTPUT_DOES_NOT_HAVE_COPP_SEMANTICS`](#status_graphics_opm_protected_output_does_not_have_copp_semantics)
- [`STATUS_GRAPHICS_OPM_PROTECTED_OUTPUT_DOES_NOT_HAVE_OPM_SEMANTICS`](#status_graphics_opm_protected_output_does_not_have_opm_semantics)
- [`STATUS_GRAPHICS_OPM_PROTECTED_OUTPUT_NO_LONGER_EXISTS`](#status_graphics_opm_protected_output_no_longer_exists)
- [`STATUS_GRAPHICS_OPM_RESOLUTION_TOO_HIGH`](#status_graphics_opm_resolution_too_high)
- [`STATUS_GRAPHICS_OPM_SIGNALING_NOT_SUPPORTED`](#status_graphics_opm_signaling_not_supported)
- [`STATUS_GRAPHICS_OPM_SPANNING_MODE_ENABLED`](#status_graphics_opm_spanning_mode_enabled)
- [`STATUS_GRAPHICS_OPM_THEATER_MODE_ENABLED`](#status_graphics_opm_theater_mode_enabled)
- [`STATUS_GRAPHICS_PARAMETER_ARRAY_TOO_SMALL`](#status_graphics_parameter_array_too_small)
- [`STATUS_GRAPHICS_PARTIAL_DATA_POPULATED`](#status_graphics_partial_data_populated)
- [`STATUS_GRAPHICS_PATH_ALREADY_IN_TOPOLOGY`](#status_graphics_path_already_in_topology)
- [`STATUS_GRAPHICS_PATH_CONTENT_GEOMETRY_TRANSFORMATION_NOT_PINNED`](#status_graphics_path_content_geometry_transformation_not_pinned)
- [`STATUS_GRAPHICS_PATH_CONTENT_GEOMETRY_TRANSFORMATION_NOT_SUPPORTED`](#status_graphics_path_content_geometry_transformation_not_supported)
- [`STATUS_GRAPHICS_PATH_NOT_IN_TOPOLOGY`](#status_graphics_path_not_in_topology)
- [`STATUS_GRAPHICS_PINNED_MODE_MUST_REMAIN_IN_SET`](#status_graphics_pinned_mode_must_remain_in_set)
- [`STATUS_GRAPHICS_POLLING_TOO_FREQUENTLY`](#status_graphics_polling_too_frequently)
- [`STATUS_GRAPHICS_PRESENT_DENIED`](#status_graphics_present_denied)
- [`STATUS_GRAPHICS_PRESENT_MODE_CHANGED`](#status_graphics_present_mode_changed)
- [`STATUS_GRAPHICS_PRESENT_OCCLUDED`](#status_graphics_present_occluded)
- [`STATUS_GRAPHICS_PRESENT_REDIRECTION_DISABLED`](#status_graphics_present_redirection_disabled)
- [`STATUS_GRAPHICS_PRESENT_UNOCCLUDED`](#status_graphics_present_unoccluded)
- [`STATUS_GRAPHICS_PVP_HFS_FAILED`](#status_graphics_pvp_hfs_failed)
- [`STATUS_GRAPHICS_PVP_INVALID_CERTIFICATE_LENGTH`](#status_graphics_pvp_invalid_certificate_length)
- [`STATUS_GRAPHICS_RESOURCES_NOT_RELATED`](#status_graphics_resources_not_related)
- [`STATUS_GRAPHICS_SESSION_TYPE_CHANGE_IN_PROGRESS`](#status_graphics_session_type_change_in_progress)
- [`STATUS_GRAPHICS_SKIP_ALLOCATION_PREPARATION`](#status_graphics_skip_allocation_preparation)
- [`STATUS_GRAPHICS_SOURCE_ALREADY_IN_SET`](#status_graphics_source_already_in_set)
- [`STATUS_GRAPHICS_SOURCE_ID_MUST_BE_UNIQUE`](#status_graphics_source_id_must_be_unique)
- [`STATUS_GRAPHICS_SOURCE_NOT_IN_TOPOLOGY`](#status_graphics_source_not_in_topology)
- [`STATUS_GRAPHICS_SPECIFIED_CHILD_ALREADY_CONNECTED`](#status_graphics_specified_child_already_connected)
- [`STATUS_GRAPHICS_STALE_MODESET`](#status_graphics_stale_modeset)
- [`STATUS_GRAPHICS_STALE_VIDPN_TOPOLOGY`](#status_graphics_stale_vidpn_topology)
- [`STATUS_GRAPHICS_START_DEFERRED`](#status_graphics_start_deferred)
- [`STATUS_GRAPHICS_TARGET_ALREADY_IN_SET`](#status_graphics_target_already_in_set)
- [`STATUS_GRAPHICS_TARGET_ID_MUST_BE_UNIQUE`](#status_graphics_target_id_must_be_unique)
- [`STATUS_GRAPHICS_TARGET_NOT_IN_TOPOLOGY`](#status_graphics_target_not_in_topology)
- [`STATUS_GRAPHICS_TOO_MANY_REFERENCES`](#status_graphics_too_many_references)
- [`STATUS_GRAPHICS_TOPOLOGY_CHANGES_NOT_ALLOWED`](#status_graphics_topology_changes_not_allowed)
- [`STATUS_GRAPHICS_TRY_AGAIN_LATER`](#status_graphics_try_again_later)
- [`STATUS_GRAPHICS_TRY_AGAIN_NOW`](#status_graphics_try_again_now)
- [`STATUS_GRAPHICS_UAB_NOT_SUPPORTED`](#status_graphics_uab_not_supported)
- [`STATUS_GRAPHICS_UNASSIGNED_MODESET_ALREADY_EXISTS`](#status_graphics_unassigned_modeset_already_exists)
- [`STATUS_GRAPHICS_UNKNOWN_CHILD_STATUS`](#status_graphics_unknown_child_status)
- [`STATUS_GRAPHICS_UNSWIZZLING_APERTURE_UNAVAILABLE`](#status_graphics_unswizzling_aperture_unavailable)
- [`STATUS_GRAPHICS_UNSWIZZLING_APERTURE_UNSUPPORTED`](#status_graphics_unswizzling_aperture_unsupported)
- [`STATUS_GRAPHICS_VIDEO_PRESENT_TARGETS_LESS_THAN_SOURCES`](#status_graphics_video_present_targets_less_than_sources)
- [`STATUS_GRAPHICS_VIDPN_MODALITY_NOT_SUPPORTED`](#status_graphics_vidpn_modality_not_supported)
- [`STATUS_GRAPHICS_VIDPN_SOURCE_IN_USE`](#status_graphics_vidpn_source_in_use)
- [`STATUS_GRAPHICS_VIDPN_TOPOLOGY_CURRENTLY_NOT_SUPPORTED`](#status_graphics_vidpn_topology_currently_not_supported)
- [`STATUS_GRAPHICS_VIDPN_TOPOLOGY_NOT_SUPPORTED`](#status_graphics_vidpn_topology_not_supported)
- [`STATUS_GRAPHICS_WINDOWDC_NOT_AVAILABLE`](#status_graphics_windowdc_not_available)
- [`STATUS_GRAPHICS_WINDOWLESS_PRESENT_DISABLED`](#status_graphics_windowless_present_disabled)
- [`STATUS_GRAPHICS_WRONG_ALLOCATION_DEVICE`](#status_graphics_wrong_allocation_device)
- [`STATUS_GROUP_EXISTS`](#status_group_exists)
- [`STATUS_GUARD_PAGE_VIOLATION`](#status_guard_page_violation)
- [`STATUS_GUIDS_EXHAUSTED`](#status_guids_exhausted)
- [`STATUS_GUID_SUBSTITUTION_MADE`](#status_guid_substitution_made)
- [`STATUS_HANDLES_CLOSED`](#status_handles_closed)
- [`STATUS_HANDLE_NOT_CLOSABLE`](#status_handle_not_closable)
- [`STATUS_HANDLE_NO_LONGER_VALID`](#status_handle_no_longer_valid)
- [`STATUS_HANDLE_REVOKED`](#status_handle_revoked)
- [`STATUS_HARDWARE_MEMORY_ERROR`](#status_hardware_memory_error)
- [`STATUS_HASH_NOT_PRESENT`](#status_hash_not_present)
- [`STATUS_HASH_NOT_SUPPORTED`](#status_hash_not_supported)
- [`STATUS_HDAUDIO_CONNECTION_LIST_NOT_SUPPORTED`](#status_hdaudio_connection_list_not_supported)
- [`STATUS_HDAUDIO_EMPTY_CONNECTION_LIST`](#status_hdaudio_empty_connection_list)
- [`STATUS_HDAUDIO_NO_LOGICAL_DEVICES_CREATED`](#status_hdaudio_no_logical_devices_created)
- [`STATUS_HDAUDIO_NULL_LINKED_LIST_ENTRY`](#status_hdaudio_null_linked_list_entry)
- [`STATUS_HEAP_CORRUPTION`](#status_heap_corruption)
- [`STATUS_HEURISTIC_DAMAGE_POSSIBLE`](#status_heuristic_damage_possible)
- [`STATUS_HIBERNATED`](#status_hibernated)
- [`STATUS_HIBERNATION_FAILURE`](#status_hibernation_failure)
- [`STATUS_HIVE_UNLOADED`](#status_hive_unloaded)
- [`STATUS_HMAC_NOT_SUPPORTED`](#status_hmac_not_supported)
- [`STATUS_HOPLIMIT_EXCEEDED`](#status_hoplimit_exceeded)
- [`STATUS_HOST_DOWN`](#status_host_down)
- [`STATUS_HOST_UNREACHABLE`](#status_host_unreachable)
- [`STATUS_HUNG_DISPLAY_DRIVER_THREAD`](#status_hung_display_driver_thread)
- [`STATUS_HV_ACCESS_DENIED`](#status_hv_access_denied)
- [`STATUS_HV_ACKNOWLEDGED`](#status_hv_acknowledged)
- [`STATUS_HV_CPUID_FEATURE_VALIDATION_ERROR`](#status_hv_cpuid_feature_validation_error)
- [`STATUS_HV_CPUID_XSAVE_FEATURE_VALIDATION_ERROR`](#status_hv_cpuid_xsave_feature_validation_error)
- [`STATUS_HV_FEATURE_UNAVAILABLE`](#status_hv_feature_unavailable)
- [`STATUS_HV_INACTIVE`](#status_hv_inactive)
- [`STATUS_HV_INSUFFICIENT_BUFFER`](#status_hv_insufficient_buffer)
- [`STATUS_HV_INSUFFICIENT_BUFFERS`](#status_hv_insufficient_buffers)
- [`STATUS_HV_INSUFFICIENT_DEVICE_DOMAINS`](#status_hv_insufficient_device_domains)
- [`STATUS_HV_INSUFFICIENT_MEMORY`](#status_hv_insufficient_memory)
- [`STATUS_HV_INVALID_ALIGNMENT`](#status_hv_invalid_alignment)
- [`STATUS_HV_INVALID_CONNECTION_ID`](#status_hv_invalid_connection_id)
- [`STATUS_HV_INVALID_CPU_GROUP_ID`](#status_hv_invalid_cpu_group_id)
- [`STATUS_HV_INVALID_CPU_GROUP_STATE`](#status_hv_invalid_cpu_group_state)
- [`STATUS_HV_INVALID_DEVICE_ID`](#status_hv_invalid_device_id)
- [`STATUS_HV_INVALID_DEVICE_STATE`](#status_hv_invalid_device_state)
- [`STATUS_HV_INVALID_HYPERCALL_CODE`](#status_hv_invalid_hypercall_code)
- [`STATUS_HV_INVALID_HYPERCALL_INPUT`](#status_hv_invalid_hypercall_input)
- [`STATUS_HV_INVALID_LP_INDEX`](#status_hv_invalid_lp_index)
- [`STATUS_HV_INVALID_PARAMETER`](#status_hv_invalid_parameter)
- [`STATUS_HV_INVALID_PARTITION_ID`](#status_hv_invalid_partition_id)
- [`STATUS_HV_INVALID_PARTITION_STATE`](#status_hv_invalid_partition_state)
- [`STATUS_HV_INVALID_PORT_ID`](#status_hv_invalid_port_id)
- [`STATUS_HV_INVALID_PROXIMITY_DOMAIN_INFO`](#status_hv_invalid_proximity_domain_info)
- [`STATUS_HV_INVALID_REGISTER_VALUE`](#status_hv_invalid_register_value)
- [`STATUS_HV_INVALID_SAVE_RESTORE_STATE`](#status_hv_invalid_save_restore_state)
- [`STATUS_HV_INVALID_SYNIC_STATE`](#status_hv_invalid_synic_state)
- [`STATUS_HV_INVALID_VP_INDEX`](#status_hv_invalid_vp_index)
- [`STATUS_HV_INVALID_VP_STATE`](#status_hv_invalid_vp_state)
- [`STATUS_HV_INVALID_VTL_STATE`](#status_hv_invalid_vtl_state)
- [`STATUS_HV_NOT_ACKNOWLEDGED`](#status_hv_not_acknowledged)
- [`STATUS_HV_NOT_ALLOWED_WITH_NESTED_VIRT_ACTIVE`](#status_hv_not_allowed_with_nested_virt_active)
- [`STATUS_HV_NOT_PRESENT`](#status_hv_not_present)
- [`STATUS_HV_NO_DATA`](#status_hv_no_data)
- [`STATUS_HV_NO_RESOURCES`](#status_hv_no_resources)
- [`STATUS_HV_NX_NOT_DETECTED`](#status_hv_nx_not_detected)
- [`STATUS_HV_OBJECT_IN_USE`](#status_hv_object_in_use)
- [`STATUS_HV_OPERATION_DENIED`](#status_hv_operation_denied)
- [`STATUS_HV_PAGE_REQUEST_INVALID`](#status_hv_page_request_invalid)
- [`STATUS_HV_PARTITION_TOO_DEEP`](#status_hv_partition_too_deep)
- [`STATUS_HV_PENDING_PAGE_REQUESTS`](#status_hv_pending_page_requests)
- [`STATUS_HV_PROCESSOR_STARTUP_TIMEOUT`](#status_hv_processor_startup_timeout)
- [`STATUS_HV_PROPERTY_VALUE_OUT_OF_RANGE`](#status_hv_property_value_out_of_range)
- [`STATUS_HV_SMX_ENABLED`](#status_hv_smx_enabled)
- [`STATUS_HV_UNKNOWN_PROPERTY`](#status_hv_unknown_property)
- [`STATUS_ILLEGAL_CHARACTER`](#status_illegal_character)
- [`STATUS_ILLEGAL_DLL_RELOCATION`](#status_illegal_dll_relocation)
- [`STATUS_ILLEGAL_ELEMENT_ADDRESS`](#status_illegal_element_address)
- [`STATUS_ILLEGAL_FLOAT_CONTEXT`](#status_illegal_float_context)
- [`STATUS_ILLEGAL_FUNCTION`](#status_illegal_function)
- [`STATUS_ILLEGAL_INSTRUCTION`](#status_illegal_instruction)
- [`STATUS_ILL_FORMED_PASSWORD`](#status_ill_formed_password)
- [`STATUS_ILL_FORMED_SERVICE_ENTRY`](#status_ill_formed_service_entry)
- [`STATUS_IMAGE_ALREADY_LOADED`](#status_image_already_loaded)
- [`STATUS_IMAGE_ALREADY_LOADED_AS_DLL`](#status_image_already_loaded_as_dll)
- [`STATUS_IMAGE_AT_DIFFERENT_BASE`](#status_image_at_different_base)
- [`STATUS_IMAGE_CERT_EXPIRED`](#status_image_cert_expired)
- [`STATUS_IMAGE_CERT_REVOKED`](#status_image_cert_revoked)
- [`STATUS_IMAGE_CHECKSUM_MISMATCH`](#status_image_checksum_mismatch)
- [`STATUS_IMAGE_MACHINE_TYPE_MISMATCH`](#status_image_machine_type_mismatch)
- [`STATUS_IMAGE_MACHINE_TYPE_MISMATCH_EXE`](#status_image_machine_type_mismatch_exe)
- [`STATUS_IMAGE_MP_UP_MISMATCH`](#status_image_mp_up_mismatch)
- [`STATUS_IMAGE_NOT_AT_BASE`](#status_image_not_at_base)
- [`STATUS_IMAGE_SUBSYSTEM_NOT_PRESENT`](#status_image_subsystem_not_present)
- [`STATUS_IMPLEMENTATION_LIMIT`](#status_implementation_limit)
- [`STATUS_INCOMPATIBLE_DRIVER_BLOCKED`](#status_incompatible_driver_blocked)
- [`STATUS_INCOMPATIBLE_FILE_MAP`](#status_incompatible_file_map)
- [`STATUS_INCOMPATIBLE_WITH_GLOBAL_SHORT_NAME_REGISTRY_SETTING`](#status_incompatible_with_global_short_name_registry_setting)
- [`STATUS_INCORRECT_ACCOUNT_TYPE`](#status_incorrect_account_type)
- [`STATUS_INDOUBT_TRANSACTIONS_EXIST`](#status_indoubt_transactions_exist)
- [`STATUS_INFO_LENGTH_MISMATCH`](#status_info_length_mismatch)
- [`STATUS_INSTANCE_NOT_AVAILABLE`](#status_instance_not_available)
- [`STATUS_INSTRUCTION_MISALIGNMENT`](#status_instruction_misalignment)
- [`STATUS_INSUFFICIENT_LOGON_INFO`](#status_insufficient_logon_info)
- [`STATUS_INSUFFICIENT_NVRAM_RESOURCES`](#status_insufficient_nvram_resources)
- [`STATUS_INSUFFICIENT_POWER`](#status_insufficient_power)
- [`STATUS_INSUFFICIENT_RESOURCES`](#status_insufficient_resources)
- [`STATUS_INSUFFICIENT_RESOURCE_FOR_SPECIFIED_SHARED_SECTION_SIZE`](#status_insufficient_resource_for_specified_shared_section_size)
- [`STATUS_INSUFF_SERVER_RESOURCES`](#status_insuff_server_resources)
- [`STATUS_INTEGER_DIVIDE_BY_ZERO`](#status_integer_divide_by_zero)
- [`STATUS_INTEGER_OVERFLOW`](#status_integer_overflow)
- [`STATUS_INTERMIXED_KERNEL_EA_OPERATION`](#status_intermixed_kernel_ea_operation)
- [`STATUS_INTERNAL_DB_CORRUPTION`](#status_internal_db_corruption)
- [`STATUS_INTERNAL_DB_ERROR`](#status_internal_db_error)
- [`STATUS_INTERNAL_ERROR`](#status_internal_error)
- [`STATUS_INTERRUPT_STILL_CONNECTED`](#status_interrupt_still_connected)
- [`STATUS_INTERRUPT_VECTOR_ALREADY_CONNECTED`](#status_interrupt_vector_already_connected)
- [`STATUS_INVALID_ACCOUNT_NAME`](#status_invalid_account_name)
- [`STATUS_INVALID_ACE_CONDITION`](#status_invalid_ace_condition)
- [`STATUS_INVALID_ACL`](#status_invalid_acl)
- [`STATUS_INVALID_ADDRESS`](#status_invalid_address)
- [`STATUS_INVALID_ADDRESS_COMPONENT`](#status_invalid_address_component)
- [`STATUS_INVALID_ADDRESS_WILDCARD`](#status_invalid_address_wildcard)
- [`STATUS_INVALID_BLOCK_LENGTH`](#status_invalid_block_length)
- [`STATUS_INVALID_BUFFER_SIZE`](#status_invalid_buffer_size)
- [`STATUS_INVALID_CAP`](#status_invalid_cap)
- [`STATUS_INVALID_CID`](#status_invalid_cid)
- [`STATUS_INVALID_COMPUTER_NAME`](#status_invalid_computer_name)
- [`STATUS_INVALID_CONNECTION`](#status_invalid_connection)
- [`STATUS_INVALID_CRUNTIME_PARAMETER`](#status_invalid_cruntime_parameter)
- [`STATUS_INVALID_DEVICE_OBJECT_PARAMETER`](#status_invalid_device_object_parameter)
- [`STATUS_INVALID_DEVICE_REQUEST`](#status_invalid_device_request)
- [`STATUS_INVALID_DEVICE_STATE`](#status_invalid_device_state)
- [`STATUS_INVALID_DISPOSITION`](#status_invalid_disposition)
- [`STATUS_INVALID_DOMAIN_ROLE`](#status_invalid_domain_role)
- [`STATUS_INVALID_DOMAIN_STATE`](#status_invalid_domain_state)
- [`STATUS_INVALID_EA_FLAG`](#status_invalid_ea_flag)
- [`STATUS_INVALID_EA_NAME`](#status_invalid_ea_name)
- [`STATUS_INVALID_EXCEPTION_HANDLER`](#status_invalid_exception_handler)
- [`STATUS_INVALID_FIELD_IN_PARAMETER_LIST`](#status_invalid_field_in_parameter_list)
- [`STATUS_INVALID_FILE_FOR_SECTION`](#status_invalid_file_for_section)
- [`STATUS_INVALID_GROUP_ATTRIBUTES`](#status_invalid_group_attributes)
- [`STATUS_INVALID_HANDLE`](#status_invalid_handle)
- [`STATUS_INVALID_HW_PROFILE`](#status_invalid_hw_profile)
- [`STATUS_INVALID_IDN_NORMALIZATION`](#status_invalid_idn_normalization)
- [`STATUS_INVALID_ID_AUTHORITY`](#status_invalid_id_authority)
- [`STATUS_INVALID_IMAGE_FORMAT`](#status_invalid_image_format)
- [`STATUS_INVALID_IMAGE_HASH`](#status_invalid_image_hash)
- [`STATUS_INVALID_IMAGE_LE_FORMAT`](#status_invalid_image_le_format)
- [`STATUS_INVALID_IMAGE_NE_FORMAT`](#status_invalid_image_ne_format)
- [`STATUS_INVALID_IMAGE_NOT_MZ`](#status_invalid_image_not_mz)
- [`STATUS_INVALID_IMAGE_PROTECT`](#status_invalid_image_protect)
- [`STATUS_INVALID_IMAGE_WIN_16`](#status_invalid_image_win_16)
- [`STATUS_INVALID_IMAGE_WIN_32`](#status_invalid_image_win_32)
- [`STATUS_INVALID_IMAGE_WIN_64`](#status_invalid_image_win_64)
- [`STATUS_INVALID_IMPORT_OF_NON_DLL`](#status_invalid_import_of_non_dll)
- [`STATUS_INVALID_INFO_CLASS`](#status_invalid_info_class)
- [`STATUS_INVALID_INITIATOR_TARGET_PATH`](#status_invalid_initiator_target_path)
- [`STATUS_INVALID_KERNEL_INFO_VERSION`](#status_invalid_kernel_info_version)
- [`STATUS_INVALID_LABEL`](#status_invalid_label)
- [`STATUS_INVALID_LDT_DESCRIPTOR`](#status_invalid_ldt_descriptor)
- [`STATUS_INVALID_LDT_OFFSET`](#status_invalid_ldt_offset)
- [`STATUS_INVALID_LDT_SIZE`](#status_invalid_ldt_size)
- [`STATUS_INVALID_LEVEL`](#status_invalid_level)
- [`STATUS_INVALID_LOCK_RANGE`](#status_invalid_lock_range)
- [`STATUS_INVALID_LOCK_SEQUENCE`](#status_invalid_lock_sequence)
- [`STATUS_INVALID_LOGON_HOURS`](#status_invalid_logon_hours)
- [`STATUS_INVALID_LOGON_TYPE`](#status_invalid_logon_type)
- [`STATUS_INVALID_MEMBER`](#status_invalid_member)
- [`STATUS_INVALID_MESSAGE`](#status_invalid_message)
- [`STATUS_INVALID_NETWORK_RESPONSE`](#status_invalid_network_response)
- [`STATUS_INVALID_OFFSET_ALIGNMENT`](#status_invalid_offset_alignment)
- [`STATUS_INVALID_OPLOCK_PROTOCOL`](#status_invalid_oplock_protocol)
- [`STATUS_INVALID_OWNER`](#status_invalid_owner)
- [`STATUS_INVALID_PACKAGE_SID_LENGTH`](#status_invalid_package_sid_length)
- [`STATUS_INVALID_PAGE_PROTECTION`](#status_invalid_page_protection)
- [`STATUS_INVALID_PARAMETER`](#status_invalid_parameter)
- [`STATUS_INVALID_PARAMETER_1`](#status_invalid_parameter_1)
- [`STATUS_INVALID_PARAMETER_10`](#status_invalid_parameter_10)
- [`STATUS_INVALID_PARAMETER_11`](#status_invalid_parameter_11)
- [`STATUS_INVALID_PARAMETER_12`](#status_invalid_parameter_12)
- [`STATUS_INVALID_PARAMETER_2`](#status_invalid_parameter_2)
- [`STATUS_INVALID_PARAMETER_3`](#status_invalid_parameter_3)
- [`STATUS_INVALID_PARAMETER_4`](#status_invalid_parameter_4)
- [`STATUS_INVALID_PARAMETER_5`](#status_invalid_parameter_5)
- [`STATUS_INVALID_PARAMETER_6`](#status_invalid_parameter_6)
- [`STATUS_INVALID_PARAMETER_7`](#status_invalid_parameter_7)
- [`STATUS_INVALID_PARAMETER_8`](#status_invalid_parameter_8)
- [`STATUS_INVALID_PARAMETER_9`](#status_invalid_parameter_9)
- [`STATUS_INVALID_PARAMETER_MIX`](#status_invalid_parameter_mix)
- [`STATUS_INVALID_PEP_INFO_VERSION`](#status_invalid_pep_info_version)
- [`STATUS_INVALID_PIPE_STATE`](#status_invalid_pipe_state)
- [`STATUS_INVALID_PLUGPLAY_DEVICE_PATH`](#status_invalid_plugplay_device_path)
- [`STATUS_INVALID_PORT_ATTRIBUTES`](#status_invalid_port_attributes)
- [`STATUS_INVALID_PORT_HANDLE`](#status_invalid_port_handle)
- [`STATUS_INVALID_PRIMARY_GROUP`](#status_invalid_primary_group)
- [`STATUS_INVALID_QUOTA_LOWER`](#status_invalid_quota_lower)
- [`STATUS_INVALID_READ_MODE`](#status_invalid_read_mode)
- [`STATUS_INVALID_RUNLEVEL_SETTING`](#status_invalid_runlevel_setting)
- [`STATUS_INVALID_SECURITY_DESCR`](#status_invalid_security_descr)
- [`STATUS_INVALID_SERVER_STATE`](#status_invalid_server_state)
- [`STATUS_INVALID_SESSION`](#status_invalid_session)
- [`STATUS_INVALID_SID`](#status_invalid_sid)
- [`STATUS_INVALID_SIGNATURE`](#status_invalid_signature)
- [`STATUS_INVALID_STATE_TRANSITION`](#status_invalid_state_transition)
- [`STATUS_INVALID_SUB_AUTHORITY`](#status_invalid_sub_authority)
- [`STATUS_INVALID_SYSTEM_SERVICE`](#status_invalid_system_service)
- [`STATUS_INVALID_TASK_INDEX`](#status_invalid_task_index)
- [`STATUS_INVALID_TASK_NAME`](#status_invalid_task_name)
- [`STATUS_INVALID_THREAD`](#status_invalid_thread)
- [`STATUS_INVALID_TOKEN`](#status_invalid_token)
- [`STATUS_INVALID_TRANSACTION`](#status_invalid_transaction)
- [`STATUS_INVALID_UNWIND_TARGET`](#status_invalid_unwind_target)
- [`STATUS_INVALID_USER_BUFFER`](#status_invalid_user_buffer)
- [`STATUS_INVALID_USER_PRINCIPAL_NAME`](#status_invalid_user_principal_name)
- [`STATUS_INVALID_VARIANT`](#status_invalid_variant)
- [`STATUS_INVALID_VIEW_SIZE`](#status_invalid_view_size)
- [`STATUS_INVALID_VOLUME_LABEL`](#status_invalid_volume_label)
- [`STATUS_INVALID_WEIGHT`](#status_invalid_weight)
- [`STATUS_INVALID_WORKSTATION`](#status_invalid_workstation)
- [`STATUS_IN_PAGE_ERROR`](#status_in_page_error)
- [`STATUS_IO_DEVICE_ERROR`](#status_io_device_error)
- [`STATUS_IO_OPERATION_TIMEOUT`](#status_io_operation_timeout)
- [`STATUS_IO_PREEMPTED`](#status_io_preempted)
- [`STATUS_IO_PRIVILEGE_FAILED`](#status_io_privilege_failed)
- [`STATUS_IO_REISSUE_AS_CACHED`](#status_io_reissue_as_cached)
- [`STATUS_IO_REPARSE_DATA_INVALID`](#status_io_reparse_data_invalid)
- [`STATUS_IO_REPARSE_TAG_INVALID`](#status_io_reparse_tag_invalid)
- [`STATUS_IO_REPARSE_TAG_MISMATCH`](#status_io_reparse_tag_mismatch)
- [`STATUS_IO_REPARSE_TAG_NOT_HANDLED`](#status_io_reparse_tag_not_handled)
- [`STATUS_IO_TIMEOUT`](#status_io_timeout)
- [`STATUS_IPSEC_AUTH_FIREWALL_DROP`](#status_ipsec_auth_firewall_drop)
- [`STATUS_IPSEC_BAD_SPI`](#status_ipsec_bad_spi)
- [`STATUS_IPSEC_CLEAR_TEXT_DROP`](#status_ipsec_clear_text_drop)
- [`STATUS_IPSEC_DOSP_BLOCK`](#status_ipsec_dosp_block)
- [`STATUS_IPSEC_DOSP_INVALID_PACKET`](#status_ipsec_dosp_invalid_packet)
- [`STATUS_IPSEC_DOSP_KEYMOD_NOT_ALLOWED`](#status_ipsec_dosp_keymod_not_allowed)
- [`STATUS_IPSEC_DOSP_MAX_ENTRIES`](#status_ipsec_dosp_max_entries)
- [`STATUS_IPSEC_DOSP_MAX_PER_IP_RATELIMIT_QUEUES`](#status_ipsec_dosp_max_per_ip_ratelimit_queues)
- [`STATUS_IPSEC_DOSP_RECEIVED_MULTICAST`](#status_ipsec_dosp_received_multicast)
- [`STATUS_IPSEC_DOSP_STATE_LOOKUP_FAILED`](#status_ipsec_dosp_state_lookup_failed)
- [`STATUS_IPSEC_INTEGRITY_CHECK_FAILED`](#status_ipsec_integrity_check_failed)
- [`STATUS_IPSEC_INVALID_PACKET`](#status_ipsec_invalid_packet)
- [`STATUS_IPSEC_QUEUE_OVERFLOW`](#status_ipsec_queue_overflow)
- [`STATUS_IPSEC_REPLAY_CHECK_FAILED`](#status_ipsec_replay_check_failed)
- [`STATUS_IPSEC_SA_LIFETIME_EXPIRED`](#status_ipsec_sa_lifetime_expired)
- [`STATUS_IPSEC_THROTTLE_DROP`](#status_ipsec_throttle_drop)
- [`STATUS_IPSEC_WRONG_SA`](#status_ipsec_wrong_sa)
- [`STATUS_IP_ADDRESS_CONFLICT1`](#status_ip_address_conflict1)
- [`STATUS_IP_ADDRESS_CONFLICT2`](#status_ip_address_conflict2)
- [`STATUS_ISSUING_CA_UNTRUSTED`](#status_issuing_ca_untrusted)
- [`STATUS_ISSUING_CA_UNTRUSTED_KDC`](#status_issuing_ca_untrusted_kdc)
- [`STATUS_JOB_NO_CONTAINER`](#status_job_no_container)
- [`STATUS_JOURNAL_DELETE_IN_PROGRESS`](#status_journal_delete_in_progress)
- [`STATUS_JOURNAL_ENTRY_DELETED`](#status_journal_entry_deleted)
- [`STATUS_JOURNAL_NOT_ACTIVE`](#status_journal_not_active)
- [`STATUS_KDC_CERT_EXPIRED`](#status_kdc_cert_expired)
- [`STATUS_KDC_CERT_REVOKED`](#status_kdc_cert_revoked)
- [`STATUS_KDC_INVALID_REQUEST`](#status_kdc_invalid_request)
- [`STATUS_KDC_UNABLE_TO_REFER`](#status_kdc_unable_to_refer)
- [`STATUS_KDC_UNKNOWN_ETYPE`](#status_kdc_unknown_etype)
- [`STATUS_KERNEL_APC`](#status_kernel_apc)
- [`STATUS_KEY_DELETED`](#status_key_deleted)
- [`STATUS_KEY_HAS_CHILDREN`](#status_key_has_children)
- [`STATUS_LAST_ADMIN`](#status_last_admin)
- [`STATUS_LICENSE_QUOTA_EXCEEDED`](#status_license_quota_exceeded)
- [`STATUS_LICENSE_VIOLATION`](#status_license_violation)
- [`STATUS_LINK_FAILED`](#status_link_failed)
- [`STATUS_LINK_TIMEOUT`](#status_link_timeout)
- [`STATUS_LM_CROSS_ENCRYPTION_REQUIRED`](#status_lm_cross_encryption_required)
- [`STATUS_LOCAL_DISCONNECT`](#status_local_disconnect)
- [`STATUS_LOCAL_USER_SESSION_KEY`](#status_local_user_session_key)
- [`STATUS_LOCK_NOT_GRANTED`](#status_lock_not_granted)
- [`STATUS_LOGIN_TIME_RESTRICTION`](#status_login_time_restriction)
- [`STATUS_LOGIN_WKSTA_RESTRICTION`](#status_login_wksta_restriction)
- [`STATUS_LOGON_FAILURE`](#status_logon_failure)
- [`STATUS_LOGON_NOT_GRANTED`](#status_logon_not_granted)
- [`STATUS_LOGON_SERVER_CONFLICT`](#status_logon_server_conflict)
- [`STATUS_LOGON_SESSION_COLLISION`](#status_logon_session_collision)
- [`STATUS_LOGON_SESSION_EXISTS`](#status_logon_session_exists)
- [`STATUS_LOGON_TYPE_NOT_GRANTED`](#status_logon_type_not_granted)
- [`STATUS_LOG_APPENDED_FLUSH_FAILED`](#status_log_appended_flush_failed)
- [`STATUS_LOG_ARCHIVE_IN_PROGRESS`](#status_log_archive_in_progress)
- [`STATUS_LOG_ARCHIVE_NOT_IN_PROGRESS`](#status_log_archive_not_in_progress)
- [`STATUS_LOG_BLOCKS_EXHAUSTED`](#status_log_blocks_exhausted)
- [`STATUS_LOG_BLOCK_INCOMPLETE`](#status_log_block_incomplete)
- [`STATUS_LOG_BLOCK_INVALID`](#status_log_block_invalid)
- [`STATUS_LOG_BLOCK_VERSION`](#status_log_block_version)
- [`STATUS_LOG_CANT_DELETE`](#status_log_cant_delete)
- [`STATUS_LOG_CLIENT_ALREADY_REGISTERED`](#status_log_client_already_registered)
- [`STATUS_LOG_CLIENT_NOT_REGISTERED`](#status_log_client_not_registered)
- [`STATUS_LOG_CONTAINER_LIMIT_EXCEEDED`](#status_log_container_limit_exceeded)
- [`STATUS_LOG_CONTAINER_OPEN_FAILED`](#status_log_container_open_failed)
- [`STATUS_LOG_CONTAINER_READ_FAILED`](#status_log_container_read_failed)
- [`STATUS_LOG_CONTAINER_STATE_INVALID`](#status_log_container_state_invalid)
- [`STATUS_LOG_CONTAINER_WRITE_FAILED`](#status_log_container_write_failed)
- [`STATUS_LOG_CORRUPTION_DETECTED`](#status_log_corruption_detected)
- [`STATUS_LOG_DEDICATED`](#status_log_dedicated)
- [`STATUS_LOG_EPHEMERAL`](#status_log_ephemeral)
- [`STATUS_LOG_FILE_FULL`](#status_log_file_full)
- [`STATUS_LOG_FULL`](#status_log_full)
- [`STATUS_LOG_FULL_HANDLER_IN_PROGRESS`](#status_log_full_handler_in_progress)
- [`STATUS_LOG_GROWTH_FAILED`](#status_log_growth_failed)
- [`STATUS_LOG_HARD_ERROR`](#status_log_hard_error)
- [`STATUS_LOG_INCONSISTENT_SECURITY`](#status_log_inconsistent_security)
- [`STATUS_LOG_INVALID_RANGE`](#status_log_invalid_range)
- [`STATUS_LOG_METADATA_CORRUPT`](#status_log_metadata_corrupt)
- [`STATUS_LOG_METADATA_FLUSH_FAILED`](#status_log_metadata_flush_failed)
- [`STATUS_LOG_METADATA_INCONSISTENT`](#status_log_metadata_inconsistent)
- [`STATUS_LOG_METADATA_INVALID`](#status_log_metadata_invalid)
- [`STATUS_LOG_MULTIPLEXED`](#status_log_multiplexed)
- [`STATUS_LOG_NOT_ENOUGH_CONTAINERS`](#status_log_not_enough_containers)
- [`STATUS_LOG_NO_RESTART`](#status_log_no_restart)
- [`STATUS_LOG_PINNED`](#status_log_pinned)
- [`STATUS_LOG_PINNED_ARCHIVE_TAIL`](#status_log_pinned_archive_tail)
- [`STATUS_LOG_PINNED_RESERVATION`](#status_log_pinned_reservation)
- [`STATUS_LOG_POLICY_ALREADY_INSTALLED`](#status_log_policy_already_installed)
- [`STATUS_LOG_POLICY_CONFLICT`](#status_log_policy_conflict)
- [`STATUS_LOG_POLICY_INVALID`](#status_log_policy_invalid)
- [`STATUS_LOG_POLICY_NOT_INSTALLED`](#status_log_policy_not_installed)
- [`STATUS_LOG_READ_CONTEXT_INVALID`](#status_log_read_context_invalid)
- [`STATUS_LOG_READ_MODE_INVALID`](#status_log_read_mode_invalid)
- [`STATUS_LOG_RECORDS_RESERVED_INVALID`](#status_log_records_reserved_invalid)
- [`STATUS_LOG_RECORD_NONEXISTENT`](#status_log_record_nonexistent)
- [`STATUS_LOG_RESERVATION_INVALID`](#status_log_reservation_invalid)
- [`STATUS_LOG_RESIZE_INVALID_SIZE`](#status_log_resize_invalid_size)
- [`STATUS_LOG_RESTART_INVALID`](#status_log_restart_invalid)
- [`STATUS_LOG_SECTOR_INVALID`](#status_log_sector_invalid)
- [`STATUS_LOG_SECTOR_PARITY_INVALID`](#status_log_sector_parity_invalid)
- [`STATUS_LOG_SECTOR_REMAPPED`](#status_log_sector_remapped)
- [`STATUS_LOG_SPACE_RESERVED_INVALID`](#status_log_space_reserved_invalid)
- [`STATUS_LOG_START_OF_LOG`](#status_log_start_of_log)
- [`STATUS_LOG_STATE_INVALID`](#status_log_state_invalid)
- [`STATUS_LOG_TAIL_INVALID`](#status_log_tail_invalid)
- [`STATUS_LONGJUMP`](#status_longjump)
- [`STATUS_LOST_WRITEBEHIND_DATA`](#status_lost_writebehind_data)
- [`STATUS_LOST_WRITEBEHIND_DATA_LOCAL_DISK_ERROR`](#status_lost_writebehind_data_local_disk_error)
- [`STATUS_LOST_WRITEBEHIND_DATA_NETWORK_DISCONNECTED`](#status_lost_writebehind_data_network_disconnected)
- [`STATUS_LOST_WRITEBEHIND_DATA_NETWORK_SERVER_ERROR`](#status_lost_writebehind_data_network_server_error)
- [`STATUS_LPC_HANDLE_COUNT_EXCEEDED`](#status_lpc_handle_count_exceeded)
- [`STATUS_LPC_INVALID_CONNECTION_USAGE`](#status_lpc_invalid_connection_usage)
- [`STATUS_LPC_RECEIVE_BUFFER_EXPECTED`](#status_lpc_receive_buffer_expected)
- [`STATUS_LPC_REPLY_LOST`](#status_lpc_reply_lost)
- [`STATUS_LPC_REQUESTS_NOT_ALLOWED`](#status_lpc_requests_not_allowed)
- [`STATUS_LUIDS_EXHAUSTED`](#status_luids_exhausted)
- [`STATUS_MAGAZINE_NOT_PRESENT`](#status_magazine_not_present)
- [`STATUS_MAPPED_ALIGNMENT`](#status_mapped_alignment)
- [`STATUS_MAPPED_FILE_SIZE_ZERO`](#status_mapped_file_size_zero)
- [`STATUS_MARKED_TO_DISALLOW_WRITES`](#status_marked_to_disallow_writes)
- [`STATUS_MARSHALL_OVERFLOW`](#status_marshall_overflow)
- [`STATUS_MAX_REFERRALS_EXCEEDED`](#status_max_referrals_exceeded)
- [`STATUS_MCA_EXCEPTION`](#status_mca_exception)
- [`STATUS_MCA_OCCURED`](#status_mca_occured)
- [`STATUS_MEDIA_CHANGED`](#status_media_changed)
- [`STATUS_MEDIA_CHECK`](#status_media_check)
- [`STATUS_MEDIA_WRITE_PROTECTED`](#status_media_write_protected)
- [`STATUS_MEMBERS_PRIMARY_GROUP`](#status_members_primary_group)
- [`STATUS_MEMBER_IN_ALIAS`](#status_member_in_alias)
- [`STATUS_MEMBER_IN_GROUP`](#status_member_in_group)
- [`STATUS_MEMBER_NOT_IN_ALIAS`](#status_member_not_in_alias)
- [`STATUS_MEMBER_NOT_IN_GROUP`](#status_member_not_in_group)
- [`STATUS_MEMORY_NOT_ALLOCATED`](#status_memory_not_allocated)
- [`STATUS_MESSAGE_LOST`](#status_message_lost)
- [`STATUS_MESSAGE_NOT_FOUND`](#status_message_not_found)
- [`STATUS_MESSAGE_RETRIEVED`](#status_message_retrieved)
- [`STATUS_MFT_TOO_FRAGMENTED`](#status_mft_too_fragmented)
- [`STATUS_MINIVERSION_INACCESSIBLE_FROM_SPECIFIED_TRANSACTION`](#status_miniversion_inaccessible_from_specified_transaction)
- [`STATUS_MISSING_SYSTEMFILE`](#status_missing_systemfile)
- [`STATUS_MONITOR_INVALID_DESCRIPTOR_CHECKSUM`](#status_monitor_invalid_descriptor_checksum)
- [`STATUS_MONITOR_INVALID_DETAILED_TIMING_BLOCK`](#status_monitor_invalid_detailed_timing_block)
- [`STATUS_MONITOR_INVALID_MANUFACTURE_DATE`](#status_monitor_invalid_manufacture_date)
- [`STATUS_MONITOR_INVALID_SERIAL_NUMBER_MONDSC_BLOCK`](#status_monitor_invalid_serial_number_mondsc_block)
- [`STATUS_MONITOR_INVALID_STANDARD_TIMING_BLOCK`](#status_monitor_invalid_standard_timing_block)
- [`STATUS_MONITOR_INVALID_USER_FRIENDLY_MONDSC_BLOCK`](#status_monitor_invalid_user_friendly_mondsc_block)
- [`STATUS_MONITOR_NO_DESCRIPTOR`](#status_monitor_no_descriptor)
- [`STATUS_MONITOR_NO_MORE_DESCRIPTOR_DATA`](#status_monitor_no_more_descriptor_data)
- [`STATUS_MONITOR_UNKNOWN_DESCRIPTOR_FORMAT`](#status_monitor_unknown_descriptor_format)
- [`STATUS_MONITOR_WMI_DATABLOCK_REGISTRATION_FAILED`](#status_monitor_wmi_datablock_registration_failed)
- [`STATUS_MORE_ENTRIES`](#status_more_entries)
- [`STATUS_MORE_PROCESSING_REQUIRED`](#status_more_processing_required)
- [`STATUS_MOUNT_POINT_NOT_RESOLVED`](#status_mount_point_not_resolved)
- [`STATUS_MP_PROCESSOR_MISMATCH`](#status_mp_processor_mismatch)
- [`STATUS_MUI_FILE_NOT_FOUND`](#status_mui_file_not_found)
- [`STATUS_MUI_FILE_NOT_LOADED`](#status_mui_file_not_loaded)
- [`STATUS_MUI_INVALID_FILE`](#status_mui_invalid_file)
- [`STATUS_MUI_INVALID_LOCALE_NAME`](#status_mui_invalid_locale_name)
- [`STATUS_MUI_INVALID_RC_CONFIG`](#status_mui_invalid_rc_config)
- [`STATUS_MUI_INVALID_ULTIMATEFALLBACK_NAME`](#status_mui_invalid_ultimatefallback_name)
- [`STATUS_MULTIPLE_FAULT_VIOLATION`](#status_multiple_fault_violation)
- [`STATUS_MUST_BE_KDC`](#status_must_be_kdc)
- [`STATUS_MUTANT_LIMIT_EXCEEDED`](#status_mutant_limit_exceeded)
- [`STATUS_MUTANT_NOT_OWNED`](#status_mutant_not_owned)
- [`STATUS_MUTUAL_AUTHENTICATION_FAILED`](#status_mutual_authentication_failed)
- [`STATUS_NAME_TOO_LONG`](#status_name_too_long)
- [`STATUS_NDIS_ADAPTER_NOT_FOUND`](#status_ndis_adapter_not_found)
- [`STATUS_NDIS_ADAPTER_NOT_READY`](#status_ndis_adapter_not_ready)
- [`STATUS_NDIS_ADAPTER_REMOVED`](#status_ndis_adapter_removed)
- [`STATUS_NDIS_ALREADY_MAPPED`](#status_ndis_already_mapped)
- [`STATUS_NDIS_BAD_CHARACTERISTICS`](#status_ndis_bad_characteristics)
- [`STATUS_NDIS_BAD_VERSION`](#status_ndis_bad_version)
- [`STATUS_NDIS_BUFFER_TOO_SHORT`](#status_ndis_buffer_too_short)
- [`STATUS_NDIS_CLOSING`](#status_ndis_closing)
- [`STATUS_NDIS_DEVICE_FAILED`](#status_ndis_device_failed)
- [`STATUS_NDIS_DOT11_AP_BAND_CURRENTLY_NOT_AVAILABLE`](#status_ndis_dot11_ap_band_currently_not_available)
- [`STATUS_NDIS_DOT11_AP_BAND_NOT_ALLOWED`](#status_ndis_dot11_ap_band_not_allowed)
- [`STATUS_NDIS_DOT11_AP_CHANNEL_CURRENTLY_NOT_AVAILABLE`](#status_ndis_dot11_ap_channel_currently_not_available)
- [`STATUS_NDIS_DOT11_AP_CHANNEL_NOT_ALLOWED`](#status_ndis_dot11_ap_channel_not_allowed)
- [`STATUS_NDIS_DOT11_AUTO_CONFIG_ENABLED`](#status_ndis_dot11_auto_config_enabled)
- [`STATUS_NDIS_DOT11_MEDIA_IN_USE`](#status_ndis_dot11_media_in_use)
- [`STATUS_NDIS_DOT11_POWER_STATE_INVALID`](#status_ndis_dot11_power_state_invalid)
- [`STATUS_NDIS_ERROR_READING_FILE`](#status_ndis_error_reading_file)
- [`STATUS_NDIS_FILE_NOT_FOUND`](#status_ndis_file_not_found)
- [`STATUS_NDIS_GROUP_ADDRESS_IN_USE`](#status_ndis_group_address_in_use)
- [`STATUS_NDIS_INDICATION_REQUIRED`](#status_ndis_indication_required)
- [`STATUS_NDIS_INTERFACE_NOT_FOUND`](#status_ndis_interface_not_found)
- [`STATUS_NDIS_INVALID_ADDRESS`](#status_ndis_invalid_address)
- [`STATUS_NDIS_INVALID_DATA`](#status_ndis_invalid_data)
- [`STATUS_NDIS_INVALID_DEVICE_REQUEST`](#status_ndis_invalid_device_request)
- [`STATUS_NDIS_INVALID_LENGTH`](#status_ndis_invalid_length)
- [`STATUS_NDIS_INVALID_OID`](#status_ndis_invalid_oid)
- [`STATUS_NDIS_INVALID_PACKET`](#status_ndis_invalid_packet)
- [`STATUS_NDIS_INVALID_PORT`](#status_ndis_invalid_port)
- [`STATUS_NDIS_INVALID_PORT_STATE`](#status_ndis_invalid_port_state)
- [`STATUS_NDIS_LOW_POWER_STATE`](#status_ndis_low_power_state)
- [`STATUS_NDIS_MEDIA_DISCONNECTED`](#status_ndis_media_disconnected)
- [`STATUS_NDIS_MULTICAST_EXISTS`](#status_ndis_multicast_exists)
- [`STATUS_NDIS_MULTICAST_FULL`](#status_ndis_multicast_full)
- [`STATUS_NDIS_MULTICAST_NOT_FOUND`](#status_ndis_multicast_not_found)
- [`STATUS_NDIS_NOT_SUPPORTED`](#status_ndis_not_supported)
- [`STATUS_NDIS_OFFLOAD_CONNECTION_REJECTED`](#status_ndis_offload_connection_rejected)
- [`STATUS_NDIS_OFFLOAD_PATH_REJECTED`](#status_ndis_offload_path_rejected)
- [`STATUS_NDIS_OFFLOAD_POLICY`](#status_ndis_offload_policy)
- [`STATUS_NDIS_OPEN_FAILED`](#status_ndis_open_failed)
- [`STATUS_NDIS_PAUSED`](#status_ndis_paused)
- [`STATUS_NDIS_PM_PROTOCOL_OFFLOAD_LIST_FULL`](#status_ndis_pm_protocol_offload_list_full)
- [`STATUS_NDIS_PM_WOL_PATTERN_LIST_FULL`](#status_ndis_pm_wol_pattern_list_full)
- [`STATUS_NDIS_REINIT_REQUIRED`](#status_ndis_reinit_required)
- [`STATUS_NDIS_REQUEST_ABORTED`](#status_ndis_request_aborted)
- [`STATUS_NDIS_RESET_IN_PROGRESS`](#status_ndis_reset_in_progress)
- [`STATUS_NDIS_RESOURCE_CONFLICT`](#status_ndis_resource_conflict)
- [`STATUS_NDIS_UNSUPPORTED_MEDIA`](#status_ndis_unsupported_media)
- [`STATUS_NDIS_UNSUPPORTED_REVISION`](#status_ndis_unsupported_revision)
- [`STATUS_ND_QUEUE_OVERFLOW`](#status_nd_queue_overflow)
- [`STATUS_NEEDS_REGISTRATION`](#status_needs_registration)
- [`STATUS_NEEDS_REMEDIATION`](#status_needs_remediation)
- [`STATUS_NETLOGON_NOT_STARTED`](#status_netlogon_not_started)
- [`STATUS_NETWORK_ACCESS_DENIED`](#status_network_access_denied)
- [`STATUS_NETWORK_ACCESS_DENIED_EDP`](#status_network_access_denied_edp)
- [`STATUS_NETWORK_BUSY`](#status_network_busy)
- [`STATUS_NETWORK_CREDENTIAL_CONFLICT`](#status_network_credential_conflict)
- [`STATUS_NETWORK_NAME_DELETED`](#status_network_name_deleted)
- [`STATUS_NETWORK_OPEN_RESTRICTION`](#status_network_open_restriction)
- [`STATUS_NETWORK_SESSION_EXPIRED`](#status_network_session_expired)
- [`STATUS_NETWORK_UNREACHABLE`](#status_network_unreachable)
- [`STATUS_NET_WRITE_FAULT`](#status_net_write_fault)
- [`STATUS_NOINTERFACE`](#status_nointerface)
- [`STATUS_NOLOGON_INTERDOMAIN_TRUST_ACCOUNT`](#status_nologon_interdomain_trust_account)
- [`STATUS_NOLOGON_SERVER_TRUST_ACCOUNT`](#status_nologon_server_trust_account)
- [`STATUS_NOLOGON_WORKSTATION_TRUST_ACCOUNT`](#status_nologon_workstation_trust_account)
- [`STATUS_NONCONTINUABLE_EXCEPTION`](#status_noncontinuable_exception)
- [`STATUS_NONEXISTENT_EA_ENTRY`](#status_nonexistent_ea_entry)
- [`STATUS_NONEXISTENT_SECTOR`](#status_nonexistent_sector)
- [`STATUS_NONE_MAPPED`](#status_none_mapped)
- [`STATUS_NOTHING_TO_TERMINATE`](#status_nothing_to_terminate)
- [`STATUS_NOTIFICATION_GUID_ALREADY_DEFINED`](#status_notification_guid_already_defined)
- [`STATUS_NOTIFY_CLEANUP`](#status_notify_cleanup)
- [`STATUS_NOTIFY_ENUM_DIR`](#status_notify_enum_dir)
- [`STATUS_NOT_ALLOWED_ON_SYSTEM_FILE`](#status_not_allowed_on_system_file)
- [`STATUS_NOT_ALL_ASSIGNED`](#status_not_all_assigned)
- [`STATUS_NOT_APPCONTAINER`](#status_not_appcontainer)
- [`STATUS_NOT_A_DIRECTORY`](#status_not_a_directory)
- [`STATUS_NOT_A_REPARSE_POINT`](#status_not_a_reparse_point)
- [`STATUS_NOT_CAPABLE`](#status_not_capable)
- [`STATUS_NOT_CLIENT_SESSION`](#status_not_client_session)
- [`STATUS_NOT_COMMITTED`](#status_not_committed)
- [`STATUS_NOT_EXPORT_FORMAT`](#status_not_export_format)
- [`STATUS_NOT_FOUND`](#status_not_found)
- [`STATUS_NOT_GUI_PROCESS`](#status_not_gui_process)
- [`STATUS_NOT_IMPLEMENTED`](#status_not_implemented)
- [`STATUS_NOT_LOCKED`](#status_not_locked)
- [`STATUS_NOT_LOGON_PROCESS`](#status_not_logon_process)
- [`STATUS_NOT_MAPPED_DATA`](#status_not_mapped_data)
- [`STATUS_NOT_MAPPED_VIEW`](#status_not_mapped_view)
- [`STATUS_NOT_READ_FROM_COPY`](#status_not_read_from_copy)
- [`STATUS_NOT_REDUNDANT_STORAGE`](#status_not_redundant_storage)
- [`STATUS_NOT_REGISTRY_FILE`](#status_not_registry_file)
- [`STATUS_NOT_SAFE_MODE_DRIVER`](#status_not_safe_mode_driver)
- [`STATUS_NOT_SAME_DEVICE`](#status_not_same_device)
- [`STATUS_NOT_SAME_OBJECT`](#status_not_same_object)
- [`STATUS_NOT_SERVER_SESSION`](#status_not_server_session)
- [`STATUS_NOT_SNAPSHOT_VOLUME`](#status_not_snapshot_volume)
- [`STATUS_NOT_SUPPORTED`](#status_not_supported)
- [`STATUS_NOT_SUPPORTED_IN_APPCONTAINER`](#status_not_supported_in_appcontainer)
- [`STATUS_NOT_SUPPORTED_ON_DAX`](#status_not_supported_on_dax)
- [`STATUS_NOT_SUPPORTED_ON_SBS`](#status_not_supported_on_sbs)
- [`STATUS_NOT_TINY_STREAM`](#status_not_tiny_stream)
- [`STATUS_NO_ACE_CONDITION`](#status_no_ace_condition)
- [`STATUS_NO_APPLICABLE_APP_LICENSES_FOUND`](#status_no_applicable_app_licenses_found)
- [`STATUS_NO_APPLICATION_PACKAGE`](#status_no_application_package)
- [`STATUS_NO_BROWSER_SERVERS_FOUND`](#status_no_browser_servers_found)
- [`STATUS_NO_CALLBACK_ACTIVE`](#status_no_callback_active)
- [`STATUS_NO_DATA_DETECTED`](#status_no_data_detected)
- [`STATUS_NO_EAS_ON_FILE`](#status_no_eas_on_file)
- [`STATUS_NO_EFS`](#status_no_efs)
- [`STATUS_NO_EVENT_PAIR`](#status_no_event_pair)
- [`STATUS_NO_GUID_TRANSLATION`](#status_no_guid_translation)
- [`STATUS_NO_IMPERSONATION_TOKEN`](#status_no_impersonation_token)
- [`STATUS_NO_INHERITANCE`](#status_no_inheritance)
- [`STATUS_NO_IP_ADDRESSES`](#status_no_ip_addresses)
- [`STATUS_NO_KERB_KEY`](#status_no_kerb_key)
- [`STATUS_NO_KEY`](#status_no_key)
- [`STATUS_NO_LDT`](#status_no_ldt)
- [`STATUS_NO_LINK_TRACKING_IN_TRANSACTION`](#status_no_link_tracking_in_transaction)
- [`STATUS_NO_LOGON_SERVERS`](#status_no_logon_servers)
- [`STATUS_NO_LOG_SPACE`](#status_no_log_space)
- [`STATUS_NO_MATCH`](#status_no_match)
- [`STATUS_NO_MEDIA`](#status_no_media)
- [`STATUS_NO_MEDIA_IN_DEVICE`](#status_no_media_in_device)
- [`STATUS_NO_MEMORY`](#status_no_memory)
- [`STATUS_NO_MORE_EAS`](#status_no_more_eas)
- [`STATUS_NO_MORE_ENTRIES`](#status_no_more_entries)
- [`STATUS_NO_MORE_FILES`](#status_no_more_files)
- [`STATUS_NO_MORE_MATCHES`](#status_no_more_matches)
- [`STATUS_NO_PAGEFILE`](#status_no_pagefile)
- [`STATUS_NO_PA_DATA`](#status_no_pa_data)
- [`STATUS_NO_QUOTAS_FOR_ACCOUNT`](#status_no_quotas_for_account)
- [`STATUS_NO_RANGES_PROCESSED`](#status_no_ranges_processed)
- [`STATUS_NO_RECOVERY_POLICY`](#status_no_recovery_policy)
- [`STATUS_NO_S4U_PROT_SUPPORT`](#status_no_s4u_prot_support)
- [`STATUS_NO_SAVEPOINT_WITH_OPEN_FILES`](#status_no_savepoint_with_open_files)
- [`STATUS_NO_SECRETS`](#status_no_secrets)
- [`STATUS_NO_SECURITY_CONTEXT`](#status_no_security_context)
- [`STATUS_NO_SECURITY_ON_OBJECT`](#status_no_security_on_object)
- [`STATUS_NO_SPOOL_SPACE`](#status_no_spool_space)
- [`STATUS_NO_SUCH_ALIAS`](#status_no_such_alias)
- [`STATUS_NO_SUCH_DEVICE`](#status_no_such_device)
- [`STATUS_NO_SUCH_DOMAIN`](#status_no_such_domain)
- [`STATUS_NO_SUCH_FILE`](#status_no_such_file)
- [`STATUS_NO_SUCH_GROUP`](#status_no_such_group)
- [`STATUS_NO_SUCH_LOGON_SESSION`](#status_no_such_logon_session)
- [`STATUS_NO_SUCH_MEMBER`](#status_no_such_member)
- [`STATUS_NO_SUCH_PACKAGE`](#status_no_such_package)
- [`STATUS_NO_SUCH_PRIVILEGE`](#status_no_such_privilege)
- [`STATUS_NO_SUCH_USER`](#status_no_such_user)
- [`STATUS_NO_TGT_REPLY`](#status_no_tgt_reply)
- [`STATUS_NO_TOKEN`](#status_no_token)
- [`STATUS_NO_TRACKING_SERVICE`](#status_no_tracking_service)
- [`STATUS_NO_TRUST_LSA_SECRET`](#status_no_trust_lsa_secret)
- [`STATUS_NO_TRUST_SAM_ACCOUNT`](#status_no_trust_sam_account)
- [`STATUS_NO_TXF_METADATA`](#status_no_txf_metadata)
- [`STATUS_NO_UNICODE_TRANSLATION`](#status_no_unicode_translation)
- [`STATUS_NO_USER_KEYS`](#status_no_user_keys)
- [`STATUS_NO_USER_SESSION_KEY`](#status_no_user_session_key)
- [`STATUS_NO_WORK_DONE`](#status_no_work_done)
- [`STATUS_NO_YIELD_PERFORMED`](#status_no_yield_performed)
- [`STATUS_NTLM_BLOCKED`](#status_ntlm_blocked)
- [`STATUS_NT_CROSS_ENCRYPTION_REQUIRED`](#status_nt_cross_encryption_required)
- [`STATUS_NULL_LM_PASSWORD`](#status_null_lm_password)
- [`STATUS_OBJECTID_EXISTS`](#status_objectid_exists)
- [`STATUS_OBJECTID_NOT_FOUND`](#status_objectid_not_found)
- [`STATUS_OBJECT_NAME_COLLISION`](#status_object_name_collision)
- [`STATUS_OBJECT_NAME_EXISTS`](#status_object_name_exists)
- [`STATUS_OBJECT_NAME_INVALID`](#status_object_name_invalid)
- [`STATUS_OBJECT_NAME_NOT_FOUND`](#status_object_name_not_found)
- [`STATUS_OBJECT_NOT_EXTERNALLY_BACKED`](#status_object_not_externally_backed)
- [`STATUS_OBJECT_NO_LONGER_EXISTS`](#status_object_no_longer_exists)
- [`STATUS_OBJECT_PATH_INVALID`](#status_object_path_invalid)
- [`STATUS_OBJECT_PATH_NOT_FOUND`](#status_object_path_not_found)
- [`STATUS_OBJECT_PATH_SYNTAX_BAD`](#status_object_path_syntax_bad)
- [`STATUS_OBJECT_TYPE_MISMATCH`](#status_object_type_mismatch)
- [`STATUS_OFFLOAD_READ_FILE_NOT_SUPPORTED`](#status_offload_read_file_not_supported)
- [`STATUS_OFFLOAD_READ_FLT_NOT_SUPPORTED`](#status_offload_read_flt_not_supported)
- [`STATUS_OFFLOAD_WRITE_FILE_NOT_SUPPORTED`](#status_offload_write_file_not_supported)
- [`STATUS_OFFLOAD_WRITE_FLT_NOT_SUPPORTED`](#status_offload_write_flt_not_supported)
- [`STATUS_ONLY_IF_CONNECTED`](#status_only_if_connected)
- [`STATUS_OPEN_FAILED`](#status_open_failed)
- [`STATUS_OPERATION_IN_PROGRESS`](#status_operation_in_progress)
- [`STATUS_OPERATION_NOT_SUPPORTED_IN_TRANSACTION`](#status_operation_not_supported_in_transaction)
- [`STATUS_OPLOCK_BREAK_IN_PROGRESS`](#status_oplock_break_in_progress)
- [`STATUS_OPLOCK_HANDLE_CLOSED`](#status_oplock_handle_closed)
- [`STATUS_OPLOCK_NOT_GRANTED`](#status_oplock_not_granted)
- [`STATUS_OPLOCK_SWITCHED_TO_NEW_HANDLE`](#status_oplock_switched_to_new_handle)
- [`STATUS_ORDINAL_NOT_FOUND`](#status_ordinal_not_found)
- [`STATUS_ORPHAN_NAME_EXHAUSTED`](#status_orphan_name_exhausted)
- [`STATUS_PACKAGE_NOT_AVAILABLE`](#status_package_not_available)
- [`STATUS_PACKAGE_UPDATING`](#status_package_updating)
- [`STATUS_PAGEFILE_CREATE_FAILED`](#status_pagefile_create_failed)
- [`STATUS_PAGEFILE_QUOTA`](#status_pagefile_quota)
- [`STATUS_PAGEFILE_QUOTA_EXCEEDED`](#status_pagefile_quota_exceeded)
- [`STATUS_PAGE_FAULT_COPY_ON_WRITE`](#status_page_fault_copy_on_write)
- [`STATUS_PAGE_FAULT_DEMAND_ZERO`](#status_page_fault_demand_zero)
- [`STATUS_PAGE_FAULT_GUARD_PAGE`](#status_page_fault_guard_page)
- [`STATUS_PAGE_FAULT_PAGING_FILE`](#status_page_fault_paging_file)
- [`STATUS_PAGE_FAULT_TRANSITION`](#status_page_fault_transition)
- [`STATUS_PARAMETER_QUOTA_EXCEEDED`](#status_parameter_quota_exceeded)
- [`STATUS_PARITY_ERROR`](#status_parity_error)
- [`STATUS_PARTIAL_COPY`](#status_partial_copy)
- [`STATUS_PARTITION_FAILURE`](#status_partition_failure)
- [`STATUS_PASSWORD_CHANGE_REQUIRED`](#status_password_change_required)
- [`STATUS_PASSWORD_EXPIRED`](#status_password_expired)
- [`STATUS_PASSWORD_MUST_CHANGE`](#status_password_must_change)
- [`STATUS_PASSWORD_RESTRICTION`](#status_password_restriction)
- [`STATUS_PATH_NOT_COVERED`](#status_path_not_covered)
- [`STATUS_PCP_AUTHENTICATION_FAILED`](#status_pcp_authentication_failed)
- [`STATUS_PCP_AUTHENTICATION_IGNORED`](#status_pcp_authentication_ignored)
- [`STATUS_PCP_BUFFER_TOO_SMALL`](#status_pcp_buffer_too_small)
- [`STATUS_PCP_DEVICE_NOT_FOUND`](#status_pcp_device_not_found)
- [`STATUS_PCP_DEVICE_NOT_READY`](#status_pcp_device_not_ready)
- [`STATUS_PCP_ERROR_MASK`](#status_pcp_error_mask)
- [`STATUS_PCP_FLAG_NOT_SUPPORTED`](#status_pcp_flag_not_supported)
- [`STATUS_PCP_INTERNAL_ERROR`](#status_pcp_internal_error)
- [`STATUS_PCP_INVALID_HANDLE`](#status_pcp_invalid_handle)
- [`STATUS_PCP_INVALID_PARAMETER`](#status_pcp_invalid_parameter)
- [`STATUS_PCP_NOT_SUPPORTED`](#status_pcp_not_supported)
- [`STATUS_PCP_POLICY_NOT_FOUND`](#status_pcp_policy_not_found)
- [`STATUS_PCP_PROFILE_NOT_FOUND`](#status_pcp_profile_not_found)
- [`STATUS_PCP_VALIDATION_FAILED`](#status_pcp_validation_failed)
- [`STATUS_PENDING`](#status_pending)
- [`STATUS_PER_USER_TRUST_QUOTA_EXCEEDED`](#status_per_user_trust_quota_exceeded)
- [`STATUS_PIPE_BROKEN`](#status_pipe_broken)
- [`STATUS_PIPE_BUSY`](#status_pipe_busy)
- [`STATUS_PIPE_CLOSING`](#status_pipe_closing)
- [`STATUS_PIPE_CONNECTED`](#status_pipe_connected)
- [`STATUS_PIPE_DISCONNECTED`](#status_pipe_disconnected)
- [`STATUS_PIPE_EMPTY`](#status_pipe_empty)
- [`STATUS_PIPE_LISTENING`](#status_pipe_listening)
- [`STATUS_PIPE_NOT_AVAILABLE`](#status_pipe_not_available)
- [`STATUS_PKINIT_CLIENT_FAILURE`](#status_pkinit_client_failure)
- [`STATUS_PKINIT_FAILURE`](#status_pkinit_failure)
- [`STATUS_PKINIT_NAME_MISMATCH`](#status_pkinit_name_mismatch)
- [`STATUS_PKU2U_CERT_FAILURE`](#status_pku2u_cert_failure)
- [`STATUS_PLATFORM_MANIFEST_BINARY_ID_NOT_FOUND`](#status_platform_manifest_binary_id_not_found)
- [`STATUS_PLATFORM_MANIFEST_CATALOG_NOT_AUTHORIZED`](#status_platform_manifest_catalog_not_authorized)
- [`STATUS_PLATFORM_MANIFEST_FILE_NOT_AUTHORIZED`](#status_platform_manifest_file_not_authorized)
- [`STATUS_PLATFORM_MANIFEST_INVALID`](#status_platform_manifest_invalid)
- [`STATUS_PLATFORM_MANIFEST_NOT_ACTIVE`](#status_platform_manifest_not_active)
- [`STATUS_PLATFORM_MANIFEST_NOT_AUTHORIZED`](#status_platform_manifest_not_authorized)
- [`STATUS_PLATFORM_MANIFEST_NOT_SIGNED`](#status_platform_manifest_not_signed)
- [`STATUS_PLUGPLAY_NO_DEVICE`](#status_plugplay_no_device)
- [`STATUS_PLUGPLAY_QUERY_VETOED`](#status_plugplay_query_vetoed)
- [`STATUS_PNP_BAD_MPS_TABLE`](#status_pnp_bad_mps_table)
- [`STATUS_PNP_DEVICE_CONFIGURATION_PENDING`](#status_pnp_device_configuration_pending)
- [`STATUS_PNP_DRIVER_CONFIGURATION_INCOMPLETE`](#status_pnp_driver_configuration_incomplete)
- [`STATUS_PNP_DRIVER_CONFIGURATION_NOT_FOUND`](#status_pnp_driver_configuration_not_found)
- [`STATUS_PNP_DRIVER_PACKAGE_NOT_FOUND`](#status_pnp_driver_package_not_found)
- [`STATUS_PNP_FUNCTION_DRIVER_REQUIRED`](#status_pnp_function_driver_required)
- [`STATUS_PNP_INVALID_ID`](#status_pnp_invalid_id)
- [`STATUS_PNP_IRQ_TRANSLATION_FAILED`](#status_pnp_irq_translation_failed)
- [`STATUS_PNP_NO_COMPAT_DRIVERS`](#status_pnp_no_compat_drivers)
- [`STATUS_PNP_REBOOT_REQUIRED`](#status_pnp_reboot_required)
- [`STATUS_PNP_RESTART_ENUMERATION`](#status_pnp_restart_enumeration)
- [`STATUS_PNP_TRANSLATION_FAILED`](#status_pnp_translation_failed)
- [`STATUS_POLICY_OBJECT_NOT_FOUND`](#status_policy_object_not_found)
- [`STATUS_POLICY_ONLY_IN_DS`](#status_policy_only_in_ds)
- [`STATUS_PORT_ALREADY_HAS_COMPLETION_LIST`](#status_port_already_has_completion_list)
- [`STATUS_PORT_ALREADY_SET`](#status_port_already_set)
- [`STATUS_PORT_CLOSED`](#status_port_closed)
- [`STATUS_PORT_CONNECTION_REFUSED`](#status_port_connection_refused)
- [`STATUS_PORT_DISCONNECTED`](#status_port_disconnected)
- [`STATUS_PORT_DO_NOT_DISTURB`](#status_port_do_not_disturb)
- [`STATUS_PORT_MESSAGE_TOO_LONG`](#status_port_message_too_long)
- [`STATUS_PORT_NOT_SET`](#status_port_not_set)
- [`STATUS_PORT_UNREACHABLE`](#status_port_unreachable)
- [`STATUS_POSSIBLE_DEADLOCK`](#status_possible_deadlock)
- [`STATUS_POWER_STATE_INVALID`](#status_power_state_invalid)
- [`STATUS_PREDEFINED_HANDLE`](#status_predefined_handle)
- [`STATUS_PRENT4_MACHINE_ACCOUNT`](#status_prent4_machine_account)
- [`STATUS_PRIMARY_TRANSPORT_CONNECT_FAILED`](#status_primary_transport_connect_failed)
- [`STATUS_PRINT_CANCELLED`](#status_print_cancelled)
- [`STATUS_PRINT_QUEUE_FULL`](#status_print_queue_full)
- [`STATUS_PRIVILEGED_INSTRUCTION`](#status_privileged_instruction)
- [`STATUS_PRIVILEGE_NOT_HELD`](#status_privilege_not_held)
- [`STATUS_PROACTIVE_SCAN_IN_PROGRESS`](#status_proactive_scan_in_progress)
- [`STATUS_PROCEDURE_NOT_FOUND`](#status_procedure_not_found)
- [`STATUS_PROCESS_CLONED`](#status_process_cloned)
- [`STATUS_PROCESS_IN_JOB`](#status_process_in_job)
- [`STATUS_PROCESS_IS_PROTECTED`](#status_process_is_protected)
- [`STATUS_PROCESS_IS_TERMINATING`](#status_process_is_terminating)
- [`STATUS_PROCESS_NOT_IN_JOB`](#status_process_not_in_job)
- [`STATUS_PROFILING_AT_LIMIT`](#status_profiling_at_limit)
- [`STATUS_PROFILING_NOT_STARTED`](#status_profiling_not_started)
- [`STATUS_PROFILING_NOT_STOPPED`](#status_profiling_not_stopped)
- [`STATUS_PROPSET_NOT_FOUND`](#status_propset_not_found)
- [`STATUS_PROTOCOL_NOT_SUPPORTED`](#status_protocol_not_supported)
- [`STATUS_PROTOCOL_UNREACHABLE`](#status_protocol_unreachable)
- [`STATUS_PTE_CHANGED`](#status_pte_changed)
- [`STATUS_PURGE_FAILED`](#status_purge_failed)
- [`STATUS_PWD_HISTORY_CONFLICT`](#status_pwd_history_conflict)
- [`STATUS_PWD_TOO_LONG`](#status_pwd_too_long)
- [`STATUS_PWD_TOO_RECENT`](#status_pwd_too_recent)
- [`STATUS_PWD_TOO_SHORT`](#status_pwd_too_short)
- [`STATUS_QUERY_STORAGE_ERROR`](#status_query_storage_error)
- [`STATUS_QUOTA_ACTIVITY`](#status_quota_activity)
- [`STATUS_QUOTA_EXCEEDED`](#status_quota_exceeded)
- [`STATUS_QUOTA_LIST_INCONSISTENT`](#status_quota_list_inconsistent)
- [`STATUS_QUOTA_NOT_ENABLED`](#status_quota_not_enabled)
- [`STATUS_RANGE_LIST_CONFLICT`](#status_range_list_conflict)
- [`STATUS_RANGE_NOT_FOUND`](#status_range_not_found)
- [`STATUS_RANGE_NOT_LOCKED`](#status_range_not_locked)
- [`STATUS_RDBSS_CONTINUE_OPERATION`](#status_rdbss_continue_operation)
- [`STATUS_RDBSS_POST_OPERATION`](#status_rdbss_post_operation)
- [`STATUS_RDBSS_RESTART_OPERATION`](#status_rdbss_restart_operation)
- [`STATUS_RDP_PROTOCOL_ERROR`](#status_rdp_protocol_error)
- [`STATUS_RECEIVE_EXPEDITED`](#status_receive_expedited)
- [`STATUS_RECEIVE_PARTIAL`](#status_receive_partial)
- [`STATUS_RECEIVE_PARTIAL_EXPEDITED`](#status_receive_partial_expedited)
- [`STATUS_RECOVERY_FAILURE`](#status_recovery_failure)
- [`STATUS_RECOVERY_NOT_NEEDED`](#status_recovery_not_needed)
- [`STATUS_RECURSIVE_DISPATCH`](#status_recursive_dispatch)
- [`STATUS_REDIRECTOR_HAS_OPEN_HANDLES`](#status_redirector_has_open_handles)
- [`STATUS_REDIRECTOR_NOT_STARTED`](#status_redirector_not_started)
- [`STATUS_REDIRECTOR_PAUSED`](#status_redirector_paused)
- [`STATUS_REDIRECTOR_STARTED`](#status_redirector_started)
- [`STATUS_REGISTRY_CORRUPT`](#status_registry_corrupt)
- [`STATUS_REGISTRY_HIVE_RECOVERED`](#status_registry_hive_recovered)
- [`STATUS_REGISTRY_IO_FAILED`](#status_registry_io_failed)
- [`STATUS_REGISTRY_QUOTA_LIMIT`](#status_registry_quota_limit)
- [`STATUS_REGISTRY_RECOVERED`](#status_registry_recovered)
- [`STATUS_REG_NAT_CONSUMPTION`](#status_reg_nat_consumption)
- [`STATUS_REINITIALIZATION_NEEDED`](#status_reinitialization_needed)
- [`STATUS_REMOTE_DISCONNECT`](#status_remote_disconnect)
- [`STATUS_REMOTE_FILE_VERSION_MISMATCH`](#status_remote_file_version_mismatch)
- [`STATUS_REMOTE_NOT_LISTENING`](#status_remote_not_listening)
- [`STATUS_REMOTE_RESOURCES`](#status_remote_resources)
- [`STATUS_REMOTE_SESSION_LIMIT`](#status_remote_session_limit)
- [`STATUS_REMOTE_STORAGE_MEDIA_ERROR`](#status_remote_storage_media_error)
- [`STATUS_REMOTE_STORAGE_NOT_ACTIVE`](#status_remote_storage_not_active)
- [`STATUS_REPAIR_NEEDED`](#status_repair_needed)
- [`STATUS_REPARSE`](#status_reparse)
- [`STATUS_REPARSE_ATTRIBUTE_CONFLICT`](#status_reparse_attribute_conflict)
- [`STATUS_REPARSE_GLOBAL`](#status_reparse_global)
- [`STATUS_REPARSE_OBJECT`](#status_reparse_object)
- [`STATUS_REPARSE_POINT_ENCOUNTERED`](#status_reparse_point_encountered)
- [`STATUS_REPARSE_POINT_NOT_RESOLVED`](#status_reparse_point_not_resolved)
- [`STATUS_REPLY_MESSAGE_MISMATCH`](#status_reply_message_mismatch)
- [`STATUS_REQUEST_ABORTED`](#status_request_aborted)
- [`STATUS_REQUEST_CANCELED`](#status_request_canceled)
- [`STATUS_REQUEST_NOT_ACCEPTED`](#status_request_not_accepted)
- [`STATUS_REQUEST_OUT_OF_SEQUENCE`](#status_request_out_of_sequence)
- [`STATUS_REQUEST_PAUSED`](#status_request_paused)
- [`STATUS_RESIDENT_FILE_NOT_SUPPORTED`](#status_resident_file_not_supported)
- [`STATUS_RESOURCEMANAGER_NOT_FOUND`](#status_resourcemanager_not_found)
- [`STATUS_RESOURCEMANAGER_READ_ONLY`](#status_resourcemanager_read_only)
- [`STATUS_RESOURCE_DATA_NOT_FOUND`](#status_resource_data_not_found)
- [`STATUS_RESOURCE_ENUM_USER_STOP`](#status_resource_enum_user_stop)
- [`STATUS_RESOURCE_IN_USE`](#status_resource_in_use)
- [`STATUS_RESOURCE_LANG_NOT_FOUND`](#status_resource_lang_not_found)
- [`STATUS_RESOURCE_NAME_NOT_FOUND`](#status_resource_name_not_found)
- [`STATUS_RESOURCE_NOT_OWNED`](#status_resource_not_owned)
- [`STATUS_RESOURCE_REQUIREMENTS_CHANGED`](#status_resource_requirements_changed)
- [`STATUS_RESOURCE_TYPE_NOT_FOUND`](#status_resource_type_not_found)
- [`STATUS_RESTART_BOOT_APPLICATION`](#status_restart_boot_application)
- [`STATUS_RESUME_HIBERNATION`](#status_resume_hibernation)
- [`STATUS_RETRY`](#status_retry)
- [`STATUS_REVISION_MISMATCH`](#status_revision_mismatch)
- [`STATUS_REVOCATION_OFFLINE_C`](#status_revocation_offline_c)
- [`STATUS_REVOCATION_OFFLINE_KDC`](#status_revocation_offline_kdc)
- [`STATUS_RING_NEWLY_EMPTY`](#status_ring_newly_empty)
- [`STATUS_RING_PREVIOUSLY_ABOVE_QUOTA`](#status_ring_previously_above_quota)
- [`STATUS_RING_PREVIOUSLY_EMPTY`](#status_ring_previously_empty)
- [`STATUS_RING_PREVIOUSLY_FULL`](#status_ring_previously_full)
- [`STATUS_RING_SIGNAL_OPPOSITE_ENDPOINT`](#status_ring_signal_opposite_endpoint)
- [`STATUS_RKF_ACTIVE_KEY`](#status_rkf_active_key)
- [`STATUS_RKF_BLOB_FULL`](#status_rkf_blob_full)
- [`STATUS_RKF_DUPLICATE_KEY`](#status_rkf_duplicate_key)
- [`STATUS_RKF_FILE_BLOCKED`](#status_rkf_file_blocked)
- [`STATUS_RKF_KEY_NOT_FOUND`](#status_rkf_key_not_found)
- [`STATUS_RKF_STORE_FULL`](#status_rkf_store_full)
- [`STATUS_RM_ALREADY_STARTED`](#status_rm_already_started)
- [`STATUS_RM_CANNOT_BE_FROZEN_FOR_SNAPSHOT`](#status_rm_cannot_be_frozen_for_snapshot)
- [`STATUS_RM_DISCONNECTED`](#status_rm_disconnected)
- [`STATUS_RM_METADATA_CORRUPT`](#status_rm_metadata_corrupt)
- [`STATUS_RM_NOT_ACTIVE`](#status_rm_not_active)
- [`STATUS_ROLLBACK_TIMER_EXPIRED`](#status_rollback_timer_expired)
- [`STATUS_RTPM_CONTEXT_COMPLETE`](#status_rtpm_context_complete)
- [`STATUS_RTPM_CONTEXT_CONTINUE`](#status_rtpm_context_continue)
- [`STATUS_RTPM_INVALID_CONTEXT`](#status_rtpm_invalid_context)
- [`STATUS_RTPM_NO_RESULT`](#status_rtpm_no_result)
- [`STATUS_RTPM_PCR_READ_INCOMPLETE`](#status_rtpm_pcr_read_incomplete)
- [`STATUS_RTPM_UNSUPPORTED_CMD`](#status_rtpm_unsupported_cmd)
- [`STATUS_RUNLEVEL_SWITCH_AGENT_TIMEOUT`](#status_runlevel_switch_agent_timeout)
- [`STATUS_RUNLEVEL_SWITCH_IN_PROGRESS`](#status_runlevel_switch_in_progress)
- [`STATUS_RUNLEVEL_SWITCH_TIMEOUT`](#status_runlevel_switch_timeout)
- [`STATUS_RXACT_COMMITTED`](#status_rxact_committed)
- [`STATUS_RXACT_COMMIT_FAILURE`](#status_rxact_commit_failure)
- [`STATUS_RXACT_COMMIT_NECESSARY`](#status_rxact_commit_necessary)
- [`STATUS_RXACT_INVALID_STATE`](#status_rxact_invalid_state)
- [`STATUS_RXACT_STATE_CREATED`](#status_rxact_state_created)
- [`STATUS_SAM_INIT_FAILURE`](#status_sam_init_failure)
- [`STATUS_SAM_NEED_BOOTKEY_FLOPPY`](#status_sam_need_bootkey_floppy)
- [`STATUS_SAM_NEED_BOOTKEY_PASSWORD`](#status_sam_need_bootkey_password)
- [`STATUS_SCRUB_DATA_DISABLED`](#status_scrub_data_disabled)
- [`STATUS_SECCORE_INVALID_COMMAND`](#status_seccore_invalid_command)
- [`STATUS_SECONDARY_IC_PROVIDER_NOT_REGISTERED`](#status_secondary_ic_provider_not_registered)
- [`STATUS_SECRET_TOO_LONG`](#status_secret_too_long)
- [`STATUS_SECTION_NOT_EXTENDED`](#status_section_not_extended)
- [`STATUS_SECTION_NOT_IMAGE`](#status_section_not_image)
- [`STATUS_SECTION_PROTECTION`](#status_section_protection)
- [`STATUS_SECTION_TOO_BIG`](#status_section_too_big)
- [`STATUS_SECUREBOOT_FILE_REPLACED`](#status_secureboot_file_replaced)
- [`STATUS_SECUREBOOT_INVALID_POLICY`](#status_secureboot_invalid_policy)
- [`STATUS_SECUREBOOT_NOT_BASE_POLICY`](#status_secureboot_not_base_policy)
- [`STATUS_SECUREBOOT_NOT_ENABLED`](#status_secureboot_not_enabled)
- [`STATUS_SECUREBOOT_NOT_SUPPLEMENTAL_POLICY`](#status_secureboot_not_supplemental_policy)
- [`STATUS_SECUREBOOT_PLATFORM_ID_MISMATCH`](#status_secureboot_platform_id_mismatch)
- [`STATUS_SECUREBOOT_POLICY_MISSING_ANTIROLLBACKVERSION`](#status_secureboot_policy_missing_antirollbackversion)
- [`STATUS_SECUREBOOT_POLICY_NOT_AUTHORIZED`](#status_secureboot_policy_not_authorized)
- [`STATUS_SECUREBOOT_POLICY_NOT_SIGNED`](#status_secureboot_policy_not_signed)
- [`STATUS_SECUREBOOT_POLICY_PUBLISHER_NOT_FOUND`](#status_secureboot_policy_publisher_not_found)
- [`STATUS_SECUREBOOT_POLICY_ROLLBACK_DETECTED`](#status_secureboot_policy_rollback_detected)
- [`STATUS_SECUREBOOT_POLICY_UNKNOWN`](#status_secureboot_policy_unknown)
- [`STATUS_SECUREBOOT_POLICY_UPGRADE_MISMATCH`](#status_secureboot_policy_upgrade_mismatch)
- [`STATUS_SECUREBOOT_POLICY_VIOLATION`](#status_secureboot_policy_violation)
- [`STATUS_SECUREBOOT_REQUIRED_POLICY_FILE_MISSING`](#status_secureboot_required_policy_file_missing)
- [`STATUS_SECUREBOOT_ROLLBACK_DETECTED`](#status_secureboot_rollback_detected)
- [`STATUS_SECURITY_STREAM_IS_INCONSISTENT`](#status_security_stream_is_inconsistent)
- [`STATUS_SEGMENT_NOTIFICATION`](#status_segment_notification)
- [`STATUS_SEMAPHORE_LIMIT_EXCEEDED`](#status_semaphore_limit_exceeded)
- [`STATUS_SERIAL_COUNTER_TIMEOUT`](#status_serial_counter_timeout)
- [`STATUS_SERIAL_MORE_WRITES`](#status_serial_more_writes)
- [`STATUS_SERIAL_NO_DEVICE_INITED`](#status_serial_no_device_inited)
- [`STATUS_SERVER_DISABLED`](#status_server_disabled)
- [`STATUS_SERVER_HAS_OPEN_HANDLES`](#status_server_has_open_handles)
- [`STATUS_SERVER_NOT_DISABLED`](#status_server_not_disabled)
- [`STATUS_SERVER_SHUTDOWN_IN_PROGRESS`](#status_server_shutdown_in_progress)
- [`STATUS_SERVER_SID_MISMATCH`](#status_server_sid_mismatch)
- [`STATUS_SERVER_UNAVAILABLE`](#status_server_unavailable)
- [`STATUS_SERVICES_FAILED_AUTOSTART`](#status_services_failed_autostart)
- [`STATUS_SERVICE_NOTIFICATION`](#status_service_notification)
- [`STATUS_SETMARK_DETECTED`](#status_setmark_detected)
- [`STATUS_SEVERITY_ERROR`](#status_severity_error)
- [`STATUS_SEVERITY_INFORMATIONAL`](#status_severity_informational)
- [`STATUS_SEVERITY_SUCCESS`](#status_severity_success)
- [`STATUS_SEVERITY_WARNING`](#status_severity_warning)
- [`STATUS_SHARED_IRQ_BUSY`](#status_shared_irq_busy)
- [`STATUS_SHARED_POLICY`](#status_shared_policy)
- [`STATUS_SHARE_UNAVAILABLE`](#status_share_unavailable)
- [`STATUS_SHARING_PAUSED`](#status_sharing_paused)
- [`STATUS_SHARING_VIOLATION`](#status_sharing_violation)
- [`STATUS_SHORT_NAMES_NOT_ENABLED_ON_VOLUME`](#status_short_names_not_enabled_on_volume)
- [`STATUS_SHUTDOWN_IN_PROGRESS`](#status_shutdown_in_progress)
- [`STATUS_SINGLE_STEP`](#status_single_step)
- [`STATUS_SMARTCARD_CARD_BLOCKED`](#status_smartcard_card_blocked)
- [`STATUS_SMARTCARD_CARD_NOT_AUTHENTICATED`](#status_smartcard_card_not_authenticated)
- [`STATUS_SMARTCARD_CERT_EXPIRED`](#status_smartcard_cert_expired)
- [`STATUS_SMARTCARD_CERT_REVOKED`](#status_smartcard_cert_revoked)
- [`STATUS_SMARTCARD_IO_ERROR`](#status_smartcard_io_error)
- [`STATUS_SMARTCARD_LOGON_REQUIRED`](#status_smartcard_logon_required)
- [`STATUS_SMARTCARD_NO_CARD`](#status_smartcard_no_card)
- [`STATUS_SMARTCARD_NO_CERTIFICATE`](#status_smartcard_no_certificate)
- [`STATUS_SMARTCARD_NO_KEYSET`](#status_smartcard_no_keyset)
- [`STATUS_SMARTCARD_NO_KEY_CONTAINER`](#status_smartcard_no_key_container)
- [`STATUS_SMARTCARD_SILENT_CONTEXT`](#status_smartcard_silent_context)
- [`STATUS_SMARTCARD_SUBSYSTEM_FAILURE`](#status_smartcard_subsystem_failure)
- [`STATUS_SMARTCARD_WRONG_PIN`](#status_smartcard_wrong_pin)
- [`STATUS_SMB_BAD_CLUSTER_DIALECT`](#status_smb_bad_cluster_dialect)
- [`STATUS_SMB_GUEST_LOGON_BLOCKED`](#status_smb_guest_logon_blocked)
- [`STATUS_SMB_NO_PREAUTH_INTEGRITY_HASH_OVERLAP`](#status_smb_no_preauth_integrity_hash_overlap)
- [`STATUS_SMI_PRIMITIVE_INSTALLER_FAILED`](#status_smi_primitive_installer_failed)
- [`STATUS_SOME_NOT_MAPPED`](#status_some_not_mapped)
- [`STATUS_SOURCE_ELEMENT_EMPTY`](#status_source_element_empty)
- [`STATUS_SPACES_ALLOCATION_SIZE_INVALID`](#status_spaces_allocation_size_invalid)
- [`STATUS_SPACES_COMPLETE`](#status_spaces_complete)
- [`STATUS_SPACES_CORRUPT_METADATA`](#status_spaces_corrupt_metadata)
- [`STATUS_SPACES_DRIVE_LOST_DATA`](#status_spaces_drive_lost_data)
- [`STATUS_SPACES_DRIVE_NOT_READY`](#status_spaces_drive_not_ready)
- [`STATUS_SPACES_DRIVE_OPERATIONAL_STATE_INVALID`](#status_spaces_drive_operational_state_invalid)
- [`STATUS_SPACES_DRIVE_REDUNDANCY_INVALID`](#status_spaces_drive_redundancy_invalid)
- [`STATUS_SPACES_DRIVE_SECTOR_SIZE_INVALID`](#status_spaces_drive_sector_size_invalid)
- [`STATUS_SPACES_DRIVE_SPLIT`](#status_spaces_drive_split)
- [`STATUS_SPACES_DRT_FULL`](#status_spaces_drt_full)
- [`STATUS_SPACES_ENCLOSURE_AWARE_INVALID`](#status_spaces_enclosure_aware_invalid)
- [`STATUS_SPACES_EXTENDED_ERROR`](#status_spaces_extended_error)
- [`STATUS_SPACES_FAULT_DOMAIN_TYPE_INVALID`](#status_spaces_fault_domain_type_invalid)
- [`STATUS_SPACES_INCONSISTENCY`](#status_spaces_inconsistency)
- [`STATUS_SPACES_INTERLEAVE_LENGTH_INVALID`](#status_spaces_interleave_length_invalid)
- [`STATUS_SPACES_LOG_NOT_READY`](#status_spaces_log_not_ready)
- [`STATUS_SPACES_MAP_REQUIRED`](#status_spaces_map_required)
- [`STATUS_SPACES_NOT_ENOUGH_DRIVES`](#status_spaces_not_enough_drives)
- [`STATUS_SPACES_NO_REDUNDANCY`](#status_spaces_no_redundancy)
- [`STATUS_SPACES_NUMBER_OF_COLUMNS_INVALID`](#status_spaces_number_of_columns_invalid)
- [`STATUS_SPACES_NUMBER_OF_DATA_COPIES_INVALID`](#status_spaces_number_of_data_copies_invalid)
- [`STATUS_SPACES_NUMBER_OF_GROUPS_INVALID`](#status_spaces_number_of_groups_invalid)
- [`STATUS_SPACES_PAUSE`](#status_spaces_pause)
- [`STATUS_SPACES_PROVISIONING_TYPE_INVALID`](#status_spaces_provisioning_type_invalid)
- [`STATUS_SPACES_REPAIRED`](#status_spaces_repaired)
- [`STATUS_SPACES_RESILIENCY_TYPE_INVALID`](#status_spaces_resiliency_type_invalid)
- [`STATUS_SPACES_UNSUPPORTED_VERSION`](#status_spaces_unsupported_version)
- [`STATUS_SPACES_UPDATE_COLUMN_STATE`](#status_spaces_update_column_state)
- [`STATUS_SPACES_WRITE_CACHE_SIZE_INVALID`](#status_spaces_write_cache_size_invalid)
- [`STATUS_SPARSE_NOT_ALLOWED_IN_TRANSACTION`](#status_sparse_not_allowed_in_transaction)
- [`STATUS_SPECIAL_ACCOUNT`](#status_special_account)
- [`STATUS_SPECIAL_GROUP`](#status_special_group)
- [`STATUS_SPECIAL_USER`](#status_special_user)
- [`STATUS_STACK_BUFFER_OVERRUN`](#status_stack_buffer_overrun)
- [`STATUS_STACK_OVERFLOW`](#status_stack_overflow)
- [`STATUS_STACK_OVERFLOW_READ`](#status_stack_overflow_read)
- [`STATUS_STOPPED_ON_SYMLINK`](#status_stopped_on_symlink)
- [`STATUS_STORAGE_LOST_DATA_PERSISTENCE`](#status_storage_lost_data_persistence)
- [`STATUS_STORAGE_TOPOLOGY_ID_MISMATCH`](#status_storage_topology_id_mismatch)
- [`STATUS_STOWED_EXCEPTION`](#status_stowed_exception)
- [`STATUS_STREAM_MINIVERSION_NOT_FOUND`](#status_stream_miniversion_not_found)
- [`STATUS_STREAM_MINIVERSION_NOT_VALID`](#status_stream_miniversion_not_valid)
- [`STATUS_STRONG_CRYPTO_NOT_SUPPORTED`](#status_strong_crypto_not_supported)
- [`STATUS_SUCCESS`](#status_success)
- [`STATUS_SUSPEND_COUNT_EXCEEDED`](#status_suspend_count_exceeded)
- [`STATUS_SVHDX_ERROR_NOT_AVAILABLE`](#status_svhdx_error_not_available)
- [`STATUS_SVHDX_ERROR_STORED`](#status_svhdx_error_stored)
- [`STATUS_SVHDX_NO_INITIATOR`](#status_svhdx_no_initiator)
- [`STATUS_SVHDX_RESERVATION_CONFLICT`](#status_svhdx_reservation_conflict)
- [`STATUS_SVHDX_UNIT_ATTENTION_AVAILABLE`](#status_svhdx_unit_attention_available)
- [`STATUS_SVHDX_UNIT_ATTENTION_CAPACITY_DATA_CHANGED`](#status_svhdx_unit_attention_capacity_data_changed)
- [`STATUS_SVHDX_UNIT_ATTENTION_OPERATING_DEFINITION_CHANGED`](#status_svhdx_unit_attention_operating_definition_changed)
- [`STATUS_SVHDX_UNIT_ATTENTION_REGISTRATIONS_PREEMPTED`](#status_svhdx_unit_attention_registrations_preempted)
- [`STATUS_SVHDX_UNIT_ATTENTION_RESERVATIONS_PREEMPTED`](#status_svhdx_unit_attention_reservations_preempted)
- [`STATUS_SVHDX_UNIT_ATTENTION_RESERVATIONS_RELEASED`](#status_svhdx_unit_attention_reservations_released)
- [`STATUS_SVHDX_VERSION_MISMATCH`](#status_svhdx_version_mismatch)
- [`STATUS_SVHDX_WRONG_FILE_TYPE`](#status_svhdx_wrong_file_type)
- [`STATUS_SXS_ACTIVATION_CONTEXT_DISABLED`](#status_sxs_activation_context_disabled)
- [`STATUS_SXS_ASSEMBLY_IS_NOT_A_DEPLOYMENT`](#status_sxs_assembly_is_not_a_deployment)
- [`STATUS_SXS_ASSEMBLY_MISSING`](#status_sxs_assembly_missing)
- [`STATUS_SXS_ASSEMBLY_NOT_FOUND`](#status_sxs_assembly_not_found)
- [`STATUS_SXS_CANT_GEN_ACTCTX`](#status_sxs_cant_gen_actctx)
- [`STATUS_SXS_COMPONENT_STORE_CORRUPT`](#status_sxs_component_store_corrupt)
- [`STATUS_SXS_CORRUPTION`](#status_sxs_corruption)
- [`STATUS_SXS_CORRUPT_ACTIVATION_STACK`](#status_sxs_corrupt_activation_stack)
- [`STATUS_SXS_EARLY_DEACTIVATION`](#status_sxs_early_deactivation)
- [`STATUS_SXS_FILE_HASH_MISMATCH`](#status_sxs_file_hash_mismatch)
- [`STATUS_SXS_FILE_HASH_MISSING`](#status_sxs_file_hash_missing)
- [`STATUS_SXS_FILE_NOT_PART_OF_ASSEMBLY`](#status_sxs_file_not_part_of_assembly)
- [`STATUS_SXS_IDENTITIES_DIFFERENT`](#status_sxs_identities_different)
- [`STATUS_SXS_IDENTITY_DUPLICATE_ATTRIBUTE`](#status_sxs_identity_duplicate_attribute)
- [`STATUS_SXS_IDENTITY_PARSE_ERROR`](#status_sxs_identity_parse_error)
- [`STATUS_SXS_INVALID_ACTCTXDATA_FORMAT`](#status_sxs_invalid_actctxdata_format)
- [`STATUS_SXS_INVALID_DEACTIVATION`](#status_sxs_invalid_deactivation)
- [`STATUS_SXS_INVALID_IDENTITY_ATTRIBUTE_NAME`](#status_sxs_invalid_identity_attribute_name)
- [`STATUS_SXS_INVALID_IDENTITY_ATTRIBUTE_VALUE`](#status_sxs_invalid_identity_attribute_value)
- [`STATUS_SXS_KEY_NOT_FOUND`](#status_sxs_key_not_found)
- [`STATUS_SXS_MANIFEST_FORMAT_ERROR`](#status_sxs_manifest_format_error)
- [`STATUS_SXS_MANIFEST_IDENTITY_SAME_BUT_CONTENTS_DIFFERENT`](#status_sxs_manifest_identity_same_but_contents_different)
- [`STATUS_SXS_MANIFEST_PARSE_ERROR`](#status_sxs_manifest_parse_error)
- [`STATUS_SXS_MANIFEST_TOO_BIG`](#status_sxs_manifest_too_big)
- [`STATUS_SXS_MULTIPLE_DEACTIVATION`](#status_sxs_multiple_deactivation)
- [`STATUS_SXS_PROCESS_DEFAULT_ALREADY_SET`](#status_sxs_process_default_already_set)
- [`STATUS_SXS_PROCESS_TERMINATION_REQUESTED`](#status_sxs_process_termination_requested)
- [`STATUS_SXS_RELEASE_ACTIVATION_CONTEXT`](#status_sxs_release_activation_context)
- [`STATUS_SXS_SECTION_NOT_FOUND`](#status_sxs_section_not_found)
- [`STATUS_SXS_SETTING_NOT_REGISTERED`](#status_sxs_setting_not_registered)
- [`STATUS_SXS_SYSTEM_DEFAULT_ACTIVATION_CONTEXT_EMPTY`](#status_sxs_system_default_activation_context_empty)
- [`STATUS_SXS_THREAD_QUERIES_DISABLED`](#status_sxs_thread_queries_disabled)
- [`STATUS_SXS_TRANSACTION_CLOSURE_INCOMPLETE`](#status_sxs_transaction_closure_incomplete)
- [`STATUS_SXS_VERSION_CONFLICT`](#status_sxs_version_conflict)
- [`STATUS_SXS_WRONG_SECTION_TYPE`](#status_sxs_wrong_section_type)
- [`STATUS_SYMLINK_CLASS_DISABLED`](#status_symlink_class_disabled)
- [`STATUS_SYNCHRONIZATION_REQUIRED`](#status_synchronization_required)
- [`STATUS_SYSTEM_DEVICE_NOT_FOUND`](#status_system_device_not_found)
- [`STATUS_SYSTEM_HIVE_TOO_LARGE`](#status_system_hive_too_large)
- [`STATUS_SYSTEM_IMAGE_BAD_SIGNATURE`](#status_system_image_bad_signature)
- [`STATUS_SYSTEM_INTEGRITY_INVALID_POLICY`](#status_system_integrity_invalid_policy)
- [`STATUS_SYSTEM_INTEGRITY_POLICY_NOT_SIGNED`](#status_system_integrity_policy_not_signed)
- [`STATUS_SYSTEM_INTEGRITY_POLICY_VIOLATION`](#status_system_integrity_policy_violation)
- [`STATUS_SYSTEM_INTEGRITY_ROLLBACK_DETECTED`](#status_system_integrity_rollback_detected)
- [`STATUS_SYSTEM_NEEDS_REMEDIATION`](#status_system_needs_remediation)
- [`STATUS_SYSTEM_POWERSTATE_COMPLEX_TRANSITION`](#status_system_powerstate_complex_transition)
- [`STATUS_SYSTEM_POWERSTATE_TRANSITION`](#status_system_powerstate_transition)
- [`STATUS_SYSTEM_PROCESS_TERMINATED`](#status_system_process_terminated)
- [`STATUS_SYSTEM_SHUTDOWN`](#status_system_shutdown)
- [`STATUS_THREADPOOL_FREE_LIBRARY_ON_COMPLETION_FAILED`](#status_threadpool_free_library_on_completion_failed)
- [`STATUS_THREADPOOL_HANDLE_EXCEPTION`](#status_threadpool_handle_exception)
- [`STATUS_THREADPOOL_RELEASED_DURING_OPERATION`](#status_threadpool_released_during_operation)
- [`STATUS_THREADPOOL_RELEASE_MUTEX_ON_COMPLETION_FAILED`](#status_threadpool_release_mutex_on_completion_failed)
- [`STATUS_THREADPOOL_RELEASE_SEMAPHORE_ON_COMPLETION_FAILED`](#status_threadpool_release_semaphore_on_completion_failed)
- [`STATUS_THREADPOOL_SET_EVENT_ON_COMPLETION_FAILED`](#status_threadpool_set_event_on_completion_failed)
- [`STATUS_THREAD_ALREADY_IN_SESSION`](#status_thread_already_in_session)
- [`STATUS_THREAD_ALREADY_IN_TASK`](#status_thread_already_in_task)
- [`STATUS_THREAD_IS_TERMINATING`](#status_thread_is_terminating)
- [`STATUS_THREAD_NOT_IN_PROCESS`](#status_thread_not_in_process)
- [`STATUS_THREAD_NOT_IN_SESSION`](#status_thread_not_in_session)
- [`STATUS_THREAD_WAS_SUSPENDED`](#status_thread_was_suspended)
- [`STATUS_TIMEOUT`](#status_timeout)
- [`STATUS_TIMER_NOT_CANCELED`](#status_timer_not_canceled)
- [`STATUS_TIMER_RESOLUTION_NOT_SET`](#status_timer_resolution_not_set)
- [`STATUS_TIMER_RESUME_IGNORED`](#status_timer_resume_ignored)
- [`STATUS_TIME_DIFFERENCE_AT_DC`](#status_time_difference_at_dc)
- [`STATUS_TM_IDENTITY_MISMATCH`](#status_tm_identity_mismatch)
- [`STATUS_TM_INITIALIZATION_FAILED`](#status_tm_initialization_failed)
- [`STATUS_TM_VOLATILE`](#status_tm_volatile)
- [`STATUS_TOKEN_ALREADY_IN_USE`](#status_token_already_in_use)
- [`STATUS_TOO_LATE`](#status_too_late)
- [`STATUS_TOO_MANY_ADDRESSES`](#status_too_many_addresses)
- [`STATUS_TOO_MANY_COMMANDS`](#status_too_many_commands)
- [`STATUS_TOO_MANY_CONTEXT_IDS`](#status_too_many_context_ids)
- [`STATUS_TOO_MANY_GUIDS_REQUESTED`](#status_too_many_guids_requested)
- [`STATUS_TOO_MANY_LINKS`](#status_too_many_links)
- [`STATUS_TOO_MANY_LUIDS_REQUESTED`](#status_too_many_luids_requested)
- [`STATUS_TOO_MANY_NAMES`](#status_too_many_names)
- [`STATUS_TOO_MANY_NODES`](#status_too_many_nodes)
- [`STATUS_TOO_MANY_OPENED_FILES`](#status_too_many_opened_files)
- [`STATUS_TOO_MANY_PAGING_FILES`](#status_too_many_paging_files)
- [`STATUS_TOO_MANY_PRINCIPALS`](#status_too_many_principals)
- [`STATUS_TOO_MANY_SECRETS`](#status_too_many_secrets)
- [`STATUS_TOO_MANY_SEGMENT_DESCRIPTORS`](#status_too_many_segment_descriptors)
- [`STATUS_TOO_MANY_SESSIONS`](#status_too_many_sessions)
- [`STATUS_TOO_MANY_SIDS`](#status_too_many_sids)
- [`STATUS_TOO_MANY_THREADS`](#status_too_many_threads)
- [`STATUS_TPM_ACCESS_DENIED`](#status_tpm_access_denied)
- [`STATUS_TPM_AREA_LOCKED`](#status_tpm_area_locked)
- [`STATUS_TPM_AUDITFAILURE`](#status_tpm_auditfailure)
- [`STATUS_TPM_AUDITFAIL_SUCCESSFUL`](#status_tpm_auditfail_successful)
- [`STATUS_TPM_AUDITFAIL_UNSUCCESSFUL`](#status_tpm_auditfail_unsuccessful)
- [`STATUS_TPM_AUTH2FAIL`](#status_tpm_auth2fail)
- [`STATUS_TPM_AUTHFAIL`](#status_tpm_authfail)
- [`STATUS_TPM_AUTH_CONFLICT`](#status_tpm_auth_conflict)
- [`STATUS_TPM_BADCONTEXT`](#status_tpm_badcontext)
- [`STATUS_TPM_BADINDEX`](#status_tpm_badindex)
- [`STATUS_TPM_BADTAG`](#status_tpm_badtag)
- [`STATUS_TPM_BAD_ATTRIBUTES`](#status_tpm_bad_attributes)
- [`STATUS_TPM_BAD_COUNTER`](#status_tpm_bad_counter)
- [`STATUS_TPM_BAD_DATASIZE`](#status_tpm_bad_datasize)
- [`STATUS_TPM_BAD_DELEGATE`](#status_tpm_bad_delegate)
- [`STATUS_TPM_BAD_HANDLE`](#status_tpm_bad_handle)
- [`STATUS_TPM_BAD_KEY_PROPERTY`](#status_tpm_bad_key_property)
- [`STATUS_TPM_BAD_LOCALITY`](#status_tpm_bad_locality)
- [`STATUS_TPM_BAD_MIGRATION`](#status_tpm_bad_migration)
- [`STATUS_TPM_BAD_MODE`](#status_tpm_bad_mode)
- [`STATUS_TPM_BAD_ORDINAL`](#status_tpm_bad_ordinal)
- [`STATUS_TPM_BAD_PARAMETER`](#status_tpm_bad_parameter)
- [`STATUS_TPM_BAD_PARAM_SIZE`](#status_tpm_bad_param_size)
- [`STATUS_TPM_BAD_PRESENCE`](#status_tpm_bad_presence)
- [`STATUS_TPM_BAD_SCHEME`](#status_tpm_bad_scheme)
- [`STATUS_TPM_BAD_SIGNATURE`](#status_tpm_bad_signature)
- [`STATUS_TPM_BAD_TYPE`](#status_tpm_bad_type)
- [`STATUS_TPM_BAD_VERSION`](#status_tpm_bad_version)
- [`STATUS_TPM_CLEAR_DISABLED`](#status_tpm_clear_disabled)
- [`STATUS_TPM_COMMAND_BLOCKED`](#status_tpm_command_blocked)
- [`STATUS_TPM_COMMAND_CANCELED`](#status_tpm_command_canceled)
- [`STATUS_TPM_CONTEXT_GAP`](#status_tpm_context_gap)
- [`STATUS_TPM_DAA_INPUT_DATA0`](#status_tpm_daa_input_data0)
- [`STATUS_TPM_DAA_INPUT_DATA1`](#status_tpm_daa_input_data1)
- [`STATUS_TPM_DAA_ISSUER_SETTINGS`](#status_tpm_daa_issuer_settings)
- [`STATUS_TPM_DAA_ISSUER_VALIDITY`](#status_tpm_daa_issuer_validity)
- [`STATUS_TPM_DAA_RESOURCES`](#status_tpm_daa_resources)
- [`STATUS_TPM_DAA_STAGE`](#status_tpm_daa_stage)
- [`STATUS_TPM_DAA_TPM_SETTINGS`](#status_tpm_daa_tpm_settings)
- [`STATUS_TPM_DAA_WRONG_W`](#status_tpm_daa_wrong_w)
- [`STATUS_TPM_DEACTIVATED`](#status_tpm_deactivated)
- [`STATUS_TPM_DECRYPT_ERROR`](#status_tpm_decrypt_error)
- [`STATUS_TPM_DEFEND_LOCK_RUNNING`](#status_tpm_defend_lock_running)
- [`STATUS_TPM_DELEGATE_ADMIN`](#status_tpm_delegate_admin)
- [`STATUS_TPM_DELEGATE_FAMILY`](#status_tpm_delegate_family)
- [`STATUS_TPM_DELEGATE_LOCK`](#status_tpm_delegate_lock)
- [`STATUS_TPM_DISABLED`](#status_tpm_disabled)
- [`STATUS_TPM_DISABLED_CMD`](#status_tpm_disabled_cmd)
- [`STATUS_TPM_DOING_SELFTEST`](#status_tpm_doing_selftest)
- [`STATUS_TPM_DUPLICATE_VHANDLE`](#status_tpm_duplicate_vhandle)
- [`STATUS_TPM_EMBEDDED_COMMAND_BLOCKED`](#status_tpm_embedded_command_blocked)
- [`STATUS_TPM_EMBEDDED_COMMAND_UNSUPPORTED`](#status_tpm_embedded_command_unsupported)
- [`STATUS_TPM_ENCRYPT_ERROR`](#status_tpm_encrypt_error)
- [`STATUS_TPM_ERROR_MASK`](#status_tpm_error_mask)
- [`STATUS_TPM_FAIL`](#status_tpm_fail)
- [`STATUS_TPM_FAILEDSELFTEST`](#status_tpm_failedselftest)
- [`STATUS_TPM_FAMILYCOUNT`](#status_tpm_familycount)
- [`STATUS_TPM_INAPPROPRIATE_ENC`](#status_tpm_inappropriate_enc)
- [`STATUS_TPM_INAPPROPRIATE_SIG`](#status_tpm_inappropriate_sig)
- [`STATUS_TPM_INSTALL_DISABLED`](#status_tpm_install_disabled)
- [`STATUS_TPM_INSUFFICIENT_BUFFER`](#status_tpm_insufficient_buffer)
- [`STATUS_TPM_INVALID_AUTHHANDLE`](#status_tpm_invalid_authhandle)
- [`STATUS_TPM_INVALID_FAMILY`](#status_tpm_invalid_family)
- [`STATUS_TPM_INVALID_HANDLE`](#status_tpm_invalid_handle)
- [`STATUS_TPM_INVALID_KEYHANDLE`](#status_tpm_invalid_keyhandle)
- [`STATUS_TPM_INVALID_KEYUSAGE`](#status_tpm_invalid_keyusage)
- [`STATUS_TPM_INVALID_PCR_INFO`](#status_tpm_invalid_pcr_info)
- [`STATUS_TPM_INVALID_POSTINIT`](#status_tpm_invalid_postinit)
- [`STATUS_TPM_INVALID_RESOURCE`](#status_tpm_invalid_resource)
- [`STATUS_TPM_INVALID_STRUCTURE`](#status_tpm_invalid_structure)
- [`STATUS_TPM_IOERROR`](#status_tpm_ioerror)
- [`STATUS_TPM_KEYNOTFOUND`](#status_tpm_keynotfound)
- [`STATUS_TPM_KEY_NOTSUPPORTED`](#status_tpm_key_notsupported)
- [`STATUS_TPM_KEY_OWNER_CONTROL`](#status_tpm_key_owner_control)
- [`STATUS_TPM_MAXNVWRITES`](#status_tpm_maxnvwrites)
- [`STATUS_TPM_MA_AUTHORITY`](#status_tpm_ma_authority)
- [`STATUS_TPM_MA_DESTINATION`](#status_tpm_ma_destination)
- [`STATUS_TPM_MA_SOURCE`](#status_tpm_ma_source)
- [`STATUS_TPM_MA_TICKET_SIGNATURE`](#status_tpm_ma_ticket_signature)
- [`STATUS_TPM_MIGRATEFAIL`](#status_tpm_migratefail)
- [`STATUS_TPM_NEEDS_SELFTEST`](#status_tpm_needs_selftest)
- [`STATUS_TPM_NOCONTEXTSPACE`](#status_tpm_nocontextspace)
- [`STATUS_TPM_NOOPERATOR`](#status_tpm_nooperator)
- [`STATUS_TPM_NOSPACE`](#status_tpm_nospace)
- [`STATUS_TPM_NOSRK`](#status_tpm_nosrk)
- [`STATUS_TPM_NOTFIPS`](#status_tpm_notfips)
- [`STATUS_TPM_NOTLOCAL`](#status_tpm_notlocal)
- [`STATUS_TPM_NOTRESETABLE`](#status_tpm_notresetable)
- [`STATUS_TPM_NOTSEALED_BLOB`](#status_tpm_notsealed_blob)
- [`STATUS_TPM_NOT_FOUND`](#status_tpm_not_found)
- [`STATUS_TPM_NOT_FULLWRITE`](#status_tpm_not_fullwrite)
- [`STATUS_TPM_NO_ENDORSEMENT`](#status_tpm_no_endorsement)
- [`STATUS_TPM_NO_NV_PERMISSION`](#status_tpm_no_nv_permission)
- [`STATUS_TPM_NO_WRAP_TRANSPORT`](#status_tpm_no_wrap_transport)
- [`STATUS_TPM_OWNER_CONTROL`](#status_tpm_owner_control)
- [`STATUS_TPM_OWNER_SET`](#status_tpm_owner_set)
- [`STATUS_TPM_PERMANENTEK`](#status_tpm_permanentek)
- [`STATUS_TPM_PER_NOWRITE`](#status_tpm_per_nowrite)
- [`STATUS_TPM_PPI_FUNCTION_UNSUPPORTED`](#status_tpm_ppi_function_unsupported)
- [`STATUS_TPM_READ_ONLY`](#status_tpm_read_only)
- [`STATUS_TPM_REQUIRES_SIGN`](#status_tpm_requires_sign)
- [`STATUS_TPM_RESOURCEMISSING`](#status_tpm_resourcemissing)
- [`STATUS_TPM_RESOURCES`](#status_tpm_resources)
- [`STATUS_TPM_RETRY`](#status_tpm_retry)
- [`STATUS_TPM_SHA_ERROR`](#status_tpm_sha_error)
- [`STATUS_TPM_SHA_THREAD`](#status_tpm_sha_thread)
- [`STATUS_TPM_SHORTRANDOM`](#status_tpm_shortrandom)
- [`STATUS_TPM_SIZE`](#status_tpm_size)
- [`STATUS_TPM_TOOMANYCONTEXTS`](#status_tpm_toomanycontexts)
- [`STATUS_TPM_TOO_MANY_CONTEXTS`](#status_tpm_too_many_contexts)
- [`STATUS_TPM_TRANSPORT_NOTEXCLUSIVE`](#status_tpm_transport_notexclusive)
- [`STATUS_TPM_WRITE_LOCKED`](#status_tpm_write_locked)
- [`STATUS_TPM_WRONGPCRVAL`](#status_tpm_wrongpcrval)
- [`STATUS_TPM_WRONG_ENTITYTYPE`](#status_tpm_wrong_entitytype)
- [`STATUS_TRANSACTED_MAPPING_UNSUPPORTED_REMOTE`](#status_transacted_mapping_unsupported_remote)
- [`STATUS_TRANSACTIONAL_CONFLICT`](#status_transactional_conflict)
- [`STATUS_TRANSACTIONAL_OPEN_NOT_ALLOWED`](#status_transactional_open_not_allowed)
- [`STATUS_TRANSACTIONMANAGER_IDENTITY_MISMATCH`](#status_transactionmanager_identity_mismatch)
- [`STATUS_TRANSACTIONMANAGER_NOT_FOUND`](#status_transactionmanager_not_found)
- [`STATUS_TRANSACTIONMANAGER_NOT_ONLINE`](#status_transactionmanager_not_online)
- [`STATUS_TRANSACTIONMANAGER_RECOVERY_NAME_COLLISION`](#status_transactionmanager_recovery_name_collision)
- [`STATUS_TRANSACTIONS_NOT_FROZEN`](#status_transactions_not_frozen)
- [`STATUS_TRANSACTIONS_UNSUPPORTED_REMOTE`](#status_transactions_unsupported_remote)
- [`STATUS_TRANSACTION_ABORTED`](#status_transaction_aborted)
- [`STATUS_TRANSACTION_ALREADY_ABORTED`](#status_transaction_already_aborted)
- [`STATUS_TRANSACTION_ALREADY_COMMITTED`](#status_transaction_already_committed)
- [`STATUS_TRANSACTION_FREEZE_IN_PROGRESS`](#status_transaction_freeze_in_progress)
- [`STATUS_TRANSACTION_INTEGRITY_VIOLATED`](#status_transaction_integrity_violated)
- [`STATUS_TRANSACTION_INVALID_ID`](#status_transaction_invalid_id)
- [`STATUS_TRANSACTION_INVALID_MARSHALL_BUFFER`](#status_transaction_invalid_marshall_buffer)
- [`STATUS_TRANSACTION_INVALID_TYPE`](#status_transaction_invalid_type)
- [`STATUS_TRANSACTION_MUST_WRITETHROUGH`](#status_transaction_must_writethrough)
- [`STATUS_TRANSACTION_NOT_ACTIVE`](#status_transaction_not_active)
- [`STATUS_TRANSACTION_NOT_ENLISTED`](#status_transaction_not_enlisted)
- [`STATUS_TRANSACTION_NOT_FOUND`](#status_transaction_not_found)
- [`STATUS_TRANSACTION_NOT_JOINED`](#status_transaction_not_joined)
- [`STATUS_TRANSACTION_NOT_REQUESTED`](#status_transaction_not_requested)
- [`STATUS_TRANSACTION_NOT_ROOT`](#status_transaction_not_root)
- [`STATUS_TRANSACTION_NO_MATCH`](#status_transaction_no_match)
- [`STATUS_TRANSACTION_NO_RELEASE`](#status_transaction_no_release)
- [`STATUS_TRANSACTION_NO_SUPERIOR`](#status_transaction_no_superior)
- [`STATUS_TRANSACTION_OBJECT_EXPIRED`](#status_transaction_object_expired)
- [`STATUS_TRANSACTION_PROPAGATION_FAILED`](#status_transaction_propagation_failed)
- [`STATUS_TRANSACTION_RECORD_TOO_LONG`](#status_transaction_record_too_long)
- [`STATUS_TRANSACTION_REQUEST_NOT_VALID`](#status_transaction_request_not_valid)
- [`STATUS_TRANSACTION_REQUIRED_PROMOTION`](#status_transaction_required_promotion)
- [`STATUS_TRANSACTION_RESPONDED`](#status_transaction_responded)
- [`STATUS_TRANSACTION_RESPONSE_NOT_ENLISTED`](#status_transaction_response_not_enlisted)
- [`STATUS_TRANSACTION_SCOPE_CALLBACKS_NOT_SET`](#status_transaction_scope_callbacks_not_set)
- [`STATUS_TRANSACTION_SUPERIOR_EXISTS`](#status_transaction_superior_exists)
- [`STATUS_TRANSACTION_TIMED_OUT`](#status_transaction_timed_out)
- [`STATUS_TRANSLATION_COMPLETE`](#status_translation_complete)
- [`STATUS_TRANSPORT_FULL`](#status_transport_full)
- [`STATUS_TRIM_READ_ZERO_NOT_SUPPORTED`](#status_trim_read_zero_not_supported)
- [`STATUS_TRUSTED_DOMAIN_FAILURE`](#status_trusted_domain_failure)
- [`STATUS_TRUSTED_RELATIONSHIP_FAILURE`](#status_trusted_relationship_failure)
- [`STATUS_TRUST_FAILURE`](#status_trust_failure)
- [`STATUS_TS_INCOMPATIBLE_SESSIONS`](#status_ts_incompatible_sessions)
- [`STATUS_TS_VIDEO_SUBSYSTEM_ERROR`](#status_ts_video_subsystem_error)
- [`STATUS_TXF_ATTRIBUTE_CORRUPT`](#status_txf_attribute_corrupt)
- [`STATUS_TXF_DIR_NOT_EMPTY`](#status_txf_dir_not_empty)
- [`STATUS_TXF_METADATA_ALREADY_PRESENT`](#status_txf_metadata_already_present)
- [`STATUS_UNABLE_TO_DECOMMIT_VM`](#status_unable_to_decommit_vm)
- [`STATUS_UNABLE_TO_DELETE_SECTION`](#status_unable_to_delete_section)
- [`STATUS_UNABLE_TO_FREE_VM`](#status_unable_to_free_vm)
- [`STATUS_UNABLE_TO_LOCK_MEDIA`](#status_unable_to_lock_media)
- [`STATUS_UNABLE_TO_UNLOAD_MEDIA`](#status_unable_to_unload_media)
- [`STATUS_UNDEFINED_CHARACTER`](#status_undefined_character)
- [`STATUS_UNDEFINED_SCOPE`](#status_undefined_scope)
- [`STATUS_UNEXPECTED_IO_ERROR`](#status_unexpected_io_error)
- [`STATUS_UNEXPECTED_MM_CREATE_ERR`](#status_unexpected_mm_create_err)
- [`STATUS_UNEXPECTED_MM_EXTEND_ERR`](#status_unexpected_mm_extend_err)
- [`STATUS_UNEXPECTED_MM_MAP_ERROR`](#status_unexpected_mm_map_error)
- [`STATUS_UNEXPECTED_NETWORK_ERROR`](#status_unexpected_network_error)
- [`STATUS_UNFINISHED_CONTEXT_DELETED`](#status_unfinished_context_deleted)
- [`STATUS_UNHANDLED_EXCEPTION`](#status_unhandled_exception)
- [`STATUS_UNKNOWN_REVISION`](#status_unknown_revision)
- [`STATUS_UNMAPPABLE_CHARACTER`](#status_unmappable_character)
- [`STATUS_UNRECOGNIZED_MEDIA`](#status_unrecognized_media)
- [`STATUS_UNRECOGNIZED_VOLUME`](#status_unrecognized_volume)
- [`STATUS_UNSUCCESSFUL`](#status_unsuccessful)
- [`STATUS_UNSUPPORTED_COMPRESSION`](#status_unsupported_compression)
- [`STATUS_UNSUPPORTED_PREAUTH`](#status_unsupported_preauth)
- [`STATUS_UNWIND`](#status_unwind)
- [`STATUS_UNWIND_CONSOLIDATE`](#status_unwind_consolidate)
- [`STATUS_USER2USER_REQUIRED`](#status_user2user_required)
- [`STATUS_USER_APC`](#status_user_apc)
- [`STATUS_USER_DELETE_TRUST_QUOTA_EXCEEDED`](#status_user_delete_trust_quota_exceeded)
- [`STATUS_USER_EXISTS`](#status_user_exists)
- [`STATUS_USER_MAPPED_FILE`](#status_user_mapped_file)
- [`STATUS_USER_SESSION_DELETED`](#status_user_session_deleted)
- [`STATUS_VALIDATE_CONTINUE`](#status_validate_continue)
- [`STATUS_VALID_CATALOG_HASH`](#status_valid_catalog_hash)
- [`STATUS_VALID_IMAGE_HASH`](#status_valid_image_hash)
- [`STATUS_VALID_STRONG_CODE_HASH`](#status_valid_strong_code_hash)
- [`STATUS_VARIABLE_NOT_FOUND`](#status_variable_not_found)
- [`STATUS_VDM_DISALLOWED`](#status_vdm_disallowed)
- [`STATUS_VDM_HARD_ERROR`](#status_vdm_hard_error)
- [`STATUS_VERIFIER_STOP`](#status_verifier_stop)
- [`STATUS_VERIFY_REQUIRED`](#status_verify_required)
- [`STATUS_VHDSET_BACKING_STORAGE_NOT_FOUND`](#status_vhdset_backing_storage_not_found)
- [`STATUS_VHD_ALREADY_AT_OR_BELOW_MINIMUM_VIRTUAL_SIZE`](#status_vhd_already_at_or_below_minimum_virtual_size)
- [`STATUS_VHD_BITMAP_MISMATCH`](#status_vhd_bitmap_mismatch)
- [`STATUS_VHD_BLOCK_ALLOCATION_FAILURE`](#status_vhd_block_allocation_failure)
- [`STATUS_VHD_BLOCK_ALLOCATION_TABLE_CORRUPT`](#status_vhd_block_allocation_table_corrupt)
- [`STATUS_VHD_CHANGE_TRACKING_DISABLED`](#status_vhd_change_tracking_disabled)
- [`STATUS_VHD_CHILD_PARENT_ID_MISMATCH`](#status_vhd_child_parent_id_mismatch)
- [`STATUS_VHD_CHILD_PARENT_SIZE_MISMATCH`](#status_vhd_child_parent_size_mismatch)
- [`STATUS_VHD_CHILD_PARENT_TIMESTAMP_MISMATCH`](#status_vhd_child_parent_timestamp_mismatch)
- [`STATUS_VHD_COULD_NOT_COMPUTE_MINIMUM_VIRTUAL_SIZE`](#status_vhd_could_not_compute_minimum_virtual_size)
- [`STATUS_VHD_DIFFERENCING_CHAIN_CYCLE_DETECTED`](#status_vhd_differencing_chain_cycle_detected)
- [`STATUS_VHD_DIFFERENCING_CHAIN_ERROR_IN_PARENT`](#status_vhd_differencing_chain_error_in_parent)
- [`STATUS_VHD_DRIVE_FOOTER_CHECKSUM_MISMATCH`](#status_vhd_drive_footer_checksum_mismatch)
- [`STATUS_VHD_DRIVE_FOOTER_CORRUPT`](#status_vhd_drive_footer_corrupt)
- [`STATUS_VHD_DRIVE_FOOTER_MISSING`](#status_vhd_drive_footer_missing)
- [`STATUS_VHD_FORMAT_UNKNOWN`](#status_vhd_format_unknown)
- [`STATUS_VHD_FORMAT_UNSUPPORTED_VERSION`](#status_vhd_format_unsupported_version)
- [`STATUS_VHD_INVALID_BLOCK_SIZE`](#status_vhd_invalid_block_size)
- [`STATUS_VHD_INVALID_CHANGE_TRACKING_ID`](#status_vhd_invalid_change_tracking_id)
- [`STATUS_VHD_INVALID_FILE_SIZE`](#status_vhd_invalid_file_size)
- [`STATUS_VHD_INVALID_SIZE`](#status_vhd_invalid_size)
- [`STATUS_VHD_INVALID_STATE`](#status_vhd_invalid_state)
- [`STATUS_VHD_INVALID_TYPE`](#status_vhd_invalid_type)
- [`STATUS_VHD_METADATA_FULL`](#status_vhd_metadata_full)
- [`STATUS_VHD_METADATA_READ_FAILURE`](#status_vhd_metadata_read_failure)
- [`STATUS_VHD_METADATA_WRITE_FAILURE`](#status_vhd_metadata_write_failure)
- [`STATUS_VHD_MISSING_CHANGE_TRACKING_INFORMATION`](#status_vhd_missing_change_tracking_information)
- [`STATUS_VHD_PARENT_VHD_ACCESS_DENIED`](#status_vhd_parent_vhd_access_denied)
- [`STATUS_VHD_PARENT_VHD_NOT_FOUND`](#status_vhd_parent_vhd_not_found)
- [`STATUS_VHD_RESIZE_WOULD_TRUNCATE_DATA`](#status_vhd_resize_would_truncate_data)
- [`STATUS_VHD_SHARED`](#status_vhd_shared)
- [`STATUS_VHD_SPARSE_HEADER_CHECKSUM_MISMATCH`](#status_vhd_sparse_header_checksum_mismatch)
- [`STATUS_VHD_SPARSE_HEADER_CORRUPT`](#status_vhd_sparse_header_corrupt)
- [`STATUS_VHD_SPARSE_HEADER_UNSUPPORTED_VERSION`](#status_vhd_sparse_header_unsupported_version)
- [`STATUS_VIDEO_DRIVER_DEBUG_REPORT_REQUEST`](#status_video_driver_debug_report_request)
- [`STATUS_VIDEO_HUNG_DISPLAY_DRIVER_THREAD`](#status_video_hung_display_driver_thread)
- [`STATUS_VIDEO_HUNG_DISPLAY_DRIVER_THREAD_RECOVERED`](#status_video_hung_display_driver_thread_recovered)
- [`STATUS_VID_CHILD_GPA_PAGE_SET_CORRUPTED`](#status_vid_child_gpa_page_set_corrupted)
- [`STATUS_VID_DUPLICATE_HANDLER`](#status_vid_duplicate_handler)
- [`STATUS_VID_EXCEEDED_KM_CONTEXT_COUNT_LIMIT`](#status_vid_exceeded_km_context_count_limit)
- [`STATUS_VID_EXCEEDED_MBP_ENTRY_MAP_LIMIT`](#status_vid_exceeded_mbp_entry_map_limit)
- [`STATUS_VID_HANDLER_NOT_PRESENT`](#status_vid_handler_not_present)
- [`STATUS_VID_INVALID_CHILD_GPA_PAGE_SET`](#status_vid_invalid_child_gpa_page_set)
- [`STATUS_VID_INVALID_GPA_RANGE_HANDLE`](#status_vid_invalid_gpa_range_handle)
- [`STATUS_VID_INVALID_MEMORY_BLOCK_HANDLE`](#status_vid_invalid_memory_block_handle)
- [`STATUS_VID_INVALID_MESSAGE_QUEUE_HANDLE`](#status_vid_invalid_message_queue_handle)
- [`STATUS_VID_INVALID_NUMA_NODE_INDEX`](#status_vid_invalid_numa_node_index)
- [`STATUS_VID_INVALID_NUMA_SETTINGS`](#status_vid_invalid_numa_settings)
- [`STATUS_VID_INVALID_OBJECT_NAME`](#status_vid_invalid_object_name)
- [`STATUS_VID_INVALID_PPM_HANDLE`](#status_vid_invalid_ppm_handle)
- [`STATUS_VID_INVALID_PROCESSOR_STATE`](#status_vid_invalid_processor_state)
- [`STATUS_VID_KM_INTERFACE_ALREADY_INITIALIZED`](#status_vid_km_interface_already_initialized)
- [`STATUS_VID_MBPS_ARE_LOCKED`](#status_vid_mbps_are_locked)
- [`STATUS_VID_MBP_ALREADY_LOCKED_USING_RESERVED_PAGE`](#status_vid_mbp_already_locked_using_reserved_page)
- [`STATUS_VID_MBP_COUNT_EXCEEDED_LIMIT`](#status_vid_mbp_count_exceeded_limit)
- [`STATUS_VID_MB_PROPERTY_ALREADY_SET_RESET`](#status_vid_mb_property_already_set_reset)
- [`STATUS_VID_MB_STILL_REFERENCED`](#status_vid_mb_still_referenced)
- [`STATUS_VID_MEMORY_BLOCK_LOCK_COUNT_EXCEEDED`](#status_vid_memory_block_lock_count_exceeded)
- [`STATUS_VID_MESSAGE_QUEUE_ALREADY_EXISTS`](#status_vid_message_queue_already_exists)
- [`STATUS_VID_MESSAGE_QUEUE_CLOSED`](#status_vid_message_queue_closed)
- [`STATUS_VID_MESSAGE_QUEUE_NAME_TOO_LONG`](#status_vid_message_queue_name_too_long)
- [`STATUS_VID_MMIO_RANGE_DESTROYED`](#status_vid_mmio_range_destroyed)
- [`STATUS_VID_NOTIFICATION_QUEUE_ALREADY_ASSOCIATED`](#status_vid_notification_queue_already_associated)
- [`STATUS_VID_NO_MEMORY_BLOCK_NOTIFICATION_QUEUE`](#status_vid_no_memory_block_notification_queue)
- [`STATUS_VID_PAGE_RANGE_OVERFLOW`](#status_vid_page_range_overflow)
- [`STATUS_VID_PARTITION_ALREADY_EXISTS`](#status_vid_partition_already_exists)
- [`STATUS_VID_PARTITION_DOES_NOT_EXIST`](#status_vid_partition_does_not_exist)
- [`STATUS_VID_PARTITION_NAME_NOT_FOUND`](#status_vid_partition_name_not_found)
- [`STATUS_VID_PARTITION_NAME_TOO_LONG`](#status_vid_partition_name_too_long)
- [`STATUS_VID_QUEUE_FULL`](#status_vid_queue_full)
- [`STATUS_VID_REMOTE_NODE_PARENT_GPA_PAGES_USED`](#status_vid_remote_node_parent_gpa_pages_used)
- [`STATUS_VID_RESERVE_PAGE_SET_IS_BEING_USED`](#status_vid_reserve_page_set_is_being_used)
- [`STATUS_VID_RESERVE_PAGE_SET_TOO_SMALL`](#status_vid_reserve_page_set_too_small)
- [`STATUS_VID_SAVED_STATE_CORRUPT`](#status_vid_saved_state_corrupt)
- [`STATUS_VID_SAVED_STATE_INCOMPATIBLE`](#status_vid_saved_state_incompatible)
- [`STATUS_VID_SAVED_STATE_UNRECOGNIZED_ITEM`](#status_vid_saved_state_unrecognized_item)
- [`STATUS_VID_STOP_PENDING`](#status_vid_stop_pending)
- [`STATUS_VID_TOO_MANY_HANDLERS`](#status_vid_too_many_handlers)
- [`STATUS_VID_VIRTUAL_PROCESSOR_LIMIT_EXCEEDED`](#status_vid_virtual_processor_limit_exceeded)
- [`STATUS_VID_VTL_ACCESS_DENIED`](#status_vid_vtl_access_denied)
- [`STATUS_VIRTDISK_DISK_ALREADY_OWNED`](#status_virtdisk_disk_already_owned)
- [`STATUS_VIRTDISK_DISK_ONLINE_AND_WRITABLE`](#status_virtdisk_disk_online_and_writable)
- [`STATUS_VIRTDISK_NOT_VIRTUAL_DISK`](#status_virtdisk_not_virtual_disk)
- [`STATUS_VIRTDISK_PROVIDER_NOT_FOUND`](#status_virtdisk_provider_not_found)
- [`STATUS_VIRTDISK_UNSUPPORTED_DISK_SECTOR_SIZE`](#status_virtdisk_unsupported_disk_sector_size)
- [`STATUS_VIRTUAL_CIRCUIT_CLOSED`](#status_virtual_circuit_closed)
- [`STATUS_VIRTUAL_DISK_LIMITATION`](#status_virtual_disk_limitation)
- [`STATUS_VIRUS_DELETED`](#status_virus_deleted)
- [`STATUS_VIRUS_INFECTED`](#status_virus_infected)
- [`STATUS_VOLMGR_ALL_DISKS_FAILED`](#status_volmgr_all_disks_failed)
- [`STATUS_VOLMGR_BAD_BOOT_DISK`](#status_volmgr_bad_boot_disk)
- [`STATUS_VOLMGR_DATABASE_FULL`](#status_volmgr_database_full)
- [`STATUS_VOLMGR_DIFFERENT_SECTOR_SIZE`](#status_volmgr_different_sector_size)
- [`STATUS_VOLMGR_DISK_CONFIGURATION_CORRUPTED`](#status_volmgr_disk_configuration_corrupted)
- [`STATUS_VOLMGR_DISK_CONFIGURATION_NOT_IN_SYNC`](#status_volmgr_disk_configuration_not_in_sync)
- [`STATUS_VOLMGR_DISK_CONTAINS_NON_SIMPLE_VOLUME`](#status_volmgr_disk_contains_non_simple_volume)
- [`STATUS_VOLMGR_DISK_DUPLICATE`](#status_volmgr_disk_duplicate)
- [`STATUS_VOLMGR_DISK_DYNAMIC`](#status_volmgr_disk_dynamic)
- [`STATUS_VOLMGR_DISK_ID_INVALID`](#status_volmgr_disk_id_invalid)
- [`STATUS_VOLMGR_DISK_INVALID`](#status_volmgr_disk_invalid)
- [`STATUS_VOLMGR_DISK_LAST_VOTER`](#status_volmgr_disk_last_voter)
- [`STATUS_VOLMGR_DISK_LAYOUT_INVALID`](#status_volmgr_disk_layout_invalid)
- [`STATUS_VOLMGR_DISK_LAYOUT_NON_BASIC_BETWEEN_BASIC_PARTITIONS`](#status_volmgr_disk_layout_non_basic_between_basic_partitions)
- [`STATUS_VOLMGR_DISK_LAYOUT_NOT_CYLINDER_ALIGNED`](#status_volmgr_disk_layout_not_cylinder_aligned)
- [`STATUS_VOLMGR_DISK_LAYOUT_PARTITIONS_TOO_SMALL`](#status_volmgr_disk_layout_partitions_too_small)
- [`STATUS_VOLMGR_DISK_LAYOUT_PRIMARY_BETWEEN_LOGICAL_PARTITIONS`](#status_volmgr_disk_layout_primary_between_logical_partitions)
- [`STATUS_VOLMGR_DISK_LAYOUT_TOO_MANY_PARTITIONS`](#status_volmgr_disk_layout_too_many_partitions)
- [`STATUS_VOLMGR_DISK_MISSING`](#status_volmgr_disk_missing)
- [`STATUS_VOLMGR_DISK_NOT_EMPTY`](#status_volmgr_disk_not_empty)
- [`STATUS_VOLMGR_DISK_NOT_ENOUGH_SPACE`](#status_volmgr_disk_not_enough_space)
- [`STATUS_VOLMGR_DISK_REVECTORING_FAILED`](#status_volmgr_disk_revectoring_failed)
- [`STATUS_VOLMGR_DISK_SECTOR_SIZE_INVALID`](#status_volmgr_disk_sector_size_invalid)
- [`STATUS_VOLMGR_DISK_SET_NOT_CONTAINED`](#status_volmgr_disk_set_not_contained)
- [`STATUS_VOLMGR_DISK_USED_BY_MULTIPLE_MEMBERS`](#status_volmgr_disk_used_by_multiple_members)
- [`STATUS_VOLMGR_DISK_USED_BY_MULTIPLE_PLEXES`](#status_volmgr_disk_used_by_multiple_plexes)
- [`STATUS_VOLMGR_DYNAMIC_DISK_NOT_SUPPORTED`](#status_volmgr_dynamic_disk_not_supported)
- [`STATUS_VOLMGR_EXTENT_ALREADY_USED`](#status_volmgr_extent_already_used)
- [`STATUS_VOLMGR_EXTENT_NOT_CONTIGUOUS`](#status_volmgr_extent_not_contiguous)
- [`STATUS_VOLMGR_EXTENT_NOT_IN_PUBLIC_REGION`](#status_volmgr_extent_not_in_public_region)
- [`STATUS_VOLMGR_EXTENT_NOT_SECTOR_ALIGNED`](#status_volmgr_extent_not_sector_aligned)
- [`STATUS_VOLMGR_EXTENT_OVERLAPS_EBR_PARTITION`](#status_volmgr_extent_overlaps_ebr_partition)
- [`STATUS_VOLMGR_EXTENT_VOLUME_LENGTHS_DO_NOT_MATCH`](#status_volmgr_extent_volume_lengths_do_not_match)
- [`STATUS_VOLMGR_FAULT_TOLERANT_NOT_SUPPORTED`](#status_volmgr_fault_tolerant_not_supported)
- [`STATUS_VOLMGR_INCOMPLETE_DISK_MIGRATION`](#status_volmgr_incomplete_disk_migration)
- [`STATUS_VOLMGR_INCOMPLETE_REGENERATION`](#status_volmgr_incomplete_regeneration)
- [`STATUS_VOLMGR_INTERLEAVE_LENGTH_INVALID`](#status_volmgr_interleave_length_invalid)
- [`STATUS_VOLMGR_MAXIMUM_REGISTERED_USERS`](#status_volmgr_maximum_registered_users)
- [`STATUS_VOLMGR_MEMBER_INDEX_DUPLICATE`](#status_volmgr_member_index_duplicate)
- [`STATUS_VOLMGR_MEMBER_INDEX_INVALID`](#status_volmgr_member_index_invalid)
- [`STATUS_VOLMGR_MEMBER_IN_SYNC`](#status_volmgr_member_in_sync)
- [`STATUS_VOLMGR_MEMBER_MISSING`](#status_volmgr_member_missing)
- [`STATUS_VOLMGR_MEMBER_NOT_DETACHED`](#status_volmgr_member_not_detached)
- [`STATUS_VOLMGR_MEMBER_REGENERATING`](#status_volmgr_member_regenerating)
- [`STATUS_VOLMGR_MIRROR_NOT_SUPPORTED`](#status_volmgr_mirror_not_supported)
- [`STATUS_VOLMGR_NOTIFICATION_RESET`](#status_volmgr_notification_reset)
- [`STATUS_VOLMGR_NOT_PRIMARY_PACK`](#status_volmgr_not_primary_pack)
- [`STATUS_VOLMGR_NO_REGISTERED_USERS`](#status_volmgr_no_registered_users)
- [`STATUS_VOLMGR_NO_SUCH_USER`](#status_volmgr_no_such_user)
- [`STATUS_VOLMGR_NO_VALID_LOG_COPIES`](#status_volmgr_no_valid_log_copies)
- [`STATUS_VOLMGR_NUMBER_OF_DISKS_INVALID`](#status_volmgr_number_of_disks_invalid)
- [`STATUS_VOLMGR_NUMBER_OF_DISKS_IN_MEMBER_INVALID`](#status_volmgr_number_of_disks_in_member_invalid)
- [`STATUS_VOLMGR_NUMBER_OF_DISKS_IN_PLEX_INVALID`](#status_volmgr_number_of_disks_in_plex_invalid)
- [`STATUS_VOLMGR_NUMBER_OF_EXTENTS_INVALID`](#status_volmgr_number_of_extents_invalid)
- [`STATUS_VOLMGR_NUMBER_OF_MEMBERS_INVALID`](#status_volmgr_number_of_members_invalid)
- [`STATUS_VOLMGR_NUMBER_OF_PLEXES_INVALID`](#status_volmgr_number_of_plexes_invalid)
- [`STATUS_VOLMGR_PACK_CONFIG_OFFLINE`](#status_volmgr_pack_config_offline)
- [`STATUS_VOLMGR_PACK_CONFIG_ONLINE`](#status_volmgr_pack_config_online)
- [`STATUS_VOLMGR_PACK_CONFIG_UPDATE_FAILED`](#status_volmgr_pack_config_update_failed)
- [`STATUS_VOLMGR_PACK_DUPLICATE`](#status_volmgr_pack_duplicate)
- [`STATUS_VOLMGR_PACK_HAS_QUORUM`](#status_volmgr_pack_has_quorum)
- [`STATUS_VOLMGR_PACK_ID_INVALID`](#status_volmgr_pack_id_invalid)
- [`STATUS_VOLMGR_PACK_INVALID`](#status_volmgr_pack_invalid)
- [`STATUS_VOLMGR_PACK_LOG_UPDATE_FAILED`](#status_volmgr_pack_log_update_failed)
- [`STATUS_VOLMGR_PACK_NAME_INVALID`](#status_volmgr_pack_name_invalid)
- [`STATUS_VOLMGR_PACK_OFFLINE`](#status_volmgr_pack_offline)
- [`STATUS_VOLMGR_PACK_WITHOUT_QUORUM`](#status_volmgr_pack_without_quorum)
- [`STATUS_VOLMGR_PARTITION_STYLE_INVALID`](#status_volmgr_partition_style_invalid)
- [`STATUS_VOLMGR_PARTITION_UPDATE_FAILED`](#status_volmgr_partition_update_failed)
- [`STATUS_VOLMGR_PLEX_INDEX_DUPLICATE`](#status_volmgr_plex_index_duplicate)
- [`STATUS_VOLMGR_PLEX_INDEX_INVALID`](#status_volmgr_plex_index_invalid)
- [`STATUS_VOLMGR_PLEX_IN_SYNC`](#status_volmgr_plex_in_sync)
- [`STATUS_VOLMGR_PLEX_LAST_ACTIVE`](#status_volmgr_plex_last_active)
- [`STATUS_VOLMGR_PLEX_MISSING`](#status_volmgr_plex_missing)
- [`STATUS_VOLMGR_PLEX_NOT_RAID5`](#status_volmgr_plex_not_raid5)
- [`STATUS_VOLMGR_PLEX_NOT_SIMPLE`](#status_volmgr_plex_not_simple)
- [`STATUS_VOLMGR_PLEX_NOT_SIMPLE_SPANNED`](#status_volmgr_plex_not_simple_spanned)
- [`STATUS_VOLMGR_PLEX_REGENERATING`](#status_volmgr_plex_regenerating)
- [`STATUS_VOLMGR_PLEX_TYPE_INVALID`](#status_volmgr_plex_type_invalid)
- [`STATUS_VOLMGR_PRIMARY_PACK_PRESENT`](#status_volmgr_primary_pack_present)
- [`STATUS_VOLMGR_RAID5_NOT_SUPPORTED`](#status_volmgr_raid5_not_supported)
- [`STATUS_VOLMGR_STRUCTURE_SIZE_INVALID`](#status_volmgr_structure_size_invalid)
- [`STATUS_VOLMGR_TOO_MANY_NOTIFICATION_REQUESTS`](#status_volmgr_too_many_notification_requests)
- [`STATUS_VOLMGR_TRANSACTION_IN_PROGRESS`](#status_volmgr_transaction_in_progress)
- [`STATUS_VOLMGR_UNEXPECTED_DISK_LAYOUT_CHANGE`](#status_volmgr_unexpected_disk_layout_change)
- [`STATUS_VOLMGR_VOLUME_CONTAINS_MISSING_DISK`](#status_volmgr_volume_contains_missing_disk)
- [`STATUS_VOLMGR_VOLUME_ID_INVALID`](#status_volmgr_volume_id_invalid)
- [`STATUS_VOLMGR_VOLUME_LENGTH_INVALID`](#status_volmgr_volume_length_invalid)
- [`STATUS_VOLMGR_VOLUME_LENGTH_NOT_SECTOR_SIZE_MULTIPLE`](#status_volmgr_volume_length_not_sector_size_multiple)
- [`STATUS_VOLMGR_VOLUME_MIRRORED`](#status_volmgr_volume_mirrored)
- [`STATUS_VOLMGR_VOLUME_NOT_MIRRORED`](#status_volmgr_volume_not_mirrored)
- [`STATUS_VOLMGR_VOLUME_NOT_RETAINED`](#status_volmgr_volume_not_retained)
- [`STATUS_VOLMGR_VOLUME_OFFLINE`](#status_volmgr_volume_offline)
- [`STATUS_VOLMGR_VOLUME_RETAINED`](#status_volmgr_volume_retained)
- [`STATUS_VOLSNAP_ACTIVATION_TIMEOUT`](#status_volsnap_activation_timeout)
- [`STATUS_VOLSNAP_BOOTFILE_NOT_VALID`](#status_volsnap_bootfile_not_valid)
- [`STATUS_VOLSNAP_HIBERNATE_READY`](#status_volsnap_hibernate_ready)
- [`STATUS_VOLSNAP_PREPARE_HIBERNATE`](#status_volsnap_prepare_hibernate)
- [`STATUS_VOLUME_DIRTY`](#status_volume_dirty)
- [`STATUS_VOLUME_DISMOUNTED`](#status_volume_dismounted)
- [`STATUS_VOLUME_MOUNTED`](#status_volume_mounted)
- [`STATUS_VOLUME_NOT_UPGRADED`](#status_volume_not_upgraded)
- [`STATUS_VSM_DMA_PROTECTION_NOT_IN_USE`](#status_vsm_dma_protection_not_in_use)
- [`STATUS_VSM_NOT_INITIALIZED`](#status_vsm_not_initialized)
- [`STATUS_WAIT_0`](#status_wait_0)
- [`STATUS_WAIT_1`](#status_wait_1)
- [`STATUS_WAIT_2`](#status_wait_2)
- [`STATUS_WAIT_3`](#status_wait_3)
- [`STATUS_WAIT_63`](#status_wait_63)
- [`STATUS_WAIT_FOR_OPLOCK`](#status_wait_for_oplock)
- [`STATUS_WAKE_SYSTEM`](#status_wake_system)
- [`STATUS_WAKE_SYSTEM_DEBUGGER`](#status_wake_system_debugger)
- [`STATUS_WAS_LOCKED`](#status_was_locked)
- [`STATUS_WAS_UNLOCKED`](#status_was_unlocked)
- [`STATUS_WIM_NOT_BOOTABLE`](#status_wim_not_bootable)
- [`STATUS_WMI_ALREADY_DISABLED`](#status_wmi_already_disabled)
- [`STATUS_WMI_ALREADY_ENABLED`](#status_wmi_already_enabled)
- [`STATUS_WMI_GUID_DISCONNECTED`](#status_wmi_guid_disconnected)
- [`STATUS_WMI_GUID_NOT_FOUND`](#status_wmi_guid_not_found)
- [`STATUS_WMI_INSTANCE_NOT_FOUND`](#status_wmi_instance_not_found)
- [`STATUS_WMI_ITEMID_NOT_FOUND`](#status_wmi_itemid_not_found)
- [`STATUS_WMI_NOT_SUPPORTED`](#status_wmi_not_supported)
- [`STATUS_WMI_READ_ONLY`](#status_wmi_read_only)
- [`STATUS_WMI_SET_FAILURE`](#status_wmi_set_failure)
- [`STATUS_WMI_TRY_AGAIN`](#status_wmi_try_again)
- [`STATUS_WORKING_SET_LIMIT_RANGE`](#status_working_set_limit_range)
- [`STATUS_WORKING_SET_QUOTA`](#status_working_set_quota)
- [`STATUS_WOW_ASSERTION`](#status_wow_assertion)
- [`STATUS_WRONG_COMPARTMENT`](#status_wrong_compartment)
- [`STATUS_WRONG_CREDENTIAL_HANDLE`](#status_wrong_credential_handle)
- [`STATUS_WRONG_EFS`](#status_wrong_efs)
- [`STATUS_WRONG_PASSWORD`](#status_wrong_password)
- [`STATUS_WRONG_PASSWORD_CORE`](#status_wrong_password_core)
- [`STATUS_WRONG_VOLUME`](#status_wrong_volume)
- [`STATUS_WX86_BREAKPOINT`](#status_wx86_breakpoint)
- [`STATUS_WX86_CONTINUE`](#status_wx86_continue)
- [`STATUS_WX86_CREATEWX86TIB`](#status_wx86_createwx86tib)
- [`STATUS_WX86_EXCEPTION_CHAIN`](#status_wx86_exception_chain)
- [`STATUS_WX86_EXCEPTION_CONTINUE`](#status_wx86_exception_continue)
- [`STATUS_WX86_EXCEPTION_LASTCHANCE`](#status_wx86_exception_lastchance)
- [`STATUS_WX86_FLOAT_STACK_CHECK`](#status_wx86_float_stack_check)
- [`STATUS_WX86_INTERNAL_ERROR`](#status_wx86_internal_error)
- [`STATUS_WX86_SINGLE_STEP`](#status_wx86_single_step)
- [`STATUS_WX86_UNSIMULATE`](#status_wx86_unsimulate)
- [`STATUS_XMLDSIG_ERROR`](#status_xmldsig_error)
- [`STATUS_XML_ENCODING_MISMATCH`](#status_xml_encoding_mismatch)
- [`STATUS_XML_PARSE_ERROR`](#status_xml_parse_error)

---

## winapi::shared::ntstatus::DBG_APP_NOT_IDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_COMMAND_EXCEPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_CONTINUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_CONTROL_BREAK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_CONTROL_C

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_EXCEPTION_HANDLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_EXCEPTION_NOT_HANDLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_NO_STATE_CHANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_PRINTEXCEPTION_C

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_PRINTEXCEPTION_WIDE_C

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_REPLY_LATER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_RIPEXCEPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_TERMINATE_PROCESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_TERMINATE_THREAD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::DBG_UNABLE_TO_PROVIDE_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::EPT_NT_CANT_CREATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::EPT_NT_CANT_PERFORM_OP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::EPT_NT_INVALID_ENTRY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::EPT_NT_NOT_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_ACPI_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_AUDIO_KERNEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_BCD_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_BTH_ATT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_CLUSTER_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_CODCLASS_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_COMMONLOG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_DEBUGGER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_DRIVER_FRAMEWORK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_FILTER_MANAGER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_FIREWIRE_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_FVE_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_FWP_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_GRAPHICS_KERNEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_HID_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_HYPERVISOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_INTERIX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_IO_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_IPSEC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_LICENSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_MAXIMUM_VALUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_MONITOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_NDIS_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_NTCERT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_NTSSPI

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_NTWIN32

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_PLATFORM_MANIFEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_RDBSS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_RESUME_KEY_FILTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_RPC_RUNTIME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_RPC_STUBS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_RTPM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_SDBUS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_SECUREBOOT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_SECURITY_CORE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_SHARED_VHDX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_SMB

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_SPACES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_SXS_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_SYSTEM_INTEGRITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_TERMINAL_SERVER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_TPM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_USB_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_VIDEO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_VIRTUALIZATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_VOLMGR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_VOLSNAP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_VSM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_WIN32K_NTGDI

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILITY_WIN32K_NTUSER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::FACILTIY_MUI_ERROR_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_ADDRESS_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_ALREADY_LISTENING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_ALREADY_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_BAD_STUB_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_BINDING_HAS_NO_AUTH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_BINDING_INCOMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_BYTE_COUNT_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_CALL_CANCELLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_CALL_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_CALL_FAILED_DNE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_CALL_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_CANNOT_SUPPORT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_CANT_CREATE_ENDPOINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_COMM_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_COOKIE_AUTH_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_DUPLICATE_ENDPOINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_ENTRY_ALREADY_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_ENTRY_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_ENUM_VALUE_OUT_OF_RANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_FP_DIV_ZERO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_FP_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_FP_UNDERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_GROUP_MEMBER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INCOMPLETE_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INTERFACE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_ASYNC_CALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_ASYNC_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_AUTH_IDENTITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_BINDING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_BOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_ENDPOINT_FORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_ES_ACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_NAF_ID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_NAME_SYNTAX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_NETWORK_OPTIONS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_NET_ADDR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_OBJECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_PIPE_OBJECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_PIPE_OPERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_RPC_PROTSEQ

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_STRING_BINDING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_STRING_UUID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_TAG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_INVALID_VERS_OPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_MAX_CALLS_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NAME_SERVICE_UNAVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NOTHING_TO_EXPORT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NOT_ALL_OBJS_UNEXPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NOT_CANCELLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NOT_LISTENING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NOT_RPC_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_BINDINGS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_CALL_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_CONTEXT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_ENDPOINT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_ENTRY_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_INTERFACES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_MORE_BINDINGS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_MORE_ENTRIES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_MORE_MEMBERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_PRINC_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_PROTSEQS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NO_PROTSEQS_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_NULL_REF_POINTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_OBJECT_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_OUT_OF_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_PIPE_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_PIPE_DISCIPLINE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_PIPE_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_PROCNUM_OUT_OF_RANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_PROTOCOL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_PROTSEQ_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_PROTSEQ_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_PROXY_ACCESS_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SEC_PKG_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SEND_INCOMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SERVER_TOO_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SERVER_UNAVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SS_CANNOT_GET_CALL_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SS_CHAR_TRANS_OPEN_FAIL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SS_CHAR_TRANS_SHORT_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SS_CONTEXT_DAMAGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SS_CONTEXT_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SS_HANDLES_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_SS_IN_NULL_CONTEXT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_STRING_TOO_LONG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_TYPE_ALREADY_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNKNOWN_AUTHN_LEVEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNKNOWN_AUTHN_SERVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNKNOWN_AUTHN_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNKNOWN_AUTHZ_SERVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNKNOWN_IF

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNKNOWN_MGR_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNSUPPORTED_AUTHN_LEVEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNSUPPORTED_NAME_SYNTAX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNSUPPORTED_TRANS_SYN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UNSUPPORTED_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UUID_LOCAL_ONLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_UUID_NO_ADDRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_WRONG_ES_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_WRONG_KIND_OF_BINDING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_WRONG_PIPE_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_WRONG_STUB_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::RPC_NT_ZERO_DIVIDE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABANDONED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABANDONED_WAIT_0

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABANDONED_WAIT_63

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABANDON_HIBERFILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABIOS_INVALID_COMMAND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABIOS_INVALID_LID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABIOS_INVALID_SELECTOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABIOS_LID_ALREADY_OWNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABIOS_LID_NOT_EXIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABIOS_NOT_LID_OWNER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABIOS_NOT_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ABIOS_SELECTOR_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCESS_AUDIT_BY_POLICY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCESS_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCESS_DISABLED_BY_POLICY_DEFAULT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCESS_DISABLED_BY_POLICY_OTHER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCESS_DISABLED_BY_POLICY_PATH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCESS_DISABLED_BY_POLICY_PUBLISHER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCESS_DISABLED_NO_SAFER_UI_BY_POLICY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCESS_VIOLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCOUNT_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCOUNT_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCOUNT_LOCKED_OUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACCOUNT_RESTRICTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_ACQUIRE_GLOBAL_LOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_ADDRESS_NOT_MAPPED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_ALREADY_INITIALIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_ASSERT_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_FATAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_HANDLER_COLLISION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INCORRECT_ARGUMENT_COUNT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_ACCESS_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_ARGTYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_ARGUMENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_EVENTTYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_INDEX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_MUTEX_LEVEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_OBJTYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_OPCODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_REGION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_SUPERNAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_TABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_INVALID_TARGETTYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_MUTEX_NOT_OWNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_MUTEX_NOT_OWNER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_NOT_INITIALIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_POWER_REQUEST_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_REG_HANDLER_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_RS_ACCESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ACPI_STACK_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ADAPTER_HARDWARE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ADDRESS_ALREADY_ASSOCIATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ADDRESS_ALREADY_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ADDRESS_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ADDRESS_NOT_ASSOCIATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ADVANCED_INSTALLER_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_AGENTS_EXHAUSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALERTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALIAS_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALLOCATE_BUCKET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALLOTTED_SPACE_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALL_SIDS_FILTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALL_USER_TRUST_QUOTA_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALPC_CHECK_COMPLETION_LIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALREADY_COMMITTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALREADY_COMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALREADY_DISCONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALREADY_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ALREADY_WIN32

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_AMBIGUOUS_SYSTEM_DEVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APC_RETURNED_WHILE_IMPERSONATING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APISET_NOT_HOSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APISET_NOT_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APPHELP_BLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APPX_INTEGRITY_FAILURE_CLR_NGEN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APP_DATA_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APP_DATA_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APP_DATA_LIMIT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APP_DATA_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APP_DATA_REBOOT_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_APP_INIT_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ARBITRATION_UNHANDLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ARRAY_BOUNDS_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ASSERTION_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_AUDIO_ENGINE_NODE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_AUDITING_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_AUDIT_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_AUTHENTICATION_FIREWALL_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_AUTHIP_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_AUTH_TAG_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BACKUP_CONTROLLER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_BINDINGS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_CLUSTERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_COMPRESSION_BUFFER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_CURRENT_DIRECTORY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_DESCRIPTOR_FORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_DEVICE_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_DLL_ENTRYPOINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_FILE_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_FUNCTION_TABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_IMPERSONATION_LEVEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_INHERITANCE_ACL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_INITIAL_PC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_INITIAL_STACK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_KEY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_LOGON_SESSION_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_MASTER_BOOT_RECORD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_MCFG_TABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_NETWORK_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_NETWORK_PATH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_REMOTE_ADAPTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_SERVICE_ENTRYPOINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_STACK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_TOKEN_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_VALIDATION_CLASS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BAD_WORKING_SET_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BCD_NOT_ALL_ENTRIES_IMPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BCD_NOT_ALL_ENTRIES_SYNCHRONIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BCD_TOO_MANY_ELEMENTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BEGINNING_OF_MEDIA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BEYOND_VDL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BIOS_FAILED_TO_CONNECT_INTERRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BIZRULES_NOT_ENABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BLOCKED_BY_PARENTAL_CONTROLS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BLOCK_TOO_MANY_REFERENCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BREAKPOINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_ATTRIBUTE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_ATTRIBUTE_NOT_LONG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_INSUFFICIENT_AUTHENTICATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_INSUFFICIENT_AUTHORIZATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_INSUFFICIENT_ENCRYPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_INSUFFICIENT_ENCRYPTION_KEY_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_INSUFFICIENT_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_INVALID_ATTRIBUTE_VALUE_LENGTH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_INVALID_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_INVALID_OFFSET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_INVALID_PDU

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_PREPARE_QUEUE_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_READ_NOT_PERMITTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_REQUEST_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_UNKNOWN_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_UNLIKELY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_UNSUPPORTED_GROUP_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BTH_ATT_WRITE_NOT_PERMITTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BUFFER_ALL_ZEROS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BUFFER_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BUFFER_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_BUS_RESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CACHE_PAGE_LOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_BYPASS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_INVOKE_INLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_POP_STACK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_RETURNED_LANG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_RETURNED_LDR_LOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_RETURNED_PRI_BACK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_RETURNED_THREAD_AFFINITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_RETURNED_THREAD_PRIORITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_RETURNED_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CALLBACK_RETURNED_WHILE_IMPERSONATING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANCELLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_ABORT_TRANSACTIONS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_ACCEPT_TRANSACTED_WORK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_BREAK_OPLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_DELETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_EXECUTE_FILE_IN_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_GRANT_REQUESTED_OPLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_IMPERSONATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_LOAD_REGISTRY_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_MAKE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANNOT_SWITCH_RUNLEVEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_ACCESS_DOMAIN_INFO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_BREAK_TRANSACTIONAL_DEPENDENCY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_CREATE_MORE_STREAM_MINIVERSIONS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_CROSS_RM_BOUNDARY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_DISABLE_MANDATORY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_ENABLE_DENY_ONLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_OPEN_ANONYMOUS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_OPEN_MINIVERSION_WITH_MODIFY_INTENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_RECOVER_WITH_HANDLE_OPEN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_TERMINATE_SELF

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CANT_WAIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CARDBUS_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CERTIFICATE_MAPPING_NOT_UNIQUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CHECKING_FILE_SYSTEM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CHECKOUT_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CHILD_MUST_BE_VOLATILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CHILD_PROCESS_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLEANER_CARTRIDGE_INSTALLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIENT_SERVER_PARAMETERS_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIP_DEVICE_LICENSE_MISSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIP_KEYHOLDER_LICENSE_MISSING_OR_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIP_LICENSE_DEVICE_ID_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIP_LICENSE_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIP_LICENSE_HARDWARE_ID_OUT_OF_TOLERANCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIP_LICENSE_INVALID_SIGNATURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIP_LICENSE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIP_LICENSE_NOT_SIGNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLIP_LICENSE_SIGNED_BY_UNKNOWN_SOURCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLOUD_FILE_METADATA_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLOUD_FILE_METADATA_TOO_LARGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLOUD_FILE_PROPERTY_BLOB_CHECKSUM_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLOUD_FILE_PROPERTY_BLOB_TOO_LARGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLOUD_FILE_PROVIDER_NOT_RUNNING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLOUD_FILE_PROVIDER_UNKNOWN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_AUTO_PAUSE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_INVALID_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_NOT_REDIRECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_NO_SNAPSHOTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_READ_OPLOCK_BREAK_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_REDIRECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_SNAPSHOT_CREATION_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_SUPPORTED_ONLY_ON_COORDINATOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_VOLUME_DRAINING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_VOLUME_DRAINING_SUCCEEDED_DOWNLEVEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_CSV_VOLUME_NOT_LOCAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_INVALID_NETWORK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_INVALID_NETWORK_PROVIDER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_INVALID_NODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_INVALID_REQUEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_JOIN_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_JOIN_NOT_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_LOCAL_NODE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NETINTERFACE_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NETINTERFACE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NETWORK_ALREADY_OFFLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NETWORK_ALREADY_ONLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NETWORK_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NETWORK_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NETWORK_NOT_INTERNAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_ALREADY_DOWN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_ALREADY_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_ALREADY_UP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_DOWN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_NOT_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_NOT_PAUSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_PAUSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_UNREACHABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NODE_UP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NON_CSV_PATH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NO_NET_ADAPTERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_NO_SECURITY_CONTEXT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CLUSTER_POISONED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_COMMITMENT_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_COMMITMENT_MINIMUM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_COMPRESSED_FILE_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_COMPRESSION_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_COMPRESSION_NOT_ALLOWED_IN_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_COMPRESSION_NOT_BENEFICIAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONFLICTING_ADDRESSES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONNECTION_ABORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONNECTION_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONNECTION_COUNT_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONNECTION_DISCONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONNECTION_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONNECTION_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONNECTION_REFUSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONNECTION_RESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONTAINER_ASSIGNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONTENT_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONTEXT_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONTROL_C_EXIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CONVERT_TO_LARGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_COPY_PROTECTION_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CORRUPT_LOG_CLEARED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CORRUPT_LOG_CORRUPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CORRUPT_LOG_DELETED_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CORRUPT_LOG_OVERFULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CORRUPT_LOG_UNAVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CORRUPT_LOG_UPLEVEL_RECORDS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CORRUPT_SYSTEM_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_COULD_NOT_INTERPRET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_COULD_NOT_RESIZE_LOG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CPU_SET_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CRASH_DUMP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CRC_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CRED_REQUIRES_CONFIRMATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CRM_PROTOCOL_ALREADY_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CRM_PROTOCOL_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CROSSREALM_DELEGATION_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CRYPTO_SYSTEM_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CSS_AUTHENTICATION_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CSS_KEY_NOT_ESTABLISHED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CSS_KEY_NOT_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CSS_REGION_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CSS_RESETS_EXHAUSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CSS_SCRAMBLED_SECTOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CSV_IO_PAUSE_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CS_ENCRYPTION_EXISTING_ENCRYPTED_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CS_ENCRYPTION_FILE_NOT_CSE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CS_ENCRYPTION_INVALID_SERVER_RESPONSE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CS_ENCRYPTION_NEW_ENCRYPTED_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CS_ENCRYPTION_UNSUPPORTED_SERVER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTLOG_INCONSISTENT_TRACKING_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTLOG_INVALID_TRACKING_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTLOG_LOGFILE_SIZE_EXCEEDED_MAXSIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTLOG_TRACKING_NOT_INITIALIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTLOG_VHD_CHANGED_OFFLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTL_FILE_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_BAD_VIDEO_MODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_CDM_CONNECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_CDM_DISCONNECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_CLIENT_LICENSE_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_CLIENT_LICENSE_NOT_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_CLIENT_QUERY_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_CLOSE_PENDING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_CONSOLE_CONNECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_CONSOLE_DISCONNECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_GRAPHICS_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_INVALID_MODEMNAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_INVALID_PD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_INVALID_WD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_LICENSE_CLIENT_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_LICENSE_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_LICENSE_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_LOGON_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_MODEM_INF_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_MODEM_RESPONSE_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_MODEM_RESPONSE_NO_CARRIER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_MODEM_RESPONSE_NO_DIALTONE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_MODEM_RESPONSE_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_MODEM_RESPONSE_VOICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_NOT_CONSOLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_NO_OUTBUF

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_PD_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_RESPONSE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_SECURITY_LAYER_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_SHADOW_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_SHADOW_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_SHADOW_ENDED_BY_MODE_CHANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_SHADOW_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_SHADOW_NOT_RUNNING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_TD_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_WD_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_WINSTATION_ACCESS_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_WINSTATION_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_WINSTATION_NAME_COLLISION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_WINSTATION_NAME_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CTX_WINSTATION_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CURRENT_DOMAIN_NOT_ALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_CURRENT_TRANSACTION_NOT_VALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DATATYPE_MISALIGNMENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DATATYPE_MISALIGNMENT_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DATA_CHECKSUM_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DATA_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DATA_LATE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DATA_LOST_REPAIR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DATA_NOT_ACCEPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DATA_OVERRUN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DAX_MAPPING_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEBUGGER_INACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEBUG_ATTACH_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DECRYPTION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DELAY_LOAD_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DELETE_PENDING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DESTINATION_ELEMENT_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_ALREADY_ATTACHED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_CONFIGURATION_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_DATA_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_DOES_NOT_EXIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_DOOR_OPEN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_ENUMERATION_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_FEATURE_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_HARDWARE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_HINT_NAME_BUFFER_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_HUNG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_INSUFFICIENT_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_IN_MAINTENANCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_NOT_CONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_NOT_PARTITIONED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_NOT_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_OFF_LINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_PAPER_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_POWERED_OFF

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_POWER_CYCLE_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_POWER_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_PROTOCOL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_REMOVED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_REQUIRES_CLEANING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_SUPPORT_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_UNREACHABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DEVICE_UNRESPONSIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DFS_EXIT_PATH_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DFS_UNAVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DIRECTORY_IS_A_REPARSE_POINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DIRECTORY_NOT_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DIRECTORY_NOT_RM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DIRECTORY_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DIRECTORY_SERVICE_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_CORRUPT_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_OPERATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_QUOTA_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_RECALIBRATE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_REPAIR_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_REPAIR_REDIRECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_REPAIR_UNSUCCESSFUL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_RESET_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DISK_RESOURCES_EXHAUSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DLL_INIT_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DLL_INIT_FAILED_LOGOFF

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DLL_MIGHT_BE_INCOMPATIBLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DLL_MIGHT_BE_INSECURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DLL_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DOMAIN_CONTROLLER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DOMAIN_CTRLR_CONFIG_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DOMAIN_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DOMAIN_LIMIT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DOMAIN_TRUST_INCONSISTENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DOWNGRADE_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVERS_LEAKING_LOCKED_PAGES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_BLOCKED_CRITICAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_CANCEL_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_DATABASE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_ENTRYPOINT_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_FAILED_PRIOR_UNLOAD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_FAILED_SLEEP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_ORDINAL_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_PROCESS_TERMINATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DRIVER_UNABLE_TO_LOAD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_ADMIN_LIMIT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_AG_CANT_HAVE_UNIVERSAL_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_ATTRIBUTE_OR_VALUE_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_ATTRIBUTE_TYPE_UNDEFINED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_CANT_MOD_OBJ_CLASS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_CANT_MOD_PRIMARYGROUPID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_CANT_ON_NON_LEAF

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_CANT_ON_RDN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_CANT_START

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_CROSS_DOM_MOVE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_DOMAIN_NAME_EXISTS_IN_FOREST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_DOMAIN_RENAME_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_DUPLICATE_ID_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_FLAT_NAME_EXISTS_IN_FOREST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_GC_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_GC_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_GLOBAL_CANT_HAVE_CROSSDOMAIN_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_GLOBAL_CANT_HAVE_LOCAL_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_GLOBAL_CANT_HAVE_UNIVERSAL_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_GROUP_CONVERSION_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_HAVE_PRIMARY_MEMBERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_INCORRECT_ROLE_OWNER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_INIT_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_INIT_FAILURE_CONSOLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_INVALID_ATTRIBUTE_SYNTAX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_INVALID_GROUP_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_LOCAL_CANT_HAVE_CROSSDOMAIN_LOCAL_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_LOCAL_MEMBER_OF_LOCAL_ONLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_MACHINE_ACCOUNT_QUOTA_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_MEMBERSHIP_EVALUATED_LOCALLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_NAME_NOT_UNIQUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_NO_ATTRIBUTE_OR_VALUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_NO_FPO_IN_UNIVERSAL_GROUPS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_NO_MORE_RIDS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_NO_NEST_GLOBALGROUP_IN_MIXEDDOMAIN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_NO_NEST_LOCALGROUP_IN_MIXEDDOMAIN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_NO_RIDS_ALLOCATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_OBJ_CLASS_VIOLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_OID_MAPPED_GROUP_CANT_HAVE_MEMBERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_OID_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_RIDMGR_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_RIDMGR_INIT_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_SAM_INIT_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_SAM_INIT_FAILURE_CONSOLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_SENSITIVE_GROUP_VIOLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_SHUTTING_DOWN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_SRC_SID_EXISTS_IN_FOREST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_UNAVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_UNIVERSAL_CANT_HAVE_LOCAL_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DS_VERSION_CHECK_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DUPLICATE_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DUPLICATE_OBJECTID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DUPLICATE_PRIVILEGES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_DYNAMIC_CODE_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EAS_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EA_CORRUPT_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EA_LIST_INCONSISTENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EA_TOO_LARGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EFS_ALG_BLOB_TOO_BIG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EFS_NOT_ALLOWED_IN_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ELEVATION_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ENCLAVE_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ENCOUNTERED_WRITE_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ENCRYPTED_IO_NOT_POSSIBLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ENCRYPTION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_END_OF_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_END_OF_MEDIA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ENLISTMENT_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ENLISTMENT_NOT_SUPERIOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ENTRYPOINT_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EOF_ON_GHOSTED_RANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EOM_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ERROR_PROCESS_NOT_IN_JOB

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EVALUATION_EXPIRATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EVENTLOG_CANT_START

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EVENTLOG_FILE_CHANGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EVENTLOG_FILE_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EVENT_DONE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EVENT_PENDING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EXPIRED_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EXTERNAL_BACKING_PROVIDER_UNKNOWN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_EXTRANEOUS_INFORMATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FAILED_DRIVER_ENTRY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FAILED_STACK_SWITCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FAIL_CHECK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FAIL_FAST_EXCEPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FASTPATH_REJECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FATAL_APP_EXIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FATAL_MEMORY_EXHAUSTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FATAL_USER_CALLBACK_EXCEPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILEMARK_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILES_OPEN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_CHECKED_OUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_CORRUPT_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_DELETED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_ENCRYPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_FORCED_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_HANDLE_REVOKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_IDENTITY_NOT_PERSISTENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_IS_A_DIRECTORY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_IS_OFFLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_LOCKED_WITH_ONLY_READERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_LOCKED_WITH_WRITERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_LOCK_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_METADATA_OPTIMIZATION_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_NOT_ENCRYPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_RENAMED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_SYSTEM_LIMITATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FILE_TOO_LARGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FIRMWARE_IMAGE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FIRMWARE_SLOT_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FIRMWARE_UPDATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOATED_SECTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOAT_DENORMAL_OPERAND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOAT_DIVIDE_BY_ZERO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOAT_INEXACT_RESULT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOAT_INVALID_OPERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOAT_MULTIPLE_FAULTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOAT_MULTIPLE_TRAPS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOAT_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOAT_STACK_CHECK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOAT_UNDERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOPPY_BAD_REGISTERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOPPY_ID_MARK_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOPPY_UNKNOWN_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOPPY_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLOPPY_WRONG_CYLINDER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_ALREADY_ENLISTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_BUFFER_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_CBDQ_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_CONTEXT_ALLOCATION_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_CONTEXT_ALREADY_DEFINED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_CONTEXT_ALREADY_LINKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_DELETING_OBJECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_DISALLOW_FAST_IO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_DO_NOT_ATTACH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_DO_NOT_DETACH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_DUPLICATE_ENTRY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_FILTER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_FILTER_NOT_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_INSTANCE_ALTITUDE_COLLISION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_INSTANCE_NAME_COLLISION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_INSTANCE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_INVALID_ASYNCHRONOUS_REQUEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_INVALID_CONTEXT_REGISTRATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_INVALID_NAME_REQUEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_IO_COMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_MUST_BE_NONPAGED_POOL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_NAME_CACHE_MISS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_NOT_INITIALIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_NOT_SAFE_TO_POST_OPERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_NO_DEVICE_OBJECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_NO_HANDLER_DEFINED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_NO_WAITER_FOR_REPLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_POST_OPERATION_CLEANUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_REGISTRATION_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_VOLUME_ALREADY_MOUNTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FLT_VOLUME_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FORMS_AUTH_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FOUND_OUT_OF_SCOPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FREE_SPACE_TOO_FRAGMENTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FREE_VM_NOT_AT_BASE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FSFILTER_OP_COMPLETED_SUCCESSFULLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FS_DRIVER_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FT_DI_SCAN_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FT_MISSING_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FT_ORPHANING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FT_READ_FROM_COPY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FT_READ_RECOVERY_FROM_BACKUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FT_WRITE_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FT_WRITE_RECOVERY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FULLSCREEN_MODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_ACTION_NOT_ALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_AUTH_INVALID_APPLICATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_AUTH_INVALID_CONFIG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_BAD_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_BAD_INFORMATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_BAD_METADATA_POINTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_BAD_PARTITION_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_CONV_READ_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_CONV_RECOVERY_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_CONV_WRITE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_DEBUGGER_ENABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_DEVICE_LOCKEDOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_DRY_RUN_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_EDRIVE_DRY_RUN_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_ENH_PIN_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_FAILED_AUTHENTICATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_FAILED_SECTOR_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_FAILED_WRONG_FS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_FS_MOUNTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_FS_NOT_EXTENDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_FULL_ENCRYPTION_NOT_ALLOWED_ON_TP_STORAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_INVALID_DATUM_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_KEYFILE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_KEYFILE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_KEYFILE_NO_VMK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_LOCKED_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_MOR_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NOT_ALLOWED_ON_CLUSTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NOT_ALLOWED_ON_CSV_STACK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NOT_ALLOWED_TO_UPGRADE_WHILE_CONVERTING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NOT_DATA_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NOT_DE_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NOT_ENCRYPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NOT_OS_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NO_AUTOUNLOCK_MASTER_KEY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NO_FEATURE_LICENSE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_NO_LICENSE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_OLD_METADATA_COPY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_OVERLAPPED_UPDATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_PARTIAL_METADATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_PIN_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_POLICY_USER_DISABLE_RDV_NOT_ALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_PROTECTION_CANNOT_BE_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_PROTECTION_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_RAW_ACCESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_RAW_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_REBOOT_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_SECUREBOOT_CONFIG_CHANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_SECUREBOOT_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_TPM_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_TPM_INVALID_PCR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_TPM_NO_VMK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_TPM_SRK_AUTH_NOT_ZERO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_TRANSIENT_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_VIRTUALIZED_SPACE_TOO_BIG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_VOLUME_EXTEND_PREVENTS_EOW_DECRYPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_VOLUME_NOT_BOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_VOLUME_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_WIPE_CANCEL_NOT_APPLICABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FVE_WIPE_NOT_ALLOWED_ON_TP_STORAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_ACTION_INCOMPATIBLE_WITH_LAYER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_ACTION_INCOMPATIBLE_WITH_SUBLAYER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_ALREADY_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_BUILTIN_OBJECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_CALLOUT_NOTIFICATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_CALLOUT_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_CANNOT_PEND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_CONDITION_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_CONNECTIONS_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_CONTEXT_INCOMPATIBLE_WITH_CALLOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_CONTEXT_INCOMPATIBLE_WITH_LAYER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_DROP_NOICMP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_DUPLICATE_AUTH_METHOD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_DUPLICATE_CONDITION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_DUPLICATE_KEYMOD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_DYNAMIC_SESSION_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_EM_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_FILTER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_IKEEXT_NOT_RUNNING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INCOMPATIBLE_AUTH_METHOD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INCOMPATIBLE_CIPHER_TRANSFORM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INCOMPATIBLE_DH_GROUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INCOMPATIBLE_LAYER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INCOMPATIBLE_SA_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INCOMPATIBLE_TXN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INJECT_HANDLE_CLOSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INJECT_HANDLE_STALE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_ACTION_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_AUTH_TRANSFORM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_CIPHER_TRANSFORM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_DNS_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_ENUMERATOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_FLAGS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_INTERVAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_NET_MASK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_PARAMETER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_RANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_TRANSFORM_COMBINATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_TUNNEL_ENDPOINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_INVALID_WEIGHT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_KEY_DICTATION_INVALID_KEYING_MATERIAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_KEY_DICTATOR_ALREADY_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_KM_CLIENTS_ONLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_L2_DRIVER_NOT_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_LAYER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_LIFETIME_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_MATCH_TYPE_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_NET_EVENTS_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_NEVER_MATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_NOTIFICATION_DROPPED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_NO_TXN_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_NULL_DISPLAY_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_NULL_POINTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_OUT_OF_BOUNDS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_PROVIDER_CONTEXT_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_PROVIDER_CONTEXT_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_PROVIDER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_RESERVED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_SESSION_ABORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_STILL_ON

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_SUBLAYER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_TCPIP_NOT_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_TOO_MANY_CALLOUTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_TOO_MANY_SUBLAYERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_TRAFFIC_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_TXN_ABORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_TXN_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_TYPE_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_WRONG_SESSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_FWP_ZERO_LENGTH_ARRAY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GENERIC_COMMAND_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GENERIC_NOT_MAPPED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GHOSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GPIO_CLIENT_INFORMATION_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GPIO_INCOMPATIBLE_CONNECT_MODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GPIO_INTERRUPT_ALREADY_UNMASKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GPIO_INVALID_REGISTRATION_PACKET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GPIO_OPERATION_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GPIO_VERSION_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRACEFUL_DISCONNECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ADAPTER_ACCESS_NOT_EXCLUDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ADAPTER_CHAIN_NOT_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ADAPTER_MUST_HAVE_AT_LEAST_ONE_SOURCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ADAPTER_MUST_HAVE_AT_LEAST_ONE_TARGET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ADAPTER_WAS_RESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ALLOCATION_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ALLOCATION_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ALLOCATION_CONTENT_LOST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ALLOCATION_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CANCEL_VIDPN_TOPOLOGY_AUGMENTATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CANNOTCOLORCONVERT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CANT_ACCESS_ACTIVE_VIDPN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CANT_EVICT_PINNED_ALLOCATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CANT_LOCK_MEMORY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CANT_RENDER_LOCKED_ALLOCATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CHAINLINKS_NOT_ENUMERATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CHAINLINKS_NOT_POWERED_ON

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CHAINLINKS_NOT_STARTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CHILD_DESCRIPTOR_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_CLIENTVIDPN_NOT_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_COPP_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DATASET_IS_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DDCCI_INVALID_CAPABILITIES_STRING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DDCCI_INVALID_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DDCCI_INVALID_MESSAGE_CHECKSUM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DDCCI_INVALID_MESSAGE_COMMAND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DDCCI_INVALID_MESSAGE_LENGTH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DDCCI_MONITOR_RETURNED_INVALID_TIMING_STATUS_BYTE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DDCCI_VCP_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DEPENDABLE_CHILD_STATUS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DISPLAY_DEVICE_NOT_ATTACHED_TO_DESKTOP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_DRIVER_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_EMPTY_ADAPTER_MONITOR_MODE_SUPPORT_INTERSECTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_FREQUENCYRANGE_ALREADY_IN_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_FREQUENCYRANGE_NOT_IN_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_GAMMA_RAMP_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_GPU_EXCEPTION_ON_DEVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_I2C_DEVICE_DOES_NOT_EXIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_I2C_ERROR_RECEIVING_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_I2C_ERROR_TRANSMITTING_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_I2C_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INCOMPATIBLE_PRIVATE_FORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INCONSISTENT_DEVICE_LINK_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INSUFFICIENT_DMA_BUFFER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_ACTIVE_REGION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_ALLOCATION_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_ALLOCATION_INSTANCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_ALLOCATION_USAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_CLIENT_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_COLORBASIS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_COPYPROTECTION_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_DISPLAY_ADAPTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_DRIVER_MODEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_FREQUENCY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_GAMMA_RAMP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_MODE_PRUNING_ALGORITHM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_MONITORDESCRIPTOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_MONITORDESCRIPTORSET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_MONITOR_CAPABILITY_ORIGIN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_MONITOR_FREQUENCYRANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_MONITOR_FREQUENCYRANGESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_MONITOR_FREQUENCYRANGE_CONSTRAINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_MONITOR_SOURCEMODESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_MONITOR_SOURCE_MODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_PATH_CONTENT_GEOMETRY_TRANSFORMATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_PATH_CONTENT_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_PATH_IMPORTANCE_ORDINAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_PHYSICAL_MONITOR_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_PIXELFORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_PIXELVALUEACCESSMODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_POINTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_PRIMARYSURFACE_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_SCANLINE_ORDERING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_STRIDE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_TOTAL_REGION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDEOPRESENTSOURCESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDEOPRESENTTARGETSET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDEO_PRESENT_SOURCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDEO_PRESENT_SOURCE_MODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDEO_PRESENT_TARGET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDEO_PRESENT_TARGET_MODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDPN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDPN_PRESENT_PATH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDPN_SOURCEMODESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDPN_TARGETMODESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDPN_TARGET_SUBSET_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDPN_TOPOLOGY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VIDPN_TOPOLOGY_RECOMMENDATION_REASON

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_INVALID_VISIBLEREGION_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_LEADLINK_NOT_ENUMERATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_LEADLINK_START_DEFERRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MAX_NUM_PATHS_REACHED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MCA_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MIRRORING_DEVICES_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MODE_ALREADY_IN_MODESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MODE_ID_MUST_BE_UNIQUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MODE_NOT_IN_MODESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MODE_NOT_PINNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MONITORDESCRIPTOR_ALREADY_IN_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MONITORDESCRIPTOR_ID_MUST_BE_UNIQUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MONITORDESCRIPTOR_NOT_IN_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MONITOR_COULD_NOT_BE_ASSOCIATED_WITH_ADAPTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MONITOR_NOT_CONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MONITOR_NO_LONGER_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_MULTISAMPLING_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NOT_A_LINKED_ADAPTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NOT_EXCLUSIVE_MODE_OWNER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NOT_POST_DEVICE_DRIVER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_ACTIVE_VIDPN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_AVAILABLE_IMPORTANCE_ORDINALS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_AVAILABLE_VIDPN_TARGET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_DISPLAY_DEVICE_CORRESPONDS_TO_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_DISPLAY_MODE_MANAGEMENT_SUPPORT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_MONITORS_CORRESPOND_TO_DISPLAY_DEVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_MORE_ELEMENTS_IN_DATASET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_PREFERRED_MODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_RECOMMENDED_FUNCTIONAL_VIDPN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_RECOMMENDED_VIDPN_TOPOLOGY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_VIDEO_MEMORY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_NO_VIDPNMGR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_ONLY_CONSOLE_SESSION_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_ALL_HDCP_HARDWARE_ALREADY_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_DRIVER_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_HDCP_SRM_NEVER_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_INVALID_CONFIGURATION_REQUEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_INVALID_ENCRYPTED_PARAMETERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_INVALID_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_INVALID_INFORMATION_REQUEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_INVALID_SRM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_NO_PROTECTED_OUTPUTS_EXIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_OUTPUT_DOES_NOT_SUPPORT_ACP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_OUTPUT_DOES_NOT_SUPPORT_CGMSA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_OUTPUT_DOES_NOT_SUPPORT_HDCP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_PROTECTED_OUTPUT_DOES_NOT_HAVE_COPP_SEMANTICS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_PROTECTED_OUTPUT_DOES_NOT_HAVE_OPM_SEMANTICS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_PROTECTED_OUTPUT_NO_LONGER_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_RESOLUTION_TOO_HIGH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_SIGNALING_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_SPANNING_MODE_ENABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_OPM_THEATER_MODE_ENABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PARAMETER_ARRAY_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PARTIAL_DATA_POPULATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PATH_ALREADY_IN_TOPOLOGY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PATH_CONTENT_GEOMETRY_TRANSFORMATION_NOT_PINNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PATH_CONTENT_GEOMETRY_TRANSFORMATION_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PATH_NOT_IN_TOPOLOGY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PINNED_MODE_MUST_REMAIN_IN_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_POLLING_TOO_FREQUENTLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PRESENT_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PRESENT_MODE_CHANGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PRESENT_OCCLUDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PRESENT_REDIRECTION_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PRESENT_UNOCCLUDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PVP_HFS_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_PVP_INVALID_CERTIFICATE_LENGTH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_RESOURCES_NOT_RELATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_SESSION_TYPE_CHANGE_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_SKIP_ALLOCATION_PREPARATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_SOURCE_ALREADY_IN_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_SOURCE_ID_MUST_BE_UNIQUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_SOURCE_NOT_IN_TOPOLOGY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_SPECIFIED_CHILD_ALREADY_CONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_STALE_MODESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_STALE_VIDPN_TOPOLOGY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_START_DEFERRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_TARGET_ALREADY_IN_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_TARGET_ID_MUST_BE_UNIQUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_TARGET_NOT_IN_TOPOLOGY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_TOO_MANY_REFERENCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_TOPOLOGY_CHANGES_NOT_ALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_TRY_AGAIN_LATER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_TRY_AGAIN_NOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_UAB_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_UNASSIGNED_MODESET_ALREADY_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_UNKNOWN_CHILD_STATUS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_UNSWIZZLING_APERTURE_UNAVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_UNSWIZZLING_APERTURE_UNSUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_VIDEO_PRESENT_TARGETS_LESS_THAN_SOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_VIDPN_MODALITY_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_VIDPN_SOURCE_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_VIDPN_TOPOLOGY_CURRENTLY_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_VIDPN_TOPOLOGY_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_WINDOWDC_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_WINDOWLESS_PRESENT_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GRAPHICS_WRONG_ALLOCATION_DEVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GROUP_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GUARD_PAGE_VIOLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GUIDS_EXHAUSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_GUID_SUBSTITUTION_MADE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HANDLES_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HANDLE_NOT_CLOSABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HANDLE_NO_LONGER_VALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HANDLE_REVOKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HARDWARE_MEMORY_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HASH_NOT_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HASH_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HDAUDIO_CONNECTION_LIST_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HDAUDIO_EMPTY_CONNECTION_LIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HDAUDIO_NO_LOGICAL_DEVICES_CREATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HDAUDIO_NULL_LINKED_LIST_ENTRY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HEAP_CORRUPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HEURISTIC_DAMAGE_POSSIBLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HIBERNATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HIBERNATION_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HIVE_UNLOADED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HMAC_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HOPLIMIT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HOST_DOWN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HOST_UNREACHABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HUNG_DISPLAY_DRIVER_THREAD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_ACCESS_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_ACKNOWLEDGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_CPUID_FEATURE_VALIDATION_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_CPUID_XSAVE_FEATURE_VALIDATION_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_FEATURE_UNAVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INSUFFICIENT_BUFFER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INSUFFICIENT_BUFFERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INSUFFICIENT_DEVICE_DOMAINS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INSUFFICIENT_MEMORY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_ALIGNMENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_CONNECTION_ID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_CPU_GROUP_ID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_CPU_GROUP_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_DEVICE_ID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_DEVICE_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_HYPERCALL_CODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_HYPERCALL_INPUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_LP_INDEX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_PARAMETER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_PARTITION_ID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_PARTITION_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_PORT_ID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_PROXIMITY_DOMAIN_INFO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_REGISTER_VALUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_SAVE_RESTORE_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_SYNIC_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_VP_INDEX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_VP_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_INVALID_VTL_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_NOT_ACKNOWLEDGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_NOT_ALLOWED_WITH_NESTED_VIRT_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_NOT_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_NO_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_NO_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_NX_NOT_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_OBJECT_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_OPERATION_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_PAGE_REQUEST_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_PARTITION_TOO_DEEP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_PENDING_PAGE_REQUESTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_PROCESSOR_STARTUP_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_PROPERTY_VALUE_OUT_OF_RANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_SMX_ENABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_HV_UNKNOWN_PROPERTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ILLEGAL_CHARACTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ILLEGAL_DLL_RELOCATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ILLEGAL_ELEMENT_ADDRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ILLEGAL_FLOAT_CONTEXT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ILLEGAL_FUNCTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ILLEGAL_INSTRUCTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ILL_FORMED_PASSWORD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ILL_FORMED_SERVICE_ENTRY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_ALREADY_LOADED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_ALREADY_LOADED_AS_DLL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_AT_DIFFERENT_BASE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_CERT_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_CERT_REVOKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_CHECKSUM_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_MACHINE_TYPE_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_MACHINE_TYPE_MISMATCH_EXE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_MP_UP_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_NOT_AT_BASE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMAGE_SUBSYSTEM_NOT_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IMPLEMENTATION_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INCOMPATIBLE_DRIVER_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INCOMPATIBLE_FILE_MAP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INCOMPATIBLE_WITH_GLOBAL_SHORT_NAME_REGISTRY_SETTING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INCORRECT_ACCOUNT_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INDOUBT_TRANSACTIONS_EXIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INFO_LENGTH_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INSTANCE_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INSTRUCTION_MISALIGNMENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INSUFFICIENT_LOGON_INFO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INSUFFICIENT_NVRAM_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INSUFFICIENT_POWER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INSUFFICIENT_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INSUFFICIENT_RESOURCE_FOR_SPECIFIED_SHARED_SECTION_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INSUFF_SERVER_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INTEGER_DIVIDE_BY_ZERO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INTEGER_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INTERMIXED_KERNEL_EA_OPERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INTERNAL_DB_CORRUPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INTERNAL_DB_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INTERRUPT_STILL_CONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INTERRUPT_VECTOR_ALREADY_CONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_ACCOUNT_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_ACE_CONDITION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_ACL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_ADDRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_ADDRESS_COMPONENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_ADDRESS_WILDCARD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_BLOCK_LENGTH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_BUFFER_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_CAP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_CID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_COMPUTER_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_CONNECTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_CRUNTIME_PARAMETER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_DEVICE_OBJECT_PARAMETER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_DEVICE_REQUEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_DEVICE_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_DISPOSITION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_DOMAIN_ROLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_DOMAIN_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_EA_FLAG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_EA_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_EXCEPTION_HANDLER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_FIELD_IN_PARAMETER_LIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_FILE_FOR_SECTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_GROUP_ATTRIBUTES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_HW_PROFILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IDN_NORMALIZATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_ID_AUTHORITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMAGE_FORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMAGE_HASH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMAGE_LE_FORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMAGE_NE_FORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMAGE_NOT_MZ

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMAGE_PROTECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMAGE_WIN_16

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMAGE_WIN_32

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMAGE_WIN_64

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_IMPORT_OF_NON_DLL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_INFO_CLASS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_INITIATOR_TARGET_PATH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_KERNEL_INFO_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_LABEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_LDT_DESCRIPTOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_LDT_OFFSET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_LDT_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_LEVEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_LOCK_RANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_LOCK_SEQUENCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_LOGON_HOURS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_LOGON_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_MESSAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_NETWORK_RESPONSE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_OFFSET_ALIGNMENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_OPLOCK_PROTOCOL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_OWNER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PACKAGE_SID_LENGTH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PAGE_PROTECTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_1

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_10

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_11

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_12

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_2

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_3

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_4

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_5

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_6

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_7

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_8

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_9

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PARAMETER_MIX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PEP_INFO_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PIPE_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PLUGPLAY_DEVICE_PATH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PORT_ATTRIBUTES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PORT_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_PRIMARY_GROUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_QUOTA_LOWER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_READ_MODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_RUNLEVEL_SETTING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_SECURITY_DESCR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_SERVER_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_SESSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_SID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_SIGNATURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_STATE_TRANSITION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_SUB_AUTHORITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_SYSTEM_SERVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_TASK_INDEX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_TASK_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_THREAD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_TOKEN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_UNWIND_TARGET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_USER_BUFFER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_USER_PRINCIPAL_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_VARIANT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_VIEW_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_VOLUME_LABEL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_WEIGHT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_INVALID_WORKSTATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IN_PAGE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_DEVICE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_OPERATION_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_PREEMPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_PRIVILEGE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_REISSUE_AS_CACHED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_REPARSE_DATA_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_REPARSE_TAG_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_REPARSE_TAG_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_REPARSE_TAG_NOT_HANDLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IO_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_AUTH_FIREWALL_DROP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_BAD_SPI

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_CLEAR_TEXT_DROP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_DOSP_BLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_DOSP_INVALID_PACKET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_DOSP_KEYMOD_NOT_ALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_DOSP_MAX_ENTRIES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_DOSP_MAX_PER_IP_RATELIMIT_QUEUES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_DOSP_RECEIVED_MULTICAST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_DOSP_STATE_LOOKUP_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_INTEGRITY_CHECK_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_INVALID_PACKET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_QUEUE_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_REPLAY_CHECK_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_SA_LIFETIME_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_THROTTLE_DROP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IPSEC_WRONG_SA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IP_ADDRESS_CONFLICT1

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_IP_ADDRESS_CONFLICT2

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ISSUING_CA_UNTRUSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ISSUING_CA_UNTRUSTED_KDC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_JOB_NO_CONTAINER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_JOURNAL_DELETE_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_JOURNAL_ENTRY_DELETED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_JOURNAL_NOT_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_KDC_CERT_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_KDC_CERT_REVOKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_KDC_INVALID_REQUEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_KDC_UNABLE_TO_REFER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_KDC_UNKNOWN_ETYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_KERNEL_APC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_KEY_DELETED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_KEY_HAS_CHILDREN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LAST_ADMIN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LICENSE_QUOTA_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LICENSE_VIOLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LINK_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LINK_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LM_CROSS_ENCRYPTION_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOCAL_DISCONNECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOCAL_USER_SESSION_KEY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOCK_NOT_GRANTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOGIN_TIME_RESTRICTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOGIN_WKSTA_RESTRICTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOGON_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOGON_NOT_GRANTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOGON_SERVER_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOGON_SESSION_COLLISION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOGON_SESSION_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOGON_TYPE_NOT_GRANTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_APPENDED_FLUSH_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_ARCHIVE_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_ARCHIVE_NOT_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_BLOCKS_EXHAUSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_BLOCK_INCOMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_BLOCK_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_BLOCK_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_CANT_DELETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_CLIENT_ALREADY_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_CLIENT_NOT_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_CONTAINER_LIMIT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_CONTAINER_OPEN_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_CONTAINER_READ_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_CONTAINER_STATE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_CONTAINER_WRITE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_CORRUPTION_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_DEDICATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_EPHEMERAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_FILE_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_FULL_HANDLER_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_GROWTH_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_HARD_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_INCONSISTENT_SECURITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_INVALID_RANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_METADATA_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_METADATA_FLUSH_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_METADATA_INCONSISTENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_METADATA_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_MULTIPLEXED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_NOT_ENOUGH_CONTAINERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_NO_RESTART

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_PINNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_PINNED_ARCHIVE_TAIL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_PINNED_RESERVATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_POLICY_ALREADY_INSTALLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_POLICY_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_POLICY_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_POLICY_NOT_INSTALLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_READ_CONTEXT_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_READ_MODE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_RECORDS_RESERVED_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_RECORD_NONEXISTENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_RESERVATION_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_RESIZE_INVALID_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_RESTART_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_SECTOR_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_SECTOR_PARITY_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_SECTOR_REMAPPED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_SPACE_RESERVED_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_START_OF_LOG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_STATE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOG_TAIL_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LONGJUMP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOST_WRITEBEHIND_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOST_WRITEBEHIND_DATA_LOCAL_DISK_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOST_WRITEBEHIND_DATA_NETWORK_DISCONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LOST_WRITEBEHIND_DATA_NETWORK_SERVER_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LPC_HANDLE_COUNT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LPC_INVALID_CONNECTION_USAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LPC_RECEIVE_BUFFER_EXPECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LPC_REPLY_LOST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LPC_REQUESTS_NOT_ALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_LUIDS_EXHAUSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MAGAZINE_NOT_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MAPPED_ALIGNMENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MAPPED_FILE_SIZE_ZERO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MARKED_TO_DISALLOW_WRITES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MARSHALL_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MAX_REFERRALS_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MCA_EXCEPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MCA_OCCURED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MEDIA_CHANGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MEDIA_CHECK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MEDIA_WRITE_PROTECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MEMBERS_PRIMARY_GROUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MEMBER_IN_ALIAS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MEMBER_IN_GROUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MEMBER_NOT_IN_ALIAS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MEMBER_NOT_IN_GROUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MEMORY_NOT_ALLOCATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MESSAGE_LOST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MESSAGE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MESSAGE_RETRIEVED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MFT_TOO_FRAGMENTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MINIVERSION_INACCESSIBLE_FROM_SPECIFIED_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MISSING_SYSTEMFILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_INVALID_DESCRIPTOR_CHECKSUM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_INVALID_DETAILED_TIMING_BLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_INVALID_MANUFACTURE_DATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_INVALID_SERIAL_NUMBER_MONDSC_BLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_INVALID_STANDARD_TIMING_BLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_INVALID_USER_FRIENDLY_MONDSC_BLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_NO_DESCRIPTOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_NO_MORE_DESCRIPTOR_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_UNKNOWN_DESCRIPTOR_FORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MONITOR_WMI_DATABLOCK_REGISTRATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MORE_ENTRIES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MORE_PROCESSING_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MOUNT_POINT_NOT_RESOLVED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MP_PROCESSOR_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUI_FILE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUI_FILE_NOT_LOADED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUI_INVALID_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUI_INVALID_LOCALE_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUI_INVALID_RC_CONFIG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUI_INVALID_ULTIMATEFALLBACK_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MULTIPLE_FAULT_VIOLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUST_BE_KDC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUTANT_LIMIT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUTANT_NOT_OWNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_MUTUAL_AUTHENTICATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NAME_TOO_LONG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_ADAPTER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_ADAPTER_NOT_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_ADAPTER_REMOVED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_ALREADY_MAPPED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_BAD_CHARACTERISTICS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_BAD_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_BUFFER_TOO_SHORT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_CLOSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_DEVICE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_DOT11_AP_BAND_CURRENTLY_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_DOT11_AP_BAND_NOT_ALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_DOT11_AP_CHANNEL_CURRENTLY_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_DOT11_AP_CHANNEL_NOT_ALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_DOT11_AUTO_CONFIG_ENABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_DOT11_MEDIA_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_DOT11_POWER_STATE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_ERROR_READING_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_FILE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_GROUP_ADDRESS_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INDICATION_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INTERFACE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INVALID_ADDRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INVALID_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INVALID_DEVICE_REQUEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INVALID_LENGTH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INVALID_OID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INVALID_PACKET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INVALID_PORT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_INVALID_PORT_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_LOW_POWER_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_MEDIA_DISCONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_MULTICAST_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_MULTICAST_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_MULTICAST_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_OFFLOAD_CONNECTION_REJECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_OFFLOAD_PATH_REJECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_OFFLOAD_POLICY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_OPEN_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_PAUSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_PM_PROTOCOL_OFFLOAD_LIST_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_PM_WOL_PATTERN_LIST_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_REINIT_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_REQUEST_ABORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_RESET_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_RESOURCE_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_UNSUPPORTED_MEDIA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NDIS_UNSUPPORTED_REVISION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ND_QUEUE_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NEEDS_REGISTRATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NEEDS_REMEDIATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NETLOGON_NOT_STARTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NETWORK_ACCESS_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NETWORK_ACCESS_DENIED_EDP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NETWORK_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NETWORK_CREDENTIAL_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NETWORK_NAME_DELETED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NETWORK_OPEN_RESTRICTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NETWORK_SESSION_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NETWORK_UNREACHABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NET_WRITE_FAULT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOINTERFACE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOLOGON_INTERDOMAIN_TRUST_ACCOUNT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOLOGON_SERVER_TRUST_ACCOUNT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOLOGON_WORKSTATION_TRUST_ACCOUNT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NONCONTINUABLE_EXCEPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NONEXISTENT_EA_ENTRY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NONEXISTENT_SECTOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NONE_MAPPED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOTHING_TO_TERMINATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOTIFICATION_GUID_ALREADY_DEFINED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOTIFY_CLEANUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOTIFY_ENUM_DIR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_ALLOWED_ON_SYSTEM_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_ALL_ASSIGNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_APPCONTAINER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_A_DIRECTORY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_A_REPARSE_POINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_CAPABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_CLIENT_SESSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_COMMITTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_EXPORT_FORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_GUI_PROCESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_IMPLEMENTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_LOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_LOGON_PROCESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_MAPPED_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_MAPPED_VIEW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_READ_FROM_COPY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_REDUNDANT_STORAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_REGISTRY_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_SAFE_MODE_DRIVER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_SAME_DEVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_SAME_OBJECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_SERVER_SESSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_SNAPSHOT_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_SUPPORTED_IN_APPCONTAINER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_SUPPORTED_ON_DAX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_SUPPORTED_ON_SBS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NOT_TINY_STREAM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_ACE_CONDITION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_APPLICABLE_APP_LICENSES_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_APPLICATION_PACKAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_BROWSER_SERVERS_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_CALLBACK_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_DATA_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_EAS_ON_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_EFS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_EVENT_PAIR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_GUID_TRANSLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_IMPERSONATION_TOKEN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_INHERITANCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_IP_ADDRESSES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_KERB_KEY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_KEY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_LDT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_LINK_TRACKING_IN_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_LOGON_SERVERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_LOG_SPACE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_MATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_MEDIA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_MEDIA_IN_DEVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_MEMORY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_MORE_EAS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_MORE_ENTRIES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_MORE_FILES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_MORE_MATCHES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_PAGEFILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_PA_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_QUOTAS_FOR_ACCOUNT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_RANGES_PROCESSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_RECOVERY_POLICY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_S4U_PROT_SUPPORT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SAVEPOINT_WITH_OPEN_FILES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SECRETS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SECURITY_CONTEXT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SECURITY_ON_OBJECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SPOOL_SPACE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_ALIAS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_DEVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_DOMAIN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_GROUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_LOGON_SESSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_MEMBER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_PACKAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_PRIVILEGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_SUCH_USER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_TGT_REPLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_TOKEN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_TRACKING_SERVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_TRUST_LSA_SECRET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_TRUST_SAM_ACCOUNT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_TXF_METADATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_UNICODE_TRANSLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_USER_KEYS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_USER_SESSION_KEY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_WORK_DONE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NO_YIELD_PERFORMED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NTLM_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NT_CROSS_ENCRYPTION_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_NULL_LM_PASSWORD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECTID_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECTID_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_NAME_COLLISION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_NAME_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_NAME_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_NAME_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_NOT_EXTERNALLY_BACKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_NO_LONGER_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_PATH_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_PATH_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_PATH_SYNTAX_BAD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OBJECT_TYPE_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OFFLOAD_READ_FILE_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OFFLOAD_READ_FLT_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OFFLOAD_WRITE_FILE_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OFFLOAD_WRITE_FLT_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ONLY_IF_CONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OPEN_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OPERATION_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OPERATION_NOT_SUPPORTED_IN_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OPLOCK_BREAK_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OPLOCK_HANDLE_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OPLOCK_NOT_GRANTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_OPLOCK_SWITCHED_TO_NEW_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ORDINAL_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ORPHAN_NAME_EXHAUSTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PACKAGE_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PACKAGE_UPDATING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PAGEFILE_CREATE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PAGEFILE_QUOTA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PAGEFILE_QUOTA_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PAGE_FAULT_COPY_ON_WRITE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PAGE_FAULT_DEMAND_ZERO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PAGE_FAULT_GUARD_PAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PAGE_FAULT_PAGING_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PAGE_FAULT_TRANSITION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PARAMETER_QUOTA_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PARITY_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PARTIAL_COPY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PARTITION_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PASSWORD_CHANGE_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PASSWORD_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PASSWORD_MUST_CHANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PASSWORD_RESTRICTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PATH_NOT_COVERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_AUTHENTICATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_AUTHENTICATION_IGNORED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_BUFFER_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_DEVICE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_DEVICE_NOT_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_ERROR_MASK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_FLAG_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_INVALID_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_INVALID_PARAMETER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_POLICY_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_PROFILE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PCP_VALIDATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PENDING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PER_USER_TRUST_QUOTA_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PIPE_BROKEN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PIPE_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PIPE_CLOSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PIPE_CONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PIPE_DISCONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PIPE_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PIPE_LISTENING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PIPE_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PKINIT_CLIENT_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PKINIT_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PKINIT_NAME_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PKU2U_CERT_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PLATFORM_MANIFEST_BINARY_ID_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PLATFORM_MANIFEST_CATALOG_NOT_AUTHORIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PLATFORM_MANIFEST_FILE_NOT_AUTHORIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PLATFORM_MANIFEST_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PLATFORM_MANIFEST_NOT_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PLATFORM_MANIFEST_NOT_AUTHORIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PLATFORM_MANIFEST_NOT_SIGNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PLUGPLAY_NO_DEVICE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PLUGPLAY_QUERY_VETOED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_BAD_MPS_TABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_DEVICE_CONFIGURATION_PENDING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_DRIVER_CONFIGURATION_INCOMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_DRIVER_CONFIGURATION_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_DRIVER_PACKAGE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_FUNCTION_DRIVER_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_INVALID_ID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_IRQ_TRANSLATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_NO_COMPAT_DRIVERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_REBOOT_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_RESTART_ENUMERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PNP_TRANSLATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_POLICY_OBJECT_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_POLICY_ONLY_IN_DS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PORT_ALREADY_HAS_COMPLETION_LIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PORT_ALREADY_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PORT_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PORT_CONNECTION_REFUSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PORT_DISCONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PORT_DO_NOT_DISTURB

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PORT_MESSAGE_TOO_LONG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PORT_NOT_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PORT_UNREACHABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_POSSIBLE_DEADLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_POWER_STATE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PREDEFINED_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PRENT4_MACHINE_ACCOUNT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PRIMARY_TRANSPORT_CONNECT_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PRINT_CANCELLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PRINT_QUEUE_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PRIVILEGED_INSTRUCTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PRIVILEGE_NOT_HELD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROACTIVE_SCAN_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROCEDURE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROCESS_CLONED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROCESS_IN_JOB

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROCESS_IS_PROTECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROCESS_IS_TERMINATING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROCESS_NOT_IN_JOB

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROFILING_AT_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROFILING_NOT_STARTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROFILING_NOT_STOPPED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROPSET_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROTOCOL_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PROTOCOL_UNREACHABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PTE_CHANGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PURGE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PWD_HISTORY_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PWD_TOO_LONG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PWD_TOO_RECENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_PWD_TOO_SHORT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_QUERY_STORAGE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_QUOTA_ACTIVITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_QUOTA_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_QUOTA_LIST_INCONSISTENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_QUOTA_NOT_ENABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RANGE_LIST_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RANGE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RANGE_NOT_LOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RDBSS_CONTINUE_OPERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RDBSS_POST_OPERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RDBSS_RESTART_OPERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RDP_PROTOCOL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RECEIVE_EXPEDITED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RECEIVE_PARTIAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RECEIVE_PARTIAL_EXPEDITED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RECOVERY_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RECOVERY_NOT_NEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RECURSIVE_DISPATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REDIRECTOR_HAS_OPEN_HANDLES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REDIRECTOR_NOT_STARTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REDIRECTOR_PAUSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REDIRECTOR_STARTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REGISTRY_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REGISTRY_HIVE_RECOVERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REGISTRY_IO_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REGISTRY_QUOTA_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REGISTRY_RECOVERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REG_NAT_CONSUMPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REINITIALIZATION_NEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REMOTE_DISCONNECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REMOTE_FILE_VERSION_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REMOTE_NOT_LISTENING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REMOTE_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REMOTE_SESSION_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REMOTE_STORAGE_MEDIA_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REMOTE_STORAGE_NOT_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REPAIR_NEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REPARSE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REPARSE_ATTRIBUTE_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REPARSE_GLOBAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REPARSE_OBJECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REPARSE_POINT_ENCOUNTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REPARSE_POINT_NOT_RESOLVED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REPLY_MESSAGE_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REQUEST_ABORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REQUEST_CANCELED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REQUEST_NOT_ACCEPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REQUEST_OUT_OF_SEQUENCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REQUEST_PAUSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESIDENT_FILE_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCEMANAGER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCEMANAGER_READ_ONLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCE_DATA_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCE_ENUM_USER_STOP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCE_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCE_LANG_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCE_NAME_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCE_NOT_OWNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCE_REQUIREMENTS_CHANGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESOURCE_TYPE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESTART_BOOT_APPLICATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RESUME_HIBERNATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RETRY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REVISION_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REVOCATION_OFFLINE_C

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_REVOCATION_OFFLINE_KDC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RING_NEWLY_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RING_PREVIOUSLY_ABOVE_QUOTA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RING_PREVIOUSLY_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RING_PREVIOUSLY_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RING_SIGNAL_OPPOSITE_ENDPOINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RKF_ACTIVE_KEY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RKF_BLOB_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RKF_DUPLICATE_KEY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RKF_FILE_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RKF_KEY_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RKF_STORE_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RM_ALREADY_STARTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RM_CANNOT_BE_FROZEN_FOR_SNAPSHOT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RM_DISCONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RM_METADATA_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RM_NOT_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_ROLLBACK_TIMER_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RTPM_CONTEXT_COMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RTPM_CONTEXT_CONTINUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RTPM_INVALID_CONTEXT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RTPM_NO_RESULT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RTPM_PCR_READ_INCOMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RTPM_UNSUPPORTED_CMD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RUNLEVEL_SWITCH_AGENT_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RUNLEVEL_SWITCH_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RUNLEVEL_SWITCH_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RXACT_COMMITTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RXACT_COMMIT_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RXACT_COMMIT_NECESSARY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RXACT_INVALID_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_RXACT_STATE_CREATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SAM_INIT_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SAM_NEED_BOOTKEY_FLOPPY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SAM_NEED_BOOTKEY_PASSWORD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SCRUB_DATA_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECCORE_INVALID_COMMAND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECONDARY_IC_PROVIDER_NOT_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECRET_TOO_LONG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECTION_NOT_EXTENDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECTION_NOT_IMAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECTION_PROTECTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECTION_TOO_BIG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_FILE_REPLACED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_INVALID_POLICY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_NOT_BASE_POLICY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_NOT_ENABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_NOT_SUPPLEMENTAL_POLICY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_PLATFORM_ID_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_POLICY_MISSING_ANTIROLLBACKVERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_POLICY_NOT_AUTHORIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_POLICY_NOT_SIGNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_POLICY_PUBLISHER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_POLICY_ROLLBACK_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_POLICY_UNKNOWN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_POLICY_UPGRADE_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_POLICY_VIOLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_REQUIRED_POLICY_FILE_MISSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECUREBOOT_ROLLBACK_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SECURITY_STREAM_IS_INCONSISTENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SEGMENT_NOTIFICATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SEMAPHORE_LIMIT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERIAL_COUNTER_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERIAL_MORE_WRITES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERIAL_NO_DEVICE_INITED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERVER_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERVER_HAS_OPEN_HANDLES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERVER_NOT_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERVER_SHUTDOWN_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERVER_SID_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERVER_UNAVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERVICES_FAILED_AUTOSTART

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SERVICE_NOTIFICATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SETMARK_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SEVERITY_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SEVERITY_INFORMATIONAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SEVERITY_SUCCESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SEVERITY_WARNING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SHARED_IRQ_BUSY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SHARED_POLICY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SHARE_UNAVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SHARING_PAUSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SHARING_VIOLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SHORT_NAMES_NOT_ENABLED_ON_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SHUTDOWN_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SINGLE_STEP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_CARD_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_CARD_NOT_AUTHENTICATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_CERT_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_CERT_REVOKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_IO_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_LOGON_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_NO_CARD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_NO_CERTIFICATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_NO_KEYSET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_NO_KEY_CONTAINER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_SILENT_CONTEXT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_SUBSYSTEM_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMARTCARD_WRONG_PIN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMB_BAD_CLUSTER_DIALECT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMB_GUEST_LOGON_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMB_NO_PREAUTH_INTEGRITY_HASH_OVERLAP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SMI_PRIMITIVE_INSTALLER_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SOME_NOT_MAPPED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SOURCE_ELEMENT_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_ALLOCATION_SIZE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_COMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_CORRUPT_METADATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_DRIVE_LOST_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_DRIVE_NOT_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_DRIVE_OPERATIONAL_STATE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_DRIVE_REDUNDANCY_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_DRIVE_SECTOR_SIZE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_DRIVE_SPLIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_DRT_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_ENCLOSURE_AWARE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_EXTENDED_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_FAULT_DOMAIN_TYPE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_INCONSISTENCY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_INTERLEAVE_LENGTH_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_LOG_NOT_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_MAP_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_NOT_ENOUGH_DRIVES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_NO_REDUNDANCY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_NUMBER_OF_COLUMNS_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_NUMBER_OF_DATA_COPIES_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_NUMBER_OF_GROUPS_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_PAUSE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_PROVISIONING_TYPE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_REPAIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_RESILIENCY_TYPE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_UNSUPPORTED_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_UPDATE_COLUMN_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPACES_WRITE_CACHE_SIZE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPARSE_NOT_ALLOWED_IN_TRANSACTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPECIAL_ACCOUNT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPECIAL_GROUP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SPECIAL_USER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STACK_BUFFER_OVERRUN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STACK_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STACK_OVERFLOW_READ

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STOPPED_ON_SYMLINK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STORAGE_LOST_DATA_PERSISTENCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STORAGE_TOPOLOGY_ID_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STOWED_EXCEPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STREAM_MINIVERSION_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STREAM_MINIVERSION_NOT_VALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_STRONG_CRYPTO_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SUCCESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SUSPEND_COUNT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_ERROR_NOT_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_ERROR_STORED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_NO_INITIATOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_RESERVATION_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_UNIT_ATTENTION_AVAILABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_UNIT_ATTENTION_CAPACITY_DATA_CHANGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_UNIT_ATTENTION_OPERATING_DEFINITION_CHANGED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_UNIT_ATTENTION_REGISTRATIONS_PREEMPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_UNIT_ATTENTION_RESERVATIONS_PREEMPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_UNIT_ATTENTION_RESERVATIONS_RELEASED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_VERSION_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SVHDX_WRONG_FILE_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_ACTIVATION_CONTEXT_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_ASSEMBLY_IS_NOT_A_DEPLOYMENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_ASSEMBLY_MISSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_ASSEMBLY_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_CANT_GEN_ACTCTX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_COMPONENT_STORE_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_CORRUPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_CORRUPT_ACTIVATION_STACK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_EARLY_DEACTIVATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_FILE_HASH_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_FILE_HASH_MISSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_FILE_NOT_PART_OF_ASSEMBLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_IDENTITIES_DIFFERENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_IDENTITY_DUPLICATE_ATTRIBUTE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_IDENTITY_PARSE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_INVALID_ACTCTXDATA_FORMAT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_INVALID_DEACTIVATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_INVALID_IDENTITY_ATTRIBUTE_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_INVALID_IDENTITY_ATTRIBUTE_VALUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_KEY_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_MANIFEST_FORMAT_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_MANIFEST_IDENTITY_SAME_BUT_CONTENTS_DIFFERENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_MANIFEST_PARSE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_MANIFEST_TOO_BIG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_MULTIPLE_DEACTIVATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_PROCESS_DEFAULT_ALREADY_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_PROCESS_TERMINATION_REQUESTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_RELEASE_ACTIVATION_CONTEXT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_SECTION_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_SETTING_NOT_REGISTERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_SYSTEM_DEFAULT_ACTIVATION_CONTEXT_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_THREAD_QUERIES_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_TRANSACTION_CLOSURE_INCOMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_VERSION_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SXS_WRONG_SECTION_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYMLINK_CLASS_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYNCHRONIZATION_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_DEVICE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_HIVE_TOO_LARGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_IMAGE_BAD_SIGNATURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_INTEGRITY_INVALID_POLICY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_INTEGRITY_POLICY_NOT_SIGNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_INTEGRITY_POLICY_VIOLATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_INTEGRITY_ROLLBACK_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_NEEDS_REMEDIATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_POWERSTATE_COMPLEX_TRANSITION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_POWERSTATE_TRANSITION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_PROCESS_TERMINATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_SYSTEM_SHUTDOWN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREADPOOL_FREE_LIBRARY_ON_COMPLETION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREADPOOL_HANDLE_EXCEPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREADPOOL_RELEASED_DURING_OPERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREADPOOL_RELEASE_MUTEX_ON_COMPLETION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREADPOOL_RELEASE_SEMAPHORE_ON_COMPLETION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREADPOOL_SET_EVENT_ON_COMPLETION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREAD_ALREADY_IN_SESSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREAD_ALREADY_IN_TASK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREAD_IS_TERMINATING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREAD_NOT_IN_PROCESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREAD_NOT_IN_SESSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_THREAD_WAS_SUSPENDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TIMER_NOT_CANCELED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TIMER_RESOLUTION_NOT_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TIMER_RESUME_IGNORED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TIME_DIFFERENCE_AT_DC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TM_IDENTITY_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TM_INITIALIZATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TM_VOLATILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOKEN_ALREADY_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_LATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_ADDRESSES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_COMMANDS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_CONTEXT_IDS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_GUIDS_REQUESTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_LINKS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_LUIDS_REQUESTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_NAMES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_NODES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_OPENED_FILES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_PAGING_FILES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_PRINCIPALS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_SECRETS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_SEGMENT_DESCRIPTORS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_SESSIONS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_SIDS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TOO_MANY_THREADS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_ACCESS_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_AREA_LOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_AUDITFAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_AUDITFAIL_SUCCESSFUL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_AUDITFAIL_UNSUCCESSFUL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_AUTH2FAIL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_AUTHFAIL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_AUTH_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BADCONTEXT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BADINDEX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BADTAG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_ATTRIBUTES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_COUNTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_DATASIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_DELEGATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_KEY_PROPERTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_LOCALITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_MIGRATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_MODE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_ORDINAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_PARAMETER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_PARAM_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_PRESENCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_SCHEME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_SIGNATURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_BAD_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_CLEAR_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_COMMAND_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_COMMAND_CANCELED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_CONTEXT_GAP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DAA_INPUT_DATA0

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DAA_INPUT_DATA1

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DAA_ISSUER_SETTINGS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DAA_ISSUER_VALIDITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DAA_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DAA_STAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DAA_TPM_SETTINGS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DAA_WRONG_W

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DEACTIVATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DECRYPT_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DEFEND_LOCK_RUNNING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DELEGATE_ADMIN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DELEGATE_FAMILY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DELEGATE_LOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DISABLED_CMD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DOING_SELFTEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_DUPLICATE_VHANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_EMBEDDED_COMMAND_BLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_EMBEDDED_COMMAND_UNSUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_ENCRYPT_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_ERROR_MASK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_FAIL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_FAILEDSELFTEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_FAMILYCOUNT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INAPPROPRIATE_ENC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INAPPROPRIATE_SIG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INSTALL_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INSUFFICIENT_BUFFER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INVALID_AUTHHANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INVALID_FAMILY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INVALID_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INVALID_KEYHANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INVALID_KEYUSAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INVALID_PCR_INFO

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INVALID_POSTINIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INVALID_RESOURCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_INVALID_STRUCTURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_IOERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_KEYNOTFOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_KEY_NOTSUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_KEY_OWNER_CONTROL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_MAXNVWRITES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_MA_AUTHORITY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_MA_DESTINATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_MA_SOURCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_MA_TICKET_SIGNATURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_MIGRATEFAIL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NEEDS_SELFTEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOCONTEXTSPACE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOOPERATOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOSPACE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOSRK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOTFIPS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOTLOCAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOTRESETABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOTSEALED_BLOB

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NOT_FULLWRITE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NO_ENDORSEMENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NO_NV_PERMISSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_NO_WRAP_TRANSPORT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_OWNER_CONTROL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_OWNER_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_PERMANENTEK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_PER_NOWRITE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_PPI_FUNCTION_UNSUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_READ_ONLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_REQUIRES_SIGN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_RESOURCEMISSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_RESOURCES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_RETRY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_SHA_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_SHA_THREAD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_SHORTRANDOM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_TOOMANYCONTEXTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_TOO_MANY_CONTEXTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_TRANSPORT_NOTEXCLUSIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_WRITE_LOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_WRONGPCRVAL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TPM_WRONG_ENTITYTYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTED_MAPPING_UNSUPPORTED_REMOTE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTIONAL_CONFLICT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTIONAL_OPEN_NOT_ALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTIONMANAGER_IDENTITY_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTIONMANAGER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTIONMANAGER_NOT_ONLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTIONMANAGER_RECOVERY_NAME_COLLISION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTIONS_NOT_FROZEN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTIONS_UNSUPPORTED_REMOTE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_ABORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_ALREADY_ABORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_ALREADY_COMMITTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_FREEZE_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_INTEGRITY_VIOLATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_INVALID_ID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_INVALID_MARSHALL_BUFFER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_INVALID_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_MUST_WRITETHROUGH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_NOT_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_NOT_ENLISTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_NOT_JOINED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_NOT_REQUESTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_NOT_ROOT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_NO_MATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_NO_RELEASE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_NO_SUPERIOR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_OBJECT_EXPIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_PROPAGATION_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_RECORD_TOO_LONG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_REQUEST_NOT_VALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_REQUIRED_PROMOTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_RESPONDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_RESPONSE_NOT_ENLISTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_SCOPE_CALLBACKS_NOT_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_SUPERIOR_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSACTION_TIMED_OUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSLATION_COMPLETE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRANSPORT_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRIM_READ_ZERO_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRUSTED_DOMAIN_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRUSTED_RELATIONSHIP_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TRUST_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TS_INCOMPATIBLE_SESSIONS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TS_VIDEO_SUBSYSTEM_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TXF_ATTRIBUTE_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TXF_DIR_NOT_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_TXF_METADATA_ALREADY_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNABLE_TO_DECOMMIT_VM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNABLE_TO_DELETE_SECTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNABLE_TO_FREE_VM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNABLE_TO_LOCK_MEDIA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNABLE_TO_UNLOAD_MEDIA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNDEFINED_CHARACTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNDEFINED_SCOPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNEXPECTED_IO_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNEXPECTED_MM_CREATE_ERR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNEXPECTED_MM_EXTEND_ERR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNEXPECTED_MM_MAP_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNEXPECTED_NETWORK_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNFINISHED_CONTEXT_DELETED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNHANDLED_EXCEPTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNKNOWN_REVISION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNMAPPABLE_CHARACTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNRECOGNIZED_MEDIA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNRECOGNIZED_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNSUCCESSFUL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNSUPPORTED_COMPRESSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNSUPPORTED_PREAUTH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNWIND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_UNWIND_CONSOLIDATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_USER2USER_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_USER_APC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_USER_DELETE_TRUST_QUOTA_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_USER_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_USER_MAPPED_FILE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_USER_SESSION_DELETED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VALIDATE_CONTINUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VALID_CATALOG_HASH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VALID_IMAGE_HASH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VALID_STRONG_CODE_HASH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VARIABLE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VDM_DISALLOWED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VDM_HARD_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VERIFIER_STOP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VERIFY_REQUIRED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHDSET_BACKING_STORAGE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_ALREADY_AT_OR_BELOW_MINIMUM_VIRTUAL_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_BITMAP_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_BLOCK_ALLOCATION_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_BLOCK_ALLOCATION_TABLE_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_CHANGE_TRACKING_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_CHILD_PARENT_ID_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_CHILD_PARENT_SIZE_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_CHILD_PARENT_TIMESTAMP_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_COULD_NOT_COMPUTE_MINIMUM_VIRTUAL_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_DIFFERENCING_CHAIN_CYCLE_DETECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_DIFFERENCING_CHAIN_ERROR_IN_PARENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_DRIVE_FOOTER_CHECKSUM_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_DRIVE_FOOTER_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_DRIVE_FOOTER_MISSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_FORMAT_UNKNOWN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_FORMAT_UNSUPPORTED_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_INVALID_BLOCK_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_INVALID_CHANGE_TRACKING_ID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_INVALID_FILE_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_INVALID_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_INVALID_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_INVALID_TYPE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_METADATA_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_METADATA_READ_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_METADATA_WRITE_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_MISSING_CHANGE_TRACKING_INFORMATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_PARENT_VHD_ACCESS_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_PARENT_VHD_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_RESIZE_WOULD_TRUNCATE_DATA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_SHARED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_SPARSE_HEADER_CHECKSUM_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_SPARSE_HEADER_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VHD_SPARSE_HEADER_UNSUPPORTED_VERSION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIDEO_DRIVER_DEBUG_REPORT_REQUEST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIDEO_HUNG_DISPLAY_DRIVER_THREAD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIDEO_HUNG_DISPLAY_DRIVER_THREAD_RECOVERED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_CHILD_GPA_PAGE_SET_CORRUPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_DUPLICATE_HANDLER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_EXCEEDED_KM_CONTEXT_COUNT_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_EXCEEDED_MBP_ENTRY_MAP_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_HANDLER_NOT_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_INVALID_CHILD_GPA_PAGE_SET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_INVALID_GPA_RANGE_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_INVALID_MEMORY_BLOCK_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_INVALID_MESSAGE_QUEUE_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_INVALID_NUMA_NODE_INDEX

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_INVALID_NUMA_SETTINGS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_INVALID_OBJECT_NAME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_INVALID_PPM_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_INVALID_PROCESSOR_STATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_KM_INTERFACE_ALREADY_INITIALIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MBPS_ARE_LOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MBP_ALREADY_LOCKED_USING_RESERVED_PAGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MBP_COUNT_EXCEEDED_LIMIT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MB_PROPERTY_ALREADY_SET_RESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MB_STILL_REFERENCED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MEMORY_BLOCK_LOCK_COUNT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MESSAGE_QUEUE_ALREADY_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MESSAGE_QUEUE_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MESSAGE_QUEUE_NAME_TOO_LONG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_MMIO_RANGE_DESTROYED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_NOTIFICATION_QUEUE_ALREADY_ASSOCIATED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_NO_MEMORY_BLOCK_NOTIFICATION_QUEUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_PAGE_RANGE_OVERFLOW

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_PARTITION_ALREADY_EXISTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_PARTITION_DOES_NOT_EXIST

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_PARTITION_NAME_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_PARTITION_NAME_TOO_LONG

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_QUEUE_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_REMOTE_NODE_PARENT_GPA_PAGES_USED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_RESERVE_PAGE_SET_IS_BEING_USED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_RESERVE_PAGE_SET_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_SAVED_STATE_CORRUPT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_SAVED_STATE_INCOMPATIBLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_SAVED_STATE_UNRECOGNIZED_ITEM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_STOP_PENDING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_TOO_MANY_HANDLERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_VIRTUAL_PROCESSOR_LIMIT_EXCEEDED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VID_VTL_ACCESS_DENIED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIRTDISK_DISK_ALREADY_OWNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIRTDISK_DISK_ONLINE_AND_WRITABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIRTDISK_NOT_VIRTUAL_DISK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIRTDISK_PROVIDER_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIRTDISK_UNSUPPORTED_DISK_SECTOR_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIRTUAL_CIRCUIT_CLOSED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIRTUAL_DISK_LIMITATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIRUS_DELETED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VIRUS_INFECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_ALL_DISKS_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_BAD_BOOT_DISK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DATABASE_FULL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DIFFERENT_SECTOR_SIZE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_CONFIGURATION_CORRUPTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_CONFIGURATION_NOT_IN_SYNC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_CONTAINS_NON_SIMPLE_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_DUPLICATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_DYNAMIC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_ID_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_LAST_VOTER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_LAYOUT_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_LAYOUT_NON_BASIC_BETWEEN_BASIC_PARTITIONS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_LAYOUT_NOT_CYLINDER_ALIGNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_LAYOUT_PARTITIONS_TOO_SMALL

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_LAYOUT_PRIMARY_BETWEEN_LOGICAL_PARTITIONS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_LAYOUT_TOO_MANY_PARTITIONS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_MISSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_NOT_EMPTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_NOT_ENOUGH_SPACE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_REVECTORING_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_SECTOR_SIZE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_SET_NOT_CONTAINED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_USED_BY_MULTIPLE_MEMBERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DISK_USED_BY_MULTIPLE_PLEXES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_DYNAMIC_DISK_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_EXTENT_ALREADY_USED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_EXTENT_NOT_CONTIGUOUS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_EXTENT_NOT_IN_PUBLIC_REGION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_EXTENT_NOT_SECTOR_ALIGNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_EXTENT_OVERLAPS_EBR_PARTITION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_EXTENT_VOLUME_LENGTHS_DO_NOT_MATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_FAULT_TOLERANT_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_INCOMPLETE_DISK_MIGRATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_INCOMPLETE_REGENERATION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_INTERLEAVE_LENGTH_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_MAXIMUM_REGISTERED_USERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_MEMBER_INDEX_DUPLICATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_MEMBER_INDEX_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_MEMBER_IN_SYNC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_MEMBER_MISSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_MEMBER_NOT_DETACHED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_MEMBER_REGENERATING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_MIRROR_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NOTIFICATION_RESET

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NOT_PRIMARY_PACK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NO_REGISTERED_USERS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NO_SUCH_USER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NO_VALID_LOG_COPIES

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NUMBER_OF_DISKS_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NUMBER_OF_DISKS_IN_MEMBER_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NUMBER_OF_DISKS_IN_PLEX_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NUMBER_OF_EXTENTS_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NUMBER_OF_MEMBERS_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_NUMBER_OF_PLEXES_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_CONFIG_OFFLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_CONFIG_ONLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_CONFIG_UPDATE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_DUPLICATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_HAS_QUORUM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_ID_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_LOG_UPDATE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_NAME_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_OFFLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PACK_WITHOUT_QUORUM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PARTITION_STYLE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PARTITION_UPDATE_FAILED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_INDEX_DUPLICATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_INDEX_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_IN_SYNC

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_LAST_ACTIVE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_MISSING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_NOT_RAID5

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_NOT_SIMPLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_NOT_SIMPLE_SPANNED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_REGENERATING

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PLEX_TYPE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_PRIMARY_PACK_PRESENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_RAID5_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_STRUCTURE_SIZE_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_TOO_MANY_NOTIFICATION_REQUESTS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_TRANSACTION_IN_PROGRESS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_UNEXPECTED_DISK_LAYOUT_CHANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_VOLUME_CONTAINS_MISSING_DISK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_VOLUME_ID_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_VOLUME_LENGTH_INVALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_VOLUME_LENGTH_NOT_SECTOR_SIZE_MULTIPLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_VOLUME_MIRRORED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_VOLUME_NOT_MIRRORED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_VOLUME_NOT_RETAINED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_VOLUME_OFFLINE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLMGR_VOLUME_RETAINED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLSNAP_ACTIVATION_TIMEOUT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLSNAP_BOOTFILE_NOT_VALID

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLSNAP_HIBERNATE_READY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLSNAP_PREPARE_HIBERNATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLUME_DIRTY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLUME_DISMOUNTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLUME_MOUNTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VOLUME_NOT_UPGRADED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VSM_DMA_PROTECTION_NOT_IN_USE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_VSM_NOT_INITIALIZED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAIT_0

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAIT_1

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAIT_2

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAIT_3

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAIT_63

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAIT_FOR_OPLOCK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAKE_SYSTEM

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAKE_SYSTEM_DEBUGGER

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAS_LOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WAS_UNLOCKED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WIM_NOT_BOOTABLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_ALREADY_DISABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_ALREADY_ENABLED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_GUID_DISCONNECTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_GUID_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_INSTANCE_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_ITEMID_NOT_FOUND

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_NOT_SUPPORTED

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_READ_ONLY

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_SET_FAILURE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WMI_TRY_AGAIN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WORKING_SET_LIMIT_RANGE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WORKING_SET_QUOTA

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WOW_ASSERTION

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WRONG_COMPARTMENT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WRONG_CREDENTIAL_HANDLE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WRONG_EFS

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WRONG_PASSWORD

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WRONG_PASSWORD_CORE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WRONG_VOLUME

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_BREAKPOINT

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_CONTINUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_CREATEWX86TIB

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_EXCEPTION_CHAIN

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_EXCEPTION_CONTINUE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_EXCEPTION_LASTCHANCE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_FLOAT_STACK_CHECK

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_INTERNAL_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_SINGLE_STEP

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_WX86_UNSIMULATE

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_XMLDSIG_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_XML_ENCODING_MISMATCH

*Constant*: `shared::ntdef::NTSTATUS`



## winapi::shared::ntstatus::STATUS_XML_PARSE_ERROR

*Constant*: `shared::ntdef::NTSTATUS`



