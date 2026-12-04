**ntapi > ntrtl**

# Module: ntrtl

## Contents

**Structs**

- [`COMPRESSED_DATA_INFO`](#compressed_data_info)
- [`CONTEXT_CHUNK`](#context_chunk)
- [`CONTEXT_EX`](#context_ex)
- [`CURDIR`](#curdir)
- [`DYNAMIC_FUNCTION_TABLE`](#dynamic_function_table)
- [`GENERATE_NAME_CONTEXT`](#generate_name_context)
- [`HEAP_DEBUGGING_INFORMATION`](#heap_debugging_information)
- [`HEAP_EXTENDED_INFORMATION`](#heap_extended_information)
- [`HEAP_INFORMATION`](#heap_information)
- [`PARSE_MESSAGE_CONTEXT`](#parse_message_context)
- [`PREFIX_TABLE`](#prefix_table)
- [`PREFIX_TABLE_ENTRY`](#prefix_table_entry)
- [`PROCESS_HEAP_INFORMATION`](#process_heap_information)
- [`PS_PKG_CLAIM`](#ps_pkg_claim)
- [`RTLP_CURDIR_REF`](#rtlp_curdir_ref)
- [`RTLP_PROCESS_REFLECTION_REFLECTION_INFORMATION`](#rtlp_process_reflection_reflection_information)
- [`RTL_AVL_TABLE`](#rtl_avl_table)
- [`RTL_BALANCED_LINKS`](#rtl_balanced_links)
- [`RTL_BITMAP`](#rtl_bitmap)
- [`RTL_BITMAP_EX`](#rtl_bitmap_ex)
- [`RTL_BITMAP_RUN`](#rtl_bitmap_run)
- [`RTL_BSD_ITEM`](#rtl_bsd_item)
- [`RTL_DEBUG_INFORMATION`](#rtl_debug_information)
- [`RTL_DRIVE_LETTER_CURDIR`](#rtl_drive_letter_curdir)
- [`RTL_DYNAMIC_HASH_TABLE`](#rtl_dynamic_hash_table)
- [`RTL_DYNAMIC_HASH_TABLE_CONTEXT`](#rtl_dynamic_hash_table_context)
- [`RTL_DYNAMIC_HASH_TABLE_ENTRY`](#rtl_dynamic_hash_table_entry)
- [`RTL_DYNAMIC_HASH_TABLE_ENUMERATOR`](#rtl_dynamic_hash_table_enumerator)
- [`RTL_ELEVATION_FLAGS`](#rtl_elevation_flags)
- [`RTL_GENERIC_TABLE`](#rtl_generic_table)
- [`RTL_HANDLE_TABLE`](#rtl_handle_table)
- [`RTL_HEAP_ENTRY`](#rtl_heap_entry)
- [`RTL_HEAP_ENTRY_u_s1`](#rtl_heap_entry_u_s1)
- [`RTL_HEAP_ENTRY_u_s2`](#rtl_heap_entry_u_s2)
- [`RTL_HEAP_INFORMATION`](#rtl_heap_information)
- [`RTL_HEAP_PARAMETERS`](#rtl_heap_parameters)
- [`RTL_HEAP_TAG`](#rtl_heap_tag)
- [`RTL_HEAP_TAG_INFO`](#rtl_heap_tag_info)
- [`RTL_HEAP_USAGE`](#rtl_heap_usage)
- [`RTL_HEAP_USAGE_ENTRY`](#rtl_heap_usage_entry)
- [`RTL_HEAP_WALK_ENTRY`](#rtl_heap_walk_entry)
- [`RTL_HEAP_WALK_ENTRY_u_Block`](#rtl_heap_walk_entry_u_block)
- [`RTL_HEAP_WALK_ENTRY_u_Segment`](#rtl_heap_walk_entry_u_segment)
- [`RTL_IMAGE_MITIGATION_ASLR_POLICY`](#rtl_image_mitigation_aslr_policy)
- [`RTL_IMAGE_MITIGATION_BINARY_SIGNATURE_POLICY`](#rtl_image_mitigation_binary_signature_policy)
- [`RTL_IMAGE_MITIGATION_CHILD_PROCESS_POLICY`](#rtl_image_mitigation_child_process_policy)
- [`RTL_IMAGE_MITIGATION_CONTROL_FLOW_GUARD_POLICY`](#rtl_image_mitigation_control_flow_guard_policy)
- [`RTL_IMAGE_MITIGATION_DEP_POLICY`](#rtl_image_mitigation_dep_policy)
- [`RTL_IMAGE_MITIGATION_DYNAMIC_CODE_POLICY`](#rtl_image_mitigation_dynamic_code_policy)
- [`RTL_IMAGE_MITIGATION_EXTENSION_POINT_DISABLE_POLICY`](#rtl_image_mitigation_extension_point_disable_policy)
- [`RTL_IMAGE_MITIGATION_FONT_DISABLE_POLICY`](#rtl_image_mitigation_font_disable_policy)
- [`RTL_IMAGE_MITIGATION_HEAP_POLICY`](#rtl_image_mitigation_heap_policy)
- [`RTL_IMAGE_MITIGATION_IMAGE_LOAD_POLICY`](#rtl_image_mitigation_image_load_policy)
- [`RTL_IMAGE_MITIGATION_PAYLOAD_RESTRICTION_POLICY`](#rtl_image_mitigation_payload_restriction_policy)
- [`RTL_IMAGE_MITIGATION_SEHOP_POLICY`](#rtl_image_mitigation_sehop_policy)
- [`RTL_IMAGE_MITIGATION_STRICT_HANDLE_CHECK_POLICY`](#rtl_image_mitigation_strict_handle_check_policy)
- [`RTL_IMAGE_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`](#rtl_image_mitigation_system_call_disable_policy)
- [`RTL_MEMORY_ZONE`](#rtl_memory_zone)
- [`RTL_MEMORY_ZONE_SEGMENT`](#rtl_memory_zone_segment)
- [`RTL_PROCESS_HEAPS`](#rtl_process_heaps)
- [`RTL_PROCESS_VERIFIER_OPTIONS`](#rtl_process_verifier_options)
- [`RTL_QUERY_REGISTRY_TABLE`](#rtl_query_registry_table)
- [`RTL_RB_TREE`](#rtl_rb_tree)
- [`RTL_RELATIVE_NAME_U`](#rtl_relative_name_u)
- [`RTL_RESOURCE`](#rtl_resource)
- [`RTL_SPLAY_LINKS`](#rtl_splay_links)
- [`RTL_TIME_ZONE_INFORMATION`](#rtl_time_zone_information)
- [`RTL_UNLOAD_EVENT_TRACE`](#rtl_unload_event_trace)
- [`RTL_UNLOAD_EVENT_TRACE32`](#rtl_unload_event_trace32)
- [`RTL_USER_PROCESS_INFORMATION`](#rtl_user_process_information)
- [`RTL_USER_PROCESS_PARAMETERS`](#rtl_user_process_parameters)
- [`TIME_FIELDS`](#time_fields)
- [`UNICODE_PREFIX_TABLE`](#unicode_prefix_table)
- [`UNICODE_PREFIX_TABLE_ENTRY`](#unicode_prefix_table_entry)

**Unions**

- [`HEAP_EXTENDED_INFORMATION_u`](#heap_extended_information_u)
- [`RTL_DEBUG_INFORMATION_u`](#rtl_debug_information_u)
- [`RTL_HANDLE_TABLE_ENTRY`](#rtl_handle_table_entry)
- [`RTL_HEAP_ENTRY_u`](#rtl_heap_entry_u)
- [`RTL_HEAP_WALK_ENTRY_u`](#rtl_heap_walk_entry_u)
- [`RTL_IMAGE_MITIGATION_POLICY`](#rtl_image_mitigation_policy)

**Functions**

- [`AppendTailList`](#appendtaillist)
- [`CLEAR_PARSE_MESSAGE_CONTEXT_FLAG`](#clear_parse_message_context_flag)
- [`HASH_ENTRY_KEY`](#hash_entry_key)
- [`INIT_PARSE_MESSAGE_CONTEXT`](#init_parse_message_context)
- [`InitializeListHead`](#initializelisthead)
- [`InsertHeadList`](#insertheadlist)
- [`InsertTailList`](#inserttaillist)
- [`IsListEmpty`](#islistempty)
- [`LdrInitializeThunk`](#ldrinitializethunk)
- [`PfxFindPrefix`](#pfxfindprefix)
- [`PfxInitialize`](#pfxinitialize)
- [`PfxInsertPrefix`](#pfxinsertprefix)
- [`PfxRemovePrefix`](#pfxremoveprefix)
- [`PopEntryList`](#popentrylist)
- [`PushEntryList`](#pushentrylist)
- [`RemoveEntryList`](#removeentrylist)
- [`RemoveHeadList`](#removeheadlist)
- [`RemoveTailList`](#removetaillist)
- [`RtlAbsoluteToSelfRelativeSD`](#rtlabsolutetoselfrelativesd)
- [`RtlAcquirePebLock`](#rtlacquirepeblock)
- [`RtlAcquirePrivilege`](#rtlacquireprivilege)
- [`RtlAcquireReleaseSRWLockExclusive`](#rtlacquirereleasesrwlockexclusive)
- [`RtlAcquireResourceExclusive`](#rtlacquireresourceexclusive)
- [`RtlAcquireResourceShared`](#rtlacquireresourceshared)
- [`RtlAcquireSRWLockExclusive`](#rtlacquiresrwlockexclusive)
- [`RtlAcquireSRWLockShared`](#rtlacquiresrwlockshared)
- [`RtlActiveEnumeratorsHashTable`](#rtlactiveenumeratorshashtable)
- [`RtlAddAccessAllowedAce`](#rtladdaccessallowedace)
- [`RtlAddAccessAllowedAceEx`](#rtladdaccessallowedaceex)
- [`RtlAddAccessAllowedObjectAce`](#rtladdaccessallowedobjectace)
- [`RtlAddAccessDeniedAce`](#rtladdaccessdeniedace)
- [`RtlAddAccessDeniedAceEx`](#rtladdaccessdeniedaceex)
- [`RtlAddAccessDeniedObjectAce`](#rtladdaccessdeniedobjectace)
- [`RtlAddAce`](#rtladdace)
- [`RtlAddAtomToAtomTable`](#rtladdatomtoatomtable)
- [`RtlAddAuditAccessAce`](#rtladdauditaccessace)
- [`RtlAddAuditAccessAceEx`](#rtladdauditaccessaceex)
- [`RtlAddAuditAccessObjectAce`](#rtladdauditaccessobjectace)
- [`RtlAddCompoundAce`](#rtladdcompoundace)
- [`RtlAddIntegrityLabelToBoundaryDescriptor`](#rtladdintegritylabeltoboundarydescriptor)
- [`RtlAddMandatoryAce`](#rtladdmandatoryace)
- [`RtlAddSIDToBoundaryDescriptor`](#rtladdsidtoboundarydescriptor)
- [`RtlAddVectoredContinueHandler`](#rtladdvectoredcontinuehandler)
- [`RtlAddVectoredExceptionHandler`](#rtladdvectoredexceptionhandler)
- [`RtlAddressInSectionTable`](#rtladdressinsectiontable)
- [`RtlAdjustPrivilege`](#rtladjustprivilege)
- [`RtlAllocateAndInitializeSid`](#rtlallocateandinitializesid)
- [`RtlAllocateFromPeb`](#rtlallocatefrompeb)
- [`RtlAllocateHandle`](#rtlallocatehandle)
- [`RtlAllocateHeap`](#rtlallocateheap)
- [`RtlAllocateMemoryBlockLookaside`](#rtlallocatememoryblocklookaside)
- [`RtlAllocateMemoryZone`](#rtlallocatememoryzone)
- [`RtlAnsiCharToUnicodeChar`](#rtlansichartounicodechar)
- [`RtlAnsiStringToUnicodeString`](#rtlansistringtounicodestring)
- [`RtlAppendAsciizToString`](#rtlappendasciiztostring)
- [`RtlAppendStringToString`](#rtlappendstringtostring)
- [`RtlAppendUnicodeStringToString`](#rtlappendunicodestringtostring)
- [`RtlAppendUnicodeToString`](#rtlappendunicodetostring)
- [`RtlAppxIsFileOwnedByTrustedInstaller`](#rtlappxisfileownedbytrustedinstaller)
- [`RtlAreAllAccessesGranted`](#rtlareallaccessesgranted)
- [`RtlAreAnyAccessesGranted`](#rtlareanyaccessesgranted)
- [`RtlAreBitsClear`](#rtlarebitsclear)
- [`RtlAreBitsSet`](#rtlarebitsset)
- [`RtlAreLongPathsEnabled`](#rtlarelongpathsenabled)
- [`RtlBarrier`](#rtlbarrier)
- [`RtlBarrierForDelete`](#rtlbarrierfordelete)
- [`RtlCapabilityCheck`](#rtlcapabilitycheck)
- [`RtlCharToInteger`](#rtlchartointeger)
- [`RtlCheckBit`](#rtlcheckbit)
- [`RtlCheckBootStatusIntegrity`](#rtlcheckbootstatusintegrity)
- [`RtlCheckForOrphanedCriticalSections`](#rtlcheckfororphanedcriticalsections)
- [`RtlCheckPortableOperatingSystem`](#rtlcheckportableoperatingsystem)
- [`RtlCheckRegistryKey`](#rtlcheckregistrykey)
- [`RtlCheckSandboxedToken`](#rtlchecksandboxedtoken)
- [`RtlCheckTokenCapability`](#rtlchecktokencapability)
- [`RtlCheckTokenMembership`](#rtlchecktokenmembership)
- [`RtlCheckTokenMembershipEx`](#rtlchecktokenmembershipex)
- [`RtlCleanUpTEBLangLists`](#rtlcleanupteblanglists)
- [`RtlClearAllBits`](#rtlclearallbits)
- [`RtlClearAllBitsEx`](#rtlclearallbitsex)
- [`RtlClearBit`](#rtlclearbit)
- [`RtlClearBitEx`](#rtlclearbitex)
- [`RtlClearBits`](#rtlclearbits)
- [`RtlCloneUserProcess`](#rtlcloneuserprocess)
- [`RtlCommitDebugInfo`](#rtlcommitdebuginfo)
- [`RtlCompactHeap`](#rtlcompactheap)
- [`RtlCompareAltitudes`](#rtlcomparealtitudes)
- [`RtlCompareMemoryUlong`](#rtlcomparememoryulong)
- [`RtlCompareString`](#rtlcomparestring)
- [`RtlCompareUnicodeString`](#rtlcompareunicodestring)
- [`RtlCompareUnicodeStrings`](#rtlcompareunicodestrings)
- [`RtlCompressBuffer`](#rtlcompressbuffer)
- [`RtlCompressChunks`](#rtlcompresschunks)
- [`RtlComputeCrc32`](#rtlcomputecrc32)
- [`RtlComputeImportTableHash`](#rtlcomputeimporttablehash)
- [`RtlComputePrivatizedDllName_U`](#rtlcomputeprivatizeddllname_u)
- [`RtlConsoleMultiByteToUnicodeN`](#rtlconsolemultibytetounicoden)
- [`RtlContractHashTable`](#rtlcontracthashtable)
- [`RtlConvertExclusiveToShared`](#rtlconvertexclusivetoshared)
- [`RtlConvertLCIDToString`](#rtlconvertlcidtostring)
- [`RtlConvertLongToLuid`](#rtlconvertlongtoluid)
- [`RtlConvertSharedToExclusive`](#rtlconvertsharedtoexclusive)
- [`RtlConvertSidToUnicodeString`](#rtlconvertsidtounicodestring)
- [`RtlConvertToAutoInheritSecurityObject`](#rtlconverttoautoinheritsecurityobject)
- [`RtlConvertUlongToLuid`](#rtlconvertulongtoluid)
- [`RtlCopyBitMap`](#rtlcopybitmap)
- [`RtlCopyExtendedContext`](#rtlcopyextendedcontext)
- [`RtlCopyLuid`](#rtlcopyluid)
- [`RtlCopyLuidAndAttributesArray`](#rtlcopyluidandattributesarray)
- [`RtlCopySecurityDescriptor`](#rtlcopysecuritydescriptor)
- [`RtlCopySid`](#rtlcopysid)
- [`RtlCopySidAndAttributesArray`](#rtlcopysidandattributesarray)
- [`RtlCopyString`](#rtlcopystring)
- [`RtlCopyUnicodeString`](#rtlcopyunicodestring)
- [`RtlCreateAcl`](#rtlcreateacl)
- [`RtlCreateAtomTable`](#rtlcreateatomtable)
- [`RtlCreateBootStatusDataFile`](#rtlcreatebootstatusdatafile)
- [`RtlCreateBoundaryDescriptor`](#rtlcreateboundarydescriptor)
- [`RtlCreateEnvironment`](#rtlcreateenvironment)
- [`RtlCreateEnvironmentEx`](#rtlcreateenvironmentex)
- [`RtlCreateHashTable`](#rtlcreatehashtable)
- [`RtlCreateHeap`](#rtlcreateheap)
- [`RtlCreateMemoryBlockLookaside`](#rtlcreatememoryblocklookaside)
- [`RtlCreateMemoryZone`](#rtlcreatememoryzone)
- [`RtlCreateProcessParameters`](#rtlcreateprocessparameters)
- [`RtlCreateProcessParametersEx`](#rtlcreateprocessparametersex)
- [`RtlCreateProcessReflection`](#rtlcreateprocessreflection)
- [`RtlCreateQueryDebugBuffer`](#rtlcreatequerydebugbuffer)
- [`RtlCreateRegistryKey`](#rtlcreateregistrykey)
- [`RtlCreateSecurityDescriptor`](#rtlcreatesecuritydescriptor)
- [`RtlCreateServiceSid`](#rtlcreateservicesid)
- [`RtlCreateTagHeap`](#rtlcreatetagheap)
- [`RtlCreateTimer`](#rtlcreatetimer)
- [`RtlCreateTimerQueue`](#rtlcreatetimerqueue)
- [`RtlCreateUnicodeString`](#rtlcreateunicodestring)
- [`RtlCreateUnicodeStringFromAsciiz`](#rtlcreateunicodestringfromasciiz)
- [`RtlCreateUserProcess`](#rtlcreateuserprocess)
- [`RtlCreateUserProcessEx`](#rtlcreateuserprocessex)
- [`RtlCreateUserStack`](#rtlcreateuserstack)
- [`RtlCreateUserThread`](#rtlcreateuserthread)
- [`RtlCreateVirtualAccountSid`](#rtlcreatevirtualaccountsid)
- [`RtlCultureNameToLCID`](#rtlculturenametolcid)
- [`RtlCustomCPToUnicodeN`](#rtlcustomcptounicoden)
- [`RtlCutoverTimeToSystemTime`](#rtlcutovertimetosystemtime)
- [`RtlDeCommitDebugInfo`](#rtldecommitdebuginfo)
- [`RtlDeNormalizeProcessParams`](#rtldenormalizeprocessparams)
- [`RtlDecodePointer`](#rtldecodepointer)
- [`RtlDecodeRemotePointer`](#rtldecoderemotepointer)
- [`RtlDecodeSystemPointer`](#rtldecodesystempointer)
- [`RtlDecompressBuffer`](#rtldecompressbuffer)
- [`RtlDecompressBufferEx`](#rtldecompressbufferex)
- [`RtlDecompressChunks`](#rtldecompresschunks)
- [`RtlDecompressFragment`](#rtldecompressfragment)
- [`RtlDefaultNpAcl`](#rtldefaultnpacl)
- [`RtlDelete`](#rtldelete)
- [`RtlDeleteAce`](#rtldeleteace)
- [`RtlDeleteAtomFromAtomTable`](#rtldeleteatomfromatomtable)
- [`RtlDeleteBarrier`](#rtldeletebarrier)
- [`RtlDeleteBoundaryDescriptor`](#rtldeleteboundarydescriptor)
- [`RtlDeleteCriticalSection`](#rtldeletecriticalsection)
- [`RtlDeleteElementGenericTable`](#rtldeleteelementgenerictable)
- [`RtlDeleteElementGenericTableAvl`](#rtldeleteelementgenerictableavl)
- [`RtlDeleteHashTable`](#rtldeletehashtable)
- [`RtlDeleteNoSplay`](#rtldeletenosplay)
- [`RtlDeleteRegistryValue`](#rtldeleteregistryvalue)
- [`RtlDeleteResource`](#rtldeleteresource)
- [`RtlDeleteSecurityObject`](#rtldeletesecurityobject)
- [`RtlDeleteTimer`](#rtldeletetimer)
- [`RtlDeleteTimerQueue`](#rtldeletetimerqueue)
- [`RtlDeleteTimerQueueEx`](#rtldeletetimerqueueex)
- [`RtlDeregisterSecureMemoryCacheCallback`](#rtlderegistersecurememorycachecallback)
- [`RtlDeregisterWait`](#rtlderegisterwait)
- [`RtlDeregisterWaitEx`](#rtlderegisterwaitex)
- [`RtlDeriveCapabilitySidsFromName`](#rtlderivecapabilitysidsfromname)
- [`RtlDescribeChunk`](#rtldescribechunk)
- [`RtlDestroyAtomTable`](#rtldestroyatomtable)
- [`RtlDestroyEnvironment`](#rtldestroyenvironment)
- [`RtlDestroyHandleTable`](#rtldestroyhandletable)
- [`RtlDestroyHeap`](#rtldestroyheap)
- [`RtlDestroyMemoryBlockLookaside`](#rtldestroymemoryblocklookaside)
- [`RtlDestroyMemoryZone`](#rtldestroymemoryzone)
- [`RtlDestroyProcessParameters`](#rtldestroyprocessparameters)
- [`RtlDestroyQueryDebugBuffer`](#rtldestroyquerydebugbuffer)
- [`RtlDetectHeapLeaks`](#rtldetectheapleaks)
- [`RtlDetermineDosPathNameType_U`](#rtldeterminedospathnametype_u)
- [`RtlDetermineDosPathNameType_Ustr`](#rtldeterminedospathnametype_ustr)
- [`RtlDisableThreadProfiling`](#rtldisablethreadprofiling)
- [`RtlDllShutdownInProgress`](#rtldllshutdowninprogress)
- [`RtlDnsHostNameToComputerName`](#rtldnshostnametocomputername)
- [`RtlDoesFileExists_U`](#rtldoesfileexists_u)
- [`RtlDosLongPathNameToNtPathName_U_WithStatus`](#rtldoslongpathnametontpathname_u_withstatus)
- [`RtlDosLongPathNameToRelativeNtPathName_U_WithStatus`](#rtldoslongpathnametorelativentpathname_u_withstatus)
- [`RtlDosPathNameToNtPathName_U`](#rtldospathnametontpathname_u)
- [`RtlDosPathNameToNtPathName_U_WithStatus`](#rtldospathnametontpathname_u_withstatus)
- [`RtlDosPathNameToRelativeNtPathName_U`](#rtldospathnametorelativentpathname_u)
- [`RtlDosPathNameToRelativeNtPathName_U_WithStatus`](#rtldospathnametorelativentpathname_u_withstatus)
- [`RtlDosSearchPath_U`](#rtldossearchpath_u)
- [`RtlDosSearchPath_Ustr`](#rtldossearchpath_ustr)
- [`RtlDowncaseUnicodeChar`](#rtldowncaseunicodechar)
- [`RtlDowncaseUnicodeString`](#rtldowncaseunicodestring)
- [`RtlDuplicateUnicodeString`](#rtlduplicateunicodestring)
- [`RtlEmptyAtomTable`](#rtlemptyatomtable)
- [`RtlEmptyBucketsHashTable`](#rtlemptybucketshashtable)
- [`RtlEnableThreadProfiling`](#rtlenablethreadprofiling)
- [`RtlEncodePointer`](#rtlencodepointer)
- [`RtlEncodeRemotePointer`](#rtlencoderemotepointer)
- [`RtlEncodeSystemPointer`](#rtlencodesystempointer)
- [`RtlEndEnumerationHashTable`](#rtlendenumerationhashtable)
- [`RtlEndStrongEnumerationHashTable`](#rtlendstrongenumerationhashtable)
- [`RtlEndWeakEnumerationHashTable`](#rtlendweakenumerationhashtable)
- [`RtlEnterCriticalSection`](#rtlentercriticalsection)
- [`RtlEnumProcessHeaps`](#rtlenumprocessheaps)
- [`RtlEnumerateEntryHashTable`](#rtlenumerateentryhashtable)
- [`RtlEnumerateGenericTable`](#rtlenumerategenerictable)
- [`RtlEnumerateGenericTableAvl`](#rtlenumerategenerictableavl)
- [`RtlEnumerateGenericTableLikeADirectory`](#rtlenumerategenerictablelikeadirectory)
- [`RtlEnumerateGenericTableWithoutSplaying`](#rtlenumerategenerictablewithoutsplaying)
- [`RtlEnumerateGenericTableWithoutSplayingAvl`](#rtlenumerategenerictablewithoutsplayingavl)
- [`RtlEqualComputerName`](#rtlequalcomputername)
- [`RtlEqualDomainName`](#rtlequaldomainname)
- [`RtlEqualPrefixSid`](#rtlequalprefixsid)
- [`RtlEqualSid`](#rtlequalsid)
- [`RtlEqualString`](#rtlequalstring)
- [`RtlEqualUnicodeString`](#rtlequalunicodestring)
- [`RtlEraseUnicodeString`](#rtleraseunicodestring)
- [`RtlExitUserProcess`](#rtlexituserprocess)
- [`RtlExitUserThread`](#rtlexituserthread)
- [`RtlExpandEnvironmentStrings`](#rtlexpandenvironmentstrings)
- [`RtlExpandEnvironmentStrings_U`](#rtlexpandenvironmentstrings_u)
- [`RtlExpandHashTable`](#rtlexpandhashtable)
- [`RtlExtendHeap`](#rtlextendheap)
- [`RtlExtendMemoryBlockLookaside`](#rtlextendmemoryblocklookaside)
- [`RtlExtractBitMap`](#rtlextractbitmap)
- [`RtlFillMemoryUlong`](#rtlfillmemoryulong)
- [`RtlFillMemoryUlonglong`](#rtlfillmemoryulonglong)
- [`RtlFindAceByType`](#rtlfindacebytype)
- [`RtlFindCharInUnicodeString`](#rtlfindcharinunicodestring)
- [`RtlFindClearBits`](#rtlfindclearbits)
- [`RtlFindClearBitsAndSet`](#rtlfindclearbitsandset)
- [`RtlFindClearRuns`](#rtlfindclearruns)
- [`RtlFindClosestEncodableLength`](#rtlfindclosestencodablelength)
- [`RtlFindExportedRoutineByName`](#rtlfindexportedroutinebyname)
- [`RtlFindFirstRunClear`](#rtlfindfirstrunclear)
- [`RtlFindLastBackwardRunClear`](#rtlfindlastbackwardrunclear)
- [`RtlFindLeastSignificantBit`](#rtlfindleastsignificantbit)
- [`RtlFindLongestRunClear`](#rtlfindlongestrunclear)
- [`RtlFindMessage`](#rtlfindmessage)
- [`RtlFindMostSignificantBit`](#rtlfindmostsignificantbit)
- [`RtlFindNextForwardRunClear`](#rtlfindnextforwardrunclear)
- [`RtlFindSetBits`](#rtlfindsetbits)
- [`RtlFindSetBitsAndClear`](#rtlfindsetbitsandclear)
- [`RtlFindSetBitsAndClearEx`](#rtlfindsetbitsandclearex)
- [`RtlFindSetBitsEx`](#rtlfindsetbitsex)
- [`RtlFindUnicodePrefix`](#rtlfindunicodeprefix)
- [`RtlFindUnicodeSubstring`](#rtlfindunicodesubstring)
- [`RtlFirstFreeAce`](#rtlfirstfreeace)
- [`RtlFlsAlloc`](#rtlflsalloc)
- [`RtlFlsFree`](#rtlflsfree)
- [`RtlFlushHeaps`](#rtlflushheaps)
- [`RtlFlushSecureMemoryCache`](#rtlflushsecurememorycache)
- [`RtlFormatCurrentUserKeyPath`](#rtlformatcurrentuserkeypath)
- [`RtlFormatMessage`](#rtlformatmessage)
- [`RtlFormatMessageEx`](#rtlformatmessageex)
- [`RtlFreeAnsiString`](#rtlfreeansistring)
- [`RtlFreeHandle`](#rtlfreehandle)
- [`RtlFreeHeap`](#rtlfreeheap)
- [`RtlFreeMemoryBlockLookaside`](#rtlfreememoryblocklookaside)
- [`RtlFreeOemString`](#rtlfreeoemstring)
- [`RtlFreeSid`](#rtlfreesid)
- [`RtlFreeToPeb`](#rtlfreetopeb)
- [`RtlFreeUnicodeString`](#rtlfreeunicodestring)
- [`RtlFreeUserStack`](#rtlfreeuserstack)
- [`RtlGUIDFromString`](#rtlguidfromstring)
- [`RtlGenerate8dot3Name`](#rtlgenerate8dot3name)
- [`RtlGetAce`](#rtlgetace)
- [`RtlGetActiveConsoleId`](#rtlgetactiveconsoleid)
- [`RtlGetAppContainerNamedObjectPath`](#rtlgetappcontainernamedobjectpath)
- [`RtlGetAppContainerParent`](#rtlgetappcontainerparent)
- [`RtlGetAppContainerSidType`](#rtlgetappcontainersidtype)
- [`RtlGetCallersAddress`](#rtlgetcallersaddress)
- [`RtlGetCompressionWorkSpaceSize`](#rtlgetcompressionworkspacesize)
- [`RtlGetConsoleSessionForegroundProcessId`](#rtlgetconsolesessionforegroundprocessid)
- [`RtlGetControlSecurityDescriptor`](#rtlgetcontrolsecuritydescriptor)
- [`RtlGetCriticalSectionRecursionCount`](#rtlgetcriticalsectionrecursioncount)
- [`RtlGetCurrentDirectory_U`](#rtlgetcurrentdirectory_u)
- [`RtlGetCurrentPeb`](#rtlgetcurrentpeb)
- [`RtlGetCurrentProcessorNumber`](#rtlgetcurrentprocessornumber)
- [`RtlGetCurrentProcessorNumberEx`](#rtlgetcurrentprocessornumberex)
- [`RtlGetCurrentServiceSessionId`](#rtlgetcurrentservicesessionid)
- [`RtlGetCurrentTransaction`](#rtlgetcurrenttransaction)
- [`RtlGetDaclSecurityDescriptor`](#rtlgetdaclsecuritydescriptor)
- [`RtlGetElementGenericTable`](#rtlgetelementgenerictable)
- [`RtlGetElementGenericTableAvl`](#rtlgetelementgenerictableavl)
- [`RtlGetEnabledExtendedAndSupervisorFeatures`](#rtlgetenabledextendedandsupervisorfeatures)
- [`RtlGetEnabledExtendedFeatures`](#rtlgetenabledextendedfeatures)
- [`RtlGetExePath`](#rtlgetexepath)
- [`RtlGetExtendedContextLength`](#rtlgetextendedcontextlength)
- [`RtlGetExtendedFeaturesMask`](#rtlgetextendedfeaturesmask)
- [`RtlGetFrame`](#rtlgetframe)
- [`RtlGetFullPathName_U`](#rtlgetfullpathname_u)
- [`RtlGetFullPathName_UEx`](#rtlgetfullpathname_uex)
- [`RtlGetFullPathName_UstrEx`](#rtlgetfullpathname_ustrex)
- [`RtlGetFunctionTableListHead`](#rtlgetfunctiontablelisthead)
- [`RtlGetGroupSecurityDescriptor`](#rtlgetgroupsecuritydescriptor)
- [`RtlGetIntegerAtom`](#rtlgetintegeratom)
- [`RtlGetLastNtStatus`](#rtlgetlastntstatus)
- [`RtlGetLastWin32Error`](#rtlgetlastwin32error)
- [`RtlGetLengthWithoutLastFullDosOrNtPathElement`](#rtlgetlengthwithoutlastfulldosorntpathelement)
- [`RtlGetLengthWithoutTrailingPathSeperators`](#rtlgetlengthwithouttrailingpathseperators)
- [`RtlGetLocaleFileMappingAddress`](#rtlgetlocalefilemappingaddress)
- [`RtlGetLongestNtPathLength`](#rtlgetlongestntpathlength)
- [`RtlGetNativeSystemInformation`](#rtlgetnativesysteminformation)
- [`RtlGetNextEntryHashTable`](#rtlgetnextentryhashtable)
- [`RtlGetNtGlobalFlags`](#rtlgetntglobalflags)
- [`RtlGetNtProductType`](#rtlgetntproducttype)
- [`RtlGetNtSystemRoot`](#rtlgetntsystemroot)
- [`RtlGetNtVersionNumbers`](#rtlgetntversionnumbers)
- [`RtlGetOwnerSecurityDescriptor`](#rtlgetownersecuritydescriptor)
- [`RtlGetParentLocaleName`](#rtlgetparentlocalename)
- [`RtlGetPersistedStateLocation`](#rtlgetpersistedstatelocation)
- [`RtlGetProcessHeaps`](#rtlgetprocessheaps)
- [`RtlGetSaclSecurityDescriptor`](#rtlgetsaclsecuritydescriptor)
- [`RtlGetSearchPath`](#rtlgetsearchpath)
- [`RtlGetSecurityDescriptorRMControl`](#rtlgetsecuritydescriptorrmcontrol)
- [`RtlGetSetBootStatusData`](#rtlgetsetbootstatusdata)
- [`RtlGetSuiteMask`](#rtlgetsuitemask)
- [`RtlGetThreadErrorMode`](#rtlgetthreaderrormode)
- [`RtlGetTokenNamedObjectPath`](#rtlgettokennamedobjectpath)
- [`RtlGetUnloadEventTrace`](#rtlgetunloadeventtrace)
- [`RtlGetUnloadEventTraceEx`](#rtlgetunloadeventtraceex)
- [`RtlGetUserInfoHeap`](#rtlgetuserinfoheap)
- [`RtlGetVersion`](#rtlgetversion)
- [`RtlGuardCheckLongJumpTarget`](#rtlguardchecklongjumptarget)
- [`RtlHashUnicodeString`](#rtlhashunicodestring)
- [`RtlIdentifierAuthoritySid`](#rtlidentifierauthoritysid)
- [`RtlIdnToAscii`](#rtlidntoascii)
- [`RtlIdnToNameprepUnicode`](#rtlidntonameprepunicode)
- [`RtlIdnToUnicode`](#rtlidntounicode)
- [`RtlImageDirectoryEntryToData`](#rtlimagedirectoryentrytodata)
- [`RtlImageNtHeader`](#rtlimagentheader)
- [`RtlImageNtHeaderEx`](#rtlimagentheaderex)
- [`RtlImageRvaToSection`](#rtlimagervatosection)
- [`RtlImageRvaToVa`](#rtlimagervatova)
- [`RtlImpersonateSelf`](#rtlimpersonateself)
- [`RtlImpersonateSelfEx`](#rtlimpersonateselfex)
- [`RtlInitAnsiString`](#rtlinitansistring)
- [`RtlInitAnsiStringEx`](#rtlinitansistringex)
- [`RtlInitBarrier`](#rtlinitbarrier)
- [`RtlInitCodePageTable`](#rtlinitcodepagetable)
- [`RtlInitEmptyUnicodeString`](#rtlinitemptyunicodestring)
- [`RtlInitEnumerationHashTable`](#rtlinitenumerationhashtable)
- [`RtlInitHashTableContext`](#rtlinithashtablecontext)
- [`RtlInitHashTableContextFromEnumerator`](#rtlinithashtablecontextfromenumerator)
- [`RtlInitNlsTables`](#rtlinitnlstables)
- [`RtlInitString`](#rtlinitstring)
- [`RtlInitStringEx`](#rtlinitstringex)
- [`RtlInitStrongEnumerationHashTable`](#rtlinitstrongenumerationhashtable)
- [`RtlInitUnicodeString`](#rtlinitunicodestring)
- [`RtlInitUnicodeStringEx`](#rtlinitunicodestringex)
- [`RtlInitWeakEnumerationHashTable`](#rtlinitweakenumerationhashtable)
- [`RtlInitializeBitMap`](#rtlinitializebitmap)
- [`RtlInitializeBitMapEx`](#rtlinitializebitmapex)
- [`RtlInitializeConditionVariable`](#rtlinitializeconditionvariable)
- [`RtlInitializeContext`](#rtlinitializecontext)
- [`RtlInitializeCriticalSection`](#rtlinitializecriticalsection)
- [`RtlInitializeCriticalSectionAndSpinCount`](#rtlinitializecriticalsectionandspincount)
- [`RtlInitializeExtendedContext`](#rtlinitializeextendedcontext)
- [`RtlInitializeGenericTable`](#rtlinitializegenerictable)
- [`RtlInitializeGenericTableAvl`](#rtlinitializegenerictableavl)
- [`RtlInitializeHandleTable`](#rtlinitializehandletable)
- [`RtlInitializeResource`](#rtlinitializeresource)
- [`RtlInitializeSRWLock`](#rtlinitializesrwlock)
- [`RtlInitializeSid`](#rtlinitializesid)
- [`RtlInitializeSidEx`](#rtlinitializesidex)
- [`RtlInitializeSplayLinks`](#rtlinitializesplaylinks)
- [`RtlInitializeUnicodePrefix`](#rtlinitializeunicodeprefix)
- [`RtlInsertAsLeftChild`](#rtlinsertasleftchild)
- [`RtlInsertAsRightChild`](#rtlinsertasrightchild)
- [`RtlInsertElementGenericTable`](#rtlinsertelementgenerictable)
- [`RtlInsertElementGenericTableAvl`](#rtlinsertelementgenerictableavl)
- [`RtlInsertElementGenericTableFull`](#rtlinsertelementgenerictablefull)
- [`RtlInsertElementGenericTableFullAvl`](#rtlinsertelementgenerictablefullavl)
- [`RtlInsertEntryHashTable`](#rtlinsertentryhashtable)
- [`RtlInsertUnicodePrefix`](#rtlinsertunicodeprefix)
- [`RtlInt64ToUnicodeString`](#rtlint64tounicodestring)
- [`RtlIntegerToChar`](#rtlintegertochar)
- [`RtlIntegerToUnicodeString`](#rtlintegertounicodestring)
- [`RtlInterlockedClearBitRun`](#rtlinterlockedclearbitrun)
- [`RtlInterlockedSetBitRun`](#rtlinterlockedsetbitrun)
- [`RtlIpv4AddressToStringExW`](#rtlipv4addresstostringexw)
- [`RtlIpv4StringToAddressExW`](#rtlipv4stringtoaddressexw)
- [`RtlIpv6AddressToStringExW`](#rtlipv6addresstostringexw)
- [`RtlIpv6StringToAddressExW`](#rtlipv6stringtoaddressexw)
- [`RtlIsCapabilitySid`](#rtliscapabilitysid)
- [`RtlIsCloudFilesPlaceholder`](#rtliscloudfilesplaceholder)
- [`RtlIsCriticalSectionLocked`](#rtliscriticalsectionlocked)
- [`RtlIsCriticalSectionLockedByThread`](#rtliscriticalsectionlockedbythread)
- [`RtlIsCurrentProcess`](#rtliscurrentprocess)
- [`RtlIsCurrentThread`](#rtliscurrentthread)
- [`RtlIsCurrentThreadAttachExempt`](#rtliscurrentthreadattachexempt)
- [`RtlIsDosDeviceName_U`](#rtlisdosdevicename_u)
- [`RtlIsDosDeviceName_Ustr`](#rtlisdosdevicename_ustr)
- [`RtlIsElevatedRid`](#rtliselevatedrid)
- [`RtlIsEqualLuid`](#rtlisequalluid)
- [`RtlIsGenericTableEmpty`](#rtlisgenerictableempty)
- [`RtlIsGenericTableEmptyAvl`](#rtlisgenerictableemptyavl)
- [`RtlIsLeftChild`](#rtlisleftchild)
- [`RtlIsMultiSessionSku`](#rtlismultisessionsku)
- [`RtlIsMultiUsersInSessionSku`](#rtlismultiusersinsessionsku)
- [`RtlIsNameInExpression`](#rtlisnameinexpression)
- [`RtlIsNameInUnUpcasedExpression`](#rtlisnameinunupcasedexpression)
- [`RtlIsNonEmptyDirectoryReparsePointAllowed`](#rtlisnonemptydirectoryreparsepointallowed)
- [`RtlIsNormalizedString`](#rtlisnormalizedstring)
- [`RtlIsNullOrEmptyUnicodeString`](#rtlisnulloremptyunicodestring)
- [`RtlIsPackageSid`](#rtlispackagesid)
- [`RtlIsParentOfChildAppContainer`](#rtlisparentofchildappcontainer)
- [`RtlIsPartialPlaceholder`](#rtlispartialplaceholder)
- [`RtlIsPartialPlaceholderFileHandle`](#rtlispartialplaceholderfilehandle)
- [`RtlIsPartialPlaceholderFileInfo`](#rtlispartialplaceholderfileinfo)
- [`RtlIsProcessorFeaturePresent`](#rtlisprocessorfeaturepresent)
- [`RtlIsRightChild`](#rtlisrightchild)
- [`RtlIsRoot`](#rtlisroot)
- [`RtlIsStateSeparationEnabled`](#rtlisstateseparationenabled)
- [`RtlIsTextUnicode`](#rtlistextunicode)
- [`RtlIsThreadWithinLoaderCallout`](#rtlisthreadwithinloadercallout)
- [`RtlIsUntrustedObject`](#rtlisuntrustedobject)
- [`RtlIsValidHandle`](#rtlisvalidhandle)
- [`RtlIsValidIndexHandle`](#rtlisvalidindexhandle)
- [`RtlIsValidLocaleName`](#rtlisvalidlocalename)
- [`RtlIsValidProcessTrustLabelSid`](#rtlisvalidprocesstrustlabelsid)
- [`RtlIsZeroLuid`](#rtliszeroluid)
- [`RtlKnownExceptionFilter`](#rtlknownexceptionfilter)
- [`RtlLCIDToCultureName`](#rtllcidtoculturename)
- [`RtlLargeIntegerToChar`](#rtllargeintegertochar)
- [`RtlLcidToLocaleName`](#rtllcidtolocalename)
- [`RtlLeaveCriticalSection`](#rtlleavecriticalsection)
- [`RtlLeftChild`](#rtlleftchild)
- [`RtlLengthRequiredSid`](#rtllengthrequiredsid)
- [`RtlLengthSecurityDescriptor`](#rtllengthsecuritydescriptor)
- [`RtlLengthSid`](#rtllengthsid)
- [`RtlLocalTimeToSystemTime`](#rtllocaltimetosystemtime)
- [`RtlLocaleNameToLcid`](#rtllocalenametolcid)
- [`RtlLocateExtendedFeature`](#rtllocateextendedfeature)
- [`RtlLocateLegacyContext`](#rtllocatelegacycontext)
- [`RtlLocateSupervisorFeature`](#rtllocatesupervisorfeature)
- [`RtlLockBootStatusData`](#rtllockbootstatusdata)
- [`RtlLockCurrentThread`](#rtllockcurrentthread)
- [`RtlLockHeap`](#rtllockheap)
- [`RtlLockMemoryBlockLookaside`](#rtllockmemoryblocklookaside)
- [`RtlLockMemoryZone`](#rtllockmemoryzone)
- [`RtlLockModuleSection`](#rtllockmodulesection)
- [`RtlLookupAtomInAtomTable`](#rtllookupatominatomtable)
- [`RtlLookupElementGenericTable`](#rtllookupelementgenerictable)
- [`RtlLookupElementGenericTableAvl`](#rtllookupelementgenerictableavl)
- [`RtlLookupElementGenericTableFull`](#rtllookupelementgenerictablefull)
- [`RtlLookupElementGenericTableFullAvl`](#rtllookupelementgenerictablefullavl)
- [`RtlLookupEntryHashTable`](#rtllookupentryhashtable)
- [`RtlLookupFirstMatchingElementGenericTableAvl`](#rtllookupfirstmatchingelementgenerictableavl)
- [`RtlMakeSelfRelativeSD`](#rtlmakeselfrelativesd)
- [`RtlMapGenericMask`](#rtlmapgenericmask)
- [`RtlMultiByteToUnicodeN`](#rtlmultibytetounicoden)
- [`RtlMultiByteToUnicodeSize`](#rtlmultibytetounicodesize)
- [`RtlMultipleAllocateHeap`](#rtlmultipleallocateheap)
- [`RtlMultipleFreeHeap`](#rtlmultiplefreeheap)
- [`RtlNewInstanceSecurityObject`](#rtlnewinstancesecurityobject)
- [`RtlNewSecurityObject`](#rtlnewsecurityobject)
- [`RtlNewSecurityObjectEx`](#rtlnewsecurityobjectex)
- [`RtlNewSecurityObjectWithMultipleInheritance`](#rtlnewsecurityobjectwithmultipleinheritance)
- [`RtlNextUnicodePrefix`](#rtlnextunicodeprefix)
- [`RtlNonEmptyBucketsHashTable`](#rtlnonemptybucketshashtable)
- [`RtlNormalizeProcessParams`](#rtlnormalizeprocessparams)
- [`RtlNormalizeString`](#rtlnormalizestring)
- [`RtlNtStatusToDosError`](#rtlntstatustodoserror)
- [`RtlNtStatusToDosErrorNoTeb`](#rtlntstatustodoserrornoteb)
- [`RtlNumberGenericTableElements`](#rtlnumbergenerictableelements)
- [`RtlNumberGenericTableElementsAvl`](#rtlnumbergenerictableelementsavl)
- [`RtlNumberOfClearBits`](#rtlnumberofclearbits)
- [`RtlNumberOfClearBitsInRange`](#rtlnumberofclearbitsinrange)
- [`RtlNumberOfSetBits`](#rtlnumberofsetbits)
- [`RtlNumberOfSetBitsInRange`](#rtlnumberofsetbitsinrange)
- [`RtlNumberOfSetBitsUlongPtr`](#rtlnumberofsetbitsulongptr)
- [`RtlOemStringToUnicodeString`](#rtloemstringtounicodestring)
- [`RtlOemToUnicodeN`](#rtloemtounicoden)
- [`RtlOpenCurrentUser`](#rtlopencurrentuser)
- [`RtlOsDeploymentState`](#rtlosdeploymentstate)
- [`RtlOwnerAcesPresent`](#rtlowneracespresent)
- [`RtlParent`](#rtlparent)
- [`RtlPinAtomInAtomTable`](#rtlpinatominatomtable)
- [`RtlPopFrame`](#rtlpopframe)
- [`RtlPrefixString`](#rtlprefixstring)
- [`RtlPrefixUnicodeString`](#rtlprefixunicodestring)
- [`RtlProcessHeap`](#rtlprocessheap)
- [`RtlProtectHeap`](#rtlprotectheap)
- [`RtlPushFrame`](#rtlpushframe)
- [`RtlQueryAtomInAtomTable`](#rtlqueryatominatomtable)
- [`RtlQueryCriticalSectionOwner`](#rtlquerycriticalsectionowner)
- [`RtlQueryElevationFlags`](#rtlqueryelevationflags)
- [`RtlQueryEnvironmentVariable`](#rtlqueryenvironmentvariable)
- [`RtlQueryEnvironmentVariable_U`](#rtlqueryenvironmentvariable_u)
- [`RtlQueryHeapInformation`](#rtlqueryheapinformation)
- [`RtlQueryImageMitigationPolicy`](#rtlqueryimagemitigationpolicy)
- [`RtlQueryInformationAcl`](#rtlqueryinformationacl)
- [`RtlQueryPackageClaims`](#rtlquerypackageclaims)
- [`RtlQueryPerformanceCounter`](#rtlqueryperformancecounter)
- [`RtlQueryPerformanceFrequency`](#rtlqueryperformancefrequency)
- [`RtlQueryProcessDebugInformation`](#rtlqueryprocessdebuginformation)
- [`RtlQueryProtectedPolicy`](#rtlqueryprotectedpolicy)
- [`RtlQueryRegistryValues`](#rtlqueryregistryvalues)
- [`RtlQueryRegistryValuesEx`](#rtlqueryregistryvaluesex)
- [`RtlQuerySecurityObject`](#rtlquerysecurityobject)
- [`RtlQueryTagHeap`](#rtlquerytagheap)
- [`RtlQueryThreadProfiling`](#rtlquerythreadprofiling)
- [`RtlQueryTimeZoneInformation`](#rtlquerytimezoneinformation)
- [`RtlQueryValidationRunlevel`](#rtlqueryvalidationrunlevel)
- [`RtlQueueApcWow64Thread`](#rtlqueueapcwow64thread)
- [`RtlQueueWorkItem`](#rtlqueueworkitem)
- [`RtlRandom`](#rtlrandom)
- [`RtlRandomEx`](#rtlrandomex)
- [`RtlRbInsertNodeEx`](#rtlrbinsertnodeex)
- [`RtlRbRemoveNode`](#rtlrbremovenode)
- [`RtlReAllocateHeap`](#rtlreallocateheap)
- [`RtlReadThreadProfilingData`](#rtlreadthreadprofilingdata)
- [`RtlRealPredecessor`](#rtlrealpredecessor)
- [`RtlRealSuccessor`](#rtlrealsuccessor)
- [`RtlRegisterSecureMemoryCacheCallback`](#rtlregistersecurememorycachecallback)
- [`RtlRegisterThreadWithCsrss`](#rtlregisterthreadwithcsrss)
- [`RtlRegisterWait`](#rtlregisterwait)
- [`RtlReleasePebLock`](#rtlreleasepeblock)
- [`RtlReleasePrivilege`](#rtlreleaseprivilege)
- [`RtlReleaseRelativeName`](#rtlreleaserelativename)
- [`RtlReleaseResource`](#rtlreleaseresource)
- [`RtlReleaseSRWLockExclusive`](#rtlreleasesrwlockexclusive)
- [`RtlReleaseSRWLockShared`](#rtlreleasesrwlockshared)
- [`RtlRemoteCall`](#rtlremotecall)
- [`RtlRemoveEntryHashTable`](#rtlremoveentryhashtable)
- [`RtlRemovePrivileges`](#rtlremoveprivileges)
- [`RtlRemoveUnicodePrefix`](#rtlremoveunicodeprefix)
- [`RtlRemoveVectoredContinueHandler`](#rtlremovevectoredcontinuehandler)
- [`RtlRemoveVectoredExceptionHandler`](#rtlremovevectoredexceptionhandler)
- [`RtlReplaceSidInSd`](#rtlreplacesidinsd)
- [`RtlReportException`](#rtlreportexception)
- [`RtlReportExceptionEx`](#rtlreportexceptionex)
- [`RtlReportSilentProcessExit`](#rtlreportsilentprocessexit)
- [`RtlReserveChunk`](#rtlreservechunk)
- [`RtlResetMemoryBlockLookaside`](#rtlresetmemoryblocklookaside)
- [`RtlResetMemoryZone`](#rtlresetmemoryzone)
- [`RtlResetRtlTranslations`](#rtlresetrtltranslations)
- [`RtlRestoreLastWin32Error`](#rtlrestorelastwin32error)
- [`RtlRightChild`](#rtlrightchild)
- [`RtlRunDecodeUnicodeString`](#rtlrundecodeunicodestring)
- [`RtlRunEncodeUnicodeString`](#rtlrunencodeunicodestring)
- [`RtlSecondsSince1970ToTime`](#rtlsecondssince1970totime)
- [`RtlSecondsSince1980ToTime`](#rtlsecondssince1980totime)
- [`RtlSectionTableFromVirtualAddress`](#rtlsectiontablefromvirtualaddress)
- [`RtlSelfRelativeToAbsoluteSD`](#rtlselfrelativetoabsolutesd)
- [`RtlSelfRelativeToAbsoluteSD2`](#rtlselfrelativetoabsolutesd2)
- [`RtlSetAllBits`](#rtlsetallbits)
- [`RtlSetAttributesSecurityDescriptor`](#rtlsetattributessecuritydescriptor)
- [`RtlSetBit`](#rtlsetbit)
- [`RtlSetBitEx`](#rtlsetbitex)
- [`RtlSetBits`](#rtlsetbits)
- [`RtlSetControlSecurityDescriptor`](#rtlsetcontrolsecuritydescriptor)
- [`RtlSetCriticalSectionSpinCount`](#rtlsetcriticalsectionspincount)
- [`RtlSetCurrentDirectory_U`](#rtlsetcurrentdirectory_u)
- [`RtlSetCurrentEnvironment`](#rtlsetcurrentenvironment)
- [`RtlSetCurrentTransaction`](#rtlsetcurrenttransaction)
- [`RtlSetDaclSecurityDescriptor`](#rtlsetdaclsecuritydescriptor)
- [`RtlSetEnvironmentStrings`](#rtlsetenvironmentstrings)
- [`RtlSetEnvironmentVar`](#rtlsetenvironmentvar)
- [`RtlSetEnvironmentVariable`](#rtlsetenvironmentvariable)
- [`RtlSetExtendedFeaturesMask`](#rtlsetextendedfeaturesmask)
- [`RtlSetGroupSecurityDescriptor`](#rtlsetgroupsecuritydescriptor)
- [`RtlSetHeapInformation`](#rtlsetheapinformation)
- [`RtlSetImageMitigationPolicy`](#rtlsetimagemitigationpolicy)
- [`RtlSetInformationAcl`](#rtlsetinformationacl)
- [`RtlSetIoCompletionCallback`](#rtlsetiocompletioncallback)
- [`RtlSetLastWin32Error`](#rtlsetlastwin32error)
- [`RtlSetLastWin32ErrorAndNtStatusFromNtStatus`](#rtlsetlastwin32errorandntstatusfromntstatus)
- [`RtlSetOwnerSecurityDescriptor`](#rtlsetownersecuritydescriptor)
- [`RtlSetPortableOperatingSystem`](#rtlsetportableoperatingsystem)
- [`RtlSetProcessIsCritical`](#rtlsetprocessiscritical)
- [`RtlSetProtectedPolicy`](#rtlsetprotectedpolicy)
- [`RtlSetSaclSecurityDescriptor`](#rtlsetsaclsecuritydescriptor)
- [`RtlSetSearchPathMode`](#rtlsetsearchpathmode)
- [`RtlSetSecurityDescriptorRMControl`](#rtlsetsecuritydescriptorrmcontrol)
- [`RtlSetSecurityObject`](#rtlsetsecurityobject)
- [`RtlSetSecurityObjectEx`](#rtlsetsecurityobjectex)
- [`RtlSetThreadErrorMode`](#rtlsetthreaderrormode)
- [`RtlSetThreadIsCritical`](#rtlsetthreadiscritical)
- [`RtlSetThreadPoolStartFunc`](#rtlsetthreadpoolstartfunc)
- [`RtlSetTimeZoneInformation`](#rtlsettimezoneinformation)
- [`RtlSetUnhandledExceptionFilter`](#rtlsetunhandledexceptionfilter)
- [`RtlSetUserFlagsHeap`](#rtlsetuserflagsheap)
- [`RtlSetUserValueHeap`](#rtlsetuservalueheap)
- [`RtlSidDominates`](#rtlsiddominates)
- [`RtlSidDominatesForTrust`](#rtlsiddominatesfortrust)
- [`RtlSidEqualLevel`](#rtlsidequallevel)
- [`RtlSidHashInitialize`](#rtlsidhashinitialize)
- [`RtlSidHashLookup`](#rtlsidhashlookup)
- [`RtlSidIsHigherLevel`](#rtlsidishigherlevel)
- [`RtlSizeHeap`](#rtlsizeheap)
- [`RtlSleepConditionVariableCS`](#rtlsleepconditionvariablecs)
- [`RtlSleepConditionVariableSRW`](#rtlsleepconditionvariablesrw)
- [`RtlSplay`](#rtlsplay)
- [`RtlStringFromGUID`](#rtlstringfromguid)
- [`RtlStringFromGUIDEx`](#rtlstringfromguidex)
- [`RtlStronglyEnumerateEntryHashTable`](#rtlstronglyenumerateentryhashtable)
- [`RtlSubAuthorityCountSid`](#rtlsubauthoritycountsid)
- [`RtlSubAuthoritySid`](#rtlsubauthoritysid)
- [`RtlSubtreePredecessor`](#rtlsubtreepredecessor)
- [`RtlSubtreeSuccessor`](#rtlsubtreesuccessor)
- [`RtlSuffixUnicodeString`](#rtlsuffixunicodestring)
- [`RtlSystemTimeToLocalTime`](#rtlsystemtimetolocaltime)
- [`RtlTestBit`](#rtltestbit)
- [`RtlTestBitEx`](#rtltestbitex)
- [`RtlTestProtectedAccess`](#rtltestprotectedaccess)
- [`RtlTimeFieldsToTime`](#rtltimefieldstotime)
- [`RtlTimeToElapsedTimeFields`](#rtltimetoelapsedtimefields)
- [`RtlTimeToSecondsSince1970`](#rtltimetosecondssince1970)
- [`RtlTimeToSecondsSince1980`](#rtltimetosecondssince1980)
- [`RtlTimeToTimeFields`](#rtltimetotimefields)
- [`RtlTotalBucketsHashTable`](#rtltotalbucketshashtable)
- [`RtlTotalEntriesHashTable`](#rtltotalentrieshashtable)
- [`RtlTryAcquirePebLock`](#rtltryacquirepeblock)
- [`RtlTryAcquireSRWLockExclusive`](#rtltryacquiresrwlockexclusive)
- [`RtlTryAcquireSRWLockShared`](#rtltryacquiresrwlockshared)
- [`RtlTryEnterCriticalSection`](#rtltryentercriticalsection)
- [`RtlUTF8ToUnicodeN`](#rtlutf8tounicoden)
- [`RtlUnhandledExceptionFilter`](#rtlunhandledexceptionfilter)
- [`RtlUnhandledExceptionFilter2`](#rtlunhandledexceptionfilter2)
- [`RtlUnicodeStringToAnsiString`](#rtlunicodestringtoansistring)
- [`RtlUnicodeStringToCountedOemString`](#rtlunicodestringtocountedoemstring)
- [`RtlUnicodeStringToInteger`](#rtlunicodestringtointeger)
- [`RtlUnicodeStringToOemString`](#rtlunicodestringtooemstring)
- [`RtlUnicodeToCustomCPN`](#rtlunicodetocustomcpn)
- [`RtlUnicodeToMultiByteN`](#rtlunicodetomultibyten)
- [`RtlUnicodeToMultiByteSize`](#rtlunicodetomultibytesize)
- [`RtlUnicodeToOemN`](#rtlunicodetooemn)
- [`RtlUnicodeToUTF8N`](#rtlunicodetoutf8n)
- [`RtlUniform`](#rtluniform)
- [`RtlUnlockBootStatusData`](#rtlunlockbootstatusdata)
- [`RtlUnlockCurrentThread`](#rtlunlockcurrentthread)
- [`RtlUnlockHeap`](#rtlunlockheap)
- [`RtlUnlockMemoryBlockLookaside`](#rtlunlockmemoryblocklookaside)
- [`RtlUnlockMemoryZone`](#rtlunlockmemoryzone)
- [`RtlUnlockModuleSection`](#rtlunlockmodulesection)
- [`RtlUpcaseUnicodeChar`](#rtlupcaseunicodechar)
- [`RtlUpcaseUnicodeString`](#rtlupcaseunicodestring)
- [`RtlUpcaseUnicodeStringToAnsiString`](#rtlupcaseunicodestringtoansistring)
- [`RtlUpcaseUnicodeStringToCountedOemString`](#rtlupcaseunicodestringtocountedoemstring)
- [`RtlUpcaseUnicodeStringToOemString`](#rtlupcaseunicodestringtooemstring)
- [`RtlUpcaseUnicodeToCustomCPN`](#rtlupcaseunicodetocustomcpn)
- [`RtlUpcaseUnicodeToMultiByteN`](#rtlupcaseunicodetomultibyten)
- [`RtlUpcaseUnicodeToOemN`](#rtlupcaseunicodetooemn)
- [`RtlUpdateClonedCriticalSection`](#rtlupdateclonedcriticalsection)
- [`RtlUpdateClonedSRWLock`](#rtlupdateclonedsrwlock)
- [`RtlUpdateTimer`](#rtlupdatetimer)
- [`RtlUpperChar`](#rtlupperchar)
- [`RtlUpperString`](#rtlupperstring)
- [`RtlUsageHeap`](#rtlusageheap)
- [`RtlUserThreadStart`](#rtluserthreadstart)
- [`RtlValidAcl`](#rtlvalidacl)
- [`RtlValidProcessProtection`](#rtlvalidprocessprotection)
- [`RtlValidRelativeSecurityDescriptor`](#rtlvalidrelativesecuritydescriptor)
- [`RtlValidSecurityDescriptor`](#rtlvalidsecuritydescriptor)
- [`RtlValidSid`](#rtlvalidsid)
- [`RtlValidateHeap`](#rtlvalidateheap)
- [`RtlValidateProcessHeaps`](#rtlvalidateprocessheaps)
- [`RtlValidateUnicodeString`](#rtlvalidateunicodestring)
- [`RtlVerifyVersionInfo`](#rtlverifyversioninfo)
- [`RtlWaitOnAddress`](#rtlwaitonaddress)
- [`RtlWakeAddressAll`](#rtlwakeaddressall)
- [`RtlWakeAddressSingle`](#rtlwakeaddresssingle)
- [`RtlWakeAllConditionVariable`](#rtlwakeallconditionvariable)
- [`RtlWakeConditionVariable`](#rtlwakeconditionvariable)
- [`RtlWalkFrameChain`](#rtlwalkframechain)
- [`RtlWalkHeap`](#rtlwalkheap)
- [`RtlWeaklyEnumerateEntryHashTable`](#rtlweaklyenumerateentryhashtable)
- [`RtlWerpReportException`](#rtlwerpreportexception)
- [`RtlWow64EnableFsRedirection`](#rtlwow64enablefsredirection)
- [`RtlWow64EnableFsRedirectionEx`](#rtlwow64enablefsredirectionex)
- [`RtlWow64GetThreadContext`](#rtlwow64getthreadcontext)
- [`RtlWow64SetThreadContext`](#rtlwow64setthreadcontext)
- [`RtlWriteRegistryValue`](#rtlwriteregistryvalue)
- [`RtlZeroHeap`](#rtlzeroheap)
- [`SET_PARSE_MESSAGE_CONTEXT_FLAG`](#set_parse_message_context_flag)
- [`TEST_PARSE_MESSAGE_CONTEXT_FLAG`](#test_parse_message_context_flag)

**Statics**

- [`RtlAlternateDosPathSeperatorString`](#rtlalternatedospathseperatorstring)
- [`RtlDosPathSeperatorsString`](#rtldospathseperatorsstring)
- [`RtlNtPathSeperatorString`](#rtlntpathseperatorstring)

**Constants**

- [`CONTEXT_EX_LENGTH`](#context_ex_length)
- [`ChildAppContainerSidType`](#childappcontainersidtype)
- [`DOS_MAX_COMPONENT_LENGTH`](#dos_max_component_length)
- [`DOS_MAX_PATH_LENGTH`](#dos_max_path_length)
- [`DisallowUnassigned`](#disallowunassigned)
- [`GenericEqual`](#genericequal)
- [`GenericGreaterThan`](#genericgreaterthan)
- [`GenericLessThan`](#genericlessthan)
- [`HASH_STRING_ALGORITHM_DEFAULT`](#hash_string_algorithm_default)
- [`HASH_STRING_ALGORITHM_INVALID`](#hash_string_algorithm_invalid)
- [`HASH_STRING_ALGORITHM_X65599`](#hash_string_algorithm_x65599)
- [`HEAP_CLASS_0`](#heap_class_0)
- [`HEAP_CLASS_1`](#heap_class_1)
- [`HEAP_CLASS_2`](#heap_class_2)
- [`HEAP_CLASS_3`](#heap_class_3)
- [`HEAP_CLASS_4`](#heap_class_4)
- [`HEAP_CLASS_5`](#heap_class_5)
- [`HEAP_CLASS_6`](#heap_class_6)
- [`HEAP_CLASS_7`](#heap_class_7)
- [`HEAP_CLASS_8`](#heap_class_8)
- [`HEAP_CLASS_MASK`](#heap_class_mask)
- [`HEAP_COMPATIBILITY_LAL`](#heap_compatibility_lal)
- [`HEAP_COMPATIBILITY_LFH`](#heap_compatibility_lfh)
- [`HEAP_COMPATIBILITY_STANDARD`](#heap_compatibility_standard)
- [`HEAP_SETTABLE_USER_FLAG1`](#heap_settable_user_flag1)
- [`HEAP_SETTABLE_USER_FLAG2`](#heap_settable_user_flag2)
- [`HEAP_SETTABLE_USER_FLAG3`](#heap_settable_user_flag3)
- [`HEAP_SETTABLE_USER_FLAGS`](#heap_settable_user_flags)
- [`HEAP_SETTABLE_USER_VALUE`](#heap_settable_user_value)
- [`HEAP_USAGE_ALLOCATED_BLOCKS`](#heap_usage_allocated_blocks)
- [`HEAP_USAGE_FREE_BUFFER`](#heap_usage_free_buffer)
- [`HeapDetailedFailureInformation`](#heapdetailedfailureinformation)
- [`HeapSetDebuggingInformation`](#heapsetdebugginginformation)
- [`ImageAslrPolicy`](#imageaslrpolicy)
- [`ImageChildProcessPolicy`](#imagechildprocesspolicy)
- [`ImageControlFlowGuardPolicy`](#imagecontrolflowguardpolicy)
- [`ImageDepPolicy`](#imagedeppolicy)
- [`ImageDynamicCodePolicy`](#imagedynamiccodepolicy)
- [`ImageExtensionPointDisablePolicy`](#imageextensionpointdisablepolicy)
- [`ImageFontDisablePolicy`](#imagefontdisablepolicy)
- [`ImageHeapPolicy`](#imageheappolicy)
- [`ImageImageLoadPolicy`](#imageimageloadpolicy)
- [`ImageMitigationOptionsMask`](#imagemitigationoptionsmask)
- [`ImagePayloadRestrictionPolicy`](#imagepayloadrestrictionpolicy)
- [`ImageSehopPolicy`](#imagesehoppolicy)
- [`ImageSignaturePolicy`](#imagesignaturepolicy)
- [`ImageStrictHandleCheckPolicy`](#imagestricthandlecheckpolicy)
- [`ImageSystemCallDisablePolicy`](#imagesystemcalldisablepolicy)
- [`InvalidAppContainerSidType`](#invalidappcontainersidtype)
- [`LocationTypeFileSystem`](#locationtypefilesystem)
- [`LocationTypeMaximum`](#locationtypemaximum)
- [`LocationTypeRegistry`](#locationtyperegistry)
- [`MAX_UNICODE_STACK_BUFFER_LENGTH`](#max_unicode_stack_buffer_length)
- [`MaxAppContainerSidType`](#maxappcontainersidtype)
- [`MaxImageMitigationPolicy`](#maximagemitigationpolicy)
- [`NormC`](#normc)
- [`NormCDisallowUnassigned`](#normcdisallowunassigned)
- [`NormD`](#normd)
- [`NormDDisallowUnassigned`](#normddisallowunassigned)
- [`NormIdna`](#normidna)
- [`NormIdnaDisallowUnassigned`](#normidnadisallowunassigned)
- [`NormKC`](#normkc)
- [`NormKCDisallowUnassigned`](#normkcdisallowunassigned)
- [`NormKD`](#normkd)
- [`NormKDDisallowUnassigned`](#normkddisallowunassigned)
- [`NormOther`](#normother)
- [`NotAppContainerSidType`](#notappcontainersidtype)
- [`ParentAppContainerSidType`](#parentappcontainersidtype)
- [`RF_CALLBACK`](#rf_callback)
- [`RF_KERNEL_DYNAMIC`](#rf_kernel_dynamic)
- [`RF_SORTED`](#rf_sorted)
- [`RF_UNSORTED`](#rf_unsorted)
- [`RTL_ACQUIRE_PRIVILEGE_PROCESS`](#rtl_acquire_privilege_process)
- [`RTL_ACQUIRE_PRIVILEGE_REVERT`](#rtl_acquire_privilege_revert)
- [`RTL_ATOM_INVALID_ATOM`](#rtl_atom_invalid_atom)
- [`RTL_ATOM_MAXIMUM_INTEGER_ATOM`](#rtl_atom_maximum_integer_atom)
- [`RTL_ATOM_MAXIMUM_NAME_LENGTH`](#rtl_atom_maximum_name_length)
- [`RTL_ATOM_PINNED`](#rtl_atom_pinned)
- [`RTL_ATOM_TABLE_DEFAULT_NUMBER_OF_BUCKETS`](#rtl_atom_table_default_number_of_buckets)
- [`RTL_BARRIER_FLAGS_BLOCK_ONLY`](#rtl_barrier_flags_block_only)
- [`RTL_BARRIER_FLAGS_NO_DELETE`](#rtl_barrier_flags_no_delete)
- [`RTL_BARRIER_FLAGS_SPIN_ONLY`](#rtl_barrier_flags_spin_only)
- [`RTL_CLONE_PROCESS_FLAGS_CREATE_SUSPENDED`](#rtl_clone_process_flags_create_suspended)
- [`RTL_CLONE_PROCESS_FLAGS_INHERIT_HANDLES`](#rtl_clone_process_flags_inherit_handles)
- [`RTL_CLONE_PROCESS_FLAGS_NO_SYNCHRONIZE`](#rtl_clone_process_flags_no_synchronize)
- [`RTL_CREATE_ENVIRONMENT_EMPTY`](#rtl_create_environment_empty)
- [`RTL_CREATE_ENVIRONMENT_TRANSLATE`](#rtl_create_environment_translate)
- [`RTL_CREATE_ENVIRONMENT_TRANSLATE_FROM_OEM`](#rtl_create_environment_translate_from_oem)
- [`RTL_DOS_SEARCH_PATH_FLAG_APPLY_DEFAULT_EXTENSION_WHEN_NOT_RELATIVE_PATH_EVEN_IF_FILE_HAS_EXTENSION`](#rtl_dos_search_path_flag_apply_default_extension_when_not_relative_path_even_if_file_has_extension)
- [`RTL_DOS_SEARCH_PATH_FLAG_APPLY_ISOLATION_REDIRECTION`](#rtl_dos_search_path_flag_apply_isolation_redirection)
- [`RTL_DOS_SEARCH_PATH_FLAG_DISALLOW_DOT_RELATIVE_PATH_SEARCH`](#rtl_dos_search_path_flag_disallow_dot_relative_path_search)
- [`RTL_DRIVE_LETTER_VALID`](#rtl_drive_letter_valid)
- [`RTL_DUPLICATE_UNICODE_STRING_ALLOCATE_NULL_STRING`](#rtl_duplicate_unicode_string_allocate_null_string)
- [`RTL_DUPLICATE_UNICODE_STRING_NULL_TERMINATE`](#rtl_duplicate_unicode_string_null_terminate)
- [`RTL_ERRORMODE_FAILCRITICALERRORS`](#rtl_errormode_failcriticalerrors)
- [`RTL_ERRORMODE_NOGPFAULTERRORBOX`](#rtl_errormode_nogpfaulterrorbox)
- [`RTL_ERRORMODE_NOOPENFILEERRORBOX`](#rtl_errormode_noopenfileerrorbox)
- [`RTL_FIND_CHAR_IN_UNICODE_STRING_CASE_INSENSITIVE`](#rtl_find_char_in_unicode_string_case_insensitive)
- [`RTL_FIND_CHAR_IN_UNICODE_STRING_COMPLEMENT_CHAR_SET`](#rtl_find_char_in_unicode_string_complement_char_set)
- [`RTL_FIND_CHAR_IN_UNICODE_STRING_START_AT_END`](#rtl_find_char_in_unicode_string_start_at_end)
- [`RTL_HANDLE_ALLOCATED`](#rtl_handle_allocated)
- [`RTL_HASH_ALLOCATED_HEADER`](#rtl_hash_allocated_header)
- [`RTL_HASH_RESERVED_SIGNATURE`](#rtl_hash_reserved_signature)
- [`RTL_HEAP_BUSY`](#rtl_heap_busy)
- [`RTL_HEAP_PROTECTED_ENTRY`](#rtl_heap_protected_entry)
- [`RTL_HEAP_SEGMENT`](#rtl_heap_segment)
- [`RTL_HEAP_SETTABLE_FLAG1`](#rtl_heap_settable_flag1)
- [`RTL_HEAP_SETTABLE_FLAG2`](#rtl_heap_settable_flag2)
- [`RTL_HEAP_SETTABLE_FLAG3`](#rtl_heap_settable_flag3)
- [`RTL_HEAP_SETTABLE_FLAGS`](#rtl_heap_settable_flags)
- [`RTL_HEAP_SETTABLE_VALUE`](#rtl_heap_settable_value)
- [`RTL_HEAP_UNCOMMITTED_RANGE`](#rtl_heap_uncommitted_range)
- [`RTL_IMAGE_MITIGATION_FLAG_AUDIT`](#rtl_image_mitigation_flag_audit)
- [`RTL_IMAGE_MITIGATION_FLAG_OSDEFAULT`](#rtl_image_mitigation_flag_osdefault)
- [`RTL_IMAGE_MITIGATION_FLAG_REMOVE`](#rtl_image_mitigation_flag_remove)
- [`RTL_IMAGE_MITIGATION_FLAG_RESET`](#rtl_image_mitigation_flag_reset)
- [`RTL_IMAGE_NT_HEADER_EX_FLAG_NO_RANGE_CHECK`](#rtl_image_nt_header_ex_flag_no_range_check)
- [`RTL_MAX_DRIVE_LETTERS`](#rtl_max_drive_letters)
- [`RTL_QUERY_PROCESS_BACKTRACES`](#rtl_query_process_backtraces)
- [`RTL_QUERY_PROCESS_CS_OWNER`](#rtl_query_process_cs_owner)
- [`RTL_QUERY_PROCESS_HEAP_ENTRIES`](#rtl_query_process_heap_entries)
- [`RTL_QUERY_PROCESS_HEAP_ENTRIES_EX`](#rtl_query_process_heap_entries_ex)
- [`RTL_QUERY_PROCESS_HEAP_SUMMARY`](#rtl_query_process_heap_summary)
- [`RTL_QUERY_PROCESS_HEAP_TAGS`](#rtl_query_process_heap_tags)
- [`RTL_QUERY_PROCESS_LOCKS`](#rtl_query_process_locks)
- [`RTL_QUERY_PROCESS_MODULES`](#rtl_query_process_modules)
- [`RTL_QUERY_PROCESS_MODULES32`](#rtl_query_process_modules32)
- [`RTL_QUERY_PROCESS_MODULESEX`](#rtl_query_process_modulesex)
- [`RTL_QUERY_PROCESS_NONINVASIVE`](#rtl_query_process_noninvasive)
- [`RTL_QUERY_PROCESS_VERIFIER_OPTIONS`](#rtl_query_process_verifier_options)
- [`RTL_QUERY_REGISTRY_DELETE`](#rtl_query_registry_delete)
- [`RTL_QUERY_REGISTRY_DIRECT`](#rtl_query_registry_direct)
- [`RTL_QUERY_REGISTRY_NOEXPAND`](#rtl_query_registry_noexpand)
- [`RTL_QUERY_REGISTRY_NOVALUE`](#rtl_query_registry_novalue)
- [`RTL_QUERY_REGISTRY_REQUIRED`](#rtl_query_registry_required)
- [`RTL_QUERY_REGISTRY_SUBKEY`](#rtl_query_registry_subkey)
- [`RTL_QUERY_REGISTRY_TOPKEY`](#rtl_query_registry_topkey)
- [`RTL_REGISTRY_ABSOLUTE`](#rtl_registry_absolute)
- [`RTL_REGISTRY_CONTROL`](#rtl_registry_control)
- [`RTL_REGISTRY_DEVICEMAP`](#rtl_registry_devicemap)
- [`RTL_REGISTRY_HANDLE`](#rtl_registry_handle)
- [`RTL_REGISTRY_MAXIMUM`](#rtl_registry_maximum)
- [`RTL_REGISTRY_OPTIONAL`](#rtl_registry_optional)
- [`RTL_REGISTRY_SERVICES`](#rtl_registry_services)
- [`RTL_REGISTRY_USER`](#rtl_registry_user)
- [`RTL_REGISTRY_WINDOWS_NT`](#rtl_registry_windows_nt)
- [`RTL_RESOURCE_FLAG_LONG_TERM`](#rtl_resource_flag_long_term)
- [`RTL_STACK_WALKING_MODE_FRAMES_TO_SKIP_SHIFT`](#rtl_stack_walking_mode_frames_to_skip_shift)
- [`RTL_UNLOAD_EVENT_TRACE_NUMBER`](#rtl_unload_event_trace_number)
- [`RTL_USER_PROC_APP_MANIFEST_PRESENT`](#rtl_user_proc_app_manifest_present)
- [`RTL_USER_PROC_CASE_SENSITIVE`](#rtl_user_proc_case_sensitive)
- [`RTL_USER_PROC_CURDIR_CLOSE`](#rtl_user_proc_curdir_close)
- [`RTL_USER_PROC_CURDIR_INHERIT`](#rtl_user_proc_curdir_inherit)
- [`RTL_USER_PROC_DISABLE_HEAP_DECOMMIT`](#rtl_user_proc_disable_heap_decommit)
- [`RTL_USER_PROC_DLL_REDIRECTION_LOCAL`](#rtl_user_proc_dll_redirection_local)
- [`RTL_USER_PROC_IMAGE_KEY_MISSING`](#rtl_user_proc_image_key_missing)
- [`RTL_USER_PROC_OPTIN_PROCESS`](#rtl_user_proc_optin_process)
- [`RTL_USER_PROC_PARAMS_NORMALIZED`](#rtl_user_proc_params_normalized)
- [`RTL_USER_PROC_PROFILE_KERNEL`](#rtl_user_proc_profile_kernel)
- [`RTL_USER_PROC_PROFILE_SERVER`](#rtl_user_proc_profile_server)
- [`RTL_USER_PROC_PROFILE_USER`](#rtl_user_proc_profile_user)
- [`RTL_USER_PROC_RESERVE_16MB`](#rtl_user_proc_reserve_16mb)
- [`RTL_USER_PROC_RESERVE_1MB`](#rtl_user_proc_reserve_1mb)
- [`RTL_WALK_USER_MODE_STACK`](#rtl_walk_user_mode_stack)
- [`RTL_WALK_VALID_FLAGS`](#rtl_walk_valid_flags)
- [`RtlBsdItemAabEnabled`](#rtlbsditemaabenabled)
- [`RtlBsdItemAabTimeout`](#rtlbsditemaabtimeout)
- [`RtlBsdItemBootAttemptCount`](#rtlbsditembootattemptcount)
- [`RtlBsdItemBootCheckpoint`](#rtlbsditembootcheckpoint)
- [`RtlBsdItemBootGood`](#rtlbsditembootgood)
- [`RtlBsdItemBootId`](#rtlbsditembootid)
- [`RtlBsdItemBootShutdown`](#rtlbsditembootshutdown)
- [`RtlBsdItemChecksum`](#rtlbsditemchecksum)
- [`RtlBsdItemErrorInfo`](#rtlbsditemerrorinfo)
- [`RtlBsdItemMax`](#rtlbsditemmax)
- [`RtlBsdItemPowerButtonPressInfo`](#rtlbsditempowerbuttonpressinfo)
- [`RtlBsdItemProductType`](#rtlbsditemproducttype)
- [`RtlBsdItemReportedAbnormalShutdownBootId`](#rtlbsditemreportedabnormalshutdownbootid)
- [`RtlBsdItemShutdownBootId`](#rtlbsditemshutdownbootid)
- [`RtlBsdItemVersionNumber`](#rtlbsditemversionnumber)
- [`RtlBsdPowerTransition`](#rtlbsdpowertransition)
- [`RtlBsdSleepInProgress`](#rtlbsdsleepinprogress)
- [`RtlMitigationOptionStateNotConfigured`](#rtlmitigationoptionstatenotconfigured)
- [`RtlMitigationOptionStateOff`](#rtlmitigationoptionstateoff)
- [`RtlMitigationOptionStateOn`](#rtlmitigationoptionstateon)
- [`RtlNtdllName`](#rtlntdllname) - "ntdll.dll"
- [`RtlPathTypeDriveAbsolute`](#rtlpathtypedriveabsolute)
- [`RtlPathTypeDriveRelative`](#rtlpathtypedriverelative)
- [`RtlPathTypeLocalDevice`](#rtlpathtypelocaldevice)
- [`RtlPathTypeRelative`](#rtlpathtyperelative)
- [`RtlPathTypeRootLocalDevice`](#rtlpathtyperootlocaldevice)
- [`RtlPathTypeRooted`](#rtlpathtyperooted)
- [`RtlPathTypeUncAbsolute`](#rtlpathtypeuncabsolute)
- [`RtlPathTypeUnknown`](#rtlpathtypeunknown)
- [`TableEmptyTree`](#tableemptytree)
- [`TableFoundNode`](#tablefoundnode)
- [`TableInsertAsLeft`](#tableinsertasleft)
- [`TableInsertAsRight`](#tableinsertasright)

**Type Aliases**

- [`APPCONTAINER_SID_TYPE`](#appcontainer_sid_type)
- [`FUNCTION_TABLE_TYPE`](#function_table_type)
- [`HEAP_COMPATIBILITY_MODE`](#heap_compatibility_mode)
- [`IMAGE_MITIGATION_POLICY`](#image_mitigation_policy)
- [`PAPPCONTAINER_SID_TYPE`](#pappcontainer_sid_type)
- [`PCOMPRESSED_DATA_INFO`](#pcompressed_data_info)
- [`PCONTEXT_CHUNK`](#pcontext_chunk)
- [`PCONTEXT_EX`](#pcontext_ex)
- [`PCURDIR`](#pcurdir)
- [`PDYNAMIC_FUNCTION_TABLE`](#pdynamic_function_table)
- [`PGENERATE_NAME_CONTEXT`](#pgenerate_name_context)
- [`PHEAP_DEBUGGING_INFORMATION`](#pheap_debugging_information)
- [`PHEAP_EXTENDED_INFORMATION`](#pheap_extended_information)
- [`PHEAP_INFORMATION`](#pheap_information)
- [`PPARSE_MESSAGE_CONTEXT`](#pparse_message_context)
- [`PPREFIX_TABLE`](#pprefix_table)
- [`PPREFIX_TABLE_ENTRY`](#pprefix_table_entry)
- [`PPROCESS_HEAP_INFORMATION`](#pprocess_heap_information)
- [`PPS_PKG_CLAIM`](#pps_pkg_claim)
- [`PRTLP_CURDIR_REF`](#prtlp_curdir_ref)
- [`PRTLP_PROCESS_REFLECTION_REFLECTION_INFORMATION`](#prtlp_process_reflection_reflection_information)
- [`PRTLP_UNHANDLED_EXCEPTION_FILTER`](#prtlp_unhandled_exception_filter)
- [`PRTL_AVL_ALLOCATE_ROUTINE`](#prtl_avl_allocate_routine)
- [`PRTL_AVL_COMPARE_ROUTINE`](#prtl_avl_compare_routine)
- [`PRTL_AVL_FREE_ROUTINE`](#prtl_avl_free_routine)
- [`PRTL_AVL_MATCH_FUNCTION`](#prtl_avl_match_function)
- [`PRTL_AVL_TABLE`](#prtl_avl_table)
- [`PRTL_BALANCED_LINKS`](#prtl_balanced_links)
- [`PRTL_BITMAP`](#prtl_bitmap)
- [`PRTL_BITMAP_EX`](#prtl_bitmap_ex)
- [`PRTL_BITMAP_RUN`](#prtl_bitmap_run)
- [`PRTL_BSD_ITEM`](#prtl_bsd_item)
- [`PRTL_DEBUG_INFORMATION`](#prtl_debug_information)
- [`PRTL_DRIVE_LETTER_CURDIR`](#prtl_drive_letter_curdir)
- [`PRTL_DYNAMIC_HASH_TABLE`](#prtl_dynamic_hash_table)
- [`PRTL_DYNAMIC_HASH_TABLE_CONTEXT`](#prtl_dynamic_hash_table_context)
- [`PRTL_DYNAMIC_HASH_TABLE_ENTRY`](#prtl_dynamic_hash_table_entry)
- [`PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR`](#prtl_dynamic_hash_table_enumerator)
- [`PRTL_ELEVATION_FLAGS`](#prtl_elevation_flags)
- [`PRTL_ENUM_HEAPS_ROUTINE`](#prtl_enum_heaps_routine)
- [`PRTL_EXIT_POOL_THREAD`](#prtl_exit_pool_thread)
- [`PRTL_GENERIC_ALLOCATE_ROUTINE`](#prtl_generic_allocate_routine)
- [`PRTL_GENERIC_COMPARE_ROUTINE`](#prtl_generic_compare_routine)
- [`PRTL_GENERIC_FREE_ROUTINE`](#prtl_generic_free_routine)
- [`PRTL_GENERIC_TABLE`](#prtl_generic_table)
- [`PRTL_HANDLE_TABLE`](#prtl_handle_table)
- [`PRTL_HANDLE_TABLE_ENTRY`](#prtl_handle_table_entry)
- [`PRTL_HEAP_COMMIT_ROUTINE`](#prtl_heap_commit_routine)
- [`PRTL_HEAP_ENTRY`](#prtl_heap_entry)
- [`PRTL_HEAP_INFORMATION`](#prtl_heap_information)
- [`PRTL_HEAP_LEAK_ENUMERATION_ROUTINE`](#prtl_heap_leak_enumeration_routine)
- [`PRTL_HEAP_PARAMETERS`](#prtl_heap_parameters)
- [`PRTL_HEAP_TAG`](#prtl_heap_tag)
- [`PRTL_HEAP_TAG_INFO`](#prtl_heap_tag_info)
- [`PRTL_HEAP_USAGE`](#prtl_heap_usage)
- [`PRTL_HEAP_USAGE_ENTRY`](#prtl_heap_usage_entry)
- [`PRTL_HEAP_WALK_ENTRY`](#prtl_heap_walk_entry)
- [`PRTL_IMAGE_MITIGATION_ASLR_POLICY`](#prtl_image_mitigation_aslr_policy)
- [`PRTL_IMAGE_MITIGATION_BINARY_SIGNATURE_POLICY`](#prtl_image_mitigation_binary_signature_policy)
- [`PRTL_IMAGE_MITIGATION_CHILD_PROCESS_POLICY`](#prtl_image_mitigation_child_process_policy)
- [`PRTL_IMAGE_MITIGATION_CONTROL_FLOW_GUARD_POLICY`](#prtl_image_mitigation_control_flow_guard_policy)
- [`PRTL_IMAGE_MITIGATION_DEP_POLICY`](#prtl_image_mitigation_dep_policy)
- [`PRTL_IMAGE_MITIGATION_DYNAMIC_CODE_POLICY`](#prtl_image_mitigation_dynamic_code_policy)
- [`PRTL_IMAGE_MITIGATION_EXTENSION_POINT_DISABLE_POLICY`](#prtl_image_mitigation_extension_point_disable_policy)
- [`PRTL_IMAGE_MITIGATION_FONT_DISABLE_POLICY`](#prtl_image_mitigation_font_disable_policy)
- [`PRTL_IMAGE_MITIGATION_HEAP_POLICY`](#prtl_image_mitigation_heap_policy)
- [`PRTL_IMAGE_MITIGATION_IMAGE_LOAD_POLICY`](#prtl_image_mitigation_image_load_policy)
- [`PRTL_IMAGE_MITIGATION_PAYLOAD_RESTRICTION_POLICY`](#prtl_image_mitigation_payload_restriction_policy)
- [`PRTL_IMAGE_MITIGATION_POLICY`](#prtl_image_mitigation_policy)
- [`PRTL_IMAGE_MITIGATION_SEHOP_POLICY`](#prtl_image_mitigation_sehop_policy)
- [`PRTL_IMAGE_MITIGATION_STRICT_HANDLE_CHECK_POLICY`](#prtl_image_mitigation_strict_handle_check_policy)
- [`PRTL_IMAGE_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`](#prtl_image_mitigation_system_call_disable_policy)
- [`PRTL_MEMORY_ZONE`](#prtl_memory_zone)
- [`PRTL_MEMORY_ZONE_SEGMENT`](#prtl_memory_zone_segment)
- [`PRTL_PROCESS_HEAPS`](#prtl_process_heaps)
- [`PRTL_PROCESS_VERIFIER_OPTIONS`](#prtl_process_verifier_options)
- [`PRTL_QUERY_REGISTRY_ROUTINE`](#prtl_query_registry_routine)
- [`PRTL_QUERY_REGISTRY_TABLE`](#prtl_query_registry_table)
- [`PRTL_RB_TREE`](#prtl_rb_tree)
- [`PRTL_RELATIVE_NAME_U`](#prtl_relative_name_u)
- [`PRTL_RESOURCE`](#prtl_resource)
- [`PRTL_SECURE_MEMORY_CACHE_CALLBACK`](#prtl_secure_memory_cache_callback)
- [`PRTL_SPLAY_LINKS`](#prtl_splay_links)
- [`PRTL_START_POOL_THREAD`](#prtl_start_pool_thread)
- [`PRTL_TIME_ZONE_INFORMATION`](#prtl_time_zone_information)
- [`PRTL_UNLOAD_EVENT_TRACE`](#prtl_unload_event_trace)
- [`PRTL_UNLOAD_EVENT_TRACE32`](#prtl_unload_event_trace32)
- [`PRTL_USER_PROCESS_INFORMATION`](#prtl_user_process_information)
- [`PRTL_USER_PROCESS_PARAMETERS`](#prtl_user_process_parameters)
- [`PTIME_FIELDS`](#ptime_fields)
- [`PUNICODE_PREFIX_TABLE`](#punicode_prefix_table)
- [`PUNICODE_PREFIX_TABLE_ENTRY`](#punicode_prefix_table_entry)
- [`PUSER_THREAD_START_ROUTINE`](#puser_thread_start_routine)
- [`RTL_BSD_ITEM_TYPE`](#rtl_bsd_item_type)
- [`RTL_GENERIC_COMPARE_RESULTS`](#rtl_generic_compare_results)
- [`RTL_IMAGE_MITIGATION_OPTION_STATE`](#rtl_image_mitigation_option_state)
- [`RTL_NORM_FORM`](#rtl_norm_form)
- [`RTL_PATH_TYPE`](#rtl_path_type)
- [`STATE_LOCATION_TYPE`](#state_location_type)
- [`TABLE_SEARCH_RESULT`](#table_search_result)

---

## ntapi::ntrtl::APPCONTAINER_SID_TYPE

*Type Alias*: `u32`



## ntapi::ntrtl::AppendTailList

*Function*

```rust
fn AppendTailList(ListHead: & mut winapi::shared::ntdef::LIST_ENTRY, ListToAppend: & mut winapi::shared::ntdef::LIST_ENTRY)
```



## ntapi::ntrtl::CLEAR_PARSE_MESSAGE_CONTEXT_FLAG

*Function*

```rust
fn CLEAR_PARSE_MESSAGE_CONTEXT_FLAG(ctx: & mut PARSE_MESSAGE_CONTEXT, flag: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntrtl::COMPRESSED_DATA_INFO

*Struct*

**Fields:**
- `CompressionFormatAndEngine: winapi::shared::ntdef::USHORT`
- `CompressionUnitShift: winapi::shared::ntdef::UCHAR`
- `ChunkShift: winapi::shared::ntdef::UCHAR`
- `ClusterShift: winapi::shared::ntdef::UCHAR`
- `Reserved: winapi::shared::ntdef::UCHAR`
- `NumberOfChunks: winapi::shared::ntdef::USHORT`
- `CompressedChunkSizes: [winapi::shared::ntdef::ULONG; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> COMPRESSED_DATA_INFO`



## ntapi::ntrtl::CONTEXT_CHUNK

*Struct*

**Fields:**
- `Offset: winapi::shared::ntdef::LONG`
- `Length: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CONTEXT_CHUNK`



## ntapi::ntrtl::CONTEXT_EX

*Struct*

**Fields:**
- `All: CONTEXT_CHUNK`
- `Legacy: CONTEXT_CHUNK`
- `XState: CONTEXT_CHUNK`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CONTEXT_EX`



## ntapi::ntrtl::CONTEXT_EX_LENGTH

*Constant*: `usize`



## ntapi::ntrtl::CURDIR

*Struct*

**Fields:**
- `DosPath: winapi::shared::ntdef::UNICODE_STRING`
- `Handle: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CURDIR`



## ntapi::ntrtl::ChildAppContainerSidType

*Constant*: `APPCONTAINER_SID_TYPE`



## ntapi::ntrtl::DOS_MAX_COMPONENT_LENGTH

*Constant*: `u32`



## ntapi::ntrtl::DOS_MAX_PATH_LENGTH

*Constant*: `u32`



## ntapi::ntrtl::DYNAMIC_FUNCTION_TABLE

*Struct*

**Fields:**
- `ListEntry: winapi::shared::ntdef::LIST_ENTRY`
- `FunctionTable: winapi::um::winnt::PRUNTIME_FUNCTION`
- `TimeStamp: winapi::shared::ntdef::LARGE_INTEGER`
- `MinimumAddress: winapi::shared::basetsd::ULONG64`
- `MaximumAddress: winapi::shared::basetsd::ULONG64`
- `BaseAddress: winapi::shared::basetsd::ULONG64`
- `Callback: winapi::um::winnt::PGET_RUNTIME_FUNCTION_CALLBACK`
- `Context: winapi::shared::ntdef::PVOID`
- `OutOfProcessCallbackDll: winapi::shared::ntdef::PWSTR`
- `Type: FUNCTION_TABLE_TYPE`
- `EntryCount: winapi::shared::ntdef::ULONG`
- `TreeNode: winapi::shared::ntdef::RTL_BALANCED_NODE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DYNAMIC_FUNCTION_TABLE`



## ntapi::ntrtl::DisallowUnassigned

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::FUNCTION_TABLE_TYPE

*Type Alias*: `u32`



## ntapi::ntrtl::GENERATE_NAME_CONTEXT

*Struct*

**Fields:**
- `Checksum: winapi::shared::ntdef::USHORT`
- `CheckSumInserted: winapi::shared::ntdef::BOOLEAN`
- `NameLength: winapi::shared::ntdef::UCHAR`
- `NameBuffer: [winapi::shared::ntdef::WCHAR; 8]`
- `ExtensionLength: winapi::shared::ntdef::ULONG`
- `ExtensionBuffer: [winapi::shared::ntdef::WCHAR; 4]`
- `LastIndexValue: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GENERATE_NAME_CONTEXT`



## ntapi::ntrtl::GenericEqual

*Constant*: `RTL_GENERIC_COMPARE_RESULTS`



## ntapi::ntrtl::GenericGreaterThan

*Constant*: `RTL_GENERIC_COMPARE_RESULTS`



## ntapi::ntrtl::GenericLessThan

*Constant*: `RTL_GENERIC_COMPARE_RESULTS`



## ntapi::ntrtl::HASH_ENTRY_KEY

*Function*

```rust
fn HASH_ENTRY_KEY(x: &RTL_DYNAMIC_HASH_TABLE_ENTRY) -> winapi::shared::basetsd::ULONG_PTR
```



## ntapi::ntrtl::HASH_STRING_ALGORITHM_DEFAULT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HASH_STRING_ALGORITHM_INVALID

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HASH_STRING_ALGORITHM_X65599

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_0

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_1

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_2

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_3

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_4

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_5

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_6

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_7

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_8

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_CLASS_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_COMPATIBILITY_LAL

*Constant*: `HEAP_COMPATIBILITY_MODE`



## ntapi::ntrtl::HEAP_COMPATIBILITY_LFH

*Constant*: `HEAP_COMPATIBILITY_MODE`



## ntapi::ntrtl::HEAP_COMPATIBILITY_MODE

*Type Alias*: `u32`



## ntapi::ntrtl::HEAP_COMPATIBILITY_STANDARD

*Constant*: `HEAP_COMPATIBILITY_MODE`



## ntapi::ntrtl::HEAP_DEBUGGING_INFORMATION

*Struct*

**Fields:**
- `InterceptorFunction: winapi::shared::ntdef::PVOID`
- `InterceptorValue: winapi::shared::ntdef::USHORT`
- `ExtendedOptions: winapi::shared::ntdef::ULONG`
- `StackTraceDepth: winapi::shared::ntdef::ULONG`
- `MinTotalBlockSize: winapi::shared::basetsd::SIZE_T`
- `MaxTotalBlockSize: winapi::shared::basetsd::SIZE_T`
- `HeapLeakEnumerationRoutine: PRTL_HEAP_LEAK_ENUMERATION_ROUTINE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> HEAP_DEBUGGING_INFORMATION`



## ntapi::ntrtl::HEAP_EXTENDED_INFORMATION

*Struct*

**Fields:**
- `Process: winapi::shared::ntdef::HANDLE`
- `Heap: winapi::shared::basetsd::ULONG_PTR`
- `Level: winapi::shared::ntdef::ULONG`
- `CallbackRoutine: winapi::shared::ntdef::PVOID`
- `CallbackContext: winapi::shared::ntdef::PVOID`
- `u: HEAP_EXTENDED_INFORMATION_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> HEAP_EXTENDED_INFORMATION`



## ntapi::ntrtl::HEAP_EXTENDED_INFORMATION_u

*Union*

**Fields:**
- `ProcessHeapInformation: PROCESS_HEAP_INFORMATION`
- `HeapInformation: HEAP_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> HEAP_EXTENDED_INFORMATION_u`



## ntapi::ntrtl::HEAP_INFORMATION

*Struct*

**Fields:**
- `Address: winapi::shared::basetsd::ULONG_PTR`
- `Mode: winapi::shared::ntdef::ULONG`
- `ReserveSize: winapi::shared::basetsd::ULONG_PTR`
- `CommitSize: winapi::shared::basetsd::ULONG_PTR`
- `FirstRegionInformationOffset: winapi::shared::basetsd::ULONG_PTR`
- `NextHeapInformationOffset: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> HEAP_INFORMATION`



## ntapi::ntrtl::HEAP_SETTABLE_USER_FLAG1

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_SETTABLE_USER_FLAG2

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_SETTABLE_USER_FLAG3

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_SETTABLE_USER_FLAGS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_SETTABLE_USER_VALUE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_USAGE_ALLOCATED_BLOCKS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HEAP_USAGE_FREE_BUFFER

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::HeapDetailedFailureInformation

*Constant*: `u32`



## ntapi::ntrtl::HeapSetDebuggingInformation

*Constant*: `u32`



## ntapi::ntrtl::IMAGE_MITIGATION_POLICY

*Type Alias*: `u32`



## ntapi::ntrtl::INIT_PARSE_MESSAGE_CONTEXT

*Function*

```rust
fn INIT_PARSE_MESSAGE_CONTEXT(ctx: & mut PARSE_MESSAGE_CONTEXT)
```



## ntapi::ntrtl::ImageAslrPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageChildProcessPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageControlFlowGuardPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageDepPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageDynamicCodePolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageExtensionPointDisablePolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageFontDisablePolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageHeapPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageImageLoadPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageMitigationOptionsMask

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImagePayloadRestrictionPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageSehopPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageSignaturePolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageStrictHandleCheckPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::ImageSystemCallDisablePolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::InitializeListHead

*Function*

```rust
fn InitializeListHead(ListHead: & mut winapi::shared::ntdef::LIST_ENTRY)
```



## ntapi::ntrtl::InsertHeadList

*Function*

```rust
fn InsertHeadList(ListHead: & mut winapi::shared::ntdef::LIST_ENTRY, Entry: & mut winapi::shared::ntdef::LIST_ENTRY)
```



## ntapi::ntrtl::InsertTailList

*Function*

```rust
fn InsertTailList(ListHead: & mut winapi::shared::ntdef::LIST_ENTRY, Entry: & mut winapi::shared::ntdef::LIST_ENTRY)
```



## ntapi::ntrtl::InvalidAppContainerSidType

*Constant*: `APPCONTAINER_SID_TYPE`



## ntapi::ntrtl::IsListEmpty

*Function*

```rust
fn IsListEmpty(ListHead: &winapi::shared::ntdef::LIST_ENTRY) -> bool
```



## ntapi::ntrtl::LdrInitializeThunk

*Function*

```rust
fn LdrInitializeThunk(ContextRecord: PCONTEXT, Parameter: PVOID)
```



## ntapi::ntrtl::LocationTypeFileSystem

*Constant*: `STATE_LOCATION_TYPE`



## ntapi::ntrtl::LocationTypeMaximum

*Constant*: `STATE_LOCATION_TYPE`



## ntapi::ntrtl::LocationTypeRegistry

*Constant*: `STATE_LOCATION_TYPE`



## ntapi::ntrtl::MAX_UNICODE_STACK_BUFFER_LENGTH

*Constant*: `usize`



## ntapi::ntrtl::MaxAppContainerSidType

*Constant*: `APPCONTAINER_SID_TYPE`



## ntapi::ntrtl::MaxImageMitigationPolicy

*Constant*: `IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::NormC

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormCDisallowUnassigned

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormD

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormDDisallowUnassigned

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormIdna

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormIdnaDisallowUnassigned

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormKC

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormKCDisallowUnassigned

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormKD

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormKDDisallowUnassigned

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NormOther

*Constant*: `RTL_NORM_FORM`



## ntapi::ntrtl::NotAppContainerSidType

*Constant*: `APPCONTAINER_SID_TYPE`



## ntapi::ntrtl::PAPPCONTAINER_SID_TYPE

*Type Alias*: `*mut APPCONTAINER_SID_TYPE`



## ntapi::ntrtl::PARSE_MESSAGE_CONTEXT

*Struct*

**Fields:**
- `fFlags: winapi::shared::ntdef::ULONG`
- `cwSavColumn: winapi::shared::ntdef::ULONG`
- `iwSrc: winapi::shared::basetsd::SIZE_T`
- `iwDst: winapi::shared::basetsd::SIZE_T`
- `iwDstSpace: winapi::shared::basetsd::SIZE_T`
- `lpvArgStart: winapi::vc::vadefs::va_list`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PARSE_MESSAGE_CONTEXT`



## ntapi::ntrtl::PCOMPRESSED_DATA_INFO

*Type Alias*: `*mut COMPRESSED_DATA_INFO`



## ntapi::ntrtl::PCONTEXT_CHUNK

*Type Alias*: `*mut CONTEXT_CHUNK`



## ntapi::ntrtl::PCONTEXT_EX

*Type Alias*: `*mut CONTEXT_EX`



## ntapi::ntrtl::PCURDIR

*Type Alias*: `*mut CURDIR`



## ntapi::ntrtl::PDYNAMIC_FUNCTION_TABLE

*Type Alias*: `*mut DYNAMIC_FUNCTION_TABLE`



## ntapi::ntrtl::PGENERATE_NAME_CONTEXT

*Type Alias*: `*mut GENERATE_NAME_CONTEXT`



## ntapi::ntrtl::PHEAP_DEBUGGING_INFORMATION

*Type Alias*: `*mut HEAP_DEBUGGING_INFORMATION`



## ntapi::ntrtl::PHEAP_EXTENDED_INFORMATION

*Type Alias*: `*mut HEAP_EXTENDED_INFORMATION`



## ntapi::ntrtl::PHEAP_INFORMATION

*Type Alias*: `*mut HEAP_INFORMATION`



## ntapi::ntrtl::PPARSE_MESSAGE_CONTEXT

*Type Alias*: `*mut PARSE_MESSAGE_CONTEXT`



## ntapi::ntrtl::PPREFIX_TABLE

*Type Alias*: `*mut PREFIX_TABLE`



## ntapi::ntrtl::PPREFIX_TABLE_ENTRY

*Type Alias*: `*mut PREFIX_TABLE_ENTRY`



## ntapi::ntrtl::PPROCESS_HEAP_INFORMATION

*Type Alias*: `*mut PROCESS_HEAP_INFORMATION`



## ntapi::ntrtl::PPS_PKG_CLAIM

*Type Alias*: `*mut PS_PKG_CLAIM`



## ntapi::ntrtl::PREFIX_TABLE

*Struct*

**Fields:**
- `NodeTypeCode: winapi::shared::ntdef::CSHORT`
- `NameLength: winapi::shared::ntdef::CSHORT`
- `NextPrefixTree: PPREFIX_TABLE_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PREFIX_TABLE`



## ntapi::ntrtl::PREFIX_TABLE_ENTRY

*Struct*

**Fields:**
- `NodeTypeCode: winapi::shared::ntdef::CSHORT`
- `NameLength: winapi::shared::ntdef::CSHORT`
- `NextPrefixTree: *mut PREFIX_TABLE_ENTRY`
- `Links: RTL_SPLAY_LINKS`
- `Prefix: winapi::shared::ntdef::PSTRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PREFIX_TABLE_ENTRY`



## ntapi::ntrtl::PROCESS_HEAP_INFORMATION

*Struct*

**Fields:**
- `ReserveSize: winapi::shared::basetsd::ULONG_PTR`
- `CommitSize: winapi::shared::basetsd::ULONG_PTR`
- `NumberOfHeaps: winapi::shared::ntdef::ULONG`
- `FirstHeapInformationOffset: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESS_HEAP_INFORMATION`



## ntapi::ntrtl::PRTLP_CURDIR_REF

*Type Alias*: `*mut RTLP_CURDIR_REF`



## ntapi::ntrtl::PRTLP_PROCESS_REFLECTION_REFLECTION_INFORMATION

*Type Alias*: `*mut RTLP_PROCESS_REFLECTION_REFLECTION_INFORMATION`



## ntapi::ntrtl::PRTLP_UNHANDLED_EXCEPTION_FILTER

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_AVL_ALLOCATE_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_AVL_COMPARE_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_AVL_FREE_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_AVL_MATCH_FUNCTION

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_AVL_TABLE

*Type Alias*: `*mut RTL_AVL_TABLE`



## ntapi::ntrtl::PRTL_BALANCED_LINKS

*Type Alias*: `*mut RTL_BALANCED_LINKS`



## ntapi::ntrtl::PRTL_BITMAP

*Type Alias*: `*mut RTL_BITMAP`



## ntapi::ntrtl::PRTL_BITMAP_EX

*Type Alias*: `*mut RTL_BITMAP_EX`



## ntapi::ntrtl::PRTL_BITMAP_RUN

*Type Alias*: `*mut RTL_BITMAP_RUN`



## ntapi::ntrtl::PRTL_BSD_ITEM

*Type Alias*: `*mut RTL_BSD_ITEM`



## ntapi::ntrtl::PRTL_DEBUG_INFORMATION

*Type Alias*: `*mut RTL_DEBUG_INFORMATION`



## ntapi::ntrtl::PRTL_DRIVE_LETTER_CURDIR

*Type Alias*: `*mut RTL_DRIVE_LETTER_CURDIR`



## ntapi::ntrtl::PRTL_DYNAMIC_HASH_TABLE

*Type Alias*: `*mut RTL_DYNAMIC_HASH_TABLE`



## ntapi::ntrtl::PRTL_DYNAMIC_HASH_TABLE_CONTEXT

*Type Alias*: `*mut RTL_DYNAMIC_HASH_TABLE_CONTEXT`



## ntapi::ntrtl::PRTL_DYNAMIC_HASH_TABLE_ENTRY

*Type Alias*: `*mut RTL_DYNAMIC_HASH_TABLE_ENTRY`



## ntapi::ntrtl::PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR

*Type Alias*: `*mut RTL_DYNAMIC_HASH_TABLE_ENUMERATOR`



## ntapi::ntrtl::PRTL_ELEVATION_FLAGS

*Type Alias*: `*mut RTL_ELEVATION_FLAGS`



## ntapi::ntrtl::PRTL_ENUM_HEAPS_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_EXIT_POOL_THREAD

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_GENERIC_ALLOCATE_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_GENERIC_COMPARE_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_GENERIC_FREE_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_GENERIC_TABLE

*Type Alias*: `*mut RTL_GENERIC_TABLE`



## ntapi::ntrtl::PRTL_HANDLE_TABLE

*Type Alias*: `*mut RTL_HANDLE_TABLE`



## ntapi::ntrtl::PRTL_HANDLE_TABLE_ENTRY

*Type Alias*: `*mut RTL_HANDLE_TABLE_ENTRY`



## ntapi::ntrtl::PRTL_HEAP_COMMIT_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_HEAP_ENTRY

*Type Alias*: `*mut RTL_HEAP_ENTRY`



## ntapi::ntrtl::PRTL_HEAP_INFORMATION

*Type Alias*: `*mut RTL_HEAP_INFORMATION`



## ntapi::ntrtl::PRTL_HEAP_LEAK_ENUMERATION_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_HEAP_PARAMETERS

*Type Alias*: `*mut RTL_HEAP_PARAMETERS`



## ntapi::ntrtl::PRTL_HEAP_TAG

*Type Alias*: `*mut RTL_HEAP_TAG`



## ntapi::ntrtl::PRTL_HEAP_TAG_INFO

*Type Alias*: `*mut RTL_HEAP_TAG_INFO`



## ntapi::ntrtl::PRTL_HEAP_USAGE

*Type Alias*: `*mut RTL_HEAP_USAGE`



## ntapi::ntrtl::PRTL_HEAP_USAGE_ENTRY

*Type Alias*: `*mut RTL_HEAP_USAGE_ENTRY`



## ntapi::ntrtl::PRTL_HEAP_WALK_ENTRY

*Type Alias*: `*mut RTL_HEAP_WALK_ENTRY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_ASLR_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_ASLR_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_BINARY_SIGNATURE_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_BINARY_SIGNATURE_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_CHILD_PROCESS_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_CHILD_PROCESS_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_CONTROL_FLOW_GUARD_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_CONTROL_FLOW_GUARD_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_DEP_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_DEP_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_DYNAMIC_CODE_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_DYNAMIC_CODE_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_EXTENSION_POINT_DISABLE_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_EXTENSION_POINT_DISABLE_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_FONT_DISABLE_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_FONT_DISABLE_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_HEAP_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_HEAP_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_IMAGE_LOAD_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_IMAGE_LOAD_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_PAYLOAD_RESTRICTION_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_PAYLOAD_RESTRICTION_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_SEHOP_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_SEHOP_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_STRICT_HANDLE_CHECK_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_STRICT_HANDLE_CHECK_POLICY`



## ntapi::ntrtl::PRTL_IMAGE_MITIGATION_SYSTEM_CALL_DISABLE_POLICY

*Type Alias*: `*mut RTL_IMAGE_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`



## ntapi::ntrtl::PRTL_MEMORY_ZONE

*Type Alias*: `*mut RTL_MEMORY_ZONE`



## ntapi::ntrtl::PRTL_MEMORY_ZONE_SEGMENT

*Type Alias*: `*mut RTL_MEMORY_ZONE_SEGMENT`



## ntapi::ntrtl::PRTL_PROCESS_HEAPS

*Type Alias*: `*mut RTL_PROCESS_HEAPS`



## ntapi::ntrtl::PRTL_PROCESS_VERIFIER_OPTIONS

*Type Alias*: `*mut RTL_PROCESS_VERIFIER_OPTIONS`



## ntapi::ntrtl::PRTL_QUERY_REGISTRY_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_QUERY_REGISTRY_TABLE

*Type Alias*: `*mut RTL_QUERY_REGISTRY_TABLE`



## ntapi::ntrtl::PRTL_RB_TREE

*Type Alias*: `*mut RTL_RB_TREE`



## ntapi::ntrtl::PRTL_RELATIVE_NAME_U

*Type Alias*: `*mut RTL_RELATIVE_NAME_U`



## ntapi::ntrtl::PRTL_RESOURCE

*Type Alias*: `*mut RTL_RESOURCE`



## ntapi::ntrtl::PRTL_SECURE_MEMORY_CACHE_CALLBACK

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_SPLAY_LINKS

*Type Alias*: `*mut RTL_SPLAY_LINKS`



## ntapi::ntrtl::PRTL_START_POOL_THREAD

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::PRTL_TIME_ZONE_INFORMATION

*Type Alias*: `*mut RTL_TIME_ZONE_INFORMATION`



## ntapi::ntrtl::PRTL_UNLOAD_EVENT_TRACE

*Type Alias*: `*mut RTL_UNLOAD_EVENT_TRACE`



## ntapi::ntrtl::PRTL_UNLOAD_EVENT_TRACE32

*Type Alias*: `*mut RTL_UNLOAD_EVENT_TRACE32`



## ntapi::ntrtl::PRTL_USER_PROCESS_INFORMATION

*Type Alias*: `*mut RTL_USER_PROCESS_INFORMATION`



## ntapi::ntrtl::PRTL_USER_PROCESS_PARAMETERS

*Type Alias*: `*mut RTL_USER_PROCESS_PARAMETERS`



## ntapi::ntrtl::PS_PKG_CLAIM

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONGLONG`
- `Origin: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PS_PKG_CLAIM`



## ntapi::ntrtl::PTIME_FIELDS

*Type Alias*: `*mut TIME_FIELDS`



## ntapi::ntrtl::PUNICODE_PREFIX_TABLE

*Type Alias*: `*mut UNICODE_PREFIX_TABLE`



## ntapi::ntrtl::PUNICODE_PREFIX_TABLE_ENTRY

*Type Alias*: `*mut UNICODE_PREFIX_TABLE_ENTRY`



## ntapi::ntrtl::PUSER_THREAD_START_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntrtl::ParentAppContainerSidType

*Constant*: `APPCONTAINER_SID_TYPE`



## ntapi::ntrtl::PfxFindPrefix

*Function*

```rust
fn PfxFindPrefix(PrefixTable: PPREFIX_TABLE, FullName: PSTRING) -> PPREFIX_TABLE_ENTRY
```



## ntapi::ntrtl::PfxInitialize

*Function*

```rust
fn PfxInitialize(PrefixTable: PPREFIX_TABLE)
```



## ntapi::ntrtl::PfxInsertPrefix

*Function*

```rust
fn PfxInsertPrefix(PrefixTable: PPREFIX_TABLE, Prefix: PSTRING, PrefixTableEntry: PPREFIX_TABLE_ENTRY) -> BOOLEAN
```



## ntapi::ntrtl::PfxRemovePrefix

*Function*

```rust
fn PfxRemovePrefix(PrefixTable: PPREFIX_TABLE, PrefixTableEntry: PPREFIX_TABLE_ENTRY)
```



## ntapi::ntrtl::PopEntryList

*Function*

```rust
fn PopEntryList(ListHead: & mut winapi::shared::ntdef::SINGLE_LIST_ENTRY) -> winapi::shared::ntdef::PSINGLE_LIST_ENTRY
```



## ntapi::ntrtl::PushEntryList

*Function*

```rust
fn PushEntryList(ListHead: & mut winapi::shared::ntdef::SINGLE_LIST_ENTRY, Entry: & mut winapi::shared::ntdef::SINGLE_LIST_ENTRY)
```



## ntapi::ntrtl::RF_CALLBACK

*Constant*: `FUNCTION_TABLE_TYPE`



## ntapi::ntrtl::RF_KERNEL_DYNAMIC

*Constant*: `FUNCTION_TABLE_TYPE`



## ntapi::ntrtl::RF_SORTED

*Constant*: `FUNCTION_TABLE_TYPE`



## ntapi::ntrtl::RF_UNSORTED

*Constant*: `FUNCTION_TABLE_TYPE`



## ntapi::ntrtl::RTLP_CURDIR_REF

*Struct*

**Fields:**
- `ReferenceCount: winapi::shared::ntdef::LONG`
- `DirectoryHandle: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTLP_CURDIR_REF`



## ntapi::ntrtl::RTLP_PROCESS_REFLECTION_REFLECTION_INFORMATION

*Struct*

**Fields:**
- `ReflectionProcessHandle: winapi::shared::ntdef::HANDLE`
- `ReflectionThreadHandle: winapi::shared::ntdef::HANDLE`
- `ReflectionClientId: crate::ntapi_base::CLIENT_ID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTLP_PROCESS_REFLECTION_REFLECTION_INFORMATION`



## ntapi::ntrtl::RTL_ACQUIRE_PRIVILEGE_PROCESS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_ACQUIRE_PRIVILEGE_REVERT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_ATOM_INVALID_ATOM

*Constant*: `crate::ntapi_base::RTL_ATOM`



## ntapi::ntrtl::RTL_ATOM_MAXIMUM_INTEGER_ATOM

*Constant*: `crate::ntapi_base::RTL_ATOM`



## ntapi::ntrtl::RTL_ATOM_MAXIMUM_NAME_LENGTH

*Constant*: `u32`



## ntapi::ntrtl::RTL_ATOM_PINNED

*Constant*: `u32`



## ntapi::ntrtl::RTL_ATOM_TABLE_DEFAULT_NUMBER_OF_BUCKETS

*Constant*: `u32`



## ntapi::ntrtl::RTL_AVL_TABLE

*Struct*

**Fields:**
- `BalancedRoot: RTL_BALANCED_LINKS`
- `OrderedPointer: winapi::shared::ntdef::PVOID`
- `WhichOrderedElement: winapi::shared::ntdef::ULONG`
- `NumberGenericTableElements: winapi::shared::ntdef::ULONG`
- `DepthOfTree: winapi::shared::ntdef::ULONG`
- `RestartKey: PRTL_BALANCED_LINKS`
- `DeleteCount: winapi::shared::ntdef::ULONG`
- `CompareRoutine: PRTL_AVL_COMPARE_ROUTINE`
- `AllocateRoutine: PRTL_AVL_ALLOCATE_ROUTINE`
- `FreeRoutine: PRTL_AVL_FREE_ROUTINE`
- `TableContext: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_AVL_TABLE`



## ntapi::ntrtl::RTL_BALANCED_LINKS

*Struct*

**Fields:**
- `Parent: *mut RTL_BALANCED_LINKS`
- `LeftChild: *mut RTL_BALANCED_LINKS`
- `RightChild: *mut RTL_BALANCED_LINKS`
- `Balance: winapi::shared::ntdef::CHAR`
- `Reserved: [winapi::shared::ntdef::UCHAR; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BALANCED_LINKS`



## ntapi::ntrtl::RTL_BARRIER_FLAGS_BLOCK_ONLY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_BARRIER_FLAGS_NO_DELETE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_BARRIER_FLAGS_SPIN_ONLY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_BITMAP

*Struct*

**Fields:**
- `SizeOfBitMap: winapi::shared::ntdef::ULONG`
- `Buffer: winapi::shared::ntdef::PULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BITMAP`



## ntapi::ntrtl::RTL_BITMAP_EX

*Struct*

**Fields:**
- `SizeOfBitMap: winapi::shared::basetsd::ULONG64`
- `Buffer: winapi::shared::basetsd::PULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BITMAP_EX`



## ntapi::ntrtl::RTL_BITMAP_RUN

*Struct*

**Fields:**
- `StartingIndex: winapi::shared::ntdef::ULONG`
- `NumberOfBits: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BITMAP_RUN`



## ntapi::ntrtl::RTL_BSD_ITEM

*Struct*

**Fields:**
- `Type: RTL_BSD_ITEM_TYPE`
- `DataBuffer: winapi::shared::ntdef::PVOID`
- `DataLength: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BSD_ITEM`



## ntapi::ntrtl::RTL_BSD_ITEM_TYPE

*Type Alias*: `u32`



## ntapi::ntrtl::RTL_CLONE_PROCESS_FLAGS_CREATE_SUSPENDED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_CLONE_PROCESS_FLAGS_INHERIT_HANDLES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_CLONE_PROCESS_FLAGS_NO_SYNCHRONIZE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_CREATE_ENVIRONMENT_EMPTY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_CREATE_ENVIRONMENT_TRANSLATE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_CREATE_ENVIRONMENT_TRANSLATE_FROM_OEM

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_DEBUG_INFORMATION

*Struct*

**Fields:**
- `SectionHandleClient: winapi::shared::ntdef::HANDLE`
- `ViewBaseClient: winapi::shared::ntdef::PVOID`
- `ViewBaseTarget: winapi::shared::ntdef::PVOID`
- `ViewBaseDelta: winapi::shared::basetsd::ULONG_PTR`
- `EventPairClient: winapi::shared::ntdef::HANDLE`
- `EventPairTarget: winapi::shared::ntdef::HANDLE`
- `TargetProcessId: winapi::shared::ntdef::HANDLE`
- `TargetThreadHandle: winapi::shared::ntdef::HANDLE`
- `Flags: winapi::shared::ntdef::ULONG`
- `OffsetFree: winapi::shared::basetsd::SIZE_T`
- `CommitSize: winapi::shared::basetsd::SIZE_T`
- `ViewSize: winapi::shared::basetsd::SIZE_T`
- `u: RTL_DEBUG_INFORMATION_u`
- `BackTraces: *mut crate::ntexapi::RTL_PROCESS_BACKTRACES`
- `Heaps: *mut RTL_PROCESS_HEAPS`
- `Locks: *mut crate::ntexapi::RTL_PROCESS_LOCKS`
- `SpecificHeap: winapi::shared::ntdef::PVOID`
- `TargetProcessHandle: winapi::shared::ntdef::HANDLE`
- `VerifierOptions: PRTL_PROCESS_VERIFIER_OPTIONS`
- `ProcessHeap: winapi::shared::ntdef::PVOID`
- `CriticalSectionHandle: winapi::shared::ntdef::HANDLE`
- `CriticalSectionOwnerThread: winapi::shared::ntdef::HANDLE`
- `Reserved: [winapi::shared::ntdef::PVOID; 4]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_DEBUG_INFORMATION`



## ntapi::ntrtl::RTL_DEBUG_INFORMATION_u

*Union*

**Fields:**
- `Modules: *mut crate::ntldr::RTL_PROCESS_MODULES`
- `ModulesEx: *mut crate::ntldr::RTL_PROCESS_MODULE_INFORMATION_EX`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_DEBUG_INFORMATION_u`



## ntapi::ntrtl::RTL_DOS_SEARCH_PATH_FLAG_APPLY_DEFAULT_EXTENSION_WHEN_NOT_RELATIVE_PATH_EVEN_IF_FILE_HAS_EXTENSION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_DOS_SEARCH_PATH_FLAG_APPLY_ISOLATION_REDIRECTION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_DOS_SEARCH_PATH_FLAG_DISALLOW_DOT_RELATIVE_PATH_SEARCH

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_DRIVE_LETTER_CURDIR

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::USHORT`
- `Length: winapi::shared::ntdef::USHORT`
- `TimeStamp: winapi::shared::ntdef::ULONG`
- `DosPath: winapi::shared::ntdef::STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_DRIVE_LETTER_CURDIR`



## ntapi::ntrtl::RTL_DRIVE_LETTER_VALID

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_DUPLICATE_UNICODE_STRING_ALLOCATE_NULL_STRING

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_DUPLICATE_UNICODE_STRING_NULL_TERMINATE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_DYNAMIC_HASH_TABLE

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `Shift: winapi::shared::ntdef::ULONG`
- `TableSize: winapi::shared::ntdef::ULONG`
- `Pivot: winapi::shared::ntdef::ULONG`
- `DivisorMask: winapi::shared::ntdef::ULONG`
- `NumEntries: winapi::shared::ntdef::ULONG`
- `NonEmptyBuckets: winapi::shared::ntdef::ULONG`
- `NumEnumerators: winapi::shared::ntdef::ULONG`
- `Directory: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_DYNAMIC_HASH_TABLE`



## ntapi::ntrtl::RTL_DYNAMIC_HASH_TABLE_CONTEXT

*Struct*

**Fields:**
- `ChainHead: winapi::shared::ntdef::PLIST_ENTRY`
- `PrevLinkage: winapi::shared::ntdef::PLIST_ENTRY`
- `Signature: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_DYNAMIC_HASH_TABLE_CONTEXT`



## ntapi::ntrtl::RTL_DYNAMIC_HASH_TABLE_ENTRY

*Struct*

**Fields:**
- `Linkage: winapi::shared::ntdef::LIST_ENTRY`
- `Signature: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_DYNAMIC_HASH_TABLE_ENTRY`



## ntapi::ntrtl::RTL_DYNAMIC_HASH_TABLE_ENUMERATOR

*Struct*

**Fields:**
- `HashEntry: RTL_DYNAMIC_HASH_TABLE_ENTRY`
- `ChainHead: winapi::shared::ntdef::PLIST_ENTRY`
- `BucketIndex: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_DYNAMIC_HASH_TABLE_ENUMERATOR`



## ntapi::ntrtl::RTL_ELEVATION_FLAGS

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn ElevationEnabled(self: &Self) -> ULONG`
- `fn set_ElevationEnabled(self: & mut Self, val: ULONG)`
- `fn VirtualizationEnabled(self: &Self) -> ULONG`
- `fn set_VirtualizationEnabled(self: & mut Self, val: ULONG)`
- `fn InstallerDetectEnabled(self: &Self) -> ULONG`
- `fn set_InstallerDetectEnabled(self: & mut Self, val: ULONG)`
- `fn ReservedBits(self: &Self) -> ULONG`
- `fn set_ReservedBits(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_ELEVATION_FLAGS`



## ntapi::ntrtl::RTL_ERRORMODE_FAILCRITICALERRORS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_ERRORMODE_NOGPFAULTERRORBOX

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_ERRORMODE_NOOPENFILEERRORBOX

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_FIND_CHAR_IN_UNICODE_STRING_CASE_INSENSITIVE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_FIND_CHAR_IN_UNICODE_STRING_COMPLEMENT_CHAR_SET

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_FIND_CHAR_IN_UNICODE_STRING_START_AT_END

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_GENERIC_COMPARE_RESULTS

*Type Alias*: `u32`



## ntapi::ntrtl::RTL_GENERIC_TABLE

*Struct*

**Fields:**
- `TableRoot: PRTL_SPLAY_LINKS`
- `InsertOrderList: winapi::shared::ntdef::LIST_ENTRY`
- `OrderedPointer: winapi::shared::ntdef::PLIST_ENTRY`
- `WhichOrderedElement: winapi::shared::ntdef::ULONG`
- `NumberGenericTableElements: winapi::shared::ntdef::ULONG`
- `CompareRoutine: PRTL_GENERIC_COMPARE_ROUTINE`
- `AllocateRoutine: PRTL_GENERIC_ALLOCATE_ROUTINE`
- `FreeRoutine: PRTL_GENERIC_FREE_ROUTINE`
- `TableContext: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_GENERIC_TABLE`



## ntapi::ntrtl::RTL_HANDLE_ALLOCATED

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HANDLE_TABLE

*Struct*

**Fields:**
- `MaximumNumberOfHandles: winapi::shared::ntdef::ULONG`
- `SizeOfHandleTableEntry: winapi::shared::ntdef::ULONG`
- `Reserved: [winapi::shared::ntdef::ULONG; 2]`
- `FreeHandles: PRTL_HANDLE_TABLE_ENTRY`
- `CommittedHandles: PRTL_HANDLE_TABLE_ENTRY`
- `UnCommittedHandles: PRTL_HANDLE_TABLE_ENTRY`
- `MaxReservedHandles: PRTL_HANDLE_TABLE_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HANDLE_TABLE`



## ntapi::ntrtl::RTL_HANDLE_TABLE_ENTRY

*Union*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`
- `NextFree: *mut RTL_HANDLE_TABLE_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HANDLE_TABLE_ENTRY`



## ntapi::ntrtl::RTL_HASH_ALLOCATED_HEADER

*Constant*: `u32`



## ntapi::ntrtl::RTL_HASH_RESERVED_SIGNATURE

*Constant*: `u32`



## ntapi::ntrtl::RTL_HEAP_BUSY

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HEAP_ENTRY

*Struct*

**Fields:**
- `Size: winapi::shared::basetsd::SIZE_T`
- `Flags: winapi::shared::ntdef::USHORT`
- `AllocatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `u: RTL_HEAP_ENTRY_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_ENTRY`



## ntapi::ntrtl::RTL_HEAP_ENTRY_u

*Union*

**Fields:**
- `s1: RTL_HEAP_ENTRY_u_s1`
- `s2: RTL_HEAP_ENTRY_u_s2`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_ENTRY_u`



## ntapi::ntrtl::RTL_HEAP_ENTRY_u_s1

*Struct*

**Fields:**
- `Settable: winapi::shared::basetsd::SIZE_T`
- `Tag: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_ENTRY_u_s1`



## ntapi::ntrtl::RTL_HEAP_ENTRY_u_s2

*Struct*

**Fields:**
- `CommittedSize: winapi::shared::basetsd::SIZE_T`
- `FirstBlock: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_ENTRY_u_s2`



## ntapi::ntrtl::RTL_HEAP_INFORMATION

*Struct*

**Fields:**
- `BaseAddress: winapi::shared::ntdef::PVOID`
- `Flags: winapi::shared::ntdef::ULONG`
- `EntryOverhead: winapi::shared::ntdef::USHORT`
- `CreatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `BytesAllocated: winapi::shared::basetsd::SIZE_T`
- `BytesCommitted: winapi::shared::basetsd::SIZE_T`
- `NumberOfTags: winapi::shared::ntdef::ULONG`
- `NumberOfEntries: winapi::shared::ntdef::ULONG`
- `NumberOfPseudoTags: winapi::shared::ntdef::ULONG`
- `PseudoTagGranularity: winapi::shared::ntdef::ULONG`
- `Reserved: [winapi::shared::ntdef::ULONG; 5]`
- `Tags: PRTL_HEAP_TAG`
- `Entries: PRTL_HEAP_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_INFORMATION`



## ntapi::ntrtl::RTL_HEAP_PARAMETERS

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `SegmentReserve: winapi::shared::basetsd::SIZE_T`
- `SegmentCommit: winapi::shared::basetsd::SIZE_T`
- `DeCommitFreeBlockThreshold: winapi::shared::basetsd::SIZE_T`
- `DeCommitTotalFreeThreshold: winapi::shared::basetsd::SIZE_T`
- `MaximumAllocationSize: winapi::shared::basetsd::SIZE_T`
- `VirtualMemoryThreshold: winapi::shared::basetsd::SIZE_T`
- `InitialCommit: winapi::shared::basetsd::SIZE_T`
- `InitialReserve: winapi::shared::basetsd::SIZE_T`
- `CommitRoutine: PRTL_HEAP_COMMIT_ROUTINE`
- `Reserved: [winapi::shared::basetsd::SIZE_T; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_PARAMETERS`



## ntapi::ntrtl::RTL_HEAP_PROTECTED_ENTRY

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HEAP_SEGMENT

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HEAP_SETTABLE_FLAG1

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HEAP_SETTABLE_FLAG2

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HEAP_SETTABLE_FLAG3

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HEAP_SETTABLE_FLAGS

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HEAP_SETTABLE_VALUE

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HEAP_TAG

*Struct*

**Fields:**
- `NumberOfAllocations: winapi::shared::ntdef::ULONG`
- `NumberOfFrees: winapi::shared::ntdef::ULONG`
- `BytesAllocated: winapi::shared::basetsd::SIZE_T`
- `TagIndex: winapi::shared::ntdef::USHORT`
- `CreatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `TagName: [winapi::shared::ntdef::WCHAR; 24]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_TAG`



## ntapi::ntrtl::RTL_HEAP_TAG_INFO

*Struct*

**Fields:**
- `NumberOfAllocations: winapi::shared::ntdef::ULONG`
- `NumberOfFrees: winapi::shared::ntdef::ULONG`
- `BytesAllocated: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_TAG_INFO`



## ntapi::ntrtl::RTL_HEAP_UNCOMMITTED_RANGE

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntrtl::RTL_HEAP_USAGE

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `BytesAllocated: winapi::shared::basetsd::SIZE_T`
- `BytesCommitted: winapi::shared::basetsd::SIZE_T`
- `BytesReserved: winapi::shared::basetsd::SIZE_T`
- `BytesReservedMaximum: winapi::shared::basetsd::SIZE_T`
- `Entries: PRTL_HEAP_USAGE_ENTRY`
- `AddedEntries: PRTL_HEAP_USAGE_ENTRY`
- `RemovedEntries: PRTL_HEAP_USAGE_ENTRY`
- `Reserved: [winapi::shared::basetsd::ULONG_PTR; 8]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_USAGE`



## ntapi::ntrtl::RTL_HEAP_USAGE_ENTRY

*Struct*

**Fields:**
- `Next: *mut RTL_HEAP_USAGE_ENTRY`
- `Address: winapi::shared::ntdef::PVOID`
- `Size: winapi::shared::basetsd::SIZE_T`
- `AllocatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `TagIndex: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_USAGE_ENTRY`



## ntapi::ntrtl::RTL_HEAP_WALK_ENTRY

*Struct*

**Fields:**
- `DataAddress: winapi::shared::ntdef::PVOID`
- `DataSize: winapi::shared::basetsd::SIZE_T`
- `OverheadBytes: winapi::shared::ntdef::UCHAR`
- `SegmentIndex: winapi::shared::ntdef::UCHAR`
- `Flags: winapi::shared::ntdef::USHORT`
- `u: RTL_HEAP_WALK_ENTRY_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_WALK_ENTRY`



## ntapi::ntrtl::RTL_HEAP_WALK_ENTRY_u

*Union*

**Fields:**
- `Block: RTL_HEAP_WALK_ENTRY_u_Block`
- `Segment: RTL_HEAP_WALK_ENTRY_u_Segment`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_WALK_ENTRY_u`



## ntapi::ntrtl::RTL_HEAP_WALK_ENTRY_u_Block

*Struct*

**Fields:**
- `Settable: winapi::shared::basetsd::SIZE_T`
- `TagIndex: winapi::shared::ntdef::USHORT`
- `AllocatorBackTraceIndex: winapi::shared::ntdef::USHORT`
- `Reserved: [winapi::shared::ntdef::ULONG; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_WALK_ENTRY_u_Block`



## ntapi::ntrtl::RTL_HEAP_WALK_ENTRY_u_Segment

*Struct*

**Fields:**
- `CommittedSize: winapi::shared::ntdef::ULONG`
- `UnCommittedSize: winapi::shared::ntdef::ULONG`
- `FirstEntry: winapi::shared::ntdef::PVOID`
- `LastEntry: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_HEAP_WALK_ENTRY_u_Segment`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_ASLR_POLICY

*Struct*

**Fields:**
- `ForceRelocateImages: RTL_IMAGE_MITIGATION_POLICY`
- `BottomUpRandomization: RTL_IMAGE_MITIGATION_POLICY`
- `HighEntropyRandomization: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_ASLR_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_BINARY_SIGNATURE_POLICY

*Struct*

**Fields:**
- `BlockNonMicrosoftSignedBinaries: RTL_IMAGE_MITIGATION_POLICY`
- `EnforceSigningOnModuleDependencies: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_BINARY_SIGNATURE_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_CHILD_PROCESS_POLICY

*Struct*

**Fields:**
- `DisallowChildProcessCreation: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_CHILD_PROCESS_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_CONTROL_FLOW_GUARD_POLICY

*Struct*

**Fields:**
- `ControlFlowGuard: RTL_IMAGE_MITIGATION_POLICY`
- `StrictControlFlowGuard: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_CONTROL_FLOW_GUARD_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_DEP_POLICY

*Struct*

**Fields:**
- `Dep: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_DEP_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_DYNAMIC_CODE_POLICY

*Struct*

**Fields:**
- `BlockDynamicCode: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_DYNAMIC_CODE_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_EXTENSION_POINT_DISABLE_POLICY

*Struct*

**Fields:**
- `DisableExtensionPoints: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_EXTENSION_POINT_DISABLE_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_FLAG_AUDIT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_FLAG_OSDEFAULT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_FLAG_REMOVE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_FLAG_RESET

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_FONT_DISABLE_POLICY

*Struct*

**Fields:**
- `DisableNonSystemFonts: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_FONT_DISABLE_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_HEAP_POLICY

*Struct*

**Fields:**
- `TerminateOnHeapErrors: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_HEAP_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_IMAGE_LOAD_POLICY

*Struct*

**Fields:**
- `BlockRemoteImageLoads: RTL_IMAGE_MITIGATION_POLICY`
- `BlockLowLabelImageLoads: RTL_IMAGE_MITIGATION_POLICY`
- `PreferSystem32: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_IMAGE_LOAD_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_OPTION_STATE

*Type Alias*: `u32`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_PAYLOAD_RESTRICTION_POLICY

*Struct*

**Fields:**
- `EnableExportAddressFilter: RTL_IMAGE_MITIGATION_POLICY`
- `EnableExportAddressFilterPlus: RTL_IMAGE_MITIGATION_POLICY`
- `EnableImportAddressFilter: RTL_IMAGE_MITIGATION_POLICY`
- `EnableRopStackPivot: RTL_IMAGE_MITIGATION_POLICY`
- `EnableRopCallerCheck: RTL_IMAGE_MITIGATION_POLICY`
- `EnableRopSimExec: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_PAYLOAD_RESTRICTION_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_POLICY

*Union*

**Fields:**
- `Bitfields1: winapi::shared::basetsd::ULONG64`
- `Bitfields2: winapi::shared::basetsd::ULONG64`

**Methods:**

- `fn AuditState(self: &Self) -> ULONG64`
- `fn set_AuditState(self: & mut Self, val: ULONG64)`
- `fn AuditFlag(self: &Self) -> ULONG64`
- `fn set_AuditFlag(self: & mut Self, val: ULONG64)`
- `fn EnableAdditionalAuditingOption(self: &Self) -> ULONG64`
- `fn set_EnableAdditionalAuditingOption(self: & mut Self, val: ULONG64)`
- `fn Reserved(self: &Self) -> ULONG64`
- `fn set_Reserved(self: & mut Self, val: ULONG64)`
- `fn PolicyState(self: &Self) -> ULONG64`
- `fn set_PolicyState(self: & mut Self, val: ULONG64)`
- `fn AlwaysInherit(self: &Self) -> ULONG64`
- `fn set_AlwaysInherit(self: & mut Self, val: ULONG64)`
- `fn EnableAdditionalPolicyOption(self: &Self) -> ULONG64`
- `fn set_EnableAdditionalPolicyOption(self: & mut Self, val: ULONG64)`
- `fn AuditReserved(self: &Self) -> ULONG64`
- `fn set_AuditReserved(self: & mut Self, val: ULONG64)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_SEHOP_POLICY

*Struct*

**Fields:**
- `Sehop: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_SEHOP_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_STRICT_HANDLE_CHECK_POLICY

*Struct*

**Fields:**
- `StrictHandleChecks: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_STRICT_HANDLE_CHECK_POLICY`



## ntapi::ntrtl::RTL_IMAGE_MITIGATION_SYSTEM_CALL_DISABLE_POLICY

*Struct*

**Fields:**
- `BlockWin32kSystemCalls: RTL_IMAGE_MITIGATION_POLICY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_IMAGE_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`



## ntapi::ntrtl::RTL_IMAGE_NT_HEADER_EX_FLAG_NO_RANGE_CHECK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_MAX_DRIVE_LETTERS

*Constant*: `usize`



## ntapi::ntrtl::RTL_MEMORY_ZONE

*Struct*

**Fields:**
- `Segment: RTL_MEMORY_ZONE_SEGMENT`
- `Lock: winapi::um::winnt::RTL_SRWLOCK`
- `LockCount: winapi::shared::ntdef::ULONG`
- `FirstSegment: PRTL_MEMORY_ZONE_SEGMENT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_MEMORY_ZONE`



## ntapi::ntrtl::RTL_MEMORY_ZONE_SEGMENT

*Struct*

**Fields:**
- `NextSegment: *mut RTL_MEMORY_ZONE_SEGMENT`
- `Size: winapi::shared::basetsd::SIZE_T`
- `Next: winapi::shared::ntdef::PVOID`
- `Limit: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_MEMORY_ZONE_SEGMENT`



## ntapi::ntrtl::RTL_NORM_FORM

*Type Alias*: `u32`



## ntapi::ntrtl::RTL_PATH_TYPE

*Type Alias*: `u32`



## ntapi::ntrtl::RTL_PROCESS_HEAPS

*Struct*

**Fields:**
- `NumberOfHeaps: winapi::shared::ntdef::ULONG`
- `Heaps: [RTL_HEAP_INFORMATION; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_PROCESS_HEAPS`



## ntapi::ntrtl::RTL_PROCESS_VERIFIER_OPTIONS

*Struct*

**Fields:**
- `SizeStruct: winapi::shared::ntdef::ULONG`
- `Option: winapi::shared::ntdef::ULONG`
- `OptionData: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_PROCESS_VERIFIER_OPTIONS`



## ntapi::ntrtl::RTL_QUERY_PROCESS_BACKTRACES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_CS_OWNER

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_HEAP_ENTRIES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_HEAP_ENTRIES_EX

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_HEAP_SUMMARY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_HEAP_TAGS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_LOCKS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_MODULES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_MODULES32

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_MODULESEX

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_NONINVASIVE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_PROCESS_VERIFIER_OPTIONS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_REGISTRY_DELETE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_REGISTRY_DIRECT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_REGISTRY_NOEXPAND

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_REGISTRY_NOVALUE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_REGISTRY_REQUIRED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_REGISTRY_SUBKEY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_QUERY_REGISTRY_TABLE

*Struct*

**Fields:**
- `QueryRoutine: PRTL_QUERY_REGISTRY_ROUTINE`
- `Flags: winapi::shared::ntdef::ULONG`
- `Name: winapi::shared::ntdef::PWSTR`
- `EntryContext: winapi::shared::ntdef::PVOID`
- `DefaultType: winapi::shared::ntdef::ULONG`
- `DefaultData: winapi::shared::ntdef::PVOID`
- `DefaultLength: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_QUERY_REGISTRY_TABLE`



## ntapi::ntrtl::RTL_QUERY_REGISTRY_TOPKEY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_RB_TREE

*Struct*

**Fields:**
- `Root: winapi::shared::ntdef::PRTL_BALANCED_NODE`
- `Min: winapi::shared::ntdef::PRTL_BALANCED_NODE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_RB_TREE`



## ntapi::ntrtl::RTL_REGISTRY_ABSOLUTE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_REGISTRY_CONTROL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_REGISTRY_DEVICEMAP

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_REGISTRY_HANDLE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_REGISTRY_MAXIMUM

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_REGISTRY_OPTIONAL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_REGISTRY_SERVICES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_REGISTRY_USER

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_REGISTRY_WINDOWS_NT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_RELATIVE_NAME_U

*Struct*

**Fields:**
- `RelativeName: winapi::shared::ntdef::UNICODE_STRING`
- `ContainingDirectory: winapi::shared::ntdef::HANDLE`
- `CurDirRef: PRTLP_CURDIR_REF`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_RELATIVE_NAME_U`



## ntapi::ntrtl::RTL_RESOURCE

*Struct*

**Fields:**
- `CriticalSection: winapi::um::winnt::RTL_CRITICAL_SECTION`
- `SharedSemaphore: winapi::shared::ntdef::HANDLE`
- `NumberOfWaitingShared: winapi::shared::ntdef::ULONG`
- `ExclusiveSemaphore: winapi::shared::ntdef::HANDLE`
- `NumberOfWaitingExclusive: winapi::shared::ntdef::ULONG`
- `NumberOfActive: winapi::shared::ntdef::LONG`
- `ExclusiveOwnerThread: winapi::shared::ntdef::HANDLE`
- `Flags: winapi::shared::ntdef::ULONG`
- `DebugInfo: winapi::um::winnt::PRTL_RESOURCE_DEBUG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_RESOURCE`



## ntapi::ntrtl::RTL_RESOURCE_FLAG_LONG_TERM

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_SPLAY_LINKS

*Struct*

**Fields:**
- `Parent: *mut RTL_SPLAY_LINKS`
- `LeftChild: *mut RTL_SPLAY_LINKS`
- `RightChild: *mut RTL_SPLAY_LINKS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_SPLAY_LINKS`



## ntapi::ntrtl::RTL_STACK_WALKING_MODE_FRAMES_TO_SKIP_SHIFT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_TIME_ZONE_INFORMATION

*Struct*

**Fields:**
- `Bias: winapi::shared::ntdef::LONG`
- `StandardName: [winapi::shared::ntdef::WCHAR; 32]`
- `StandardStart: TIME_FIELDS`
- `StandardBias: winapi::shared::ntdef::LONG`
- `DaylightName: [winapi::shared::ntdef::WCHAR; 32]`
- `DaylightStart: TIME_FIELDS`
- `DaylightBias: winapi::shared::ntdef::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_TIME_ZONE_INFORMATION`



## ntapi::ntrtl::RTL_UNLOAD_EVENT_TRACE

*Struct*

**Fields:**
- `BaseAddress: winapi::shared::ntdef::PVOID`
- `SizeOfImage: winapi::shared::basetsd::SIZE_T`
- `Sequence: winapi::shared::ntdef::ULONG`
- `TimeDateStamp: winapi::shared::ntdef::ULONG`
- `CheckSum: winapi::shared::ntdef::ULONG`
- `ImageName: [winapi::shared::ntdef::WCHAR; 32]`
- `Version: [winapi::shared::ntdef::ULONG; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_UNLOAD_EVENT_TRACE`



## ntapi::ntrtl::RTL_UNLOAD_EVENT_TRACE32

*Struct*

**Fields:**
- `BaseAddress: winapi::shared::ntdef::ULONG`
- `SizeOfImage: winapi::shared::ntdef::ULONG`
- `Sequence: winapi::shared::ntdef::ULONG`
- `TimeDateStamp: winapi::shared::ntdef::ULONG`
- `CheckSum: winapi::shared::ntdef::ULONG`
- `ImageName: [winapi::shared::ntdef::WCHAR; 32]`
- `Version: [winapi::shared::ntdef::ULONG; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_UNLOAD_EVENT_TRACE32`



## ntapi::ntrtl::RTL_UNLOAD_EVENT_TRACE_NUMBER

*Constant*: `u32`



## ntapi::ntrtl::RTL_USER_PROCESS_INFORMATION

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `Process: winapi::shared::ntdef::HANDLE`
- `Thread: winapi::shared::ntdef::HANDLE`
- `ClientId: crate::ntapi_base::CLIENT_ID`
- `ImageInformation: crate::ntmmapi::SECTION_IMAGE_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_USER_PROCESS_INFORMATION`



## ntapi::ntrtl::RTL_USER_PROCESS_PARAMETERS

*Struct*

**Fields:**
- `MaximumLength: winapi::shared::ntdef::ULONG`
- `Length: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `DebugFlags: winapi::shared::ntdef::ULONG`
- `ConsoleHandle: winapi::shared::ntdef::HANDLE`
- `ConsoleFlags: winapi::shared::ntdef::ULONG`
- `StandardInput: winapi::shared::ntdef::HANDLE`
- `StandardOutput: winapi::shared::ntdef::HANDLE`
- `StandardError: winapi::shared::ntdef::HANDLE`
- `CurrentDirectory: CURDIR`
- `DllPath: winapi::shared::ntdef::UNICODE_STRING`
- `ImagePathName: winapi::shared::ntdef::UNICODE_STRING`
- `CommandLine: winapi::shared::ntdef::UNICODE_STRING`
- `Environment: winapi::shared::ntdef::PVOID`
- `StartingX: winapi::shared::ntdef::ULONG`
- `StartingY: winapi::shared::ntdef::ULONG`
- `CountX: winapi::shared::ntdef::ULONG`
- `CountY: winapi::shared::ntdef::ULONG`
- `CountCharsX: winapi::shared::ntdef::ULONG`
- `CountCharsY: winapi::shared::ntdef::ULONG`
- `FillAttribute: winapi::shared::ntdef::ULONG`
- `WindowFlags: winapi::shared::ntdef::ULONG`
- `ShowWindowFlags: winapi::shared::ntdef::ULONG`
- `WindowTitle: winapi::shared::ntdef::UNICODE_STRING`
- `DesktopInfo: winapi::shared::ntdef::UNICODE_STRING`
- `ShellInfo: winapi::shared::ntdef::UNICODE_STRING`
- `RuntimeData: winapi::shared::ntdef::UNICODE_STRING`
- `CurrentDirectories: [RTL_DRIVE_LETTER_CURDIR; 32]`
- `EnvironmentSize: winapi::shared::basetsd::ULONG_PTR`
- `EnvironmentVersion: winapi::shared::basetsd::ULONG_PTR`
- `PackageDependencyData: winapi::shared::ntdef::PVOID`
- `ProcessGroupId: winapi::shared::ntdef::ULONG`
- `LoaderThreads: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_USER_PROCESS_PARAMETERS`



## ntapi::ntrtl::RTL_USER_PROC_APP_MANIFEST_PRESENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_CASE_SENSITIVE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_CURDIR_CLOSE

*Constant*: `u32`



## ntapi::ntrtl::RTL_USER_PROC_CURDIR_INHERIT

*Constant*: `u32`



## ntapi::ntrtl::RTL_USER_PROC_DISABLE_HEAP_DECOMMIT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_DLL_REDIRECTION_LOCAL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_IMAGE_KEY_MISSING

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_OPTIN_PROCESS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_PARAMS_NORMALIZED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_PROFILE_KERNEL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_PROFILE_SERVER

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_PROFILE_USER

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_RESERVE_16MB

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_USER_PROC_RESERVE_1MB

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_WALK_USER_MODE_STACK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RTL_WALK_VALID_FLAGS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntrtl::RemoveEntryList

*Function*

```rust
fn RemoveEntryList(Entry: & mut winapi::shared::ntdef::LIST_ENTRY) -> bool
```



## ntapi::ntrtl::RemoveHeadList

*Function*

```rust
fn RemoveHeadList(ListHead: & mut winapi::shared::ntdef::LIST_ENTRY) -> winapi::shared::ntdef::PLIST_ENTRY
```



## ntapi::ntrtl::RemoveTailList

*Function*

```rust
fn RemoveTailList(ListHead: & mut winapi::shared::ntdef::LIST_ENTRY) -> winapi::shared::ntdef::PLIST_ENTRY
```



## ntapi::ntrtl::RtlAbsoluteToSelfRelativeSD

*Function*

```rust
fn RtlAbsoluteToSelfRelativeSD(AbsoluteSecurityDescriptor: PSECURITY_DESCRIPTOR, SelfRelativeSecurityDescriptor: PSECURITY_DESCRIPTOR, BufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlAcquirePebLock

*Function*

```rust
fn RtlAcquirePebLock()
```



## ntapi::ntrtl::RtlAcquirePrivilege

*Function*

```rust
fn RtlAcquirePrivilege(Privilege: PULONG, NumPriv: ULONG, Flags: ULONG, ReturnedState: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAcquireReleaseSRWLockExclusive

*Function*

```rust
fn RtlAcquireReleaseSRWLockExclusive(SRWLock: PRTL_SRWLOCK)
```



## ntapi::ntrtl::RtlAcquireResourceExclusive

*Function*

```rust
fn RtlAcquireResourceExclusive(Resource: PRTL_RESOURCE, Wait: BOOLEAN) -> BOOLEAN
```



## ntapi::ntrtl::RtlAcquireResourceShared

*Function*

```rust
fn RtlAcquireResourceShared(Resource: PRTL_RESOURCE, Wait: BOOLEAN) -> BOOLEAN
```



## ntapi::ntrtl::RtlAcquireSRWLockExclusive

*Function*

```rust
fn RtlAcquireSRWLockExclusive(SRWLock: PRTL_SRWLOCK)
```



## ntapi::ntrtl::RtlAcquireSRWLockShared

*Function*

```rust
fn RtlAcquireSRWLockShared(SRWLock: PRTL_SRWLOCK)
```



## ntapi::ntrtl::RtlActiveEnumeratorsHashTable

*Function*

```rust
fn RtlActiveEnumeratorsHashTable(HashTable: &RTL_DYNAMIC_HASH_TABLE) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntrtl::RtlAddAccessAllowedAce

*Function*

```rust
fn RtlAddAccessAllowedAce(Acl: PACL, AceRevision: ULONG, AccessMask: ACCESS_MASK, Sid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAccessAllowedAceEx

*Function*

```rust
fn RtlAddAccessAllowedAceEx(Acl: PACL, AceRevision: ULONG, AceFlags: ULONG, AccessMask: ACCESS_MASK, Sid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAccessAllowedObjectAce

*Function*

```rust
fn RtlAddAccessAllowedObjectAce(Acl: PACL, AceRevision: ULONG, AceFlags: ULONG, AccessMask: ACCESS_MASK, ObjectTypeGuid: *mut GUID, InheritedObjectTypeGuid: *mut GUID, Sid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAccessDeniedAce

*Function*

```rust
fn RtlAddAccessDeniedAce(Acl: PACL, AceRevision: ULONG, AccessMask: ACCESS_MASK, Sid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAccessDeniedAceEx

*Function*

```rust
fn RtlAddAccessDeniedAceEx(Acl: PACL, AceRevision: ULONG, AceFlags: ULONG, AccessMask: ACCESS_MASK, Sid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAccessDeniedObjectAce

*Function*

```rust
fn RtlAddAccessDeniedObjectAce(Acl: PACL, AceRevision: ULONG, AceFlags: ULONG, AccessMask: ACCESS_MASK, ObjectTypeGuid: *mut GUID, InheritedObjectTypeGuid: *mut GUID, Sid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAce

*Function*

```rust
fn RtlAddAce(Acl: PACL, AceRevision: ULONG, StartingAceIndex: ULONG, AceList: PVOID, AceListLength: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAtomToAtomTable

*Function*

```rust
fn RtlAddAtomToAtomTable(AtomTableHandle: PVOID, AtomName: PWSTR, Atom: PRTL_ATOM) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAuditAccessAce

*Function*

```rust
fn RtlAddAuditAccessAce(Acl: PACL, AceRevision: ULONG, AccessMask: ACCESS_MASK, Sid: PSID, AuditSuccess: BOOLEAN, AuditFailure: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAuditAccessAceEx

*Function*

```rust
fn RtlAddAuditAccessAceEx(Acl: PACL, AceRevision: ULONG, AceFlags: ULONG, AccessMask: ACCESS_MASK, Sid: PSID, AuditSuccess: BOOLEAN, AuditFailure: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddAuditAccessObjectAce

*Function*

```rust
fn RtlAddAuditAccessObjectAce(Acl: PACL, AceRevision: ULONG, AceFlags: ULONG, AccessMask: ACCESS_MASK, ObjectTypeGuid: *mut GUID, InheritedObjectTypeGuid: *mut GUID, Sid: PSID, AuditSuccess: BOOLEAN, AuditFailure: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddCompoundAce

*Function*

```rust
fn RtlAddCompoundAce(Acl: PACL, AceRevision: ULONG, AceType: UCHAR, AccessMask: ACCESS_MASK, ServerSid: PSID, ClientSid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddIntegrityLabelToBoundaryDescriptor

*Function*

```rust
fn RtlAddIntegrityLabelToBoundaryDescriptor(BoundaryDescriptor: *mut PVOID, IntegrityLabel: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddMandatoryAce

*Function*

```rust
fn RtlAddMandatoryAce(Acl: PACL, AceRevision: ULONG, AceFlags: ULONG, Sid: PSID, AceType: UCHAR, AccessMask: ACCESS_MASK) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddSIDToBoundaryDescriptor

*Function*

```rust
fn RtlAddSIDToBoundaryDescriptor(BoundaryDescriptor: *mut PVOID, RequiredSid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAddVectoredContinueHandler

*Function*

```rust
fn RtlAddVectoredContinueHandler(First: ULONG, Handler: PVECTORED_EXCEPTION_HANDLER) -> PVOID
```



## ntapi::ntrtl::RtlAddVectoredExceptionHandler

*Function*

```rust
fn RtlAddVectoredExceptionHandler(First: ULONG, Handler: PVECTORED_EXCEPTION_HANDLER) -> PVOID
```



## ntapi::ntrtl::RtlAddressInSectionTable

*Function*

```rust
fn RtlAddressInSectionTable(NtHeaders: PIMAGE_NT_HEADERS, BaseOfImage: PVOID, VirtualAddress: ULONG) -> PVOID
```



## ntapi::ntrtl::RtlAdjustPrivilege

*Function*

```rust
fn RtlAdjustPrivilege(Privilege: ULONG, Enable: BOOLEAN, Client: BOOLEAN, WasEnabled: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlAllocateAndInitializeSid

*Function*

```rust
fn RtlAllocateAndInitializeSid(IdentifierAuthority: PSID_IDENTIFIER_AUTHORITY, SubAuthorityCount: UCHAR, SubAuthority0: ULONG, SubAuthority1: ULONG, SubAuthority2: ULONG, SubAuthority3: ULONG, SubAuthority4: ULONG, SubAuthority5: ULONG, SubAuthority6: ULONG, SubAuthority7: ULONG, Sid: *mut PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAllocateFromPeb

*Function*

```rust
fn RtlAllocateFromPeb(Size: ULONG, Block: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAllocateHandle

*Function*

```rust
fn RtlAllocateHandle(HandleTable: PRTL_HANDLE_TABLE, HandleIndex: PULONG) -> PRTL_HANDLE_TABLE_ENTRY
```



## ntapi::ntrtl::RtlAllocateHeap

*Function*

```rust
fn RtlAllocateHeap(HeapHandle: PVOID, Flags: ULONG, Size: SIZE_T) -> PVOID
```



## ntapi::ntrtl::RtlAllocateMemoryBlockLookaside

*Function*

```rust
fn RtlAllocateMemoryBlockLookaside(MemoryBlockLookaside: PVOID, BlockSize: ULONG, Block: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAllocateMemoryZone

*Function*

```rust
fn RtlAllocateMemoryZone(MemoryZone: PVOID, BlockSize: SIZE_T, Block: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlAlternateDosPathSeperatorString

*Static*

```rust
unsafe static mut RtlAlternateDosPathSeperatorString: UNICODE_STRING
```



## ntapi::ntrtl::RtlAnsiCharToUnicodeChar

*Function*

```rust
fn RtlAnsiCharToUnicodeChar(SourceCharacter: *mut PUCHAR) -> WCHAR
```



## ntapi::ntrtl::RtlAnsiStringToUnicodeString

*Function*

```rust
fn RtlAnsiStringToUnicodeString(DestinationString: PUNICODE_STRING, SourceString: PCANSI_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlAppendAsciizToString

*Function*

```rust
fn RtlAppendAsciizToString(Destination: PSTRING, Source: PSTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlAppendStringToString

*Function*

```rust
fn RtlAppendStringToString(Destination: PSTRING, Source: *const STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlAppendUnicodeStringToString

*Function*

```rust
fn RtlAppendUnicodeStringToString(Destination: PUNICODE_STRING, Source: PCUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlAppendUnicodeToString

*Function*

```rust
fn RtlAppendUnicodeToString(Destination: PUNICODE_STRING, Source: PCWSTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlAppxIsFileOwnedByTrustedInstaller

*Function*

```rust
fn RtlAppxIsFileOwnedByTrustedInstaller(FileHandle: HANDLE, IsFileOwnedByTrustedInstaller: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlAreAllAccessesGranted

*Function*

```rust
fn RtlAreAllAccessesGranted(GrantedAccess: ACCESS_MASK, DesiredAccess: ACCESS_MASK) -> BOOLEAN
```



## ntapi::ntrtl::RtlAreAnyAccessesGranted

*Function*

```rust
fn RtlAreAnyAccessesGranted(GrantedAccess: ACCESS_MASK, DesiredAccess: ACCESS_MASK) -> BOOLEAN
```



## ntapi::ntrtl::RtlAreBitsClear

*Function*

```rust
fn RtlAreBitsClear(BitMapHeader: PRTL_BITMAP, StartingIndex: ULONG, Length: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlAreBitsSet

*Function*

```rust
fn RtlAreBitsSet(BitMapHeader: PRTL_BITMAP, StartingIndex: ULONG, Length: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlAreLongPathsEnabled

*Function*

```rust
fn RtlAreLongPathsEnabled() -> BOOLEAN
```



## ntapi::ntrtl::RtlBarrier

*Function*

```rust
fn RtlBarrier(Barrier: PRTL_BARRIER, Flags: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlBarrierForDelete

*Function*

```rust
fn RtlBarrierForDelete(Barrier: PRTL_BARRIER, Flags: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlBsdItemAabEnabled

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemAabTimeout

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemBootAttemptCount

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemBootCheckpoint

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemBootGood

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemBootId

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemBootShutdown

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemChecksum

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemErrorInfo

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemMax

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemPowerButtonPressInfo

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemProductType

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemReportedAbnormalShutdownBootId

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemShutdownBootId

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdItemVersionNumber

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdPowerTransition

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlBsdSleepInProgress

*Constant*: `RTL_BSD_ITEM_TYPE`



## ntapi::ntrtl::RtlCapabilityCheck

*Function*

```rust
fn RtlCapabilityCheck(TokenHandle: HANDLE, CapabilityName: PUNICODE_STRING, HasCapability: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlCharToInteger

*Function*

```rust
fn RtlCharToInteger(String: PCSZ, Base: ULONG, Value: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCheckBit

*Function*

```rust
fn RtlCheckBit(BitMapHeader: &RTL_BITMAP, BitPosition: winapi::shared::ntdef::ULONG) -> u8
```



## ntapi::ntrtl::RtlCheckBootStatusIntegrity

*Function*

```rust
fn RtlCheckBootStatusIntegrity(FileHandle: HANDLE, Verified: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlCheckForOrphanedCriticalSections

*Function*

```rust
fn RtlCheckForOrphanedCriticalSections(ThreadHandle: HANDLE)
```



## ntapi::ntrtl::RtlCheckPortableOperatingSystem

*Function*

```rust
fn RtlCheckPortableOperatingSystem(IsPortable: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlCheckRegistryKey

*Function*

```rust
fn RtlCheckRegistryKey(RelativeTo: ULONG, Path: PWSTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlCheckSandboxedToken

*Function*

```rust
fn RtlCheckSandboxedToken(TokenHandle: HANDLE, IsSandboxed: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlCheckTokenCapability

*Function*

```rust
fn RtlCheckTokenCapability(TokenHandle: HANDLE, CapabilitySidToCheck: PSID, HasCapability: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlCheckTokenMembership

*Function*

```rust
fn RtlCheckTokenMembership(TokenHandle: HANDLE, SidToCheck: PSID, IsMember: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlCheckTokenMembershipEx

*Function*

```rust
fn RtlCheckTokenMembershipEx(TokenHandle: HANDLE, SidToCheck: PSID, Flags: ULONG, IsMember: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlCleanUpTEBLangLists

*Function*

```rust
fn RtlCleanUpTEBLangLists()
```



## ntapi::ntrtl::RtlClearAllBits

*Function*

```rust
fn RtlClearAllBits(BitMapHeader: PRTL_BITMAP)
```



## ntapi::ntrtl::RtlClearAllBitsEx

*Function*

```rust
fn RtlClearAllBitsEx(BitMapHeader: PRTL_BITMAP_EX)
```



## ntapi::ntrtl::RtlClearBit

*Function*

```rust
fn RtlClearBit(BitMapHeader: PRTL_BITMAP, BitNumber: ULONG)
```



## ntapi::ntrtl::RtlClearBitEx

*Function*

```rust
fn RtlClearBitEx(BitMapHeader: PRTL_BITMAP_EX, BitNumber: ULONG64)
```



## ntapi::ntrtl::RtlClearBits

*Function*

```rust
fn RtlClearBits(BitMapHeader: PRTL_BITMAP, StartingIndex: ULONG, NumberToClear: ULONG)
```



## ntapi::ntrtl::RtlCloneUserProcess

*Function*

```rust
fn RtlCloneUserProcess(ProcessFlags: ULONG, ProcessSecurityDescriptor: PSECURITY_DESCRIPTOR, ThreadSecurityDescriptor: PSECURITY_DESCRIPTOR, DebugPort: HANDLE, ProcessInformation: PRTL_USER_PROCESS_INFORMATION) -> NTSTATUS
```



## ntapi::ntrtl::RtlCommitDebugInfo

*Function*

```rust
fn RtlCommitDebugInfo(Buffer: PRTL_DEBUG_INFORMATION, Size: SIZE_T) -> PVOID
```



## ntapi::ntrtl::RtlCompactHeap

*Function*

```rust
fn RtlCompactHeap(HeapHandle: PVOID, Flags: ULONG) -> SIZE_T
```



## ntapi::ntrtl::RtlCompareAltitudes

*Function*

```rust
fn RtlCompareAltitudes(Altitude1: PCUNICODE_STRING, Altitude2: PCUNICODE_STRING) -> LONG
```



## ntapi::ntrtl::RtlCompareMemoryUlong

*Function*

```rust
fn RtlCompareMemoryUlong(Source: PVOID, Length: SIZE_T, Pattern: ULONG) -> SIZE_T
```



## ntapi::ntrtl::RtlCompareString

*Function*

```rust
fn RtlCompareString(String1: *const STRING, String2: *const STRING, CaseInSensitive: BOOLEAN) -> LONG
```



## ntapi::ntrtl::RtlCompareUnicodeString

*Function*

```rust
fn RtlCompareUnicodeString(String1: PCUNICODE_STRING, String2: PCUNICODE_STRING, CaseInSensitive: BOOLEAN) -> LONG
```



## ntapi::ntrtl::RtlCompareUnicodeStrings

*Function*

```rust
fn RtlCompareUnicodeStrings(String1: PCWCH, String1Length: SIZE_T, String2: PCWCH, String2Length: SIZE_T, CaseInSensitive: BOOLEAN) -> LONG
```



## ntapi::ntrtl::RtlCompressBuffer

*Function*

```rust
fn RtlCompressBuffer(CompressionFormatAndEngine: USHORT, UncompressedBuffer: PUCHAR, UncompressedBufferSize: ULONG, CompressedBuffer: PUCHAR, CompressedBufferSize: ULONG, UncompressedChunkSize: ULONG, FinalCompressedSize: PULONG, WorkSpace: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlCompressChunks

*Function*

```rust
fn RtlCompressChunks(UncompressedBuffer: PUCHAR, UncompressedBufferSize: ULONG, CompressedBuffer: PUCHAR, CompressedBufferSize: ULONG, CompressedDataInfo: PCOMPRESSED_DATA_INFO, CompressedDataInfoLength: ULONG, WorkSpace: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlComputeCrc32

*Function*

```rust
fn RtlComputeCrc32(PartialCrc: ULONG32, Buffer: PVOID, Length: ULONG) -> ULONG32
```



## ntapi::ntrtl::RtlComputeImportTableHash

*Function*

```rust
fn RtlComputeImportTableHash(FileHandle: HANDLE, Hash: PCHAR, ImportTableHashRevision: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlComputePrivatizedDllName_U

*Function*

```rust
fn RtlComputePrivatizedDllName_U(DllName: PUNICODE_STRING, RealName: PUNICODE_STRING, LocalName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlConsoleMultiByteToUnicodeN

*Function*

```rust
fn RtlConsoleMultiByteToUnicodeN(UnicodeString: PWCH, MaxBytesInUnicodeString: ULONG, BytesInUnicodeString: PULONG, MultiByteString: PCH, BytesInMultiByteString: ULONG, pdwSpecialChar: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlContractHashTable

*Function*

```rust
fn RtlContractHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE) -> BOOLEAN
```



## ntapi::ntrtl::RtlConvertExclusiveToShared

*Function*

```rust
fn RtlConvertExclusiveToShared(Resource: PRTL_RESOURCE)
```



## ntapi::ntrtl::RtlConvertLCIDToString

*Function*

```rust
fn RtlConvertLCIDToString(LcidValue: LCID, Base: ULONG, Padding: ULONG, pResultBuf: PWSTR, Size: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlConvertLongToLuid

*Function*

```rust
fn RtlConvertLongToLuid(Long: winapi::shared::ntdef::LONG) -> winapi::shared::ntdef::LUID
```



## ntapi::ntrtl::RtlConvertSharedToExclusive

*Function*

```rust
fn RtlConvertSharedToExclusive(Resource: PRTL_RESOURCE)
```



## ntapi::ntrtl::RtlConvertSidToUnicodeString

*Function*

```rust
fn RtlConvertSidToUnicodeString(UnicodeString: PUNICODE_STRING, Sid: PSID, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlConvertToAutoInheritSecurityObject

*Function*

```rust
fn RtlConvertToAutoInheritSecurityObject(ParentDescriptor: PSECURITY_DESCRIPTOR, CurrentSecurityDescriptor: PSECURITY_DESCRIPTOR, NewSecurityDescriptor: *mut PSECURITY_DESCRIPTOR, ObjectType: *mut GUID, IsDirectoryObject: BOOLEAN, GenericMapping: PGENERIC_MAPPING) -> NTSTATUS
```



## ntapi::ntrtl::RtlConvertUlongToLuid

*Function*

```rust
fn RtlConvertUlongToLuid(Ulong: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::LUID
```



## ntapi::ntrtl::RtlCopyBitMap

*Function*

```rust
fn RtlCopyBitMap(Source: PRTL_BITMAP, Destination: PRTL_BITMAP, TargetBit: ULONG)
```



## ntapi::ntrtl::RtlCopyExtendedContext

*Function*

```rust
fn RtlCopyExtendedContext(Destination: PCONTEXT_EX, ContextFlags: ULONG, Source: PCONTEXT_EX) -> ULONG
```



## ntapi::ntrtl::RtlCopyLuid

*Function*

```rust
fn RtlCopyLuid(DestinationLuid: PLUID, SourceLuid: PLUID)
```



## ntapi::ntrtl::RtlCopyLuidAndAttributesArray

*Function*

```rust
fn RtlCopyLuidAndAttributesArray(Count: ULONG, Src: PLUID_AND_ATTRIBUTES, Dest: PLUID_AND_ATTRIBUTES)
```



## ntapi::ntrtl::RtlCopySecurityDescriptor

*Function*

```rust
fn RtlCopySecurityDescriptor(InputSecurityDescriptor: PSECURITY_DESCRIPTOR, OutputSecurityDescriptor: *mut PSECURITY_DESCRIPTOR) -> NTSTATUS
```



## ntapi::ntrtl::RtlCopySid

*Function*

```rust
fn RtlCopySid(DestinationSidLength: ULONG, DestinationSid: PSID, SourceSid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlCopySidAndAttributesArray

*Function*

```rust
fn RtlCopySidAndAttributesArray(Count: ULONG, Src: PSID_AND_ATTRIBUTES, SidAreaSize: ULONG, Dest: PSID_AND_ATTRIBUTES, SidArea: PSID, RemainingSidArea: *mut PSID, RemainingSidAreaSize: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCopyString

*Function*

```rust
fn RtlCopyString(DestinationString: PSTRING, SourceString: *const STRING)
```



## ntapi::ntrtl::RtlCopyUnicodeString

*Function*

```rust
fn RtlCopyUnicodeString(DestinationString: PUNICODE_STRING, SourceString: PCUNICODE_STRING)
```



## ntapi::ntrtl::RtlCreateAcl

*Function*

```rust
fn RtlCreateAcl(Acl: PACL, AclLength: ULONG, AclRevision: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateAtomTable

*Function*

```rust
fn RtlCreateAtomTable(NumberOfBuckets: ULONG, AtomTableHandle: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateBootStatusDataFile

*Function*

```rust
fn RtlCreateBootStatusDataFile() -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateBoundaryDescriptor

*Function*

```rust
fn RtlCreateBoundaryDescriptor(Name: PUNICODE_STRING, Flags: ULONG) -> PVOID
```



## ntapi::ntrtl::RtlCreateEnvironment

*Function*

```rust
fn RtlCreateEnvironment(CloneCurrentEnvironment: BOOLEAN, Environment: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateEnvironmentEx

*Function*

```rust
fn RtlCreateEnvironmentEx(SourceEnv: PVOID, Environment: *mut PVOID, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateHashTable

*Function*

```rust
fn RtlCreateHashTable(HashTable: *mut PRTL_DYNAMIC_HASH_TABLE, Shift: ULONG, Flags: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlCreateHeap

*Function*

```rust
fn RtlCreateHeap(Flags: ULONG, HeapBase: PVOID, ReserveSize: SIZE_T, CommitSize: SIZE_T, Lock: PVOID, Parameters: PRTL_HEAP_PARAMETERS) -> PVOID
```



## ntapi::ntrtl::RtlCreateMemoryBlockLookaside

*Function*

```rust
fn RtlCreateMemoryBlockLookaside(MemoryBlockLookaside: *mut PVOID, Flags: ULONG, InitialSize: ULONG, MinimumBlockSize: ULONG, MaximumBlockSize: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateMemoryZone

*Function*

```rust
fn RtlCreateMemoryZone(MemoryZone: *mut PVOID, InitialSize: SIZE_T, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateProcessParameters

*Function*

```rust
fn RtlCreateProcessParameters(pProcessParameters: *mut PRTL_USER_PROCESS_PARAMETERS, ImagePathName: PUNICODE_STRING, DllPath: PUNICODE_STRING, CurrentDirectory: PUNICODE_STRING, CommandLine: PUNICODE_STRING, Environment: PVOID, WindowTitle: PUNICODE_STRING, DesktopInfo: PUNICODE_STRING, ShellInfo: PUNICODE_STRING, RuntimeData: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateProcessParametersEx

*Function*

```rust
fn RtlCreateProcessParametersEx(pProcessParameters: *mut PRTL_USER_PROCESS_PARAMETERS, ImagePathName: PUNICODE_STRING, DllPath: PUNICODE_STRING, CurrentDirectory: PUNICODE_STRING, CommandLine: PUNICODE_STRING, Environment: PVOID, WindowTitle: PUNICODE_STRING, DesktopInfo: PUNICODE_STRING, ShellInfo: PUNICODE_STRING, RuntimeData: PUNICODE_STRING, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateProcessReflection

*Function*

```rust
fn RtlCreateProcessReflection(ProcessHandle: HANDLE, Flags: ULONG, StartRoutine: PVOID, StartContext: PVOID, EventHandle: HANDLE, ReflectionInformation: PRTLP_PROCESS_REFLECTION_REFLECTION_INFORMATION) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateQueryDebugBuffer

*Function*

```rust
fn RtlCreateQueryDebugBuffer(MaximumCommit: ULONG, UseEventPair: BOOLEAN) -> PRTL_DEBUG_INFORMATION
```



## ntapi::ntrtl::RtlCreateRegistryKey

*Function*

```rust
fn RtlCreateRegistryKey(RelativeTo: ULONG, Path: PWSTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateSecurityDescriptor

*Function*

```rust
fn RtlCreateSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, Revision: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateServiceSid

*Function*

```rust
fn RtlCreateServiceSid(ServiceName: PUNICODE_STRING, ServiceSid: PSID, ServiceSidLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateTagHeap

*Function*

```rust
fn RtlCreateTagHeap(HeapHandle: PVOID, Flags: ULONG, TagPrefix: PWSTR, TagNames: PWSTR) -> ULONG
```



## ntapi::ntrtl::RtlCreateTimer

*Function*

```rust
fn RtlCreateTimer(TimerQueueHandle: HANDLE, Handle: PHANDLE, Function: WAITORTIMERCALLBACKFUNC, Context: PVOID, DueTime: ULONG, Period: ULONG, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateTimerQueue

*Function*

```rust
fn RtlCreateTimerQueue(TimerQueueHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateUnicodeString

*Function*

```rust
fn RtlCreateUnicodeString(DestinationString: PUNICODE_STRING, SourceString: PCWSTR) -> BOOLEAN
```



## ntapi::ntrtl::RtlCreateUnicodeStringFromAsciiz

*Function*

```rust
fn RtlCreateUnicodeStringFromAsciiz(DestinationString: PUNICODE_STRING, SourceString: PSTR) -> BOOLEAN
```



## ntapi::ntrtl::RtlCreateUserProcess

*Function*

```rust
fn RtlCreateUserProcess(NtImagePathName: PUNICODE_STRING, AttributesDeprecated: ULONG, ProcessParameters: PRTL_USER_PROCESS_PARAMETERS, ProcessSecurityDescriptor: PSECURITY_DESCRIPTOR, ThreadSecurityDescriptor: PSECURITY_DESCRIPTOR, ParentProcess: HANDLE, InheritHandles: BOOLEAN, DebugPort: HANDLE, TokenHandle: HANDLE, ProcessInformation: PRTL_USER_PROCESS_INFORMATION) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateUserProcessEx

*Function*

```rust
fn RtlCreateUserProcessEx(NtImagePathName: PUNICODE_STRING, ProcessParameters: PRTL_USER_PROCESS_PARAMETERS, InheritHandles: BOOLEAN, Flags: ULONG, ProcessInformation: PRTL_USER_PROCESS_INFORMATION) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateUserStack

*Function*

```rust
fn RtlCreateUserStack(CommittedStackSize: SIZE_T, MaximumStackSize: SIZE_T, ZeroBits: ULONG_PTR, PageSize: SIZE_T, ReserveAlignment: ULONG_PTR, InitialTeb: PINITIAL_TEB) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateUserThread

*Function*

```rust
fn RtlCreateUserThread(Process: HANDLE, ThreadSecurityDescriptor: PSECURITY_DESCRIPTOR, CreateSuspended: BOOLEAN, ZeroBits: ULONG, MaximumStackSize: SIZE_T, CommittedStackSize: SIZE_T, StartAddress: PUSER_THREAD_START_ROUTINE, Parameter: PVOID, Thread: PHANDLE, ClientId: PCLIENT_ID) -> NTSTATUS
```



## ntapi::ntrtl::RtlCreateVirtualAccountSid

*Function*

```rust
fn RtlCreateVirtualAccountSid(Name: PCUNICODE_STRING, BaseSubAuthority: ULONG, Sid: PSID, SidLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCultureNameToLCID

*Function*

```rust
fn RtlCultureNameToLCID(String: PUNICODE_STRING, Lcid: PLCID) -> BOOLEAN
```



## ntapi::ntrtl::RtlCustomCPToUnicodeN

*Function*

```rust
fn RtlCustomCPToUnicodeN(CustomCP: PCPTABLEINFO, UnicodeString: PWCH, MaxBytesInUnicodeString: ULONG, BytesInUnicodeString: PULONG, CustomCPString: PCH, BytesInCustomCPString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlCutoverTimeToSystemTime

*Function*

```rust
fn RtlCutoverTimeToSystemTime(CutoverTime: PTIME_FIELDS, SystemTime: PLARGE_INTEGER, CurrentSystemTime: PLARGE_INTEGER, ThisYear: BOOLEAN) -> BOOLEAN
```



## ntapi::ntrtl::RtlDeCommitDebugInfo

*Function*

```rust
fn RtlDeCommitDebugInfo(Buffer: PRTL_DEBUG_INFORMATION, p: PVOID, Size: SIZE_T)
```



## ntapi::ntrtl::RtlDeNormalizeProcessParams

*Function*

```rust
fn RtlDeNormalizeProcessParams(ProcessParameters: PRTL_USER_PROCESS_PARAMETERS) -> PRTL_USER_PROCESS_PARAMETERS
```



## ntapi::ntrtl::RtlDecodePointer

*Function*

```rust
fn RtlDecodePointer(Ptr: PVOID) -> PVOID
```



## ntapi::ntrtl::RtlDecodeRemotePointer

*Function*

```rust
fn RtlDecodeRemotePointer(ProcessHandle: HANDLE, Pointer: PVOID, DecodedPointer: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlDecodeSystemPointer

*Function*

```rust
fn RtlDecodeSystemPointer(Ptr: PVOID) -> PVOID
```



## ntapi::ntrtl::RtlDecompressBuffer

*Function*

```rust
fn RtlDecompressBuffer(CompressionFormat: USHORT, UncompressedBuffer: PUCHAR, UncompressedBufferSize: ULONG, CompressedBuffer: PUCHAR, CompressedBufferSize: ULONG, FinalUncompressedSize: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlDecompressBufferEx

*Function*

```rust
fn RtlDecompressBufferEx(CompressionFormat: USHORT, UncompressedBuffer: PUCHAR, UncompressedBufferSize: ULONG, CompressedBuffer: PUCHAR, CompressedBufferSize: ULONG, FinalUncompressedSize: PULONG, WorkSpace: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlDecompressChunks

*Function*

```rust
fn RtlDecompressChunks(UncompressedBuffer: PUCHAR, UncompressedBufferSize: ULONG, CompressedBuffer: PUCHAR, CompressedBufferSize: ULONG, CompressedTail: PUCHAR, CompressedTailSize: ULONG, CompressedDataInfo: PCOMPRESSED_DATA_INFO) -> NTSTATUS
```



## ntapi::ntrtl::RtlDecompressFragment

*Function*

```rust
fn RtlDecompressFragment(CompressionFormat: USHORT, UncompressedFragment: PUCHAR, UncompressedFragmentSize: ULONG, CompressedBuffer: PUCHAR, CompressedBufferSize: ULONG, FragmentOffset: ULONG, FinalUncompressedSize: PULONG, WorkSpace: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlDefaultNpAcl

*Function*

```rust
fn RtlDefaultNpAcl(Acl: *mut PACL) -> NTSTATUS
```



## ntapi::ntrtl::RtlDelete

*Function*

```rust
fn RtlDelete(Links: PRTL_SPLAY_LINKS) -> PRTL_SPLAY_LINKS
```



## ntapi::ntrtl::RtlDeleteAce

*Function*

```rust
fn RtlDeleteAce(Acl: PACL, AceIndex: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeleteAtomFromAtomTable

*Function*

```rust
fn RtlDeleteAtomFromAtomTable(AtomTableHandle: PVOID, Atom: RTL_ATOM) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeleteBarrier

*Function*

```rust
fn RtlDeleteBarrier(Barrier: PRTL_BARRIER) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeleteBoundaryDescriptor

*Function*

```rust
fn RtlDeleteBoundaryDescriptor(BoundaryDescriptor: PVOID)
```



## ntapi::ntrtl::RtlDeleteCriticalSection

*Function*

```rust
fn RtlDeleteCriticalSection(CriticalSection: PRTL_CRITICAL_SECTION) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeleteElementGenericTable

*Function*

```rust
fn RtlDeleteElementGenericTable(Table: PRTL_GENERIC_TABLE, Buffer: PVOID) -> BOOLEAN
```



## ntapi::ntrtl::RtlDeleteElementGenericTableAvl

*Function*

```rust
fn RtlDeleteElementGenericTableAvl(Table: PRTL_AVL_TABLE, Buffer: PVOID) -> BOOLEAN
```



## ntapi::ntrtl::RtlDeleteHashTable

*Function*

```rust
fn RtlDeleteHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE)
```



## ntapi::ntrtl::RtlDeleteNoSplay

*Function*

```rust
fn RtlDeleteNoSplay(Links: PRTL_SPLAY_LINKS, Root: *mut PRTL_SPLAY_LINKS)
```



## ntapi::ntrtl::RtlDeleteRegistryValue

*Function*

```rust
fn RtlDeleteRegistryValue(RelativeTo: ULONG, Path: PCWSTR, ValueName: PCWSTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeleteResource

*Function*

```rust
fn RtlDeleteResource(Resource: PRTL_RESOURCE)
```



## ntapi::ntrtl::RtlDeleteSecurityObject

*Function*

```rust
fn RtlDeleteSecurityObject(ObjectDescriptor: *mut PSECURITY_DESCRIPTOR) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeleteTimer

*Function*

```rust
fn RtlDeleteTimer(TimerQueueHandle: HANDLE, TimerToCancel: HANDLE, Event: HANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeleteTimerQueue

*Function*

```rust
fn RtlDeleteTimerQueue(TimerQueueHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeleteTimerQueueEx

*Function*

```rust
fn RtlDeleteTimerQueueEx(TimerQueueHandle: HANDLE, Event: HANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeregisterSecureMemoryCacheCallback

*Function*

```rust
fn RtlDeregisterSecureMemoryCacheCallback(Callback: PRTL_SECURE_MEMORY_CACHE_CALLBACK) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeregisterWait

*Function*

```rust
fn RtlDeregisterWait(WaitHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeregisterWaitEx

*Function*

```rust
fn RtlDeregisterWaitEx(WaitHandle: HANDLE, Event: HANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlDeriveCapabilitySidsFromName

*Function*

```rust
fn RtlDeriveCapabilitySidsFromName(UnicodeString: PUNICODE_STRING, CapabilityGroupSid: PSID, CapabilitySid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlDescribeChunk

*Function*

```rust
fn RtlDescribeChunk(CompressionFormat: USHORT, CompressedBuffer: *mut PUCHAR, EndOfCompressedBufferPlus1: PUCHAR, ChunkBuffer: *mut PUCHAR, ChunkSize: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlDestroyAtomTable

*Function*

```rust
fn RtlDestroyAtomTable(AtomTableHandle: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlDestroyEnvironment

*Function*

```rust
fn RtlDestroyEnvironment(Environment: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlDestroyHandleTable

*Function*

```rust
fn RtlDestroyHandleTable(HandleTable: PRTL_HANDLE_TABLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlDestroyHeap

*Function*

```rust
fn RtlDestroyHeap(HeapHandle: PVOID) -> PVOID
```



## ntapi::ntrtl::RtlDestroyMemoryBlockLookaside

*Function*

```rust
fn RtlDestroyMemoryBlockLookaside(MemoryBlockLookaside: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlDestroyMemoryZone

*Function*

```rust
fn RtlDestroyMemoryZone(MemoryZone: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlDestroyProcessParameters

*Function*

```rust
fn RtlDestroyProcessParameters(ProcessParameters: PRTL_USER_PROCESS_PARAMETERS) -> NTSTATUS
```



## ntapi::ntrtl::RtlDestroyQueryDebugBuffer

*Function*

```rust
fn RtlDestroyQueryDebugBuffer(Buffer: PRTL_DEBUG_INFORMATION) -> NTSTATUS
```



## ntapi::ntrtl::RtlDetectHeapLeaks

*Function*

```rust
fn RtlDetectHeapLeaks()
```



## ntapi::ntrtl::RtlDetermineDosPathNameType_U

*Function*

```rust
fn RtlDetermineDosPathNameType_U(DosFileName: PWSTR) -> RTL_PATH_TYPE
```



## ntapi::ntrtl::RtlDetermineDosPathNameType_Ustr

*Function*

```rust
fn RtlDetermineDosPathNameType_Ustr(DosFileName: PCUNICODE_STRING) -> RTL_PATH_TYPE
```



## ntapi::ntrtl::RtlDisableThreadProfiling

*Function*

```rust
fn RtlDisableThreadProfiling(PerformanceDataHandle: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlDllShutdownInProgress

*Function*

```rust
fn RtlDllShutdownInProgress() -> BOOLEAN
```



## ntapi::ntrtl::RtlDnsHostNameToComputerName

*Function*

```rust
fn RtlDnsHostNameToComputerName(ComputerNameString: PUNICODE_STRING, DnsHostNameString: PUNICODE_STRING, AllocateComputerNameString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlDoesFileExists_U

*Function*

```rust
fn RtlDoesFileExists_U(FileName: PWSTR) -> BOOLEAN
```



## ntapi::ntrtl::RtlDosLongPathNameToNtPathName_U_WithStatus

*Function*

```rust
fn RtlDosLongPathNameToNtPathName_U_WithStatus(DosFileName: PWSTR, NtFileName: PUNICODE_STRING, FilePart: *mut PWSTR, RelativeName: PRTL_RELATIVE_NAME_U) -> NTSTATUS
```



## ntapi::ntrtl::RtlDosLongPathNameToRelativeNtPathName_U_WithStatus

*Function*

```rust
fn RtlDosLongPathNameToRelativeNtPathName_U_WithStatus(DosFileName: PWSTR, NtFileName: PUNICODE_STRING, FilePart: *mut PWSTR, RelativeName: PRTL_RELATIVE_NAME_U) -> NTSTATUS
```



## ntapi::ntrtl::RtlDosPathNameToNtPathName_U

*Function*

```rust
fn RtlDosPathNameToNtPathName_U(DosFileName: PWSTR, NtFileName: PUNICODE_STRING, FilePart: *mut PWSTR, RelativeName: PRTL_RELATIVE_NAME_U) -> BOOLEAN
```



## ntapi::ntrtl::RtlDosPathNameToNtPathName_U_WithStatus

*Function*

```rust
fn RtlDosPathNameToNtPathName_U_WithStatus(DosFileName: PWSTR, NtFileName: PUNICODE_STRING, FilePart: *mut PWSTR, RelativeName: PRTL_RELATIVE_NAME_U) -> NTSTATUS
```



## ntapi::ntrtl::RtlDosPathNameToRelativeNtPathName_U

*Function*

```rust
fn RtlDosPathNameToRelativeNtPathName_U(DosFileName: PWSTR, NtFileName: PUNICODE_STRING, FilePart: *mut PWSTR, RelativeName: PRTL_RELATIVE_NAME_U) -> BOOLEAN
```



## ntapi::ntrtl::RtlDosPathNameToRelativeNtPathName_U_WithStatus

*Function*

```rust
fn RtlDosPathNameToRelativeNtPathName_U_WithStatus(DosFileName: PWSTR, NtFileName: PUNICODE_STRING, FilePart: *mut PWSTR, RelativeName: PRTL_RELATIVE_NAME_U) -> NTSTATUS
```



## ntapi::ntrtl::RtlDosPathSeperatorsString

*Static*

```rust
unsafe static mut RtlDosPathSeperatorsString: UNICODE_STRING
```



## ntapi::ntrtl::RtlDosSearchPath_U

*Function*

```rust
fn RtlDosSearchPath_U(Path: PWSTR, FileName: PWSTR, Extension: PWSTR, BufferLength: ULONG, Buffer: PWSTR, FilePart: *mut PWSTR) -> ULONG
```



## ntapi::ntrtl::RtlDosSearchPath_Ustr

*Function*

```rust
fn RtlDosSearchPath_Ustr(Flags: ULONG, Path: PUNICODE_STRING, FileName: PUNICODE_STRING, DefaultExtension: PUNICODE_STRING, StaticString: PUNICODE_STRING, DynamicString: PUNICODE_STRING, FullFileNameOut: *mut PCUNICODE_STRING, FilePartPrefixCch: *mut SIZE_T, BytesRequired: *mut SIZE_T) -> NTSTATUS
```



## ntapi::ntrtl::RtlDowncaseUnicodeChar

*Function*

```rust
fn RtlDowncaseUnicodeChar(SourceCharacter: WCHAR) -> WCHAR
```



## ntapi::ntrtl::RtlDowncaseUnicodeString

*Function*

```rust
fn RtlDowncaseUnicodeString(DestinationString: PUNICODE_STRING, SourceString: PCUNICODE_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlDuplicateUnicodeString

*Function*

```rust
fn RtlDuplicateUnicodeString(Flags: ULONG, StringIn: PCUNICODE_STRING, StringOut: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlEmptyAtomTable

*Function*

```rust
fn RtlEmptyAtomTable(AtomTableHandle: PVOID, IncludePinnedAtoms: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlEmptyBucketsHashTable

*Function*

```rust
fn RtlEmptyBucketsHashTable(HashTable: &RTL_DYNAMIC_HASH_TABLE) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntrtl::RtlEnableThreadProfiling

*Function*

```rust
fn RtlEnableThreadProfiling(ThreadHandle: HANDLE, Flags: ULONG, HardwareCounters: ULONG64, PerformanceDataHandle: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlEncodePointer

*Function*

```rust
fn RtlEncodePointer(Ptr: PVOID) -> PVOID
```



## ntapi::ntrtl::RtlEncodeRemotePointer

*Function*

```rust
fn RtlEncodeRemotePointer(ProcessHandle: HANDLE, Pointer: PVOID, EncodedPointer: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlEncodeSystemPointer

*Function*

```rust
fn RtlEncodeSystemPointer(Ptr: PVOID) -> PVOID
```



## ntapi::ntrtl::RtlEndEnumerationHashTable

*Function*

```rust
fn RtlEndEnumerationHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Enumerator: PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR)
```



## ntapi::ntrtl::RtlEndStrongEnumerationHashTable

*Function*

```rust
fn RtlEndStrongEnumerationHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Enumerator: PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR)
```



## ntapi::ntrtl::RtlEndWeakEnumerationHashTable

*Function*

```rust
fn RtlEndWeakEnumerationHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Enumerator: PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR)
```



## ntapi::ntrtl::RtlEnterCriticalSection

*Function*

```rust
fn RtlEnterCriticalSection(CriticalSection: PRTL_CRITICAL_SECTION) -> NTSTATUS
```



## ntapi::ntrtl::RtlEnumProcessHeaps

*Function*

```rust
fn RtlEnumProcessHeaps(EnumRoutine: PRTL_ENUM_HEAPS_ROUTINE, Parameter: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlEnumerateEntryHashTable

*Function*

```rust
fn RtlEnumerateEntryHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Enumerator: PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR) -> PRTL_DYNAMIC_HASH_TABLE_ENTRY
```



## ntapi::ntrtl::RtlEnumerateGenericTable

*Function*

```rust
fn RtlEnumerateGenericTable(Table: PRTL_GENERIC_TABLE, Restart: BOOLEAN) -> PVOID
```



## ntapi::ntrtl::RtlEnumerateGenericTableAvl

*Function*

```rust
fn RtlEnumerateGenericTableAvl(Table: PRTL_AVL_TABLE, Restart: BOOLEAN) -> PVOID
```



## ntapi::ntrtl::RtlEnumerateGenericTableLikeADirectory

*Function*

```rust
fn RtlEnumerateGenericTableLikeADirectory(Table: PRTL_AVL_TABLE, MatchFunction: PRTL_AVL_MATCH_FUNCTION, MatchData: PVOID, NextFlag: ULONG, RestartKey: *mut PVOID, DeleteCount: PULONG, Buffer: PVOID) -> PVOID
```



## ntapi::ntrtl::RtlEnumerateGenericTableWithoutSplaying

*Function*

```rust
fn RtlEnumerateGenericTableWithoutSplaying(Table: PRTL_GENERIC_TABLE, RestartKey: *mut PVOID) -> PVOID
```



## ntapi::ntrtl::RtlEnumerateGenericTableWithoutSplayingAvl

*Function*

```rust
fn RtlEnumerateGenericTableWithoutSplayingAvl(Table: PRTL_AVL_TABLE, RestartKey: *mut PVOID) -> PVOID
```



## ntapi::ntrtl::RtlEqualComputerName

*Function*

```rust
fn RtlEqualComputerName(String1: PUNICODE_STRING, String2: PUNICODE_STRING) -> BOOLEAN
```



## ntapi::ntrtl::RtlEqualDomainName

*Function*

```rust
fn RtlEqualDomainName(String1: PUNICODE_STRING, String2: PUNICODE_STRING) -> BOOLEAN
```



## ntapi::ntrtl::RtlEqualPrefixSid

*Function*

```rust
fn RtlEqualPrefixSid(Sid1: PSID, Sid2: PSID) -> BOOLEAN
```



## ntapi::ntrtl::RtlEqualSid

*Function*

```rust
fn RtlEqualSid(Sid1: PSID, Sid2: PSID) -> BOOLEAN
```



## ntapi::ntrtl::RtlEqualString

*Function*

```rust
fn RtlEqualString(String1: *const STRING, String2: *const STRING, CaseInSensitive: BOOLEAN) -> BOOLEAN
```



## ntapi::ntrtl::RtlEqualUnicodeString

*Function*

```rust
fn RtlEqualUnicodeString(String1: PCUNICODE_STRING, String2: PCUNICODE_STRING, CaseInSensitive: BOOLEAN) -> BOOLEAN
```



## ntapi::ntrtl::RtlEraseUnicodeString

*Function*

```rust
fn RtlEraseUnicodeString(String: PUNICODE_STRING)
```



## ntapi::ntrtl::RtlExitUserProcess

*Function*

```rust
fn RtlExitUserProcess(ExitStatus: NTSTATUS)
```



## ntapi::ntrtl::RtlExitUserThread

*Function*

```rust
fn RtlExitUserThread(ExitStatus: NTSTATUS)
```



## ntapi::ntrtl::RtlExpandEnvironmentStrings

*Function*

```rust
fn RtlExpandEnvironmentStrings(Environment: PVOID, Src: PWSTR, SrcLength: SIZE_T, Dst: PWSTR, DstLength: SIZE_T, ReturnLength: PSIZE_T) -> NTSTATUS
```



## ntapi::ntrtl::RtlExpandEnvironmentStrings_U

*Function*

```rust
fn RtlExpandEnvironmentStrings_U(Environment: PVOID, Source: PUNICODE_STRING, Destination: PUNICODE_STRING, ReturnedLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlExpandHashTable

*Function*

```rust
fn RtlExpandHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE) -> BOOLEAN
```



## ntapi::ntrtl::RtlExtendHeap

*Function*

```rust
fn RtlExtendHeap(HeapHandle: PVOID, Flags: ULONG, Base: PVOID, Size: SIZE_T) -> NTSTATUS
```



## ntapi::ntrtl::RtlExtendMemoryBlockLookaside

*Function*

```rust
fn RtlExtendMemoryBlockLookaside(MemoryBlockLookaside: PVOID, Increment: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlExtractBitMap

*Function*

```rust
fn RtlExtractBitMap(Source: PRTL_BITMAP, Destination: PRTL_BITMAP, TargetBit: ULONG, NumberOfBits: ULONG)
```



## ntapi::ntrtl::RtlFillMemoryUlong

*Function*

```rust
fn RtlFillMemoryUlong(Destination: PVOID, Length: SIZE_T, Pattern: ULONG)
```



## ntapi::ntrtl::RtlFillMemoryUlonglong

*Function*

```rust
fn RtlFillMemoryUlonglong(Destination: PVOID, Length: SIZE_T, Pattern: ULONGLONG)
```



## ntapi::ntrtl::RtlFindAceByType

*Function*

```rust
fn RtlFindAceByType(pAcl: PACL, AceType: UCHAR, pIndex: PULONG) -> PVOID
```



## ntapi::ntrtl::RtlFindCharInUnicodeString

*Function*

```rust
fn RtlFindCharInUnicodeString(Flags: ULONG, StringToSearch: PUNICODE_STRING, CharSet: PUNICODE_STRING, NonInclusivePrefixLength: PUSHORT) -> NTSTATUS
```



## ntapi::ntrtl::RtlFindClearBits

*Function*

```rust
fn RtlFindClearBits(BitMapHeader: PRTL_BITMAP, NumberToFind: ULONG, HintIndex: ULONG) -> ULONG
```



## ntapi::ntrtl::RtlFindClearBitsAndSet

*Function*

```rust
fn RtlFindClearBitsAndSet(BitMapHeader: PRTL_BITMAP, NumberToFind: ULONG, HintIndex: ULONG) -> ULONG
```



## ntapi::ntrtl::RtlFindClearRuns

*Function*

```rust
fn RtlFindClearRuns(BitMapHeader: PRTL_BITMAP, RunArray: PRTL_BITMAP_RUN, SizeOfRunArray: ULONG, LocateLongestRuns: BOOLEAN) -> ULONG
```



## ntapi::ntrtl::RtlFindClosestEncodableLength

*Function*

```rust
fn RtlFindClosestEncodableLength(SourceLength: ULONGLONG, TargetLength: PULONGLONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlFindExportedRoutineByName

*Function*

```rust
fn RtlFindExportedRoutineByName(BaseOfImage: PVOID, RoutineName: PSTR) -> PVOID
```



## ntapi::ntrtl::RtlFindFirstRunClear

*Function*

```rust
fn RtlFindFirstRunClear(BitMapHeader: PRTL_BITMAP, StartingIndex: PULONG) -> ULONG
```



## ntapi::ntrtl::RtlFindLastBackwardRunClear

*Function*

```rust
fn RtlFindLastBackwardRunClear(BitMapHeader: PRTL_BITMAP, FromIndex: ULONG, StartingRunIndex: PULONG) -> ULONG
```



## ntapi::ntrtl::RtlFindLeastSignificantBit

*Function*

```rust
fn RtlFindLeastSignificantBit(Set: ULONGLONG) -> CCHAR
```



## ntapi::ntrtl::RtlFindLongestRunClear

*Function*

```rust
fn RtlFindLongestRunClear(BitMapHeader: PRTL_BITMAP, StartingIndex: PULONG) -> ULONG
```



## ntapi::ntrtl::RtlFindMessage

*Function*

```rust
fn RtlFindMessage(DllHandle: PVOID, MessageTableId: ULONG, MessageLanguageId: ULONG, MessageId: ULONG, MessageEntry: *mut PMESSAGE_RESOURCE_ENTRY) -> NTSTATUS
```



## ntapi::ntrtl::RtlFindMostSignificantBit

*Function*

```rust
fn RtlFindMostSignificantBit(Set: ULONGLONG) -> CCHAR
```



## ntapi::ntrtl::RtlFindNextForwardRunClear

*Function*

```rust
fn RtlFindNextForwardRunClear(BitMapHeader: PRTL_BITMAP, FromIndex: ULONG, StartingRunIndex: PULONG) -> ULONG
```



## ntapi::ntrtl::RtlFindSetBits

*Function*

```rust
fn RtlFindSetBits(BitMapHeader: PRTL_BITMAP, NumberToFind: ULONG, HintIndex: ULONG) -> ULONG
```



## ntapi::ntrtl::RtlFindSetBitsAndClear

*Function*

```rust
fn RtlFindSetBitsAndClear(BitMapHeader: PRTL_BITMAP, NumberToFind: ULONG, HintIndex: ULONG) -> ULONG
```



## ntapi::ntrtl::RtlFindSetBitsAndClearEx

*Function*

```rust
fn RtlFindSetBitsAndClearEx(BitMapHeader: PRTL_BITMAP_EX, NumberToFind: ULONG64, HintIndex: ULONG64) -> ULONG64
```



## ntapi::ntrtl::RtlFindSetBitsEx

*Function*

```rust
fn RtlFindSetBitsEx(BitMapHeader: PRTL_BITMAP_EX, NumberToFind: ULONG64, HintIndex: ULONG64) -> ULONG64
```



## ntapi::ntrtl::RtlFindUnicodePrefix

*Function*

```rust
fn RtlFindUnicodePrefix(PrefixTable: PUNICODE_PREFIX_TABLE, FullName: PCUNICODE_STRING, CaseInsensitiveIndex: ULONG) -> PUNICODE_PREFIX_TABLE_ENTRY
```



## ntapi::ntrtl::RtlFindUnicodeSubstring

*Function*

```rust
fn RtlFindUnicodeSubstring(FullString: PUNICODE_STRING, SearchString: PUNICODE_STRING, CaseInSensitive: BOOLEAN) -> PWCHAR
```



## ntapi::ntrtl::RtlFirstFreeAce

*Function*

```rust
fn RtlFirstFreeAce(Acl: PACL, FirstFree: *mut PVOID) -> BOOLEAN
```



## ntapi::ntrtl::RtlFlsAlloc

*Function*

```rust
fn RtlFlsAlloc(Callback: PFLS_CALLBACK_FUNCTION, FlsIndex: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlFlsFree

*Function*

```rust
fn RtlFlsFree(FlsIndex: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlFlushHeaps

*Function*

```rust
fn RtlFlushHeaps()
```



## ntapi::ntrtl::RtlFlushSecureMemoryCache

*Function*

```rust
fn RtlFlushSecureMemoryCache(MemoryCache: PVOID, MemoryLength: SIZE_T) -> BOOLEAN
```



## ntapi::ntrtl::RtlFormatCurrentUserKeyPath

*Function*

```rust
fn RtlFormatCurrentUserKeyPath(CurrentUserKeyPath: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlFormatMessage

*Function*

```rust
fn RtlFormatMessage(MessageFormat: PWSTR, MaximumWidth: ULONG, IgnoreInserts: BOOLEAN, ArgumentsAreAnsi: BOOLEAN, ArgumentsAreAnArray: BOOLEAN, Arguments: *mut va_list, Buffer: PWSTR, Length: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlFormatMessageEx

*Function*

```rust
fn RtlFormatMessageEx(MessageFormat: PWSTR, MaximumWidth: ULONG, IgnoreInserts: BOOLEAN, ArgumentsAreAnsi: BOOLEAN, ArgumentsAreAnArray: BOOLEAN, Arguments: *mut va_list, Buffer: PWSTR, Length: ULONG, ReturnLength: PULONG, ParseContext: PPARSE_MESSAGE_CONTEXT) -> NTSTATUS
```



## ntapi::ntrtl::RtlFreeAnsiString

*Function*

```rust
fn RtlFreeAnsiString(AnsiString: PANSI_STRING)
```



## ntapi::ntrtl::RtlFreeHandle

*Function*

```rust
fn RtlFreeHandle(HandleTable: PRTL_HANDLE_TABLE, Handle: PRTL_HANDLE_TABLE_ENTRY) -> BOOLEAN
```



## ntapi::ntrtl::RtlFreeHeap

*Function*

```rust
fn RtlFreeHeap(HeapHandle: PVOID, Flags: ULONG, BaseAddress: PVOID) -> BOOLEAN
```



## ntapi::ntrtl::RtlFreeMemoryBlockLookaside

*Function*

```rust
fn RtlFreeMemoryBlockLookaside(MemoryBlockLookaside: PVOID, Block: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlFreeOemString

*Function*

```rust
fn RtlFreeOemString(OemString: POEM_STRING)
```



## ntapi::ntrtl::RtlFreeSid

*Function*

```rust
fn RtlFreeSid(Sid: PSID) -> PVOID
```



## ntapi::ntrtl::RtlFreeToPeb

*Function*

```rust
fn RtlFreeToPeb(Block: PVOID, Size: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlFreeUnicodeString

*Function*

```rust
fn RtlFreeUnicodeString(UnicodeString: PUNICODE_STRING)
```



## ntapi::ntrtl::RtlFreeUserStack

*Function*

```rust
fn RtlFreeUserStack(AllocationBase: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlGUIDFromString

*Function*

```rust
fn RtlGUIDFromString(GuidString: PCUNICODE_STRING, Guid: *mut GUID) -> NTSTATUS
```



## ntapi::ntrtl::RtlGenerate8dot3Name

*Function*

```rust
fn RtlGenerate8dot3Name(Name: PCUNICODE_STRING, AllowExtendedCharacters: BOOLEAN, Context: PGENERATE_NAME_CONTEXT, Name8dot3: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetAce

*Function*

```rust
fn RtlGetAce(Acl: PACL, AceIndex: ULONG, Ace: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetActiveConsoleId

*Function*

```rust
fn RtlGetActiveConsoleId() -> ULONG
```



## ntapi::ntrtl::RtlGetAppContainerNamedObjectPath

*Function*

```rust
fn RtlGetAppContainerNamedObjectPath(Token: HANDLE, AppContainerSid: PSID, RelativePath: BOOLEAN, ObjectPath: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetAppContainerParent

*Function*

```rust
fn RtlGetAppContainerParent(AppContainerSid: PSID, AppContainerSidParent: *mut PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetAppContainerSidType

*Function*

```rust
fn RtlGetAppContainerSidType(AppContainerSid: PSID, AppContainerSidType: PAPPCONTAINER_SID_TYPE) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetCallersAddress

*Function*

```rust
fn RtlGetCallersAddress(CallersAddress: *mut PVOID, CallersCaller: *mut PVOID)
```



## ntapi::ntrtl::RtlGetCompressionWorkSpaceSize

*Function*

```rust
fn RtlGetCompressionWorkSpaceSize(CompressionFormatAndEngine: USHORT, CompressBufferWorkSpaceSize: PULONG, CompressFragmentWorkSpaceSize: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetConsoleSessionForegroundProcessId

*Function*

```rust
fn RtlGetConsoleSessionForegroundProcessId() -> ULONGLONG
```



## ntapi::ntrtl::RtlGetControlSecurityDescriptor

*Function*

```rust
fn RtlGetControlSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, Control: PSECURITY_DESCRIPTOR_CONTROL, Revision: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetCriticalSectionRecursionCount

*Function*

```rust
fn RtlGetCriticalSectionRecursionCount(CriticalSection: PRTL_CRITICAL_SECTION) -> ULONG
```



## ntapi::ntrtl::RtlGetCurrentDirectory_U

*Function*

```rust
fn RtlGetCurrentDirectory_U(BufferLength: ULONG, Buffer: PWSTR) -> ULONG
```



## ntapi::ntrtl::RtlGetCurrentPeb

*Function*

```rust
fn RtlGetCurrentPeb() -> PPEB
```



## ntapi::ntrtl::RtlGetCurrentProcessorNumber

*Function*

```rust
fn RtlGetCurrentProcessorNumber() -> ULONG
```



## ntapi::ntrtl::RtlGetCurrentProcessorNumberEx

*Function*

```rust
fn RtlGetCurrentProcessorNumberEx(ProcessorNumber: PPROCESSOR_NUMBER)
```



## ntapi::ntrtl::RtlGetCurrentServiceSessionId

*Function*

```rust
fn RtlGetCurrentServiceSessionId() -> ULONG
```



## ntapi::ntrtl::RtlGetCurrentTransaction

*Function*

```rust
fn RtlGetCurrentTransaction() -> HANDLE
```



## ntapi::ntrtl::RtlGetDaclSecurityDescriptor

*Function*

```rust
fn RtlGetDaclSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, DaclPresent: PBOOLEAN, Dacl: *mut PACL, DaclDefaulted: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetElementGenericTable

*Function*

```rust
fn RtlGetElementGenericTable(Table: PRTL_GENERIC_TABLE, I: ULONG) -> PVOID
```



## ntapi::ntrtl::RtlGetElementGenericTableAvl

*Function*

```rust
fn RtlGetElementGenericTableAvl(Table: PRTL_AVL_TABLE, I: ULONG) -> PVOID
```



## ntapi::ntrtl::RtlGetEnabledExtendedAndSupervisorFeatures

*Function*

```rust
fn RtlGetEnabledExtendedAndSupervisorFeatures(FeatureMask: ULONG64) -> ULONG64
```



## ntapi::ntrtl::RtlGetEnabledExtendedFeatures

*Function*

```rust
fn RtlGetEnabledExtendedFeatures(FeatureMask: ULONG64) -> ULONG64
```



## ntapi::ntrtl::RtlGetExePath

*Function*

```rust
fn RtlGetExePath() -> PWSTR
```



## ntapi::ntrtl::RtlGetExtendedContextLength

*Function*

```rust
fn RtlGetExtendedContextLength(ContextFlags: ULONG, ContextLength: PULONG) -> ULONG
```



## ntapi::ntrtl::RtlGetExtendedFeaturesMask

*Function*

```rust
fn RtlGetExtendedFeaturesMask(ContextEx: PCONTEXT_EX) -> ULONG64
```



## ntapi::ntrtl::RtlGetFrame

*Function*

```rust
fn RtlGetFrame() -> PTEB_ACTIVE_FRAME
```



## ntapi::ntrtl::RtlGetFullPathName_U

*Function*

```rust
fn RtlGetFullPathName_U(FileName: PWSTR, BufferLength: ULONG, Buffer: PWSTR, FilePart: *mut PWSTR) -> ULONG
```



## ntapi::ntrtl::RtlGetFullPathName_UEx

*Function*

```rust
fn RtlGetFullPathName_UEx(FileName: PWSTR, BufferLength: ULONG, Buffer: PWSTR, FilePart: *mut PWSTR, BytesRequired: *mut ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetFullPathName_UstrEx

*Function*

```rust
fn RtlGetFullPathName_UstrEx(FileName: PUNICODE_STRING, StaticString: PUNICODE_STRING, DynamicString: PUNICODE_STRING, StringUsed: *mut PUNICODE_STRING, FilePartPrefixCch: *mut SIZE_T, NameInvalid: PBOOLEAN, InputPathType: *mut RTL_PATH_TYPE, BytesRequired: *mut SIZE_T) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetFunctionTableListHead

*Function*

```rust
fn RtlGetFunctionTableListHead() -> PLIST_ENTRY
```



## ntapi::ntrtl::RtlGetGroupSecurityDescriptor

*Function*

```rust
fn RtlGetGroupSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, Group: *mut PSID, GroupDefaulted: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetIntegerAtom

*Function*

```rust
fn RtlGetIntegerAtom(AtomName: PWSTR, IntegerAtom: PUSHORT) -> BOOLEAN
```



## ntapi::ntrtl::RtlGetLastNtStatus

*Function*

```rust
fn RtlGetLastNtStatus() -> NTSTATUS
```



## ntapi::ntrtl::RtlGetLastWin32Error

*Function*

```rust
fn RtlGetLastWin32Error() -> LONG
```



## ntapi::ntrtl::RtlGetLengthWithoutLastFullDosOrNtPathElement

*Function*

```rust
fn RtlGetLengthWithoutLastFullDosOrNtPathElement(Flags: ULONG, PathString: PUNICODE_STRING, Length: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetLengthWithoutTrailingPathSeperators

*Function*

```rust
fn RtlGetLengthWithoutTrailingPathSeperators(Flags: ULONG, PathString: PUNICODE_STRING, Length: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetLocaleFileMappingAddress

*Function*

```rust
fn RtlGetLocaleFileMappingAddress(BaseAddress: *mut PVOID, DefaultLocaleId: PLCID, DefaultCasingTableSize: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetLongestNtPathLength

*Function*

```rust
fn RtlGetLongestNtPathLength() -> ULONG
```



## ntapi::ntrtl::RtlGetNativeSystemInformation

*Function*

```rust
fn RtlGetNativeSystemInformation(SystemInformationClass: ULONG, NativeSystemInformation: PVOID, InformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetNextEntryHashTable

*Function*

```rust
fn RtlGetNextEntryHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Context: PRTL_DYNAMIC_HASH_TABLE_CONTEXT) -> PRTL_DYNAMIC_HASH_TABLE_ENTRY
```



## ntapi::ntrtl::RtlGetNtGlobalFlags

*Function*

```rust
fn RtlGetNtGlobalFlags() -> ULONG
```



## ntapi::ntrtl::RtlGetNtProductType

*Function*

```rust
fn RtlGetNtProductType(NtProductType: PNT_PRODUCT_TYPE) -> BOOLEAN
```



## ntapi::ntrtl::RtlGetNtSystemRoot

*Function*

```rust
fn RtlGetNtSystemRoot() -> PWSTR
```



## ntapi::ntrtl::RtlGetNtVersionNumbers

*Function*

```rust
fn RtlGetNtVersionNumbers(NtMajorVersion: PULONG, NtMinorVersion: PULONG, NtBuildNumber: PULONG)
```



## ntapi::ntrtl::RtlGetOwnerSecurityDescriptor

*Function*

```rust
fn RtlGetOwnerSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, Owner: *mut PSID, OwnerDefaulted: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetParentLocaleName

*Function*

```rust
fn RtlGetParentLocaleName(LocaleName: PWSTR, ParentLocaleName: PUNICODE_STRING, Flags: ULONG, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetPersistedStateLocation

*Function*

```rust
fn RtlGetPersistedStateLocation(SourceID: PCWSTR, CustomValue: PCWSTR, DefaultPath: PCWSTR, StateLocationType: STATE_LOCATION_TYPE, TargetPath: PWCHAR, BufferLengthIn: ULONG, BufferLengthOut: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetProcessHeaps

*Function*

```rust
fn RtlGetProcessHeaps(NumberOfHeaps: ULONG, ProcessHeaps: *mut PVOID) -> ULONG
```



## ntapi::ntrtl::RtlGetSaclSecurityDescriptor

*Function*

```rust
fn RtlGetSaclSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, SaclPresent: PBOOLEAN, Sacl: *mut PACL, SaclDefaulted: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetSearchPath

*Function*

```rust
fn RtlGetSearchPath(SearchPathA: *mut PWSTR) -> BOOLEAN
```



## ntapi::ntrtl::RtlGetSecurityDescriptorRMControl

*Function*

```rust
fn RtlGetSecurityDescriptorRMControl(SecurityDescriptor: PSECURITY_DESCRIPTOR, RMControl: PUCHAR) -> BOOLEAN
```



## ntapi::ntrtl::RtlGetSetBootStatusData

*Function*

```rust
fn RtlGetSetBootStatusData(FileHandle: HANDLE, Read: BOOLEAN, DataClass: RTL_BSD_ITEM_TYPE, Buffer: PVOID, BufferSize: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetSuiteMask

*Function*

```rust
fn RtlGetSuiteMask() -> ULONG
```



## ntapi::ntrtl::RtlGetThreadErrorMode

*Function*

```rust
fn RtlGetThreadErrorMode() -> ULONG
```



## ntapi::ntrtl::RtlGetTokenNamedObjectPath

*Function*

```rust
fn RtlGetTokenNamedObjectPath(Token: HANDLE, Sid: PSID, ObjectPath: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlGetUnloadEventTrace

*Function*

```rust
fn RtlGetUnloadEventTrace() -> PRTL_UNLOAD_EVENT_TRACE
```



## ntapi::ntrtl::RtlGetUnloadEventTraceEx

*Function*

```rust
fn RtlGetUnloadEventTraceEx(ElementSize: *mut PULONG, ElementCount: *mut PULONG, EventTrace: *mut PVOID)
```



## ntapi::ntrtl::RtlGetUserInfoHeap

*Function*

```rust
fn RtlGetUserInfoHeap(HeapHandle: PVOID, Flags: ULONG, BaseAddress: PVOID, UserValue: *mut PVOID, UserFlags: PULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlGetVersion

*Function*

```rust
fn RtlGetVersion(lpVersionInformation: PRTL_OSVERSIONINFOW) -> NTSTATUS
```



## ntapi::ntrtl::RtlGuardCheckLongJumpTarget

*Function*

```rust
fn RtlGuardCheckLongJumpTarget(PcValue: PVOID, IsFastFail: BOOL, IsLongJumpTarget: PBOOL) -> NTSTATUS
```



## ntapi::ntrtl::RtlHashUnicodeString

*Function*

```rust
fn RtlHashUnicodeString(String: PCUNICODE_STRING, CaseInSensitive: BOOLEAN, HashAlgorithm: ULONG, HashValue: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlIdentifierAuthoritySid

*Function*

```rust
fn RtlIdentifierAuthoritySid(Sid: PSID) -> PSID_IDENTIFIER_AUTHORITY
```



## ntapi::ntrtl::RtlIdnToAscii

*Function*

```rust
fn RtlIdnToAscii(Flags: ULONG, SourceString: PCWSTR, SourceStringLength: LONG, DestinationString: PWSTR, DestinationStringLength: PLONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlIdnToNameprepUnicode

*Function*

```rust
fn RtlIdnToNameprepUnicode(Flags: ULONG, SourceString: PCWSTR, SourceStringLength: LONG, DestinationString: PWSTR, DestinationStringLength: PLONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlIdnToUnicode

*Function*

```rust
fn RtlIdnToUnicode(Flags: ULONG, SourceString: PCWSTR, SourceStringLength: LONG, DestinationString: PWSTR, DestinationStringLength: PLONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlImageDirectoryEntryToData

*Function*

```rust
fn RtlImageDirectoryEntryToData(BaseOfImage: PVOID, MappedAsImage: BOOLEAN, DirectoryEntry: USHORT, Size: PULONG) -> PVOID
```



## ntapi::ntrtl::RtlImageNtHeader

*Function*

```rust
fn RtlImageNtHeader(BaseOfImage: PVOID) -> PIMAGE_NT_HEADERS
```



## ntapi::ntrtl::RtlImageNtHeaderEx

*Function*

```rust
fn RtlImageNtHeaderEx(Flags: ULONG, BaseOfImage: PVOID, Size: ULONG64, OutHeaders: *mut PIMAGE_NT_HEADERS) -> NTSTATUS
```



## ntapi::ntrtl::RtlImageRvaToSection

*Function*

```rust
fn RtlImageRvaToSection(NtHeaders: PIMAGE_NT_HEADERS, BaseOfImage: PVOID, Rva: ULONG) -> PIMAGE_SECTION_HEADER
```



## ntapi::ntrtl::RtlImageRvaToVa

*Function*

```rust
fn RtlImageRvaToVa(NtHeaders: PIMAGE_NT_HEADERS, BaseOfImage: PVOID, Rva: ULONG, LastRvaSection: *mut PIMAGE_SECTION_HEADER) -> PVOID
```



## ntapi::ntrtl::RtlImpersonateSelf

*Function*

```rust
fn RtlImpersonateSelf(ImpersonationLevel: SECURITY_IMPERSONATION_LEVEL) -> NTSTATUS
```



## ntapi::ntrtl::RtlImpersonateSelfEx

*Function*

```rust
fn RtlImpersonateSelfEx(ImpersonationLevel: SECURITY_IMPERSONATION_LEVEL, AdditionalAccess: ACCESS_MASK, ThreadToken: PHANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlInitAnsiString

*Function*

```rust
fn RtlInitAnsiString(DestinationString: PANSI_STRING, SourceString: PCSZ)
```



## ntapi::ntrtl::RtlInitAnsiStringEx

*Function*

```rust
fn RtlInitAnsiStringEx(DestinationString: PANSI_STRING, SourceString: PCSZ) -> NTSTATUS
```



## ntapi::ntrtl::RtlInitBarrier

*Function*

```rust
fn RtlInitBarrier(Barrier: PRTL_BARRIER, TotalThreads: ULONG, SpinCount: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlInitCodePageTable

*Function*

```rust
fn RtlInitCodePageTable(TableBase: PUSHORT, CodePageTable: PCPTABLEINFO)
```



## ntapi::ntrtl::RtlInitEmptyUnicodeString

*Function*

```rust
fn RtlInitEmptyUnicodeString(UnicodeString: & mut winapi::shared::ntdef::UNICODE_STRING, Buffer: winapi::shared::ntdef::PWCHAR, MaximumLength: winapi::shared::ntdef::USHORT)
```



## ntapi::ntrtl::RtlInitEnumerationHashTable

*Function*

```rust
fn RtlInitEnumerationHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Enumerator: PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR) -> BOOLEAN
```



## ntapi::ntrtl::RtlInitHashTableContext

*Function*

```rust
fn RtlInitHashTableContext(Context: & mut RTL_DYNAMIC_HASH_TABLE_CONTEXT)
```



## ntapi::ntrtl::RtlInitHashTableContextFromEnumerator

*Function*

```rust
fn RtlInitHashTableContextFromEnumerator(Context: & mut RTL_DYNAMIC_HASH_TABLE_CONTEXT, Enumerator: &RTL_DYNAMIC_HASH_TABLE_ENUMERATOR)
```



## ntapi::ntrtl::RtlInitNlsTables

*Function*

```rust
fn RtlInitNlsTables(AnsiNlsBase: PUSHORT, OemNlsBase: PUSHORT, LanguageNlsBase: PUSHORT, TableInfo: PNLSTABLEINFO)
```



## ntapi::ntrtl::RtlInitString

*Function*

```rust
fn RtlInitString(DestinationString: PSTRING, SourceString: PCSZ)
```



## ntapi::ntrtl::RtlInitStringEx

*Function*

```rust
fn RtlInitStringEx(DestinationString: PSTRING, SourceString: PCSZ) -> NTSTATUS
```



## ntapi::ntrtl::RtlInitStrongEnumerationHashTable

*Function*

```rust
fn RtlInitStrongEnumerationHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Enumerator: PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR) -> BOOLEAN
```



## ntapi::ntrtl::RtlInitUnicodeString

*Function*

```rust
fn RtlInitUnicodeString(DestinationString: PUNICODE_STRING, SourceString: PCWSTR)
```



## ntapi::ntrtl::RtlInitUnicodeStringEx

*Function*

```rust
fn RtlInitUnicodeStringEx(DestinationString: PUNICODE_STRING, SourceString: PCWSTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlInitWeakEnumerationHashTable

*Function*

```rust
fn RtlInitWeakEnumerationHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Enumerator: PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR) -> BOOLEAN
```



## ntapi::ntrtl::RtlInitializeBitMap

*Function*

```rust
fn RtlInitializeBitMap(BitMapHeader: PRTL_BITMAP, BitMapBuffer: PULONG, SizeOfBitMap: ULONG)
```



## ntapi::ntrtl::RtlInitializeBitMapEx

*Function*

```rust
fn RtlInitializeBitMapEx(BitMapHeader: PRTL_BITMAP_EX, BitMapBuffer: PULONG64, SizeOfBitMap: ULONG64)
```



## ntapi::ntrtl::RtlInitializeConditionVariable

*Function*

```rust
fn RtlInitializeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE)
```



## ntapi::ntrtl::RtlInitializeContext

*Function*

```rust
fn RtlInitializeContext(Process: HANDLE, Context: PCONTEXT, Parameter: PVOID, InitialPc: PVOID, InitialSp: PVOID)
```



## ntapi::ntrtl::RtlInitializeCriticalSection

*Function*

```rust
fn RtlInitializeCriticalSection(CriticalSection: PRTL_CRITICAL_SECTION) -> NTSTATUS
```



## ntapi::ntrtl::RtlInitializeCriticalSectionAndSpinCount

*Function*

```rust
fn RtlInitializeCriticalSectionAndSpinCount(CriticalSection: PRTL_CRITICAL_SECTION, SpinCount: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlInitializeExtendedContext

*Function*

```rust
fn RtlInitializeExtendedContext(Context: PCONTEXT, ContextFlags: ULONG, ContextEx: *mut PCONTEXT_EX) -> ULONG
```



## ntapi::ntrtl::RtlInitializeGenericTable

*Function*

```rust
fn RtlInitializeGenericTable(Table: PRTL_GENERIC_TABLE, CompareRoutine: PRTL_GENERIC_COMPARE_ROUTINE, AllocateRoutine: PRTL_GENERIC_ALLOCATE_ROUTINE, FreeRoutine: PRTL_GENERIC_FREE_ROUTINE, TableContext: PVOID)
```



## ntapi::ntrtl::RtlInitializeGenericTableAvl

*Function*

```rust
fn RtlInitializeGenericTableAvl(Table: PRTL_AVL_TABLE, CompareRoutine: PRTL_AVL_COMPARE_ROUTINE, AllocateRoutine: PRTL_AVL_ALLOCATE_ROUTINE, FreeRoutine: PRTL_AVL_FREE_ROUTINE, TableContext: PVOID)
```



## ntapi::ntrtl::RtlInitializeHandleTable

*Function*

```rust
fn RtlInitializeHandleTable(MaximumNumberOfHandles: ULONG, SizeOfHandleTableEntry: ULONG, HandleTable: PRTL_HANDLE_TABLE)
```



## ntapi::ntrtl::RtlInitializeResource

*Function*

```rust
fn RtlInitializeResource(Resource: PRTL_RESOURCE)
```



## ntapi::ntrtl::RtlInitializeSRWLock

*Function*

```rust
fn RtlInitializeSRWLock(SRWLock: PRTL_SRWLOCK)
```



## ntapi::ntrtl::RtlInitializeSid

*Function*

```rust
fn RtlInitializeSid(Sid: PSID, IdentifierAuthority: PSID_IDENTIFIER_AUTHORITY, SubAuthorityCount: UCHAR) -> NTSTATUS
```



## ntapi::ntrtl::RtlInitializeSidEx

*Function*

```rust
fn RtlInitializeSidEx(Sid: PSID, IdentifierAuthority: PSID_IDENTIFIER_AUTHORITY, SubAuthorityCount: UCHAR) -> NTSTATUS
```



## ntapi::ntrtl::RtlInitializeSplayLinks

*Function*

```rust
fn RtlInitializeSplayLinks(Links: & mut RTL_SPLAY_LINKS)
```



## ntapi::ntrtl::RtlInitializeUnicodePrefix

*Function*

```rust
fn RtlInitializeUnicodePrefix(PrefixTable: PUNICODE_PREFIX_TABLE)
```



## ntapi::ntrtl::RtlInsertAsLeftChild

*Function*

```rust
fn RtlInsertAsLeftChild(ParentLinks: & mut RTL_SPLAY_LINKS, ChildLinks: & mut RTL_SPLAY_LINKS)
```



## ntapi::ntrtl::RtlInsertAsRightChild

*Function*

```rust
fn RtlInsertAsRightChild(ParentLinks: & mut RTL_SPLAY_LINKS, ChildLinks: & mut RTL_SPLAY_LINKS)
```



## ntapi::ntrtl::RtlInsertElementGenericTable

*Function*

```rust
fn RtlInsertElementGenericTable(Table: PRTL_GENERIC_TABLE, Buffer: PVOID, BufferSize: CLONG, NewElement: PBOOLEAN) -> PVOID
```



## ntapi::ntrtl::RtlInsertElementGenericTableAvl

*Function*

```rust
fn RtlInsertElementGenericTableAvl(Table: PRTL_AVL_TABLE, Buffer: PVOID, BufferSize: CLONG, NewElement: PBOOLEAN) -> PVOID
```



## ntapi::ntrtl::RtlInsertElementGenericTableFull

*Function*

```rust
fn RtlInsertElementGenericTableFull(Table: PRTL_GENERIC_TABLE, Buffer: PVOID, BufferSize: CLONG, NewElement: PBOOLEAN, NodeOrParent: PVOID, SearchResult: TABLE_SEARCH_RESULT) -> PVOID
```



## ntapi::ntrtl::RtlInsertElementGenericTableFullAvl

*Function*

```rust
fn RtlInsertElementGenericTableFullAvl(Table: PRTL_AVL_TABLE, Buffer: PVOID, BufferSize: CLONG, NewElement: PBOOLEAN, NodeOrParent: PVOID, SearchResult: TABLE_SEARCH_RESULT) -> PVOID
```



## ntapi::ntrtl::RtlInsertEntryHashTable

*Function*

```rust
fn RtlInsertEntryHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Entry: PRTL_DYNAMIC_HASH_TABLE_ENTRY, Signature: ULONG_PTR, Context: PRTL_DYNAMIC_HASH_TABLE_CONTEXT) -> BOOLEAN
```



## ntapi::ntrtl::RtlInsertUnicodePrefix

*Function*

```rust
fn RtlInsertUnicodePrefix(PrefixTable: PUNICODE_PREFIX_TABLE, Prefix: PUNICODE_STRING, PrefixTableEntry: PUNICODE_PREFIX_TABLE_ENTRY) -> BOOLEAN
```



## ntapi::ntrtl::RtlInt64ToUnicodeString

*Function*

```rust
fn RtlInt64ToUnicodeString(Value: ULONGLONG, Base: ULONG, String: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlIntegerToChar

*Function*

```rust
fn RtlIntegerToChar(Value: ULONG, Base: ULONG, OutputLength: LONG, String: PSTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlIntegerToUnicodeString

*Function*

```rust
fn RtlIntegerToUnicodeString(Value: ULONG, Base: ULONG, String: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlInterlockedClearBitRun

*Function*

```rust
fn RtlInterlockedClearBitRun(BitMapHeader: PRTL_BITMAP, StartingIndex: ULONG, NumberToClear: ULONG)
```



## ntapi::ntrtl::RtlInterlockedSetBitRun

*Function*

```rust
fn RtlInterlockedSetBitRun(BitMapHeader: PRTL_BITMAP, StartingIndex: ULONG, NumberToSet: ULONG)
```



## ntapi::ntrtl::RtlIpv4AddressToStringExW

*Function*

```rust
fn RtlIpv4AddressToStringExW(Address: *const in_addr, Port: USHORT, AddressString: PWSTR, AddressStringLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlIpv4StringToAddressExW

*Function*

```rust
fn RtlIpv4StringToAddressExW(AddressString: PCWSTR, Strict: BOOLEAN, Address: *mut in_addr, Port: PUSHORT) -> NTSTATUS
```



## ntapi::ntrtl::RtlIpv6AddressToStringExW

*Function*

```rust
fn RtlIpv6AddressToStringExW(Address: *const in6_addr, ScopeId: ULONG, Port: USHORT, AddressString: PWSTR, AddressStringLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlIpv6StringToAddressExW

*Function*

```rust
fn RtlIpv6StringToAddressExW(AddressString: PCWSTR, Address: *mut in6_addr, ScopeId: PULONG, Port: PUSHORT) -> NTSTATUS
```



## ntapi::ntrtl::RtlIsCapabilitySid

*Function*

```rust
fn RtlIsCapabilitySid(Sid: PSID) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsCloudFilesPlaceholder

*Function*

```rust
fn RtlIsCloudFilesPlaceholder(FileAttributes: ULONG, ReparseTag: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsCriticalSectionLocked

*Function*

```rust
fn RtlIsCriticalSectionLocked(CriticalSection: PRTL_CRITICAL_SECTION) -> LOGICAL
```



## ntapi::ntrtl::RtlIsCriticalSectionLockedByThread

*Function*

```rust
fn RtlIsCriticalSectionLockedByThread(CriticalSection: PRTL_CRITICAL_SECTION) -> LOGICAL
```



## ntapi::ntrtl::RtlIsCurrentProcess

*Function*

```rust
fn RtlIsCurrentProcess(ProcessHandle: HANDLE) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsCurrentThread

*Function*

```rust
fn RtlIsCurrentThread(ThreadHandle: HANDLE) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsCurrentThreadAttachExempt

*Function*

```rust
fn RtlIsCurrentThreadAttachExempt() -> BOOLEAN
```



## ntapi::ntrtl::RtlIsDosDeviceName_U

*Function*

```rust
fn RtlIsDosDeviceName_U(DosFileName: PWSTR) -> ULONG
```



## ntapi::ntrtl::RtlIsDosDeviceName_Ustr

*Function*

```rust
fn RtlIsDosDeviceName_Ustr(DosFileName: PUNICODE_STRING) -> ULONG
```



## ntapi::ntrtl::RtlIsElevatedRid

*Function*

```rust
fn RtlIsElevatedRid(SidAttr: PSID_AND_ATTRIBUTES) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsEqualLuid

*Function*

```rust
fn RtlIsEqualLuid(L1: &winapi::shared::ntdef::LUID, L2: &winapi::shared::ntdef::LUID) -> bool
```



## ntapi::ntrtl::RtlIsGenericTableEmpty

*Function*

```rust
fn RtlIsGenericTableEmpty(Table: PRTL_GENERIC_TABLE) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsGenericTableEmptyAvl

*Function*

```rust
fn RtlIsGenericTableEmptyAvl(Table: PRTL_AVL_TABLE) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsLeftChild

*Function*

```rust
fn RtlIsLeftChild(Links: *const RTL_SPLAY_LINKS) -> bool
```



## ntapi::ntrtl::RtlIsMultiSessionSku

*Function*

```rust
fn RtlIsMultiSessionSku() -> BOOLEAN
```



## ntapi::ntrtl::RtlIsMultiUsersInSessionSku

*Function*

```rust
fn RtlIsMultiUsersInSessionSku() -> BOOLEAN
```



## ntapi::ntrtl::RtlIsNameInExpression

*Function*

```rust
fn RtlIsNameInExpression(Expression: PUNICODE_STRING, Name: PUNICODE_STRING, IgnoreCase: BOOLEAN, UpcaseTable: PWCH) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsNameInUnUpcasedExpression

*Function*

```rust
fn RtlIsNameInUnUpcasedExpression(Expression: PUNICODE_STRING, Name: PUNICODE_STRING, IgnoreCase: BOOLEAN, UpcaseTable: PWCH) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsNonEmptyDirectoryReparsePointAllowed

*Function*

```rust
fn RtlIsNonEmptyDirectoryReparsePointAllowed(ReparseTag: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsNormalizedString

*Function*

```rust
fn RtlIsNormalizedString(NormForm: ULONG, SourceString: PCWSTR, SourceStringLength: LONG, Normalized: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlIsNullOrEmptyUnicodeString

*Function*

```rust
fn RtlIsNullOrEmptyUnicodeString(String: winapi::shared::ntdef::PUNICODE_STRING) -> bool
```



## ntapi::ntrtl::RtlIsPackageSid

*Function*

```rust
fn RtlIsPackageSid(Sid: PSID) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsParentOfChildAppContainer

*Function*

```rust
fn RtlIsParentOfChildAppContainer(ParentAppContainerSid: PSID, ChildAppContainerSid: PSID) -> NTSTATUS
```



## ntapi::ntrtl::RtlIsPartialPlaceholder

*Function*

```rust
fn RtlIsPartialPlaceholder(FileAttributes: ULONG, ReparseTag: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsPartialPlaceholderFileHandle

*Function*

```rust
fn RtlIsPartialPlaceholderFileHandle(FileHandle: HANDLE, IsPartialPlaceholder: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlIsPartialPlaceholderFileInfo

*Function*

```rust
fn RtlIsPartialPlaceholderFileInfo(InfoBuffer: *const c_void, InfoClass: FILE_INFORMATION_CLASS, IsPartialPlaceholder: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlIsProcessorFeaturePresent

*Function*

```rust
fn RtlIsProcessorFeaturePresent(ProcessorFeature: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsRightChild

*Function*

```rust
fn RtlIsRightChild(Links: *const RTL_SPLAY_LINKS) -> bool
```



## ntapi::ntrtl::RtlIsRoot

*Function*

```rust
fn RtlIsRoot(Links: *const RTL_SPLAY_LINKS) -> bool
```



## ntapi::ntrtl::RtlIsStateSeparationEnabled

*Function*

```rust
fn RtlIsStateSeparationEnabled() -> BOOLEAN
```



## ntapi::ntrtl::RtlIsTextUnicode

*Function*

```rust
fn RtlIsTextUnicode(Buffer: PVOID, Size: ULONG, Result: PULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsThreadWithinLoaderCallout

*Function*

```rust
fn RtlIsThreadWithinLoaderCallout() -> BOOLEAN
```



## ntapi::ntrtl::RtlIsUntrustedObject

*Function*

```rust
fn RtlIsUntrustedObject(Handle: HANDLE, Object: PVOID, IsUntrustedObject: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlIsValidHandle

*Function*

```rust
fn RtlIsValidHandle(HandleTable: PRTL_HANDLE_TABLE, Handle: PRTL_HANDLE_TABLE_ENTRY) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsValidIndexHandle

*Function*

```rust
fn RtlIsValidIndexHandle(HandleTable: PRTL_HANDLE_TABLE, HandleIndex: ULONG, Handle: *mut PRTL_HANDLE_TABLE_ENTRY) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsValidLocaleName

*Function*

```rust
fn RtlIsValidLocaleName(LocaleName: PWSTR, Flags: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsValidProcessTrustLabelSid

*Function*

```rust
fn RtlIsValidProcessTrustLabelSid(Sid: PSID) -> BOOLEAN
```



## ntapi::ntrtl::RtlIsZeroLuid

*Function*

```rust
fn RtlIsZeroLuid(L1: &winapi::shared::ntdef::LUID) -> bool
```



## ntapi::ntrtl::RtlKnownExceptionFilter

*Function*

```rust
fn RtlKnownExceptionFilter(ExceptionPointers: PEXCEPTION_POINTERS) -> LONG
```



## ntapi::ntrtl::RtlLCIDToCultureName

*Function*

```rust
fn RtlLCIDToCultureName(Lcid: LCID, String: PUNICODE_STRING) -> BOOLEAN
```



## ntapi::ntrtl::RtlLargeIntegerToChar

*Function*

```rust
fn RtlLargeIntegerToChar(Value: PLARGE_INTEGER, Base: ULONG, OutputLength: LONG, String: PSTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlLcidToLocaleName

*Function*

```rust
fn RtlLcidToLocaleName(lcid: LCID, LocaleName: PUNICODE_STRING, Flags: ULONG, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlLeaveCriticalSection

*Function*

```rust
fn RtlLeaveCriticalSection(CriticalSection: PRTL_CRITICAL_SECTION) -> NTSTATUS
```



## ntapi::ntrtl::RtlLeftChild

*Function*

```rust
fn RtlLeftChild(Links: &RTL_SPLAY_LINKS) -> PRTL_SPLAY_LINKS
```



## ntapi::ntrtl::RtlLengthRequiredSid

*Function*

```rust
fn RtlLengthRequiredSid(SubAuthorityCount: ULONG) -> ULONG
```



## ntapi::ntrtl::RtlLengthSecurityDescriptor

*Function*

```rust
fn RtlLengthSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR) -> ULONG
```



## ntapi::ntrtl::RtlLengthSid

*Function*

```rust
fn RtlLengthSid(Sid: PSID) -> ULONG
```



## ntapi::ntrtl::RtlLocalTimeToSystemTime

*Function*

```rust
fn RtlLocalTimeToSystemTime(LocalTime: PLARGE_INTEGER, SystemTime: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntrtl::RtlLocaleNameToLcid

*Function*

```rust
fn RtlLocaleNameToLcid(LocaleName: PWSTR, lcid: PLCID, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlLocateExtendedFeature

*Function*

```rust
fn RtlLocateExtendedFeature(ContextEx: PCONTEXT_EX, FeatureId: ULONG, Length: PULONG) -> PVOID
```



## ntapi::ntrtl::RtlLocateLegacyContext

*Function*

```rust
fn RtlLocateLegacyContext(ContextEx: PCONTEXT_EX, Length: PULONG) -> PCONTEXT
```



## ntapi::ntrtl::RtlLocateSupervisorFeature

*Function*

```rust
fn RtlLocateSupervisorFeature(XStateHeader: PXSAVE_AREA_HEADER, FeatureId: ULONG, Length: PULONG) -> PVOID
```



## ntapi::ntrtl::RtlLockBootStatusData

*Function*

```rust
fn RtlLockBootStatusData(FileHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlLockCurrentThread

*Function*

```rust
fn RtlLockCurrentThread() -> NTSTATUS
```



## ntapi::ntrtl::RtlLockHeap

*Function*

```rust
fn RtlLockHeap(HeapHandle: PVOID) -> BOOLEAN
```



## ntapi::ntrtl::RtlLockMemoryBlockLookaside

*Function*

```rust
fn RtlLockMemoryBlockLookaside(MemoryBlockLookaside: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlLockMemoryZone

*Function*

```rust
fn RtlLockMemoryZone(MemoryZone: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlLockModuleSection

*Function*

```rust
fn RtlLockModuleSection(Address: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlLookupAtomInAtomTable

*Function*

```rust
fn RtlLookupAtomInAtomTable(AtomTableHandle: PVOID, AtomName: PWSTR, Atom: PRTL_ATOM) -> NTSTATUS
```



## ntapi::ntrtl::RtlLookupElementGenericTable

*Function*

```rust
fn RtlLookupElementGenericTable(Table: PRTL_GENERIC_TABLE, Buffer: PVOID) -> PVOID
```



## ntapi::ntrtl::RtlLookupElementGenericTableAvl

*Function*

```rust
fn RtlLookupElementGenericTableAvl(Table: PRTL_AVL_TABLE, Buffer: PVOID) -> PVOID
```



## ntapi::ntrtl::RtlLookupElementGenericTableFull

*Function*

```rust
fn RtlLookupElementGenericTableFull(Table: PRTL_GENERIC_TABLE, Buffer: PVOID, NodeOrParent: *mut PVOID, SearchResult: *mut TABLE_SEARCH_RESULT) -> PVOID
```



## ntapi::ntrtl::RtlLookupElementGenericTableFullAvl

*Function*

```rust
fn RtlLookupElementGenericTableFullAvl(Table: PRTL_AVL_TABLE, Buffer: PVOID, NodeOrParent: *mut PVOID, SearchResult: *mut TABLE_SEARCH_RESULT) -> PVOID
```



## ntapi::ntrtl::RtlLookupEntryHashTable

*Function*

```rust
fn RtlLookupEntryHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Signature: ULONG_PTR, Context: PRTL_DYNAMIC_HASH_TABLE_CONTEXT) -> PRTL_DYNAMIC_HASH_TABLE_ENTRY
```



## ntapi::ntrtl::RtlLookupFirstMatchingElementGenericTableAvl

*Function*

```rust
fn RtlLookupFirstMatchingElementGenericTableAvl(Table: PRTL_AVL_TABLE, Buffer: PVOID, RestartKey: *mut PVOID) -> PVOID
```



## ntapi::ntrtl::RtlMakeSelfRelativeSD

*Function*

```rust
fn RtlMakeSelfRelativeSD(AbsoluteSecurityDescriptor: PSECURITY_DESCRIPTOR, SelfRelativeSecurityDescriptor: PSECURITY_DESCRIPTOR, BufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlMapGenericMask

*Function*

```rust
fn RtlMapGenericMask(AccessMask: PACCESS_MASK, GenericMapping: PGENERIC_MAPPING)
```



## ntapi::ntrtl::RtlMitigationOptionStateNotConfigured

*Constant*: `RTL_IMAGE_MITIGATION_OPTION_STATE`



## ntapi::ntrtl::RtlMitigationOptionStateOff

*Constant*: `RTL_IMAGE_MITIGATION_OPTION_STATE`



## ntapi::ntrtl::RtlMitigationOptionStateOn

*Constant*: `RTL_IMAGE_MITIGATION_OPTION_STATE`



## ntapi::ntrtl::RtlMultiByteToUnicodeN

*Function*

```rust
fn RtlMultiByteToUnicodeN(UnicodeString: PWCH, MaxBytesInUnicodeString: ULONG, BytesInUnicodeString: PULONG, MultiByteString: *const CHAR, BytesInMultiByteString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlMultiByteToUnicodeSize

*Function*

```rust
fn RtlMultiByteToUnicodeSize(BytesInUnicodeString: PULONG, MultiByteString: *const CHAR, BytesInMultiByteString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlMultipleAllocateHeap

*Function*

```rust
fn RtlMultipleAllocateHeap(HeapHandle: PVOID, Flags: ULONG, Size: SIZE_T, Count: ULONG, Array: *mut PVOID) -> ULONG
```



## ntapi::ntrtl::RtlMultipleFreeHeap

*Function*

```rust
fn RtlMultipleFreeHeap(HeapHandle: PVOID, Flags: ULONG, Count: ULONG, Array: *mut PVOID) -> ULONG
```



## ntapi::ntrtl::RtlNewInstanceSecurityObject

*Function*

```rust
fn RtlNewInstanceSecurityObject(ParentDescriptorChanged: BOOLEAN, CreatorDescriptorChanged: BOOLEAN, OldClientTokenModifiedId: PLUID, NewClientTokenModifiedId: PLUID, ParentDescriptor: PSECURITY_DESCRIPTOR, CreatorDescriptor: PSECURITY_DESCRIPTOR, NewDescriptor: *mut PSECURITY_DESCRIPTOR, IsDirectoryObject: BOOLEAN, Token: HANDLE, GenericMapping: PGENERIC_MAPPING) -> NTSTATUS
```



## ntapi::ntrtl::RtlNewSecurityObject

*Function*

```rust
fn RtlNewSecurityObject(ParentDescriptor: PSECURITY_DESCRIPTOR, CreatorDescriptor: PSECURITY_DESCRIPTOR, NewDescriptor: *mut PSECURITY_DESCRIPTOR, IsDirectoryObject: BOOLEAN, Token: HANDLE, GenericMapping: PGENERIC_MAPPING) -> NTSTATUS
```



## ntapi::ntrtl::RtlNewSecurityObjectEx

*Function*

```rust
fn RtlNewSecurityObjectEx(ParentDescriptor: PSECURITY_DESCRIPTOR, CreatorDescriptor: PSECURITY_DESCRIPTOR, NewDescriptor: *mut PSECURITY_DESCRIPTOR, ObjectType: *mut GUID, IsDirectoryObject: BOOLEAN, AutoInheritFlags: ULONG, Token: HANDLE, GenericMapping: PGENERIC_MAPPING) -> NTSTATUS
```



## ntapi::ntrtl::RtlNewSecurityObjectWithMultipleInheritance

*Function*

```rust
fn RtlNewSecurityObjectWithMultipleInheritance(ParentDescriptor: PSECURITY_DESCRIPTOR, CreatorDescriptor: PSECURITY_DESCRIPTOR, NewDescriptor: *mut PSECURITY_DESCRIPTOR, ObjectType: *mut *mut GUID, GuidCount: ULONG, IsDirectoryObject: BOOLEAN, AutoInheritFlags: ULONG, Token: HANDLE, GenericMapping: PGENERIC_MAPPING) -> NTSTATUS
```



## ntapi::ntrtl::RtlNextUnicodePrefix

*Function*

```rust
fn RtlNextUnicodePrefix(PrefixTable: PUNICODE_PREFIX_TABLE, Restart: BOOLEAN) -> PUNICODE_PREFIX_TABLE_ENTRY
```



## ntapi::ntrtl::RtlNonEmptyBucketsHashTable

*Function*

```rust
fn RtlNonEmptyBucketsHashTable(HashTable: &RTL_DYNAMIC_HASH_TABLE) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntrtl::RtlNormalizeProcessParams

*Function*

```rust
fn RtlNormalizeProcessParams(ProcessParameters: PRTL_USER_PROCESS_PARAMETERS) -> PRTL_USER_PROCESS_PARAMETERS
```



## ntapi::ntrtl::RtlNormalizeString

*Function*

```rust
fn RtlNormalizeString(NormForm: ULONG, SourceString: PCWSTR, SourceStringLength: LONG, DestinationString: PWSTR, DestinationStringLength: PLONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlNtPathSeperatorString

*Static*

```rust
unsafe static mut RtlNtPathSeperatorString: UNICODE_STRING
```



## ntapi::ntrtl::RtlNtStatusToDosError

*Function*

```rust
fn RtlNtStatusToDosError(Status: NTSTATUS) -> ULONG
```



## ntapi::ntrtl::RtlNtStatusToDosErrorNoTeb

*Function*

```rust
fn RtlNtStatusToDosErrorNoTeb(Status: NTSTATUS) -> ULONG
```



## ntapi::ntrtl::RtlNtdllName

*Constant*: `crate::string::UTF16Const`

"ntdll.dll"



## ntapi::ntrtl::RtlNumberGenericTableElements

*Function*

```rust
fn RtlNumberGenericTableElements(Table: PRTL_GENERIC_TABLE) -> ULONG
```



## ntapi::ntrtl::RtlNumberGenericTableElementsAvl

*Function*

```rust
fn RtlNumberGenericTableElementsAvl(Table: PRTL_AVL_TABLE) -> ULONG
```



## ntapi::ntrtl::RtlNumberOfClearBits

*Function*

```rust
fn RtlNumberOfClearBits(BitMapHeader: PRTL_BITMAP) -> ULONG
```



## ntapi::ntrtl::RtlNumberOfClearBitsInRange

*Function*

```rust
fn RtlNumberOfClearBitsInRange(BitMapHeader: PRTL_BITMAP, StartingIndex: ULONG, Length: ULONG) -> ULONG
```



## ntapi::ntrtl::RtlNumberOfSetBits

*Function*

```rust
fn RtlNumberOfSetBits(BitMapHeader: PRTL_BITMAP) -> ULONG
```



## ntapi::ntrtl::RtlNumberOfSetBitsInRange

*Function*

```rust
fn RtlNumberOfSetBitsInRange(BitMapHeader: PRTL_BITMAP, StartingIndex: ULONG, Length: ULONG) -> ULONG
```



## ntapi::ntrtl::RtlNumberOfSetBitsUlongPtr

*Function*

```rust
fn RtlNumberOfSetBitsUlongPtr(Target: ULONG_PTR) -> ULONG
```



## ntapi::ntrtl::RtlOemStringToUnicodeString

*Function*

```rust
fn RtlOemStringToUnicodeString(DestinationString: PUNICODE_STRING, SourceString: PCOEM_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlOemToUnicodeN

*Function*

```rust
fn RtlOemToUnicodeN(UnicodeString: PWCH, MaxBytesInUnicodeString: ULONG, BytesInUnicodeString: PULONG, OemString: PCCH, BytesInOemString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlOpenCurrentUser

*Function*

```rust
fn RtlOpenCurrentUser(DesiredAccess: ACCESS_MASK, CurrentUserKey: PHANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlOsDeploymentState

*Function*

```rust
fn RtlOsDeploymentState(Flags: DWORD) -> OS_DEPLOYEMENT_STATE_VALUES
```



## ntapi::ntrtl::RtlOwnerAcesPresent

*Function*

```rust
fn RtlOwnerAcesPresent(pAcl: PACL) -> BOOLEAN
```



## ntapi::ntrtl::RtlParent

*Function*

```rust
fn RtlParent(Links: &RTL_SPLAY_LINKS) -> PRTL_SPLAY_LINKS
```



## ntapi::ntrtl::RtlPathTypeDriveAbsolute

*Constant*: `RTL_PATH_TYPE`



## ntapi::ntrtl::RtlPathTypeDriveRelative

*Constant*: `RTL_PATH_TYPE`



## ntapi::ntrtl::RtlPathTypeLocalDevice

*Constant*: `RTL_PATH_TYPE`



## ntapi::ntrtl::RtlPathTypeRelative

*Constant*: `RTL_PATH_TYPE`



## ntapi::ntrtl::RtlPathTypeRootLocalDevice

*Constant*: `RTL_PATH_TYPE`



## ntapi::ntrtl::RtlPathTypeRooted

*Constant*: `RTL_PATH_TYPE`



## ntapi::ntrtl::RtlPathTypeUncAbsolute

*Constant*: `RTL_PATH_TYPE`



## ntapi::ntrtl::RtlPathTypeUnknown

*Constant*: `RTL_PATH_TYPE`



## ntapi::ntrtl::RtlPinAtomInAtomTable

*Function*

```rust
fn RtlPinAtomInAtomTable(AtomTableHandle: PVOID, Atom: RTL_ATOM) -> NTSTATUS
```



## ntapi::ntrtl::RtlPopFrame

*Function*

```rust
fn RtlPopFrame(Frame: PTEB_ACTIVE_FRAME)
```



## ntapi::ntrtl::RtlPrefixString

*Function*

```rust
fn RtlPrefixString(String1: *const STRING, String2: *const STRING, CaseInSensitive: BOOLEAN) -> BOOLEAN
```



## ntapi::ntrtl::RtlPrefixUnicodeString

*Function*

```rust
fn RtlPrefixUnicodeString(String1: PCUNICODE_STRING, String2: PCUNICODE_STRING, CaseInSensitive: BOOLEAN) -> BOOLEAN
```



## ntapi::ntrtl::RtlProcessHeap

*Function*

```rust
fn RtlProcessHeap() -> winapi::shared::ntdef::PVOID
```



## ntapi::ntrtl::RtlProtectHeap

*Function*

```rust
fn RtlProtectHeap(HeapHandle: PVOID, MakeReadOnly: BOOLEAN)
```



## ntapi::ntrtl::RtlPushFrame

*Function*

```rust
fn RtlPushFrame(Frame: PTEB_ACTIVE_FRAME)
```



## ntapi::ntrtl::RtlQueryAtomInAtomTable

*Function*

```rust
fn RtlQueryAtomInAtomTable(AtomTableHandle: PVOID, Atom: RTL_ATOM, AtomUsage: PULONG, AtomFlags: PULONG, AtomName: PWSTR, AtomNameLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryCriticalSectionOwner

*Function*

```rust
fn RtlQueryCriticalSectionOwner(EventHandle: HANDLE) -> HANDLE
```



## ntapi::ntrtl::RtlQueryElevationFlags

*Function*

```rust
fn RtlQueryElevationFlags(Flags: PRTL_ELEVATION_FLAGS) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryEnvironmentVariable

*Function*

```rust
fn RtlQueryEnvironmentVariable(Environment: PVOID, Name: PWSTR, NameLength: SIZE_T, Value: PWSTR, ValueLength: SIZE_T, ReturnLength: PSIZE_T) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryEnvironmentVariable_U

*Function*

```rust
fn RtlQueryEnvironmentVariable_U(Environment: PVOID, Name: PUNICODE_STRING, Value: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryHeapInformation

*Function*

```rust
fn RtlQueryHeapInformation(HeapHandle: PVOID, HeapInformationClass: HEAP_INFORMATION_CLASS, HeapInformation: PVOID, HeapInformationLength: SIZE_T, ReturnLength: PSIZE_T) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryImageMitigationPolicy

*Function*

```rust
fn RtlQueryImageMitigationPolicy(ImagePath: PWSTR, Policy: IMAGE_MITIGATION_POLICY, Flags: ULONG, Buffer: PVOID, BufferSize: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryInformationAcl

*Function*

```rust
fn RtlQueryInformationAcl(Acl: PACL, AclInformation: PVOID, AclInformationLength: ULONG, AclInformationClass: ACL_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryPackageClaims

*Function*

```rust
fn RtlQueryPackageClaims(TokenHandle: HANDLE, PackageFullName: PWSTR, PackageSize: PSIZE_T, AppId: PWSTR, AppIdSize: PSIZE_T, DynamicId: *mut GUID, PkgClaim: PPS_PKG_CLAIM, AttributesPresent: PULONG64) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryPerformanceCounter

*Function*

```rust
fn RtlQueryPerformanceCounter(PerformanceCounter: PLARGE_INTEGER) -> LOGICAL
```



## ntapi::ntrtl::RtlQueryPerformanceFrequency

*Function*

```rust
fn RtlQueryPerformanceFrequency(PerformanceFrequency: PLARGE_INTEGER) -> LOGICAL
```



## ntapi::ntrtl::RtlQueryProcessDebugInformation

*Function*

```rust
fn RtlQueryProcessDebugInformation(UniqueProcessId: HANDLE, Flags: ULONG, Buffer: PRTL_DEBUG_INFORMATION) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryProtectedPolicy

*Function*

```rust
fn RtlQueryProtectedPolicy(PolicyGuid: *mut GUID, PolicyValue: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryRegistryValues

*Function*

```rust
fn RtlQueryRegistryValues(RelativeTo: ULONG, Path: PCWSTR, QueryTable: PRTL_QUERY_REGISTRY_TABLE, Context: PVOID, Environment: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryRegistryValuesEx

*Function*

```rust
fn RtlQueryRegistryValuesEx(RelativeTo: ULONG, Path: PWSTR, QueryTable: PRTL_QUERY_REGISTRY_TABLE, Context: PVOID, Environment: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlQuerySecurityObject

*Function*

```rust
fn RtlQuerySecurityObject(ObjectDescriptor: PSECURITY_DESCRIPTOR, SecurityInformation: SECURITY_INFORMATION, ResultantDescriptor: PSECURITY_DESCRIPTOR, DescriptorLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryTagHeap

*Function*

```rust
fn RtlQueryTagHeap(HeapHandle: PVOID, Flags: ULONG, TagIndex: USHORT, ResetCounters: BOOLEAN, TagInfo: PRTL_HEAP_TAG_INFO) -> PWSTR
```



## ntapi::ntrtl::RtlQueryThreadProfiling

*Function*

```rust
fn RtlQueryThreadProfiling(ThreadHandle: HANDLE, Enabled: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryTimeZoneInformation

*Function*

```rust
fn RtlQueryTimeZoneInformation(TimeZoneInformation: PRTL_TIME_ZONE_INFORMATION) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueryValidationRunlevel

*Function*

```rust
fn RtlQueryValidationRunlevel(ComponentName: PUNICODE_STRING) -> ULONG
```



## ntapi::ntrtl::RtlQueueApcWow64Thread

*Function*

```rust
fn RtlQueueApcWow64Thread(ThreadHandle: HANDLE, ApcRoutine: PPS_APC_ROUTINE, ApcArgument1: PVOID, ApcArgument2: PVOID, ApcArgument3: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlQueueWorkItem

*Function*

```rust
fn RtlQueueWorkItem(Function: WORKERCALLBACKFUNC, Context: PVOID, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlRandom

*Function*

```rust
fn RtlRandom(Seed: PULONG) -> ULONG
```



## ntapi::ntrtl::RtlRandomEx

*Function*

```rust
fn RtlRandomEx(Seed: PULONG) -> ULONG
```



## ntapi::ntrtl::RtlRbInsertNodeEx

*Function*

```rust
fn RtlRbInsertNodeEx(Tree: PRTL_RB_TREE, Parent: PRTL_BALANCED_NODE, Right: BOOLEAN, Node: PRTL_BALANCED_NODE)
```



## ntapi::ntrtl::RtlRbRemoveNode

*Function*

```rust
fn RtlRbRemoveNode(Tree: PRTL_RB_TREE, Node: PRTL_BALANCED_NODE)
```



## ntapi::ntrtl::RtlReAllocateHeap

*Function*

```rust
fn RtlReAllocateHeap(HeapHandle: PVOID, Flags: ULONG, BaseAddress: PVOID, Size: SIZE_T) -> PVOID
```



## ntapi::ntrtl::RtlReadThreadProfilingData

*Function*

```rust
fn RtlReadThreadProfilingData(PerformanceDataHandle: HANDLE, Flags: ULONG, PerformanceData: PPERFORMANCE_DATA) -> NTSTATUS
```



## ntapi::ntrtl::RtlRealPredecessor

*Function*

```rust
fn RtlRealPredecessor(Links: PRTL_SPLAY_LINKS) -> PRTL_SPLAY_LINKS
```



## ntapi::ntrtl::RtlRealSuccessor

*Function*

```rust
fn RtlRealSuccessor(Links: PRTL_SPLAY_LINKS) -> PRTL_SPLAY_LINKS
```



## ntapi::ntrtl::RtlRegisterSecureMemoryCacheCallback

*Function*

```rust
fn RtlRegisterSecureMemoryCacheCallback(Callback: PRTL_SECURE_MEMORY_CACHE_CALLBACK) -> NTSTATUS
```



## ntapi::ntrtl::RtlRegisterThreadWithCsrss

*Function*

```rust
fn RtlRegisterThreadWithCsrss() -> NTSTATUS
```



## ntapi::ntrtl::RtlRegisterWait

*Function*

```rust
fn RtlRegisterWait(WaitHandle: PHANDLE, Handle: HANDLE, Function: WAITORTIMERCALLBACKFUNC, Context: PVOID, Milliseconds: ULONG, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlReleasePebLock

*Function*

```rust
fn RtlReleasePebLock()
```



## ntapi::ntrtl::RtlReleasePrivilege

*Function*

```rust
fn RtlReleasePrivilege(StatePointer: PVOID)
```



## ntapi::ntrtl::RtlReleaseRelativeName

*Function*

```rust
fn RtlReleaseRelativeName(RelativeName: PRTL_RELATIVE_NAME_U)
```



## ntapi::ntrtl::RtlReleaseResource

*Function*

```rust
fn RtlReleaseResource(Resource: PRTL_RESOURCE)
```



## ntapi::ntrtl::RtlReleaseSRWLockExclusive

*Function*

```rust
fn RtlReleaseSRWLockExclusive(SRWLock: PRTL_SRWLOCK)
```



## ntapi::ntrtl::RtlReleaseSRWLockShared

*Function*

```rust
fn RtlReleaseSRWLockShared(SRWLock: PRTL_SRWLOCK)
```



## ntapi::ntrtl::RtlRemoteCall

*Function*

```rust
fn RtlRemoteCall(Process: HANDLE, Thread: HANDLE, CallSite: PVOID, ArgumentCount: ULONG, Arguments: PULONG_PTR, PassContext: BOOLEAN, AlreadySuspended: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlRemoveEntryHashTable

*Function*

```rust
fn RtlRemoveEntryHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Entry: PRTL_DYNAMIC_HASH_TABLE_ENTRY, Context: PRTL_DYNAMIC_HASH_TABLE_CONTEXT) -> BOOLEAN
```



## ntapi::ntrtl::RtlRemovePrivileges

*Function*

```rust
fn RtlRemovePrivileges(TokenHandle: HANDLE, PrivilegesToKeep: PULONG, PrivilegeCount: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlRemoveUnicodePrefix

*Function*

```rust
fn RtlRemoveUnicodePrefix(PrefixTable: PUNICODE_PREFIX_TABLE, PrefixTableEntry: PUNICODE_PREFIX_TABLE_ENTRY)
```



## ntapi::ntrtl::RtlRemoveVectoredContinueHandler

*Function*

```rust
fn RtlRemoveVectoredContinueHandler(Handle: PVOID) -> ULONG
```



## ntapi::ntrtl::RtlRemoveVectoredExceptionHandler

*Function*

```rust
fn RtlRemoveVectoredExceptionHandler(Handle: PVOID) -> ULONG
```



## ntapi::ntrtl::RtlReplaceSidInSd

*Function*

```rust
fn RtlReplaceSidInSd(SecurityDescriptor: PSECURITY_DESCRIPTOR, OldSid: PSID, NewSid: PSID, NumChanges: *mut ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlReportException

*Function*

```rust
fn RtlReportException(ExceptionRecord: PEXCEPTION_RECORD, ContextRecord: PCONTEXT, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlReportExceptionEx

*Function*

```rust
fn RtlReportExceptionEx(ExceptionRecord: PEXCEPTION_RECORD, ContextRecord: PCONTEXT, Flags: ULONG, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntrtl::RtlReportSilentProcessExit

*Function*

```rust
fn RtlReportSilentProcessExit(ProcessHandle: HANDLE, ExitStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntrtl::RtlReserveChunk

*Function*

```rust
fn RtlReserveChunk(CompressionFormat: USHORT, CompressedBuffer: *mut PUCHAR, EndOfCompressedBufferPlus1: PUCHAR, ChunkBuffer: *mut PUCHAR, ChunkSize: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlResetMemoryBlockLookaside

*Function*

```rust
fn RtlResetMemoryBlockLookaside(MemoryBlockLookaside: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlResetMemoryZone

*Function*

```rust
fn RtlResetMemoryZone(MemoryZone: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlResetRtlTranslations

*Function*

```rust
fn RtlResetRtlTranslations(TableInfo: PNLSTABLEINFO)
```



## ntapi::ntrtl::RtlRestoreLastWin32Error

*Function*

```rust
fn RtlRestoreLastWin32Error(Win32Error: LONG)
```



## ntapi::ntrtl::RtlRightChild

*Function*

```rust
fn RtlRightChild(Links: &RTL_SPLAY_LINKS) -> PRTL_SPLAY_LINKS
```



## ntapi::ntrtl::RtlRunDecodeUnicodeString

*Function*

```rust
fn RtlRunDecodeUnicodeString(Seed: UCHAR, String: PUNICODE_STRING)
```



## ntapi::ntrtl::RtlRunEncodeUnicodeString

*Function*

```rust
fn RtlRunEncodeUnicodeString(Seed: PUCHAR, String: PUNICODE_STRING)
```



## ntapi::ntrtl::RtlSecondsSince1970ToTime

*Function*

```rust
fn RtlSecondsSince1970ToTime(ElapsedSeconds: ULONG, Time: PLARGE_INTEGER)
```



## ntapi::ntrtl::RtlSecondsSince1980ToTime

*Function*

```rust
fn RtlSecondsSince1980ToTime(ElapsedSeconds: ULONG, Time: PLARGE_INTEGER)
```



## ntapi::ntrtl::RtlSectionTableFromVirtualAddress

*Function*

```rust
fn RtlSectionTableFromVirtualAddress(NtHeaders: PIMAGE_NT_HEADERS, BaseOfImage: PVOID, VirtualAddress: ULONG) -> PIMAGE_SECTION_HEADER
```



## ntapi::ntrtl::RtlSelfRelativeToAbsoluteSD

*Function*

```rust
fn RtlSelfRelativeToAbsoluteSD(SelfRelativeSecurityDescriptor: PSECURITY_DESCRIPTOR, AbsoluteSecurityDescriptor: PSECURITY_DESCRIPTOR, AbsoluteSecurityDescriptorSize: PULONG, Dacl: PACL, DaclSize: PULONG, Sacl: PACL, SaclSize: PULONG, Owner: PSID, OwnerSize: PULONG, PrimaryGroup: PSID, PrimaryGroupSize: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlSelfRelativeToAbsoluteSD2

*Function*

```rust
fn RtlSelfRelativeToAbsoluteSD2(pSelfRelativeSecurityDescriptor: PSECURITY_DESCRIPTOR, pBufferSize: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetAllBits

*Function*

```rust
fn RtlSetAllBits(BitMapHeader: PRTL_BITMAP)
```



## ntapi::ntrtl::RtlSetAttributesSecurityDescriptor

*Function*

```rust
fn RtlSetAttributesSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, Control: SECURITY_DESCRIPTOR_CONTROL, Revision: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetBit

*Function*

```rust
fn RtlSetBit(BitMapHeader: PRTL_BITMAP, BitNumber: ULONG)
```



## ntapi::ntrtl::RtlSetBitEx

*Function*

```rust
fn RtlSetBitEx(BitMapHeader: PRTL_BITMAP_EX, BitNumber: ULONG64)
```



## ntapi::ntrtl::RtlSetBits

*Function*

```rust
fn RtlSetBits(BitMapHeader: PRTL_BITMAP, StartingIndex: ULONG, NumberToSet: ULONG)
```



## ntapi::ntrtl::RtlSetControlSecurityDescriptor

*Function*

```rust
fn RtlSetControlSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, ControlBitsOfInterest: SECURITY_DESCRIPTOR_CONTROL, ControlBitsToSet: SECURITY_DESCRIPTOR_CONTROL) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetCriticalSectionSpinCount

*Function*

```rust
fn RtlSetCriticalSectionSpinCount(CriticalSection: PRTL_CRITICAL_SECTION, SpinCount: ULONG) -> ULONG
```



## ntapi::ntrtl::RtlSetCurrentDirectory_U

*Function*

```rust
fn RtlSetCurrentDirectory_U(PathName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetCurrentEnvironment

*Function*

```rust
fn RtlSetCurrentEnvironment(Environment: PVOID, PreviousEnvironment: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetCurrentTransaction

*Function*

```rust
fn RtlSetCurrentTransaction(TransactionHandle: HANDLE) -> LOGICAL
```



## ntapi::ntrtl::RtlSetDaclSecurityDescriptor

*Function*

```rust
fn RtlSetDaclSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, DaclPresent: BOOLEAN, Dacl: PACL, DaclDefaulted: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetEnvironmentStrings

*Function*

```rust
fn RtlSetEnvironmentStrings(NewEnvironment: PWCHAR, NewEnvironmentSize: SIZE_T) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetEnvironmentVar

*Function*

```rust
fn RtlSetEnvironmentVar(Environment: *mut PWSTR, Name: PWSTR, NameLength: SIZE_T, Value: PWSTR, ValueLength: SIZE_T) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetEnvironmentVariable

*Function*

```rust
fn RtlSetEnvironmentVariable(Environment: *mut PVOID, Name: PUNICODE_STRING, Value: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetExtendedFeaturesMask

*Function*

```rust
fn RtlSetExtendedFeaturesMask(ContextEx: PCONTEXT_EX, FeatureMask: ULONG64)
```



## ntapi::ntrtl::RtlSetGroupSecurityDescriptor

*Function*

```rust
fn RtlSetGroupSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, Group: PSID, GroupDefaulted: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetHeapInformation

*Function*

```rust
fn RtlSetHeapInformation(HeapHandle: PVOID, HeapInformationClass: HEAP_INFORMATION_CLASS, HeapInformation: PVOID, HeapInformationLength: SIZE_T) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetImageMitigationPolicy

*Function*

```rust
fn RtlSetImageMitigationPolicy(ImagePath: PWSTR, Policy: IMAGE_MITIGATION_POLICY, Flags: ULONG, Buffer: PVOID, BufferSize: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetInformationAcl

*Function*

```rust
fn RtlSetInformationAcl(Acl: PACL, AclInformation: PVOID, AclInformationLength: ULONG, AclInformationClass: ACL_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetIoCompletionCallback

*Function*

```rust
fn RtlSetIoCompletionCallback(FileHandle: HANDLE, CompletionProc: APC_CALLBACK_FUNCTION, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetLastWin32Error

*Function*

```rust
fn RtlSetLastWin32Error(Win32Error: LONG)
```



## ntapi::ntrtl::RtlSetLastWin32ErrorAndNtStatusFromNtStatus

*Function*

```rust
fn RtlSetLastWin32ErrorAndNtStatusFromNtStatus(Status: NTSTATUS)
```



## ntapi::ntrtl::RtlSetOwnerSecurityDescriptor

*Function*

```rust
fn RtlSetOwnerSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, Owner: PSID, OwnerDefaulted: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetPortableOperatingSystem

*Function*

```rust
fn RtlSetPortableOperatingSystem(IsPortable: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetProcessIsCritical

*Function*

```rust
fn RtlSetProcessIsCritical(NewValue: BOOLEAN, OldValue: PBOOLEAN, CheckFlag: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetProtectedPolicy

*Function*

```rust
fn RtlSetProtectedPolicy(PolicyGuid: *mut GUID, PolicyValue: ULONG_PTR, OldPolicyValue: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetSaclSecurityDescriptor

*Function*

```rust
fn RtlSetSaclSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR, SaclPresent: BOOLEAN, Sacl: PACL, SaclDefaulted: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetSearchPathMode

*Function*

```rust
fn RtlSetSearchPathMode(Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetSecurityDescriptorRMControl

*Function*

```rust
fn RtlSetSecurityDescriptorRMControl(SecurityDescriptor: PSECURITY_DESCRIPTOR, RMControl: PUCHAR)
```



## ntapi::ntrtl::RtlSetSecurityObject

*Function*

```rust
fn RtlSetSecurityObject(SecurityInformation: SECURITY_INFORMATION, ModificationDescriptor: PSECURITY_DESCRIPTOR, ObjectsSecurityDescriptor: *mut PSECURITY_DESCRIPTOR, GenericMapping: PGENERIC_MAPPING, Token: HANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetSecurityObjectEx

*Function*

```rust
fn RtlSetSecurityObjectEx(SecurityInformation: SECURITY_INFORMATION, ModificationDescriptor: PSECURITY_DESCRIPTOR, ObjectsSecurityDescriptor: *mut PSECURITY_DESCRIPTOR, AutoInheritFlags: ULONG, GenericMapping: PGENERIC_MAPPING, Token: HANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetThreadErrorMode

*Function*

```rust
fn RtlSetThreadErrorMode(NewMode: ULONG, OldMode: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetThreadIsCritical

*Function*

```rust
fn RtlSetThreadIsCritical(NewValue: BOOLEAN, OldValue: PBOOLEAN, CheckFlag: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetThreadPoolStartFunc

*Function*

```rust
fn RtlSetThreadPoolStartFunc(StartPoolThread: PRTL_START_POOL_THREAD, ExitPoolThread: PRTL_EXIT_POOL_THREAD) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetTimeZoneInformation

*Function*

```rust
fn RtlSetTimeZoneInformation(TimeZoneInformation: PRTL_TIME_ZONE_INFORMATION) -> NTSTATUS
```



## ntapi::ntrtl::RtlSetUnhandledExceptionFilter

*Function*

```rust
fn RtlSetUnhandledExceptionFilter(UnhandledExceptionFilter: PRTLP_UNHANDLED_EXCEPTION_FILTER)
```



## ntapi::ntrtl::RtlSetUserFlagsHeap

*Function*

```rust
fn RtlSetUserFlagsHeap(HeapHandle: PVOID, Flags: ULONG, BaseAddress: PVOID, UserFlagsReset: ULONG, UserFlagsSet: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlSetUserValueHeap

*Function*

```rust
fn RtlSetUserValueHeap(HeapHandle: PVOID, Flags: ULONG, BaseAddress: PVOID, UserValue: PVOID) -> BOOLEAN
```



## ntapi::ntrtl::RtlSidDominates

*Function*

```rust
fn RtlSidDominates(Sid1: PSID, Sid2: PSID, Dominates: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSidDominatesForTrust

*Function*

```rust
fn RtlSidDominatesForTrust(Sid1: PSID, Sid2: PSID, DominatesTrust: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSidEqualLevel

*Function*

```rust
fn RtlSidEqualLevel(Sid1: PSID, Sid2: PSID, EqualLevel: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSidHashInitialize

*Function*

```rust
fn RtlSidHashInitialize(SidAttr: PSID_AND_ATTRIBUTES, SidCount: ULONG, SidAttrHash: PSID_AND_ATTRIBUTES_HASH) -> NTSTATUS
```



## ntapi::ntrtl::RtlSidHashLookup

*Function*

```rust
fn RtlSidHashLookup(SidAttrHash: PSID_AND_ATTRIBUTES_HASH, Sid: PSID) -> PSID_AND_ATTRIBUTES
```



## ntapi::ntrtl::RtlSidIsHigherLevel

*Function*

```rust
fn RtlSidIsHigherLevel(Sid1: PSID, Sid2: PSID, HigherLevel: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlSizeHeap

*Function*

```rust
fn RtlSizeHeap(HeapHandle: PVOID, Flags: ULONG, BaseAddress: PVOID) -> SIZE_T
```



## ntapi::ntrtl::RtlSleepConditionVariableCS

*Function*

```rust
fn RtlSleepConditionVariableCS(ConditionVariable: PRTL_CONDITION_VARIABLE, CriticalSection: PRTL_CRITICAL_SECTION, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntrtl::RtlSleepConditionVariableSRW

*Function*

```rust
fn RtlSleepConditionVariableSRW(ConditionVariable: PRTL_CONDITION_VARIABLE, SRWLock: PRTL_SRWLOCK, Timeout: PLARGE_INTEGER, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlSplay

*Function*

```rust
fn RtlSplay(Links: PRTL_SPLAY_LINKS) -> PRTL_SPLAY_LINKS
```



## ntapi::ntrtl::RtlStringFromGUID

*Function*

```rust
fn RtlStringFromGUID(Guid: *const GUID, GuidString: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlStringFromGUIDEx

*Function*

```rust
fn RtlStringFromGUIDEx(Guid: *mut GUID, GuidString: PUNICODE_STRING, AllocateGuidString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlStronglyEnumerateEntryHashTable

*Function*

```rust
fn RtlStronglyEnumerateEntryHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Enumerator: PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR) -> PRTL_DYNAMIC_HASH_TABLE_ENTRY
```



## ntapi::ntrtl::RtlSubAuthorityCountSid

*Function*

```rust
fn RtlSubAuthorityCountSid(Sid: PSID) -> PUCHAR
```



## ntapi::ntrtl::RtlSubAuthoritySid

*Function*

```rust
fn RtlSubAuthoritySid(Sid: PSID, SubAuthority: ULONG) -> PULONG
```



## ntapi::ntrtl::RtlSubtreePredecessor

*Function*

```rust
fn RtlSubtreePredecessor(Links: PRTL_SPLAY_LINKS) -> PRTL_SPLAY_LINKS
```



## ntapi::ntrtl::RtlSubtreeSuccessor

*Function*

```rust
fn RtlSubtreeSuccessor(Links: PRTL_SPLAY_LINKS) -> PRTL_SPLAY_LINKS
```



## ntapi::ntrtl::RtlSuffixUnicodeString

*Function*

```rust
fn RtlSuffixUnicodeString(String1: PUNICODE_STRING, String2: PUNICODE_STRING, CaseInSensitive: BOOLEAN) -> BOOLEAN
```



## ntapi::ntrtl::RtlSystemTimeToLocalTime

*Function*

```rust
fn RtlSystemTimeToLocalTime(SystemTime: PLARGE_INTEGER, LocalTime: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntrtl::RtlTestBit

*Function*

```rust
fn RtlTestBit(BitMapHeader: PRTL_BITMAP, BitNumber: ULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlTestBitEx

*Function*

```rust
fn RtlTestBitEx(BitMapHeader: PRTL_BITMAP_EX, BitNumber: ULONG64) -> BOOLEAN
```



## ntapi::ntrtl::RtlTestProtectedAccess

*Function*

```rust
fn RtlTestProtectedAccess(Source: PS_PROTECTION, Target: PS_PROTECTION) -> BOOLEAN
```



## ntapi::ntrtl::RtlTimeFieldsToTime

*Function*

```rust
fn RtlTimeFieldsToTime(TimeFields: PTIME_FIELDS, Time: PLARGE_INTEGER) -> BOOLEAN
```



## ntapi::ntrtl::RtlTimeToElapsedTimeFields

*Function*

```rust
fn RtlTimeToElapsedTimeFields(Time: PLARGE_INTEGER, TimeFields: PTIME_FIELDS)
```



## ntapi::ntrtl::RtlTimeToSecondsSince1970

*Function*

```rust
fn RtlTimeToSecondsSince1970(Time: PLARGE_INTEGER, ElapsedSeconds: PULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlTimeToSecondsSince1980

*Function*

```rust
fn RtlTimeToSecondsSince1980(Time: PLARGE_INTEGER, ElapsedSeconds: PULONG) -> BOOLEAN
```



## ntapi::ntrtl::RtlTimeToTimeFields

*Function*

```rust
fn RtlTimeToTimeFields(Time: PLARGE_INTEGER, TimeFields: PTIME_FIELDS)
```



## ntapi::ntrtl::RtlTotalBucketsHashTable

*Function*

```rust
fn RtlTotalBucketsHashTable(HashTable: &RTL_DYNAMIC_HASH_TABLE) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntrtl::RtlTotalEntriesHashTable

*Function*

```rust
fn RtlTotalEntriesHashTable(HashTable: &RTL_DYNAMIC_HASH_TABLE) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntrtl::RtlTryAcquirePebLock

*Function*

```rust
fn RtlTryAcquirePebLock() -> LOGICAL
```



## ntapi::ntrtl::RtlTryAcquireSRWLockExclusive

*Function*

```rust
fn RtlTryAcquireSRWLockExclusive(SRWLock: PRTL_SRWLOCK) -> BOOLEAN
```



## ntapi::ntrtl::RtlTryAcquireSRWLockShared

*Function*

```rust
fn RtlTryAcquireSRWLockShared(SRWLock: PRTL_SRWLOCK) -> BOOLEAN
```



## ntapi::ntrtl::RtlTryEnterCriticalSection

*Function*

```rust
fn RtlTryEnterCriticalSection(CriticalSection: PRTL_CRITICAL_SECTION) -> LOGICAL
```



## ntapi::ntrtl::RtlUTF8ToUnicodeN

*Function*

```rust
fn RtlUTF8ToUnicodeN(UnicodeStringDestination: PWSTR, UnicodeStringMaxByteCount: ULONG, UnicodeStringActualByteCount: PULONG, UTF8StringSource: PCCH, UTF8StringByteCount: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnhandledExceptionFilter

*Function*

```rust
fn RtlUnhandledExceptionFilter(ExceptionPointers: PEXCEPTION_POINTERS) -> LONG
```



## ntapi::ntrtl::RtlUnhandledExceptionFilter2

*Function*

```rust
fn RtlUnhandledExceptionFilter2(ExceptionPointers: PEXCEPTION_POINTERS, Flags: ULONG) -> LONG
```



## ntapi::ntrtl::RtlUnicodeStringToAnsiString

*Function*

```rust
fn RtlUnicodeStringToAnsiString(DestinationString: PANSI_STRING, SourceString: PCUNICODE_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnicodeStringToCountedOemString

*Function*

```rust
fn RtlUnicodeStringToCountedOemString(DestinationString: POEM_STRING, SourceString: PCUNICODE_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnicodeStringToInteger

*Function*

```rust
fn RtlUnicodeStringToInteger(String: PCUNICODE_STRING, Base: ULONG, Value: PULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnicodeStringToOemString

*Function*

```rust
fn RtlUnicodeStringToOemString(DestinationString: POEM_STRING, SourceString: PCUNICODE_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnicodeToCustomCPN

*Function*

```rust
fn RtlUnicodeToCustomCPN(CustomCP: PCPTABLEINFO, CustomCPString: PCH, MaxBytesInCustomCPString: ULONG, BytesInCustomCPString: PULONG, UnicodeString: PWCH, BytesInUnicodeString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnicodeToMultiByteN

*Function*

```rust
fn RtlUnicodeToMultiByteN(MultiByteString: PCHAR, MaxBytesInMultiByteString: ULONG, BytesInMultiByteString: PULONG, UnicodeString: PCWCH, BytesInUnicodeString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnicodeToMultiByteSize

*Function*

```rust
fn RtlUnicodeToMultiByteSize(BytesInMultiByteString: PULONG, UnicodeString: PCWCH, BytesInUnicodeString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnicodeToOemN

*Function*

```rust
fn RtlUnicodeToOemN(OemString: PCHAR, MaxBytesInOemString: ULONG, BytesInOemString: PULONG, UnicodeString: PCWCH, BytesInUnicodeString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnicodeToUTF8N

*Function*

```rust
fn RtlUnicodeToUTF8N(UTF8StringDestination: PCHAR, UTF8StringMaxByteCount: ULONG, UTF8StringActualByteCount: PULONG, UnicodeStringSource: PCWCH, UnicodeStringByteCount: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUniform

*Function*

```rust
fn RtlUniform(Seed: PULONG) -> ULONG
```



## ntapi::ntrtl::RtlUnlockBootStatusData

*Function*

```rust
fn RtlUnlockBootStatusData(FileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnlockCurrentThread

*Function*

```rust
fn RtlUnlockCurrentThread() -> NTSTATUS
```



## ntapi::ntrtl::RtlUnlockHeap

*Function*

```rust
fn RtlUnlockHeap(HeapHandle: PVOID) -> BOOLEAN
```



## ntapi::ntrtl::RtlUnlockMemoryBlockLookaside

*Function*

```rust
fn RtlUnlockMemoryBlockLookaside(MemoryBlockLookaside: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnlockMemoryZone

*Function*

```rust
fn RtlUnlockMemoryZone(MemoryZone: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlUnlockModuleSection

*Function*

```rust
fn RtlUnlockModuleSection(Address: PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlUpcaseUnicodeChar

*Function*

```rust
fn RtlUpcaseUnicodeChar(SourceCharacter: WCHAR) -> WCHAR
```



## ntapi::ntrtl::RtlUpcaseUnicodeString

*Function*

```rust
fn RtlUpcaseUnicodeString(DestinationString: PUNICODE_STRING, SourceString: PCUNICODE_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlUpcaseUnicodeStringToAnsiString

*Function*

```rust
fn RtlUpcaseUnicodeStringToAnsiString(DestinationString: PANSI_STRING, SourceString: PUNICODE_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlUpcaseUnicodeStringToCountedOemString

*Function*

```rust
fn RtlUpcaseUnicodeStringToCountedOemString(DestinationString: POEM_STRING, SourceString: PCUNICODE_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlUpcaseUnicodeStringToOemString

*Function*

```rust
fn RtlUpcaseUnicodeStringToOemString(DestinationString: POEM_STRING, SourceString: PUNICODE_STRING, AllocateDestinationString: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlUpcaseUnicodeToCustomCPN

*Function*

```rust
fn RtlUpcaseUnicodeToCustomCPN(CustomCP: PCPTABLEINFO, CustomCPString: PCH, MaxBytesInCustomCPString: ULONG, BytesInCustomCPString: PULONG, UnicodeString: PWCH, BytesInUnicodeString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUpcaseUnicodeToMultiByteN

*Function*

```rust
fn RtlUpcaseUnicodeToMultiByteN(MultiByteString: PCHAR, MaxBytesInMultiByteString: ULONG, BytesInMultiByteString: PULONG, UnicodeString: PCWCH, BytesInUnicodeString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUpcaseUnicodeToOemN

*Function*

```rust
fn RtlUpcaseUnicodeToOemN(OemString: PCHAR, MaxBytesInOemString: ULONG, BytesInOemString: PULONG, UnicodeString: PCWCH, BytesInUnicodeString: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUpdateClonedCriticalSection

*Function*

```rust
fn RtlUpdateClonedCriticalSection(CriticalSection: PRTL_CRITICAL_SECTION)
```



## ntapi::ntrtl::RtlUpdateClonedSRWLock

*Function*

```rust
fn RtlUpdateClonedSRWLock(SRWLock: PRTL_SRWLOCK, Shared: LOGICAL)
```



## ntapi::ntrtl::RtlUpdateTimer

*Function*

```rust
fn RtlUpdateTimer(TimerQueueHandle: HANDLE, TimerHandle: HANDLE, DueTime: ULONG, Period: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlUpperChar

*Function*

```rust
fn RtlUpperChar(Character: CHAR) -> CHAR
```



## ntapi::ntrtl::RtlUpperString

*Function*

```rust
fn RtlUpperString(DestinationString: PSTRING, SourceString: *const STRING)
```



## ntapi::ntrtl::RtlUsageHeap

*Function*

```rust
fn RtlUsageHeap(HeapHandle: PVOID, Flags: ULONG, Usage: PRTL_HEAP_USAGE) -> NTSTATUS
```



## ntapi::ntrtl::RtlUserThreadStart

*Function*

```rust
fn RtlUserThreadStart(Function: PTHREAD_START_ROUTINE, Parameter: PVOID)
```



## ntapi::ntrtl::RtlValidAcl

*Function*

```rust
fn RtlValidAcl(Acl: PACL) -> BOOLEAN
```



## ntapi::ntrtl::RtlValidProcessProtection

*Function*

```rust
fn RtlValidProcessProtection(ProcessProtection: PS_PROTECTION) -> BOOLEAN
```



## ntapi::ntrtl::RtlValidRelativeSecurityDescriptor

*Function*

```rust
fn RtlValidRelativeSecurityDescriptor(SecurityDescriptorInput: PSECURITY_DESCRIPTOR, SecurityDescriptorLength: ULONG, RequiredInformation: SECURITY_INFORMATION) -> BOOLEAN
```



## ntapi::ntrtl::RtlValidSecurityDescriptor

*Function*

```rust
fn RtlValidSecurityDescriptor(SecurityDescriptor: PSECURITY_DESCRIPTOR) -> BOOLEAN
```



## ntapi::ntrtl::RtlValidSid

*Function*

```rust
fn RtlValidSid(Sid: PSID) -> BOOLEAN
```



## ntapi::ntrtl::RtlValidateHeap

*Function*

```rust
fn RtlValidateHeap(HeapHandle: PVOID, Flags: ULONG, BaseAddress: PVOID) -> BOOLEAN
```



## ntapi::ntrtl::RtlValidateProcessHeaps

*Function*

```rust
fn RtlValidateProcessHeaps() -> BOOLEAN
```



## ntapi::ntrtl::RtlValidateUnicodeString

*Function*

```rust
fn RtlValidateUnicodeString(Flags: ULONG, String: PCUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntrtl::RtlVerifyVersionInfo

*Function*

```rust
fn RtlVerifyVersionInfo(VersionInfo: PRTL_OSVERSIONINFOEXW, TypeMask: ULONG, ConditionMask: ULONGLONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlWaitOnAddress

*Function*

```rust
fn RtlWaitOnAddress(Address: *mut VOID, CompareAddress: PVOID, AddressSize: SIZE_T, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntrtl::RtlWakeAddressAll

*Function*

```rust
fn RtlWakeAddressAll(Address: PVOID)
```



## ntapi::ntrtl::RtlWakeAddressSingle

*Function*

```rust
fn RtlWakeAddressSingle(Address: PVOID)
```



## ntapi::ntrtl::RtlWakeAllConditionVariable

*Function*

```rust
fn RtlWakeAllConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE)
```



## ntapi::ntrtl::RtlWakeConditionVariable

*Function*

```rust
fn RtlWakeConditionVariable(ConditionVariable: PRTL_CONDITION_VARIABLE)
```



## ntapi::ntrtl::RtlWalkFrameChain

*Function*

```rust
fn RtlWalkFrameChain(Callers: *mut PVOID, Count: ULONG, Flags: ULONG) -> ULONG
```



## ntapi::ntrtl::RtlWalkHeap

*Function*

```rust
fn RtlWalkHeap(HeapHandle: PVOID, Entry: PRTL_HEAP_WALK_ENTRY) -> NTSTATUS
```



## ntapi::ntrtl::RtlWeaklyEnumerateEntryHashTable

*Function*

```rust
fn RtlWeaklyEnumerateEntryHashTable(HashTable: PRTL_DYNAMIC_HASH_TABLE, Enumerator: PRTL_DYNAMIC_HASH_TABLE_ENUMERATOR) -> PRTL_DYNAMIC_HASH_TABLE_ENTRY
```



## ntapi::ntrtl::RtlWerpReportException

*Function*

```rust
fn RtlWerpReportException(ProcessId: ULONG, CrashReportSharedMem: HANDLE, Flags: ULONG, CrashVerticalProcessHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntrtl::RtlWow64EnableFsRedirection

*Function*

```rust
fn RtlWow64EnableFsRedirection(Wow64FsEnableRedirection: BOOLEAN) -> NTSTATUS
```



## ntapi::ntrtl::RtlWow64EnableFsRedirectionEx

*Function*

```rust
fn RtlWow64EnableFsRedirectionEx(Wow64FsEnableRedirection: PVOID, OldFsRedirectionLevel: *mut PVOID) -> NTSTATUS
```



## ntapi::ntrtl::RtlWow64GetThreadContext

*Function*

```rust
fn RtlWow64GetThreadContext(ThreadHandle: HANDLE, ThreadContext: PWOW64_CONTEXT) -> NTSTATUS
```



## ntapi::ntrtl::RtlWow64SetThreadContext

*Function*

```rust
fn RtlWow64SetThreadContext(ThreadHandle: HANDLE, ThreadContext: PWOW64_CONTEXT) -> NTSTATUS
```



## ntapi::ntrtl::RtlWriteRegistryValue

*Function*

```rust
fn RtlWriteRegistryValue(RelativeTo: ULONG, Path: PCWSTR, ValueName: PCWSTR, ValueType: ULONG, ValueData: PVOID, ValueLength: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::RtlZeroHeap

*Function*

```rust
fn RtlZeroHeap(HeapHandle: PVOID, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntrtl::SET_PARSE_MESSAGE_CONTEXT_FLAG

*Function*

```rust
fn SET_PARSE_MESSAGE_CONTEXT_FLAG(ctx: & mut PARSE_MESSAGE_CONTEXT, flag: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntrtl::STATE_LOCATION_TYPE

*Type Alias*: `u32`



## ntapi::ntrtl::TABLE_SEARCH_RESULT

*Type Alias*: `u32`



## ntapi::ntrtl::TEST_PARSE_MESSAGE_CONTEXT_FLAG

*Function*

```rust
fn TEST_PARSE_MESSAGE_CONTEXT_FLAG(ctx: & mut PARSE_MESSAGE_CONTEXT, flag: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntrtl::TIME_FIELDS

*Struct*

**Fields:**
- `Year: winapi::shared::ntdef::CSHORT`
- `Month: winapi::shared::ntdef::CSHORT`
- `Day: winapi::shared::ntdef::CSHORT`
- `Hour: winapi::shared::ntdef::CSHORT`
- `Minute: winapi::shared::ntdef::CSHORT`
- `Second: winapi::shared::ntdef::CSHORT`
- `Milliseconds: winapi::shared::ntdef::CSHORT`
- `Weekday: winapi::shared::ntdef::CSHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TIME_FIELDS`



## ntapi::ntrtl::TableEmptyTree

*Constant*: `TABLE_SEARCH_RESULT`



## ntapi::ntrtl::TableFoundNode

*Constant*: `TABLE_SEARCH_RESULT`



## ntapi::ntrtl::TableInsertAsLeft

*Constant*: `TABLE_SEARCH_RESULT`



## ntapi::ntrtl::TableInsertAsRight

*Constant*: `TABLE_SEARCH_RESULT`



## ntapi::ntrtl::UNICODE_PREFIX_TABLE

*Struct*

**Fields:**
- `NodeTypeCode: winapi::shared::ntdef::CSHORT`
- `NameLength: winapi::shared::ntdef::CSHORT`
- `NextPrefixTree: PUNICODE_PREFIX_TABLE_ENTRY`
- `LastNextEntry: PUNICODE_PREFIX_TABLE_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UNICODE_PREFIX_TABLE`



## ntapi::ntrtl::UNICODE_PREFIX_TABLE_ENTRY

*Struct*

**Fields:**
- `NodeTypeCode: winapi::shared::ntdef::CSHORT`
- `NameLength: winapi::shared::ntdef::CSHORT`
- `NextPrefixTree: *mut UNICODE_PREFIX_TABLE_ENTRY`
- `CaseMatch: *mut UNICODE_PREFIX_TABLE_ENTRY`
- `Links: RTL_SPLAY_LINKS`
- `Prefix: winapi::shared::ntdef::PUNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UNICODE_PREFIX_TABLE_ENTRY`



