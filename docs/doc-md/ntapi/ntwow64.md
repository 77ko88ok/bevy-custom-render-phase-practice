**ntapi > ntwow64**

# Module: ntwow64

## Contents

**Structs**

- [`CURDIR32`](#curdir32)
- [`GDI_TEB_BATCH32`](#gdi_teb_batch32)
- [`LDRP_CSLIST32`](#ldrp_cslist32)
- [`LDR_DATA_TABLE_ENTRY32`](#ldr_data_table_entry32)
- [`LDR_DDAG_NODE32`](#ldr_ddag_node32)
- [`LDR_SERVICE_TAG_RECORD32`](#ldr_service_tag_record32)
- [`PEB32`](#peb32)
- [`PEB_LDR_DATA32`](#peb_ldr_data32)
- [`RTL_BALANCED_NODE32`](#rtl_balanced_node32)
- [`RTL_BALANCED_NODE32_u_s`](#rtl_balanced_node32_u_s)
- [`RTL_DRIVE_LETTER_CURDIR32`](#rtl_drive_letter_curdir32)
- [`RTL_RB_TREE32`](#rtl_rb_tree32)
- [`RTL_USER_PROCESS_PARAMETERS32`](#rtl_user_process_parameters32)
- [`TEB32`](#teb32)
- [`TEB32_u_s`](#teb32_u_s)

**Unions**

- [`LDR_DATA_TABLE_ENTRY32_u1`](#ldr_data_table_entry32_u1)
- [`LDR_DATA_TABLE_ENTRY32_u2`](#ldr_data_table_entry32_u2)
- [`LDR_DDAG_NODE32_u`](#ldr_ddag_node32_u)
- [`PEB32_u`](#peb32_u)
- [`RTL_BALANCED_NODE32_u`](#rtl_balanced_node32_u)
- [`TEB32_u`](#teb32_u)

**Functions**

- [`UStr32ToUStr`](#ustr32toustr)
- [`UStrToUStr32`](#ustrtoustr32)

**Constants**

- [`GDI_BATCH_BUFFER_SIZE`](#gdi_batch_buffer_size)
- [`LDR_DATA_TABLE_ENTRY_SIZE_WIN7_32`](#ldr_data_table_entry_size_win7_32)
- [`LDR_DATA_TABLE_ENTRY_SIZE_WIN8_32`](#ldr_data_table_entry_size_win8_32)
- [`LDR_DATA_TABLE_ENTRY_SIZE_WINXP_32`](#ldr_data_table_entry_size_winxp_32)
- [`SharedNtdll32BaseAddress`](#sharedntdll32baseaddress)
- [`SharedNtdll32ExpInterlockedPopEntrySListEnd`](#sharedntdll32expinterlockedpopentryslistend)
- [`SharedNtdll32ExpInterlockedPopEntrySListFault`](#sharedntdll32expinterlockedpopentryslistfault)
- [`SharedNtdll32ExpInterlockedPopEntrySListResume`](#sharedntdll32expinterlockedpopentryslistresume)
- [`SharedNtdll32KiUserApcDispatcher`](#sharedntdll32kiuserapcdispatcher)
- [`SharedNtdll32KiUserCallbackDispatcher`](#sharedntdll32kiusercallbackdispatcher)
- [`SharedNtdll32KiUserExceptionDispatcher`](#sharedntdll32kiuserexceptiondispatcher)
- [`SharedNtdll32LdrInitializeThunk`](#sharedntdll32ldrinitializethunk)
- [`SharedNtdll32LdrSystemDllInitBlock`](#sharedntdll32ldrsystemdllinitblock)
- [`SharedNtdll32RtlUserThreadStart`](#sharedntdll32rtluserthreadstart)
- [`SharedNtdll32pQueryProcessDebugInformationRemote`](#sharedntdll32pqueryprocessdebuginformationremote)
- [`WOW64_SYSTEM_DIRECTORY`](#wow64_system_directory)
- [`WOW64_SYSTEM_DIRECTORY_U`](#wow64_system_directory_u) - "SysWOW64"
- [`WOW64_X86_TAG`](#wow64_x86_tag)
- [`WOW64_X86_TAG_U`](#wow64_x86_tag_u) - " (x86)"
- [`Wow64SharedPageEntriesCount`](#wow64sharedpageentriescount)

**Type Aliases**

- [`PCURDIR32`](#pcurdir32)
- [`PGDI_TEB_BATCH32`](#pgdi_teb_batch32)
- [`PLDRP_CSLIST32`](#pldrp_cslist32)
- [`PLDR_DATA_TABLE_ENTRY32`](#pldr_data_table_entry32)
- [`PLDR_DDAG_NODE32`](#pldr_ddag_node32)
- [`PLDR_SERVICE_TAG_RECORD32`](#pldr_service_tag_record32)
- [`PPEB32`](#ppeb32)
- [`PPEB_LDR_DATA32`](#ppeb_ldr_data32)
- [`PRTL_BALANCED_NODE32`](#prtl_balanced_node32)
- [`PRTL_DRIVE_LETTER_CURDIR32`](#prtl_drive_letter_curdir32)
- [`PRTL_RB_TREE32`](#prtl_rb_tree32)
- [`PRTL_USER_PROCESS_PARAMETERS32`](#prtl_user_process_parameters32)
- [`PTEB32`](#pteb32)
- [`WOW64_SHARED_INFORMATION`](#wow64_shared_information)

---

## ntapi::ntwow64::CURDIR32

*Struct*

**Fields:**
- `DosPath: winapi::shared::ntdef::UNICODE_STRING32`
- `Handle: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CURDIR32`



## ntapi::ntwow64::GDI_BATCH_BUFFER_SIZE

*Constant*: `usize`



## ntapi::ntwow64::GDI_TEB_BATCH32

*Struct*

**Fields:**
- `Offset: winapi::shared::ntdef::ULONG`
- `HDC: winapi::shared::ntdef::ULONG`
- `Buffer: [winapi::shared::ntdef::ULONG; 310]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GDI_TEB_BATCH32`



## ntapi::ntwow64::LDRP_CSLIST32

*Struct*

**Fields:**
- `Tail: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDRP_CSLIST32`



## ntapi::ntwow64::LDR_DATA_TABLE_ENTRY32

*Struct*

**Fields:**
- `InLoadOrderLinks: winapi::shared::ntdef::LIST_ENTRY32`
- `InMemoryOrderLinks: winapi::shared::ntdef::LIST_ENTRY32`
- `u1: LDR_DATA_TABLE_ENTRY32_u1`
- `DllBase: winapi::shared::ntdef::ULONG`
- `EntryPoint: winapi::shared::ntdef::ULONG`
- `SizeOfImage: winapi::shared::ntdef::ULONG`
- `FullDllName: winapi::shared::ntdef::UNICODE_STRING32`
- `BaseDllName: winapi::shared::ntdef::UNICODE_STRING32`
- `u2: LDR_DATA_TABLE_ENTRY32_u2`
- `ObsoleteLoadCount: winapi::shared::ntdef::USHORT`
- `TlsIndex: winapi::shared::ntdef::USHORT`
- `HashLinks: winapi::shared::ntdef::LIST_ENTRY32`
- `TimeDateStamp: winapi::shared::ntdef::ULONG`
- `EntryPointActivationContext: winapi::shared::ntdef::ULONG`
- `Lock: winapi::shared::ntdef::ULONG`
- `DdagNode: winapi::shared::ntdef::ULONG`
- `NodeModuleLink: winapi::shared::ntdef::LIST_ENTRY32`
- `LoadContext: winapi::shared::ntdef::ULONG`
- `ParentDllBase: winapi::shared::ntdef::ULONG`
- `SwitchBackContext: winapi::shared::ntdef::ULONG`
- `BaseAddressIndexNode: RTL_BALANCED_NODE32`
- `MappingInfoIndexNode: RTL_BALANCED_NODE32`
- `OriginalBase: winapi::shared::ntdef::ULONG`
- `LoadTime: winapi::shared::ntdef::LARGE_INTEGER`
- `BaseNameHashValue: winapi::shared::ntdef::ULONG`
- `LoadReason: crate::ntldr::LDR_DLL_LOAD_REASON`
- `ImplicitPathOptions: winapi::shared::ntdef::ULONG`
- `ReferenceCount: winapi::shared::ntdef::ULONG`
- `DependentLoadFlags: winapi::shared::ntdef::ULONG`
- `SigningLevel: winapi::shared::ntdef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DATA_TABLE_ENTRY32`



## ntapi::ntwow64::LDR_DATA_TABLE_ENTRY32_u1

*Union*

**Fields:**
- `InInitializationOrderLinks: winapi::shared::ntdef::LIST_ENTRY32`
- `InProgressLinks: winapi::shared::ntdef::LIST_ENTRY32`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DATA_TABLE_ENTRY32_u1`



## ntapi::ntwow64::LDR_DATA_TABLE_ENTRY32_u2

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
  - `fn clone(self: &Self) -> LDR_DATA_TABLE_ENTRY32_u2`



## ntapi::ntwow64::LDR_DATA_TABLE_ENTRY_SIZE_WIN7_32

*Constant*: `usize`



## ntapi::ntwow64::LDR_DATA_TABLE_ENTRY_SIZE_WIN8_32

*Constant*: `usize`



## ntapi::ntwow64::LDR_DATA_TABLE_ENTRY_SIZE_WINXP_32

*Constant*: `usize`



## ntapi::ntwow64::LDR_DDAG_NODE32

*Struct*

**Fields:**
- `Modules: winapi::shared::ntdef::LIST_ENTRY32`
- `ServiceTagList: winapi::shared::ntdef::ULONG`
- `LoadCount: winapi::shared::ntdef::ULONG`
- `LoadWhileUnloadingCount: winapi::shared::ntdef::ULONG`
- `LowestLink: winapi::shared::ntdef::ULONG`
- `u: LDR_DDAG_NODE32_u`
- `IncomingDependencies: LDRP_CSLIST32`
- `State: crate::ntldr::LDR_DDAG_STATE`
- `CondenseLink: winapi::shared::ntdef::SINGLE_LIST_ENTRY32`
- `PreorderNumber: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DDAG_NODE32`



## ntapi::ntwow64::LDR_DDAG_NODE32_u

*Union*

**Fields:**
- `Dependencies: LDRP_CSLIST32`
- `RemovalLink: winapi::shared::ntdef::SINGLE_LIST_ENTRY32`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_DDAG_NODE32_u`



## ntapi::ntwow64::LDR_SERVICE_TAG_RECORD32

*Struct*

**Fields:**
- `Next: winapi::shared::ntdef::ULONG`
- `ServiceTag: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LDR_SERVICE_TAG_RECORD32`



## ntapi::ntwow64::PCURDIR32

*Type Alias*: `*mut CURDIR32`



## ntapi::ntwow64::PEB32

*Struct*

**Fields:**
- `InheritedAddressSpace: winapi::shared::ntdef::BOOLEAN`
- `ReadImageFileExecOptions: winapi::shared::ntdef::BOOLEAN`
- `BeingDebugged: winapi::shared::ntdef::BOOLEAN`
- `BitField: winapi::shared::ntdef::BOOLEAN`
- `Mutant: winapi::shared::ntdef::ULONG`
- `ImageBaseAddress: winapi::shared::ntdef::ULONG`
- `Ldr: winapi::shared::ntdef::ULONG`
- `ProcessParameters: winapi::shared::ntdef::ULONG`
- `SubSystemData: winapi::shared::ntdef::ULONG`
- `ProcessHeap: winapi::shared::ntdef::ULONG`
- `FastPebLock: winapi::shared::ntdef::ULONG`
- `AtlThunkSListPtr: winapi::shared::ntdef::ULONG`
- `IFEOKey: winapi::shared::ntdef::ULONG`
- `CrossProcessFlags: winapi::shared::ntdef::ULONG`
- `u: PEB32_u`
- `SystemReserved: [winapi::shared::ntdef::ULONG; 1]`
- `AtlThunkSListPtr32: winapi::shared::ntdef::ULONG`
- `ApiSetMap: winapi::shared::ntdef::ULONG`
- `TlsExpansionCounter: winapi::shared::ntdef::ULONG`
- `TlsBitmap: winapi::shared::ntdef::ULONG`
- `TlsBitmapBits: [winapi::shared::ntdef::ULONG; 2]`
- `ReadOnlySharedMemoryBase: winapi::shared::ntdef::ULONG`
- `HotpatchInformation: winapi::shared::ntdef::ULONG`
- `ReadOnlyStaticServerData: winapi::shared::ntdef::ULONG`
- `AnsiCodePageData: winapi::shared::ntdef::ULONG`
- `OemCodePageData: winapi::shared::ntdef::ULONG`
- `UnicodeCaseTableData: winapi::shared::ntdef::ULONG`
- `NumberOfProcessors: winapi::shared::ntdef::ULONG`
- `NtGlobalFlag: winapi::shared::ntdef::ULONG`
- `CriticalSectionTimeout: winapi::shared::ntdef::LARGE_INTEGER`
- `HeapSegmentReserve: winapi::shared::ntdef::ULONG`
- `HeapSegmentCommit: winapi::shared::ntdef::ULONG`
- `HeapDeCommitTotalFreeThreshold: winapi::shared::ntdef::ULONG`
- `HeapDeCommitFreeBlockThreshold: winapi::shared::ntdef::ULONG`
- `NumberOfHeaps: winapi::shared::ntdef::ULONG`
- `MaximumNumberOfHeaps: winapi::shared::ntdef::ULONG`
- `ProcessHeaps: winapi::shared::ntdef::ULONG`
- `GdiSharedHandleTable: winapi::shared::ntdef::ULONG`
- `ProcessStarterHelper: winapi::shared::ntdef::ULONG`
- `GdiDCAttributeList: winapi::shared::ntdef::ULONG`
- `LoaderLock: winapi::shared::ntdef::ULONG`
- `OSMajorVersion: winapi::shared::ntdef::ULONG`
- `OSMinorVersion: winapi::shared::ntdef::ULONG`
- `OSBuildNumber: winapi::shared::ntdef::USHORT`
- `OSCSDVersion: winapi::shared::ntdef::USHORT`
- `OSPlatformId: winapi::shared::ntdef::ULONG`
- `ImageSubsystem: winapi::shared::ntdef::ULONG`
- `ImageSubsystemMajorVersion: winapi::shared::ntdef::ULONG`
- `ImageSubsystemMinorVersion: winapi::shared::ntdef::ULONG`
- `ActiveProcessAffinityMask: winapi::shared::ntdef::ULONG`
- `GdiHandleBuffer: crate::ntpsapi::GDI_HANDLE_BUFFER32`
- `PostProcessInitRoutine: winapi::shared::ntdef::ULONG`
- `TlsExpansionBitmap: winapi::shared::ntdef::ULONG`
- `TlsExpansionBitmapBits: [winapi::shared::ntdef::ULONG; 32]`
- `SessionId: winapi::shared::ntdef::ULONG`
- `AppCompatFlags: winapi::shared::ntdef::ULARGE_INTEGER`
- `AppCompatFlagsUser: winapi::shared::ntdef::ULARGE_INTEGER`
- `pShimData: winapi::shared::ntdef::ULONG`
- `AppCompatInfo: winapi::shared::ntdef::ULONG`
- `CSDVersion: winapi::shared::ntdef::UNICODE_STRING32`
- `ActivationContextData: winapi::shared::ntdef::ULONG`
- `ProcessAssemblyStorageMap: winapi::shared::ntdef::ULONG`
- `SystemDefaultActivationContextData: winapi::shared::ntdef::ULONG`
- `SystemAssemblyStorageMap: winapi::shared::ntdef::ULONG`
- `MinimumStackCommit: winapi::shared::ntdef::ULONG`
- `FlsCallback: winapi::shared::ntdef::ULONG`
- `FlsListHead: winapi::shared::ntdef::LIST_ENTRY32`
- `FlsBitmap: winapi::shared::ntdef::ULONG`
- `FlsBitmapBits: [winapi::shared::ntdef::ULONG; 4]`
- `FlsHighIndex: winapi::shared::ntdef::ULONG`
- `WerRegistrationData: winapi::shared::ntdef::ULONG`
- `WerShipAssertPtr: winapi::shared::ntdef::ULONG`
- `pContextData: winapi::shared::ntdef::ULONG`
- `pImageHeaderHash: winapi::shared::ntdef::ULONG`
- `TracingFlags: winapi::shared::ntdef::ULONG`
- `CsrServerReadOnlySharedMemoryBase: winapi::shared::ntdef::ULONGLONG`
- `TppWorkerpListLock: winapi::shared::ntdef::ULONG`
- `TppWorkerpList: winapi::shared::ntdef::LIST_ENTRY32`
- `WaitOnAddressHashTable: [winapi::shared::ntdef::ULONG; 128]`
- `TelemetryCoverageHeader: winapi::shared::ntdef::ULONG`
- `CloudFileFlags: winapi::shared::ntdef::ULONG`
- `CloudFileDiagFlags: winapi::shared::ntdef::ULONG`
- `PlaceholderCompatibilityMode: winapi::shared::ntdef::CHAR`
- `PlaceholderCompatibilityModeReserved: [winapi::shared::ntdef::CHAR; 7]`

**Methods:**

- `fn ProcessInJob(self: &Self) -> ULONG`
- `fn set_ProcessInJob(self: & mut Self, val: ULONG)`
- `fn ProcessInitializing(self: &Self) -> ULONG`
- `fn set_ProcessInitializing(self: & mut Self, val: ULONG)`
- `fn ProcessUsingVEH(self: &Self) -> ULONG`
- `fn set_ProcessUsingVEH(self: & mut Self, val: ULONG)`
- `fn ProcessUsingVCH(self: &Self) -> ULONG`
- `fn set_ProcessUsingVCH(self: & mut Self, val: ULONG)`
- `fn ProcessUsingFTH(self: &Self) -> ULONG`
- `fn set_ProcessUsingFTH(self: & mut Self, val: ULONG)`
- `fn ReservedBits0(self: &Self) -> ULONG`
- `fn set_ReservedBits0(self: & mut Self, val: ULONG)`
- `fn HeapTracingEnabled(self: &Self) -> ULONG`
- `fn set_HeapTracingEnabled(self: & mut Self, val: ULONG)`
- `fn CritSecTracingEnabled(self: &Self) -> ULONG`
- `fn set_CritSecTracingEnabled(self: & mut Self, val: ULONG)`
- `fn LibLoaderTracingEnabled(self: &Self) -> ULONG`
- `fn set_LibLoaderTracingEnabled(self: & mut Self, val: ULONG)`
- `fn SpareTracingBits(self: &Self) -> ULONG`
- `fn set_SpareTracingBits(self: & mut Self, val: ULONG)`
- `fn ImageUsesLargePages(self: &Self) -> BOOLEAN`
- `fn set_ImageUsesLargePages(self: & mut Self, val: BOOLEAN)`
- `fn IsProtectedProcess(self: &Self) -> BOOLEAN`
- `fn set_IsProtectedProcess(self: & mut Self, val: BOOLEAN)`
- `fn IsImageDynamicallyRelocated(self: &Self) -> BOOLEAN`
- `fn set_IsImageDynamicallyRelocated(self: & mut Self, val: BOOLEAN)`
- `fn SkipPatchingUser32Forwarders(self: &Self) -> BOOLEAN`
- `fn set_SkipPatchingUser32Forwarders(self: & mut Self, val: BOOLEAN)`
- `fn IsPackagedProcess(self: &Self) -> BOOLEAN`
- `fn set_IsPackagedProcess(self: & mut Self, val: BOOLEAN)`
- `fn IsAppContainer(self: &Self) -> BOOLEAN`
- `fn set_IsAppContainer(self: & mut Self, val: BOOLEAN)`
- `fn IsProtectedProcessLight(self: &Self) -> BOOLEAN`
- `fn set_IsProtectedProcessLight(self: & mut Self, val: BOOLEAN)`
- `fn IsLongPathAwareProcess(self: &Self) -> BOOLEAN`
- `fn set_IsLongPathAwareProcess(self: & mut Self, val: BOOLEAN)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PEB32`



## ntapi::ntwow64::PEB32_u

*Union*

**Fields:**
- `KernelCallbackTable: winapi::shared::ntdef::ULONG`
- `UserSharedInfoPtr: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PEB32_u`



## ntapi::ntwow64::PEB_LDR_DATA32

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `Initialized: winapi::shared::ntdef::BOOLEAN`
- `SsHandle: winapi::shared::ntdef::ULONG`
- `InLoadOrderModuleList: winapi::shared::ntdef::LIST_ENTRY32`
- `InMemoryOrderModuleList: winapi::shared::ntdef::LIST_ENTRY32`
- `InInitializationOrderModuleList: winapi::shared::ntdef::LIST_ENTRY32`
- `EntryInProgress: winapi::shared::ntdef::ULONG`
- `ShutdownInProgress: winapi::shared::ntdef::BOOLEAN`
- `ShutdownThreadId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PEB_LDR_DATA32`



## ntapi::ntwow64::PGDI_TEB_BATCH32

*Type Alias*: `*mut GDI_TEB_BATCH32`



## ntapi::ntwow64::PLDRP_CSLIST32

*Type Alias*: `*mut LDRP_CSLIST32`



## ntapi::ntwow64::PLDR_DATA_TABLE_ENTRY32

*Type Alias*: `*mut LDR_DATA_TABLE_ENTRY32`



## ntapi::ntwow64::PLDR_DDAG_NODE32

*Type Alias*: `*mut LDR_DDAG_NODE32`



## ntapi::ntwow64::PLDR_SERVICE_TAG_RECORD32

*Type Alias*: `*mut LDR_SERVICE_TAG_RECORD32`



## ntapi::ntwow64::PPEB32

*Type Alias*: `*mut PEB32`



## ntapi::ntwow64::PPEB_LDR_DATA32

*Type Alias*: `*mut PEB_LDR_DATA32`



## ntapi::ntwow64::PRTL_BALANCED_NODE32

*Type Alias*: `*mut RTL_BALANCED_NODE32`



## ntapi::ntwow64::PRTL_DRIVE_LETTER_CURDIR32

*Type Alias*: `*mut RTL_DRIVE_LETTER_CURDIR32`



## ntapi::ntwow64::PRTL_RB_TREE32

*Type Alias*: `*mut RTL_RB_TREE32`



## ntapi::ntwow64::PRTL_USER_PROCESS_PARAMETERS32

*Type Alias*: `*mut RTL_USER_PROCESS_PARAMETERS32`



## ntapi::ntwow64::PTEB32

*Type Alias*: `*mut TEB32`



## ntapi::ntwow64::RTL_BALANCED_NODE32

*Struct*

**Fields:**
- `u: RTL_BALANCED_NODE32_u`
- `ParentValue: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BALANCED_NODE32`



## ntapi::ntwow64::RTL_BALANCED_NODE32_u

*Union*

**Fields:**
- `Children: [winapi::shared::ntdef::ULONG; 2]`
- `s: RTL_BALANCED_NODE32_u_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BALANCED_NODE32_u`



## ntapi::ntwow64::RTL_BALANCED_NODE32_u_s

*Struct*

**Fields:**
- `Left: winapi::shared::ntdef::ULONG`
- `Right: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BALANCED_NODE32_u_s`



## ntapi::ntwow64::RTL_DRIVE_LETTER_CURDIR32

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::USHORT`
- `Length: winapi::shared::ntdef::USHORT`
- `TimeStamp: winapi::shared::ntdef::ULONG`
- `DosPath: winapi::shared::ntdef::STRING32`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_DRIVE_LETTER_CURDIR32`



## ntapi::ntwow64::RTL_RB_TREE32

*Struct*

**Fields:**
- `Root: winapi::shared::ntdef::ULONG`
- `Min: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_RB_TREE32`



## ntapi::ntwow64::RTL_USER_PROCESS_PARAMETERS32

*Struct*

**Fields:**
- `MaximumLength: winapi::shared::ntdef::ULONG`
- `Length: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `DebugFlags: winapi::shared::ntdef::ULONG`
- `ConsoleHandle: winapi::shared::ntdef::ULONG`
- `ConsoleFlags: winapi::shared::ntdef::ULONG`
- `StandardInput: winapi::shared::ntdef::ULONG`
- `StandardOutput: winapi::shared::ntdef::ULONG`
- `StandardError: winapi::shared::ntdef::ULONG`
- `CurrentDirectory: CURDIR32`
- `DllPath: winapi::shared::ntdef::UNICODE_STRING32`
- `ImagePathName: winapi::shared::ntdef::UNICODE_STRING32`
- `CommandLine: winapi::shared::ntdef::UNICODE_STRING32`
- `Environment: winapi::shared::ntdef::ULONG`
- `StartingX: winapi::shared::ntdef::ULONG`
- `StartingY: winapi::shared::ntdef::ULONG`
- `CountX: winapi::shared::ntdef::ULONG`
- `CountY: winapi::shared::ntdef::ULONG`
- `CountCharsX: winapi::shared::ntdef::ULONG`
- `CountCharsY: winapi::shared::ntdef::ULONG`
- `FillAttribute: winapi::shared::ntdef::ULONG`
- `WindowFlags: winapi::shared::ntdef::ULONG`
- `ShowWindowFlags: winapi::shared::ntdef::ULONG`
- `WindowTitle: winapi::shared::ntdef::UNICODE_STRING32`
- `DesktopInfo: winapi::shared::ntdef::UNICODE_STRING32`
- `ShellInfo: winapi::shared::ntdef::UNICODE_STRING32`
- `RuntimeData: winapi::shared::ntdef::UNICODE_STRING32`
- `CurrentDirectories: [RTL_DRIVE_LETTER_CURDIR32; 32]`
- `EnvironmentSize: winapi::shared::ntdef::ULONG`
- `EnvironmentVersion: winapi::shared::ntdef::ULONG`
- `PackageDependencyData: winapi::shared::ntdef::ULONG`
- `ProcessGroupId: winapi::shared::ntdef::ULONG`
- `LoaderThreads: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_USER_PROCESS_PARAMETERS32`



## ntapi::ntwow64::SharedNtdll32BaseAddress

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32ExpInterlockedPopEntrySListEnd

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32ExpInterlockedPopEntrySListFault

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32ExpInterlockedPopEntrySListResume

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32KiUserApcDispatcher

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32KiUserCallbackDispatcher

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32KiUserExceptionDispatcher

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32LdrInitializeThunk

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32LdrSystemDllInitBlock

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32RtlUserThreadStart

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::SharedNtdll32pQueryProcessDebugInformationRemote

*Constant*: `WOW64_SHARED_INFORMATION`



## ntapi::ntwow64::TEB32

*Struct*

**Fields:**
- `NtTib: winapi::um::winnt::NT_TIB32`
- `EnvironmentPointer: winapi::shared::ntdef::ULONG`
- `ClientId: crate::ntapi_base::CLIENT_ID32`
- `ActiveRpcHandle: winapi::shared::ntdef::ULONG`
- `ThreadLocalStoragePointer: winapi::shared::ntdef::ULONG`
- `ProcessEnvironmentBlock: winapi::shared::ntdef::ULONG`
- `LastErrorValue: winapi::shared::ntdef::ULONG`
- `CountOfOwnedCriticalSections: winapi::shared::ntdef::ULONG`
- `CsrClientThread: winapi::shared::ntdef::ULONG`
- `Win32ThreadInfo: winapi::shared::ntdef::ULONG`
- `User32Reserved: [winapi::shared::ntdef::ULONG; 26]`
- `UserReserved: [winapi::shared::ntdef::ULONG; 5]`
- `WOW32Reserved: winapi::shared::ntdef::ULONG`
- `CurrentLocale: winapi::shared::ntdef::LCID`
- `FpSoftwareStatusRegister: winapi::shared::ntdef::ULONG`
- `ReservedForDebuggerInstrumentation: [winapi::shared::ntdef::ULONG; 16]`
- `SystemReserved1: [winapi::shared::ntdef::ULONG; 36]`
- `WorkingOnBehalfTicket: [winapi::shared::ntdef::UCHAR; 8]`
- `ExceptionCode: winapi::shared::ntdef::NTSTATUS`
- `ActivationContextStackPointer: winapi::shared::ntdef::ULONG`
- `InstrumentationCallbackSp: winapi::shared::ntdef::ULONG`
- `InstrumentationCallbackPreviousPc: winapi::shared::ntdef::ULONG`
- `InstrumentationCallbackPreviousSp: winapi::shared::ntdef::ULONG`
- `InstrumentationCallbackDisabled: winapi::shared::ntdef::BOOLEAN`
- `SpareBytes: [winapi::shared::ntdef::UCHAR; 23]`
- `TxFsContext: winapi::shared::ntdef::ULONG`
- `GdiTebBatch: GDI_TEB_BATCH32`
- `RealClientId: crate::ntapi_base::CLIENT_ID32`
- `GdiCachedProcessHandle: winapi::shared::ntdef::ULONG`
- `GdiClientPID: winapi::shared::ntdef::ULONG`
- `GdiClientTID: winapi::shared::ntdef::ULONG`
- `GdiThreadLocalInfo: winapi::shared::ntdef::ULONG`
- `Win32ClientInfo: [winapi::shared::ntdef::ULONG; 62]`
- `glDispatchTable: [winapi::shared::ntdef::ULONG; 233]`
- `glReserved1: [winapi::shared::ntdef::ULONG; 29]`
- `glReserved2: winapi::shared::ntdef::ULONG`
- `glSectionInfo: winapi::shared::ntdef::ULONG`
- `glSection: winapi::shared::ntdef::ULONG`
- `glTable: winapi::shared::ntdef::ULONG`
- `glCurrentRC: winapi::shared::ntdef::ULONG`
- `glContext: winapi::shared::ntdef::ULONG`
- `LastStatusValue: winapi::shared::ntdef::NTSTATUS`
- `StaticUnicodeString: winapi::shared::ntdef::UNICODE_STRING32`
- `StaticUnicodeBuffer: [winapi::shared::ntdef::WCHAR; 261]`
- `DeallocationStack: winapi::shared::ntdef::ULONG`
- `TlsSlots: [winapi::shared::ntdef::ULONG; 64]`
- `TlsLinks: winapi::shared::ntdef::LIST_ENTRY32`
- `Vdm: winapi::shared::ntdef::ULONG`
- `ReservedForNtRpc: winapi::shared::ntdef::ULONG`
- `DbgSsReserved: [winapi::shared::ntdef::ULONG; 2]`
- `HardErrorMode: winapi::shared::ntdef::ULONG`
- `Instrumentation: [winapi::shared::ntdef::ULONG; 9]`
- `ActivityId: winapi::shared::guiddef::GUID`
- `SubProcessTag: winapi::shared::ntdef::ULONG`
- `PerflibData: winapi::shared::ntdef::ULONG`
- `EtwTraceData: winapi::shared::ntdef::ULONG`
- `WinSockData: winapi::shared::ntdef::ULONG`
- `GdiBatchCount: winapi::shared::ntdef::ULONG`
- `u: TEB32_u`
- `GuaranteedStackBytes: winapi::shared::ntdef::ULONG`
- `ReservedForPerf: winapi::shared::ntdef::ULONG`
- `ReservedForOle: winapi::shared::ntdef::ULONG`
- `WaitingOnLoaderLock: winapi::shared::ntdef::ULONG`
- `SavedPriorityState: winapi::shared::ntdef::ULONG`
- `ReservedForCodeCoverage: winapi::shared::ntdef::ULONG`
- `ThreadPoolData: winapi::shared::ntdef::ULONG`
- `TlsExpansionSlots: winapi::shared::ntdef::ULONG`
- `MuiGeneration: winapi::shared::ntdef::ULONG`
- `IsImpersonating: winapi::shared::ntdef::ULONG`
- `NlsCache: winapi::shared::ntdef::ULONG`
- `pShimData: winapi::shared::ntdef::ULONG`
- `HeapVirtualAffinity: winapi::shared::ntdef::USHORT`
- `LowFragHeapDataSlot: winapi::shared::ntdef::USHORT`
- `CurrentTransactionHandle: winapi::shared::ntdef::ULONG`
- `ActiveFrame: winapi::shared::ntdef::ULONG`
- `FlsData: winapi::shared::ntdef::ULONG`
- `PreferredLanguages: winapi::shared::ntdef::ULONG`
- `UserPrefLanguages: winapi::shared::ntdef::ULONG`
- `MergedPrefLanguages: winapi::shared::ntdef::ULONG`
- `MuiImpersonation: winapi::shared::ntdef::ULONG`
- `CrossTebFlags: winapi::shared::ntdef::USHORT`
- `SameTebFlags: winapi::shared::ntdef::USHORT`
- `TxnScopeEnterCallback: winapi::shared::ntdef::ULONG`
- `TxnScopeExitCallback: winapi::shared::ntdef::ULONG`
- `TxnScopeContext: winapi::shared::ntdef::ULONG`
- `LockCount: winapi::shared::ntdef::ULONG`
- `WowTebOffset: winapi::shared::ntdef::LONG`
- `ResourceRetValue: winapi::shared::ntdef::ULONG`
- `ReservedForWdf: winapi::shared::ntdef::ULONG`
- `ReservedForCrt: winapi::shared::ntdef::ULONGLONG`
- `EffectiveContainerId: winapi::shared::guiddef::GUID`

**Methods:**

- `fn SafeThunkCall(self: &Self) -> USHORT`
- `fn set_SafeThunkCall(self: & mut Self, val: USHORT)`
- `fn InDebugPrint(self: &Self) -> USHORT`
- `fn set_InDebugPrint(self: & mut Self, val: USHORT)`
- `fn HasFiberData(self: &Self) -> USHORT`
- `fn set_HasFiberData(self: & mut Self, val: USHORT)`
- `fn SkipThreadAttach(self: &Self) -> USHORT`
- `fn set_SkipThreadAttach(self: & mut Self, val: USHORT)`
- `fn WerInShipAssertCode(self: &Self) -> USHORT`
- `fn set_WerInShipAssertCode(self: & mut Self, val: USHORT)`
- `fn RanProcessInit(self: &Self) -> USHORT`
- `fn set_RanProcessInit(self: & mut Self, val: USHORT)`
- `fn ClonedThread(self: &Self) -> USHORT`
- `fn set_ClonedThread(self: & mut Self, val: USHORT)`
- `fn SuppressDebugMsg(self: &Self) -> USHORT`
- `fn set_SuppressDebugMsg(self: & mut Self, val: USHORT)`
- `fn DisableUserStackWalk(self: &Self) -> USHORT`
- `fn set_DisableUserStackWalk(self: & mut Self, val: USHORT)`
- `fn RtlExceptionAttached(self: &Self) -> USHORT`
- `fn set_RtlExceptionAttached(self: & mut Self, val: USHORT)`
- `fn InitialThread(self: &Self) -> USHORT`
- `fn set_InitialThread(self: & mut Self, val: USHORT)`
- `fn SessionAware(self: &Self) -> USHORT`
- `fn set_SessionAware(self: & mut Self, val: USHORT)`
- `fn LoadOwner(self: &Self) -> USHORT`
- `fn set_LoadOwner(self: & mut Self, val: USHORT)`
- `fn LoaderWorker(self: &Self) -> USHORT`
- `fn set_LoaderWorker(self: & mut Self, val: USHORT)`
- `fn SpareSameTebBits(self: &Self) -> USHORT`
- `fn set_SpareSameTebBits(self: & mut Self, val: USHORT)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TEB32`



## ntapi::ntwow64::TEB32_u

*Union*

**Fields:**
- `CurrentIdealProcessor: winapi::shared::ntdef::PROCESSOR_NUMBER`
- `IdealProcessorValue: winapi::shared::ntdef::ULONG`
- `s: TEB32_u_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TEB32_u`



## ntapi::ntwow64::TEB32_u_s

*Struct*

**Fields:**
- `ReservedPad0: winapi::shared::ntdef::UCHAR`
- `ReservedPad1: winapi::shared::ntdef::UCHAR`
- `ReservedPad2: winapi::shared::ntdef::UCHAR`
- `IdealProcessor: winapi::shared::ntdef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TEB32_u_s`



## ntapi::ntwow64::UStr32ToUStr

*Function*

```rust
fn UStr32ToUStr(Destination: & mut winapi::shared::ntdef::UNICODE_STRING, Source: &winapi::shared::ntdef::UNICODE_STRING32)
```



## ntapi::ntwow64::UStrToUStr32

*Function*

```rust
fn UStrToUStr32(Destination: & mut winapi::shared::ntdef::UNICODE_STRING32, Source: &winapi::shared::ntdef::UNICODE_STRING)
```



## ntapi::ntwow64::WOW64_SHARED_INFORMATION

*Type Alias*: `u32`



## ntapi::ntwow64::WOW64_SYSTEM_DIRECTORY

*Constant*: `crate::string::UTF8Const`



## ntapi::ntwow64::WOW64_SYSTEM_DIRECTORY_U

*Constant*: `crate::string::UTF16Const`

"SysWOW64"



## ntapi::ntwow64::WOW64_X86_TAG

*Constant*: `crate::string::UTF8Const`



## ntapi::ntwow64::WOW64_X86_TAG_U

*Constant*: `crate::string::UTF16Const`

" (x86)"



## ntapi::ntwow64::Wow64SharedPageEntriesCount

*Constant*: `WOW64_SHARED_INFORMATION`



