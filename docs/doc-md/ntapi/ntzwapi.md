**ntapi > ntzwapi**

# Module: ntzwapi

## Contents

**Functions**

- [`ZwAcceptConnectPort`](#zwacceptconnectport)
- [`ZwAccessCheck`](#zwaccesscheck)
- [`ZwAccessCheckAndAuditAlarm`](#zwaccesscheckandauditalarm)
- [`ZwAccessCheckByType`](#zwaccesscheckbytype)
- [`ZwAccessCheckByTypeAndAuditAlarm`](#zwaccesscheckbytypeandauditalarm)
- [`ZwAccessCheckByTypeResultList`](#zwaccesscheckbytyperesultlist)
- [`ZwAccessCheckByTypeResultListAndAuditAlarm`](#zwaccesscheckbytyperesultlistandauditalarm)
- [`ZwAccessCheckByTypeResultListAndAuditAlarmByHandle`](#zwaccesscheckbytyperesultlistandauditalarmbyhandle)
- [`ZwAcquireCMFViewOwnership`](#zwacquirecmfviewownership)
- [`ZwAddAtom`](#zwaddatom)
- [`ZwAddAtomEx`](#zwaddatomex)
- [`ZwAddBootEntry`](#zwaddbootentry)
- [`ZwAddDriverEntry`](#zwadddriverentry)
- [`ZwAdjustGroupsToken`](#zwadjustgroupstoken)
- [`ZwAdjustPrivilegesToken`](#zwadjustprivilegestoken)
- [`ZwAdjustTokenClaimsAndDeviceGroups`](#zwadjusttokenclaimsanddevicegroups)
- [`ZwAlertResumeThread`](#zwalertresumethread)
- [`ZwAlertThread`](#zwalertthread)
- [`ZwAlertThreadByThreadId`](#zwalertthreadbythreadid)
- [`ZwAllocateLocallyUniqueId`](#zwallocatelocallyuniqueid)
- [`ZwAllocateReserveObject`](#zwallocatereserveobject)
- [`ZwAllocateUserPhysicalPages`](#zwallocateuserphysicalpages)
- [`ZwAllocateUuids`](#zwallocateuuids)
- [`ZwAllocateVirtualMemory`](#zwallocatevirtualmemory)
- [`ZwAlpcAcceptConnectPort`](#zwalpcacceptconnectport)
- [`ZwAlpcCancelMessage`](#zwalpccancelmessage)
- [`ZwAlpcConnectPort`](#zwalpcconnectport)
- [`ZwAlpcConnectPortEx`](#zwalpcconnectportex)
- [`ZwAlpcCreatePort`](#zwalpccreateport)
- [`ZwAlpcCreatePortSection`](#zwalpccreateportsection)
- [`ZwAlpcCreateResourceReserve`](#zwalpccreateresourcereserve)
- [`ZwAlpcCreateSectionView`](#zwalpccreatesectionview)
- [`ZwAlpcCreateSecurityContext`](#zwalpccreatesecuritycontext)
- [`ZwAlpcDeletePortSection`](#zwalpcdeleteportsection)
- [`ZwAlpcDeleteResourceReserve`](#zwalpcdeleteresourcereserve)
- [`ZwAlpcDeleteSectionView`](#zwalpcdeletesectionview)
- [`ZwAlpcDeleteSecurityContext`](#zwalpcdeletesecuritycontext)
- [`ZwAlpcDisconnectPort`](#zwalpcdisconnectport)
- [`ZwAlpcImpersonateClientContainerOfPort`](#zwalpcimpersonateclientcontainerofport)
- [`ZwAlpcImpersonateClientOfPort`](#zwalpcimpersonateclientofport)
- [`ZwAlpcOpenSenderProcess`](#zwalpcopensenderprocess)
- [`ZwAlpcOpenSenderThread`](#zwalpcopensenderthread)
- [`ZwAlpcQueryInformation`](#zwalpcqueryinformation)
- [`ZwAlpcQueryInformationMessage`](#zwalpcqueryinformationmessage)
- [`ZwAlpcRevokeSecurityContext`](#zwalpcrevokesecuritycontext)
- [`ZwAlpcSendWaitReceivePort`](#zwalpcsendwaitreceiveport)
- [`ZwAlpcSetInformation`](#zwalpcsetinformation)
- [`ZwAreMappedFilesTheSame`](#zwaremappedfilesthesame)
- [`ZwAssignProcessToJobObject`](#zwassignprocesstojobobject)
- [`ZwAssociateWaitCompletionPacket`](#zwassociatewaitcompletionpacket)
- [`ZwCallbackReturn`](#zwcallbackreturn)
- [`ZwCancelIoFile`](#zwcanceliofile)
- [`ZwCancelIoFileEx`](#zwcanceliofileex)
- [`ZwCancelSynchronousIoFile`](#zwcancelsynchronousiofile)
- [`ZwCancelTimer`](#zwcanceltimer)
- [`ZwCancelTimer2`](#zwcanceltimer2)
- [`ZwCancelWaitCompletionPacket`](#zwcancelwaitcompletionpacket)
- [`ZwClearEvent`](#zwclearevent)
- [`ZwClose`](#zwclose)
- [`ZwCloseObjectAuditAlarm`](#zwcloseobjectauditalarm)
- [`ZwCommitComplete`](#zwcommitcomplete)
- [`ZwCommitEnlistment`](#zwcommitenlistment)
- [`ZwCommitTransaction`](#zwcommittransaction)
- [`ZwCompactKeys`](#zwcompactkeys)
- [`ZwCompareObjects`](#zwcompareobjects)
- [`ZwCompareTokens`](#zwcomparetokens)
- [`ZwCompleteConnectPort`](#zwcompleteconnectport)
- [`ZwCompressKey`](#zwcompresskey)
- [`ZwConnectPort`](#zwconnectport)
- [`ZwContinue`](#zwcontinue)
- [`ZwCreateDebugObject`](#zwcreatedebugobject)
- [`ZwCreateDirectoryObject`](#zwcreatedirectoryobject)
- [`ZwCreateDirectoryObjectEx`](#zwcreatedirectoryobjectex)
- [`ZwCreateEnlistment`](#zwcreateenlistment)
- [`ZwCreateEvent`](#zwcreateevent)
- [`ZwCreateEventPair`](#zwcreateeventpair)
- [`ZwCreateFile`](#zwcreatefile)
- [`ZwCreateIRTimer`](#zwcreateirtimer)
- [`ZwCreateIoCompletion`](#zwcreateiocompletion)
- [`ZwCreateJobObject`](#zwcreatejobobject)
- [`ZwCreateJobSet`](#zwcreatejobset)
- [`ZwCreateKey`](#zwcreatekey)
- [`ZwCreateKeyTransacted`](#zwcreatekeytransacted)
- [`ZwCreateKeyedEvent`](#zwcreatekeyedevent)
- [`ZwCreateLowBoxToken`](#zwcreatelowboxtoken)
- [`ZwCreateMailslotFile`](#zwcreatemailslotfile)
- [`ZwCreateMutant`](#zwcreatemutant)
- [`ZwCreateNamedPipeFile`](#zwcreatenamedpipefile)
- [`ZwCreatePagingFile`](#zwcreatepagingfile)
- [`ZwCreatePartition`](#zwcreatepartition)
- [`ZwCreatePort`](#zwcreateport)
- [`ZwCreatePrivateNamespace`](#zwcreateprivatenamespace)
- [`ZwCreateProcess`](#zwcreateprocess)
- [`ZwCreateProcessEx`](#zwcreateprocessex)
- [`ZwCreateProfile`](#zwcreateprofile)
- [`ZwCreateProfileEx`](#zwcreateprofileex)
- [`ZwCreateResourceManager`](#zwcreateresourcemanager)
- [`ZwCreateSection`](#zwcreatesection)
- [`ZwCreateSemaphore`](#zwcreatesemaphore)
- [`ZwCreateSymbolicLinkObject`](#zwcreatesymboliclinkobject)
- [`ZwCreateThread`](#zwcreatethread)
- [`ZwCreateThreadEx`](#zwcreatethreadex)
- [`ZwCreateTimer`](#zwcreatetimer)
- [`ZwCreateTimer2`](#zwcreatetimer2)
- [`ZwCreateToken`](#zwcreatetoken)
- [`ZwCreateTokenEx`](#zwcreatetokenex)
- [`ZwCreateTransaction`](#zwcreatetransaction)
- [`ZwCreateTransactionManager`](#zwcreatetransactionmanager)
- [`ZwCreateUserProcess`](#zwcreateuserprocess)
- [`ZwCreateWaitCompletionPacket`](#zwcreatewaitcompletionpacket)
- [`ZwCreateWaitablePort`](#zwcreatewaitableport)
- [`ZwCreateWnfStateName`](#zwcreatewnfstatename)
- [`ZwCreateWorkerFactory`](#zwcreateworkerfactory)
- [`ZwDebugActiveProcess`](#zwdebugactiveprocess)
- [`ZwDebugContinue`](#zwdebugcontinue)
- [`ZwDelayExecution`](#zwdelayexecution)
- [`ZwDeleteAtom`](#zwdeleteatom)
- [`ZwDeleteBootEntry`](#zwdeletebootentry)
- [`ZwDeleteDriverEntry`](#zwdeletedriverentry)
- [`ZwDeleteFile`](#zwdeletefile)
- [`ZwDeleteKey`](#zwdeletekey)
- [`ZwDeleteObjectAuditAlarm`](#zwdeleteobjectauditalarm)
- [`ZwDeletePrivateNamespace`](#zwdeleteprivatenamespace)
- [`ZwDeleteValueKey`](#zwdeletevaluekey)
- [`ZwDeleteWnfStateData`](#zwdeletewnfstatedata)
- [`ZwDeleteWnfStateName`](#zwdeletewnfstatename)
- [`ZwDeviceIoControlFile`](#zwdeviceiocontrolfile)
- [`ZwDisableLastKnownGood`](#zwdisablelastknowngood)
- [`ZwDisplayString`](#zwdisplaystring)
- [`ZwDrawText`](#zwdrawtext)
- [`ZwDuplicateObject`](#zwduplicateobject)
- [`ZwDuplicateToken`](#zwduplicatetoken)
- [`ZwEnableLastKnownGood`](#zwenablelastknowngood)
- [`ZwEnumerateBootEntries`](#zwenumeratebootentries)
- [`ZwEnumerateDriverEntries`](#zwenumeratedriverentries)
- [`ZwEnumerateKey`](#zwenumeratekey)
- [`ZwEnumerateSystemEnvironmentValuesEx`](#zwenumeratesystemenvironmentvaluesex)
- [`ZwEnumerateTransactionObject`](#zwenumeratetransactionobject)
- [`ZwEnumerateValueKey`](#zwenumeratevaluekey)
- [`ZwExtendSection`](#zwextendsection)
- [`ZwFilterToken`](#zwfiltertoken)
- [`ZwFilterTokenEx`](#zwfiltertokenex)
- [`ZwFindAtom`](#zwfindatom)
- [`ZwFlushBuffersFile`](#zwflushbuffersfile)
- [`ZwFlushBuffersFileEx`](#zwflushbuffersfileex)
- [`ZwFlushInstallUILanguage`](#zwflushinstalluilanguage)
- [`ZwFlushInstructionCache`](#zwflushinstructioncache)
- [`ZwFlushKey`](#zwflushkey)
- [`ZwFlushProcessWriteBuffers`](#zwflushprocesswritebuffers)
- [`ZwFlushWriteBuffer`](#zwflushwritebuffer)
- [`ZwFreeUserPhysicalPages`](#zwfreeuserphysicalpages)
- [`ZwFreeVirtualMemory`](#zwfreevirtualmemory)
- [`ZwFreezeRegistry`](#zwfreezeregistry)
- [`ZwFreezeTransactions`](#zwfreezetransactions)
- [`ZwFsControlFile`](#zwfscontrolfile)
- [`ZwGetCachedSigningLevel`](#zwgetcachedsigninglevel)
- [`ZwGetCompleteWnfStateSubscription`](#zwgetcompletewnfstatesubscription)
- [`ZwGetContextThread`](#zwgetcontextthread)
- [`ZwGetCurrentProcessorNumber`](#zwgetcurrentprocessornumber)
- [`ZwGetDevicePowerState`](#zwgetdevicepowerstate)
- [`ZwGetMUIRegistryInfo`](#zwgetmuiregistryinfo)
- [`ZwGetNextProcess`](#zwgetnextprocess)
- [`ZwGetNextThread`](#zwgetnextthread)
- [`ZwGetNlsSectionPtr`](#zwgetnlssectionptr)
- [`ZwGetNotificationResourceManager`](#zwgetnotificationresourcemanager)
- [`ZwGetPlugPlayEvent`](#zwgetplugplayevent)
- [`ZwGetWriteWatch`](#zwgetwritewatch)
- [`ZwImpersonateAnonymousToken`](#zwimpersonateanonymoustoken)
- [`ZwImpersonateClientOfPort`](#zwimpersonateclientofport)
- [`ZwImpersonateThread`](#zwimpersonatethread)
- [`ZwInitializeNlsFiles`](#zwinitializenlsfiles)
- [`ZwInitializeRegistry`](#zwinitializeregistry)
- [`ZwInitiatePowerAction`](#zwinitiatepoweraction)
- [`ZwIsProcessInJob`](#zwisprocessinjob)
- [`ZwIsSystemResumeAutomatic`](#zwissystemresumeautomatic)
- [`ZwIsUILanguageComitted`](#zwisuilanguagecomitted)
- [`ZwListenPort`](#zwlistenport)
- [`ZwLoadDriver`](#zwloaddriver)
- [`ZwLoadKey`](#zwloadkey)
- [`ZwLoadKey2`](#zwloadkey2)
- [`ZwLoadKeyEx`](#zwloadkeyex)
- [`ZwLockFile`](#zwlockfile)
- [`ZwLockProductActivationKeys`](#zwlockproductactivationkeys)
- [`ZwLockRegistryKey`](#zwlockregistrykey)
- [`ZwLockVirtualMemory`](#zwlockvirtualmemory)
- [`ZwMakePermanentObject`](#zwmakepermanentobject)
- [`ZwMakeTemporaryObject`](#zwmaketemporaryobject)
- [`ZwManagePartition`](#zwmanagepartition)
- [`ZwMapCMFModule`](#zwmapcmfmodule)
- [`ZwMapUserPhysicalPages`](#zwmapuserphysicalpages)
- [`ZwMapUserPhysicalPagesScatter`](#zwmapuserphysicalpagesscatter)
- [`ZwMapViewOfSection`](#zwmapviewofsection)
- [`ZwModifyBootEntry`](#zwmodifybootentry)
- [`ZwModifyDriverEntry`](#zwmodifydriverentry)
- [`ZwNotifyChangeDirectoryFile`](#zwnotifychangedirectoryfile)
- [`ZwNotifyChangeKey`](#zwnotifychangekey)
- [`ZwNotifyChangeMultipleKeys`](#zwnotifychangemultiplekeys)
- [`ZwNotifyChangeSession`](#zwnotifychangesession)
- [`ZwOpenDirectoryObject`](#zwopendirectoryobject)
- [`ZwOpenEnlistment`](#zwopenenlistment)
- [`ZwOpenEvent`](#zwopenevent)
- [`ZwOpenEventPair`](#zwopeneventpair)
- [`ZwOpenFile`](#zwopenfile)
- [`ZwOpenIoCompletion`](#zwopeniocompletion)
- [`ZwOpenJobObject`](#zwopenjobobject)
- [`ZwOpenKey`](#zwopenkey)
- [`ZwOpenKeyEx`](#zwopenkeyex)
- [`ZwOpenKeyTransacted`](#zwopenkeytransacted)
- [`ZwOpenKeyTransactedEx`](#zwopenkeytransactedex)
- [`ZwOpenKeyedEvent`](#zwopenkeyedevent)
- [`ZwOpenMutant`](#zwopenmutant)
- [`ZwOpenObjectAuditAlarm`](#zwopenobjectauditalarm)
- [`ZwOpenPartition`](#zwopenpartition)
- [`ZwOpenPrivateNamespace`](#zwopenprivatenamespace)
- [`ZwOpenProcess`](#zwopenprocess)
- [`ZwOpenProcessToken`](#zwopenprocesstoken)
- [`ZwOpenProcessTokenEx`](#zwopenprocesstokenex)
- [`ZwOpenResourceManager`](#zwopenresourcemanager)
- [`ZwOpenSection`](#zwopensection)
- [`ZwOpenSemaphore`](#zwopensemaphore)
- [`ZwOpenSession`](#zwopensession)
- [`ZwOpenSymbolicLinkObject`](#zwopensymboliclinkobject)
- [`ZwOpenThread`](#zwopenthread)
- [`ZwOpenThreadToken`](#zwopenthreadtoken)
- [`ZwOpenThreadTokenEx`](#zwopenthreadtokenex)
- [`ZwOpenTimer`](#zwopentimer)
- [`ZwOpenTransaction`](#zwopentransaction)
- [`ZwOpenTransactionManager`](#zwopentransactionmanager)
- [`ZwPlugPlayControl`](#zwplugplaycontrol)
- [`ZwPowerInformation`](#zwpowerinformation)
- [`ZwPrePrepareComplete`](#zwprepreparecomplete)
- [`ZwPrePrepareEnlistment`](#zwpreprepareenlistment)
- [`ZwPrepareComplete`](#zwpreparecomplete)
- [`ZwPrepareEnlistment`](#zwprepareenlistment)
- [`ZwPrivilegeCheck`](#zwprivilegecheck)
- [`ZwPrivilegeObjectAuditAlarm`](#zwprivilegeobjectauditalarm)
- [`ZwPrivilegedServiceAuditAlarm`](#zwprivilegedserviceauditalarm)
- [`ZwPropagationComplete`](#zwpropagationcomplete)
- [`ZwPropagationFailed`](#zwpropagationfailed)
- [`ZwProtectVirtualMemory`](#zwprotectvirtualmemory)
- [`ZwPulseEvent`](#zwpulseevent)
- [`ZwQueryAttributesFile`](#zwqueryattributesfile)
- [`ZwQueryBootEntryOrder`](#zwquerybootentryorder)
- [`ZwQueryBootOptions`](#zwquerybootoptions)
- [`ZwQueryDebugFilterState`](#zwquerydebugfilterstate)
- [`ZwQueryDefaultLocale`](#zwquerydefaultlocale)
- [`ZwQueryDefaultUILanguage`](#zwquerydefaultuilanguage)
- [`ZwQueryDirectoryFile`](#zwquerydirectoryfile)
- [`ZwQueryDirectoryObject`](#zwquerydirectoryobject)
- [`ZwQueryDriverEntryOrder`](#zwquerydriverentryorder)
- [`ZwQueryEaFile`](#zwqueryeafile)
- [`ZwQueryEvent`](#zwqueryevent)
- [`ZwQueryFullAttributesFile`](#zwqueryfullattributesfile)
- [`ZwQueryInformationAtom`](#zwqueryinformationatom)
- [`ZwQueryInformationEnlistment`](#zwqueryinformationenlistment)
- [`ZwQueryInformationFile`](#zwqueryinformationfile)
- [`ZwQueryInformationJobObject`](#zwqueryinformationjobobject)
- [`ZwQueryInformationPort`](#zwqueryinformationport)
- [`ZwQueryInformationProcess`](#zwqueryinformationprocess)
- [`ZwQueryInformationResourceManager`](#zwqueryinformationresourcemanager)
- [`ZwQueryInformationThread`](#zwqueryinformationthread)
- [`ZwQueryInformationToken`](#zwqueryinformationtoken)
- [`ZwQueryInformationTransaction`](#zwqueryinformationtransaction)
- [`ZwQueryInformationTransactionManager`](#zwqueryinformationtransactionmanager)
- [`ZwQueryInformationWorkerFactory`](#zwqueryinformationworkerfactory)
- [`ZwQueryInstallUILanguage`](#zwqueryinstalluilanguage)
- [`ZwQueryIntervalProfile`](#zwqueryintervalprofile)
- [`ZwQueryIoCompletion`](#zwqueryiocompletion)
- [`ZwQueryKey`](#zwquerykey)
- [`ZwQueryLicenseValue`](#zwquerylicensevalue)
- [`ZwQueryMultipleValueKey`](#zwquerymultiplevaluekey)
- [`ZwQueryMutant`](#zwquerymutant)
- [`ZwQueryObject`](#zwqueryobject)
- [`ZwQueryOpenSubKeys`](#zwqueryopensubkeys)
- [`ZwQueryOpenSubKeysEx`](#zwqueryopensubkeysex)
- [`ZwQueryPerformanceCounter`](#zwqueryperformancecounter)
- [`ZwQueryPortInformationProcess`](#zwqueryportinformationprocess)
- [`ZwQueryQuotaInformationFile`](#zwqueryquotainformationfile)
- [`ZwQuerySection`](#zwquerysection)
- [`ZwQuerySecurityAttributesToken`](#zwquerysecurityattributestoken)
- [`ZwQuerySecurityObject`](#zwquerysecurityobject)
- [`ZwQuerySemaphore`](#zwquerysemaphore)
- [`ZwQuerySymbolicLinkObject`](#zwquerysymboliclinkobject)
- [`ZwQuerySystemEnvironmentValue`](#zwquerysystemenvironmentvalue)
- [`ZwQuerySystemEnvironmentValueEx`](#zwquerysystemenvironmentvalueex)
- [`ZwQuerySystemInformation`](#zwquerysysteminformation)
- [`ZwQuerySystemInformationEx`](#zwquerysysteminformationex)
- [`ZwQuerySystemTime`](#zwquerysystemtime)
- [`ZwQueryTimer`](#zwquerytimer)
- [`ZwQueryTimerResolution`](#zwquerytimerresolution)
- [`ZwQueryValueKey`](#zwqueryvaluekey)
- [`ZwQueryVirtualMemory`](#zwqueryvirtualmemory)
- [`ZwQueryVolumeInformationFile`](#zwqueryvolumeinformationfile)
- [`ZwQueryWnfStateData`](#zwquerywnfstatedata)
- [`ZwQueryWnfStateNameInformation`](#zwquerywnfstatenameinformation)
- [`ZwQueueApcThread`](#zwqueueapcthread)
- [`ZwQueueApcThreadEx`](#zwqueueapcthreadex)
- [`ZwRaiseException`](#zwraiseexception)
- [`ZwRaiseHardError`](#zwraiseharderror)
- [`ZwReadFile`](#zwreadfile)
- [`ZwReadFileScatter`](#zwreadfilescatter)
- [`ZwReadOnlyEnlistment`](#zwreadonlyenlistment)
- [`ZwReadRequestData`](#zwreadrequestdata)
- [`ZwReadVirtualMemory`](#zwreadvirtualmemory)
- [`ZwRecoverEnlistment`](#zwrecoverenlistment)
- [`ZwRecoverResourceManager`](#zwrecoverresourcemanager)
- [`ZwRecoverTransactionManager`](#zwrecovertransactionmanager)
- [`ZwRegisterProtocolAddressInformation`](#zwregisterprotocoladdressinformation)
- [`ZwRegisterThreadTerminatePort`](#zwregisterthreadterminateport)
- [`ZwReleaseCMFViewOwnership`](#zwreleasecmfviewownership)
- [`ZwReleaseKeyedEvent`](#zwreleasekeyedevent)
- [`ZwReleaseMutant`](#zwreleasemutant)
- [`ZwReleaseSemaphore`](#zwreleasesemaphore)
- [`ZwReleaseWorkerFactoryWorker`](#zwreleaseworkerfactoryworker)
- [`ZwRemoveIoCompletion`](#zwremoveiocompletion)
- [`ZwRemoveIoCompletionEx`](#zwremoveiocompletionex)
- [`ZwRemoveProcessDebug`](#zwremoveprocessdebug)
- [`ZwRenameKey`](#zwrenamekey)
- [`ZwRenameTransactionManager`](#zwrenametransactionmanager)
- [`ZwReplaceKey`](#zwreplacekey)
- [`ZwReplacePartitionUnit`](#zwreplacepartitionunit)
- [`ZwReplyPort`](#zwreplyport)
- [`ZwReplyWaitReceivePort`](#zwreplywaitreceiveport)
- [`ZwReplyWaitReceivePortEx`](#zwreplywaitreceiveportex)
- [`ZwReplyWaitReplyPort`](#zwreplywaitreplyport)
- [`ZwRequestPort`](#zwrequestport)
- [`ZwRequestWaitReplyPort`](#zwrequestwaitreplyport)
- [`ZwRequestWakeupLatency`](#zwrequestwakeuplatency)
- [`ZwResetEvent`](#zwresetevent)
- [`ZwResetWriteWatch`](#zwresetwritewatch)
- [`ZwRestoreKey`](#zwrestorekey)
- [`ZwResumeProcess`](#zwresumeprocess)
- [`ZwResumeThread`](#zwresumethread)
- [`ZwRevertContainerImpersonation`](#zwrevertcontainerimpersonation)
- [`ZwRollbackComplete`](#zwrollbackcomplete)
- [`ZwRollbackEnlistment`](#zwrollbackenlistment)
- [`ZwRollbackTransaction`](#zwrollbacktransaction)
- [`ZwRollforwardTransactionManager`](#zwrollforwardtransactionmanager)
- [`ZwSaveKey`](#zwsavekey)
- [`ZwSaveKeyEx`](#zwsavekeyex)
- [`ZwSaveMergedKeys`](#zwsavemergedkeys)
- [`ZwSecureConnectPort`](#zwsecureconnectport)
- [`ZwSerializeBoot`](#zwserializeboot)
- [`ZwSetBootEntryOrder`](#zwsetbootentryorder)
- [`ZwSetBootOptions`](#zwsetbootoptions)
- [`ZwSetCachedSigningLevel`](#zwsetcachedsigninglevel)
- [`ZwSetContextThread`](#zwsetcontextthread)
- [`ZwSetDebugFilterState`](#zwsetdebugfilterstate)
- [`ZwSetDefaultHardErrorPort`](#zwsetdefaultharderrorport)
- [`ZwSetDefaultLocale`](#zwsetdefaultlocale)
- [`ZwSetDefaultUILanguage`](#zwsetdefaultuilanguage)
- [`ZwSetDriverEntryOrder`](#zwsetdriverentryorder)
- [`ZwSetEaFile`](#zwseteafile)
- [`ZwSetEvent`](#zwsetevent)
- [`ZwSetEventBoostPriority`](#zwseteventboostpriority)
- [`ZwSetHighEventPair`](#zwsethigheventpair)
- [`ZwSetHighWaitLowEventPair`](#zwsethighwaitloweventpair)
- [`ZwSetIRTimer`](#zwsetirtimer)
- [`ZwSetInformationDebugObject`](#zwsetinformationdebugobject)
- [`ZwSetInformationEnlistment`](#zwsetinformationenlistment)
- [`ZwSetInformationFile`](#zwsetinformationfile)
- [`ZwSetInformationJobObject`](#zwsetinformationjobobject)
- [`ZwSetInformationKey`](#zwsetinformationkey)
- [`ZwSetInformationObject`](#zwsetinformationobject)
- [`ZwSetInformationProcess`](#zwsetinformationprocess)
- [`ZwSetInformationResourceManager`](#zwsetinformationresourcemanager)
- [`ZwSetInformationThread`](#zwsetinformationthread)
- [`ZwSetInformationToken`](#zwsetinformationtoken)
- [`ZwSetInformationTransaction`](#zwsetinformationtransaction)
- [`ZwSetInformationTransactionManager`](#zwsetinformationtransactionmanager)
- [`ZwSetInformationVirtualMemory`](#zwsetinformationvirtualmemory)
- [`ZwSetInformationWorkerFactory`](#zwsetinformationworkerfactory)
- [`ZwSetIntervalProfile`](#zwsetintervalprofile)
- [`ZwSetIoCompletion`](#zwsetiocompletion)
- [`ZwSetIoCompletionEx`](#zwsetiocompletionex)
- [`ZwSetLdtEntries`](#zwsetldtentries)
- [`ZwSetLowEventPair`](#zwsetloweventpair)
- [`ZwSetLowWaitHighEventPair`](#zwsetlowwaithigheventpair)
- [`ZwSetQuotaInformationFile`](#zwsetquotainformationfile)
- [`ZwSetSecurityObject`](#zwsetsecurityobject)
- [`ZwSetSystemEnvironmentValue`](#zwsetsystemenvironmentvalue)
- [`ZwSetSystemEnvironmentValueEx`](#zwsetsystemenvironmentvalueex)
- [`ZwSetSystemInformation`](#zwsetsysteminformation)
- [`ZwSetSystemPowerState`](#zwsetsystempowerstate)
- [`ZwSetSystemTime`](#zwsetsystemtime)
- [`ZwSetThreadExecutionState`](#zwsetthreadexecutionstate)
- [`ZwSetTimer`](#zwsettimer)
- [`ZwSetTimer2`](#zwsettimer2)
- [`ZwSetTimerEx`](#zwsettimerex)
- [`ZwSetTimerResolution`](#zwsettimerresolution)
- [`ZwSetUuidSeed`](#zwsetuuidseed)
- [`ZwSetValueKey`](#zwsetvaluekey)
- [`ZwSetVolumeInformationFile`](#zwsetvolumeinformationfile)
- [`ZwSetWnfProcessNotificationEvent`](#zwsetwnfprocessnotificationevent)
- [`ZwShutdownSystem`](#zwshutdownsystem)
- [`ZwShutdownWorkerFactory`](#zwshutdownworkerfactory)
- [`ZwSignalAndWaitForSingleObject`](#zwsignalandwaitforsingleobject)
- [`ZwSinglePhaseReject`](#zwsinglephasereject)
- [`ZwStartProfile`](#zwstartprofile)
- [`ZwStopProfile`](#zwstopprofile)
- [`ZwSubscribeWnfStateChange`](#zwsubscribewnfstatechange)
- [`ZwSuspendProcess`](#zwsuspendprocess)
- [`ZwSuspendThread`](#zwsuspendthread)
- [`ZwSystemDebugControl`](#zwsystemdebugcontrol)
- [`ZwTerminateJobObject`](#zwterminatejobobject)
- [`ZwTerminateProcess`](#zwterminateprocess)
- [`ZwTerminateThread`](#zwterminatethread)
- [`ZwTestAlert`](#zwtestalert)
- [`ZwThawRegistry`](#zwthawregistry)
- [`ZwThawTransactions`](#zwthawtransactions)
- [`ZwTraceControl`](#zwtracecontrol)
- [`ZwTraceEvent`](#zwtraceevent)
- [`ZwTranslateFilePath`](#zwtranslatefilepath)
- [`ZwUmsThreadYield`](#zwumsthreadyield)
- [`ZwUnloadDriver`](#zwunloaddriver)
- [`ZwUnloadKey`](#zwunloadkey)
- [`ZwUnloadKey2`](#zwunloadkey2)
- [`ZwUnloadKeyEx`](#zwunloadkeyex)
- [`ZwUnlockFile`](#zwunlockfile)
- [`ZwUnlockVirtualMemory`](#zwunlockvirtualmemory)
- [`ZwUnmapViewOfSection`](#zwunmapviewofsection)
- [`ZwUnmapViewOfSectionEx`](#zwunmapviewofsectionex)
- [`ZwUnsubscribeWnfStateChange`](#zwunsubscribewnfstatechange)
- [`ZwUpdateWnfStateData`](#zwupdatewnfstatedata)
- [`ZwVdmControl`](#zwvdmcontrol)
- [`ZwWaitForAlertByThreadId`](#zwwaitforalertbythreadid)
- [`ZwWaitForDebugEvent`](#zwwaitfordebugevent)
- [`ZwWaitForKeyedEvent`](#zwwaitforkeyedevent)
- [`ZwWaitForMultipleObjects`](#zwwaitformultipleobjects)
- [`ZwWaitForMultipleObjects32`](#zwwaitformultipleobjects32)
- [`ZwWaitForSingleObject`](#zwwaitforsingleobject)
- [`ZwWaitForWorkViaWorkerFactory`](#zwwaitforworkviaworkerfactory)
- [`ZwWaitHighEventPair`](#zwwaithigheventpair)
- [`ZwWaitLowEventPair`](#zwwaitloweventpair)
- [`ZwWorkerFactoryWorkerReady`](#zwworkerfactoryworkerready)
- [`ZwWriteFile`](#zwwritefile)
- [`ZwWriteFileGather`](#zwwritefilegather)
- [`ZwWriteRequestData`](#zwwriterequestdata)
- [`ZwWriteVirtualMemory`](#zwwritevirtualmemory)
- [`ZwYieldExecution`](#zwyieldexecution)

---

## ntapi::ntzwapi::ZwAcceptConnectPort

*Function*

```rust
fn ZwAcceptConnectPort(PortHandle: PHANDLE, PortContext: PVOID, ConnectionRequest: PPORT_MESSAGE, AcceptConnection: BOOLEAN, ServerView: PPORT_VIEW, ClientView: PREMOTE_PORT_VIEW) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAccessCheck

*Function*

```rust
fn ZwAccessCheck(SecurityDescriptor: PSECURITY_DESCRIPTOR, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, GenericMapping: PGENERIC_MAPPING, PrivilegeSet: PPRIVILEGE_SET, PrivilegeSetLength: PULONG, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAccessCheckAndAuditAlarm

*Function*

```rust
fn ZwAccessCheckAndAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, DesiredAccess: ACCESS_MASK, GenericMapping: PGENERIC_MAPPING, ObjectCreation: BOOLEAN, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAccessCheckByType

*Function*

```rust
fn ZwAccessCheckByType(SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, PrivilegeSet: PPRIVILEGE_SET, PrivilegeSetLength: PULONG, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAccessCheckByTypeAndAuditAlarm

*Function*

```rust
fn ZwAccessCheckByTypeAndAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, DesiredAccess: ACCESS_MASK, AuditType: AUDIT_EVENT_TYPE, Flags: ULONG, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, ObjectCreation: BOOLEAN, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAccessCheckByTypeResultList

*Function*

```rust
fn ZwAccessCheckByTypeResultList(SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, PrivilegeSet: PPRIVILEGE_SET, PrivilegeSetLength: PULONG, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAccessCheckByTypeResultListAndAuditAlarm

*Function*

```rust
fn ZwAccessCheckByTypeResultListAndAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, DesiredAccess: ACCESS_MASK, AuditType: AUDIT_EVENT_TYPE, Flags: ULONG, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, ObjectCreation: BOOLEAN, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAccessCheckByTypeResultListAndAuditAlarmByHandle

*Function*

```rust
fn ZwAccessCheckByTypeResultListAndAuditAlarmByHandle(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ClientToken: HANDLE, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, DesiredAccess: ACCESS_MASK, AuditType: AUDIT_EVENT_TYPE, Flags: ULONG, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, ObjectCreation: BOOLEAN, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAcquireCMFViewOwnership

*Function*

```rust
fn ZwAcquireCMFViewOwnership(TimeStamp: PULONGLONG, tokenTaken: PBOOLEAN, replaceExisting: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAddAtom

*Function*

```rust
fn ZwAddAtom(AtomName: PWSTR, Length: ULONG, Atom: PRTL_ATOM) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAddAtomEx

*Function*

```rust
fn ZwAddAtomEx(AtomName: PWSTR, Length: ULONG, Atom: PRTL_ATOM, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAddBootEntry

*Function*

```rust
fn ZwAddBootEntry(BootEntry: PBOOT_ENTRY, Id: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAddDriverEntry

*Function*

```rust
fn ZwAddDriverEntry(DriverEntry: PEFI_DRIVER_ENTRY, Id: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAdjustGroupsToken

*Function*

```rust
fn ZwAdjustGroupsToken(TokenHandle: HANDLE, ResetToDefault: BOOLEAN, NewState: PTOKEN_GROUPS, BufferLength: ULONG, PreviousState: PTOKEN_GROUPS, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAdjustPrivilegesToken

*Function*

```rust
fn ZwAdjustPrivilegesToken(TokenHandle: HANDLE, DisableAllPrivileges: BOOLEAN, NewState: PTOKEN_PRIVILEGES, BufferLength: ULONG, PreviousState: PTOKEN_PRIVILEGES, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAdjustTokenClaimsAndDeviceGroups

*Function*

```rust
fn ZwAdjustTokenClaimsAndDeviceGroups(TokenHandle: HANDLE, UserResetToDefault: BOOLEAN, DeviceResetToDefault: BOOLEAN, DeviceGroupsResetToDefault: BOOLEAN, NewUserState: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, NewDeviceState: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, NewDeviceGroupsState: PTOKEN_GROUPS, UserBufferLength: ULONG, PreviousUserState: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, DeviceBufferLength: ULONG, PreviousDeviceState: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, DeviceGroupsBufferLength: ULONG, PreviousDeviceGroups: PTOKEN_GROUPS, UserReturnLength: PULONG, DeviceReturnLength: PULONG, DeviceGroupsReturnBufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlertResumeThread

*Function*

```rust
fn ZwAlertResumeThread(ThreadHandle: HANDLE, PreviousSuspendCount: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlertThread

*Function*

```rust
fn ZwAlertThread(ThreadHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlertThreadByThreadId

*Function*

```rust
fn ZwAlertThreadByThreadId(ThreadId: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAllocateLocallyUniqueId

*Function*

```rust
fn ZwAllocateLocallyUniqueId(Luid: PLUID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAllocateReserveObject

*Function*

```rust
fn ZwAllocateReserveObject(MemoryReserveHandle: PHANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, Type: MEMORY_RESERVE_TYPE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAllocateUserPhysicalPages

*Function*

```rust
fn ZwAllocateUserPhysicalPages(ProcessHandle: HANDLE, NumberOfPages: PULONG_PTR, UserPfnArray: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAllocateUuids

*Function*

```rust
fn ZwAllocateUuids(Time: PULARGE_INTEGER, Range: PULONG, Sequence: PULONG, Seed: PCHAR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAllocateVirtualMemory

*Function*

```rust
fn ZwAllocateVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, ZeroBits: ULONG_PTR, RegionSize: PSIZE_T, AllocationType: ULONG, Protect: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcAcceptConnectPort

*Function*

```rust
fn ZwAlpcAcceptConnectPort(PortHandle: PHANDLE, ConnectionPortHandle: HANDLE, Flags: ULONG, ObjectAttributes: POBJECT_ATTRIBUTES, PortAttributes: PALPC_PORT_ATTRIBUTES, PortContext: PVOID, ConnectionRequest: PPORT_MESSAGE, ConnectionMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, AcceptConnection: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcCancelMessage

*Function*

```rust
fn ZwAlpcCancelMessage(PortHandle: HANDLE, Flags: ULONG, MessageContext: PALPC_CONTEXT_ATTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcConnectPort

*Function*

```rust
fn ZwAlpcConnectPort(PortHandle: PHANDLE, PortName: PUNICODE_STRING, ObjectAttributes: POBJECT_ATTRIBUTES, PortAttributes: PALPC_PORT_ATTRIBUTES, Flags: ULONG, RequiredServerSid: PSID, ConnectionMessage: PPORT_MESSAGE, BufferLength: PULONG, OutMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, InMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcConnectPortEx

*Function*

```rust
fn ZwAlpcConnectPortEx(PortHandle: PHANDLE, ConnectionPortObjectAttributes: POBJECT_ATTRIBUTES, ClientPortObjectAttributes: POBJECT_ATTRIBUTES, PortAttributes: PALPC_PORT_ATTRIBUTES, Flags: ULONG, ServerSecurityRequirements: PSECURITY_DESCRIPTOR, ConnectionMessage: PPORT_MESSAGE, BufferLength: PSIZE_T, OutMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, InMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcCreatePort

*Function*

```rust
fn ZwAlpcCreatePort(PortHandle: PHANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, PortAttributes: PALPC_PORT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcCreatePortSection

*Function*

```rust
fn ZwAlpcCreatePortSection(PortHandle: HANDLE, Flags: ULONG, SectionHandle: HANDLE, SectionSize: SIZE_T, AlpcSectionHandle: PALPC_HANDLE, ActualSectionSize: PSIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcCreateResourceReserve

*Function*

```rust
fn ZwAlpcCreateResourceReserve(PortHandle: HANDLE, Flags: ULONG, MessageSize: SIZE_T, ResourceId: PALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcCreateSectionView

*Function*

```rust
fn ZwAlpcCreateSectionView(PortHandle: HANDLE, Flags: ULONG, ViewAttributes: PALPC_DATA_VIEW_ATTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcCreateSecurityContext

*Function*

```rust
fn ZwAlpcCreateSecurityContext(PortHandle: HANDLE, Flags: ULONG, SecurityAttribute: PALPC_SECURITY_ATTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcDeletePortSection

*Function*

```rust
fn ZwAlpcDeletePortSection(PortHandle: HANDLE, Flags: ULONG, SectionHandle: ALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcDeleteResourceReserve

*Function*

```rust
fn ZwAlpcDeleteResourceReserve(PortHandle: HANDLE, Flags: ULONG, ResourceId: ALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcDeleteSectionView

*Function*

```rust
fn ZwAlpcDeleteSectionView(PortHandle: HANDLE, Flags: ULONG, ViewBase: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcDeleteSecurityContext

*Function*

```rust
fn ZwAlpcDeleteSecurityContext(PortHandle: HANDLE, Flags: ULONG, ContextHandle: ALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcDisconnectPort

*Function*

```rust
fn ZwAlpcDisconnectPort(PortHandle: HANDLE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcImpersonateClientContainerOfPort

*Function*

```rust
fn ZwAlpcImpersonateClientContainerOfPort(PortHandle: HANDLE, Message: PPORT_MESSAGE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcImpersonateClientOfPort

*Function*

```rust
fn ZwAlpcImpersonateClientOfPort(PortHandle: HANDLE, Message: PPORT_MESSAGE, Flags: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcOpenSenderProcess

*Function*

```rust
fn ZwAlpcOpenSenderProcess(ProcessHandle: PHANDLE, PortHandle: HANDLE, PortMessage: PPORT_MESSAGE, Flags: ULONG, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcOpenSenderThread

*Function*

```rust
fn ZwAlpcOpenSenderThread(ThreadHandle: PHANDLE, PortHandle: HANDLE, PortMessage: PPORT_MESSAGE, Flags: ULONG, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcQueryInformation

*Function*

```rust
fn ZwAlpcQueryInformation(PortHandle: HANDLE, PortInformationClass: ALPC_PORT_INFORMATION_CLASS, PortInformation: PVOID, Length: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcQueryInformationMessage

*Function*

```rust
fn ZwAlpcQueryInformationMessage(PortHandle: HANDLE, PortMessage: PPORT_MESSAGE, MessageInformationClass: ALPC_MESSAGE_INFORMATION_CLASS, MessageInformation: PVOID, Length: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcRevokeSecurityContext

*Function*

```rust
fn ZwAlpcRevokeSecurityContext(PortHandle: HANDLE, Flags: ULONG, ContextHandle: ALPC_HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcSendWaitReceivePort

*Function*

```rust
fn ZwAlpcSendWaitReceivePort(PortHandle: HANDLE, Flags: ULONG, SendMessageA: PPORT_MESSAGE, SendMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, ReceiveMessage: PPORT_MESSAGE, BufferLength: PSIZE_T, ReceiveMessageAttributes: PALPC_MESSAGE_ATTRIBUTES, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAlpcSetInformation

*Function*

```rust
fn ZwAlpcSetInformation(PortHandle: HANDLE, PortInformationClass: ALPC_PORT_INFORMATION_CLASS, PortInformation: PVOID, Length: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAreMappedFilesTheSame

*Function*

```rust
fn ZwAreMappedFilesTheSame(File1MappedAsAnImage: PVOID, File2MappedAsFile: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAssignProcessToJobObject

*Function*

```rust
fn ZwAssignProcessToJobObject(JobHandle: HANDLE, ProcessHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwAssociateWaitCompletionPacket

*Function*

```rust
fn ZwAssociateWaitCompletionPacket(WaitCompletionPacketHandle: HANDLE, IoCompletionHandle: HANDLE, TargetObjectHandle: HANDLE, KeyContext: PVOID, ApcContext: PVOID, IoStatus: NTSTATUS, IoStatusInformation: ULONG_PTR, AlreadySignaled: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCallbackReturn

*Function*

```rust
fn ZwCallbackReturn(OutputBuffer: PVOID, OutputLength: ULONG, Status: NTSTATUS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCancelIoFile

*Function*

```rust
fn ZwCancelIoFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCancelIoFileEx

*Function*

```rust
fn ZwCancelIoFileEx(FileHandle: HANDLE, IoRequestToCancel: PIO_STATUS_BLOCK, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCancelSynchronousIoFile

*Function*

```rust
fn ZwCancelSynchronousIoFile(ThreadHandle: HANDLE, IoRequestToCancel: PIO_STATUS_BLOCK, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCancelTimer

*Function*

```rust
fn ZwCancelTimer(TimerHandle: HANDLE, CurrentState: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCancelTimer2

*Function*

```rust
fn ZwCancelTimer2(TimerHandle: HANDLE, Parameters: PT2_CANCEL_PARAMETERS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCancelWaitCompletionPacket

*Function*

```rust
fn ZwCancelWaitCompletionPacket(WaitCompletionPacketHandle: HANDLE, RemoveSignaledPacket: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwClearEvent

*Function*

```rust
fn ZwClearEvent(EventHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwClose

*Function*

```rust
fn ZwClose(Handle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCloseObjectAuditAlarm

*Function*

```rust
fn ZwCloseObjectAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, GenerateOnClose: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCommitComplete

*Function*

```rust
fn ZwCommitComplete(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCommitEnlistment

*Function*

```rust
fn ZwCommitEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCommitTransaction

*Function*

```rust
fn ZwCommitTransaction(TransactionHandle: HANDLE, Wait: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCompactKeys

*Function*

```rust
fn ZwCompactKeys(Count: ULONG, KeyArray: *mut HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCompareObjects

*Function*

```rust
fn ZwCompareObjects(FirstObjectHandle: HANDLE, SecondObjectHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCompareTokens

*Function*

```rust
fn ZwCompareTokens(FirstTokenHandle: HANDLE, SecondTokenHandle: HANDLE, Equal: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCompleteConnectPort

*Function*

```rust
fn ZwCompleteConnectPort(PortHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCompressKey

*Function*

```rust
fn ZwCompressKey(Key: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwConnectPort

*Function*

```rust
fn ZwConnectPort(PortHandle: PHANDLE, PortName: PUNICODE_STRING, SecurityQos: PSECURITY_QUALITY_OF_SERVICE, ClientView: PPORT_VIEW, ServerView: PREMOTE_PORT_VIEW, MaxMessageLength: PULONG, ConnectionInformation: PVOID, ConnectionInformationLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwContinue

*Function*

```rust
fn ZwContinue(ContextRecord: PCONTEXT, TestAlert: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateDebugObject

*Function*

```rust
fn ZwCreateDebugObject(DebugObjectHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateDirectoryObject

*Function*

```rust
fn ZwCreateDirectoryObject(DirectoryHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateDirectoryObjectEx

*Function*

```rust
fn ZwCreateDirectoryObjectEx(DirectoryHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ShadowDirectoryHandle: HANDLE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateEnlistment

*Function*

```rust
fn ZwCreateEnlistment(EnlistmentHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ResourceManagerHandle: HANDLE, TransactionHandle: HANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, CreateOptions: ULONG, NotificationMask: NOTIFICATION_MASK, EnlistmentKey: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateEvent

*Function*

```rust
fn ZwCreateEvent(EventHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, EventType: EVENT_TYPE, InitialState: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateEventPair

*Function*

```rust
fn ZwCreateEventPair(EventPairHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateFile

*Function*

```rust
fn ZwCreateFile(FileHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, IoStatusBlock: PIO_STATUS_BLOCK, AllocationSize: PLARGE_INTEGER, FileAttributes: ULONG, ShareAccess: ULONG, CreateDisposition: ULONG, CreateOptions: ULONG, EaBuffer: PVOID, EaLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateIRTimer

*Function*

```rust
fn ZwCreateIRTimer(TimerHandle: PHANDLE, DesiredAccess: ACCESS_MASK) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateIoCompletion

*Function*

```rust
fn ZwCreateIoCompletion(IoCompletionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Count: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateJobObject

*Function*

```rust
fn ZwCreateJobObject(JobHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateJobSet

*Function*

```rust
fn ZwCreateJobSet(NumJob: ULONG, UserJobSet: PJOB_SET_ARRAY, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateKey

*Function*

```rust
fn ZwCreateKey(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TitleIndex: ULONG, Class: PUNICODE_STRING, CreateOptions: ULONG, Disposition: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateKeyTransacted

*Function*

```rust
fn ZwCreateKeyTransacted(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TitleIndex: ULONG, Class: PUNICODE_STRING, CreateOptions: ULONG, TransactionHandle: HANDLE, Disposition: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateKeyedEvent

*Function*

```rust
fn ZwCreateKeyedEvent(KeyedEventHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateLowBoxToken

*Function*

```rust
fn ZwCreateLowBoxToken(TokenHandle: PHANDLE, ExistingTokenHandle: HANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, PackageSid: PSID, CapabilityCount: ULONG, Capabilities: PSID_AND_ATTRIBUTES, HandleCount: ULONG, Handles: *mut HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateMailslotFile

*Function*

```rust
fn ZwCreateMailslotFile(FileHandle: PHANDLE, DesiredAccess: ULONG, ObjectAttributes: POBJECT_ATTRIBUTES, IoStatusBlock: PIO_STATUS_BLOCK, CreateOptions: ULONG, MailslotQuota: ULONG, MaximumMessageSize: ULONG, ReadTimeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateMutant

*Function*

```rust
fn ZwCreateMutant(MutantHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, InitialOwner: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateNamedPipeFile

*Function*

```rust
fn ZwCreateNamedPipeFile(FileHandle: PHANDLE, DesiredAccess: ULONG, ObjectAttributes: POBJECT_ATTRIBUTES, IoStatusBlock: PIO_STATUS_BLOCK, ShareAccess: ULONG, CreateDisposition: ULONG, CreateOptions: ULONG, NamedPipeType: ULONG, ReadMode: ULONG, CompletionMode: ULONG, MaximumInstances: ULONG, InboundQuota: ULONG, OutboundQuota: ULONG, DefaultTimeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreatePagingFile

*Function*

```rust
fn ZwCreatePagingFile(PageFileName: PUNICODE_STRING, MinimumSize: PLARGE_INTEGER, MaximumSize: PLARGE_INTEGER, Priority: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreatePartition

*Function*

```rust
fn ZwCreatePartition(PartitionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, PreferredNode: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreatePort

*Function*

```rust
fn ZwCreatePort(PortHandle: PHANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, MaxConnectionInfoLength: ULONG, MaxMessageLength: ULONG, MaxPoolUsage: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreatePrivateNamespace

*Function*

```rust
fn ZwCreatePrivateNamespace(NamespaceHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, BoundaryDescriptor: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateProcess

*Function*

```rust
fn ZwCreateProcess(ProcessHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ParentProcess: HANDLE, InheritObjectTable: BOOLEAN, SectionHandle: HANDLE, DebugPort: HANDLE, ExceptionPort: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateProcessEx

*Function*

```rust
fn ZwCreateProcessEx(ProcessHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ParentProcess: HANDLE, Flags: ULONG, SectionHandle: HANDLE, DebugPort: HANDLE, ExceptionPort: HANDLE, JobMemberLevel: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateProfile

*Function*

```rust
fn ZwCreateProfile(ProfileHandle: PHANDLE, Process: HANDLE, ProfileBase: PVOID, ProfileSize: SIZE_T, BucketSize: ULONG, Buffer: PULONG, BufferSize: ULONG, ProfileSource: KPROFILE_SOURCE, Affinity: KAFFINITY) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateProfileEx

*Function*

```rust
fn ZwCreateProfileEx(ProfileHandle: PHANDLE, Process: HANDLE, ProfileBase: PVOID, ProfileSize: SIZE_T, BucketSize: ULONG, Buffer: PULONG, BufferSize: ULONG, ProfileSource: KPROFILE_SOURCE, GroupCount: USHORT, GroupAffinity: PGROUP_AFFINITY) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateResourceManager

*Function*

```rust
fn ZwCreateResourceManager(ResourceManagerHandle: PHANDLE, DesiredAccess: ACCESS_MASK, TmHandle: HANDLE, ResourceManagerGuid: LPGUID, ObjectAttributes: POBJECT_ATTRIBUTES, CreateOptions: ULONG, Description: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateSection

*Function*

```rust
fn ZwCreateSection(SectionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, MaximumSize: PLARGE_INTEGER, SectionPageProtection: ULONG, AllocationAttributes: ULONG, FileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateSemaphore

*Function*

```rust
fn ZwCreateSemaphore(SemaphoreHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, InitialCount: LONG, MaximumCount: LONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateSymbolicLinkObject

*Function*

```rust
fn ZwCreateSymbolicLinkObject(LinkHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, LinkTarget: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateThread

*Function*

```rust
fn ZwCreateThread(ThreadHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ProcessHandle: HANDLE, ClientId: PCLIENT_ID, ThreadContext: PCONTEXT, InitialTeb: PINITIAL_TEB, CreateSuspended: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateThreadEx

*Function*

```rust
fn ZwCreateThreadEx(ThreadHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ProcessHandle: HANDLE, StartRoutine: PVOID, Argument: PVOID, CreateFlags: ULONG, ZeroBits: SIZE_T, StackSize: SIZE_T, MaximumStackSize: SIZE_T, AttributeList: PPS_ATTRIBUTE_LIST) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateTimer

*Function*

```rust
fn ZwCreateTimer(TimerHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TimerType: TIMER_TYPE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateTimer2

*Function*

```rust
fn ZwCreateTimer2(TimerHandle: PHANDLE, Reserved1: PVOID, Reserved2: PVOID, Attributes: ULONG, DesiredAccess: ACCESS_MASK) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateToken

*Function*

```rust
fn ZwCreateToken(TokenHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TokenType: TOKEN_TYPE, AuthenticationId: PLUID, ExpirationTime: PLARGE_INTEGER, User: PTOKEN_USER, Groups: PTOKEN_GROUPS, Privileges: PTOKEN_PRIVILEGES, Owner: PTOKEN_OWNER, PrimaryGroup: PTOKEN_PRIMARY_GROUP, DefaultDacl: PTOKEN_DEFAULT_DACL, TokenSource: PTOKEN_SOURCE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateTokenEx

*Function*

```rust
fn ZwCreateTokenEx(TokenHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TokenType: TOKEN_TYPE, AuthenticationId: PLUID, ExpirationTime: PLARGE_INTEGER, User: PTOKEN_USER, Groups: PTOKEN_GROUPS, Privileges: PTOKEN_PRIVILEGES, UserAttributes: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, DeviceAttributes: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, DeviceGroups: PTOKEN_GROUPS, TokenMandatoryPolicy: PTOKEN_MANDATORY_POLICY, Owner: PTOKEN_OWNER, PrimaryGroup: PTOKEN_PRIMARY_GROUP, DefaultDacl: PTOKEN_DEFAULT_DACL, TokenSource: PTOKEN_SOURCE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateTransaction

*Function*

```rust
fn ZwCreateTransaction(TransactionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Uow: LPGUID, TmHandle: HANDLE, CreateOptions: ULONG, IsolationLevel: ULONG, IsolationFlags: ULONG, Timeout: PLARGE_INTEGER, Description: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateTransactionManager

*Function*

```rust
fn ZwCreateTransactionManager(TmHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, LogFileName: PUNICODE_STRING, CreateOptions: ULONG, CommitStrength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateUserProcess

*Function*

```rust
fn ZwCreateUserProcess(ProcessHandle: PHANDLE, ThreadHandle: PHANDLE, ProcessDesiredAccess: ACCESS_MASK, ThreadDesiredAccess: ACCESS_MASK, ProcessObjectAttributes: POBJECT_ATTRIBUTES, ThreadObjectAttributes: POBJECT_ATTRIBUTES, ProcessFlags: ULONG, ThreadFlags: ULONG, ProcessParameters: PVOID, CreateInfo: PPS_CREATE_INFO, AttributeList: PPS_ATTRIBUTE_LIST) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateWaitCompletionPacket

*Function*

```rust
fn ZwCreateWaitCompletionPacket(WaitCompletionPacketHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateWaitablePort

*Function*

```rust
fn ZwCreateWaitablePort(PortHandle: PHANDLE, ObjectAttributes: POBJECT_ATTRIBUTES, MaxConnectionInfoLength: ULONG, MaxMessageLength: ULONG, MaxPoolUsage: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateWnfStateName

*Function*

```rust
fn ZwCreateWnfStateName(StateName: PWNF_STATE_NAME, NameLifetime: WNF_STATE_NAME_LIFETIME, DataScope: WNF_DATA_SCOPE, PersistData: BOOLEAN, TypeId: PCWNF_TYPE_ID, MaximumStateSize: ULONG, SecurityDescriptor: PSECURITY_DESCRIPTOR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwCreateWorkerFactory

*Function*

```rust
fn ZwCreateWorkerFactory(WorkerFactoryHandleReturn: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, CompletionPortHandle: HANDLE, WorkerProcessHandle: HANDLE, StartRoutine: PVOID, StartParameter: PVOID, MaxThreadCount: ULONG, StackReserve: SIZE_T, StackCommit: SIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDebugActiveProcess

*Function*

```rust
fn ZwDebugActiveProcess(ProcessHandle: HANDLE, DebugObjectHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDebugContinue

*Function*

```rust
fn ZwDebugContinue(DebugObjectHandle: HANDLE, ClientId: PCLIENT_ID, ContinueStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDelayExecution

*Function*

```rust
fn ZwDelayExecution(Alertable: BOOLEAN, DelayInterval: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeleteAtom

*Function*

```rust
fn ZwDeleteAtom(Atom: RTL_ATOM) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeleteBootEntry

*Function*

```rust
fn ZwDeleteBootEntry(Id: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeleteDriverEntry

*Function*

```rust
fn ZwDeleteDriverEntry(Id: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeleteFile

*Function*

```rust
fn ZwDeleteFile(ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeleteKey

*Function*

```rust
fn ZwDeleteKey(KeyHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeleteObjectAuditAlarm

*Function*

```rust
fn ZwDeleteObjectAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, GenerateOnClose: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeletePrivateNamespace

*Function*

```rust
fn ZwDeletePrivateNamespace(NamespaceHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeleteValueKey

*Function*

```rust
fn ZwDeleteValueKey(KeyHandle: HANDLE, ValueName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeleteWnfStateData

*Function*

```rust
fn ZwDeleteWnfStateData(StateName: PCWNF_STATE_NAME, ExplicitScope: *const VOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeleteWnfStateName

*Function*

```rust
fn ZwDeleteWnfStateName(StateName: PCWNF_STATE_NAME) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDeviceIoControlFile

*Function*

```rust
fn ZwDeviceIoControlFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, IoControlCode: ULONG, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDisableLastKnownGood

*Function*

```rust
fn ZwDisableLastKnownGood() -> NTSTATUS
```



## ntapi::ntzwapi::ZwDisplayString

*Function*

```rust
fn ZwDisplayString(String: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDrawText

*Function*

```rust
fn ZwDrawText(String: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDuplicateObject

*Function*

```rust
fn ZwDuplicateObject(SourceProcessHandle: HANDLE, SourceHandle: HANDLE, TargetProcessHandle: HANDLE, TargetHandle: PHANDLE, DesiredAccess: ACCESS_MASK, HandleAttributes: ULONG, Options: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwDuplicateToken

*Function*

```rust
fn ZwDuplicateToken(ExistingTokenHandle: HANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, EffectiveOnly: BOOLEAN, TokenType: TOKEN_TYPE, NewTokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwEnableLastKnownGood

*Function*

```rust
fn ZwEnableLastKnownGood() -> NTSTATUS
```



## ntapi::ntzwapi::ZwEnumerateBootEntries

*Function*

```rust
fn ZwEnumerateBootEntries(Buffer: PVOID, BufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwEnumerateDriverEntries

*Function*

```rust
fn ZwEnumerateDriverEntries(Buffer: PVOID, BufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwEnumerateKey

*Function*

```rust
fn ZwEnumerateKey(KeyHandle: HANDLE, Index: ULONG, KeyInformationClass: KEY_INFORMATION_CLASS, KeyInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwEnumerateSystemEnvironmentValuesEx

*Function*

```rust
fn ZwEnumerateSystemEnvironmentValuesEx(InformationClass: ULONG, Buffer: PVOID, BufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwEnumerateTransactionObject

*Function*

```rust
fn ZwEnumerateTransactionObject(RootObjectHandle: HANDLE, QueryType: KTMOBJECT_TYPE, ObjectCursor: PKTMOBJECT_CURSOR, ObjectCursorLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwEnumerateValueKey

*Function*

```rust
fn ZwEnumerateValueKey(KeyHandle: HANDLE, Index: ULONG, KeyValueInformationClass: KEY_VALUE_INFORMATION_CLASS, KeyValueInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwExtendSection

*Function*

```rust
fn ZwExtendSection(SectionHandle: HANDLE, NewSectionSize: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFilterToken

*Function*

```rust
fn ZwFilterToken(ExistingTokenHandle: HANDLE, Flags: ULONG, SidsToDisable: PTOKEN_GROUPS, PrivilegesToDelete: PTOKEN_PRIVILEGES, RestrictedSids: PTOKEN_GROUPS, NewTokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFilterTokenEx

*Function*

```rust
fn ZwFilterTokenEx(ExistingTokenHandle: HANDLE, Flags: ULONG, SidsToDisable: PTOKEN_GROUPS, PrivilegesToDelete: PTOKEN_PRIVILEGES, RestrictedSids: PTOKEN_GROUPS, DisableUserClaimsCount: ULONG, UserClaimsToDisable: PUNICODE_STRING, DisableDeviceClaimsCount: ULONG, DeviceClaimsToDisable: PUNICODE_STRING, DeviceGroupsToDisable: PTOKEN_GROUPS, RestrictedUserAttributes: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, RestrictedDeviceAttributes: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, RestrictedDeviceGroups: PTOKEN_GROUPS, NewTokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFindAtom

*Function*

```rust
fn ZwFindAtom(AtomName: PWSTR, Length: ULONG, Atom: PRTL_ATOM) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFlushBuffersFile

*Function*

```rust
fn ZwFlushBuffersFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFlushBuffersFileEx

*Function*

```rust
fn ZwFlushBuffersFileEx(FileHandle: HANDLE, Flags: ULONG, Parameters: PVOID, ParametersSize: ULONG, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFlushInstallUILanguage

*Function*

```rust
fn ZwFlushInstallUILanguage(InstallUILanguage: LANGID, SetComittedFlag: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFlushInstructionCache

*Function*

```rust
fn ZwFlushInstructionCache(ProcessHandle: HANDLE, BaseAddress: PVOID, Length: SIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFlushKey

*Function*

```rust
fn ZwFlushKey(KeyHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFlushProcessWriteBuffers

*Function*

```rust
fn ZwFlushProcessWriteBuffers()
```



## ntapi::ntzwapi::ZwFlushWriteBuffer

*Function*

```rust
fn ZwFlushWriteBuffer() -> NTSTATUS
```



## ntapi::ntzwapi::ZwFreeUserPhysicalPages

*Function*

```rust
fn ZwFreeUserPhysicalPages(ProcessHandle: HANDLE, NumberOfPages: PULONG_PTR, UserPfnArray: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFreeVirtualMemory

*Function*

```rust
fn ZwFreeVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, RegionSize: PSIZE_T, FreeType: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFreezeRegistry

*Function*

```rust
fn ZwFreezeRegistry(TimeOutInSeconds: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFreezeTransactions

*Function*

```rust
fn ZwFreezeTransactions(FreezeTimeout: PLARGE_INTEGER, ThawTimeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwFsControlFile

*Function*

```rust
fn ZwFsControlFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, FsControlCode: ULONG, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetCachedSigningLevel

*Function*

```rust
fn ZwGetCachedSigningLevel(File: HANDLE, Flags: PULONG, SigningLevel: PSE_SIGNING_LEVEL, Thumbprint: PUCHAR, ThumbprintSize: PULONG, ThumbprintAlgorithm: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetCompleteWnfStateSubscription

*Function*

```rust
fn ZwGetCompleteWnfStateSubscription(OldDescriptorStateName: PWNF_STATE_NAME, OldSubscriptionId: *mut ULONG64, OldDescriptorEventMask: ULONG, OldDescriptorStatus: ULONG, NewDeliveryDescriptor: PWNF_DELIVERY_DESCRIPTOR, DescriptorSize: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetContextThread

*Function*

```rust
fn ZwGetContextThread(ThreadHandle: HANDLE, ThreadContext: PCONTEXT) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetCurrentProcessorNumber

*Function*

```rust
fn ZwGetCurrentProcessorNumber() -> ULONG
```



## ntapi::ntzwapi::ZwGetDevicePowerState

*Function*

```rust
fn ZwGetDevicePowerState(Device: HANDLE, State: PDEVICE_POWER_STATE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetMUIRegistryInfo

*Function*

```rust
fn ZwGetMUIRegistryInfo(Flags: ULONG, DataSize: PULONG, Data: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetNextProcess

*Function*

```rust
fn ZwGetNextProcess(ProcessHandle: HANDLE, DesiredAccess: ACCESS_MASK, HandleAttributes: ULONG, Flags: ULONG, NewProcessHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetNextThread

*Function*

```rust
fn ZwGetNextThread(ProcessHandle: HANDLE, ThreadHandle: HANDLE, DesiredAccess: ACCESS_MASK, HandleAttributes: ULONG, Flags: ULONG, NewThreadHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetNlsSectionPtr

*Function*

```rust
fn ZwGetNlsSectionPtr(SectionType: ULONG, SectionData: ULONG, ContextData: PVOID, SectionPointer: *mut PVOID, SectionSize: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetNotificationResourceManager

*Function*

```rust
fn ZwGetNotificationResourceManager(ResourceManagerHandle: HANDLE, TransactionNotification: PTRANSACTION_NOTIFICATION, NotificationLength: ULONG, Timeout: PLARGE_INTEGER, ReturnLength: PULONG, Asynchronous: ULONG, AsynchronousContext: ULONG_PTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetPlugPlayEvent

*Function*

```rust
fn ZwGetPlugPlayEvent(EventHandle: HANDLE, Context: PVOID, EventBlock: PPLUGPLAY_EVENT_BLOCK, EventBufferSize: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwGetWriteWatch

*Function*

```rust
fn ZwGetWriteWatch(ProcessHandle: HANDLE, Flags: ULONG, BaseAddress: PVOID, RegionSize: SIZE_T, UserAddressArray: *mut PVOID, EntriesInUserAddressArray: PULONG_PTR, Granularity: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwImpersonateAnonymousToken

*Function*

```rust
fn ZwImpersonateAnonymousToken(ThreadHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwImpersonateClientOfPort

*Function*

```rust
fn ZwImpersonateClientOfPort(PortHandle: HANDLE, Message: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwImpersonateThread

*Function*

```rust
fn ZwImpersonateThread(ServerThreadHandle: HANDLE, ClientThreadHandle: HANDLE, SecurityQos: PSECURITY_QUALITY_OF_SERVICE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwInitializeNlsFiles

*Function*

```rust
fn ZwInitializeNlsFiles(BaseAddress: *mut PVOID, DefaultLocaleId: PLCID, DefaultCasingTableSize: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwInitializeRegistry

*Function*

```rust
fn ZwInitializeRegistry(BootCondition: USHORT) -> NTSTATUS
```



## ntapi::ntzwapi::ZwInitiatePowerAction

*Function*

```rust
fn ZwInitiatePowerAction(SystemAction: POWER_ACTION, LightestSystemState: SYSTEM_POWER_STATE, Flags: ULONG, Asynchronous: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwIsProcessInJob

*Function*

```rust
fn ZwIsProcessInJob(ProcessHandle: HANDLE, JobHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwIsSystemResumeAutomatic

*Function*

```rust
fn ZwIsSystemResumeAutomatic() -> BOOLEAN
```



## ntapi::ntzwapi::ZwIsUILanguageComitted

*Function*

```rust
fn ZwIsUILanguageComitted() -> NTSTATUS
```



## ntapi::ntzwapi::ZwListenPort

*Function*

```rust
fn ZwListenPort(PortHandle: HANDLE, ConnectionRequest: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwLoadDriver

*Function*

```rust
fn ZwLoadDriver(DriverServiceName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwLoadKey

*Function*

```rust
fn ZwLoadKey(TargetKey: POBJECT_ATTRIBUTES, SourceFile: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwLoadKey2

*Function*

```rust
fn ZwLoadKey2(TargetKey: POBJECT_ATTRIBUTES, SourceFile: POBJECT_ATTRIBUTES, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwLoadKeyEx

*Function*

```rust
fn ZwLoadKeyEx(TargetKey: POBJECT_ATTRIBUTES, SourceFile: POBJECT_ATTRIBUTES, Flags: ULONG, TrustClassKey: HANDLE, Event: HANDLE, DesiredAccess: ACCESS_MASK, RootHandle: PHANDLE, IoStatus: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntzwapi::ZwLockFile

*Function*

```rust
fn ZwLockFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, ByteOffset: PLARGE_INTEGER, Length: PLARGE_INTEGER, Key: ULONG, FailImmediately: BOOLEAN, ExclusiveLock: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwLockProductActivationKeys

*Function*

```rust
fn ZwLockProductActivationKeys(pPrivateVer: *mut ULONG, pSafeMode: *mut ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwLockRegistryKey

*Function*

```rust
fn ZwLockRegistryKey(KeyHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwLockVirtualMemory

*Function*

```rust
fn ZwLockVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, RegionSize: PSIZE_T, MapType: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwMakePermanentObject

*Function*

```rust
fn ZwMakePermanentObject(Handle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwMakeTemporaryObject

*Function*

```rust
fn ZwMakeTemporaryObject(Handle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwManagePartition

*Function*

```rust
fn ZwManagePartition(PartitionInformationClass: MEMORY_PARTITION_INFORMATION_CLASS, PartitionInformation: PVOID, PartitionInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwMapCMFModule

*Function*

```rust
fn ZwMapCMFModule(What: ULONG, Index: ULONG, CacheIndexOut: PULONG, CacheFlagsOut: PULONG, ViewSizeOut: PULONG, BaseAddress: *mut PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwMapUserPhysicalPages

*Function*

```rust
fn ZwMapUserPhysicalPages(VirtualAddress: PVOID, NumberOfPages: ULONG_PTR, UserPfnArray: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwMapUserPhysicalPagesScatter

*Function*

```rust
fn ZwMapUserPhysicalPagesScatter(VirtualAddresses: *mut PVOID, NumberOfPages: ULONG_PTR, UserPfnArray: PULONG_PTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwMapViewOfSection

*Function*

```rust
fn ZwMapViewOfSection(SectionHandle: HANDLE, ProcessHandle: HANDLE, BaseAddress: *mut PVOID, ZeroBits: ULONG_PTR, CommitSize: SIZE_T, SectionOffset: PLARGE_INTEGER, ViewSize: PSIZE_T, InheritDisposition: SECTION_INHERIT, AllocationType: ULONG, Win32Protect: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwModifyBootEntry

*Function*

```rust
fn ZwModifyBootEntry(BootEntry: PBOOT_ENTRY) -> NTSTATUS
```



## ntapi::ntzwapi::ZwModifyDriverEntry

*Function*

```rust
fn ZwModifyDriverEntry(DriverEntry: PEFI_DRIVER_ENTRY) -> NTSTATUS
```



## ntapi::ntzwapi::ZwNotifyChangeDirectoryFile

*Function*

```rust
fn ZwNotifyChangeDirectoryFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, CompletionFilter: ULONG, WatchTree: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwNotifyChangeKey

*Function*

```rust
fn ZwNotifyChangeKey(KeyHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, CompletionFilter: ULONG, WatchTree: BOOLEAN, Buffer: PVOID, BufferSize: ULONG, Asynchronous: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwNotifyChangeMultipleKeys

*Function*

```rust
fn ZwNotifyChangeMultipleKeys(MasterKeyHandle: HANDLE, Count: ULONG, SubordinateObjects: *mut OBJECT_ATTRIBUTES, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, CompletionFilter: ULONG, WatchTree: BOOLEAN, Buffer: PVOID, BufferSize: ULONG, Asynchronous: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwNotifyChangeSession

*Function*

```rust
fn ZwNotifyChangeSession(SessionHandle: HANDLE, ChangeSequenceNumber: ULONG, ChangeTimeStamp: PLARGE_INTEGER, Event: IO_SESSION_EVENT, NewState: IO_SESSION_STATE, PreviousState: IO_SESSION_STATE, Payload: PVOID, PayloadSize: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenDirectoryObject

*Function*

```rust
fn ZwOpenDirectoryObject(DirectoryHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenEnlistment

*Function*

```rust
fn ZwOpenEnlistment(EnlistmentHandle: PHANDLE, DesiredAccess: ACCESS_MASK, RmHandle: HANDLE, EnlistmentGuid: LPGUID, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenEvent

*Function*

```rust
fn ZwOpenEvent(EventHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenEventPair

*Function*

```rust
fn ZwOpenEventPair(EventPairHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenFile

*Function*

```rust
fn ZwOpenFile(FileHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, IoStatusBlock: PIO_STATUS_BLOCK, ShareAccess: ULONG, OpenOptions: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenIoCompletion

*Function*

```rust
fn ZwOpenIoCompletion(IoCompletionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenJobObject

*Function*

```rust
fn ZwOpenJobObject(JobHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenKey

*Function*

```rust
fn ZwOpenKey(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenKeyEx

*Function*

```rust
fn ZwOpenKeyEx(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, OpenOptions: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenKeyTransacted

*Function*

```rust
fn ZwOpenKeyTransacted(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TransactionHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenKeyTransactedEx

*Function*

```rust
fn ZwOpenKeyTransactedEx(KeyHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, OpenOptions: ULONG, TransactionHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenKeyedEvent

*Function*

```rust
fn ZwOpenKeyedEvent(KeyedEventHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenMutant

*Function*

```rust
fn ZwOpenMutant(MutantHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenObjectAuditAlarm

*Function*

```rust
fn ZwOpenObjectAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, GrantedAccess: ACCESS_MASK, Privileges: PPRIVILEGE_SET, ObjectCreation: BOOLEAN, AccessGranted: BOOLEAN, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenPartition

*Function*

```rust
fn ZwOpenPartition(PartitionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenPrivateNamespace

*Function*

```rust
fn ZwOpenPrivateNamespace(NamespaceHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, BoundaryDescriptor: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenProcess

*Function*

```rust
fn ZwOpenProcess(ProcessHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ClientId: PCLIENT_ID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenProcessToken

*Function*

```rust
fn ZwOpenProcessToken(ProcessHandle: HANDLE, DesiredAccess: ACCESS_MASK, TokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenProcessTokenEx

*Function*

```rust
fn ZwOpenProcessTokenEx(ProcessHandle: HANDLE, DesiredAccess: ACCESS_MASK, HandleAttributes: ULONG, TokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenResourceManager

*Function*

```rust
fn ZwOpenResourceManager(ResourceManagerHandle: PHANDLE, DesiredAccess: ACCESS_MASK, TmHandle: HANDLE, ResourceManagerGuid: LPGUID, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenSection

*Function*

```rust
fn ZwOpenSection(SectionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenSemaphore

*Function*

```rust
fn ZwOpenSemaphore(SemaphoreHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenSession

*Function*

```rust
fn ZwOpenSession(SessionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenSymbolicLinkObject

*Function*

```rust
fn ZwOpenSymbolicLinkObject(LinkHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenThread

*Function*

```rust
fn ZwOpenThread(ThreadHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, ClientId: PCLIENT_ID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenThreadToken

*Function*

```rust
fn ZwOpenThreadToken(ThreadHandle: HANDLE, DesiredAccess: ACCESS_MASK, OpenAsSelf: BOOLEAN, TokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenThreadTokenEx

*Function*

```rust
fn ZwOpenThreadTokenEx(ThreadHandle: HANDLE, DesiredAccess: ACCESS_MASK, OpenAsSelf: BOOLEAN, HandleAttributes: ULONG, TokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenTimer

*Function*

```rust
fn ZwOpenTimer(TimerHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenTransaction

*Function*

```rust
fn ZwOpenTransaction(TransactionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Uow: LPGUID, TmHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwOpenTransactionManager

*Function*

```rust
fn ZwOpenTransactionManager(TmHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, LogFileName: PUNICODE_STRING, TmIdentity: LPGUID, OpenOptions: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPlugPlayControl

*Function*

```rust
fn ZwPlugPlayControl(PnPControlClass: PLUGPLAY_CONTROL_CLASS, PnPControlData: PVOID, PnPControlDataLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPowerInformation

*Function*

```rust
fn ZwPowerInformation(InformationLevel: POWER_INFORMATION_LEVEL, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPrePrepareComplete

*Function*

```rust
fn ZwPrePrepareComplete(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPrePrepareEnlistment

*Function*

```rust
fn ZwPrePrepareEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPrepareComplete

*Function*

```rust
fn ZwPrepareComplete(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPrepareEnlistment

*Function*

```rust
fn ZwPrepareEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPrivilegeCheck

*Function*

```rust
fn ZwPrivilegeCheck(ClientToken: HANDLE, RequiredPrivileges: PPRIVILEGE_SET, Result: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPrivilegeObjectAuditAlarm

*Function*

```rust
fn ZwPrivilegeObjectAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, Privileges: PPRIVILEGE_SET, AccessGranted: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPrivilegedServiceAuditAlarm

*Function*

```rust
fn ZwPrivilegedServiceAuditAlarm(SubsystemName: PUNICODE_STRING, ServiceName: PUNICODE_STRING, ClientToken: HANDLE, Privileges: PPRIVILEGE_SET, AccessGranted: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPropagationComplete

*Function*

```rust
fn ZwPropagationComplete(ResourceManagerHandle: HANDLE, RequestCookie: ULONG, BufferLength: ULONG, Buffer: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPropagationFailed

*Function*

```rust
fn ZwPropagationFailed(ResourceManagerHandle: HANDLE, RequestCookie: ULONG, PropStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwProtectVirtualMemory

*Function*

```rust
fn ZwProtectVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, RegionSize: PSIZE_T, NewProtect: ULONG, OldProtect: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwPulseEvent

*Function*

```rust
fn ZwPulseEvent(EventHandle: HANDLE, PreviousState: PLONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryAttributesFile

*Function*

```rust
fn ZwQueryAttributesFile(ObjectAttributes: POBJECT_ATTRIBUTES, FileInformation: PFILE_BASIC_INFORMATION) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryBootEntryOrder

*Function*

```rust
fn ZwQueryBootEntryOrder(Ids: PULONG, Count: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryBootOptions

*Function*

```rust
fn ZwQueryBootOptions(BootOptions: PBOOT_OPTIONS, BootOptionsLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryDebugFilterState

*Function*

```rust
fn ZwQueryDebugFilterState(ComponentId: ULONG, Level: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryDefaultLocale

*Function*

```rust
fn ZwQueryDefaultLocale(UserProfile: BOOLEAN, DefaultLocaleId: PLCID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryDefaultUILanguage

*Function*

```rust
fn ZwQueryDefaultUILanguage(DefaultUILanguageId: *mut LANGID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryDirectoryFile

*Function*

```rust
fn ZwQueryDirectoryFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, FileInformation: PVOID, Length: ULONG, FileInformationClass: FILE_INFORMATION_CLASS, ReturnSingleEntry: BOOLEAN, FileName: PUNICODE_STRING, RestartScan: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryDirectoryObject

*Function*

```rust
fn ZwQueryDirectoryObject(DirectoryHandle: HANDLE, Buffer: PVOID, Length: ULONG, ReturnSingleEntry: BOOLEAN, RestartScan: BOOLEAN, Context: PULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryDriverEntryOrder

*Function*

```rust
fn ZwQueryDriverEntryOrder(Ids: PULONG, Count: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryEaFile

*Function*

```rust
fn ZwQueryEaFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, ReturnSingleEntry: BOOLEAN, EaList: PVOID, EaListLength: ULONG, EaIndex: PULONG, RestartScan: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryEvent

*Function*

```rust
fn ZwQueryEvent(EventHandle: HANDLE, EventInformationClass: EVENT_INFORMATION_CLASS, EventInformation: PVOID, EventInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryFullAttributesFile

*Function*

```rust
fn ZwQueryFullAttributesFile(ObjectAttributes: POBJECT_ATTRIBUTES, FileInformation: PFILE_NETWORK_OPEN_INFORMATION) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationAtom

*Function*

```rust
fn ZwQueryInformationAtom(Atom: RTL_ATOM, AtomInformationClass: ATOM_INFORMATION_CLASS, AtomInformation: PVOID, AtomInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationEnlistment

*Function*

```rust
fn ZwQueryInformationEnlistment(EnlistmentHandle: HANDLE, EnlistmentInformationClass: ENLISTMENT_INFORMATION_CLASS, EnlistmentInformation: PVOID, EnlistmentInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationFile

*Function*

```rust
fn ZwQueryInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, FileInformation: PVOID, Length: ULONG, FileInformationClass: FILE_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationJobObject

*Function*

```rust
fn ZwQueryInformationJobObject(JobHandle: HANDLE, JobObjectInformationClass: JOBOBJECTINFOCLASS, JobObjectInformation: PVOID, JobObjectInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationPort

*Function*

```rust
fn ZwQueryInformationPort(PortHandle: HANDLE, PortInformationClass: PORT_INFORMATION_CLASS, PortInformation: PVOID, Length: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationProcess

*Function*

```rust
fn ZwQueryInformationProcess(ProcessHandle: HANDLE, ProcessInformationClass: PROCESSINFOCLASS, ProcessInformation: PVOID, ProcessInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationResourceManager

*Function*

```rust
fn ZwQueryInformationResourceManager(ResourceManagerHandle: HANDLE, ResourceManagerInformationClass: RESOURCEMANAGER_INFORMATION_CLASS, ResourceManagerInformation: PVOID, ResourceManagerInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationThread

*Function*

```rust
fn ZwQueryInformationThread(ThreadHandle: HANDLE, ThreadInformationClass: THREADINFOCLASS, ThreadInformation: PVOID, ThreadInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationToken

*Function*

```rust
fn ZwQueryInformationToken(TokenHandle: HANDLE, TokenInformationClass: TOKEN_INFORMATION_CLASS, TokenInformation: PVOID, TokenInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationTransaction

*Function*

```rust
fn ZwQueryInformationTransaction(TransactionHandle: HANDLE, TransactionInformationClass: TRANSACTION_INFORMATION_CLASS, TransactionInformation: PVOID, TransactionInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationTransactionManager

*Function*

```rust
fn ZwQueryInformationTransactionManager(TransactionManagerHandle: HANDLE, TransactionManagerInformationClass: TRANSACTIONMANAGER_INFORMATION_CLASS, TransactionManagerInformation: PVOID, TransactionManagerInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInformationWorkerFactory

*Function*

```rust
fn ZwQueryInformationWorkerFactory(WorkerFactoryHandle: HANDLE, WorkerFactoryInformationClass: WORKERFACTORYINFOCLASS, WorkerFactoryInformation: PVOID, WorkerFactoryInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryInstallUILanguage

*Function*

```rust
fn ZwQueryInstallUILanguage(InstallUILanguageId: *mut LANGID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryIntervalProfile

*Function*

```rust
fn ZwQueryIntervalProfile(ProfileSource: KPROFILE_SOURCE, Interval: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryIoCompletion

*Function*

```rust
fn ZwQueryIoCompletion(IoCompletionHandle: HANDLE, IoCompletionInformationClass: IO_COMPLETION_INFORMATION_CLASS, IoCompletionInformation: PVOID, IoCompletionInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryKey

*Function*

```rust
fn ZwQueryKey(KeyHandle: HANDLE, KeyInformationClass: KEY_INFORMATION_CLASS, KeyInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryLicenseValue

*Function*

```rust
fn ZwQueryLicenseValue(ValueName: PUNICODE_STRING, Type: PULONG, Data: PVOID, DataSize: ULONG, ResultDataSize: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryMultipleValueKey

*Function*

```rust
fn ZwQueryMultipleValueKey(KeyHandle: HANDLE, ValueEntries: PKEY_VALUE_ENTRY, EntryCount: ULONG, ValueBuffer: PVOID, BufferLength: PULONG, RequiredBufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryMutant

*Function*

```rust
fn ZwQueryMutant(MutantHandle: HANDLE, MutantInformationClass: MUTANT_INFORMATION_CLASS, MutantInformation: PVOID, MutantInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryObject

*Function*

```rust
fn ZwQueryObject(Handle: HANDLE, ObjectInformationClass: OBJECT_INFORMATION_CLASS, ObjectInformation: PVOID, ObjectInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryOpenSubKeys

*Function*

```rust
fn ZwQueryOpenSubKeys(TargetKey: POBJECT_ATTRIBUTES, HandleCount: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryOpenSubKeysEx

*Function*

```rust
fn ZwQueryOpenSubKeysEx(TargetKey: POBJECT_ATTRIBUTES, BufferLength: ULONG, Buffer: PVOID, RequiredSize: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryPerformanceCounter

*Function*

```rust
fn ZwQueryPerformanceCounter(PerformanceCounter: PLARGE_INTEGER, PerformanceFrequency: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryPortInformationProcess

*Function*

```rust
fn ZwQueryPortInformationProcess() -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryQuotaInformationFile

*Function*

```rust
fn ZwQueryQuotaInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, ReturnSingleEntry: BOOLEAN, SidList: PVOID, SidListLength: ULONG, StartSid: PSID, RestartScan: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySection

*Function*

```rust
fn ZwQuerySection(SectionHandle: HANDLE, SectionInformationClass: SECTION_INFORMATION_CLASS, SectionInformation: PVOID, SectionInformationLength: SIZE_T, ReturnLength: PSIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySecurityAttributesToken

*Function*

```rust
fn ZwQuerySecurityAttributesToken(TokenHandle: HANDLE, Attributes: PUNICODE_STRING, NumberOfAttributes: ULONG, Buffer: PVOID, Length: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySecurityObject

*Function*

```rust
fn ZwQuerySecurityObject(Handle: HANDLE, SecurityInformation: SECURITY_INFORMATION, SecurityDescriptor: PSECURITY_DESCRIPTOR, Length: ULONG, LengthNeeded: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySemaphore

*Function*

```rust
fn ZwQuerySemaphore(SemaphoreHandle: HANDLE, SemaphoreInformationClass: SEMAPHORE_INFORMATION_CLASS, SemaphoreInformation: PVOID, SemaphoreInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySymbolicLinkObject

*Function*

```rust
fn ZwQuerySymbolicLinkObject(LinkHandle: HANDLE, LinkTarget: PUNICODE_STRING, ReturnedLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySystemEnvironmentValue

*Function*

```rust
fn ZwQuerySystemEnvironmentValue(VariableName: PUNICODE_STRING, VariableValue: PWSTR, ValueLength: USHORT, ReturnLength: PUSHORT) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySystemEnvironmentValueEx

*Function*

```rust
fn ZwQuerySystemEnvironmentValueEx(VariableName: PUNICODE_STRING, VendorGuid: LPGUID, Value: PVOID, ValueLength: PULONG, Attributes: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySystemInformation

*Function*

```rust
fn ZwQuerySystemInformation(SystemInformationClass: SYSTEM_INFORMATION_CLASS, SystemInformation: PVOID, SystemInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySystemInformationEx

*Function*

```rust
fn ZwQuerySystemInformationEx(SystemInformationClass: SYSTEM_INFORMATION_CLASS, InputBuffer: PVOID, InputBufferLength: ULONG, SystemInformation: PVOID, SystemInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQuerySystemTime

*Function*

```rust
fn ZwQuerySystemTime(SystemTime: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryTimer

*Function*

```rust
fn ZwQueryTimer(TimerHandle: HANDLE, TimerInformationClass: TIMER_INFORMATION_CLASS, TimerInformation: PVOID, TimerInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryTimerResolution

*Function*

```rust
fn ZwQueryTimerResolution(MaximumTime: PULONG, MinimumTime: PULONG, CurrentTime: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryValueKey

*Function*

```rust
fn ZwQueryValueKey(KeyHandle: HANDLE, ValueName: PUNICODE_STRING, KeyValueInformationClass: KEY_VALUE_INFORMATION_CLASS, KeyValueInformation: PVOID, Length: ULONG, ResultLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryVirtualMemory

*Function*

```rust
fn ZwQueryVirtualMemory(ProcessHandle: HANDLE, BaseAddress: PVOID, MemoryInformationClass: MEMORY_INFORMATION_CLASS, MemoryInformation: PVOID, MemoryInformationLength: SIZE_T, ReturnLength: PSIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryVolumeInformationFile

*Function*

```rust
fn ZwQueryVolumeInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, FsInformation: PVOID, Length: ULONG, FsInformationClass: FS_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryWnfStateData

*Function*

```rust
fn ZwQueryWnfStateData(StateName: PCWNF_STATE_NAME, TypeId: PCWNF_TYPE_ID, ExplicitScope: *const VOID, ChangeStamp: PWNF_CHANGE_STAMP, Buffer: PVOID, BufferSize: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueryWnfStateNameInformation

*Function*

```rust
fn ZwQueryWnfStateNameInformation(StateName: PCWNF_STATE_NAME, NameInfoClass: WNF_STATE_NAME_INFORMATION, ExplicitScope: *const VOID, InfoBuffer: PVOID, InfoBufferSize: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueueApcThread

*Function*

```rust
fn ZwQueueApcThread(ThreadHandle: HANDLE, ApcRoutine: PPS_APC_ROUTINE, ApcArgument1: PVOID, ApcArgument2: PVOID, ApcArgument3: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwQueueApcThreadEx

*Function*

```rust
fn ZwQueueApcThreadEx(ThreadHandle: HANDLE, UserApcReserveHandle: HANDLE, ApcRoutine: PPS_APC_ROUTINE, ApcArgument1: PVOID, ApcArgument2: PVOID, ApcArgument3: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRaiseException

*Function*

```rust
fn ZwRaiseException(ExceptionRecord: PEXCEPTION_RECORD, ContextRecord: PCONTEXT, FirstChance: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRaiseHardError

*Function*

```rust
fn ZwRaiseHardError(ErrorStatus: NTSTATUS, NumberOfParameters: ULONG, UnicodeStringParameterMask: ULONG, Parameters: PULONG_PTR, ValidResponseOptions: ULONG, Response: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReadFile

*Function*

```rust
fn ZwReadFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, ByteOffset: PLARGE_INTEGER, Key: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReadFileScatter

*Function*

```rust
fn ZwReadFileScatter(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, SegmentArray: PFILE_SEGMENT_ELEMENT, Length: ULONG, ByteOffset: PLARGE_INTEGER, Key: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReadOnlyEnlistment

*Function*

```rust
fn ZwReadOnlyEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReadRequestData

*Function*

```rust
fn ZwReadRequestData(PortHandle: HANDLE, Message: PPORT_MESSAGE, DataEntryIndex: ULONG, Buffer: PVOID, BufferSize: SIZE_T, NumberOfBytesRead: PSIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReadVirtualMemory

*Function*

```rust
fn ZwReadVirtualMemory(ProcessHandle: HANDLE, BaseAddress: PVOID, Buffer: PVOID, BufferSize: SIZE_T, NumberOfBytesRead: PSIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRecoverEnlistment

*Function*

```rust
fn ZwRecoverEnlistment(EnlistmentHandle: HANDLE, EnlistmentKey: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRecoverResourceManager

*Function*

```rust
fn ZwRecoverResourceManager(ResourceManagerHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRecoverTransactionManager

*Function*

```rust
fn ZwRecoverTransactionManager(TransactionManagerHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRegisterProtocolAddressInformation

*Function*

```rust
fn ZwRegisterProtocolAddressInformation(ResourceManager: HANDLE, ProtocolId: PCRM_PROTOCOL_ID, ProtocolInformationSize: ULONG, ProtocolInformation: PVOID, CreateOptions: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRegisterThreadTerminatePort

*Function*

```rust
fn ZwRegisterThreadTerminatePort(PortHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReleaseCMFViewOwnership

*Function*

```rust
fn ZwReleaseCMFViewOwnership() -> NTSTATUS
```



## ntapi::ntzwapi::ZwReleaseKeyedEvent

*Function*

```rust
fn ZwReleaseKeyedEvent(KeyedEventHandle: HANDLE, KeyValue: PVOID, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReleaseMutant

*Function*

```rust
fn ZwReleaseMutant(MutantHandle: HANDLE, PreviousCount: PLONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReleaseSemaphore

*Function*

```rust
fn ZwReleaseSemaphore(SemaphoreHandle: HANDLE, ReleaseCount: LONG, PreviousCount: PLONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReleaseWorkerFactoryWorker

*Function*

```rust
fn ZwReleaseWorkerFactoryWorker(WorkerFactoryHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRemoveIoCompletion

*Function*

```rust
fn ZwRemoveIoCompletion(IoCompletionHandle: HANDLE, KeyContext: *mut PVOID, ApcContext: *mut PVOID, IoStatusBlock: PIO_STATUS_BLOCK, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRemoveIoCompletionEx

*Function*

```rust
fn ZwRemoveIoCompletionEx(IoCompletionHandle: HANDLE, IoCompletionInformation: PFILE_IO_COMPLETION_INFORMATION, Count: ULONG, NumEntriesRemoved: PULONG, Timeout: PLARGE_INTEGER, Alertable: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRemoveProcessDebug

*Function*

```rust
fn ZwRemoveProcessDebug(ProcessHandle: HANDLE, DebugObjectHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRenameKey

*Function*

```rust
fn ZwRenameKey(KeyHandle: HANDLE, NewName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRenameTransactionManager

*Function*

```rust
fn ZwRenameTransactionManager(LogFileName: PUNICODE_STRING, ExistingTransactionManagerGuid: LPGUID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReplaceKey

*Function*

```rust
fn ZwReplaceKey(NewFile: POBJECT_ATTRIBUTES, TargetHandle: HANDLE, OldFile: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReplacePartitionUnit

*Function*

```rust
fn ZwReplacePartitionUnit(TargetInstancePath: PUNICODE_STRING, SpareInstancePath: PUNICODE_STRING, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReplyPort

*Function*

```rust
fn ZwReplyPort(PortHandle: HANDLE, ReplyMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReplyWaitReceivePort

*Function*

```rust
fn ZwReplyWaitReceivePort(PortHandle: HANDLE, PortContext: *mut PVOID, ReplyMessage: PPORT_MESSAGE, ReceiveMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReplyWaitReceivePortEx

*Function*

```rust
fn ZwReplyWaitReceivePortEx(PortHandle: HANDLE, PortContext: *mut PVOID, ReplyMessage: PPORT_MESSAGE, ReceiveMessage: PPORT_MESSAGE, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwReplyWaitReplyPort

*Function*

```rust
fn ZwReplyWaitReplyPort(PortHandle: HANDLE, ReplyMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRequestPort

*Function*

```rust
fn ZwRequestPort(PortHandle: HANDLE, RequestMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRequestWaitReplyPort

*Function*

```rust
fn ZwRequestWaitReplyPort(PortHandle: HANDLE, RequestMessage: PPORT_MESSAGE, ReplyMessage: PPORT_MESSAGE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRequestWakeupLatency

*Function*

```rust
fn ZwRequestWakeupLatency(latency: LATENCY_TIME) -> NTSTATUS
```



## ntapi::ntzwapi::ZwResetEvent

*Function*

```rust
fn ZwResetEvent(EventHandle: HANDLE, PreviousState: PLONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwResetWriteWatch

*Function*

```rust
fn ZwResetWriteWatch(ProcessHandle: HANDLE, BaseAddress: PVOID, RegionSize: SIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRestoreKey

*Function*

```rust
fn ZwRestoreKey(KeyHandle: HANDLE, FileHandle: HANDLE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwResumeProcess

*Function*

```rust
fn ZwResumeProcess(ProcessHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwResumeThread

*Function*

```rust
fn ZwResumeThread(ThreadHandle: HANDLE, PreviousSuspendCount: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRevertContainerImpersonation

*Function*

```rust
fn ZwRevertContainerImpersonation() -> NTSTATUS
```



## ntapi::ntzwapi::ZwRollbackComplete

*Function*

```rust
fn ZwRollbackComplete(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRollbackEnlistment

*Function*

```rust
fn ZwRollbackEnlistment(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRollbackTransaction

*Function*

```rust
fn ZwRollbackTransaction(TransactionHandle: HANDLE, Wait: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwRollforwardTransactionManager

*Function*

```rust
fn ZwRollforwardTransactionManager(TransactionManagerHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSaveKey

*Function*

```rust
fn ZwSaveKey(KeyHandle: HANDLE, FileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSaveKeyEx

*Function*

```rust
fn ZwSaveKeyEx(KeyHandle: HANDLE, FileHandle: HANDLE, Format: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSaveMergedKeys

*Function*

```rust
fn ZwSaveMergedKeys(HighPrecedenceKeyHandle: HANDLE, LowPrecedenceKeyHandle: HANDLE, FileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSecureConnectPort

*Function*

```rust
fn ZwSecureConnectPort(PortHandle: PHANDLE, PortName: PUNICODE_STRING, SecurityQos: PSECURITY_QUALITY_OF_SERVICE, ClientView: PPORT_VIEW, RequiredServerSid: PSID, ServerView: PREMOTE_PORT_VIEW, MaxMessageLength: PULONG, ConnectionInformation: PVOID, ConnectionInformationLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSerializeBoot

*Function*

```rust
fn ZwSerializeBoot() -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetBootEntryOrder

*Function*

```rust
fn ZwSetBootEntryOrder(Ids: PULONG, Count: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetBootOptions

*Function*

```rust
fn ZwSetBootOptions(BootOptions: PBOOT_OPTIONS, FieldsToChange: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetCachedSigningLevel

*Function*

```rust
fn ZwSetCachedSigningLevel(Flags: ULONG, InputSigningLevel: SE_SIGNING_LEVEL, SourceFiles: PHANDLE, SourceFileCount: ULONG, TargetFile: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetContextThread

*Function*

```rust
fn ZwSetContextThread(ThreadHandle: HANDLE, ThreadContext: PCONTEXT) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetDebugFilterState

*Function*

```rust
fn ZwSetDebugFilterState(ComponentId: ULONG, Level: ULONG, State: BOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetDefaultHardErrorPort

*Function*

```rust
fn ZwSetDefaultHardErrorPort(DefaultHardErrorPort: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetDefaultLocale

*Function*

```rust
fn ZwSetDefaultLocale(UserProfile: BOOLEAN, DefaultLocaleId: LCID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetDefaultUILanguage

*Function*

```rust
fn ZwSetDefaultUILanguage(DefaultUILanguageId: LANGID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetDriverEntryOrder

*Function*

```rust
fn ZwSetDriverEntryOrder(Ids: PULONG, Count: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetEaFile

*Function*

```rust
fn ZwSetEaFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetEvent

*Function*

```rust
fn ZwSetEvent(EventHandle: HANDLE, PreviousState: PLONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetEventBoostPriority

*Function*

```rust
fn ZwSetEventBoostPriority(EventHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetHighEventPair

*Function*

```rust
fn ZwSetHighEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetHighWaitLowEventPair

*Function*

```rust
fn ZwSetHighWaitLowEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetIRTimer

*Function*

```rust
fn ZwSetIRTimer(TimerHandle: HANDLE, DueTime: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationDebugObject

*Function*

```rust
fn ZwSetInformationDebugObject(DebugObjectHandle: HANDLE, DebugObjectInformationClass: DEBUGOBJECTINFOCLASS, DebugInformation: PVOID, DebugInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationEnlistment

*Function*

```rust
fn ZwSetInformationEnlistment(EnlistmentHandle: HANDLE, EnlistmentInformationClass: ENLISTMENT_INFORMATION_CLASS, EnlistmentInformation: PVOID, EnlistmentInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationFile

*Function*

```rust
fn ZwSetInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, FileInformation: PVOID, Length: ULONG, FileInformationClass: FILE_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationJobObject

*Function*

```rust
fn ZwSetInformationJobObject(JobHandle: HANDLE, JobObjectInformationClass: JOBOBJECTINFOCLASS, JobObjectInformation: PVOID, JobObjectInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationKey

*Function*

```rust
fn ZwSetInformationKey(KeyHandle: HANDLE, KeySetInformationClass: KEY_SET_INFORMATION_CLASS, KeySetInformation: PVOID, KeySetInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationObject

*Function*

```rust
fn ZwSetInformationObject(Handle: HANDLE, ObjectInformationClass: OBJECT_INFORMATION_CLASS, ObjectInformation: PVOID, ObjectInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationProcess

*Function*

```rust
fn ZwSetInformationProcess(ProcessHandle: HANDLE, ProcessInformationClass: PROCESSINFOCLASS, ProcessInformation: PVOID, ProcessInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationResourceManager

*Function*

```rust
fn ZwSetInformationResourceManager(ResourceManagerHandle: HANDLE, ResourceManagerInformationClass: RESOURCEMANAGER_INFORMATION_CLASS, ResourceManagerInformation: PVOID, ResourceManagerInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationThread

*Function*

```rust
fn ZwSetInformationThread(ThreadHandle: HANDLE, ThreadInformationClass: THREADINFOCLASS, ThreadInformation: PVOID, ThreadInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationToken

*Function*

```rust
fn ZwSetInformationToken(TokenHandle: HANDLE, TokenInformationClass: TOKEN_INFORMATION_CLASS, TokenInformation: PVOID, TokenInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationTransaction

*Function*

```rust
fn ZwSetInformationTransaction(TransactionHandle: HANDLE, TransactionInformationClass: TRANSACTION_INFORMATION_CLASS, TransactionInformation: PVOID, TransactionInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationTransactionManager

*Function*

```rust
fn ZwSetInformationTransactionManager(TmHandle: HANDLE, TransactionManagerInformationClass: TRANSACTIONMANAGER_INFORMATION_CLASS, TransactionManagerInformation: PVOID, TransactionManagerInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationVirtualMemory

*Function*

```rust
fn ZwSetInformationVirtualMemory(ProcessHandle: HANDLE, VmInformationClass: VIRTUAL_MEMORY_INFORMATION_CLASS, NumberOfEntries: ULONG_PTR, VirtualAddresses: PMEMORY_RANGE_ENTRY, VmInformation: PVOID, VmInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetInformationWorkerFactory

*Function*

```rust
fn ZwSetInformationWorkerFactory(WorkerFactoryHandle: HANDLE, WorkerFactoryInformationClass: WORKERFACTORYINFOCLASS, WorkerFactoryInformation: PVOID, WorkerFactoryInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetIntervalProfile

*Function*

```rust
fn ZwSetIntervalProfile(Interval: ULONG, Source: KPROFILE_SOURCE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetIoCompletion

*Function*

```rust
fn ZwSetIoCompletion(IoCompletionHandle: HANDLE, KeyContext: PVOID, ApcContext: PVOID, IoStatus: NTSTATUS, IoStatusInformation: ULONG_PTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetIoCompletionEx

*Function*

```rust
fn ZwSetIoCompletionEx(IoCompletionHandle: HANDLE, IoCompletionPacketHandle: HANDLE, KeyContext: PVOID, ApcContext: PVOID, IoStatus: NTSTATUS, IoStatusInformation: ULONG_PTR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetLdtEntries

*Function*

```rust
fn ZwSetLdtEntries(Selector0: ULONG, Entry0Low: ULONG, Entry0Hi: ULONG, Selector1: ULONG, Entry1Low: ULONG, Entry1Hi: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetLowEventPair

*Function*

```rust
fn ZwSetLowEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetLowWaitHighEventPair

*Function*

```rust
fn ZwSetLowWaitHighEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetQuotaInformationFile

*Function*

```rust
fn ZwSetQuotaInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetSecurityObject

*Function*

```rust
fn ZwSetSecurityObject(Handle: HANDLE, SecurityInformation: SECURITY_INFORMATION, SecurityDescriptor: PSECURITY_DESCRIPTOR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetSystemEnvironmentValue

*Function*

```rust
fn ZwSetSystemEnvironmentValue(VariableName: PUNICODE_STRING, VariableValue: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetSystemEnvironmentValueEx

*Function*

```rust
fn ZwSetSystemEnvironmentValueEx(VariableName: PUNICODE_STRING, VendorGuid: LPGUID, Value: PVOID, ValueLength: ULONG, Attributes: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetSystemInformation

*Function*

```rust
fn ZwSetSystemInformation(SystemInformationClass: SYSTEM_INFORMATION_CLASS, SystemInformation: PVOID, SystemInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetSystemPowerState

*Function*

```rust
fn ZwSetSystemPowerState(SystemAction: POWER_ACTION, LightestSystemState: SYSTEM_POWER_STATE, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetSystemTime

*Function*

```rust
fn ZwSetSystemTime(SystemTime: PLARGE_INTEGER, PreviousTime: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetThreadExecutionState

*Function*

```rust
fn ZwSetThreadExecutionState(NewFlags: EXECUTION_STATE, PreviousFlags: *mut EXECUTION_STATE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetTimer

*Function*

```rust
fn ZwSetTimer(TimerHandle: HANDLE, DueTime: PLARGE_INTEGER, TimerApcRoutine: PTIMER_APC_ROUTINE, TimerContext: PVOID, ResumeTimer: BOOLEAN, Period: LONG, PreviousState: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetTimer2

*Function*

```rust
fn ZwSetTimer2(TimerHandle: HANDLE, DueTime: PLARGE_INTEGER, Period: PLARGE_INTEGER, Parameters: PT2_SET_PARAMETERS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetTimerEx

*Function*

```rust
fn ZwSetTimerEx(TimerHandle: HANDLE, TimerSetInformationClass: TIMER_SET_INFORMATION_CLASS, TimerSetInformation: PVOID, TimerSetInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetTimerResolution

*Function*

```rust
fn ZwSetTimerResolution(DesiredTime: ULONG, SetResolution: BOOLEAN, ActualTime: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetUuidSeed

*Function*

```rust
fn ZwSetUuidSeed(Seed: PCHAR) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetValueKey

*Function*

```rust
fn ZwSetValueKey(KeyHandle: HANDLE, ValueName: PUNICODE_STRING, TitleIndex: ULONG, Type: ULONG, Data: PVOID, DataSize: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetVolumeInformationFile

*Function*

```rust
fn ZwSetVolumeInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, FsInformation: PVOID, Length: ULONG, FsInformationClass: FS_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSetWnfProcessNotificationEvent

*Function*

```rust
fn ZwSetWnfProcessNotificationEvent(NotificationEvent: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwShutdownSystem

*Function*

```rust
fn ZwShutdownSystem(Action: SHUTDOWN_ACTION) -> NTSTATUS
```



## ntapi::ntzwapi::ZwShutdownWorkerFactory

*Function*

```rust
fn ZwShutdownWorkerFactory(WorkerFactoryHandle: HANDLE, PendingWorkerCount: *mut LONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSignalAndWaitForSingleObject

*Function*

```rust
fn ZwSignalAndWaitForSingleObject(SignalHandle: HANDLE, WaitHandle: HANDLE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSinglePhaseReject

*Function*

```rust
fn ZwSinglePhaseReject(EnlistmentHandle: HANDLE, TmVirtualClock: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwStartProfile

*Function*

```rust
fn ZwStartProfile(ProfileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwStopProfile

*Function*

```rust
fn ZwStopProfile(ProfileHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSubscribeWnfStateChange

*Function*

```rust
fn ZwSubscribeWnfStateChange(StateName: PCWNF_STATE_NAME, ChangeStamp: WNF_CHANGE_STAMP, EventMask: ULONG, SubscriptionId: PULONG64) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSuspendProcess

*Function*

```rust
fn ZwSuspendProcess(ProcessHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSuspendThread

*Function*

```rust
fn ZwSuspendThread(ThreadHandle: HANDLE, PreviousSuspendCount: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwSystemDebugControl

*Function*

```rust
fn ZwSystemDebugControl(Command: SYSDBG_COMMAND, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwTerminateJobObject

*Function*

```rust
fn ZwTerminateJobObject(JobHandle: HANDLE, ExitStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwTerminateProcess

*Function*

```rust
fn ZwTerminateProcess(ProcessHandle: HANDLE, ExitStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwTerminateThread

*Function*

```rust
fn ZwTerminateThread(ThreadHandle: HANDLE, ExitStatus: NTSTATUS) -> NTSTATUS
```



## ntapi::ntzwapi::ZwTestAlert

*Function*

```rust
fn ZwTestAlert() -> NTSTATUS
```



## ntapi::ntzwapi::ZwThawRegistry

*Function*

```rust
fn ZwThawRegistry() -> NTSTATUS
```



## ntapi::ntzwapi::ZwThawTransactions

*Function*

```rust
fn ZwThawTransactions() -> NTSTATUS
```



## ntapi::ntzwapi::ZwTraceControl

*Function*

```rust
fn ZwTraceControl(FunctionCode: ULONG, InBuffer: PVOID, InBufferLen: ULONG, OutBuffer: PVOID, OutBufferLen: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwTraceEvent

*Function*

```rust
fn ZwTraceEvent(TraceHandle: HANDLE, Flags: ULONG, FieldSize: ULONG, Fields: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwTranslateFilePath

*Function*

```rust
fn ZwTranslateFilePath(InputFilePath: PFILE_PATH, OutputType: ULONG, OutputFilePath: PFILE_PATH, OutputFilePathLength: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUmsThreadYield

*Function*

```rust
fn ZwUmsThreadYield(SchedulerParam: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUnloadDriver

*Function*

```rust
fn ZwUnloadDriver(DriverServiceName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUnloadKey

*Function*

```rust
fn ZwUnloadKey(TargetKey: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUnloadKey2

*Function*

```rust
fn ZwUnloadKey2(TargetKey: POBJECT_ATTRIBUTES, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUnloadKeyEx

*Function*

```rust
fn ZwUnloadKeyEx(TargetKey: POBJECT_ATTRIBUTES, Event: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUnlockFile

*Function*

```rust
fn ZwUnlockFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, ByteOffset: PLARGE_INTEGER, Length: PLARGE_INTEGER, Key: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUnlockVirtualMemory

*Function*

```rust
fn ZwUnlockVirtualMemory(ProcessHandle: HANDLE, BaseAddress: *mut PVOID, RegionSize: PSIZE_T, MapType: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUnmapViewOfSection

*Function*

```rust
fn ZwUnmapViewOfSection(ProcessHandle: HANDLE, BaseAddress: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUnmapViewOfSectionEx

*Function*

```rust
fn ZwUnmapViewOfSectionEx(ProcessHandle: HANDLE, BaseAddress: PVOID, Flags: ULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUnsubscribeWnfStateChange

*Function*

```rust
fn ZwUnsubscribeWnfStateChange(StateName: PCWNF_STATE_NAME) -> NTSTATUS
```



## ntapi::ntzwapi::ZwUpdateWnfStateData

*Function*

```rust
fn ZwUpdateWnfStateData(StateName: PCWNF_STATE_NAME, Buffer: *const VOID, Length: ULONG, TypeId: PCWNF_TYPE_ID, ExplicitScope: *const VOID, MatchingChangeStamp: WNF_CHANGE_STAMP, CheckStamp: LOGICAL) -> NTSTATUS
```



## ntapi::ntzwapi::ZwVdmControl

*Function*

```rust
fn ZwVdmControl(Service: VDMSERVICECLASS, ServiceData: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWaitForAlertByThreadId

*Function*

```rust
fn ZwWaitForAlertByThreadId(Address: PVOID, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWaitForDebugEvent

*Function*

```rust
fn ZwWaitForDebugEvent(DebugObjectHandle: HANDLE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER, WaitStateChange: PVOID) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWaitForKeyedEvent

*Function*

```rust
fn ZwWaitForKeyedEvent(KeyedEventHandle: HANDLE, KeyValue: PVOID, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWaitForMultipleObjects

*Function*

```rust
fn ZwWaitForMultipleObjects(Count: ULONG, Handles: *mut HANDLE, WaitType: WAIT_TYPE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWaitForMultipleObjects32

*Function*

```rust
fn ZwWaitForMultipleObjects32(Count: ULONG, Handles: *mut LONG, WaitType: WAIT_TYPE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWaitForSingleObject

*Function*

```rust
fn ZwWaitForSingleObject(Handle: HANDLE, Alertable: BOOLEAN, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWaitForWorkViaWorkerFactory

*Function*

```rust
fn ZwWaitForWorkViaWorkerFactory(WorkerFactoryHandle: HANDLE, MiniPacket: *mut FILE_IO_COMPLETION_INFORMATION) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWaitHighEventPair

*Function*

```rust
fn ZwWaitHighEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWaitLowEventPair

*Function*

```rust
fn ZwWaitLowEventPair(EventPairHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWorkerFactoryWorkerReady

*Function*

```rust
fn ZwWorkerFactoryWorkerReady(WorkerFactoryHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWriteFile

*Function*

```rust
fn ZwWriteFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, ByteOffset: PLARGE_INTEGER, Key: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWriteFileGather

*Function*

```rust
fn ZwWriteFileGather(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, SegmentArray: PFILE_SEGMENT_ELEMENT, Length: ULONG, ByteOffset: PLARGE_INTEGER, Key: PULONG) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWriteRequestData

*Function*

```rust
fn ZwWriteRequestData(PortHandle: HANDLE, Message: PPORT_MESSAGE, DataEntryIndex: ULONG, Buffer: PVOID, BufferSize: SIZE_T, NumberOfBytesWritten: PSIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwWriteVirtualMemory

*Function*

```rust
fn ZwWriteVirtualMemory(ProcessHandle: HANDLE, BaseAddress: PVOID, Buffer: PVOID, BufferSize: SIZE_T, NumberOfBytesWritten: PSIZE_T) -> NTSTATUS
```



## ntapi::ntzwapi::ZwYieldExecution

*Function*

```rust
fn ZwYieldExecution() -> NTSTATUS
```



