**ntapi > ntldr**

# Module: ntldr

## Contents

**Structs**

- [`DELAYLOAD_INFO`](#delayload_info)
- [`DELAYLOAD_PROC_DESCRIPTOR`](#delayload_proc_descriptor)
- [`LDRP_CSLIST`](#ldrp_cslist)
- [`LDRP_LOAD_CONTEXT`](#ldrp_load_context)
- [`LDR_DATA_TABLE_ENTRY`](#ldr_data_table_entry)
- [`LDR_DDAG_NODE`](#ldr_ddag_node)
- [`LDR_DEPENDENCY_RECORD`](#ldr_dependency_record)
- [`LDR_DLL_LOADED_NOTIFICATION_DATA`](#ldr_dll_loaded_notification_data)
- [`LDR_DLL_UNLOADED_NOTIFICATION_DATA`](#ldr_dll_unloaded_notification_data)
- [`LDR_ENUM_RESOURCE_ENTRY`](#ldr_enum_resource_entry)
- [`LDR_ENUM_RESOURCE_ENTRY_Path_s`](#ldr_enum_resource_entry_path_s)
- [`LDR_IMPORT_CALLBACK_INFO`](#ldr_import_callback_info)
- [`LDR_RESOURCE_INFO`](#ldr_resource_info)
- [`LDR_SECTION_INFO`](#ldr_section_info)
- [`LDR_SERVICE_TAG_RECORD`](#ldr_service_tag_record)
- [`LDR_VERIFY_IMAGE_INFO`](#ldr_verify_image_info)
- [`PS_MITIGATION_AUDIT_OPTIONS_MAP`](#ps_mitigation_audit_options_map)
- [`PS_MITIGATION_OPTIONS_MAP`](#ps_mitigation_options_map)
- [`PS_SYSTEM_DLL_INIT_BLOCK`](#ps_system_dll_init_block)
- [`RTL_PROCESS_MODULES`](#rtl_process_modules)
- [`RTL_PROCESS_MODULE_INFORMATION`](#rtl_process_module_information)
- [`RTL_PROCESS_MODULE_INFORMATION_EX`](#rtl_process_module_information_ex)

**Unions**

- [`DELAYLOAD_PROC_DESCRIPTOR_Description`](#delayload_proc_descriptor_description)
- [`LDR_DATA_TABLE_ENTRY_u1`](#ldr_data_table_entry_u1)
- [`LDR_DATA_TABLE_ENTRY_u2`](#ldr_data_table_entry_u2)
- [`LDR_DDAG_NODE_u`](#ldr_ddag_node_u)
- [`LDR_DLL_NOTIFICATION_DATA`](#ldr_dll_notification_data)
- [`LDR_ENUM_RESOURCE_ENTRY_Path`](#ldr_enum_resource_entry_path)

**Functions**

- [`LDR_IS_DATAFILE`](#ldr_is_datafile)
- [`LDR_IS_IMAGEMAPPING`](#ldr_is_imagemapping)
- [`LDR_IS_RESOURCE`](#ldr_is_resource)
- [`LdrAccessResource`](#ldraccessresource)
- [`LdrAddLoadAsDataTable`](#ldraddloadasdatatable)
- [`LdrAddRefDll`](#ldraddrefdll)
- [`LdrControlFlowGuardEnforced`](#ldrcontrolflowguardenforced)
- [`LdrDisableThreadCalloutsForDll`](#ldrdisablethreadcalloutsfordll)
- [`LdrEnumResources`](#ldrenumresources)
- [`LdrEnumerateLoadedModules`](#ldrenumerateloadedmodules)
- [`LdrFindEntryForAddress`](#ldrfindentryforaddress)
- [`LdrFindResourceDirectory_U`](#ldrfindresourcedirectory_u)
- [`LdrFindResource_U`](#ldrfindresource_u)
- [`LdrGetDllDirectory`](#ldrgetdlldirectory)
- [`LdrGetDllFullName`](#ldrgetdllfullname)
- [`LdrGetDllHandle`](#ldrgetdllhandle)
- [`LdrGetDllHandleByMapping`](#ldrgetdllhandlebymapping)
- [`LdrGetDllHandleByName`](#ldrgetdllhandlebyname)
- [`LdrGetDllHandleEx`](#ldrgetdllhandleex)
- [`LdrGetFileNameFromLoadAsDataTable`](#ldrgetfilenamefromloadasdatatable)
- [`LdrGetKnownDllSectionHandle`](#ldrgetknowndllsectionhandle)
- [`LdrGetProcedureAddress`](#ldrgetprocedureaddress)
- [`LdrGetProcedureAddressEx`](#ldrgetprocedureaddressex)
- [`LdrGetProcedureAddressForCaller`](#ldrgetprocedureaddressforcaller)
- [`LdrLoadDll`](#ldrloaddll)
- [`LdrLockLoaderLock`](#ldrlockloaderlock)
- [`LdrOpenImageFileOptionsKey`](#ldropenimagefileoptionskey)
- [`LdrProcessRelocationBlock`](#ldrprocessrelocationblock)
- [`LdrQueryImageFileExecutionOptions`](#ldrqueryimagefileexecutionoptions)
- [`LdrQueryImageFileExecutionOptionsEx`](#ldrqueryimagefileexecutionoptionsex)
- [`LdrQueryImageFileKeyOption`](#ldrqueryimagefilekeyoption)
- [`LdrQueryModuleServiceTags`](#ldrquerymoduleservicetags)
- [`LdrQueryProcessModuleInformation`](#ldrqueryprocessmoduleinformation)
- [`LdrRegisterDllNotification`](#ldrregisterdllnotification)
- [`LdrRelocateImage`](#ldrrelocateimage)
- [`LdrRelocateImageWithBias`](#ldrrelocateimagewithbias)
- [`LdrRemoveLoadAsDataTable`](#ldrremoveloadasdatatable)
- [`LdrResolveDelayLoadedAPI`](#ldrresolvedelayloadedapi)
- [`LdrResolveDelayLoadsFromDll`](#ldrresolvedelayloadsfromdll)
- [`LdrSetDefaultDllDirectories`](#ldrsetdefaultdlldirectories)
- [`LdrSetDllDirectory`](#ldrsetdlldirectory)
- [`LdrSetImplicitPathOptions`](#ldrsetimplicitpathoptions)
- [`LdrShutdownProcess`](#ldrshutdownprocess)
- [`LdrShutdownThread`](#ldrshutdownthread)
- [`LdrSystemDllInitBlock`](#ldrsystemdllinitblock)
- [`LdrUnloadDll`](#ldrunloaddll)
- [`LdrUnlockLoaderLock`](#ldrunlockloaderlock)
- [`LdrUnregisterDllNotification`](#ldrunregisterdllnotification)
- [`LdrVerifyImageMatchesChecksum`](#ldrverifyimagematcheschecksum)
- [`LdrVerifyImageMatchesChecksumEx`](#ldrverifyimagematcheschecksumex)
- [`LdrVerifyMappedImageMatchesChecksum`](#ldrverifymappedimagematcheschecksum)
- [`NAME_FROM_RESOURCE_ENTRY`](#name_from_resource_entry)

**Constants**

- [`LDRP_COMPAT_DATABASE_PROCESSED`](#ldrp_compat_database_processed)
- [`LDRP_COR_IMAGE`](#ldrp_cor_image)
- [`LDRP_CURRENT_LOAD`](#ldrp_current_load)
- [`LDRP_DEBUG_SYMBOLS_LOADED`](#ldrp_debug_symbols_loaded)
- [`LDRP_DONT_CALL_FOR_THREADS`](#ldrp_dont_call_for_threads)
- [`LDRP_DONT_RELOCATE`](#ldrp_dont_relocate)
- [`LDRP_DRIVER_DEPENDENT_DLL`](#ldrp_driver_dependent_dll)
- [`LDRP_ENTRY_INSERTED`](#ldrp_entry_inserted)
- [`LDRP_ENTRY_NATIVE`](#ldrp_entry_native)
- [`LDRP_ENTRY_PROCESSED`](#ldrp_entry_processed)
- [`LDRP_FAILED_BUILTIN_LOAD`](#ldrp_failed_builtin_load)
- [`LDRP_IMAGE_DLL`](#ldrp_image_dll)
- [`LDRP_IMAGE_NOT_AT_BASE`](#ldrp_image_not_at_base)
- [`LDRP_IMAGE_VERIFYING`](#ldrp_image_verifying)
- [`LDRP_LOAD_IN_PROGRESS`](#ldrp_load_in_progress)
- [`LDRP_MM_LOADED`](#ldrp_mm_loaded)
- [`LDRP_NON_PAGED_DEBUG_INFO`](#ldrp_non_paged_debug_info)
- [`LDRP_PACKAGED_BINARY`](#ldrp_packaged_binary)
- [`LDRP_PROCESS_ATTACH_CALLED`](#ldrp_process_attach_called)
- [`LDRP_REDIRECTED`](#ldrp_redirected)
- [`LDRP_STATIC_LINK`](#ldrp_static_link)
- [`LDRP_SYSTEM_MAPPED`](#ldrp_system_mapped)
- [`LDRP_UNLOAD_IN_PROGRESS`](#ldrp_unload_in_progress)
- [`LDR_ADDREF_DLL_PIN`](#ldr_addref_dll_pin)
- [`LDR_DLL_NOTIFICATION_REASON_LOADED`](#ldr_dll_notification_reason_loaded)
- [`LDR_DLL_NOTIFICATION_REASON_UNLOADED`](#ldr_dll_notification_reason_unloaded)
- [`LDR_GET_DLL_HANDLE_EX_PIN`](#ldr_get_dll_handle_ex_pin)
- [`LDR_GET_DLL_HANDLE_EX_UNCHANGED_REFCOUNT`](#ldr_get_dll_handle_ex_unchanged_refcount)
- [`LDR_GET_PROCEDURE_ADDRESS_DONT_RECORD_FORWARDER`](#ldr_get_procedure_address_dont_record_forwarder)
- [`LDR_LOCK_LOADER_LOCK_DISPOSITION_INVALID`](#ldr_lock_loader_lock_disposition_invalid)
- [`LDR_LOCK_LOADER_LOCK_DISPOSITION_LOCK_ACQUIRED`](#ldr_lock_loader_lock_disposition_lock_acquired)
- [`LDR_LOCK_LOADER_LOCK_DISPOSITION_LOCK_NOT_ACQUIRED`](#ldr_lock_loader_lock_disposition_lock_not_acquired)
- [`LDR_LOCK_LOADER_LOCK_FLAG_RAISE_ON_ERRORS`](#ldr_lock_loader_lock_flag_raise_on_errors)
- [`LDR_LOCK_LOADER_LOCK_FLAG_TRY_ONLY`](#ldr_lock_loader_lock_flag_try_only)
- [`LDR_UNLOCK_LOADER_LOCK_FLAG_RAISE_ON_ERRORS`](#ldr_unlock_loader_lock_flag_raise_on_errors)
- [`LdrModulesCondensed`](#ldrmodulescondensed)
- [`LdrModulesInitError`](#ldrmodulesiniterror)
- [`LdrModulesInitializing`](#ldrmodulesinitializing)
- [`LdrModulesMapped`](#ldrmodulesmapped)
- [`LdrModulesMapping`](#ldrmodulesmapping)
- [`LdrModulesMerged`](#ldrmodulesmerged)
- [`LdrModulesPlaceHolder`](#ldrmodulesplaceholder)
- [`LdrModulesReadyToInit`](#ldrmodulesreadytoinit)
- [`LdrModulesReadyToRun`](#ldrmodulesreadytorun)
- [`LdrModulesSnapError`](#ldrmodulessnaperror)
- [`LdrModulesSnapped`](#ldrmodulessnapped)
- [`LdrModulesSnapping`](#ldrmodulessnapping)
- [`LdrModulesUnloaded`](#ldrmodulesunloaded)
- [`LdrModulesUnloading`](#ldrmodulesunloading)
- [`LdrModulesWaitingForDependencies`](#ldrmoduleswaitingfordependencies)
- [`LoadReasonAsDataLoad`](#loadreasonasdataload)
- [`LoadReasonAsImageLoad`](#loadreasonasimageload)
- [`LoadReasonDelayloadDependency`](#loadreasondelayloaddependency)
- [`LoadReasonDynamicForwarderDependency`](#loadreasondynamicforwarderdependency)
- [`LoadReasonDynamicLoad`](#loadreasondynamicload)
- [`LoadReasonEnclaveDependency`](#loadreasonenclavedependency)
- [`LoadReasonEnclavePrimary`](#loadreasonenclaveprimary)
- [`LoadReasonStaticDependency`](#loadreasonstaticdependency)
- [`LoadReasonStaticForwarderDependency`](#loadreasonstaticforwarderdependency)
- [`LoadReasonUnknown`](#loadreasonunknown)
- [`RESOURCE_DATA_LEVEL`](#resource_data_level)
- [`RESOURCE_LANGUAGE_LEVEL`](#resource_language_level)
- [`RESOURCE_NAME_LEVEL`](#resource_name_level)
- [`RESOURCE_TYPE_LEVEL`](#resource_type_level)

**Type Aliases**

- [`LDR_DDAG_STATE`](#ldr_ddag_state)
- [`LDR_DLL_LOAD_REASON`](#ldr_dll_load_reason)
- [`PDELAYLOAD_FAILURE_DLL_CALLBACK`](#pdelayload_failure_dll_callback)
- [`PDELAYLOAD_FAILURE_SYSTEM_ROUTINE`](#pdelayload_failure_system_routine)
- [`PDELAYLOAD_INFO`](#pdelayload_info)
- [`PDELAYLOAD_PROC_DESCRIPTOR`](#pdelayload_proc_descriptor)
- [`PLDRP_CSLIST`](#pldrp_cslist)
- [`PLDR_DATA_TABLE_ENTRY`](#pldr_data_table_entry)
- [`PLDR_DDAG_NODE`](#pldr_ddag_node)
- [`PLDR_DEPENDENCY_RECORD`](#pldr_dependency_record)
- [`PLDR_DLL_LOADED_NOTIFICATION_DATA`](#pldr_dll_loaded_notification_data)
- [`PLDR_DLL_LOAD_REASON`](#pldr_dll_load_reason)
- [`PLDR_DLL_NOTIFICATION_DATA`](#pldr_dll_notification_data)
- [`PLDR_DLL_NOTIFICATION_FUNCTION`](#pldr_dll_notification_function)
- [`PLDR_DLL_UNLOADED_NOTIFICATION_DATA`](#pldr_dll_unloaded_notification_data)
- [`PLDR_ENUM_CALLBACK`](#pldr_enum_callback)
- [`PLDR_ENUM_RESOURCE_ENTRY`](#pldr_enum_resource_entry)
- [`PLDR_IMPORT_CALLBACK_INFO`](#pldr_import_callback_info)
- [`PLDR_IMPORT_MODULE_CALLBACK`](#pldr_import_module_callback)
- [`PLDR_INIT_ROUTINE`](#pldr_init_routine)
- [`PLDR_RESOURCE_INFO`](#pldr_resource_info)
- [`PLDR_SECTION_INFO`](#pldr_section_info)
- [`PLDR_SERVICE_TAG_RECORD`](#pldr_service_tag_record)
- [`PLDR_VERIFY_IMAGE_INFO`](#pldr_verify_image_info)
- [`PPS_MITIGATION_AUDIT_OPTIONS_MAP`](#pps_mitigation_audit_options_map)
- [`PPS_MITIGATION_OPTIONS_MAP`](#pps_mitigation_options_map)
- [`PPS_SYSTEM_DLL_INIT_BLOCK`](#pps_system_dll_init_block)
- [`PRTL_PROCESS_MODULES`](#prtl_process_modules)
- [`PRTL_PROCESS_MODULE_INFORMATION`](#prtl_process_module_information)
- [`PRTL_PROCESS_MODULE_INFORMATION_EX`](#prtl_process_module_information_ex)

---

## ntapi::ntldr::DELAYLOAD_INFO

*Struct*

**Fields:**
- `Size: winapi::shared::ntdef::ULONG`
- `DelayloadDescriptor: winapi::um::winnt::PCIMAGE_DELAYLOAD_DESCRIPTOR`
- `ThunkAddress: winapi::um::winnt::PIMAGE_THUNK_DATA`
- `TargetDllName: winapi::shared::ntdef::PCSTR`
- `TargetApiDescriptor: DELAYLOAD_PROC_DESCRIPTOR`
- `TargetModuleBase: winapi::shared::ntdef::PVOID`
- `Unused: winapi::shared::ntdef::PVOID`
- `LastError: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DELAYLOAD_INFO`



## ntapi::ntldr::DELAYLOAD_PROC_DESCRIPTOR

*Struct*

**Fields:**
- `ImportDescribedByName: winapi::shared::ntdef::ULONG`
- `Description: DELAYLOAD_PROC_DESCRIPTOR_Description`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DELAYLOAD_PROC_DESCRIPTOR`



## ntapi::ntldr::DELAYLOAD_PROC_DESCRIPTOR_Description

*Union*

**Fields:**
- `Name: winapi::shared::ntdef::PCSTR`
- `Ordinal: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DELAYLOAD_PROC_DESCRIPTOR_Description`



## ntapi::ntldr::LDRP_COMPAT_DATABASE_PROCESSED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_COR_IMAGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_CSLIST

*Struct*

**Fields:**
- `Tail: winapi::shared::ntdef::PSINGLE_LIST_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDRP_CSLIST`



## ntapi::ntldr::LDRP_CURRENT_LOAD

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_DEBUG_SYMBOLS_LOADED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_DONT_CALL_FOR_THREADS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_DONT_RELOCATE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_DRIVER_DEPENDENT_DLL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_ENTRY_INSERTED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_ENTRY_NATIVE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_ENTRY_PROCESSED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_FAILED_BUILTIN_LOAD

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_IMAGE_DLL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_IMAGE_NOT_AT_BASE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_IMAGE_VERIFYING

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_LOAD_CONTEXT

*Struct*

**Fields:**
- `BaseDllName: winapi::shared::ntdef::UNICODE_STRING`
- `somestruct: winapi::shared::ntdef::PVOID`
- `Flags: winapi::shared::ntdef::ULONG`
- `pstatus: *mut winapi::shared::ntdef::NTSTATUS`
- `ParentEntry: *mut LDR_DATA_TABLE_ENTRY`
- `Entry: *mut LDR_DATA_TABLE_ENTRY`
- `WorkQueueListEntry: winapi::shared::ntdef::LIST_ENTRY`
- `ReplacedEntry: *mut LDR_DATA_TABLE_ENTRY`
- `pvImports: *mut *mut LDR_DATA_TABLE_ENTRY`
- `ImportDllCount: winapi::shared::ntdef::ULONG`
- `TaskCount: winapi::shared::ntdef::LONG`
- `pvIAT: winapi::shared::ntdef::PVOID`
- `SizeOfIAT: winapi::shared::ntdef::ULONG`
- `CurrentDll: winapi::shared::ntdef::ULONG`
- `piid: winapi::um::winnt::PIMAGE_IMPORT_DESCRIPTOR`
- `OriginalIATProtect: winapi::shared::ntdef::ULONG`
- `GuardCFCheckFunctionPointer: winapi::shared::ntdef::PVOID`
- `pGuardCFCheckFunctionPointer: *mut winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDRP_LOAD_CONTEXT`



## ntapi::ntldr::LDRP_LOAD_IN_PROGRESS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_MM_LOADED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_NON_PAGED_DEBUG_INFO

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_PACKAGED_BINARY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_PROCESS_ATTACH_CALLED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_REDIRECTED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_STATIC_LINK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_SYSTEM_MAPPED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDRP_UNLOAD_IN_PROGRESS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_ADDREF_DLL_PIN

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_DATA_TABLE_ENTRY

*Struct*

**Fields:**
- `InLoadOrderLinks: winapi::shared::ntdef::LIST_ENTRY`
- `InMemoryOrderLinks: winapi::shared::ntdef::LIST_ENTRY`
- `u1: LDR_DATA_TABLE_ENTRY_u1`
- `DllBase: winapi::shared::ntdef::PVOID`
- `EntryPoint: PLDR_INIT_ROUTINE`
- `SizeOfImage: winapi::shared::ntdef::ULONG`
- `FullDllName: winapi::shared::ntdef::UNICODE_STRING`
- `BaseDllName: winapi::shared::ntdef::UNICODE_STRING`
- `u2: LDR_DATA_TABLE_ENTRY_u2`
- `ObsoleteLoadCount: winapi::shared::ntdef::USHORT`
- `TlsIndex: winapi::shared::ntdef::USHORT`
- `HashLinks: winapi::shared::ntdef::LIST_ENTRY`
- `TimeDateStamp: winapi::shared::ntdef::ULONG`
- `EntryPointActivationContext: *mut winapi::um::winnt::ACTIVATION_CONTEXT`
- `Lock: winapi::shared::ntdef::PVOID`
- `DdagNode: PLDR_DDAG_NODE`
- `NodeModuleLink: winapi::shared::ntdef::LIST_ENTRY`
- `LoadContext: *mut LDRP_LOAD_CONTEXT`
- `ParentDllBase: winapi::shared::ntdef::PVOID`
- `SwitchBackContext: winapi::shared::ntdef::PVOID`
- `BaseAddressIndexNode: winapi::shared::ntdef::RTL_BALANCED_NODE`
- `MappingInfoIndexNode: winapi::shared::ntdef::RTL_BALANCED_NODE`
- `OriginalBase: winapi::shared::basetsd::ULONG_PTR`
- `LoadTime: winapi::shared::ntdef::LARGE_INTEGER`
- `BaseNameHashValue: winapi::shared::ntdef::ULONG`
- `LoadReason: LDR_DLL_LOAD_REASON`
- `ImplicitPathOptions: winapi::shared::ntdef::ULONG`
- `ReferenceCount: winapi::shared::ntdef::ULONG`
- `DependentLoadFlags: winapi::shared::ntdef::ULONG`
- `SigningLevel: winapi::shared::ntdef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DATA_TABLE_ENTRY`



## ntapi::ntldr::LDR_DATA_TABLE_ENTRY_u1

*Union*

**Fields:**
- `InInitializationOrderLinks: winapi::shared::ntdef::LIST_ENTRY`
- `InProgressLinks: winapi::shared::ntdef::LIST_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DATA_TABLE_ENTRY_u1`



## ntapi::ntldr::LDR_DATA_TABLE_ENTRY_u2

*Union*

**Fields:**
- `FlagGroup: [winapi::shared::ntdef::UCHAR; 4]`
- `Flags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn PackagedBinary(self: &Self) -> ULONG`
- `fn set_PackagedBinary(self: & mut Self, val: ULONG)`
- `fn MarkedForRemoval(self: &Self) -> ULONG`
- `fn set_MarkedForRemoval(self: & mut Self, val: ULONG)`
- `fn ImageDll(self: &Self) -> ULONG`
- `fn set_ImageDll(self: & mut Self, val: ULONG)`
- `fn LoadNotificationsSent(self: &Self) -> ULONG`
- `fn set_LoadNotificationsSent(self: & mut Self, val: ULONG)`
- `fn TelemetryEntryProcessed(self: &Self) -> ULONG`
- `fn set_TelemetryEntryProcessed(self: & mut Self, val: ULONG)`
- `fn ProcessStaticImport(self: &Self) -> ULONG`
- `fn set_ProcessStaticImport(self: & mut Self, val: ULONG)`
- `fn InLegacyLists(self: &Self) -> ULONG`
- `fn set_InLegacyLists(self: & mut Self, val: ULONG)`
- `fn InIndexes(self: &Self) -> ULONG`
- `fn set_InIndexes(self: & mut Self, val: ULONG)`
- `fn ShimDll(self: &Self) -> ULONG`
- `fn set_ShimDll(self: & mut Self, val: ULONG)`
- `fn InExceptionTable(self: &Self) -> ULONG`
- `fn set_InExceptionTable(self: & mut Self, val: ULONG)`
- `fn ReservedFlags1(self: &Self) -> ULONG`
- `fn set_ReservedFlags1(self: & mut Self, val: ULONG)`
- `fn LoadInProgress(self: &Self) -> ULONG`
- `fn set_LoadInProgress(self: & mut Self, val: ULONG)`
- `fn LoadConfigProcessed(self: &Self) -> ULONG`
- `fn set_LoadConfigProcessed(self: & mut Self, val: ULONG)`
- `fn EntryProcessed(self: &Self) -> ULONG`
- `fn set_EntryProcessed(self: & mut Self, val: ULONG)`
- `fn ProtectDelayLoad(self: &Self) -> ULONG`
- `fn set_ProtectDelayLoad(self: & mut Self, val: ULONG)`
- `fn ReservedFlags3(self: &Self) -> ULONG`
- `fn set_ReservedFlags3(self: & mut Self, val: ULONG)`
- `fn DontCallForThreads(self: &Self) -> ULONG`
- `fn set_DontCallForThreads(self: & mut Self, val: ULONG)`
- `fn ProcessAttachCalled(self: &Self) -> ULONG`
- `fn set_ProcessAttachCalled(self: & mut Self, val: ULONG)`
- `fn ProcessAttachFailed(self: &Self) -> ULONG`
- `fn set_ProcessAttachFailed(self: & mut Self, val: ULONG)`
- `fn CorDeferredValidate(self: &Self) -> ULONG`
- `fn set_CorDeferredValidate(self: & mut Self, val: ULONG)`
- `fn CorImage(self: &Self) -> ULONG`
- `fn set_CorImage(self: & mut Self, val: ULONG)`
- `fn DontRelocate(self: &Self) -> ULONG`
- `fn set_DontRelocate(self: & mut Self, val: ULONG)`
- `fn CorILOnly(self: &Self) -> ULONG`
- `fn set_CorILOnly(self: & mut Self, val: ULONG)`
- `fn ReservedFlags5(self: &Self) -> ULONG`
- `fn set_ReservedFlags5(self: & mut Self, val: ULONG)`
- `fn Redirected(self: &Self) -> ULONG`
- `fn set_Redirected(self: & mut Self, val: ULONG)`
- `fn ReservedFlags6(self: &Self) -> ULONG`
- `fn set_ReservedFlags6(self: & mut Self, val: ULONG)`
- `fn CompatDatabaseProcessed(self: &Self) -> ULONG`
- `fn set_CompatDatabaseProcessed(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DATA_TABLE_ENTRY_u2`



## ntapi::ntldr::LDR_DDAG_NODE

*Struct*

**Fields:**
- `Modules: winapi::shared::ntdef::LIST_ENTRY`
- `ServiceTagList: PLDR_SERVICE_TAG_RECORD`
- `LoadCount: winapi::shared::ntdef::ULONG`
- `LoadWhileUnloadingCount: winapi::shared::ntdef::ULONG`
- `LowestLink: winapi::shared::ntdef::ULONG`
- `u: LDR_DDAG_NODE_u`
- `IncomingDependencies: LDRP_CSLIST`
- `State: LDR_DDAG_STATE`
- `CondenseLink: winapi::shared::ntdef::SINGLE_LIST_ENTRY`
- `PreorderNumber: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DDAG_NODE`



## ntapi::ntldr::LDR_DDAG_NODE_u

*Union*

**Fields:**
- `Dependencies: LDRP_CSLIST`
- `RemovalLink: winapi::shared::ntdef::SINGLE_LIST_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DDAG_NODE_u`



## ntapi::ntldr::LDR_DDAG_STATE

*Type Alias*: `u32`



## ntapi::ntldr::LDR_DEPENDENCY_RECORD

*Struct*

**Fields:**
- `DependencyLink: winapi::shared::ntdef::SINGLE_LIST_ENTRY`
- `DependencyNode: PLDR_DDAG_NODE`
- `IncomingDependencyLink: winapi::shared::ntdef::SINGLE_LIST_ENTRY`
- `IncomingDependencyNode: PLDR_DDAG_NODE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DEPENDENCY_RECORD`



## ntapi::ntldr::LDR_DLL_LOADED_NOTIFICATION_DATA

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `FullDllName: winapi::shared::ntdef::PUNICODE_STRING`
- `BaseDllName: winapi::shared::ntdef::PUNICODE_STRING`
- `DllBase: winapi::shared::ntdef::PVOID`
- `SizeOfImage: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DLL_LOADED_NOTIFICATION_DATA`



## ntapi::ntldr::LDR_DLL_LOAD_REASON

*Type Alias*: `u32`



## ntapi::ntldr::LDR_DLL_NOTIFICATION_DATA

*Union*

**Fields:**
- `Loaded: LDR_DLL_LOADED_NOTIFICATION_DATA`
- `Unloaded: LDR_DLL_UNLOADED_NOTIFICATION_DATA`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DLL_NOTIFICATION_DATA`



## ntapi::ntldr::LDR_DLL_NOTIFICATION_REASON_LOADED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_DLL_NOTIFICATION_REASON_UNLOADED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_DLL_UNLOADED_NOTIFICATION_DATA

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `FullDllName: winapi::shared::ntdef::PCUNICODE_STRING`
- `BaseDllName: winapi::shared::ntdef::PCUNICODE_STRING`
- `DllBase: winapi::shared::ntdef::PVOID`
- `SizeOfImage: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DLL_UNLOADED_NOTIFICATION_DATA`



## ntapi::ntldr::LDR_ENUM_RESOURCE_ENTRY

*Struct*

**Fields:**
- `Path: [LDR_ENUM_RESOURCE_ENTRY_Path; 3]`
- `Data: winapi::shared::ntdef::PVOID`
- `Size: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_ENUM_RESOURCE_ENTRY`



## ntapi::ntldr::LDR_ENUM_RESOURCE_ENTRY_Path

*Union*

**Fields:**
- `NameOrId: winapi::shared::basetsd::ULONG_PTR`
- `Name: winapi::um::winnt::PIMAGE_RESOURCE_DIRECTORY_STRING`
- `s: LDR_ENUM_RESOURCE_ENTRY_Path_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_ENUM_RESOURCE_ENTRY_Path`



## ntapi::ntldr::LDR_ENUM_RESOURCE_ENTRY_Path_s

*Struct*

**Fields:**
- `Id: winapi::shared::ntdef::USHORT`
- `NameIsPresent: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_ENUM_RESOURCE_ENTRY_Path_s`



## ntapi::ntldr::LDR_GET_DLL_HANDLE_EX_PIN

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_GET_DLL_HANDLE_EX_UNCHANGED_REFCOUNT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_GET_PROCEDURE_ADDRESS_DONT_RECORD_FORWARDER

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_IMPORT_CALLBACK_INFO

*Struct*

**Fields:**
- `ImportCallbackRoutine: PLDR_IMPORT_MODULE_CALLBACK`
- `ImportCallbackParameter: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_IMPORT_CALLBACK_INFO`



## ntapi::ntldr::LDR_IS_DATAFILE

*Function*

```rust
fn LDR_IS_DATAFILE(DllHandle: winapi::shared::basetsd::ULONG_PTR) -> bool
```



## ntapi::ntldr::LDR_IS_IMAGEMAPPING

*Function*

```rust
fn LDR_IS_IMAGEMAPPING(DllHandle: winapi::shared::basetsd::ULONG_PTR) -> bool
```



## ntapi::ntldr::LDR_IS_RESOURCE

*Function*

```rust
fn LDR_IS_RESOURCE(DllHandle: winapi::shared::basetsd::ULONG_PTR) -> bool
```



## ntapi::ntldr::LDR_LOCK_LOADER_LOCK_DISPOSITION_INVALID

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_LOCK_LOADER_LOCK_DISPOSITION_LOCK_ACQUIRED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_LOCK_LOADER_LOCK_DISPOSITION_LOCK_NOT_ACQUIRED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_LOCK_LOADER_LOCK_FLAG_RAISE_ON_ERRORS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_LOCK_LOADER_LOCK_FLAG_TRY_ONLY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_RESOURCE_INFO

*Struct*

**Fields:**
- `Type: winapi::shared::basetsd::ULONG_PTR`
- `Name: winapi::shared::basetsd::ULONG_PTR`
- `Language: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_RESOURCE_INFO`



## ntapi::ntldr::LDR_SECTION_INFO

*Struct*

**Fields:**
- `SectionHandle: winapi::shared::ntdef::HANDLE`
- `DesiredAccess: winapi::um::winnt::ACCESS_MASK`
- `ObjA: winapi::shared::ntdef::POBJECT_ATTRIBUTES`
- `SectionPageProtection: winapi::shared::ntdef::ULONG`
- `AllocationAttributes: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_SECTION_INFO`



## ntapi::ntldr::LDR_SERVICE_TAG_RECORD

*Struct*

**Fields:**
- `Next: *mut LDR_SERVICE_TAG_RECORD`
- `ServiceTag: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_SERVICE_TAG_RECORD`



## ntapi::ntldr::LDR_UNLOCK_LOADER_LOCK_FLAG_RAISE_ON_ERRORS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::LDR_VERIFY_IMAGE_INFO

*Struct*

**Fields:**
- `Size: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `CallbackInfo: LDR_IMPORT_CALLBACK_INFO`
- `SectionInfo: LDR_SECTION_INFO`
- `ImageCharacteristics: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_VERIFY_IMAGE_INFO`



## ntapi::ntldr::LdrAccessResource

*Function*

```rust
fn LdrAccessResource(DllHandle: PVOID, ResourceDataEntry: PIMAGE_RESOURCE_DATA_ENTRY, ResourceBuffer: *mut PVOID, ResourceLength: *mut ULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrAddLoadAsDataTable

*Function*

```rust
fn LdrAddLoadAsDataTable(Module: PVOID, FilePath: PWSTR, Size: SIZE_T, Handle: HANDLE) -> NTSTATUS
```



## ntapi::ntldr::LdrAddRefDll

*Function*

```rust
fn LdrAddRefDll(Flags: ULONG, DllHandle: PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrControlFlowGuardEnforced

*Function*

```rust
fn LdrControlFlowGuardEnforced() -> BOOLEAN
```



## ntapi::ntldr::LdrDisableThreadCalloutsForDll

*Function*

```rust
fn LdrDisableThreadCalloutsForDll(DllImageBase: PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrEnumResources

*Function*

```rust
fn LdrEnumResources(DllHandle: PVOID, ResourceInfo: PLDR_RESOURCE_INFO, Level: ULONG, ResourceCount: *mut ULONG, Resources: PLDR_ENUM_RESOURCE_ENTRY) -> NTSTATUS
```



## ntapi::ntldr::LdrEnumerateLoadedModules

*Function*

```rust
fn LdrEnumerateLoadedModules(ReservedFlag: BOOLEAN, EnumProc: PLDR_ENUM_CALLBACK, Context: PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrFindEntryForAddress

*Function*

```rust
fn LdrFindEntryForAddress(DllHandle: PVOID, Entry: *mut PLDR_DATA_TABLE_ENTRY) -> NTSTATUS
```



## ntapi::ntldr::LdrFindResourceDirectory_U

*Function*

```rust
fn LdrFindResourceDirectory_U(DllHandle: PVOID, ResourceInfo: PLDR_RESOURCE_INFO, Level: ULONG, ResourceDirectory: *mut PIMAGE_RESOURCE_DIRECTORY) -> NTSTATUS
```



## ntapi::ntldr::LdrFindResource_U

*Function*

```rust
fn LdrFindResource_U(DllHandle: PVOID, ResourceInfo: PLDR_RESOURCE_INFO, Level: ULONG, ResourceDataEntry: *mut PIMAGE_RESOURCE_DATA_ENTRY) -> NTSTATUS
```



## ntapi::ntldr::LdrGetDllDirectory

*Function*

```rust
fn LdrGetDllDirectory(DllDirectory: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntldr::LdrGetDllFullName

*Function*

```rust
fn LdrGetDllFullName(DllHandle: PVOID, FullDllName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntldr::LdrGetDllHandle

*Function*

```rust
fn LdrGetDllHandle(DllPath: PWSTR, DllCharacteristics: PULONG, DllName: PUNICODE_STRING, DllHandle: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrGetDllHandleByMapping

*Function*

```rust
fn LdrGetDllHandleByMapping(BaseAddress: PVOID, DllHandle: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrGetDllHandleByName

*Function*

```rust
fn LdrGetDllHandleByName(BaseDllName: PUNICODE_STRING, FullDllName: PUNICODE_STRING, DllHandle: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrGetDllHandleEx

*Function*

```rust
fn LdrGetDllHandleEx(Flags: ULONG, DllPath: PWSTR, DllCharacteristics: PULONG, DllName: PUNICODE_STRING, DllHandle: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrGetFileNameFromLoadAsDataTable

*Function*

```rust
fn LdrGetFileNameFromLoadAsDataTable(Module: PVOID, pFileNamePrt: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrGetKnownDllSectionHandle

*Function*

```rust
fn LdrGetKnownDllSectionHandle(DllName: PCWSTR, KnownDlls32: BOOLEAN, Section: PHANDLE) -> NTSTATUS
```



## ntapi::ntldr::LdrGetProcedureAddress

*Function*

```rust
fn LdrGetProcedureAddress(DllHandle: PVOID, ProcedureName: PANSI_STRING, ProcedureNumber: ULONG, ProcedureAddress: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrGetProcedureAddressEx

*Function*

```rust
fn LdrGetProcedureAddressEx(DllHandle: PVOID, ProcedureName: PANSI_STRING, ProcedureNumber: ULONG, ProcedureAddress: *mut PVOID, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrGetProcedureAddressForCaller

*Function*

```rust
fn LdrGetProcedureAddressForCaller(DllHandle: PVOID, ProcedureName: PANSI_STRING, ProcedureNumber: ULONG, ProcedureAddress: *mut PVOID, Flags: ULONG, Callback: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrLoadDll

*Function*

```rust
fn LdrLoadDll(DllPath: PWSTR, DllCharacteristics: PULONG, DllName: PUNICODE_STRING, DllHandle: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrLockLoaderLock

*Function*

```rust
fn LdrLockLoaderLock(Flags: ULONG, Disposition: *mut ULONG, Cookie: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrModulesCondensed

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesInitError

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesInitializing

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesMapped

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesMapping

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesMerged

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesPlaceHolder

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesReadyToInit

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesReadyToRun

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesSnapError

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesSnapped

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesSnapping

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesUnloaded

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesUnloading

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrModulesWaitingForDependencies

*Constant*: `LDR_DDAG_STATE`



## ntapi::ntldr::LdrOpenImageFileOptionsKey

*Function*

```rust
fn LdrOpenImageFileOptionsKey(SubKey: PUNICODE_STRING, Wow64: BOOLEAN, NewKeyHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntldr::LdrProcessRelocationBlock

*Function*

```rust
fn LdrProcessRelocationBlock(VA: ULONG_PTR, SizeOfBlock: ULONG, NextOffset: PUSHORT, Diff: LONG_PTR) -> PIMAGE_BASE_RELOCATION
```



## ntapi::ntldr::LdrQueryImageFileExecutionOptions

*Function*

```rust
fn LdrQueryImageFileExecutionOptions(SubKey: PUNICODE_STRING, ValueName: PCWSTR, ValueSize: ULONG, Buffer: PVOID, BufferSize: ULONG, ReturnedLength: PULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrQueryImageFileExecutionOptionsEx

*Function*

```rust
fn LdrQueryImageFileExecutionOptionsEx(SubKey: PUNICODE_STRING, ValueName: PCWSTR, Type: ULONG, Buffer: PVOID, BufferSize: ULONG, ReturnedLength: PULONG, Wow64: BOOLEAN) -> NTSTATUS
```



## ntapi::ntldr::LdrQueryImageFileKeyOption

*Function*

```rust
fn LdrQueryImageFileKeyOption(KeyHandle: HANDLE, ValueName: PCWSTR, Type: ULONG, Buffer: PVOID, BufferSize: ULONG, ReturnedLength: PULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrQueryModuleServiceTags

*Function*

```rust
fn LdrQueryModuleServiceTags(DllHandle: PVOID, ServiceTagBuffer: PULONG, BufferSize: PULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrQueryProcessModuleInformation

*Function*

```rust
fn LdrQueryProcessModuleInformation(ModuleInformation: PRTL_PROCESS_MODULES, Size: ULONG, ReturnedSize: PULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrRegisterDllNotification

*Function*

```rust
fn LdrRegisterDllNotification(Flags: ULONG, NotificationFunction: PLDR_DLL_NOTIFICATION_FUNCTION, Context: PVOID, Cookie: *mut PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrRelocateImage

*Function*

```rust
fn LdrRelocateImage(NewBase: PVOID, LoaderName: PSTR, Success: NTSTATUS, Conflict: NTSTATUS, Invalid: NTSTATUS) -> NTSTATUS
```



## ntapi::ntldr::LdrRelocateImageWithBias

*Function*

```rust
fn LdrRelocateImageWithBias(NewBase: PVOID, Bias: LONGLONG, LoaderName: PSTR, Success: NTSTATUS, Conflict: NTSTATUS, Invalid: NTSTATUS) -> NTSTATUS
```



## ntapi::ntldr::LdrRemoveLoadAsDataTable

*Function*

```rust
fn LdrRemoveLoadAsDataTable(InitModule: PVOID, BaseModule: *mut PVOID, Size: PSIZE_T, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrResolveDelayLoadedAPI

*Function*

```rust
fn LdrResolveDelayLoadedAPI(ParentModuleBase: PVOID, DelayloadDescriptor: PCIMAGE_DELAYLOAD_DESCRIPTOR, FailureDllHook: PDELAYLOAD_FAILURE_DLL_CALLBACK, FailureSystemHook: PDELAYLOAD_FAILURE_SYSTEM_ROUTINE, ThunkAddress: PIMAGE_THUNK_DATA, Flags: ULONG) -> PVOID
```



## ntapi::ntldr::LdrResolveDelayLoadsFromDll

*Function*

```rust
fn LdrResolveDelayLoadsFromDll(ParentBase: PVOID, TargetDllName: PCSTR, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrSetDefaultDllDirectories

*Function*

```rust
fn LdrSetDefaultDllDirectories(DirectoryFlags: ULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrSetDllDirectory

*Function*

```rust
fn LdrSetDllDirectory(DllDirectory: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntldr::LdrSetImplicitPathOptions

*Function*

```rust
fn LdrSetImplicitPathOptions(ImplicitPathOptions: ULONG) -> NTSTATUS
```



## ntapi::ntldr::LdrShutdownProcess

*Function*

```rust
fn LdrShutdownProcess() -> NTSTATUS
```



## ntapi::ntldr::LdrShutdownThread

*Function*

```rust
fn LdrShutdownThread() -> NTSTATUS
```



## ntapi::ntldr::LdrSystemDllInitBlock

*Function*

```rust
fn LdrSystemDllInitBlock() -> PPS_SYSTEM_DLL_INIT_BLOCK
```



## ntapi::ntldr::LdrUnloadDll

*Function*

```rust
fn LdrUnloadDll(DllHandle: PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrUnlockLoaderLock

*Function*

```rust
fn LdrUnlockLoaderLock(Flags: ULONG, Cookie: PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrUnregisterDllNotification

*Function*

```rust
fn LdrUnregisterDllNotification(Cookie: PVOID) -> NTSTATUS
```



## ntapi::ntldr::LdrVerifyImageMatchesChecksum

*Function*

```rust
fn LdrVerifyImageMatchesChecksum(ImageFileHandle: HANDLE, ImportCallbackRoutine: PLDR_IMPORT_MODULE_CALLBACK, ImportCallbackParameter: PVOID, ImageCharacteristics: PUSHORT) -> NTSTATUS
```



## ntapi::ntldr::LdrVerifyImageMatchesChecksumEx

*Function*

```rust
fn LdrVerifyImageMatchesChecksumEx(ImageFileHandle: HANDLE, VerifyInfo: PLDR_VERIFY_IMAGE_INFO) -> NTSTATUS
```



## ntapi::ntldr::LdrVerifyMappedImageMatchesChecksum

*Function*

```rust
fn LdrVerifyMappedImageMatchesChecksum(BaseAddress: PVOID, NumberOfBytes: SIZE_T, FileLength: ULONG) -> BOOLEAN
```



## ntapi::ntldr::LoadReasonAsDataLoad

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::LoadReasonAsImageLoad

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::LoadReasonDelayloadDependency

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::LoadReasonDynamicForwarderDependency

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::LoadReasonDynamicLoad

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::LoadReasonEnclaveDependency

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::LoadReasonEnclavePrimary

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::LoadReasonStaticDependency

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::LoadReasonStaticForwarderDependency

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::LoadReasonUnknown

*Constant*: `LDR_DLL_LOAD_REASON`



## ntapi::ntldr::NAME_FROM_RESOURCE_ENTRY

*Function*

```rust
fn NAME_FROM_RESOURCE_ENTRY(RootDirectory: winapi::um::winnt::PIMAGE_RESOURCE_DIRECTORY, Entry: &winapi::um::winnt::IMAGE_RESOURCE_DIRECTORY_ENTRY) -> usize
```



## ntapi::ntldr::PDELAYLOAD_FAILURE_DLL_CALLBACK

*Type Alias*: `Option<fn(...)>`



## ntapi::ntldr::PDELAYLOAD_FAILURE_SYSTEM_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntldr::PDELAYLOAD_INFO

*Type Alias*: `*mut DELAYLOAD_INFO`



## ntapi::ntldr::PDELAYLOAD_PROC_DESCRIPTOR

*Type Alias*: `*mut DELAYLOAD_PROC_DESCRIPTOR`



## ntapi::ntldr::PLDRP_CSLIST

*Type Alias*: `*mut LDRP_CSLIST`



## ntapi::ntldr::PLDR_DATA_TABLE_ENTRY

*Type Alias*: `*mut LDR_DATA_TABLE_ENTRY`



## ntapi::ntldr::PLDR_DDAG_NODE

*Type Alias*: `*mut LDR_DDAG_NODE`



## ntapi::ntldr::PLDR_DEPENDENCY_RECORD

*Type Alias*: `*mut LDR_DEPENDENCY_RECORD`



## ntapi::ntldr::PLDR_DLL_LOADED_NOTIFICATION_DATA

*Type Alias*: `*mut LDR_DLL_LOADED_NOTIFICATION_DATA`



## ntapi::ntldr::PLDR_DLL_LOAD_REASON

*Type Alias*: `*mut LDR_DLL_LOAD_REASON`



## ntapi::ntldr::PLDR_DLL_NOTIFICATION_DATA

*Type Alias*: `*mut LDR_DLL_NOTIFICATION_DATA`



## ntapi::ntldr::PLDR_DLL_NOTIFICATION_FUNCTION

*Type Alias*: `Option<fn(...)>`



## ntapi::ntldr::PLDR_DLL_UNLOADED_NOTIFICATION_DATA

*Type Alias*: `*mut LDR_DLL_UNLOADED_NOTIFICATION_DATA`



## ntapi::ntldr::PLDR_ENUM_CALLBACK

*Type Alias*: `Option<fn(...)>`



## ntapi::ntldr::PLDR_ENUM_RESOURCE_ENTRY

*Type Alias*: `*mut LDR_ENUM_RESOURCE_ENTRY`



## ntapi::ntldr::PLDR_IMPORT_CALLBACK_INFO

*Type Alias*: `*mut LDR_IMPORT_CALLBACK_INFO`



## ntapi::ntldr::PLDR_IMPORT_MODULE_CALLBACK

*Type Alias*: `Option<fn(...)>`



## ntapi::ntldr::PLDR_INIT_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntldr::PLDR_RESOURCE_INFO

*Type Alias*: `*mut LDR_RESOURCE_INFO`



## ntapi::ntldr::PLDR_SECTION_INFO

*Type Alias*: `*mut LDR_SECTION_INFO`



## ntapi::ntldr::PLDR_SERVICE_TAG_RECORD

*Type Alias*: `*mut LDR_SERVICE_TAG_RECORD`



## ntapi::ntldr::PLDR_VERIFY_IMAGE_INFO

*Type Alias*: `*mut LDR_VERIFY_IMAGE_INFO`



## ntapi::ntldr::PPS_MITIGATION_AUDIT_OPTIONS_MAP

*Type Alias*: `*mut PS_MITIGATION_AUDIT_OPTIONS_MAP`



## ntapi::ntldr::PPS_MITIGATION_OPTIONS_MAP

*Type Alias*: `*mut PS_MITIGATION_OPTIONS_MAP`



## ntapi::ntldr::PPS_SYSTEM_DLL_INIT_BLOCK

*Type Alias*: `*mut PS_SYSTEM_DLL_INIT_BLOCK`



## ntapi::ntldr::PRTL_PROCESS_MODULES

*Type Alias*: `*mut RTL_PROCESS_MODULES`



## ntapi::ntldr::PRTL_PROCESS_MODULE_INFORMATION

*Type Alias*: `*mut RTL_PROCESS_MODULE_INFORMATION`



## ntapi::ntldr::PRTL_PROCESS_MODULE_INFORMATION_EX

*Type Alias*: `*mut RTL_PROCESS_MODULE_INFORMATION_EX`



## ntapi::ntldr::PS_MITIGATION_AUDIT_OPTIONS_MAP

*Struct*

**Fields:**
- `Map: [winapi::shared::basetsd::ULONG_PTR; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_MITIGATION_AUDIT_OPTIONS_MAP`



## ntapi::ntldr::PS_MITIGATION_OPTIONS_MAP

*Struct*

**Fields:**
- `Map: [winapi::shared::basetsd::ULONG_PTR; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_MITIGATION_OPTIONS_MAP`



## ntapi::ntldr::PS_SYSTEM_DLL_INIT_BLOCK

*Struct*

**Fields:**
- `Size: winapi::shared::ntdef::ULONG`
- `SystemDllWowRelocation: winapi::shared::basetsd::ULONG_PTR`
- `SystemDllNativeRelocation: winapi::shared::basetsd::ULONG_PTR`
- `Wow64SharedInformation: [winapi::shared::basetsd::ULONG_PTR; 16]`
- `RngData: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `MitigationOptionsMap: PS_MITIGATION_OPTIONS_MAP`
- `CfgBitMap: winapi::shared::basetsd::ULONG_PTR`
- `CfgBitMapSize: winapi::shared::basetsd::ULONG_PTR`
- `Wow64CfgBitMap: winapi::shared::basetsd::ULONG_PTR`
- `Wow64CfgBitMapSize: winapi::shared::basetsd::ULONG_PTR`
- `MitigationAuditOptionsMap: PS_MITIGATION_AUDIT_OPTIONS_MAP`

**Methods:**

- `fn CfgOverride(self: &Self) -> ULONG`
- `fn set_CfgOverride(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_SYSTEM_DLL_INIT_BLOCK`



## ntapi::ntldr::RESOURCE_DATA_LEVEL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::RESOURCE_LANGUAGE_LEVEL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::RESOURCE_NAME_LEVEL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::RESOURCE_TYPE_LEVEL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntldr::RTL_PROCESS_MODULES

*Struct*

**Fields:**
- `NumberOfModules: winapi::shared::ntdef::ULONG`
- `Modules: [RTL_PROCESS_MODULE_INFORMATION; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_PROCESS_MODULES`



## ntapi::ntldr::RTL_PROCESS_MODULE_INFORMATION

*Struct*

**Fields:**
- `Section: winapi::shared::ntdef::HANDLE`
- `MappedBase: winapi::shared::ntdef::PVOID`
- `ImageBase: winapi::shared::ntdef::PVOID`
- `ImageSize: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `LoadOrderIndex: winapi::shared::ntdef::USHORT`
- `InitOrderIndex: winapi::shared::ntdef::USHORT`
- `LoadCount: winapi::shared::ntdef::USHORT`
- `OffsetToFileName: winapi::shared::ntdef::USHORT`
- `FullPathName: [winapi::shared::ntdef::UCHAR; 256]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_PROCESS_MODULE_INFORMATION`



## ntapi::ntldr::RTL_PROCESS_MODULE_INFORMATION_EX

*Struct*

**Fields:**
- `NextOffset: winapi::shared::ntdef::USHORT`
- `BaseInfo: RTL_PROCESS_MODULE_INFORMATION`
- `ImageChecksum: winapi::shared::ntdef::ULONG`
- `TimeDateStamp: winapi::shared::ntdef::ULONG`
- `DefaultBase: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_PROCESS_MODULE_INFORMATION_EX`



