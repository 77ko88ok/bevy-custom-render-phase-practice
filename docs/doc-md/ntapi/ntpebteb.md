**ntapi > ntpebteb**

# Module: ntpebteb

## Contents

**Structs**

- [`ACTIVATION_CONTEXT_STACK`](#activation_context_stack)
- [`API_SET_HASH_ENTRY`](#api_set_hash_entry)
- [`API_SET_NAMESPACE`](#api_set_namespace)
- [`API_SET_NAMESPACE_ENTRY`](#api_set_namespace_entry)
- [`API_SET_VALUE_ENTRY`](#api_set_value_entry)
- [`GDI_TEB_BATCH`](#gdi_teb_batch)
- [`LEAP_SECOND_DATA`](#leap_second_data)
- [`PEB`](#peb)
- [`RTL_ACTIVATION_CONTEXT_STACK_FRAME`](#rtl_activation_context_stack_frame)
- [`TEB`](#teb)
- [`TEB_ACTIVE_FRAME`](#teb_active_frame)
- [`TEB_ACTIVE_FRAME_CONTEXT`](#teb_active_frame_context)
- [`TEB_u_s`](#teb_u_s)

**Unions**

- [`PEB_u`](#peb_u)
- [`TEB_u`](#teb_u)

**Constants**

- [`GDI_BATCH_BUFFER_SIZE`](#gdi_batch_buffer_size)

**Type Aliases**

- [`PACTIVATION_CONTEXT_STACK`](#pactivation_context_stack)
- [`PAPI_SET_HASH_ENTRY`](#papi_set_hash_entry)
- [`PAPI_SET_NAMESPACE`](#papi_set_namespace)
- [`PAPI_SET_NAMESPACE_ENTRY`](#papi_set_namespace_entry)
- [`PAPI_SET_VALUE_ENTRY`](#papi_set_value_entry)
- [`PGDI_TEB_BATCH`](#pgdi_teb_batch)
- [`PPEB`](#ppeb)
- [`PRTL_ACTIVATION_CONTEXT_STACK_FRAME`](#prtl_activation_context_stack_frame)
- [`PTEB`](#pteb)
- [`PTEB_ACTIVE_FRAME`](#pteb_active_frame)
- [`PTEB_ACTIVE_FRAME_CONTEXT`](#pteb_active_frame_context)

---

## ntapi::ntpebteb::ACTIVATION_CONTEXT_STACK

*Struct*

**Fields:**
- `ActiveFrame: *mut RTL_ACTIVATION_CONTEXT_STACK_FRAME`
- `FrameListCache: winapi::shared::ntdef::LIST_ENTRY`
- `Flags: winapi::shared::ntdef::ULONG`
- `NextCookieSequenceNumber: winapi::shared::ntdef::ULONG`
- `StackId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ACTIVATION_CONTEXT_STACK`



## ntapi::ntpebteb::API_SET_HASH_ENTRY

*Struct*

**Fields:**
- `Hash: winapi::shared::ntdef::ULONG`
- `Index: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> API_SET_HASH_ENTRY`



## ntapi::ntpebteb::API_SET_NAMESPACE

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Size: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `Count: winapi::shared::ntdef::ULONG`
- `EntryOffset: winapi::shared::ntdef::ULONG`
- `HashOffset: winapi::shared::ntdef::ULONG`
- `HashFactor: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> API_SET_NAMESPACE`



## ntapi::ntpebteb::API_SET_NAMESPACE_ENTRY

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `NameOffset: winapi::shared::ntdef::ULONG`
- `NameLength: winapi::shared::ntdef::ULONG`
- `HashedLength: winapi::shared::ntdef::ULONG`
- `ValueOffset: winapi::shared::ntdef::ULONG`
- `ValueCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> API_SET_NAMESPACE_ENTRY`



## ntapi::ntpebteb::API_SET_VALUE_ENTRY

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `NameOffset: winapi::shared::ntdef::ULONG`
- `NameLength: winapi::shared::ntdef::ULONG`
- `ValueOffset: winapi::shared::ntdef::ULONG`
- `ValueLength: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> API_SET_VALUE_ENTRY`



## ntapi::ntpebteb::GDI_BATCH_BUFFER_SIZE

*Constant*: `usize`



## ntapi::ntpebteb::GDI_TEB_BATCH

*Struct*

**Fields:**
- `Offset: winapi::shared::ntdef::ULONG`
- `HDC: winapi::shared::basetsd::ULONG_PTR`
- `Buffer: [winapi::shared::ntdef::ULONG; 310]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GDI_TEB_BATCH`



## ntapi::ntpebteb::LEAP_SECOND_DATA

*Struct*

**Tuple Struct**: `()`



## ntapi::ntpebteb::PACTIVATION_CONTEXT_STACK

*Type Alias*: `*mut ACTIVATION_CONTEXT_STACK`



## ntapi::ntpebteb::PAPI_SET_HASH_ENTRY

*Type Alias*: `*mut API_SET_HASH_ENTRY`



## ntapi::ntpebteb::PAPI_SET_NAMESPACE

*Type Alias*: `*mut API_SET_NAMESPACE`



## ntapi::ntpebteb::PAPI_SET_NAMESPACE_ENTRY

*Type Alias*: `*mut API_SET_NAMESPACE_ENTRY`



## ntapi::ntpebteb::PAPI_SET_VALUE_ENTRY

*Type Alias*: `*mut API_SET_VALUE_ENTRY`



## ntapi::ntpebteb::PEB

*Struct*

**Fields:**
- `InheritedAddressSpace: winapi::shared::ntdef::BOOLEAN`
- `ReadImageFileExecOptions: winapi::shared::ntdef::BOOLEAN`
- `BeingDebugged: winapi::shared::ntdef::BOOLEAN`
- `BitField: winapi::shared::ntdef::BOOLEAN`
- `Mutant: winapi::shared::ntdef::HANDLE`
- `ImageBaseAddress: winapi::shared::ntdef::PVOID`
- `Ldr: crate::ntpsapi::PPEB_LDR_DATA`
- `ProcessParameters: crate::ntrtl::PRTL_USER_PROCESS_PARAMETERS`
- `SubSystemData: winapi::shared::ntdef::PVOID`
- `ProcessHeap: winapi::shared::ntdef::PVOID`
- `FastPebLock: winapi::um::winnt::PRTL_CRITICAL_SECTION`
- `IFEOKey: winapi::shared::ntdef::PVOID`
- `AtlThunkSListPtr: winapi::um::winnt::PSLIST_HEADER`
- `CrossProcessFlags: winapi::shared::ntdef::ULONG`
- `u: PEB_u`
- `SystemReserved: [winapi::shared::ntdef::ULONG; 1]`
- `AtlThunkSListPtr32: winapi::shared::ntdef::ULONG`
- `ApiSetMap: PAPI_SET_NAMESPACE`
- `TlsExpansionCounter: winapi::shared::ntdef::ULONG`
- `TlsBitmap: winapi::shared::ntdef::PVOID`
- `TlsBitmapBits: [winapi::shared::ntdef::ULONG; 2]`
- `ReadOnlySharedMemoryBase: winapi::shared::ntdef::PVOID`
- `SharedData: winapi::shared::ntdef::PVOID`
- `ReadOnlyStaticServerData: *mut winapi::shared::ntdef::PVOID`
- `AnsiCodePageData: winapi::shared::ntdef::PVOID`
- `OemCodePageData: winapi::shared::ntdef::PVOID`
- `UnicodeCaseTableData: winapi::shared::ntdef::PVOID`
- `NumberOfProcessors: winapi::shared::ntdef::ULONG`
- `NtGlobalFlag: winapi::shared::ntdef::ULONG`
- `CriticalSectionTimeout: winapi::shared::ntdef::ULARGE_INTEGER`
- `HeapSegmentReserve: winapi::shared::basetsd::SIZE_T`
- `HeapSegmentCommit: winapi::shared::basetsd::SIZE_T`
- `HeapDeCommitTotalFreeThreshold: winapi::shared::basetsd::SIZE_T`
- `HeapDeCommitFreeBlockThreshold: winapi::shared::basetsd::SIZE_T`
- `NumberOfHeaps: winapi::shared::ntdef::ULONG`
- `MaximumNumberOfHeaps: winapi::shared::ntdef::ULONG`
- `ProcessHeaps: *mut winapi::shared::ntdef::PVOID`
- `GdiSharedHandleTable: winapi::shared::ntdef::PVOID`
- `ProcessStarterHelper: winapi::shared::ntdef::PVOID`
- `GdiDCAttributeList: winapi::shared::ntdef::ULONG`
- `LoaderLock: winapi::um::winnt::PRTL_CRITICAL_SECTION`
- `OSMajorVersion: winapi::shared::ntdef::ULONG`
- `OSMinorVersion: winapi::shared::ntdef::ULONG`
- `OSBuildNumber: winapi::shared::ntdef::USHORT`
- `OSCSDVersion: winapi::shared::ntdef::USHORT`
- `OSPlatformId: winapi::shared::ntdef::ULONG`
- `ImageSubsystem: winapi::shared::ntdef::ULONG`
- `ImageSubsystemMajorVersion: winapi::shared::ntdef::ULONG`
- `ImageSubsystemMinorVersion: winapi::shared::ntdef::ULONG`
- `ActiveProcessAffinityMask: winapi::shared::basetsd::ULONG_PTR`
- `GdiHandleBuffer: crate::ntpsapi::GDI_HANDLE_BUFFER`
- `PostProcessInitRoutine: winapi::shared::ntdef::PVOID`
- `TlsExpansionBitmap: winapi::shared::ntdef::PVOID`
- `TlsExpansionBitmapBits: [winapi::shared::ntdef::ULONG; 32]`
- `SessionId: winapi::shared::ntdef::ULONG`
- `AppCompatFlags: winapi::shared::ntdef::ULARGE_INTEGER`
- `AppCompatFlagsUser: winapi::shared::ntdef::ULARGE_INTEGER`
- `pShimData: winapi::shared::ntdef::PVOID`
- `AppCompatInfo: winapi::shared::ntdef::PVOID`
- `CSDVersion: winapi::shared::ntdef::UNICODE_STRING`
- `ActivationContextData: winapi::shared::ntdef::PVOID`
- `ProcessAssemblyStorageMap: winapi::shared::ntdef::PVOID`
- `SystemDefaultActivationContextData: winapi::shared::ntdef::PVOID`
- `SystemAssemblyStorageMap: winapi::shared::ntdef::PVOID`
- `MinimumStackCommit: winapi::shared::basetsd::SIZE_T`
- `FlsCallback: *mut winapi::shared::ntdef::PVOID`
- `FlsListHead: winapi::shared::ntdef::LIST_ENTRY`
- `FlsBitmap: winapi::shared::ntdef::PVOID`
- `FlsBitmapBits: [winapi::shared::ntdef::ULONG; 4]`
- `FlsHighIndex: winapi::shared::ntdef::ULONG`
- `WerRegistrationData: winapi::shared::ntdef::PVOID`
- `WerShipAssertPtr: winapi::shared::ntdef::PVOID`
- `pUnused: winapi::shared::ntdef::PVOID`
- `pImageHeaderHash: winapi::shared::ntdef::PVOID`
- `TracingFlags: winapi::shared::ntdef::ULONG`
- `CsrServerReadOnlySharedMemoryBase: winapi::shared::ntdef::ULONGLONG`
- `TppWorkerpListLock: winapi::um::winnt::PRTL_CRITICAL_SECTION`
- `TppWorkerpList: winapi::shared::ntdef::LIST_ENTRY`
- `WaitOnAddressHashTable: [winapi::shared::ntdef::PVOID; 128]`
- `TelemetryCoverageHeader: winapi::shared::ntdef::PVOID`
- `CloudFileFlags: winapi::shared::ntdef::ULONG`
- `CloudFileDiagFlags: winapi::shared::ntdef::ULONG`
- `PlaceholderCompatibilityMode: winapi::shared::ntdef::CHAR`
- `PlaceholderCompatibilityModeReserved: [winapi::shared::ntdef::CHAR; 7]`
- `LeapSecondData: *mut LEAP_SECOND_DATA`
- `LeapSecondFlags: winapi::shared::ntdef::ULONG`
- `NtGlobalFlag2: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn SixtySecondEnabled(self: &Self) -> ULONG`
- `fn set_SixtySecondEnabled(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`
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
- `fn ProcessPreviouslyThrottled(self: &Self) -> ULONG`
- `fn set_ProcessPreviouslyThrottled(self: & mut Self, val: ULONG)`
- `fn ProcessCurrentlyThrottled(self: &Self) -> ULONG`
- `fn set_ProcessCurrentlyThrottled(self: & mut Self, val: ULONG)`
- `fn ProcessImagesHotPatched(self: &Self) -> ULONG`
- `fn set_ProcessImagesHotPatched(self: & mut Self, val: ULONG)`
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
  - `fn clone(self: &Self) -> PEB`



## ntapi::ntpebteb::PEB_u

*Union*

**Fields:**
- `KernelCallbackTable: winapi::shared::ntdef::PVOID`
- `UserSharedInfoPtr: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PEB_u`



## ntapi::ntpebteb::PGDI_TEB_BATCH

*Type Alias*: `*mut GDI_TEB_BATCH`



## ntapi::ntpebteb::PPEB

*Type Alias*: `*mut PEB`



## ntapi::ntpebteb::PRTL_ACTIVATION_CONTEXT_STACK_FRAME

*Type Alias*: `*mut RTL_ACTIVATION_CONTEXT_STACK_FRAME`



## ntapi::ntpebteb::PTEB

*Type Alias*: `*mut TEB`



## ntapi::ntpebteb::PTEB_ACTIVE_FRAME

*Type Alias*: `*mut TEB_ACTIVE_FRAME`



## ntapi::ntpebteb::PTEB_ACTIVE_FRAME_CONTEXT

*Type Alias*: `*mut TEB_ACTIVE_FRAME_CONTEXT`



## ntapi::ntpebteb::RTL_ACTIVATION_CONTEXT_STACK_FRAME

*Struct*

**Fields:**
- `Previous: PRTL_ACTIVATION_CONTEXT_STACK_FRAME`
- `ActivationContext: *mut winapi::um::winnt::ACTIVATION_CONTEXT`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_ACTIVATION_CONTEXT_STACK_FRAME`



## ntapi::ntpebteb::TEB

*Struct*

**Fields:**
- `NtTib: winapi::um::winnt::NT_TIB`
- `EnvironmentPointer: winapi::shared::ntdef::PVOID`
- `ClientId: crate::ntapi_base::CLIENT_ID`
- `ActiveRpcHandle: winapi::shared::ntdef::PVOID`
- `ThreadLocalStoragePointer: winapi::shared::ntdef::PVOID`
- `ProcessEnvironmentBlock: PPEB`
- `LastErrorValue: winapi::shared::ntdef::ULONG`
- `CountOfOwnedCriticalSections: winapi::shared::ntdef::ULONG`
- `CsrClientThread: winapi::shared::ntdef::PVOID`
- `Win32ThreadInfo: winapi::shared::ntdef::PVOID`
- `User32Reserved: [winapi::shared::ntdef::ULONG; 26]`
- `UserReserved: [winapi::shared::ntdef::ULONG; 5]`
- `WOW32Reserved: winapi::shared::ntdef::PVOID`
- `CurrentLocale: winapi::shared::ntdef::LCID`
- `FpSoftwareStatusRegister: winapi::shared::ntdef::ULONG`
- `ReservedForDebuggerInstrumentation: [winapi::shared::ntdef::PVOID; 16]`
- `SystemReserved1: [winapi::shared::ntdef::PVOID; 30]`
- `PlaceholderCompatibilityMode: winapi::shared::ntdef::CHAR`
- `PlaceholderReserved: [winapi::shared::ntdef::CHAR; 11]`
- `ProxiedProcessId: winapi::shared::ntdef::ULONG`
- `ActivationStack: ACTIVATION_CONTEXT_STACK`
- `WorkingOnBehalfTicket: [winapi::shared::ntdef::UCHAR; 8]`
- `ExceptionCode: winapi::shared::ntdef::NTSTATUS`
- `ActivationContextStackPointer: PACTIVATION_CONTEXT_STACK`
- `InstrumentationCallbackSp: winapi::shared::basetsd::ULONG_PTR`
- `InstrumentationCallbackPreviousPc: winapi::shared::basetsd::ULONG_PTR`
- `InstrumentationCallbackPreviousSp: winapi::shared::basetsd::ULONG_PTR`
- `TxFsContext: winapi::shared::ntdef::ULONG`
- `InstrumentationCallbackDisabled: winapi::shared::ntdef::BOOLEAN`
- `GdiTebBatch: GDI_TEB_BATCH`
- `RealClientId: crate::ntapi_base::CLIENT_ID`
- `GdiCachedProcessHandle: winapi::shared::ntdef::HANDLE`
- `GdiClientPID: winapi::shared::ntdef::ULONG`
- `GdiClientTID: winapi::shared::ntdef::ULONG`
- `GdiThreadLocalInfo: winapi::shared::ntdef::PVOID`
- `Win32ClientInfo: [winapi::shared::basetsd::ULONG_PTR; 62]`
- `glDispatchTable: [winapi::shared::ntdef::PVOID; 233]`
- `glReserved1: [winapi::shared::basetsd::ULONG_PTR; 29]`
- `glReserved2: winapi::shared::ntdef::PVOID`
- `glSectionInfo: winapi::shared::ntdef::PVOID`
- `glSection: winapi::shared::ntdef::PVOID`
- `glTable: winapi::shared::ntdef::PVOID`
- `glCurrentRC: winapi::shared::ntdef::PVOID`
- `glContext: winapi::shared::ntdef::PVOID`
- `LastStatusValue: winapi::shared::ntdef::NTSTATUS`
- `StaticUnicodeString: winapi::shared::ntdef::UNICODE_STRING`
- `StaticUnicodeBuffer: [winapi::shared::ntdef::WCHAR; 261]`
- `DeallocationStack: winapi::shared::ntdef::PVOID`
- `TlsSlots: [winapi::shared::ntdef::PVOID; 64]`
- `TlsLinks: winapi::shared::ntdef::LIST_ENTRY`
- `Vdm: winapi::shared::ntdef::PVOID`
- `ReservedForNtRpc: winapi::shared::ntdef::PVOID`
- `DbgSsReserved: [winapi::shared::ntdef::PVOID; 2]`
- `HardErrorMode: winapi::shared::ntdef::ULONG`
- `Instrumentation: [winapi::shared::ntdef::PVOID; 11]`
- `ActivityId: winapi::shared::guiddef::GUID`
- `SubProcessTag: winapi::shared::ntdef::PVOID`
- `PerflibData: winapi::shared::ntdef::PVOID`
- `EtwTraceData: winapi::shared::ntdef::PVOID`
- `WinSockData: winapi::shared::ntdef::PVOID`
- `GdiBatchCount: winapi::shared::ntdef::ULONG`
- `u: TEB_u`
- `GuaranteedStackBytes: winapi::shared::ntdef::ULONG`
- `ReservedForPerf: winapi::shared::ntdef::PVOID`
- `ReservedForOle: winapi::shared::ntdef::PVOID`
- `WaitingOnLoaderLock: winapi::shared::ntdef::ULONG`
- `SavedPriorityState: winapi::shared::ntdef::PVOID`
- `ReservedForCodeCoverage: winapi::shared::basetsd::ULONG_PTR`
- `ThreadPoolData: winapi::shared::ntdef::PVOID`
- `TlsExpansionSlots: *mut winapi::shared::ntdef::PVOID`
- `DeallocationBStore: winapi::shared::ntdef::PVOID`
- `BStoreLimit: winapi::shared::ntdef::PVOID`
- `MuiGeneration: winapi::shared::ntdef::ULONG`
- `IsImpersonating: winapi::shared::ntdef::ULONG`
- `NlsCache: winapi::shared::ntdef::PVOID`
- `pShimData: winapi::shared::ntdef::PVOID`
- `HeapVirtualAffinity: winapi::shared::ntdef::USHORT`
- `LowFragHeapDataSlot: winapi::shared::ntdef::USHORT`
- `CurrentTransactionHandle: winapi::shared::ntdef::HANDLE`
- `ActiveFrame: PTEB_ACTIVE_FRAME`
- `FlsData: winapi::shared::ntdef::PVOID`
- `PreferredLanguages: winapi::shared::ntdef::PVOID`
- `UserPrefLanguages: winapi::shared::ntdef::PVOID`
- `MergedPrefLanguages: winapi::shared::ntdef::PVOID`
- `MuiImpersonation: winapi::shared::ntdef::ULONG`
- `CrossTebFlags: winapi::shared::ntdef::USHORT`
- `SameTebFlags: winapi::shared::ntdef::USHORT`
- `TxnScopeEnterCallback: winapi::shared::ntdef::PVOID`
- `TxnScopeExitCallback: winapi::shared::ntdef::PVOID`
- `TxnScopeContext: winapi::shared::ntdef::PVOID`
- `LockCount: winapi::shared::ntdef::ULONG`
- `WowTebOffset: winapi::shared::ntdef::LONG`
- `ResourceRetValue: winapi::shared::ntdef::PVOID`
- `ReservedForWdf: winapi::shared::ntdef::PVOID`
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
- `fn SkipLoaderInit(self: &Self) -> USHORT`
- `fn set_SkipLoaderInit(self: & mut Self, val: USHORT)`
- `fn SpareSameTebBits(self: &Self) -> USHORT`
- `fn set_SpareSameTebBits(self: & mut Self, val: USHORT)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TEB`



## ntapi::ntpebteb::TEB_ACTIVE_FRAME

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `Previous: *mut TEB_ACTIVE_FRAME`
- `Context: PTEB_ACTIVE_FRAME_CONTEXT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TEB_ACTIVE_FRAME`



## ntapi::ntpebteb::TEB_ACTIVE_FRAME_CONTEXT

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `FrameName: winapi::shared::ntdef::PSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TEB_ACTIVE_FRAME_CONTEXT`



## ntapi::ntpebteb::TEB_u

*Union*

**Fields:**
- `CurrentIdealProcessor: winapi::shared::ntdef::PROCESSOR_NUMBER`
- `IdealProcessorValue: winapi::shared::ntdef::ULONG`
- `s: TEB_u_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TEB_u`



## ntapi::ntpebteb::TEB_u_s

*Struct*

**Fields:**
- `ReservedPad0: winapi::shared::ntdef::UCHAR`
- `ReservedPad1: winapi::shared::ntdef::UCHAR`
- `ReservedPad2: winapi::shared::ntdef::UCHAR`
- `IdealProcessor: winapi::shared::ntdef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TEB_u_s`



