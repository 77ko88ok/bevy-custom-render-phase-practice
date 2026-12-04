**ntapi > ntpfapi**

# Module: ntpfapi

## Contents

**Structs**

- [`PFS_PRIVATE_PAGE_SOURCE`](#pfs_private_page_source)
- [`PF_BOOT_CONTROL`](#pf_boot_control)
- [`PF_MEMORY_LIST_INFO`](#pf_memory_list_info)
- [`PF_MEMORY_LIST_NODE`](#pf_memory_list_node)
- [`PF_PFN_PRIO_REQUEST`](#pf_pfn_prio_request)
- [`PF_PHYSICAL_MEMORY_RANGE`](#pf_physical_memory_range)
- [`PF_PHYSICAL_MEMORY_RANGE_INFO`](#pf_physical_memory_range_info)
- [`PF_PRIVSOURCE_INFO`](#pf_privsource_info)
- [`PF_PRIVSOURCE_QUERY_REQUEST`](#pf_privsource_query_request)
- [`PF_REPURPOSED_BY_PREFETCH_INFO`](#pf_repurposed_by_prefetch_info)
- [`PF_SCENARIO_PHASE_INFO`](#pf_scenario_phase_info)
- [`PF_SYSTEM_PREFETCH_PARAMETERS`](#pf_system_prefetch_parameters)
- [`PF_SYSTEM_SUPERFETCH_PARAMETERS`](#pf_system_superfetch_parameters)
- [`PF_TRACE_LIMITS`](#pf_trace_limits)
- [`PREFETCHER_INFORMATION`](#prefetcher_information)
- [`SUPERFETCH_INFORMATION`](#superfetch_information)

**Unions**

- [`PFS_PRIVATE_PAGE_SOURCE_u`](#pfs_private_page_source_u)
- [`PF_PRIVSOURCE_INFO_u`](#pf_privsource_info_u)

**Constants**

- [`PF_BOOT_CONTROL_VERSION`](#pf_boot_control_version)
- [`PF_MEMORY_LIST_INFO_VERSION`](#pf_memory_list_info_version)
- [`PF_PFN_PRIO_REQUEST_QUERY_MEMORY_LIST`](#pf_pfn_prio_request_query_memory_list)
- [`PF_PFN_PRIO_REQUEST_VALID_FLAGS`](#pf_pfn_prio_request_valid_flags)
- [`PF_PFN_PRIO_REQUEST_VERSION`](#pf_pfn_prio_request_version)
- [`PF_PHYSICAL_MEMORY_RANGE_INFO_VERSION`](#pf_physical_memory_range_info_version)
- [`PF_PRIVSOURCE_QUERY_REQUEST_VERSION`](#pf_privsource_query_request_version)
- [`PF_REPURPOSED_BY_PREFETCH_INFO_VERSION`](#pf_repurposed_by_prefetch_info_version)
- [`PF_SCENARIO_PHASE_INFO_VERSION`](#pf_scenario_phase_info_version)
- [`PREFETCHER_INFORMATION_MAGIC`](#prefetcher_information_magic)
- [`PREFETCHER_INFORMATION_VERSION`](#prefetcher_information_version)
- [`PfBootAcceptedRegistryInitPhase`](#pfbootacceptedregistryinitphase)
- [`PfBootDriverInitPhase`](#pfbootdriverinitphase)
- [`PfKernelInitPhase`](#pfkernelinitphase)
- [`PfMaxBootPhaseId`](#pfmaxbootphaseid)
- [`PfPostVideoInitPhase`](#pfpostvideoinitphase)
- [`PfSMRegistryInitPhase`](#pfsmregistryinitphase)
- [`PfScenarioTypeFUS`](#pfscenariotypefus)
- [`PfScenarioTypeHibernate`](#pfscenariotypehibernate)
- [`PfScenarioTypeMax`](#pfscenariotypemax)
- [`PfScenarioTypeNone`](#pfscenariotypenone)
- [`PfScenarioTypeStandby`](#pfscenariotypestandby)
- [`PfSessionManagerInitPhase`](#pfsessionmanagerinitphase)
- [`PfSvDisabled`](#pfsvdisabled)
- [`PfSvEnabled`](#pfsvenabled)
- [`PfSvMaxEnableStatus`](#pfsvmaxenablestatus)
- [`PfSvNotSpecified`](#pfsvnotspecified)
- [`PfSystemDriverInitPhase`](#pfsystemdriverinitphase)
- [`PfUserShellReadyPhase`](#pfusershellreadyphase)
- [`PfVideoInitPhase`](#pfvideoinitphase)
- [`PfsPrivateSourceKernel`](#pfsprivatesourcekernel)
- [`PfsPrivateSourceMax`](#pfsprivatesourcemax)
- [`PfsPrivateSourceProcess`](#pfsprivatesourceprocess)
- [`PfsPrivateSourceSession`](#pfsprivatesourcesession)
- [`PrefetcherBootControl`](#prefetcherbootcontrol)
- [`PrefetcherBootPhase`](#prefetcherbootphase)
- [`PrefetcherRetrieveBootLoaderTrace`](#prefetcherretrievebootloadertrace)
- [`PrefetcherRetrieveTrace`](#prefetcherretrievetrace)
- [`PrefetcherSystemParameters`](#prefetchersystemparameters)
- [`SUPERFETCH_INFORMATION_MAGIC`](#superfetch_information_magic)
- [`SUPERFETCH_INFORMATION_VERSION`](#superfetch_information_version)
- [`SuperfetchGenerateTrace`](#superfetchgeneratetrace)
- [`SuperfetchInformationMax`](#superfetchinformationmax)
- [`SuperfetchLogEvent`](#superfetchlogevent)
- [`SuperfetchMemoryListQuery`](#superfetchmemorylistquery)
- [`SuperfetchMemoryRangesQuery`](#superfetchmemoryrangesquery)
- [`SuperfetchPfnQuery`](#superfetchpfnquery)
- [`SuperfetchPfnSetPriority`](#superfetchpfnsetpriority)
- [`SuperfetchPrefetch`](#superfetchprefetch)
- [`SuperfetchPrivSourceQuery`](#superfetchprivsourcequery)
- [`SuperfetchRepurposedByPrefetch`](#superfetchrepurposedbyprefetch)
- [`SuperfetchRetrieveTrace`](#superfetchretrievetrace)
- [`SuperfetchRobustnessControl`](#superfetchrobustnesscontrol)
- [`SuperfetchScenarioPhase`](#superfetchscenariophase)
- [`SuperfetchScenarioPrefetch`](#superfetchscenarioprefetch)
- [`SuperfetchScenarioQuery`](#superfetchscenarioquery)
- [`SuperfetchSequenceNumberQuery`](#superfetchsequencenumberquery)
- [`SuperfetchSystemParameters`](#superfetchsystemparameters)
- [`SuperfetchTimeControl`](#superfetchtimecontrol)
- [`SuperfetchTracingControl`](#superfetchtracingcontrol)
- [`SuperfetchTrimWhileAgingControl`](#superfetchtrimwhileagingcontrol)
- [`SuperfetchWorkerPriority`](#superfetchworkerpriority)

**Type Aliases**

- [`PFS_PRIVATE_PAGE_SOURCE_TYPE`](#pfs_private_page_source_type)
- [`PF_BOOT_PHASE_ID`](#pf_boot_phase_id)
- [`PF_ENABLE_STATUS`](#pf_enable_status)
- [`PF_PHASED_SCENARIO_TYPE`](#pf_phased_scenario_type)
- [`PPFS_PRIVATE_PAGE_SOURCE`](#ppfs_private_page_source)
- [`PPF_BOOT_CONTROL`](#ppf_boot_control)
- [`PPF_MEMORY_LIST_INFO`](#ppf_memory_list_info)
- [`PPF_MEMORY_LIST_NODE`](#ppf_memory_list_node)
- [`PPF_PFN_PRIO_REQUEST`](#ppf_pfn_prio_request)
- [`PPF_PHYSICAL_MEMORY_RANGE`](#ppf_physical_memory_range)
- [`PPF_PHYSICAL_MEMORY_RANGE_INFO`](#ppf_physical_memory_range_info)
- [`PPF_PRIVSOURCE_INFO`](#ppf_privsource_info)
- [`PPF_PRIVSOURCE_QUERY_REQUEST`](#ppf_privsource_query_request)
- [`PPF_REPURPOSED_BY_PREFETCH_INFO`](#ppf_repurposed_by_prefetch_info)
- [`PPF_SCENARIO_PHASE_INFO`](#ppf_scenario_phase_info)
- [`PPF_SYSTEM_PREFETCH_PARAMETERS`](#ppf_system_prefetch_parameters)
- [`PPF_SYSTEM_SUPERFETCH_PARAMETERS`](#ppf_system_superfetch_parameters)
- [`PPF_TRACE_LIMITS`](#ppf_trace_limits)
- [`PPREFETCHER_INFORMATION`](#pprefetcher_information)
- [`PREFETCHER_INFORMATION_CLASS`](#prefetcher_information_class)
- [`PSUPERFETCH_INFORMATION`](#psuperfetch_information)
- [`SUPERFETCH_INFORMATION_CLASS`](#superfetch_information_class)

---

## ntapi::ntpfapi::PFS_PRIVATE_PAGE_SOURCE

*Struct*

**Fields:**
- `Type: PFS_PRIVATE_PAGE_SOURCE_TYPE`
- `u: PFS_PRIVATE_PAGE_SOURCE_u`
- `ImagePathHash: winapi::shared::ntdef::ULONG`
- `UniqueProcessHash: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PFS_PRIVATE_PAGE_SOURCE`



## ntapi::ntpfapi::PFS_PRIVATE_PAGE_SOURCE_TYPE

*Type Alias*: `u32`



## ntapi::ntpfapi::PFS_PRIVATE_PAGE_SOURCE_u

*Union*

**Fields:**
- `SessionId: winapi::shared::ntdef::ULONG`
- `ProcessId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PFS_PRIVATE_PAGE_SOURCE_u`



## ntapi::ntpfapi::PF_BOOT_CONTROL

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `DisableBootPrefetching: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_BOOT_CONTROL`



## ntapi::ntpfapi::PF_BOOT_CONTROL_VERSION

*Constant*: `u32`



## ntapi::ntpfapi::PF_BOOT_PHASE_ID

*Type Alias*: `u32`



## ntapi::ntpfapi::PF_ENABLE_STATUS

*Type Alias*: `u32`



## ntapi::ntpfapi::PF_MEMORY_LIST_INFO

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Size: winapi::shared::ntdef::ULONG`
- `NodeCount: winapi::shared::ntdef::ULONG`
- `Nodes: [PF_MEMORY_LIST_NODE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_MEMORY_LIST_INFO`



## ntapi::ntpfapi::PF_MEMORY_LIST_INFO_VERSION

*Constant*: `u32`



## ntapi::ntpfapi::PF_MEMORY_LIST_NODE

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONGLONG`
- `StandbyLowPageCount: winapi::shared::ntdef::ULONGLONG`
- `StandbyMediumPageCount: winapi::shared::ntdef::ULONGLONG`
- `StandbyHighPageCount: winapi::shared::ntdef::ULONGLONG`
- `FreePageCount: winapi::shared::ntdef::ULONGLONG`
- `ModifiedPageCount: winapi::shared::ntdef::ULONGLONG`

**Methods:**

- `fn Node(self: &Self) -> ULONGLONG`
- `fn set_Node(self: & mut Self, val: ULONGLONG)`
- `fn Spare(self: &Self) -> ULONGLONG`
- `fn set_Spare(self: & mut Self, val: ULONGLONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_MEMORY_LIST_NODE`



## ntapi::ntpfapi::PF_PFN_PRIO_REQUEST

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `RequestFlags: winapi::shared::ntdef::ULONG`
- `PfnCount: winapi::shared::basetsd::ULONG_PTR`
- `MemInfo: crate::ntexapi::SYSTEM_MEMORY_LIST_INFORMATION`
- `PageData: [crate::ntmmapi::MMPFN_IDENTITY; 256]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_PFN_PRIO_REQUEST`



## ntapi::ntpfapi::PF_PFN_PRIO_REQUEST_QUERY_MEMORY_LIST

*Constant*: `u32`



## ntapi::ntpfapi::PF_PFN_PRIO_REQUEST_VALID_FLAGS

*Constant*: `u32`



## ntapi::ntpfapi::PF_PFN_PRIO_REQUEST_VERSION

*Constant*: `u32`



## ntapi::ntpfapi::PF_PHASED_SCENARIO_TYPE

*Type Alias*: `u32`



## ntapi::ntpfapi::PF_PHYSICAL_MEMORY_RANGE

*Struct*

**Fields:**
- `BasePfn: winapi::shared::basetsd::ULONG_PTR`
- `PageCount: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_PHYSICAL_MEMORY_RANGE`



## ntapi::ntpfapi::PF_PHYSICAL_MEMORY_RANGE_INFO

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `RangeCount: winapi::shared::ntdef::ULONG`
- `Ranges: [PF_PHYSICAL_MEMORY_RANGE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_PHYSICAL_MEMORY_RANGE_INFO`



## ntapi::ntpfapi::PF_PHYSICAL_MEMORY_RANGE_INFO_VERSION

*Constant*: `u32`



## ntapi::ntpfapi::PF_PRIVSOURCE_INFO

*Struct*

**Fields:**
- `DbInfo: PFS_PRIVATE_PAGE_SOURCE`
- `EProcess: winapi::shared::ntdef::PVOID`
- `WsPrivatePages: winapi::shared::basetsd::SIZE_T`
- `TotalPrivatePages: winapi::shared::basetsd::SIZE_T`
- `SessionID: winapi::shared::ntdef::ULONG`
- `ImageName: [winapi::shared::ntdef::CHAR; 16]`
- `u: PF_PRIVSOURCE_INFO_u`
- `WsTotalPages: winapi::shared::basetsd::ULONG_PTR`
- `DeepFreezeTimeMs: winapi::shared::ntdef::ULONG`
- `BitFields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn ModernApp(self: &Self) -> ULONG`
- `fn set_ModernApp(self: & mut Self, val: ULONG)`
- `fn DeepFrozen(self: &Self) -> ULONG`
- `fn set_DeepFrozen(self: & mut Self, val: ULONG)`
- `fn Foreground(self: &Self) -> ULONG`
- `fn set_Foreground(self: & mut Self, val: ULONG)`
- `fn PerProcessStore(self: &Self) -> ULONG`
- `fn set_PerProcessStore(self: & mut Self, val: ULONG)`
- `fn Spare(self: &Self) -> ULONG`
- `fn set_Spare(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_PRIVSOURCE_INFO`



## ntapi::ntpfapi::PF_PRIVSOURCE_INFO_u

*Union*

**Fields:**
- `WsSwapPages: winapi::shared::basetsd::ULONG_PTR`
- `SessionPagedPoolPages: winapi::shared::basetsd::ULONG_PTR`
- `StoreSizePages: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_PRIVSOURCE_INFO_u`



## ntapi::ntpfapi::PF_PRIVSOURCE_QUERY_REQUEST

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `InfoCount: winapi::shared::ntdef::ULONG`
- `InfoArray: [PF_PRIVSOURCE_INFO; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_PRIVSOURCE_QUERY_REQUEST`



## ntapi::ntpfapi::PF_PRIVSOURCE_QUERY_REQUEST_VERSION

*Constant*: `u32`



## ntapi::ntpfapi::PF_REPURPOSED_BY_PREFETCH_INFO

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `RepurposedByPrefetch: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_REPURPOSED_BY_PREFETCH_INFO`



## ntapi::ntpfapi::PF_REPURPOSED_BY_PREFETCH_INFO_VERSION

*Constant*: `u32`



## ntapi::ntpfapi::PF_SCENARIO_PHASE_INFO

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `ScenType: PF_PHASED_SCENARIO_TYPE`
- `PhaseId: winapi::shared::ntdef::ULONG`
- `SequenceNumber: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `FUSUserId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_SCENARIO_PHASE_INFO`



## ntapi::ntpfapi::PF_SCENARIO_PHASE_INFO_VERSION

*Constant*: `u32`



## ntapi::ntpfapi::PF_SYSTEM_PREFETCH_PARAMETERS

*Struct*

**Fields:**
- `EnableStatus: [PF_ENABLE_STATUS; 2]`
- `TraceLimits: [PF_TRACE_LIMITS; 2]`
- `MaxNumActiveTraces: winapi::shared::ntdef::ULONG`
- `MaxNumSavedTraces: winapi::shared::ntdef::ULONG`
- `RootDirPath: [winapi::shared::ntdef::WCHAR; 32]`
- `HostingApplicationList: [winapi::shared::ntdef::WCHAR; 128]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_SYSTEM_PREFETCH_PARAMETERS`



## ntapi::ntpfapi::PF_SYSTEM_SUPERFETCH_PARAMETERS

*Struct*

**Fields:**
- `EnabledComponents: winapi::shared::ntdef::ULONG`
- `BootID: winapi::shared::ntdef::ULONG`
- `SavedSectInfoTracesMax: winapi::shared::ntdef::ULONG`
- `SavedPageAccessTracesMax: winapi::shared::ntdef::ULONG`
- `ScenarioPrefetchTimeoutStandby: winapi::shared::ntdef::ULONG`
- `ScenarioPrefetchTimeoutHibernate: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_SYSTEM_SUPERFETCH_PARAMETERS`



## ntapi::ntpfapi::PF_TRACE_LIMITS

*Struct*

**Fields:**
- `MaxNumPages: winapi::shared::ntdef::ULONG`
- `MaxNumSections: winapi::shared::ntdef::ULONG`
- `TimerPeriod: winapi::shared::ntdef::LONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PF_TRACE_LIMITS`



## ntapi::ntpfapi::PPFS_PRIVATE_PAGE_SOURCE

*Type Alias*: `*mut PFS_PRIVATE_PAGE_SOURCE`



## ntapi::ntpfapi::PPF_BOOT_CONTROL

*Type Alias*: `*mut PF_BOOT_CONTROL`



## ntapi::ntpfapi::PPF_MEMORY_LIST_INFO

*Type Alias*: `*mut PF_MEMORY_LIST_INFO`



## ntapi::ntpfapi::PPF_MEMORY_LIST_NODE

*Type Alias*: `*mut PF_MEMORY_LIST_NODE`



## ntapi::ntpfapi::PPF_PFN_PRIO_REQUEST

*Type Alias*: `*mut PF_PFN_PRIO_REQUEST`



## ntapi::ntpfapi::PPF_PHYSICAL_MEMORY_RANGE

*Type Alias*: `*mut PF_PHYSICAL_MEMORY_RANGE`



## ntapi::ntpfapi::PPF_PHYSICAL_MEMORY_RANGE_INFO

*Type Alias*: `*mut PF_PHYSICAL_MEMORY_RANGE_INFO`



## ntapi::ntpfapi::PPF_PRIVSOURCE_INFO

*Type Alias*: `*mut PF_PRIVSOURCE_INFO`



## ntapi::ntpfapi::PPF_PRIVSOURCE_QUERY_REQUEST

*Type Alias*: `*mut PF_PRIVSOURCE_QUERY_REQUEST`



## ntapi::ntpfapi::PPF_REPURPOSED_BY_PREFETCH_INFO

*Type Alias*: `*mut PF_REPURPOSED_BY_PREFETCH_INFO`



## ntapi::ntpfapi::PPF_SCENARIO_PHASE_INFO

*Type Alias*: `*mut PF_SCENARIO_PHASE_INFO`



## ntapi::ntpfapi::PPF_SYSTEM_PREFETCH_PARAMETERS

*Type Alias*: `*mut PF_SYSTEM_PREFETCH_PARAMETERS`



## ntapi::ntpfapi::PPF_SYSTEM_SUPERFETCH_PARAMETERS

*Type Alias*: `*mut PF_SYSTEM_SUPERFETCH_PARAMETERS`



## ntapi::ntpfapi::PPF_TRACE_LIMITS

*Type Alias*: `*mut PF_TRACE_LIMITS`



## ntapi::ntpfapi::PPREFETCHER_INFORMATION

*Type Alias*: `*mut PREFETCHER_INFORMATION`



## ntapi::ntpfapi::PREFETCHER_INFORMATION

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Magic: winapi::shared::ntdef::ULONG`
- `PrefetcherInformationClass: PREFETCHER_INFORMATION_CLASS`
- `PrefetcherInformation: winapi::shared::ntdef::PVOID`
- `PrefetcherInformationLength: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PREFETCHER_INFORMATION`



## ntapi::ntpfapi::PREFETCHER_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntpfapi::PREFETCHER_INFORMATION_MAGIC

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpfapi::PREFETCHER_INFORMATION_VERSION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpfapi::PSUPERFETCH_INFORMATION

*Type Alias*: `*mut SUPERFETCH_INFORMATION`



## ntapi::ntpfapi::PfBootAcceptedRegistryInitPhase

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfBootDriverInitPhase

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfKernelInitPhase

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfMaxBootPhaseId

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfPostVideoInitPhase

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfSMRegistryInitPhase

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfScenarioTypeFUS

*Constant*: `PF_PHASED_SCENARIO_TYPE`



## ntapi::ntpfapi::PfScenarioTypeHibernate

*Constant*: `PF_PHASED_SCENARIO_TYPE`



## ntapi::ntpfapi::PfScenarioTypeMax

*Constant*: `PF_PHASED_SCENARIO_TYPE`



## ntapi::ntpfapi::PfScenarioTypeNone

*Constant*: `PF_PHASED_SCENARIO_TYPE`



## ntapi::ntpfapi::PfScenarioTypeStandby

*Constant*: `PF_PHASED_SCENARIO_TYPE`



## ntapi::ntpfapi::PfSessionManagerInitPhase

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfSvDisabled

*Constant*: `PF_ENABLE_STATUS`



## ntapi::ntpfapi::PfSvEnabled

*Constant*: `PF_ENABLE_STATUS`



## ntapi::ntpfapi::PfSvMaxEnableStatus

*Constant*: `PF_ENABLE_STATUS`



## ntapi::ntpfapi::PfSvNotSpecified

*Constant*: `PF_ENABLE_STATUS`



## ntapi::ntpfapi::PfSystemDriverInitPhase

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfUserShellReadyPhase

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfVideoInitPhase

*Constant*: `PF_BOOT_PHASE_ID`



## ntapi::ntpfapi::PfsPrivateSourceKernel

*Constant*: `PFS_PRIVATE_PAGE_SOURCE_TYPE`



## ntapi::ntpfapi::PfsPrivateSourceMax

*Constant*: `PFS_PRIVATE_PAGE_SOURCE_TYPE`



## ntapi::ntpfapi::PfsPrivateSourceProcess

*Constant*: `PFS_PRIVATE_PAGE_SOURCE_TYPE`



## ntapi::ntpfapi::PfsPrivateSourceSession

*Constant*: `PFS_PRIVATE_PAGE_SOURCE_TYPE`



## ntapi::ntpfapi::PrefetcherBootControl

*Constant*: `PREFETCHER_INFORMATION_CLASS`



## ntapi::ntpfapi::PrefetcherBootPhase

*Constant*: `PREFETCHER_INFORMATION_CLASS`



## ntapi::ntpfapi::PrefetcherRetrieveBootLoaderTrace

*Constant*: `PREFETCHER_INFORMATION_CLASS`



## ntapi::ntpfapi::PrefetcherRetrieveTrace

*Constant*: `PREFETCHER_INFORMATION_CLASS`



## ntapi::ntpfapi::PrefetcherSystemParameters

*Constant*: `PREFETCHER_INFORMATION_CLASS`



## ntapi::ntpfapi::SUPERFETCH_INFORMATION

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::ULONG`
- `Magic: winapi::shared::ntdef::ULONG`
- `InfoClass: SUPERFETCH_INFORMATION_CLASS`
- `Data: winapi::shared::ntdef::PVOID`
- `Length: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SUPERFETCH_INFORMATION`



## ntapi::ntpfapi::SUPERFETCH_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntpfapi::SUPERFETCH_INFORMATION_MAGIC

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpfapi::SUPERFETCH_INFORMATION_VERSION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntpfapi::SuperfetchGenerateTrace

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchInformationMax

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchLogEvent

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchMemoryListQuery

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchMemoryRangesQuery

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchPfnQuery

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchPfnSetPriority

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchPrefetch

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchPrivSourceQuery

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchRepurposedByPrefetch

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchRetrieveTrace

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchRobustnessControl

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchScenarioPhase

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchScenarioPrefetch

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchScenarioQuery

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchSequenceNumberQuery

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchSystemParameters

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchTimeControl

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchTracingControl

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchTrimWhileAgingControl

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



## ntapi::ntpfapi::SuperfetchWorkerPriority

*Constant*: `SUPERFETCH_INFORMATION_CLASS`



