**ntapi > ntmmapi**

# Module: ntmmapi

## Contents

**Structs**

- [`CFG_CALL_TARGET_LIST_INFORMATION`](#cfg_call_target_list_information)
- [`FILEOFFSET_INFORMATION`](#fileoffset_information)
- [`MEMORY_ENCLAVE_IMAGE_INFORMATION`](#memory_enclave_image_information)
- [`MEMORY_FRAME_INFORMATION`](#memory_frame_information)
- [`MEMORY_IMAGE_INFORMATION`](#memory_image_information)
- [`MEMORY_PARTITION_CONFIGURATION_INFORMATION`](#memory_partition_configuration_information)
- [`MEMORY_PARTITION_INITIAL_ADD_INFORMATION`](#memory_partition_initial_add_information)
- [`MEMORY_PARTITION_MEMORY_EVENTS_INFORMATION`](#memory_partition_memory_events_information)
- [`MEMORY_PARTITION_PAGEFILE_INFORMATION`](#memory_partition_pagefile_information)
- [`MEMORY_PARTITION_PAGE_COMBINE_INFORMATION`](#memory_partition_page_combine_information)
- [`MEMORY_PARTITION_PAGE_RANGE`](#memory_partition_page_range)
- [`MEMORY_PARTITION_TRANSFER_INFORMATION`](#memory_partition_transfer_information)
- [`MEMORY_RANGE_ENTRY`](#memory_range_entry)
- [`MEMORY_REGION_INFORMATION`](#memory_region_information)
- [`MEMORY_SHARED_COMMIT_INFORMATION`](#memory_shared_commit_information)
- [`MEMORY_WORKING_SET_BLOCK`](#memory_working_set_block)
- [`MEMORY_WORKING_SET_EX_BLOCK`](#memory_working_set_ex_block)
- [`MEMORY_WORKING_SET_EX_INFORMATION`](#memory_working_set_ex_information)
- [`MEMORY_WORKING_SET_INFORMATION`](#memory_working_set_information)
- [`MMPFN_IDENTITY`](#mmpfn_identity)
- [`MMPFN_MEMSNAP_INFORMATION`](#mmpfn_memsnap_information)
- [`PAGEDIR_INFORMATION`](#pagedir_information)
- [`SECTION_BASIC_INFORMATION`](#section_basic_information)
- [`SECTION_IMAGE_INFORMATION`](#section_image_information)
- [`SECTION_IMAGE_INFORMATION_u1_s`](#section_image_information_u1_s)
- [`SECTION_IMAGE_INFORMATION_u2_s`](#section_image_information_u2_s)
- [`SECTION_INTERNAL_IMAGE_INFORMATION`](#section_internal_image_information)
- [`UNIQUE_PROCESS_INFORMATION`](#unique_process_information)

**Unions**

- [`MEMORY_WORKING_SET_EX_BLOCK_u`](#memory_working_set_ex_block_u)
- [`MMPFN_IDENTITY_u1`](#mmpfn_identity_u1)
- [`MMPFN_IDENTITY_u2`](#mmpfn_identity_u2)
- [`SECTION_IMAGE_INFORMATION_u1`](#section_image_information_u1)
- [`SECTION_IMAGE_INFORMATION_u2`](#section_image_information_u2)

**Functions**

- [`NtAllocateUserPhysicalPages`](#ntallocateuserphysicalpages)
- [`NtAllocateVirtualMemory`](#ntallocatevirtualmemory)
- [`NtAreMappedFilesTheSame`](#ntaremappedfilesthesame)
- [`NtCreatePagingFile`](#ntcreatepagingfile)
- [`NtCreatePartition`](#ntcreatepartition)
- [`NtCreateSection`](#ntcreatesection)
- [`NtCreateSectionEx`](#ntcreatesectionex)
- [`NtExtendSection`](#ntextendsection)
- [`NtFlushInstructionCache`](#ntflushinstructioncache)
- [`NtFlushWriteBuffer`](#ntflushwritebuffer)
- [`NtFreeUserPhysicalPages`](#ntfreeuserphysicalpages)
- [`NtFreeVirtualMemory`](#ntfreevirtualmemory)
- [`NtGetWriteWatch`](#ntgetwritewatch)
- [`NtLockVirtualMemory`](#ntlockvirtualmemory)
- [`NtManagePartition`](#ntmanagepartition)
- [`NtMapUserPhysicalPages`](#ntmapuserphysicalpages)
- [`NtMapUserPhysicalPagesScatter`](#ntmapuserphysicalpagesscatter)
- [`NtMapViewOfSection`](#ntmapviewofsection)
- [`NtOpenPartition`](#ntopenpartition)
- [`NtOpenSection`](#ntopensection)
- [`NtOpenSession`](#ntopensession)
- [`NtProtectVirtualMemory`](#ntprotectvirtualmemory)
- [`NtQuerySection`](#ntquerysection)
- [`NtQueryVirtualMemory`](#ntqueryvirtualmemory)
- [`NtReadVirtualMemory`](#ntreadvirtualmemory)
- [`NtResetWriteWatch`](#ntresetwritewatch)
- [`NtSetInformationVirtualMemory`](#ntsetinformationvirtualmemory)
- [`NtUnlockVirtualMemory`](#ntunlockvirtualmemory)
- [`NtUnmapViewOfSection`](#ntunmapviewofsection)
- [`NtUnmapViewOfSectionEx`](#ntunmapviewofsectionex)
- [`NtWriteVirtualMemory`](#ntwritevirtualmemory)

**Constants**

- [`MEMORY_PARTITION_ALL_ACCESS`](#memory_partition_all_access)
- [`MEMORY_PARTITION_MODIFY_ACCESS`](#memory_partition_modify_access)
- [`MEMORY_PARTITION_QUERY_ACCESS`](#memory_partition_query_access)
- [`MEM_EXECUTE_OPTION_DISABLE`](#mem_execute_option_disable)
- [`MEM_EXECUTE_OPTION_DISABLE_THUNK_EMULATION`](#mem_execute_option_disable_thunk_emulation)
- [`MEM_EXECUTE_OPTION_ENABLE`](#mem_execute_option_enable)
- [`MEM_EXECUTE_OPTION_EXECUTE_DISPATCH_ENABLE`](#mem_execute_option_execute_dispatch_enable)
- [`MEM_EXECUTE_OPTION_IMAGE_DISPATCH_ENABLE`](#mem_execute_option_image_dispatch_enable)
- [`MEM_EXECUTE_OPTION_PERMANENT`](#mem_execute_option_permanent)
- [`MEM_EXECUTE_OPTION_VALID_FLAGS`](#mem_execute_option_valid_flags)
- [`MMPFNLIST_ACTIVE`](#mmpfnlist_active)
- [`MMPFNLIST_BAD`](#mmpfnlist_bad)
- [`MMPFNLIST_FREE`](#mmpfnlist_free)
- [`MMPFNLIST_MODIFIED`](#mmpfnlist_modified)
- [`MMPFNLIST_MODIFIEDNOWRITE`](#mmpfnlist_modifiednowrite)
- [`MMPFNLIST_STANDBY`](#mmpfnlist_standby)
- [`MMPFNLIST_TRANSITION`](#mmpfnlist_transition)
- [`MMPFNLIST_ZERO`](#mmpfnlist_zero)
- [`MMPFNUSE_AWEPAGE`](#mmpfnuse_awepage)
- [`MMPFNUSE_DRIVERLOCKPAGE`](#mmpfnuse_driverlockpage)
- [`MMPFNUSE_FILE`](#mmpfnuse_file)
- [`MMPFNUSE_KERNELSTACK`](#mmpfnuse_kernelstack)
- [`MMPFNUSE_METAFILE`](#mmpfnuse_metafile)
- [`MMPFNUSE_NONPAGEDPOOL`](#mmpfnuse_nonpagedpool)
- [`MMPFNUSE_PAGEDPOOL`](#mmpfnuse_pagedpool)
- [`MMPFNUSE_PAGEFILEMAPPED`](#mmpfnuse_pagefilemapped)
- [`MMPFNUSE_PAGETABLE`](#mmpfnuse_pagetable)
- [`MMPFNUSE_PROCESSPRIVATE`](#mmpfnuse_processprivate)
- [`MMPFNUSE_SESSIONPRIVATE`](#mmpfnuse_sessionprivate)
- [`MMPFNUSE_SYSTEMPTE`](#mmpfnuse_systempte)
- [`MaxSectionInfoClass`](#maxsectioninfoclass)
- [`MemoryBasicInformation`](#memorybasicinformation)
- [`MemoryBasicInformationCapped`](#memorybasicinformationcapped)
- [`MemoryEnclaveImageInformation`](#memoryenclaveimageinformation)
- [`MemoryImageInformation`](#memoryimageinformation)
- [`MemoryLocationInvalid`](#memorylocationinvalid)
- [`MemoryLocationPagefile`](#memorylocationpagefile)
- [`MemoryLocationReserved`](#memorylocationreserved)
- [`MemoryLocationResident`](#memorylocationresident)
- [`MemoryMappedFilenameInformation`](#memorymappedfilenameinformation)
- [`MemoryPrivilegedBasicInformation`](#memoryprivilegedbasicinformation)
- [`MemoryRegionInformation`](#memoryregioninformation)
- [`MemoryRegionInformationEx`](#memoryregioninformationex)
- [`MemorySharedCommitInformation`](#memorysharedcommitinformation)
- [`MemoryWorkingSetExInformation`](#memoryworkingsetexinformation)
- [`MemoryWorkingSetInformation`](#memoryworkingsetinformation)
- [`SEC_BASED`](#sec_based)
- [`SEC_GLOBAL`](#sec_global)
- [`SEC_NO_CHANGE`](#sec_no_change)
- [`SectionBasicInformation`](#sectionbasicinformation)
- [`SectionImageInformation`](#sectionimageinformation)
- [`SectionInternalImageInformation`](#sectioninternalimageinformation)
- [`SectionOriginalBaseInformation`](#sectionoriginalbaseinformation)
- [`SectionRelocationInformation`](#sectionrelocationinformation)
- [`SystemMemoryPartitionAddPagefile`](#systemmemorypartitionaddpagefile)
- [`SystemMemoryPartitionCombineMemory`](#systemmemorypartitioncombinememory)
- [`SystemMemoryPartitionGetMemoryEvents`](#systemmemorypartitiongetmemoryevents)
- [`SystemMemoryPartitionInformation`](#systemmemorypartitioninformation)
- [`SystemMemoryPartitionInitialAddMemory`](#systemmemorypartitioninitialaddmemory)
- [`SystemMemoryPartitionMax`](#systemmemorypartitionmax)
- [`SystemMemoryPartitionMoveMemory`](#systemmemorypartitionmovememory)
- [`ViewShare`](#viewshare)
- [`ViewUnmap`](#viewunmap)
- [`VmCfgCallTargetInformation`](#vmcfgcalltargetinformation)
- [`VmPageDirtyStateInformation`](#vmpagedirtystateinformation)
- [`VmPagePriorityInformation`](#vmpagepriorityinformation)
- [`VmPrefetchInformation`](#vmprefetchinformation)

**Type Aliases**

- [`MEMORY_INFORMATION_CLASS`](#memory_information_class)
- [`MEMORY_PARTITION_INFORMATION_CLASS`](#memory_partition_information_class)
- [`MEMORY_WORKING_SET_EX_LOCATION`](#memory_working_set_ex_location)
- [`PCFG_CALL_TARGET_LIST_INFORMATION`](#pcfg_call_target_list_information)
- [`PMEMORY_ENCLAVE_IMAGE_INFORMATION`](#pmemory_enclave_image_information)
- [`PMEMORY_IMAGE_INFORMATION`](#pmemory_image_information)
- [`PMEMORY_PARTITION_CONFIGURATION_INFORMATION`](#pmemory_partition_configuration_information)
- [`PMEMORY_PARTITION_INITIAL_ADD_INFORMATION`](#pmemory_partition_initial_add_information)
- [`PMEMORY_PARTITION_MEMORY_EVENTS_INFORMATION`](#pmemory_partition_memory_events_information)
- [`PMEMORY_PARTITION_PAGEFILE_INFORMATION`](#pmemory_partition_pagefile_information)
- [`PMEMORY_PARTITION_PAGE_COMBINE_INFORMATION`](#pmemory_partition_page_combine_information)
- [`PMEMORY_PARTITION_PAGE_RANGE`](#pmemory_partition_page_range)
- [`PMEMORY_PARTITION_TRANSFER_INFORMATION`](#pmemory_partition_transfer_information)
- [`PMEMORY_RANGE_ENTRY`](#pmemory_range_entry)
- [`PMEMORY_REGION_INFORMATION`](#pmemory_region_information)
- [`PMEMORY_SHARED_COMMIT_INFORMATION`](#pmemory_shared_commit_information)
- [`PMEMORY_WORKING_SET_BLOCK`](#pmemory_working_set_block)
- [`PMEMORY_WORKING_SET_EX_BLOCK`](#pmemory_working_set_ex_block)
- [`PMEMORY_WORKING_SET_EX_INFORMATION`](#pmemory_working_set_ex_information)
- [`PMEMORY_WORKING_SET_INFORMATION`](#pmemory_working_set_information)
- [`PMMPFN_IDENTITY`](#pmmpfn_identity)
- [`PMMPFN_MEMSNAP_INFORMATION`](#pmmpfn_memsnap_information)
- [`PSECTION_BASIC_INFORMATION`](#psection_basic_information)
- [`PSECTION_IMAGE_INFORMATION`](#psection_image_information)
- [`PSECTION_INTERNAL_IMAGE_INFORMATION`](#psection_internal_image_information)
- [`PUNIQUE_PROCESS_INFORMATION`](#punique_process_information)
- [`SECTION_INFORMATION_CLASS`](#section_information_class)
- [`SECTION_INHERIT`](#section_inherit)
- [`VIRTUAL_MEMORY_INFORMATION_CLASS`](#virtual_memory_information_class)

---

## ntapi::ntmmapi::CFG_CALL_TARGET_LIST_INFORMATION

*Struct*

**Fields:**
- `NumberOfEntries: winapi::shared::ntdef::ULONG`
- `Reserved: winapi::shared::ntdef::ULONG`
- `NumberOfEntriesProcessed: winapi::shared::ntdef::PULONG`
- `CallTargetInfo: winapi::um::winnt::PCFG_CALL_TARGET_INFO`
- `Section: winapi::shared::ntdef::PVOID`
- `FileOffset: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CFG_CALL_TARGET_LIST_INFORMATION`



## ntapi::ntmmapi::FILEOFFSET_INFORMATION

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONGLONG`

**Methods:**

- `fn DontUse(self: &Self) -> ULONGLONG`
- `fn set_DontUse(self: & mut Self, val: ULONGLONG)`
- `fn Offset(self: &Self) -> ULONGLONG`
- `fn set_Offset(self: & mut Self, val: ULONGLONG)`
- `fn Reserved(self: &Self) -> ULONGLONG`
- `fn set_Reserved(self: & mut Self, val: ULONGLONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILEOFFSET_INFORMATION`



## ntapi::ntmmapi::MEMORY_ENCLAVE_IMAGE_INFORMATION

*Struct*

**Fields:**
- `ImageInfo: MEMORY_IMAGE_INFORMATION`
- `UniqueID: [winapi::shared::ntdef::UCHAR; 32]`
- `AuthorID: [winapi::shared::ntdef::UCHAR; 32]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_ENCLAVE_IMAGE_INFORMATION`



## ntapi::ntmmapi::MEMORY_FRAME_INFORMATION

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONGLONG`

**Methods:**

- `fn UseDescription(self: &Self) -> ULONGLONG`
- `fn set_UseDescription(self: & mut Self, val: ULONGLONG)`
- `fn ListDescription(self: &Self) -> ULONGLONG`
- `fn set_ListDescription(self: & mut Self, val: ULONGLONG)`
- `fn Reserved0(self: &Self) -> ULONGLONG`
- `fn set_Reserved0(self: & mut Self, val: ULONGLONG)`
- `fn Pinned(self: &Self) -> ULONGLONG`
- `fn set_Pinned(self: & mut Self, val: ULONGLONG)`
- `fn DontUse(self: &Self) -> ULONGLONG`
- `fn set_DontUse(self: & mut Self, val: ULONGLONG)`
- `fn Priority(self: &Self) -> ULONGLONG`
- `fn set_Priority(self: & mut Self, val: ULONGLONG)`
- `fn Reserved(self: &Self) -> ULONGLONG`
- `fn set_Reserved(self: & mut Self, val: ULONGLONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_FRAME_INFORMATION`



## ntapi::ntmmapi::MEMORY_IMAGE_INFORMATION

*Struct*

**Fields:**
- `ImageBase: winapi::shared::ntdef::PVOID`
- `SizeOfImage: winapi::shared::basetsd::SIZE_T`
- `ImageFlags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn ImagePartialMap(self: &Self) -> ULONG`
- `fn set_ImagePartialMap(self: & mut Self, val: ULONG)`
- `fn ImageNotExecutable(self: &Self) -> ULONG`
- `fn set_ImageNotExecutable(self: & mut Self, val: ULONG)`
- `fn ImageSigningLevel(self: &Self) -> ULONG`
- `fn set_ImageSigningLevel(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_IMAGE_INFORMATION`



## ntapi::ntmmapi::MEMORY_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntmmapi::MEMORY_PARTITION_ALL_ACCESS

*Constant*: `u32`



## ntapi::ntmmapi::MEMORY_PARTITION_CONFIGURATION_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `NumaNode: winapi::shared::ntdef::ULONG`
- `Channel: winapi::shared::ntdef::ULONG`
- `NumberOfNumaNodes: winapi::shared::ntdef::ULONG`
- `ResidentAvailablePages: winapi::shared::basetsd::ULONG_PTR`
- `CommittedPages: winapi::shared::basetsd::ULONG_PTR`
- `CommitLimit: winapi::shared::basetsd::ULONG_PTR`
- `PeakCommitment: winapi::shared::basetsd::ULONG_PTR`
- `TotalNumberOfPages: winapi::shared::basetsd::ULONG_PTR`
- `AvailablePages: winapi::shared::basetsd::ULONG_PTR`
- `ZeroPages: winapi::shared::basetsd::ULONG_PTR`
- `FreePages: winapi::shared::basetsd::ULONG_PTR`
- `StandbyPages: winapi::shared::basetsd::ULONG_PTR`
- `StandbyPageCountByPriority: [winapi::shared::basetsd::ULONG_PTR; 8]`
- `RepurposedPagesByPriority: [winapi::shared::basetsd::ULONG_PTR; 8]`
- `MaximumCommitLimit: winapi::shared::basetsd::ULONG_PTR`
- `DonatedPagesToPartitions: winapi::shared::basetsd::ULONG_PTR`
- `PartitionId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_PARTITION_CONFIGURATION_INFORMATION`



## ntapi::ntmmapi::MEMORY_PARTITION_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntmmapi::MEMORY_PARTITION_INITIAL_ADD_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `NumberOfRanges: winapi::shared::ntdef::ULONG`
- `NumberOfPagesAdded: winapi::shared::basetsd::ULONG_PTR`
- `PartitionRanges: [MEMORY_PARTITION_PAGE_RANGE; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_PARTITION_INITIAL_ADD_INFORMATION`



## ntapi::ntmmapi::MEMORY_PARTITION_MEMORY_EVENTS_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `HandleAttributes: winapi::shared::ntdef::ULONG`
- `DesiredAccess: winapi::shared::ntdef::ULONG`
- `LowCommitCondition: winapi::shared::ntdef::HANDLE`
- `HighCommitCondition: winapi::shared::ntdef::HANDLE`
- `MaximumCommitCondition: winapi::shared::ntdef::HANDLE`

**Methods:**

- `fn CommitEvents(self: &Self) -> ULONG`
- `fn set_CommitEvents(self: & mut Self, val: ULONG)`
- `fn Spare(self: &Self) -> ULONG`
- `fn set_Spare(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_PARTITION_MEMORY_EVENTS_INFORMATION`



## ntapi::ntmmapi::MEMORY_PARTITION_MODIFY_ACCESS

*Constant*: `u32`



## ntapi::ntmmapi::MEMORY_PARTITION_PAGEFILE_INFORMATION

*Struct*

**Fields:**
- `PageFileName: winapi::shared::ntdef::UNICODE_STRING`
- `MinimumSize: winapi::shared::ntdef::LARGE_INTEGER`
- `MaximumSize: winapi::shared::ntdef::LARGE_INTEGER`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_PARTITION_PAGEFILE_INFORMATION`



## ntapi::ntmmapi::MEMORY_PARTITION_PAGE_COMBINE_INFORMATION

*Struct*

**Fields:**
- `StopHandle: winapi::shared::ntdef::HANDLE`
- `Flags: winapi::shared::ntdef::ULONG`
- `TotalNumberOfPages: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_PARTITION_PAGE_COMBINE_INFORMATION`



## ntapi::ntmmapi::MEMORY_PARTITION_PAGE_RANGE

*Struct*

**Fields:**
- `StartPage: winapi::shared::basetsd::ULONG_PTR`
- `NumberOfPages: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_PARTITION_PAGE_RANGE`



## ntapi::ntmmapi::MEMORY_PARTITION_QUERY_ACCESS

*Constant*: `u32`



## ntapi::ntmmapi::MEMORY_PARTITION_TRANSFER_INFORMATION

*Struct*

**Fields:**
- `NumberOfPages: winapi::shared::basetsd::ULONG_PTR`
- `NumaNode: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_PARTITION_TRANSFER_INFORMATION`



## ntapi::ntmmapi::MEMORY_RANGE_ENTRY

*Struct*

**Fields:**
- `VirtualAddress: winapi::shared::ntdef::PVOID`
- `NumberOfBytes: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_RANGE_ENTRY`



## ntapi::ntmmapi::MEMORY_REGION_INFORMATION

*Struct*

**Fields:**
- `AllocationBase: winapi::shared::ntdef::PVOID`
- `AllocationProtect: winapi::shared::ntdef::ULONG`
- `RegionType: winapi::shared::ntdef::ULONG`
- `RegionSize: winapi::shared::basetsd::SIZE_T`
- `CommitSize: winapi::shared::basetsd::SIZE_T`

**Methods:**

- `fn Private(self: &Self) -> ULONG`
- `fn set_Private(self: & mut Self, val: ULONG)`
- `fn MappedDataFile(self: &Self) -> ULONG`
- `fn set_MappedDataFile(self: & mut Self, val: ULONG)`
- `fn MappedImage(self: &Self) -> ULONG`
- `fn set_MappedImage(self: & mut Self, val: ULONG)`
- `fn MappedPageFile(self: &Self) -> ULONG`
- `fn set_MappedPageFile(self: & mut Self, val: ULONG)`
- `fn MappedPhysical(self: &Self) -> ULONG`
- `fn set_MappedPhysical(self: & mut Self, val: ULONG)`
- `fn DirectMapped(self: &Self) -> ULONG`
- `fn set_DirectMapped(self: & mut Self, val: ULONG)`
- `fn SoftwareEnclave(self: &Self) -> ULONG`
- `fn set_SoftwareEnclave(self: & mut Self, val: ULONG)`
- `fn PageSize64K(self: &Self) -> ULONG`
- `fn set_PageSize64K(self: & mut Self, val: ULONG)`
- `fn PlaceholderReservation(self: &Self) -> ULONG`
- `fn set_PlaceholderReservation(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_REGION_INFORMATION`



## ntapi::ntmmapi::MEMORY_SHARED_COMMIT_INFORMATION

*Struct*

**Fields:**
- `CommitSize: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_SHARED_COMMIT_INFORMATION`



## ntapi::ntmmapi::MEMORY_WORKING_SET_BLOCK

*Struct*

**Fields:**
- `Bitfields: winapi::shared::basetsd::ULONG_PTR`

**Methods:**

- `fn Protection(self: &Self) -> ULONG_PTR`
- `fn set_Protection(self: & mut Self, val: ULONG_PTR)`
- `fn ShareCount(self: &Self) -> ULONG_PTR`
- `fn set_ShareCount(self: & mut Self, val: ULONG_PTR)`
- `fn Shared(self: &Self) -> ULONG_PTR`
- `fn set_Shared(self: & mut Self, val: ULONG_PTR)`
- `fn Node(self: &Self) -> ULONG_PTR`
- `fn set_Node(self: & mut Self, val: ULONG_PTR)`
- `fn VirtualPage(self: &Self) -> ULONG_PTR`
- `fn set_VirtualPage(self: & mut Self, val: ULONG_PTR)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_WORKING_SET_BLOCK`



## ntapi::ntmmapi::MEMORY_WORKING_SET_EX_BLOCK

*Struct*

**Fields:**
- `u: MEMORY_WORKING_SET_EX_BLOCK_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_WORKING_SET_EX_BLOCK`



## ntapi::ntmmapi::MEMORY_WORKING_SET_EX_BLOCK_u

*Union*

**Fields:**
- `Bitfields: winapi::shared::basetsd::ULONG_PTR`
- `Invalid: winapi::shared::basetsd::ULONG_PTR`

**Methods:**

- `fn Invalid_Valid(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_Valid(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_Reserved0(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_Reserved0(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_Shared(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_Shared(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_Reserved1(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_Reserved1(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_PageTable(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_PageTable(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_Location(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_Location(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_Priority(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_Priority(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_ModifiedList(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_ModifiedList(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_Reserved2(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_Reserved2(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_SharedOriginal(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_SharedOriginal(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_Bad(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_Bad(self: & mut Self, val: ULONG_PTR)`
- `fn Invalid_ReservedUlong(self: &Self) -> ULONG_PTR`
- `fn set_Invalid_ReservedUlong(self: & mut Self, val: ULONG_PTR)`
- `fn Valid(self: &Self) -> ULONG_PTR`
- `fn set_Valid(self: & mut Self, val: ULONG_PTR)`
- `fn ShareCount(self: &Self) -> ULONG_PTR`
- `fn set_ShareCount(self: & mut Self, val: ULONG_PTR)`
- `fn Win32Protection(self: &Self) -> ULONG_PTR`
- `fn set_Win32Protection(self: & mut Self, val: ULONG_PTR)`
- `fn Shared(self: &Self) -> ULONG_PTR`
- `fn set_Shared(self: & mut Self, val: ULONG_PTR)`
- `fn Node(self: &Self) -> ULONG_PTR`
- `fn set_Node(self: & mut Self, val: ULONG_PTR)`
- `fn Locked(self: &Self) -> ULONG_PTR`
- `fn set_Locked(self: & mut Self, val: ULONG_PTR)`
- `fn LargePage(self: &Self) -> ULONG_PTR`
- `fn set_LargePage(self: & mut Self, val: ULONG_PTR)`
- `fn Priority(self: &Self) -> ULONG_PTR`
- `fn set_Priority(self: & mut Self, val: ULONG_PTR)`
- `fn Reserved(self: &Self) -> ULONG_PTR`
- `fn set_Reserved(self: & mut Self, val: ULONG_PTR)`
- `fn SharedOriginal(self: &Self) -> ULONG_PTR`
- `fn set_SharedOriginal(self: & mut Self, val: ULONG_PTR)`
- `fn Bad(self: &Self) -> ULONG_PTR`
- `fn set_Bad(self: & mut Self, val: ULONG_PTR)`
- `fn ReservedUlong(self: &Self) -> ULONG_PTR`
- `fn set_ReservedUlong(self: & mut Self, val: ULONG_PTR)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_WORKING_SET_EX_BLOCK_u`



## ntapi::ntmmapi::MEMORY_WORKING_SET_EX_INFORMATION

*Struct*

**Fields:**
- `VirtualAddress: winapi::shared::ntdef::PVOID`
- `VirtualAttributes: MEMORY_WORKING_SET_EX_BLOCK`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_WORKING_SET_EX_INFORMATION`



## ntapi::ntmmapi::MEMORY_WORKING_SET_EX_LOCATION

*Type Alias*: `u32`



## ntapi::ntmmapi::MEMORY_WORKING_SET_INFORMATION

*Struct*

**Fields:**
- `NumberOfEntries: winapi::shared::basetsd::ULONG_PTR`
- `WorkingSetInfo: [MEMORY_WORKING_SET_BLOCK; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEMORY_WORKING_SET_INFORMATION`



## ntapi::ntmmapi::MEM_EXECUTE_OPTION_DISABLE

*Constant*: `u32`



## ntapi::ntmmapi::MEM_EXECUTE_OPTION_DISABLE_THUNK_EMULATION

*Constant*: `u32`



## ntapi::ntmmapi::MEM_EXECUTE_OPTION_ENABLE

*Constant*: `u32`



## ntapi::ntmmapi::MEM_EXECUTE_OPTION_EXECUTE_DISPATCH_ENABLE

*Constant*: `u32`



## ntapi::ntmmapi::MEM_EXECUTE_OPTION_IMAGE_DISPATCH_ENABLE

*Constant*: `u32`



## ntapi::ntmmapi::MEM_EXECUTE_OPTION_PERMANENT

*Constant*: `u32`



## ntapi::ntmmapi::MEM_EXECUTE_OPTION_VALID_FLAGS

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNLIST_ACTIVE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNLIST_BAD

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNLIST_FREE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNLIST_MODIFIED

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNLIST_MODIFIEDNOWRITE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNLIST_STANDBY

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNLIST_TRANSITION

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNLIST_ZERO

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_AWEPAGE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_DRIVERLOCKPAGE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_FILE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_KERNELSTACK

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_METAFILE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_NONPAGEDPOOL

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_PAGEDPOOL

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_PAGEFILEMAPPED

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_PAGETABLE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_PROCESSPRIVATE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_SESSIONPRIVATE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFNUSE_SYSTEMPTE

*Constant*: `u32`



## ntapi::ntmmapi::MMPFN_IDENTITY

*Struct*

**Fields:**
- `u1: MMPFN_IDENTITY_u1`
- `PageFrameIndex: winapi::shared::basetsd::ULONG_PTR`
- `u2: MMPFN_IDENTITY_u2`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MMPFN_IDENTITY`



## ntapi::ntmmapi::MMPFN_IDENTITY_u1

*Union*

**Fields:**
- `e1: MEMORY_FRAME_INFORMATION`
- `e2: FILEOFFSET_INFORMATION`
- `e3: PAGEDIR_INFORMATION`
- `e4: UNIQUE_PROCESS_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MMPFN_IDENTITY_u1`



## ntapi::ntmmapi::MMPFN_IDENTITY_u2

*Union*

**Fields:**
- `e1: winapi::shared::basetsd::ULONG_PTR`
- `e2_CombinedPage: winapi::shared::basetsd::ULONG_PTR`
- `FileObject: winapi::shared::basetsd::ULONG_PTR`
- `UniqueFileObjectKey: winapi::shared::basetsd::ULONG_PTR`
- `ProtoPteAddress: winapi::shared::basetsd::ULONG_PTR`
- `VirtualAddress: winapi::shared::basetsd::ULONG_PTR`

**Methods:**

- `fn Image(self: &Self) -> ULONG_PTR`
- `fn set_Image(self: & mut Self, val: ULONG_PTR)`
- `fn Mismatch(self: &Self) -> ULONG_PTR`
- `fn set_Mismatch(self: & mut Self, val: ULONG_PTR)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MMPFN_IDENTITY_u2`



## ntapi::ntmmapi::MMPFN_MEMSNAP_INFORMATION

*Struct*

**Fields:**
- `InitialPageFrameIndex: winapi::shared::basetsd::ULONG_PTR`
- `Count: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MMPFN_MEMSNAP_INFORMATION`



## ntapi::ntmmapi::MaxSectionInfoClass

*Constant*: `SECTION_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryBasicInformation

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryBasicInformationCapped

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryEnclaveImageInformation

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryImageInformation

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryLocationInvalid

*Constant*: `MEMORY_WORKING_SET_EX_LOCATION`



## ntapi::ntmmapi::MemoryLocationPagefile

*Constant*: `MEMORY_WORKING_SET_EX_LOCATION`



## ntapi::ntmmapi::MemoryLocationReserved

*Constant*: `MEMORY_WORKING_SET_EX_LOCATION`



## ntapi::ntmmapi::MemoryLocationResident

*Constant*: `MEMORY_WORKING_SET_EX_LOCATION`



## ntapi::ntmmapi::MemoryMappedFilenameInformation

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryPrivilegedBasicInformation

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryRegionInformation

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryRegionInformationEx

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemorySharedCommitInformation

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryWorkingSetExInformation

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::MemoryWorkingSetInformation

*Constant*: `MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::NtAllocateUserPhysicalPages

*Function*

```rust
fn NtAllocateUserPhysicalPages(ProcessHandle: HANDLE, NumberOfPages: PULONG_PTR, UserPfnArray: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntmmapi::NtAllocateVirtualMemory

*Function*

```rust
fn NtAllocateVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, ZeroBits: ULONG_PTR, RegionSize: PSIZE_T, AllocationType: ULONG, Protect: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtAreMappedFilesTheSame

*Function*

```rust
fn NtAreMappedFilesTheSame(File1MappedAsAnImage: PVOID, File2MappedAsFile: PVOID) -> NTSTATUS
```



## ntapi::ntmmapi::NtCreatePagingFile

*Function*

```rust
fn NtCreatePagingFile(PageFileName: PUNICODE_STRING, MinimumSize: PLARGE_INTEGER, MaximumSize: PLARGE_INTEGER, Priority: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtCreatePartition

*Function*

```rust
fn NtCreatePartition(PartitionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, PreferredNode: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtCreateSection

*Function*

```rust
fn NtCreateSection(SectionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, MaximumSize: PLARGE_INTEGER, SectionPageProtection: ULONG, AllocationAttributes: ULONG, FileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntmmapi::NtCreateSectionEx

*Function*

```rust
fn NtCreateSectionEx(SectionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, MaximumSize: PLARGE_INTEGER, SectionPageProtection: ULONG, AllocationAttributes: ULONG, FileHandle: HANDLE, ExtendedParameters: PMEM_EXTENDED_PARAMETER, ExtendedParameterCount: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtExtendSection

*Function*

```rust
fn NtExtendSection(SectionHandle: HANDLE, NewSectionSize: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntmmapi::NtFlushInstructionCache

*Function*

```rust
fn NtFlushInstructionCache(ProcessHandle: HANDLE, BaseAddress: PVOID, Length: SIZE_T) -> NTSTATUS
```



## ntapi::ntmmapi::NtFlushWriteBuffer

*Function*

```rust
fn NtFlushWriteBuffer() -> NTSTATUS
```



## ntapi::ntmmapi::NtFreeUserPhysicalPages

*Function*

```rust
fn NtFreeUserPhysicalPages(ProcessHandle: HANDLE, NumberOfPages: PULONG_PTR, UserPfnArray: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntmmapi::NtFreeVirtualMemory

*Function*

```rust
fn NtFreeVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, RegionSize: PSIZE_T, FreeType: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtGetWriteWatch

*Function*

```rust
fn NtGetWriteWatch(ProcessHandle: HANDLE, Flags: ULONG, BaseAddress: PVOID, RegionSize: SIZE_T, UserAddressArray: *mut PVOID, EntriesInUserAddressArray: PULONG_PTR, Granularity: PULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtLockVirtualMemory

*Function*

```rust
fn NtLockVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, RegionSize: PSIZE_T, MapType: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtManagePartition

*Function*

```rust
fn NtManagePartition(PartitionInformationClass: MEMORY_PARTITION_INFORMATION_CLASS, PartitionInformation: PVOID, PartitionInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtMapUserPhysicalPages

*Function*

```rust
fn NtMapUserPhysicalPages(VirtualAddress: PVOID, NumberOfPages: ULONG_PTR, UserPfnArray: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntmmapi::NtMapUserPhysicalPagesScatter

*Function*

```rust
fn NtMapUserPhysicalPagesScatter(VirtualAddresses: *mut PVOID, NumberOfPages: ULONG_PTR, UserPfnArray: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntmmapi::NtMapViewOfSection

*Function*

```rust
fn NtMapViewOfSection(SectionHandle: HANDLE, ProcessHandle: HANDLE, BaseAddress: *mut PVOID, ZeroBits: ULONG_PTR, CommitSize: SIZE_T, SectionOffset: PLARGE_INTEGER, ViewSize: PSIZE_T, InheritDisposition: SECTION_INHERIT, AllocationType: ULONG, Win32Protect: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtOpenPartition

*Function*

```rust
fn NtOpenPartition(PartitionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntmmapi::NtOpenSection

*Function*

```rust
fn NtOpenSection(SectionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntmmapi::NtOpenSession

*Function*

```rust
fn NtOpenSession(SessionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntmmapi::NtProtectVirtualMemory

*Function*

```rust
fn NtProtectVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, RegionSize: PSIZE_T, NewProtect: ULONG, OldProtect: PULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtQuerySection

*Function*

```rust
fn NtQuerySection(SectionHandle: HANDLE, SectionInformationClass: SECTION_INFORMATION_CLASS, SectionInformation: PVOID, SectionInformationLength: SIZE_T, ReturnLength: PSIZE_T) -> NTSTATUS
```



## ntapi::ntmmapi::NtQueryVirtualMemory

*Function*

```rust
fn NtQueryVirtualMemory(ProcessHandle: HANDLE, BaseAddress: PVOID, MemoryInformationClass: MEMORY_INFORMATION_CLASS, MemoryInformation: PVOID, MemoryInformationLength: SIZE_T, ReturnLength: PSIZE_T) -> NTSTATUS
```



## ntapi::ntmmapi::NtReadVirtualMemory

*Function*

```rust
fn NtReadVirtualMemory(ProcessHandle: HANDLE, BaseAddress: PVOID, Buffer: PVOID, BufferSize: SIZE_T, NumberOfBytesRead: PSIZE_T) -> NTSTATUS
```



## ntapi::ntmmapi::NtResetWriteWatch

*Function*

```rust
fn NtResetWriteWatch(ProcessHandle: HANDLE, BaseAddress: PVOID, RegionSize: SIZE_T) -> NTSTATUS
```



## ntapi::ntmmapi::NtSetInformationVirtualMemory

*Function*

```rust
fn NtSetInformationVirtualMemory(ProcessHandle: HANDLE, VmInformationClass: VIRTUAL_MEMORY_INFORMATION_CLASS, NumberOfEntries: ULONG_PTR, VirtualAddresses: PMEMORY_RANGE_ENTRY, VmInformation: PVOID, VmInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtUnlockVirtualMemory

*Function*

```rust
fn NtUnlockVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, RegionSize: PSIZE_T, MapType: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtUnmapViewOfSection

*Function*

```rust
fn NtUnmapViewOfSection(ProcessHandle: HANDLE, BaseAddress: PVOID) -> NTSTATUS
```



## ntapi::ntmmapi::NtUnmapViewOfSectionEx

*Function*

```rust
fn NtUnmapViewOfSectionEx(ProcessHandle: HANDLE, BaseAddress: PVOID, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntmmapi::NtWriteVirtualMemory

*Function*

```rust
fn NtWriteVirtualMemory(ProcessHandle: HANDLE, BaseAddress: PVOID, Buffer: PVOID, BufferSize: SIZE_T, NumberOfBytesWritten: PSIZE_T) -> NTSTATUS
```



## ntapi::ntmmapi::PAGEDIR_INFORMATION

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONGLONG`

**Methods:**

- `fn DontUse(self: &Self) -> ULONGLONG`
- `fn set_DontUse(self: & mut Self, val: ULONGLONG)`
- `fn PageDirectoryBase(self: &Self) -> ULONGLONG`
- `fn set_PageDirectoryBase(self: & mut Self, val: ULONGLONG)`
- `fn Reserved(self: &Self) -> ULONGLONG`
- `fn set_Reserved(self: & mut Self, val: ULONGLONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PAGEDIR_INFORMATION`



## ntapi::ntmmapi::PCFG_CALL_TARGET_LIST_INFORMATION

*Type Alias*: `*mut CFG_CALL_TARGET_LIST_INFORMATION`



## ntapi::ntmmapi::PMEMORY_ENCLAVE_IMAGE_INFORMATION

*Type Alias*: `*mut MEMORY_ENCLAVE_IMAGE_INFORMATION`



## ntapi::ntmmapi::PMEMORY_IMAGE_INFORMATION

*Type Alias*: `*mut MEMORY_IMAGE_INFORMATION`



## ntapi::ntmmapi::PMEMORY_PARTITION_CONFIGURATION_INFORMATION

*Type Alias*: `*mut MEMORY_PARTITION_CONFIGURATION_INFORMATION`



## ntapi::ntmmapi::PMEMORY_PARTITION_INITIAL_ADD_INFORMATION

*Type Alias*: `*mut MEMORY_PARTITION_INITIAL_ADD_INFORMATION`



## ntapi::ntmmapi::PMEMORY_PARTITION_MEMORY_EVENTS_INFORMATION

*Type Alias*: `*mut MEMORY_PARTITION_MEMORY_EVENTS_INFORMATION`



## ntapi::ntmmapi::PMEMORY_PARTITION_PAGEFILE_INFORMATION

*Type Alias*: `*mut MEMORY_PARTITION_PAGEFILE_INFORMATION`



## ntapi::ntmmapi::PMEMORY_PARTITION_PAGE_COMBINE_INFORMATION

*Type Alias*: `*mut MEMORY_PARTITION_PAGE_COMBINE_INFORMATION`



## ntapi::ntmmapi::PMEMORY_PARTITION_PAGE_RANGE

*Type Alias*: `*mut MEMORY_PARTITION_PAGE_RANGE`



## ntapi::ntmmapi::PMEMORY_PARTITION_TRANSFER_INFORMATION

*Type Alias*: `*mut MEMORY_PARTITION_TRANSFER_INFORMATION`



## ntapi::ntmmapi::PMEMORY_RANGE_ENTRY

*Type Alias*: `*mut MEMORY_RANGE_ENTRY`



## ntapi::ntmmapi::PMEMORY_REGION_INFORMATION

*Type Alias*: `*mut MEMORY_REGION_INFORMATION`



## ntapi::ntmmapi::PMEMORY_SHARED_COMMIT_INFORMATION

*Type Alias*: `*mut MEMORY_SHARED_COMMIT_INFORMATION`



## ntapi::ntmmapi::PMEMORY_WORKING_SET_BLOCK

*Type Alias*: `*mut MEMORY_WORKING_SET_BLOCK`



## ntapi::ntmmapi::PMEMORY_WORKING_SET_EX_BLOCK

*Type Alias*: `*mut MEMORY_WORKING_SET_EX_BLOCK`



## ntapi::ntmmapi::PMEMORY_WORKING_SET_EX_INFORMATION

*Type Alias*: `*mut MEMORY_WORKING_SET_EX_INFORMATION`



## ntapi::ntmmapi::PMEMORY_WORKING_SET_INFORMATION

*Type Alias*: `*mut MEMORY_WORKING_SET_INFORMATION`



## ntapi::ntmmapi::PMMPFN_IDENTITY

*Type Alias*: `*mut MMPFN_IDENTITY`



## ntapi::ntmmapi::PMMPFN_MEMSNAP_INFORMATION

*Type Alias*: `*mut MMPFN_MEMSNAP_INFORMATION`



## ntapi::ntmmapi::PSECTION_BASIC_INFORMATION

*Type Alias*: `*mut SECTION_BASIC_INFORMATION`



## ntapi::ntmmapi::PSECTION_IMAGE_INFORMATION

*Type Alias*: `*mut SECTION_IMAGE_INFORMATION`



## ntapi::ntmmapi::PSECTION_INTERNAL_IMAGE_INFORMATION

*Type Alias*: `*mut SECTION_INTERNAL_IMAGE_INFORMATION`



## ntapi::ntmmapi::PUNIQUE_PROCESS_INFORMATION

*Type Alias*: `*mut UNIQUE_PROCESS_INFORMATION`



## ntapi::ntmmapi::SECTION_BASIC_INFORMATION

*Struct*

**Fields:**
- `BaseAddress: winapi::shared::ntdef::PVOID`
- `AllocationAttributes: winapi::shared::ntdef::ULONG`
- `MaximumSize: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECTION_BASIC_INFORMATION`



## ntapi::ntmmapi::SECTION_IMAGE_INFORMATION

*Struct*

**Fields:**
- `TransferAddress: winapi::shared::ntdef::PVOID`
- `ZeroBits: winapi::shared::ntdef::ULONG`
- `MaximumStackSize: winapi::shared::basetsd::SIZE_T`
- `CommittedStackSize: winapi::shared::basetsd::SIZE_T`
- `SubSystemType: winapi::shared::ntdef::ULONG`
- `u1: SECTION_IMAGE_INFORMATION_u1`
- `u2: SECTION_IMAGE_INFORMATION_u2`
- `ImageCharacteristics: winapi::shared::ntdef::USHORT`
- `DllCharacteristics: winapi::shared::ntdef::USHORT`
- `Machine: winapi::shared::ntdef::USHORT`
- `ImageContainsCode: winapi::shared::ntdef::BOOLEAN`
- `ImageFlags: winapi::shared::ntdef::UCHAR`
- `LoaderFlags: winapi::shared::ntdef::ULONG`
- `ImageFileSize: winapi::shared::ntdef::ULONG`
- `CheckSum: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn ComPlusNativeReady(self: &Self) -> UCHAR`
- `fn set_ComPlusNativeReady(self: & mut Self, val: UCHAR)`
- `fn ComPlusILOnly(self: &Self) -> UCHAR`
- `fn set_ComPlusILOnly(self: & mut Self, val: UCHAR)`
- `fn ImageDynamicallyRelocated(self: &Self) -> UCHAR`
- `fn set_ImageDynamicallyRelocated(self: & mut Self, val: UCHAR)`
- `fn ImageMappedFlat(self: &Self) -> UCHAR`
- `fn set_ImageMappedFlat(self: & mut Self, val: UCHAR)`
- `fn BaseBelow4gb(self: &Self) -> UCHAR`
- `fn set_BaseBelow4gb(self: & mut Self, val: UCHAR)`
- `fn ComPlusPrefer32bit(self: &Self) -> UCHAR`
- `fn set_ComPlusPrefer32bit(self: & mut Self, val: UCHAR)`
- `fn Reserved(self: &Self) -> UCHAR`
- `fn set_Reserved(self: & mut Self, val: UCHAR)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECTION_IMAGE_INFORMATION`



## ntapi::ntmmapi::SECTION_IMAGE_INFORMATION_u1

*Union*

**Fields:**
- `s: SECTION_IMAGE_INFORMATION_u1_s`
- `SubSystemVersion: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECTION_IMAGE_INFORMATION_u1`



## ntapi::ntmmapi::SECTION_IMAGE_INFORMATION_u1_s

*Struct*

**Fields:**
- `SubSystemMinorVersion: winapi::shared::ntdef::USHORT`
- `SubSystemMajorVersion: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECTION_IMAGE_INFORMATION_u1_s`



## ntapi::ntmmapi::SECTION_IMAGE_INFORMATION_u2

*Union*

**Fields:**
- `s: SECTION_IMAGE_INFORMATION_u2_s`
- `OperatingSystemVersion: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECTION_IMAGE_INFORMATION_u2`



## ntapi::ntmmapi::SECTION_IMAGE_INFORMATION_u2_s

*Struct*

**Fields:**
- `MajorOperatingSystemVersion: winapi::shared::ntdef::USHORT`
- `MinorOperatingSystemVersion: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECTION_IMAGE_INFORMATION_u2_s`



## ntapi::ntmmapi::SECTION_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntmmapi::SECTION_INHERIT

*Type Alias*: `u32`



## ntapi::ntmmapi::SECTION_INTERNAL_IMAGE_INFORMATION

*Struct*

**Fields:**
- `SectionInformation: SECTION_IMAGE_INFORMATION`
- `ExtendedFlags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn ImageExportSuppressionEnabled(self: &Self) -> ULONG`
- `fn set_ImageExportSuppressionEnabled(self: & mut Self, val: ULONG)`
- `fn Reserved(self: &Self) -> ULONG`
- `fn set_Reserved(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECTION_INTERNAL_IMAGE_INFORMATION`



## ntapi::ntmmapi::SEC_BASED

*Constant*: `u32`



## ntapi::ntmmapi::SEC_GLOBAL

*Constant*: `u32`



## ntapi::ntmmapi::SEC_NO_CHANGE

*Constant*: `u32`



## ntapi::ntmmapi::SectionBasicInformation

*Constant*: `SECTION_INFORMATION_CLASS`



## ntapi::ntmmapi::SectionImageInformation

*Constant*: `SECTION_INFORMATION_CLASS`



## ntapi::ntmmapi::SectionInternalImageInformation

*Constant*: `SECTION_INFORMATION_CLASS`



## ntapi::ntmmapi::SectionOriginalBaseInformation

*Constant*: `SECTION_INFORMATION_CLASS`



## ntapi::ntmmapi::SectionRelocationInformation

*Constant*: `SECTION_INFORMATION_CLASS`



## ntapi::ntmmapi::SystemMemoryPartitionAddPagefile

*Constant*: `MEMORY_PARTITION_INFORMATION_CLASS`



## ntapi::ntmmapi::SystemMemoryPartitionCombineMemory

*Constant*: `MEMORY_PARTITION_INFORMATION_CLASS`



## ntapi::ntmmapi::SystemMemoryPartitionGetMemoryEvents

*Constant*: `MEMORY_PARTITION_INFORMATION_CLASS`



## ntapi::ntmmapi::SystemMemoryPartitionInformation

*Constant*: `MEMORY_PARTITION_INFORMATION_CLASS`



## ntapi::ntmmapi::SystemMemoryPartitionInitialAddMemory

*Constant*: `MEMORY_PARTITION_INFORMATION_CLASS`



## ntapi::ntmmapi::SystemMemoryPartitionMax

*Constant*: `MEMORY_PARTITION_INFORMATION_CLASS`



## ntapi::ntmmapi::SystemMemoryPartitionMoveMemory

*Constant*: `MEMORY_PARTITION_INFORMATION_CLASS`



## ntapi::ntmmapi::UNIQUE_PROCESS_INFORMATION

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONGLONG`

**Methods:**

- `fn DontUse(self: &Self) -> ULONGLONG`
- `fn set_DontUse(self: & mut Self, val: ULONGLONG)`
- `fn UniqueProcessKey(self: &Self) -> ULONGLONG`
- `fn set_UniqueProcessKey(self: & mut Self, val: ULONGLONG)`
- `fn Reserved(self: &Self) -> ULONGLONG`
- `fn set_Reserved(self: & mut Self, val: ULONGLONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UNIQUE_PROCESS_INFORMATION`



## ntapi::ntmmapi::VIRTUAL_MEMORY_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntmmapi::ViewShare

*Constant*: `SECTION_INHERIT`



## ntapi::ntmmapi::ViewUnmap

*Constant*: `SECTION_INHERIT`



## ntapi::ntmmapi::VmCfgCallTargetInformation

*Constant*: `VIRTUAL_MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::VmPageDirtyStateInformation

*Constant*: `VIRTUAL_MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::VmPagePriorityInformation

*Constant*: `VIRTUAL_MEMORY_INFORMATION_CLASS`



## ntapi::ntmmapi::VmPrefetchInformation

*Constant*: `VIRTUAL_MEMORY_INFORMATION_CLASS`



