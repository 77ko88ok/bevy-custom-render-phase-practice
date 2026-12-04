**ntapi > winsta**

# Module: winsta

## Contents

**Structs**

- [`ASYNCCONFIG`](#asyncconfig)
- [`CACHE_STATISTICS`](#cache_statistics)
- [`CDCONFIG`](#cdconfig)
- [`CONNECTCONFIG`](#connectconfig)
- [`FLOWCONTROLCONFIG`](#flowcontrolconfig)
- [`NASICONFIG`](#nasiconfig)
- [`NETWORKCONFIG`](#networkconfig)
- [`OEMTDCONFIG`](#oemtdconfig)
- [`PDCONFIG2`](#pdconfig2)
- [`PDPARAMS`](#pdparams)
- [`PROTOCOLCOUNTERS`](#protocolcounters)
- [`PROTOCOLSTATUS`](#protocolstatus)
- [`RESERVED_CACHE`](#reserved_cache)
- [`SESSIONIDW`](#sessionidw)
- [`THINWIRECACHE`](#thinwirecache)
- [`TSHARE_CACHE`](#tshare_cache)
- [`TSHARE_COUNTERS`](#tshare_counters)
- [`TS_ALL_PROCESSES_INFO`](#ts_all_processes_info)
- [`TS_COUNTER`](#ts_counter)
- [`TS_COUNTER_HEADER`](#ts_counter_header)
- [`TS_PROCESS_INFORMATION_NT4`](#ts_process_information_nt4)
- [`TS_SYS_PROCESS_INFORMATION`](#ts_sys_process_information)
- [`USERCONFIG`](#userconfig)
- [`VARDATA_WIRE`](#vardata_wire)
- [`WDCONFIG`](#wdconfig)
- [`WINSTACONFIGWIRE`](#winstaconfigwire)
- [`WINSTATIONCLIENT`](#winstationclient)
- [`WINSTATIONCLIENTDATA`](#winstationclientdata)
- [`WINSTATIONCREATE`](#winstationcreate)
- [`WINSTATIONINFORMATION`](#winstationinformation)
- [`WINSTATIONINFORMATIONEX`](#winstationinformationex)
- [`WINSTATIONINFORMATIONEX_LEVEL1`](#winstationinformationex_level1)
- [`WINSTATIONINFORMATIONEX_LEVEL2`](#winstationinformationex_level2)
- [`WINSTATIONLOADINDICATORDATA`](#winstationloadindicatordata)
- [`WINSTATIONPRODID`](#winstationprodid)
- [`WINSTATIONREMOTEADDRESS`](#winstationremoteaddress)
- [`WINSTATIONREMOTEADDRESS_u_ipv4`](#winstationremoteaddress_u_ipv4)
- [`WINSTATIONREMOTEADDRESS_u_ipv6`](#winstationremoteaddress_u_ipv6)
- [`WINSTATIONSHADOW`](#winstationshadow)
- [`WINSTATIONUSERTOKEN`](#winstationusertoken)
- [`WINSTATIONVIDEODATA`](#winstationvideodata)

**Unions**

- [`CACHE_STATISTICS_Specific`](#cache_statistics_specific)
- [`PDPARAMS_u`](#pdparams_u)
- [`PROTOCOLCOUNTERS_Specific`](#protocolcounters_specific)
- [`SESSIONIDW_u`](#sessionidw_u)
- [`WINSTATIONINFORMATIONEX_LEVEL`](#winstationinformationex_level)
- [`WINSTATIONREMOTEADDRESS_u`](#winstationremoteaddress_u)

**Functions**

- [`WinStationCloseServer`](#winstationcloseserver)
- [`WinStationConnectW`](#winstationconnectw)
- [`WinStationDisconnect`](#winstationdisconnect)
- [`WinStationEnumerateProcesses`](#winstationenumerateprocesses)
- [`WinStationEnumerateW`](#winstationenumeratew)
- [`WinStationFreeGAPMemory`](#winstationfreegapmemory)
- [`WinStationFreeMemory`](#winstationfreememory)
- [`WinStationGetAllProcesses`](#winstationgetallprocesses)
- [`WinStationGetProcessSid`](#winstationgetprocesssid)
- [`WinStationGetTermSrvCountersValue`](#winstationgettermsrvcountersvalue)
- [`WinStationNameFromLogonIdW`](#winstationnamefromlogonidw)
- [`WinStationOpenServerW`](#winstationopenserverw)
- [`WinStationQueryInformationW`](#winstationqueryinformationw)
- [`WinStationRegisterConsoleNotification`](#winstationregisterconsolenotification)
- [`WinStationReset`](#winstationreset)
- [`WinStationRevertFromServicesSession`](#winstationrevertfromservicessession)
- [`WinStationSendMessageW`](#winstationsendmessagew)
- [`WinStationServerPing`](#winstationserverping)
- [`WinStationSetInformationW`](#winstationsetinformationw)
- [`WinStationShadow`](#winstationshadow)
- [`WinStationShadowStop`](#winstationshadowstop)
- [`WinStationShutdownSystem`](#winstationshutdownsystem)
- [`WinStationSwitchToServicesSession`](#winstationswitchtoservicessession)
- [`WinStationTerminateProcess`](#winstationterminateprocess)
- [`WinStationUnRegisterConsoleNotification`](#winstationunregisterconsolenotification)
- [`WinStationWaitSystemEvent`](#winstationwaitsystemevent)
- [`_WinStationWaitForConnect`](#_winstationwaitforconnect)

**Constants**

- [`AvailablePagesConstraint`](#availablepagesconstraint)
- [`CALLBACK_LENGTH`](#callback_length)
- [`CDNAME_LENGTH`](#cdname_length)
- [`CLIENTADDRESS_LENGTH`](#clientaddress_length)
- [`CLIENTDATANAME_LENGTH`](#clientdataname_length)
- [`CLIENTLICENSE_LENGTH`](#clientlicense_length)
- [`CLIENTMODEM_LENGTH`](#clientmodem_length)
- [`CLIENTNAME_LENGTH`](#clientname_length)
- [`CLIENT_PRODUCT_ID_LENGTH`](#client_product_id_length)
- [`CPUConstraint`](#cpuconstraint)
- [`Callback_Disable`](#callback_disable)
- [`Callback_Fixed`](#callback_fixed)
- [`Callback_Roving`](#callback_roving)
- [`CdClass_Maximum`](#cdclass_maximum)
- [`CdModem`](#cdmodem)
- [`CdNone`](#cdnone)
- [`Connect_CTS`](#connect_cts)
- [`Connect_DCD`](#connect_dcd)
- [`Connect_DSR`](#connect_dsr)
- [`Connect_FirstChar`](#connect_firstchar)
- [`Connect_Perm`](#connect_perm)
- [`Connect_RI`](#connect_ri)
- [`DEVICENAME_LENGTH`](#devicename_length)
- [`DIRECTORY_LENGTH`](#directory_length)
- [`DLLNAME_LENGTH`](#dllname_length)
- [`DOMAIN_LENGTH`](#domain_length)
- [`ErrorConstraint`](#errorconstraint)
- [`FlowControl_Hardware`](#flowcontrol_hardware)
- [`FlowControl_None`](#flowcontrol_none)
- [`FlowControl_Software`](#flowcontrol_software)
- [`IMEFILENAME_LENGTH`](#imefilename_length)
- [`INITIALPROGRAM_LENGTH`](#initialprogram_length)
- [`KBDALT`](#kbdalt)
- [`KBDCTRL`](#kbdctrl)
- [`KBDSHIFT`](#kbdshift)
- [`LOGONID_CURRENT`](#logonid_current)
- [`MAX_BR_NAME`](#max_br_name)
- [`MAX_COUNTER_EXTENSIONS`](#max_counter_extensions)
- [`MAX_THINWIRECACHE`](#max_thinwirecache)
- [`MODEMNAME_LENGTH`](#modemname_length)
- [`NASIFILESERVER_LENGTH`](#nasifileserver_length)
- [`NASIPASSWORD_LENGTH`](#nasipassword_length)
- [`NASISESSIONNAME_LENGTH`](#nasisessionname_length)
- [`NASISPECIFICNAME_LENGTH`](#nasispecificname_length)
- [`NASIUSERNAME_LENGTH`](#nasiusername_length)
- [`NonPagedPoolConstraint`](#nonpagedpoolconstraint)
- [`PASSWORD_LENGTH`](#password_length)
- [`PDNAME_LENGTH`](#pdname_length)
- [`PagedPoolConstraint`](#pagedpoolconstraint)
- [`ReceiveFlowControl_DTR`](#receiveflowcontrol_dtr)
- [`ReceiveFlowControl_None`](#receiveflowcontrol_none)
- [`ReceiveFlowControl_RTS`](#receiveflowcontrol_rts)
- [`SERVERNAME_CURRENT`](#servername_current)
- [`SIZEOF_TS4_SYSTEM_PROCESS_INFORMATION`](#sizeof_ts4_system_process_information)
- [`SIZEOF_TS4_SYSTEM_THREAD_INFORMATION`](#sizeof_ts4_system_thread_information)
- [`STACK_ADDRESS_LENGTH`](#stack_address_length)
- [`SdAsync`](#sdasync)
- [`SdConsole`](#sdconsole)
- [`SdNetwork`](#sdnetwork)
- [`SdNone`](#sdnone)
- [`SdOemTransport`](#sdoemtransport)
- [`Shadow_Disable`](#shadow_disable)
- [`Shadow_EnableInputNoNotify`](#shadow_enableinputnonotify)
- [`Shadow_EnableInputNotify`](#shadow_enableinputnotify)
- [`Shadow_EnableNoInputNoNotify`](#shadow_enablenoinputnonotify)
- [`Shadow_EnableNoInputNotify`](#shadow_enablenoinputnotify)
- [`State_Active`](#state_active)
- [`State_ConnectQuery`](#state_connectquery)
- [`State_Connected`](#state_connected)
- [`State_Disconnected`](#state_disconnected)
- [`State_Down`](#state_down)
- [`State_Idle`](#state_idle)
- [`State_Init`](#state_init)
- [`State_Listen`](#state_listen)
- [`State_NoShadow`](#state_noshadow)
- [`State_Reset`](#state_reset)
- [`State_Shadow`](#state_shadow)
- [`State_Shadowed`](#state_shadowed)
- [`State_Shadowing`](#state_shadowing)
- [`SystemPtesConstraint`](#systemptesconstraint)
- [`TERMSRV_CURRENT_ACTIVE_SESSIONS`](#termsrv_current_active_sessions)
- [`TERMSRV_CURRENT_DISC_SESSIONS`](#termsrv_current_disc_sessions)
- [`TERMSRV_CURRENT_LOGGEDON_SESSIONS`](#termsrv_current_loggedon_sessions)
- [`TERMSRV_CURRENT_TERMINATING_SESSIONS`](#termsrv_current_terminating_sessions)
- [`TERMSRV_DISC_SESSIONS`](#termsrv_disc_sessions)
- [`TERMSRV_PENDING_SESSIONS`](#termsrv_pending_sessions)
- [`TERMSRV_RECON_SESSIONS`](#termsrv_recon_sessions)
- [`TERMSRV_SUCC_LOCAL_LOGONS`](#termsrv_succ_local_logons)
- [`TERMSRV_SUCC_REMOTE_LOGONS`](#termsrv_succ_remote_logons)
- [`TERMSRV_SUCC_SESSION0_LOGONS`](#termsrv_succ_session0_logons)
- [`TERMSRV_SUCC_TOTAL_LOGONS`](#termsrv_succ_total_logons)
- [`TERMSRV_TOTAL_SESSIONS`](#termsrv_total_sessions)
- [`TS_PROCESS_INFO_MAGIC_NT4`](#ts_process_info_magic_nt4)
- [`TransmitFlowControl_CTS`](#transmitflowcontrol_cts)
- [`TransmitFlowControl_DSR`](#transmitflowcontrol_dsr)
- [`TransmitFlowControl_None`](#transmitflowcontrol_none)
- [`USERNAME_LENGTH`](#username_length)
- [`WDNAME_LENGTH`](#wdname_length)
- [`WDPREFIX_LENGTH`](#wdprefix_length)
- [`WEVENT_ALL`](#wevent_all)
- [`WEVENT_CONNECT`](#wevent_connect)
- [`WEVENT_CREATE`](#wevent_create)
- [`WEVENT_DELETE`](#wevent_delete)
- [`WEVENT_DISCONNECT`](#wevent_disconnect)
- [`WEVENT_FLUSH`](#wevent_flush)
- [`WEVENT_LICENSE`](#wevent_license)
- [`WEVENT_LOGOFF`](#wevent_logoff)
- [`WEVENT_LOGON`](#wevent_logon)
- [`WEVENT_NONE`](#wevent_none)
- [`WEVENT_RENAME`](#wevent_rename)
- [`WEVENT_STATECHANGE`](#wevent_statechange)
- [`WINSTATIONNAME_LENGTH`](#winstationname_length)
- [`WINSTATION_ALL_ACCESS`](#winstation_all_access)
- [`WINSTATION_CONNECT`](#winstation_connect)
- [`WINSTATION_CURRENT_GUEST_ACCESS`](#winstation_current_guest_access)
- [`WINSTATION_CURRENT_USER_ACCESS`](#winstation_current_user_access)
- [`WINSTATION_DISCONNECT`](#winstation_disconnect)
- [`WINSTATION_GUEST_ACCESS`](#winstation_guest_access)
- [`WINSTATION_LOGOFF`](#winstation_logoff)
- [`WINSTATION_LOGON`](#winstation_logon)
- [`WINSTATION_MSG`](#winstation_msg)
- [`WINSTATION_QUERY`](#winstation_query)
- [`WINSTATION_RESET`](#winstation_reset)
- [`WINSTATION_SET`](#winstation_set)
- [`WINSTATION_SHADOW`](#winstation_shadow)
- [`WINSTATION_USER_ACCESS`](#winstation_user_access)
- [`WINSTATION_VIRTUAL`](#winstation_virtual)
- [`WNOTIFY_ALL_SESSIONS`](#wnotify_all_sessions)
- [`WSD_LOGOFF`](#wsd_logoff)
- [`WSD_POWEROFF`](#wsd_poweroff)
- [`WSD_REBOOT`](#wsd_reboot)
- [`WSD_SHUTDOWN`](#wsd_shutdown)
- [`WinStationBeep`](#winstationbeep)
- [`WinStationCd`](#winstationcd)
- [`WinStationClient`](#winstationclient)
- [`WinStationClientData`](#winstationclientdata)
- [`WinStationConfiguration`](#winstationconfiguration)
- [`WinStationCreateData`](#winstationcreatedata)
- [`WinStationDigProductId`](#winstationdigproductid)
- [`WinStationDisallowAutoReconnect`](#winstationdisallowautoreconnect)
- [`WinStationEffectsPolicy`](#winstationeffectspolicy)
- [`WinStationEncryptionOff`](#winstationencryptionoff)
- [`WinStationEncryptionPerm`](#winstationencryptionperm)
- [`WinStationExecSrvSystemPipe`](#winstationexecsrvsystempipe)
- [`WinStationIdleTime`](#winstationidletime)
- [`WinStationInformation`](#winstationinformation)
- [`WinStationInformationEx`](#winstationinformationex)
- [`WinStationInitialProgram`](#winstationinitialprogram)
- [`WinStationIsAdminLoggedOn`](#winstationisadminloggedon)
- [`WinStationLastReconnectType`](#winstationlastreconnecttype)
- [`WinStationLoadBalanceSessionTarget`](#winstationloadbalancesessiontarget)
- [`WinStationLoadIndicator`](#winstationloadindicator)
- [`WinStationLockedState`](#winstationlockedstate)
- [`WinStationModules`](#winstationmodules)
- [`WinStationMprNotifyInfo`](#winstationmprnotifyinfo)
- [`WinStationNtSecurity`](#winstationntsecurity)
- [`WinStationPd`](#winstationpd)
- [`WinStationPdParams`](#winstationpdparams)
- [`WinStationPrinter`](#winstationprinter)
- [`WinStationReconnectedFromId`](#winstationreconnectedfromid)
- [`WinStationRemoteAddress`](#winstationremoteaddress)
- [`WinStationSecureDesktopEnter`](#winstationsecuredesktopenter)
- [`WinStationSecureDesktopExit`](#winstationsecuredesktopexit)
- [`WinStationShadowInfo`](#winstationshadowinfo)
- [`WinStationSmartCardAutoLogon`](#winstationsmartcardautologon)
- [`WinStationSystemTrace`](#winstationsystemtrace)
- [`WinStationTrace`](#winstationtrace)
- [`WinStationType`](#winstationtype)
- [`WinStationUnused1`](#winstationunused1)
- [`WinStationUserToken`](#winstationusertoken)
- [`WinStationValidationInfo`](#winstationvalidationinfo)
- [`WinStationVideoData`](#winstationvideodata)
- [`WinStationVirtualData`](#winstationvirtualdata)
- [`WinStationWd`](#winstationwd)

**Type Aliases**

- [`ASYNCCONNECTCLASS`](#asyncconnectclass)
- [`CALLBACKCLASS`](#callbackclass)
- [`CDCLASS`](#cdclass)
- [`CDNAME`](#cdname)
- [`CLIENTDATANAME`](#clientdataname)
- [`DEVICENAME`](#devicename)
- [`DLLNAME`](#dllname)
- [`FLOWCONTROLCLASS`](#flowcontrolclass)
- [`LOADFACTORTYPE`](#loadfactortype)
- [`MODEMNAME`](#modemname)
- [`NASIFILESERVER`](#nasifileserver)
- [`NASIPASSWORD`](#nasipassword)
- [`NASISESIONNAME`](#nasisesionname)
- [`NASISPECIFICNAME`](#nasispecificname)
- [`NASIUSERNAME`](#nasiusername)
- [`PASYNCCONFIG`](#pasyncconfig)
- [`PCACHE_STATISTICS`](#pcache_statistics)
- [`PCDCONFIG`](#pcdconfig)
- [`PCLIENTDATANAME`](#pclientdataname)
- [`PCONNECTCONFIG`](#pconnectconfig)
- [`PDNAME`](#pdname)
- [`PFLOWCONTROLCONFIG`](#pflowcontrolconfig)
- [`PNASICONFIG`](#pnasiconfig)
- [`PNETWORKCONFIG`](#pnetworkconfig)
- [`POEMTDCONFIG`](#poemtdconfig)
- [`PPDCONFIG2`](#ppdconfig2)
- [`PPDPARAMS`](#ppdparams)
- [`PPROTOCOLCOUNTERS`](#pprotocolcounters)
- [`PPROTOCOLSTATUS`](#pprotocolstatus)
- [`PRESERVED_CACHE`](#preserved_cache)
- [`PSESSIONIDW`](#psessionidw)
- [`PTHINWIRECACHE`](#pthinwirecache)
- [`PTSHARE_CACHE`](#ptshare_cache)
- [`PTSHARE_COUNTERS`](#ptshare_counters)
- [`PTS_ALL_PROCESSES_INFO`](#pts_all_processes_info)
- [`PTS_COUNTER`](#pts_counter)
- [`PTS_COUNTER_HEADER`](#pts_counter_header)
- [`PTS_PROCESS_INFORMATION_NT4`](#pts_process_information_nt4)
- [`PTS_SYS_PROCESS_INFORMATION`](#pts_sys_process_information)
- [`PTS_TIME_ZONE_INFORMATION`](#pts_time_zone_information)
- [`PUSERCONFIG`](#puserconfig)
- [`PVARDATA_WIRE`](#pvardata_wire)
- [`PWDCONFIG`](#pwdconfig)
- [`PWINSTACONFIGWIRE`](#pwinstaconfigwire)
- [`PWINSTATIONCLIENT`](#pwinstationclient)
- [`PWINSTATIONCLIENTDATA`](#pwinstationclientdata)
- [`PWINSTATIONCREATE`](#pwinstationcreate)
- [`PWINSTATIONINFORMATION`](#pwinstationinformation)
- [`PWINSTATIONINFORMATIONEX`](#pwinstationinformationex)
- [`PWINSTATIONINFORMATIONEX_LEVEL`](#pwinstationinformationex_level)
- [`PWINSTATIONINFORMATIONEX_LEVEL1`](#pwinstationinformationex_level1)
- [`PWINSTATIONINFORMATIONEX_LEVEL2`](#pwinstationinformationex_level2)
- [`PWINSTATIONLOADINDICATORDATA`](#pwinstationloadindicatordata)
- [`PWINSTATIONPRODID`](#pwinstationprodid)
- [`PWINSTATIONREMOTEADDRESS`](#pwinstationremoteaddress)
- [`PWINSTATIONSHADOW`](#pwinstationshadow)
- [`PWINSTATIONUSERTOKEN`](#pwinstationusertoken)
- [`PWINSTATIONVIDEODATA`](#pwinstationvideodata)
- [`RECEIVEFLOWCONTROLCLASS`](#receiveflowcontrolclass)
- [`SDCLASS`](#sdclass)
- [`SHADOWCLASS`](#shadowclass)
- [`SHADOWSTATECLASS`](#shadowstateclass)
- [`TRANSMITFLOWCONTROLCLASS`](#transmitflowcontrolclass)
- [`TS_TIME_ZONE_INFORMATION`](#ts_time_zone_information)
- [`WDNAME`](#wdname)
- [`WDPREFIX`](#wdprefix)
- [`WINSTATIONINFOCLASS`](#winstationinfoclass)
- [`WINSTATIONNAME`](#winstationname)
- [`WINSTATIONSTATECLASS`](#winstationstateclass)

---

## ntapi::winsta::ASYNCCONFIG

*Struct*

**Fields:**
- `DeviceName: DEVICENAME`
- `ModemName: MODEMNAME`
- `BaudRate: winapi::shared::ntdef::ULONG`
- `Parity: winapi::shared::ntdef::ULONG`
- `StopBits: winapi::shared::ntdef::ULONG`
- `ByteSize: winapi::shared::ntdef::ULONG`
- `Bitfields: winapi::shared::ntdef::ULONG`
- `FlowControl: FLOWCONTROLCONFIG`
- `Connect: CONNECTCONFIG`

**Methods:**

- `fn fEnableDsrSensitivity(self: &Self) -> ULONG`
- `fn set_fEnableDsrSensitivity(self: & mut Self, val: ULONG)`
- `fn fConnectionDriver(self: &Self) -> ULONG`
- `fn set_fConnectionDriver(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ASYNCCONFIG`



## ntapi::winsta::ASYNCCONNECTCLASS

*Type Alias*: `u32`



## ntapi::winsta::AvailablePagesConstraint

*Constant*: `LOADFACTORTYPE`



## ntapi::winsta::CACHE_STATISTICS

*Struct*

**Fields:**
- `ProtocolType: winapi::shared::ntdef::USHORT`
- `Length: winapi::shared::ntdef::USHORT`
- `Specific: CACHE_STATISTICS_Specific`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CACHE_STATISTICS`



## ntapi::winsta::CACHE_STATISTICS_Specific

*Union*

**Fields:**
- `ReservedCacheStats: RESERVED_CACHE`
- `TShareCacheStats: TSHARE_CACHE`
- `Reserved: [winapi::shared::ntdef::ULONG; 20]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CACHE_STATISTICS_Specific`



## ntapi::winsta::CALLBACKCLASS

*Type Alias*: `u32`



## ntapi::winsta::CALLBACK_LENGTH

*Constant*: `usize`



## ntapi::winsta::CDCLASS

*Type Alias*: `u32`



## ntapi::winsta::CDCONFIG

*Struct*

**Fields:**
- `CdClass: CDCLASS`
- `CdName: CDNAME`
- `CdDLL: DLLNAME`
- `CdFlag: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CDCONFIG`



## ntapi::winsta::CDNAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 33]`



## ntapi::winsta::CDNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::CLIENTADDRESS_LENGTH

*Constant*: `usize`



## ntapi::winsta::CLIENTDATANAME

*Type Alias*: `[winapi::shared::ntdef::CHAR; 8]`



## ntapi::winsta::CLIENTDATANAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::CLIENTLICENSE_LENGTH

*Constant*: `usize`



## ntapi::winsta::CLIENTMODEM_LENGTH

*Constant*: `usize`



## ntapi::winsta::CLIENTNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::CLIENT_PRODUCT_ID_LENGTH

*Constant*: `usize`



## ntapi::winsta::CONNECTCONFIG

*Struct*

**Fields:**
- `Type: ASYNCCONNECTCLASS`
- `Bitfields: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn fEnableBreakDisconnect(self: &Self) -> ULONG`
- `fn set_fEnableBreakDisconnect(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CONNECTCONFIG`



## ntapi::winsta::CPUConstraint

*Constant*: `LOADFACTORTYPE`



## ntapi::winsta::Callback_Disable

*Constant*: `CALLBACKCLASS`



## ntapi::winsta::Callback_Fixed

*Constant*: `CALLBACKCLASS`



## ntapi::winsta::Callback_Roving

*Constant*: `CALLBACKCLASS`



## ntapi::winsta::CdClass_Maximum

*Constant*: `CDCLASS`



## ntapi::winsta::CdModem

*Constant*: `CDCLASS`



## ntapi::winsta::CdNone

*Constant*: `CDCLASS`



## ntapi::winsta::Connect_CTS

*Constant*: `ASYNCCONNECTCLASS`



## ntapi::winsta::Connect_DCD

*Constant*: `ASYNCCONNECTCLASS`



## ntapi::winsta::Connect_DSR

*Constant*: `ASYNCCONNECTCLASS`



## ntapi::winsta::Connect_FirstChar

*Constant*: `ASYNCCONNECTCLASS`



## ntapi::winsta::Connect_Perm

*Constant*: `ASYNCCONNECTCLASS`



## ntapi::winsta::Connect_RI

*Constant*: `ASYNCCONNECTCLASS`



## ntapi::winsta::DEVICENAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 129]`



## ntapi::winsta::DEVICENAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::DIRECTORY_LENGTH

*Constant*: `usize`



## ntapi::winsta::DLLNAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 33]`



## ntapi::winsta::DLLNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::DOMAIN_LENGTH

*Constant*: `usize`



## ntapi::winsta::ErrorConstraint

*Constant*: `LOADFACTORTYPE`



## ntapi::winsta::FLOWCONTROLCLASS

*Type Alias*: `u32`



## ntapi::winsta::FLOWCONTROLCONFIG

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONG`
- `XonChar: winapi::shared::ntdef::CHAR`
- `XoffChar: winapi::shared::ntdef::CHAR`
- `Type: FLOWCONTROLCLASS`
- `HardwareReceive: RECEIVEFLOWCONTROLCLASS`
- `HardwareTransmit: TRANSMITFLOWCONTROLCLASS`

**Methods:**

- `fn fEnableSoftwareTx(self: &Self) -> ULONG`
- `fn set_fEnableSoftwareTx(self: & mut Self, val: ULONG)`
- `fn fEnableSoftwareRx(self: &Self) -> ULONG`
- `fn set_fEnableSoftwareRx(self: & mut Self, val: ULONG)`
- `fn fEnableDTR(self: &Self) -> ULONG`
- `fn set_fEnableDTR(self: & mut Self, val: ULONG)`
- `fn fEnableRTS(self: &Self) -> ULONG`
- `fn set_fEnableRTS(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FLOWCONTROLCONFIG`



## ntapi::winsta::FlowControl_Hardware

*Constant*: `FLOWCONTROLCLASS`



## ntapi::winsta::FlowControl_None

*Constant*: `FLOWCONTROLCLASS`



## ntapi::winsta::FlowControl_Software

*Constant*: `FLOWCONTROLCLASS`



## ntapi::winsta::IMEFILENAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::INITIALPROGRAM_LENGTH

*Constant*: `usize`



## ntapi::winsta::KBDALT

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::winsta::KBDCTRL

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::winsta::KBDSHIFT

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::winsta::LOADFACTORTYPE

*Type Alias*: `u32`



## ntapi::winsta::LOGONID_CURRENT

*Constant*: `i32`



## ntapi::winsta::MAX_BR_NAME

*Constant*: `usize`



## ntapi::winsta::MAX_COUNTER_EXTENSIONS

*Constant*: `u32`



## ntapi::winsta::MAX_THINWIRECACHE

*Constant*: `usize`



## ntapi::winsta::MODEMNAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 129]`



## ntapi::winsta::MODEMNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::NASICONFIG

*Struct*

**Fields:**
- `SpecificName: NASISPECIFICNAME`
- `UserName: NASIUSERNAME`
- `PassWord: NASIPASSWORD`
- `SessionName: NASISESIONNAME`
- `FileServer: NASIFILESERVER`
- `GlobalSession: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NASICONFIG`



## ntapi::winsta::NASIFILESERVER

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 48]`



## ntapi::winsta::NASIFILESERVER_LENGTH

*Constant*: `usize`



## ntapi::winsta::NASIPASSWORD

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 25]`



## ntapi::winsta::NASIPASSWORD_LENGTH

*Constant*: `usize`



## ntapi::winsta::NASISESIONNAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 17]`



## ntapi::winsta::NASISESSIONNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::NASISPECIFICNAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 15]`



## ntapi::winsta::NASISPECIFICNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::NASIUSERNAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 48]`



## ntapi::winsta::NASIUSERNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::NETWORKCONFIG

*Struct*

**Fields:**
- `LanAdapter: winapi::shared::ntdef::LONG`
- `NetworkName: DEVICENAME`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NETWORKCONFIG`



## ntapi::winsta::NonPagedPoolConstraint

*Constant*: `LOADFACTORTYPE`



## ntapi::winsta::OEMTDCONFIG

*Struct*

**Fields:**
- `Adapter: winapi::shared::ntdef::LONG`
- `DeviceName: DEVICENAME`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OEMTDCONFIG`



## ntapi::winsta::PASSWORD_LENGTH

*Constant*: `usize`



## ntapi::winsta::PASYNCCONFIG

*Type Alias*: `*mut ASYNCCONFIG`



## ntapi::winsta::PCACHE_STATISTICS

*Type Alias*: `*mut CACHE_STATISTICS`



## ntapi::winsta::PCDCONFIG

*Type Alias*: `*mut CDCONFIG`



## ntapi::winsta::PCLIENTDATANAME

*Type Alias*: `*mut winapi::shared::ntdef::CHAR`



## ntapi::winsta::PCONNECTCONFIG

*Type Alias*: `*mut CONNECTCONFIG`



## ntapi::winsta::PDCONFIG2

*Struct*

**Fields:**
- `PdName: PDNAME`
- `SdClass: SDCLASS`
- `PdDLL: DLLNAME`
- `PdFlag: winapi::shared::ntdef::ULONG`
- `OutBufLength: winapi::shared::ntdef::ULONG`
- `OutBufCount: winapi::shared::ntdef::ULONG`
- `OutBufDelay: winapi::shared::ntdef::ULONG`
- `InteractiveDelay: winapi::shared::ntdef::ULONG`
- `PortNumber: winapi::shared::ntdef::ULONG`
- `KeepAliveTimeout: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PDCONFIG2`



## ntapi::winsta::PDNAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 33]`



## ntapi::winsta::PDNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::PDPARAMS

*Struct*

**Fields:**
- `SdClass: SDCLASS`
- `u: PDPARAMS_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PDPARAMS`



## ntapi::winsta::PDPARAMS_u

*Union*

**Fields:**
- `Network: NETWORKCONFIG`
- `Async: ASYNCCONFIG`
- `Nasi: NASICONFIG`
- `OemTd: OEMTDCONFIG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PDPARAMS_u`



## ntapi::winsta::PFLOWCONTROLCONFIG

*Type Alias*: `*mut FLOWCONTROLCONFIG`



## ntapi::winsta::PNASICONFIG

*Type Alias*: `*mut NASICONFIG`



## ntapi::winsta::PNETWORKCONFIG

*Type Alias*: `*mut NETWORKCONFIG`



## ntapi::winsta::POEMTDCONFIG

*Type Alias*: `*mut OEMTDCONFIG`



## ntapi::winsta::PPDCONFIG2

*Type Alias*: `*mut PDCONFIG2`



## ntapi::winsta::PPDPARAMS

*Type Alias*: `*mut PDPARAMS`



## ntapi::winsta::PPROTOCOLCOUNTERS

*Type Alias*: `*mut PROTOCOLCOUNTERS`



## ntapi::winsta::PPROTOCOLSTATUS

*Type Alias*: `*mut PROTOCOLSTATUS`



## ntapi::winsta::PRESERVED_CACHE

*Type Alias*: `*mut RESERVED_CACHE`



## ntapi::winsta::PROTOCOLCOUNTERS

*Struct*

**Fields:**
- `WdBytes: winapi::shared::ntdef::ULONG`
- `WdFrames: winapi::shared::ntdef::ULONG`
- `WaitForOutBuf: winapi::shared::ntdef::ULONG`
- `Frames: winapi::shared::ntdef::ULONG`
- `Bytes: winapi::shared::ntdef::ULONG`
- `CompressedBytes: winapi::shared::ntdef::ULONG`
- `CompressFlushes: winapi::shared::ntdef::ULONG`
- `Errors: winapi::shared::ntdef::ULONG`
- `Timeouts: winapi::shared::ntdef::ULONG`
- `AsyncFramingError: winapi::shared::ntdef::ULONG`
- `AsyncOverrunError: winapi::shared::ntdef::ULONG`
- `AsyncOverflowError: winapi::shared::ntdef::ULONG`
- `AsyncParityError: winapi::shared::ntdef::ULONG`
- `TdErrors: winapi::shared::ntdef::ULONG`
- `ProtocolType: winapi::shared::ntdef::USHORT`
- `Length: winapi::shared::ntdef::USHORT`
- `Specific: PROTOCOLCOUNTERS_Specific`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROTOCOLCOUNTERS`



## ntapi::winsta::PROTOCOLCOUNTERS_Specific

*Union*

**Fields:**
- `TShareCounters: TSHARE_COUNTERS`
- `Reserved: [winapi::shared::ntdef::ULONG; 100]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROTOCOLCOUNTERS_Specific`



## ntapi::winsta::PROTOCOLSTATUS

*Struct*

**Fields:**
- `Output: PROTOCOLCOUNTERS`
- `Input: PROTOCOLCOUNTERS`
- `Cache: CACHE_STATISTICS`
- `AsyncSignal: winapi::shared::ntdef::ULONG`
- `AsyncSignalMask: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROTOCOLSTATUS`



## ntapi::winsta::PSESSIONIDW

*Type Alias*: `*mut SESSIONIDW`



## ntapi::winsta::PTHINWIRECACHE

*Type Alias*: `*mut THINWIRECACHE`



## ntapi::winsta::PTSHARE_CACHE

*Type Alias*: `*mut TSHARE_CACHE`



## ntapi::winsta::PTSHARE_COUNTERS

*Type Alias*: `*mut TSHARE_COUNTERS`



## ntapi::winsta::PTS_ALL_PROCESSES_INFO

*Type Alias*: `*mut TS_ALL_PROCESSES_INFO`



## ntapi::winsta::PTS_COUNTER

*Type Alias*: `*mut TS_COUNTER`



## ntapi::winsta::PTS_COUNTER_HEADER

*Type Alias*: `*mut TS_COUNTER_HEADER`



## ntapi::winsta::PTS_PROCESS_INFORMATION_NT4

*Type Alias*: `*mut TS_PROCESS_INFORMATION_NT4`



## ntapi::winsta::PTS_SYS_PROCESS_INFORMATION

*Type Alias*: `*mut TS_SYS_PROCESS_INFORMATION`



## ntapi::winsta::PTS_TIME_ZONE_INFORMATION

*Type Alias*: `*mut crate::ntrtl::RTL_TIME_ZONE_INFORMATION`



## ntapi::winsta::PUSERCONFIG

*Type Alias*: `*mut USERCONFIG`



## ntapi::winsta::PVARDATA_WIRE

*Type Alias*: `*mut VARDATA_WIRE`



## ntapi::winsta::PWDCONFIG

*Type Alias*: `*mut WDCONFIG`



## ntapi::winsta::PWINSTACONFIGWIRE

*Type Alias*: `*mut WINSTACONFIGWIRE`



## ntapi::winsta::PWINSTATIONCLIENT

*Type Alias*: `*mut WINSTATIONCLIENT`



## ntapi::winsta::PWINSTATIONCLIENTDATA

*Type Alias*: `*mut WINSTATIONCLIENTDATA`



## ntapi::winsta::PWINSTATIONCREATE

*Type Alias*: `*mut WINSTATIONCREATE`



## ntapi::winsta::PWINSTATIONINFORMATION

*Type Alias*: `*mut WINSTATIONINFORMATION`



## ntapi::winsta::PWINSTATIONINFORMATIONEX

*Type Alias*: `*mut WINSTATIONINFORMATIONEX`



## ntapi::winsta::PWINSTATIONINFORMATIONEX_LEVEL

*Type Alias*: `*mut WINSTATIONINFORMATIONEX_LEVEL`



## ntapi::winsta::PWINSTATIONINFORMATIONEX_LEVEL1

*Type Alias*: `*mut WINSTATIONINFORMATIONEX_LEVEL1`



## ntapi::winsta::PWINSTATIONINFORMATIONEX_LEVEL2

*Type Alias*: `*mut WINSTATIONINFORMATIONEX_LEVEL2`



## ntapi::winsta::PWINSTATIONLOADINDICATORDATA

*Type Alias*: `*mut WINSTATIONLOADINDICATORDATA`



## ntapi::winsta::PWINSTATIONPRODID

*Type Alias*: `*mut WINSTATIONPRODID`



## ntapi::winsta::PWINSTATIONREMOTEADDRESS

*Type Alias*: `*mut WINSTATIONREMOTEADDRESS`



## ntapi::winsta::PWINSTATIONSHADOW

*Type Alias*: `*mut WINSTATIONSHADOW`



## ntapi::winsta::PWINSTATIONUSERTOKEN

*Type Alias*: `*mut WINSTATIONUSERTOKEN`



## ntapi::winsta::PWINSTATIONVIDEODATA

*Type Alias*: `*mut WINSTATIONVIDEODATA`



## ntapi::winsta::PagedPoolConstraint

*Constant*: `LOADFACTORTYPE`



## ntapi::winsta::RECEIVEFLOWCONTROLCLASS

*Type Alias*: `u32`



## ntapi::winsta::RESERVED_CACHE

*Struct*

**Fields:**
- `ThinWireCache: [THINWIRECACHE; 4]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RESERVED_CACHE`



## ntapi::winsta::ReceiveFlowControl_DTR

*Constant*: `RECEIVEFLOWCONTROLCLASS`



## ntapi::winsta::ReceiveFlowControl_None

*Constant*: `RECEIVEFLOWCONTROLCLASS`



## ntapi::winsta::ReceiveFlowControl_RTS

*Constant*: `RECEIVEFLOWCONTROLCLASS`



## ntapi::winsta::SDCLASS

*Type Alias*: `u32`



## ntapi::winsta::SERVERNAME_CURRENT

*Constant*: `winapi::shared::ntdef::PWSTR`



## ntapi::winsta::SESSIONIDW

*Struct*

**Fields:**
- `u: SESSIONIDW_u`
- `WinStationName: WINSTATIONNAME`
- `State: WINSTATIONSTATECLASS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SESSIONIDW`



## ntapi::winsta::SESSIONIDW_u

*Union*

**Fields:**
- `SessionId: winapi::shared::ntdef::ULONG`
- `LogonId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SESSIONIDW_u`



## ntapi::winsta::SHADOWCLASS

*Type Alias*: `u32`



## ntapi::winsta::SHADOWSTATECLASS

*Type Alias*: `u32`



## ntapi::winsta::SIZEOF_TS4_SYSTEM_PROCESS_INFORMATION

*Constant*: `u32`



## ntapi::winsta::SIZEOF_TS4_SYSTEM_THREAD_INFORMATION

*Constant*: `u32`



## ntapi::winsta::STACK_ADDRESS_LENGTH

*Constant*: `usize`



## ntapi::winsta::SdAsync

*Constant*: `SDCLASS`



## ntapi::winsta::SdConsole

*Constant*: `SDCLASS`



## ntapi::winsta::SdNetwork

*Constant*: `SDCLASS`



## ntapi::winsta::SdNone

*Constant*: `SDCLASS`



## ntapi::winsta::SdOemTransport

*Constant*: `SDCLASS`



## ntapi::winsta::Shadow_Disable

*Constant*: `SHADOWCLASS`



## ntapi::winsta::Shadow_EnableInputNoNotify

*Constant*: `SHADOWCLASS`



## ntapi::winsta::Shadow_EnableInputNotify

*Constant*: `SHADOWCLASS`



## ntapi::winsta::Shadow_EnableNoInputNoNotify

*Constant*: `SHADOWCLASS`



## ntapi::winsta::Shadow_EnableNoInputNotify

*Constant*: `SHADOWCLASS`



## ntapi::winsta::State_Active

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_ConnectQuery

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_Connected

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_Disconnected

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_Down

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_Idle

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_Init

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_Listen

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_NoShadow

*Constant*: `SHADOWSTATECLASS`



## ntapi::winsta::State_Reset

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_Shadow

*Constant*: `WINSTATIONSTATECLASS`



## ntapi::winsta::State_Shadowed

*Constant*: `SHADOWSTATECLASS`



## ntapi::winsta::State_Shadowing

*Constant*: `SHADOWSTATECLASS`



## ntapi::winsta::SystemPtesConstraint

*Constant*: `LOADFACTORTYPE`



## ntapi::winsta::TERMSRV_CURRENT_ACTIVE_SESSIONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_CURRENT_DISC_SESSIONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_CURRENT_LOGGEDON_SESSIONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_CURRENT_TERMINATING_SESSIONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_DISC_SESSIONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_PENDING_SESSIONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_RECON_SESSIONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_SUCC_LOCAL_LOGONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_SUCC_REMOTE_LOGONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_SUCC_SESSION0_LOGONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_SUCC_TOTAL_LOGONS

*Constant*: `u32`



## ntapi::winsta::TERMSRV_TOTAL_SESSIONS

*Constant*: `u32`



## ntapi::winsta::THINWIRECACHE

*Struct*

**Fields:**
- `CacheReads: winapi::shared::ntdef::ULONG`
- `CacheHits: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> THINWIRECACHE`



## ntapi::winsta::TRANSMITFLOWCONTROLCLASS

*Type Alias*: `u32`



## ntapi::winsta::TSHARE_CACHE

*Struct*

**Fields:**
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TSHARE_CACHE`



## ntapi::winsta::TSHARE_COUNTERS

*Struct*

**Fields:**
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TSHARE_COUNTERS`



## ntapi::winsta::TS_ALL_PROCESSES_INFO

*Struct*

**Fields:**
- `pTsProcessInfo: PTS_SYS_PROCESS_INFORMATION`
- `SizeOfSid: winapi::shared::ntdef::ULONG`
- `pSid: winapi::um::winnt::PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TS_ALL_PROCESSES_INFO`



## ntapi::winsta::TS_COUNTER

*Struct*

**Fields:**
- `CounterHead: TS_COUNTER_HEADER`
- `dwValue: winapi::shared::minwindef::DWORD`
- `StartTime: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TS_COUNTER`



## ntapi::winsta::TS_COUNTER_HEADER

*Struct*

**Fields:**
- `dwCounterID: winapi::shared::minwindef::DWORD`
- `bResult: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TS_COUNTER_HEADER`



## ntapi::winsta::TS_PROCESS_INFORMATION_NT4

*Struct*

**Fields:**
- `MagicNumber: winapi::shared::ntdef::ULONG`
- `LogonId: winapi::shared::ntdef::ULONG`
- `ProcessSid: winapi::shared::ntdef::PVOID`
- `Pad: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TS_PROCESS_INFORMATION_NT4`



## ntapi::winsta::TS_PROCESS_INFO_MAGIC_NT4

*Constant*: `u32`



## ntapi::winsta::TS_SYS_PROCESS_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `NumberOfThreads: winapi::shared::ntdef::ULONG`
- `SpareLi1: winapi::shared::ntdef::LARGE_INTEGER`
- `SpareLi2: winapi::shared::ntdef::LARGE_INTEGER`
- `SpareLi3: winapi::shared::ntdef::LARGE_INTEGER`
- `CreateTime: winapi::shared::ntdef::LARGE_INTEGER`
- `UserTime: winapi::shared::ntdef::LARGE_INTEGER`
- `KernelTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ImageName: winapi::shared::ntdef::UNICODE_STRING`
- `BasePriority: winapi::shared::ntdef::LONG`
- `UniqueProcessId: winapi::shared::ntdef::ULONG`
- `InheritedFromUniqueProcessId: winapi::shared::ntdef::ULONG`
- `HandleCount: winapi::shared::ntdef::ULONG`
- `SessionId: winapi::shared::ntdef::ULONG`
- `SpareUl3: winapi::shared::ntdef::ULONG`
- `PeakVirtualSize: winapi::shared::basetsd::SIZE_T`
- `VirtualSize: winapi::shared::basetsd::SIZE_T`
- `PageFaultCount: winapi::shared::ntdef::ULONG`
- `PeakWorkingSetSize: winapi::shared::ntdef::ULONG`
- `WorkingSetSize: winapi::shared::ntdef::ULONG`
- `QuotaPeakPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `QuotaPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `QuotaPeakNonPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `QuotaNonPagedPoolUsage: winapi::shared::basetsd::SIZE_T`
- `PagefileUsage: winapi::shared::basetsd::SIZE_T`
- `PeakPagefileUsage: winapi::shared::basetsd::SIZE_T`
- `PrivatePageCount: winapi::shared::basetsd::SIZE_T`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TS_SYS_PROCESS_INFORMATION`



## ntapi::winsta::TS_TIME_ZONE_INFORMATION

*Type Alias*: `crate::ntrtl::RTL_TIME_ZONE_INFORMATION`



## ntapi::winsta::TransmitFlowControl_CTS

*Constant*: `TRANSMITFLOWCONTROLCLASS`



## ntapi::winsta::TransmitFlowControl_DSR

*Constant*: `TRANSMITFLOWCONTROLCLASS`



## ntapi::winsta::TransmitFlowControl_None

*Constant*: `TRANSMITFLOWCONTROLCLASS`



## ntapi::winsta::USERCONFIG

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONG`
- `Bitfields2: winapi::shared::ntdef::ULONG`
- `UserName: [winapi::shared::ntdef::WCHAR; 21]`
- `Domain: [winapi::shared::ntdef::WCHAR; 18]`
- `Password: [winapi::shared::ntdef::WCHAR; 15]`
- `WorkDirectory: [winapi::shared::ntdef::WCHAR; 257]`
- `InitialProgram: [winapi::shared::ntdef::WCHAR; 257]`
- `CallbackNumber: [winapi::shared::ntdef::WCHAR; 51]`
- `Callback: CALLBACKCLASS`
- `Shadow: SHADOWCLASS`
- `MaxConnectionTime: winapi::shared::ntdef::ULONG`
- `MaxDisconnectionTime: winapi::shared::ntdef::ULONG`
- `MaxIdleTime: winapi::shared::ntdef::ULONG`
- `KeyboardLayout: winapi::shared::ntdef::ULONG`
- `MinEncryptionLevel: winapi::shared::minwindef::BYTE`
- `NWLogonServer: [winapi::shared::ntdef::WCHAR; 48]`
- `PublishedName: [winapi::shared::ntdef::WCHAR; 65]`
- `WFProfilePath: [winapi::shared::ntdef::WCHAR; 257]`
- `WFHomeDir: [winapi::shared::ntdef::WCHAR; 257]`
- `WFHomeDirDrive: [winapi::shared::ntdef::WCHAR; 4]`

**Methods:**

- `fn fDisableLPT(self: &Self) -> ULONG`
- `fn set_fDisableLPT(self: & mut Self, val: ULONG)`
- `fn fDisableClip(self: &Self) -> ULONG`
- `fn set_fDisableClip(self: & mut Self, val: ULONG)`
- `fn fDisableExe(self: &Self) -> ULONG`
- `fn set_fDisableExe(self: & mut Self, val: ULONG)`
- `fn fDisableCam(self: &Self) -> ULONG`
- `fn set_fDisableCam(self: & mut Self, val: ULONG)`
- `fn fDisableAutoReconnect(self: &Self) -> ULONG`
- `fn set_fDisableAutoReconnect(self: & mut Self, val: ULONG)`
- `fn ColorDepth(self: &Self) -> ULONG`
- `fn set_ColorDepth(self: & mut Self, val: ULONG)`
- `fn fInheritColorDepth(self: &Self) -> ULONG`
- `fn set_fInheritColorDepth(self: & mut Self, val: ULONG)`
- `fn fErrorInvalidProfile(self: &Self) -> ULONG`
- `fn set_fErrorInvalidProfile(self: & mut Self, val: ULONG)`
- `fn fPasswordIsScPin(self: &Self) -> ULONG`
- `fn set_fPasswordIsScPin(self: & mut Self, val: ULONG)`
- `fn fDisablePNPRedir(self: &Self) -> ULONG`
- `fn set_fDisablePNPRedir(self: & mut Self, val: ULONG)`
- `fn fInheritAutoLogon(self: &Self) -> ULONG`
- `fn set_fInheritAutoLogon(self: & mut Self, val: ULONG)`
- `fn fInheritResetBroken(self: &Self) -> ULONG`
- `fn set_fInheritResetBroken(self: & mut Self, val: ULONG)`
- `fn fInheritReconnectSame(self: &Self) -> ULONG`
- `fn set_fInheritReconnectSame(self: & mut Self, val: ULONG)`
- `fn fInheritInitialProgram(self: &Self) -> ULONG`
- `fn set_fInheritInitialProgram(self: & mut Self, val: ULONG)`
- `fn fInheritCallback(self: &Self) -> ULONG`
- `fn set_fInheritCallback(self: & mut Self, val: ULONG)`
- `fn fInheritCallbackNumber(self: &Self) -> ULONG`
- `fn set_fInheritCallbackNumber(self: & mut Self, val: ULONG)`
- `fn fInheritShadow(self: &Self) -> ULONG`
- `fn set_fInheritShadow(self: & mut Self, val: ULONG)`
- `fn fInheritMaxSessionTime(self: &Self) -> ULONG`
- `fn set_fInheritMaxSessionTime(self: & mut Self, val: ULONG)`
- `fn fInheritMaxDisconnectionTime(self: &Self) -> ULONG`
- `fn set_fInheritMaxDisconnectionTime(self: & mut Self, val: ULONG)`
- `fn fInheritMaxIdleTime(self: &Self) -> ULONG`
- `fn set_fInheritMaxIdleTime(self: & mut Self, val: ULONG)`
- `fn fInheritAutoClient(self: &Self) -> ULONG`
- `fn set_fInheritAutoClient(self: & mut Self, val: ULONG)`
- `fn fInheritSecurity(self: &Self) -> ULONG`
- `fn set_fInheritSecurity(self: & mut Self, val: ULONG)`
- `fn fPromptForPassword(self: &Self) -> ULONG`
- `fn set_fPromptForPassword(self: & mut Self, val: ULONG)`
- `fn fResetBroken(self: &Self) -> ULONG`
- `fn set_fResetBroken(self: & mut Self, val: ULONG)`
- `fn fReconnectSame(self: &Self) -> ULONG`
- `fn set_fReconnectSame(self: & mut Self, val: ULONG)`
- `fn fLogonDisabled(self: &Self) -> ULONG`
- `fn set_fLogonDisabled(self: & mut Self, val: ULONG)`
- `fn fWallPaperDisabled(self: &Self) -> ULONG`
- `fn set_fWallPaperDisabled(self: & mut Self, val: ULONG)`
- `fn fAutoClientDrives(self: &Self) -> ULONG`
- `fn set_fAutoClientDrives(self: & mut Self, val: ULONG)`
- `fn fAutoClientLpts(self: &Self) -> ULONG`
- `fn set_fAutoClientLpts(self: & mut Self, val: ULONG)`
- `fn fForceClientLptDef(self: &Self) -> ULONG`
- `fn set_fForceClientLptDef(self: & mut Self, val: ULONG)`
- `fn fRequireEncryption(self: &Self) -> ULONG`
- `fn set_fRequireEncryption(self: & mut Self, val: ULONG)`
- `fn fDisableEncryption(self: &Self) -> ULONG`
- `fn set_fDisableEncryption(self: & mut Self, val: ULONG)`
- `fn fUnused1(self: &Self) -> ULONG`
- `fn set_fUnused1(self: & mut Self, val: ULONG)`
- `fn fHomeDirectoryMapRoot(self: &Self) -> ULONG`
- `fn set_fHomeDirectoryMapRoot(self: & mut Self, val: ULONG)`
- `fn fUseDefaultGina(self: &Self) -> ULONG`
- `fn set_fUseDefaultGina(self: & mut Self, val: ULONG)`
- `fn fCursorBlinkDisabled(self: &Self) -> ULONG`
- `fn set_fCursorBlinkDisabled(self: & mut Self, val: ULONG)`
- `fn fPublishedApp(self: &Self) -> ULONG`
- `fn set_fPublishedApp(self: & mut Self, val: ULONG)`
- `fn fHideTitleBar(self: &Self) -> ULONG`
- `fn set_fHideTitleBar(self: & mut Self, val: ULONG)`
- `fn fMaximize(self: &Self) -> ULONG`
- `fn set_fMaximize(self: & mut Self, val: ULONG)`
- `fn fDisableCpm(self: &Self) -> ULONG`
- `fn set_fDisableCpm(self: & mut Self, val: ULONG)`
- `fn fDisableCdm(self: &Self) -> ULONG`
- `fn set_fDisableCdm(self: & mut Self, val: ULONG)`
- `fn fDisableCcm(self: &Self) -> ULONG`
- `fn set_fDisableCcm(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USERCONFIG`



## ntapi::winsta::USERNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::VARDATA_WIRE

*Struct*

**Fields:**
- `Size: winapi::shared::ntdef::USHORT`
- `Offset: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> VARDATA_WIRE`



## ntapi::winsta::WDCONFIG

*Struct*

**Fields:**
- `WdName: WDNAME`
- `WdDLL: DLLNAME`
- `WsxDLL: DLLNAME`
- `WdFlag: winapi::shared::ntdef::ULONG`
- `WdInputBufferLength: winapi::shared::ntdef::ULONG`
- `CfgDLL: DLLNAME`
- `WdPrefix: WDPREFIX`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WDCONFIG`



## ntapi::winsta::WDNAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 33]`



## ntapi::winsta::WDNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::WDPREFIX

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 13]`



## ntapi::winsta::WDPREFIX_LENGTH

*Constant*: `usize`



## ntapi::winsta::WEVENT_ALL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_CONNECT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_CREATE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_DELETE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_DISCONNECT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_FLUSH

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_LICENSE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_LOGOFF

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_LOGON

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_NONE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_RENAME

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WEVENT_STATECHANGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WINSTACONFIGWIRE

*Struct*

**Fields:**
- `Comment: [winapi::shared::ntdef::WCHAR; 61]`
- `OEMId: [winapi::shared::ntdef::CHAR; 4]`
- `UserConfig: VARDATA_WIRE`
- `NewFields: VARDATA_WIRE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTACONFIGWIRE`



## ntapi::winsta::WINSTATIONCLIENT

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONG`
- `ClientName: [winapi::shared::ntdef::WCHAR; 21]`
- `Domain: [winapi::shared::ntdef::WCHAR; 18]`
- `UserName: [winapi::shared::ntdef::WCHAR; 21]`
- `Password: [winapi::shared::ntdef::WCHAR; 15]`
- `WorkDirectory: [winapi::shared::ntdef::WCHAR; 257]`
- `InitialProgram: [winapi::shared::ntdef::WCHAR; 257]`
- `SerialNumber: winapi::shared::ntdef::ULONG`
- `EncryptionLevel: winapi::shared::minwindef::BYTE`
- `ClientAddressFamily: winapi::shared::ntdef::ULONG`
- `ClientAddress: [winapi::shared::ntdef::WCHAR; 31]`
- `HRes: winapi::shared::ntdef::USHORT`
- `VRes: winapi::shared::ntdef::USHORT`
- `ColorDepth: winapi::shared::ntdef::USHORT`
- `ProtocolType: winapi::shared::ntdef::USHORT`
- `KeyboardLayout: winapi::shared::ntdef::ULONG`
- `KeyboardType: winapi::shared::ntdef::ULONG`
- `KeyboardSubType: winapi::shared::ntdef::ULONG`
- `KeyboardFunctionKey: winapi::shared::ntdef::ULONG`
- `ImeFileName: [winapi::shared::ntdef::WCHAR; 33]`
- `ClientDirectory: [winapi::shared::ntdef::WCHAR; 257]`
- `ClientLicense: [winapi::shared::ntdef::WCHAR; 33]`
- `ClientModem: [winapi::shared::ntdef::WCHAR; 41]`
- `ClientBuildNumber: winapi::shared::ntdef::ULONG`
- `ClientHardwareId: winapi::shared::ntdef::ULONG`
- `ClientProductId: winapi::shared::ntdef::USHORT`
- `OutBufCountHost: winapi::shared::ntdef::USHORT`
- `OutBufCountClient: winapi::shared::ntdef::USHORT`
- `OutBufLength: winapi::shared::ntdef::USHORT`
- `AudioDriverName: [winapi::shared::ntdef::WCHAR; 9]`
- `ClientTimeZone: TS_TIME_ZONE_INFORMATION`
- `ClientSessionId: winapi::shared::ntdef::ULONG`
- `ClientDigProductId: [winapi::shared::ntdef::WCHAR; 32]`
- `PerformanceFlags: winapi::shared::ntdef::ULONG`
- `ActiveInputLocale: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn fTextOnly(self: &Self) -> ULONG`
- `fn set_fTextOnly(self: & mut Self, val: ULONG)`
- `fn fDisableCtrlAltDel(self: &Self) -> ULONG`
- `fn set_fDisableCtrlAltDel(self: & mut Self, val: ULONG)`
- `fn fMouse(self: &Self) -> ULONG`
- `fn set_fMouse(self: & mut Self, val: ULONG)`
- `fn fDoubleClickDetect(self: &Self) -> ULONG`
- `fn set_fDoubleClickDetect(self: & mut Self, val: ULONG)`
- `fn fINetClient(self: &Self) -> ULONG`
- `fn set_fINetClient(self: & mut Self, val: ULONG)`
- `fn fPromptForPassword(self: &Self) -> ULONG`
- `fn set_fPromptForPassword(self: & mut Self, val: ULONG)`
- `fn fMaximizeShell(self: &Self) -> ULONG`
- `fn set_fMaximizeShell(self: & mut Self, val: ULONG)`
- `fn fEnableWindowsKey(self: &Self) -> ULONG`
- `fn set_fEnableWindowsKey(self: & mut Self, val: ULONG)`
- `fn fRemoteConsoleAudio(self: &Self) -> ULONG`
- `fn set_fRemoteConsoleAudio(self: & mut Self, val: ULONG)`
- `fn fPasswordIsScPin(self: &Self) -> ULONG`
- `fn set_fPasswordIsScPin(self: & mut Self, val: ULONG)`
- `fn fNoAudioPlayback(self: &Self) -> ULONG`
- `fn set_fNoAudioPlayback(self: & mut Self, val: ULONG)`
- `fn fUsingSavedCreds(self: &Self) -> ULONG`
- `fn set_fUsingSavedCreds(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONCLIENT`



## ntapi::winsta::WINSTATIONCLIENTDATA

*Struct*

**Fields:**
- `DataName: CLIENTDATANAME`
- `fUnicodeData: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONCLIENTDATA`



## ntapi::winsta::WINSTATIONCREATE

*Struct*

**Fields:**
- `Bitfields: winapi::shared::ntdef::ULONG`
- `MaxInstanceCount: winapi::shared::ntdef::ULONG`

**Methods:**

- `fn fEnableWinStation(self: &Self) -> ULONG`
- `fn set_fEnableWinStation(self: & mut Self, val: ULONG)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONCREATE`



## ntapi::winsta::WINSTATIONINFOCLASS

*Type Alias*: `u32`



## ntapi::winsta::WINSTATIONINFORMATION

*Struct*

**Fields:**
- `ConnectState: WINSTATIONSTATECLASS`
- `WinStationName: WINSTATIONNAME`
- `LogonId: winapi::shared::ntdef::ULONG`
- `ConnectTime: winapi::shared::ntdef::LARGE_INTEGER`
- `DisconnectTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastInputTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LogonTime: winapi::shared::ntdef::LARGE_INTEGER`
- `Status: PROTOCOLSTATUS`
- `Domain: [winapi::shared::ntdef::WCHAR; 18]`
- `UserName: [winapi::shared::ntdef::WCHAR; 21]`
- `CurrentTime: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONINFORMATION`



## ntapi::winsta::WINSTATIONINFORMATIONEX

*Struct*

**Fields:**
- `Level: winapi::shared::ntdef::ULONG`
- `Data: WINSTATIONINFORMATIONEX_LEVEL`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONINFORMATIONEX`



## ntapi::winsta::WINSTATIONINFORMATIONEX_LEVEL

*Union*

**Fields:**
- `WinStationInfoExLevel1: WINSTATIONINFORMATIONEX_LEVEL1`
- `WinStationInfoExLevel2: WINSTATIONINFORMATIONEX_LEVEL2`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONINFORMATIONEX_LEVEL`



## ntapi::winsta::WINSTATIONINFORMATIONEX_LEVEL1

*Struct*

**Fields:**
- `SessionId: winapi::shared::ntdef::ULONG`
- `SessionState: WINSTATIONSTATECLASS`
- `SessionFlags: winapi::shared::ntdef::LONG`
- `WinStationName: WINSTATIONNAME`
- `UserName: [winapi::shared::ntdef::WCHAR; 21]`
- `DomainName: [winapi::shared::ntdef::WCHAR; 18]`
- `LogonTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ConnectTime: winapi::shared::ntdef::LARGE_INTEGER`
- `DisconnectTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastInputTime: winapi::shared::ntdef::LARGE_INTEGER`
- `CurrentTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ProtocolStatus: PROTOCOLSTATUS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONINFORMATIONEX_LEVEL1`



## ntapi::winsta::WINSTATIONINFORMATIONEX_LEVEL2

*Struct*

**Fields:**
- `SessionId: winapi::shared::ntdef::ULONG`
- `SessionState: WINSTATIONSTATECLASS`
- `SessionFlags: winapi::shared::ntdef::LONG`
- `WinStationName: WINSTATIONNAME`
- `SamCompatibleUserName: [winapi::shared::ntdef::WCHAR; 21]`
- `SamCompatibleDomainName: [winapi::shared::ntdef::WCHAR; 18]`
- `LogonTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ConnectTime: winapi::shared::ntdef::LARGE_INTEGER`
- `DisconnectTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastInputTime: winapi::shared::ntdef::LARGE_INTEGER`
- `CurrentTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ProtocolStatus: PROTOCOLSTATUS`
- `UserName: [winapi::shared::ntdef::WCHAR; 257]`
- `DomainName: [winapi::shared::ntdef::WCHAR; 256]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONINFORMATIONEX_LEVEL2`



## ntapi::winsta::WINSTATIONLOADINDICATORDATA

*Struct*

**Fields:**
- `RemainingSessionCapacity: winapi::shared::ntdef::ULONG`
- `LoadFactor: LOADFACTORTYPE`
- `TotalSessions: winapi::shared::ntdef::ULONG`
- `DisconnectedSessions: winapi::shared::ntdef::ULONG`
- `IdleCPU: winapi::shared::ntdef::LARGE_INTEGER`
- `TotalCPU: winapi::shared::ntdef::LARGE_INTEGER`
- `RawSessionCapacity: winapi::shared::ntdef::ULONG`
- `reserved: [winapi::shared::ntdef::ULONG; 9]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONLOADINDICATORDATA`



## ntapi::winsta::WINSTATIONNAME

*Type Alias*: `[winapi::shared::ntdef::WCHAR; 33]`



## ntapi::winsta::WINSTATIONNAME_LENGTH

*Constant*: `usize`



## ntapi::winsta::WINSTATIONPRODID

*Struct*

**Fields:**
- `DigProductId: [winapi::shared::ntdef::WCHAR; 32]`
- `ClientDigProductId: [winapi::shared::ntdef::WCHAR; 32]`
- `OuterMostDigProductId: [winapi::shared::ntdef::WCHAR; 32]`
- `CurrentSessionId: winapi::shared::ntdef::ULONG`
- `ClientSessionId: winapi::shared::ntdef::ULONG`
- `OuterMostSessionId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONPRODID`



## ntapi::winsta::WINSTATIONREMOTEADDRESS

*Struct*

**Fields:**
- `sin_family: winapi::shared::ntdef::USHORT`
- `u: WINSTATIONREMOTEADDRESS_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONREMOTEADDRESS`



## ntapi::winsta::WINSTATIONREMOTEADDRESS_u

*Union*

**Fields:**
- `ipv4: WINSTATIONREMOTEADDRESS_u_ipv4`
- `ipv6: WINSTATIONREMOTEADDRESS_u_ipv6`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONREMOTEADDRESS_u`



## ntapi::winsta::WINSTATIONREMOTEADDRESS_u_ipv4

*Struct*

**Fields:**
- `sin_port: winapi::shared::ntdef::USHORT`
- `sin_addr: winapi::shared::ntdef::ULONG`
- `sin_zero: [winapi::shared::ntdef::UCHAR; 8]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONREMOTEADDRESS_u_ipv4`



## ntapi::winsta::WINSTATIONREMOTEADDRESS_u_ipv6

*Struct*

**Fields:**
- `sin6_port: winapi::shared::ntdef::USHORT`
- `sin6_flowinfo: winapi::shared::ntdef::ULONG`
- `sin6_addr: [winapi::shared::ntdef::USHORT; 8]`
- `sin6_scope_id: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONREMOTEADDRESS_u_ipv6`



## ntapi::winsta::WINSTATIONSHADOW

*Struct*

**Fields:**
- `ShadowState: SHADOWSTATECLASS`
- `ShadowClass: SHADOWCLASS`
- `SessionId: winapi::shared::ntdef::ULONG`
- `ProtocolType: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONSHADOW`



## ntapi::winsta::WINSTATIONSTATECLASS

*Type Alias*: `u32`



## ntapi::winsta::WINSTATIONUSERTOKEN

*Struct*

**Fields:**
- `ProcessId: winapi::shared::ntdef::HANDLE`
- `ThreadId: winapi::shared::ntdef::HANDLE`
- `UserToken: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONUSERTOKEN`



## ntapi::winsta::WINSTATIONVIDEODATA

*Struct*

**Fields:**
- `HResolution: winapi::shared::ntdef::USHORT`
- `VResolution: winapi::shared::ntdef::USHORT`
- `fColorDepth: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WINSTATIONVIDEODATA`



## ntapi::winsta::WINSTATION_ALL_ACCESS

*Constant*: `u32`



## ntapi::winsta::WINSTATION_CONNECT

*Constant*: `u32`



## ntapi::winsta::WINSTATION_CURRENT_GUEST_ACCESS

*Constant*: `u32`



## ntapi::winsta::WINSTATION_CURRENT_USER_ACCESS

*Constant*: `u32`



## ntapi::winsta::WINSTATION_DISCONNECT

*Constant*: `u32`



## ntapi::winsta::WINSTATION_GUEST_ACCESS

*Constant*: `u32`



## ntapi::winsta::WINSTATION_LOGOFF

*Constant*: `u32`



## ntapi::winsta::WINSTATION_LOGON

*Constant*: `u32`



## ntapi::winsta::WINSTATION_MSG

*Constant*: `u32`



## ntapi::winsta::WINSTATION_QUERY

*Constant*: `u32`



## ntapi::winsta::WINSTATION_RESET

*Constant*: `u32`



## ntapi::winsta::WINSTATION_SET

*Constant*: `u32`



## ntapi::winsta::WINSTATION_SHADOW

*Constant*: `u32`



## ntapi::winsta::WINSTATION_USER_ACCESS

*Constant*: `u32`



## ntapi::winsta::WINSTATION_VIRTUAL

*Constant*: `u32`



## ntapi::winsta::WNOTIFY_ALL_SESSIONS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WSD_LOGOFF

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WSD_POWEROFF

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WSD_REBOOT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WSD_SHUTDOWN

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::winsta::WinStationBeep

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationCd

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationClient

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationClientData

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationCloseServer

*Function*

```rust
fn WinStationCloseServer(ServerHandle: HANDLE) -> BOOLEAN
```



## ntapi::winsta::WinStationConfiguration

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationConnectW

*Function*

```rust
fn WinStationConnectW(ServerHandle: HANDLE, SessionId: ULONG, TargetSessionId: ULONG, pPassword: PWSTR, bWait: BOOLEAN) -> BOOLEAN
```



## ntapi::winsta::WinStationCreateData

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationDigProductId

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationDisallowAutoReconnect

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationDisconnect

*Function*

```rust
fn WinStationDisconnect(ServerHandle: HANDLE, SessionId: ULONG, bWait: BOOLEAN) -> BOOLEAN
```



## ntapi::winsta::WinStationEffectsPolicy

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationEncryptionOff

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationEncryptionPerm

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationEnumerateProcesses

*Function*

```rust
fn WinStationEnumerateProcesses(ServerHandle: HANDLE, Processes: *mut PVOID) -> BOOLEAN
```



## ntapi::winsta::WinStationEnumerateW

*Function*

```rust
fn WinStationEnumerateW(ServerHandle: HANDLE, SessionIds: *mut PSESSIONIDW, Count: PULONG) -> BOOLEAN
```



## ntapi::winsta::WinStationExecSrvSystemPipe

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationFreeGAPMemory

*Function*

```rust
fn WinStationFreeGAPMemory(Level: ULONG, Processes: PTS_ALL_PROCESSES_INFO, NumberOfProcesses: ULONG) -> BOOLEAN
```



## ntapi::winsta::WinStationFreeMemory

*Function*

```rust
fn WinStationFreeMemory(Buffer: PVOID) -> BOOLEAN
```



## ntapi::winsta::WinStationGetAllProcesses

*Function*

```rust
fn WinStationGetAllProcesses(ServerHandle: HANDLE, Level: ULONG, NumberOfProcesses: PULONG, Processes: *mut PTS_ALL_PROCESSES_INFO) -> BOOLEAN
```



## ntapi::winsta::WinStationGetProcessSid

*Function*

```rust
fn WinStationGetProcessSid(ServerHandle: HANDLE, ProcessId: ULONG, ProcessStartTime: FILETIME, pProcessUserSid: PVOID, dwSidSize: PULONG) -> BOOLEAN
```



## ntapi::winsta::WinStationGetTermSrvCountersValue

*Function*

```rust
fn WinStationGetTermSrvCountersValue(ServerHandle: HANDLE, Count: ULONG, Counters: PTS_COUNTER) -> BOOLEAN
```



## ntapi::winsta::WinStationIdleTime

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationInformation

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationInformationEx

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationInitialProgram

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationIsAdminLoggedOn

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationLastReconnectType

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationLoadBalanceSessionTarget

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationLoadIndicator

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationLockedState

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationModules

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationMprNotifyInfo

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationNameFromLogonIdW

*Function*

```rust
fn WinStationNameFromLogonIdW(ServerHandle: HANDLE, SessionId: ULONG, pWinStationName: PWSTR) -> BOOLEAN
```



## ntapi::winsta::WinStationNtSecurity

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationOpenServerW

*Function*

```rust
fn WinStationOpenServerW(ServerName: PWSTR) -> HANDLE
```



## ntapi::winsta::WinStationPd

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationPdParams

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationPrinter

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationQueryInformationW

*Function*

```rust
fn WinStationQueryInformationW(ServerHandle: HANDLE, SessionId: ULONG, WinStationInformationClass: WINSTATIONINFOCLASS, pWinStationInformation: PVOID, WinStationInformationLength: ULONG, pReturnLength: PULONG) -> BOOLEAN
```



## ntapi::winsta::WinStationReconnectedFromId

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationRegisterConsoleNotification

*Function*

```rust
fn WinStationRegisterConsoleNotification(ServerHandle: HANDLE, WindowHandle: HWND, Flags: ULONG) -> BOOLEAN
```



## ntapi::winsta::WinStationRemoteAddress

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationReset

*Function*

```rust
fn WinStationReset(ServerHandle: HANDLE, SessionId: ULONG, bWait: BOOLEAN) -> BOOLEAN
```



## ntapi::winsta::WinStationRevertFromServicesSession

*Function*

```rust
fn WinStationRevertFromServicesSession() -> BOOLEAN
```



## ntapi::winsta::WinStationSecureDesktopEnter

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationSecureDesktopExit

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationSendMessageW

*Function*

```rust
fn WinStationSendMessageW(ServerHandle: HANDLE, SessionId: ULONG, Title: PWSTR, TitleLength: ULONG, Message: PWSTR, MessageLength: ULONG, Style: ULONG, Timeout: ULONG, Response: PULONG, DoNotWait: BOOLEAN) -> BOOLEAN
```



## ntapi::winsta::WinStationServerPing

*Function*

```rust
fn WinStationServerPing(ServerHandle: HANDLE) -> BOOLEAN
```



## ntapi::winsta::WinStationSetInformationW

*Function*

```rust
fn WinStationSetInformationW(ServerHandle: HANDLE, SessionId: ULONG, WinStationInformationClass: WINSTATIONINFOCLASS, pWinStationInformation: PVOID, WinStationInformationLength: ULONG) -> BOOLEAN
```



## ntapi::winsta::WinStationShadow

*Function*

```rust
fn WinStationShadow(ServerHandle: HANDLE, TargetServerName: PWSTR, TargetSessionId: ULONG, HotKeyVk: UCHAR, HotkeyModifiers: USHORT) -> BOOLEAN
```



## ntapi::winsta::WinStationShadowInfo

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationShadowStop

*Function*

```rust
fn WinStationShadowStop(ServerHandle: HANDLE, SessionId: ULONG, bWait: BOOLEAN) -> BOOLEAN
```



## ntapi::winsta::WinStationShutdownSystem

*Function*

```rust
fn WinStationShutdownSystem(ServerHandle: HANDLE, ShutdownFlags: ULONG) -> BOOLEAN
```



## ntapi::winsta::WinStationSmartCardAutoLogon

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationSwitchToServicesSession

*Function*

```rust
fn WinStationSwitchToServicesSession() -> BOOLEAN
```



## ntapi::winsta::WinStationSystemTrace

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationTerminateProcess

*Function*

```rust
fn WinStationTerminateProcess(ServerHandle: HANDLE, ProcessId: ULONG, ExitCode: ULONG) -> BOOLEAN
```



## ntapi::winsta::WinStationTrace

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationType

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationUnRegisterConsoleNotification

*Function*

```rust
fn WinStationUnRegisterConsoleNotification(ServerHandle: HANDLE, WindowHandle: HWND) -> BOOLEAN
```



## ntapi::winsta::WinStationUnused1

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationUserToken

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationValidationInfo

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationVideoData

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationVirtualData

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::WinStationWaitSystemEvent

*Function*

```rust
fn WinStationWaitSystemEvent(ServerHandle: HANDLE, EventMask: ULONG, EventFlags: PULONG) -> BOOLEAN
```



## ntapi::winsta::WinStationWd

*Constant*: `WINSTATIONINFOCLASS`



## ntapi::winsta::_WinStationWaitForConnect

*Function*

```rust
fn _WinStationWaitForConnect() -> BOOLEAN
```



