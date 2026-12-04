**ntapi > ntseapi**

# Module: ntseapi

## Contents

**Structs**

- [`TOKEN_PROCESS_TRUST_LEVEL`](#token_process_trust_level)
- [`TOKEN_SECURITY_ATTRIBUTES_INFORMATION`](#token_security_attributes_information)
- [`TOKEN_SECURITY_ATTRIBUTE_FQBN_VALUE`](#token_security_attribute_fqbn_value)
- [`TOKEN_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`](#token_security_attribute_octet_string_value)
- [`TOKEN_SECURITY_ATTRIBUTE_V1`](#token_security_attribute_v1)

**Unions**

- [`TOKEN_SECURITY_ATTRIBUTE_V1_Values`](#token_security_attribute_v1_values)

**Functions**

- [`NtAccessCheck`](#ntaccesscheck)
- [`NtAccessCheckAndAuditAlarm`](#ntaccesscheckandauditalarm)
- [`NtAccessCheckByType`](#ntaccesscheckbytype)
- [`NtAccessCheckByTypeAndAuditAlarm`](#ntaccesscheckbytypeandauditalarm)
- [`NtAccessCheckByTypeResultList`](#ntaccesscheckbytyperesultlist)
- [`NtAccessCheckByTypeResultListAndAuditAlarm`](#ntaccesscheckbytyperesultlistandauditalarm)
- [`NtAccessCheckByTypeResultListAndAuditAlarmByHandle`](#ntaccesscheckbytyperesultlistandauditalarmbyhandle)
- [`NtAdjustGroupsToken`](#ntadjustgroupstoken)
- [`NtAdjustPrivilegesToken`](#ntadjustprivilegestoken)
- [`NtAdjustTokenClaimsAndDeviceGroups`](#ntadjusttokenclaimsanddevicegroups)
- [`NtCloseObjectAuditAlarm`](#ntcloseobjectauditalarm)
- [`NtCompareTokens`](#ntcomparetokens)
- [`NtCreateLowBoxToken`](#ntcreatelowboxtoken)
- [`NtCreateToken`](#ntcreatetoken)
- [`NtCreateTokenEx`](#ntcreatetokenex)
- [`NtDeleteObjectAuditAlarm`](#ntdeleteobjectauditalarm)
- [`NtDuplicateToken`](#ntduplicatetoken)
- [`NtFilterToken`](#ntfiltertoken)
- [`NtFilterTokenEx`](#ntfiltertokenex)
- [`NtGetCachedSigningLevel`](#ntgetcachedsigninglevel)
- [`NtImpersonateAnonymousToken`](#ntimpersonateanonymoustoken)
- [`NtOpenObjectAuditAlarm`](#ntopenobjectauditalarm)
- [`NtOpenProcessToken`](#ntopenprocesstoken)
- [`NtOpenProcessTokenEx`](#ntopenprocesstokenex)
- [`NtOpenThreadToken`](#ntopenthreadtoken)
- [`NtOpenThreadTokenEx`](#ntopenthreadtokenex)
- [`NtPrivilegeCheck`](#ntprivilegecheck)
- [`NtPrivilegeObjectAuditAlarm`](#ntprivilegeobjectauditalarm)
- [`NtPrivilegedServiceAuditAlarm`](#ntprivilegedserviceauditalarm)
- [`NtQueryInformationToken`](#ntqueryinformationtoken)
- [`NtQuerySecurityAttributesToken`](#ntquerysecurityattributestoken)
- [`NtSetCachedSigningLevel`](#ntsetcachedsigninglevel)
- [`NtSetInformationToken`](#ntsetinformationtoken)

**Constants**

- [`SE_ASSIGNPRIMARYTOKEN_PRIVILEGE`](#se_assignprimarytoken_privilege)
- [`SE_AUDIT_PRIVILEGE`](#se_audit_privilege)
- [`SE_BACKUP_PRIVILEGE`](#se_backup_privilege)
- [`SE_CHANGE_NOTIFY_PRIVILEGE`](#se_change_notify_privilege)
- [`SE_CREATE_GLOBAL_PRIVILEGE`](#se_create_global_privilege)
- [`SE_CREATE_PAGEFILE_PRIVILEGE`](#se_create_pagefile_privilege)
- [`SE_CREATE_PERMANENT_PRIVILEGE`](#se_create_permanent_privilege)
- [`SE_CREATE_SYMBOLIC_LINK_PRIVILEGE`](#se_create_symbolic_link_privilege)
- [`SE_CREATE_TOKEN_PRIVILEGE`](#se_create_token_privilege)
- [`SE_DEBUG_PRIVILEGE`](#se_debug_privilege)
- [`SE_DELEGATE_SESSION_USER_IMPERSONATE_PRIVILEGE`](#se_delegate_session_user_impersonate_privilege)
- [`SE_ENABLE_DELEGATION_PRIVILEGE`](#se_enable_delegation_privilege)
- [`SE_IMPERSONATE_PRIVILEGE`](#se_impersonate_privilege)
- [`SE_INCREASE_QUOTA_PRIVILEGE`](#se_increase_quota_privilege)
- [`SE_INC_BASE_PRIORITY_PRIVILEGE`](#se_inc_base_priority_privilege)
- [`SE_INC_WORKING_SET_PRIVILEGE`](#se_inc_working_set_privilege)
- [`SE_LOAD_DRIVER_PRIVILEGE`](#se_load_driver_privilege)
- [`SE_LOCK_MEMORY_PRIVILEGE`](#se_lock_memory_privilege)
- [`SE_MACHINE_ACCOUNT_PRIVILEGE`](#se_machine_account_privilege)
- [`SE_MANAGE_VOLUME_PRIVILEGE`](#se_manage_volume_privilege)
- [`SE_MAX_WELL_KNOWN_PRIVILEGE`](#se_max_well_known_privilege)
- [`SE_MIN_WELL_KNOWN_PRIVILEGE`](#se_min_well_known_privilege)
- [`SE_PROF_SINGLE_PROCESS_PRIVILEGE`](#se_prof_single_process_privilege)
- [`SE_RELABEL_PRIVILEGE`](#se_relabel_privilege)
- [`SE_REMOTE_SHUTDOWN_PRIVILEGE`](#se_remote_shutdown_privilege)
- [`SE_RESTORE_PRIVILEGE`](#se_restore_privilege)
- [`SE_SECURITY_PRIVILEGE`](#se_security_privilege)
- [`SE_SHUTDOWN_PRIVILEGE`](#se_shutdown_privilege)
- [`SE_SYNC_AGENT_PRIVILEGE`](#se_sync_agent_privilege)
- [`SE_SYSTEMTIME_PRIVILEGE`](#se_systemtime_privilege)
- [`SE_SYSTEM_ENVIRONMENT_PRIVILEGE`](#se_system_environment_privilege)
- [`SE_SYSTEM_PROFILE_PRIVILEGE`](#se_system_profile_privilege)
- [`SE_TAKE_OWNERSHIP_PRIVILEGE`](#se_take_ownership_privilege)
- [`SE_TCB_PRIVILEGE`](#se_tcb_privilege)
- [`SE_TIME_ZONE_PRIVILEGE`](#se_time_zone_privilege)
- [`SE_TRUSTED_CREDMAN_ACCESS_PRIVILEGE`](#se_trusted_credman_access_privilege)
- [`SE_UNDOCK_PRIVILEGE`](#se_undock_privilege)
- [`TOKEN_SECURITY_ATTRIBUTES_INFORMATION_VERSION`](#token_security_attributes_information_version)
- [`TOKEN_SECURITY_ATTRIBUTES_INFORMATION_VERSION_V1`](#token_security_attributes_information_version_v1)
- [`TOKEN_SECURITY_ATTRIBUTE_COMPARE_IGNORE`](#token_security_attribute_compare_ignore)
- [`TOKEN_SECURITY_ATTRIBUTE_CUSTOM_FLAGS`](#token_security_attribute_custom_flags)
- [`TOKEN_SECURITY_ATTRIBUTE_DISABLED`](#token_security_attribute_disabled)
- [`TOKEN_SECURITY_ATTRIBUTE_DISABLED_BY_DEFAULT`](#token_security_attribute_disabled_by_default)
- [`TOKEN_SECURITY_ATTRIBUTE_MANDATORY`](#token_security_attribute_mandatory)
- [`TOKEN_SECURITY_ATTRIBUTE_NON_INHERITABLE`](#token_security_attribute_non_inheritable)
- [`TOKEN_SECURITY_ATTRIBUTE_TYPE_BOOLEAN`](#token_security_attribute_type_boolean)
- [`TOKEN_SECURITY_ATTRIBUTE_TYPE_FQBN`](#token_security_attribute_type_fqbn)
- [`TOKEN_SECURITY_ATTRIBUTE_TYPE_INT64`](#token_security_attribute_type_int64)
- [`TOKEN_SECURITY_ATTRIBUTE_TYPE_INVALID`](#token_security_attribute_type_invalid)
- [`TOKEN_SECURITY_ATTRIBUTE_TYPE_OCTET_STRING`](#token_security_attribute_type_octet_string)
- [`TOKEN_SECURITY_ATTRIBUTE_TYPE_SID`](#token_security_attribute_type_sid)
- [`TOKEN_SECURITY_ATTRIBUTE_TYPE_STRING`](#token_security_attribute_type_string)
- [`TOKEN_SECURITY_ATTRIBUTE_TYPE_UINT64`](#token_security_attribute_type_uint64)
- [`TOKEN_SECURITY_ATTRIBUTE_USE_FOR_DENY_ONLY`](#token_security_attribute_use_for_deny_only)
- [`TOKEN_SECURITY_ATTRIBUTE_VALID_FLAGS`](#token_security_attribute_valid_flags)
- [`TOKEN_SECURITY_ATTRIBUTE_VALUE_CASE_SENSITIVE`](#token_security_attribute_value_case_sensitive)

**Type Aliases**

- [`PTOKEN_PROCESS_TRUST_LEVEL`](#ptoken_process_trust_level)
- [`PTOKEN_SECURITY_ATTRIBUTES_INFORMATION`](#ptoken_security_attributes_information)
- [`PTOKEN_SECURITY_ATTRIBUTE_FQBN_VALUE`](#ptoken_security_attribute_fqbn_value)
- [`PTOKEN_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`](#ptoken_security_attribute_octet_string_value)
- [`PTOKEN_SECURITY_ATTRIBUTE_V1`](#ptoken_security_attribute_v1)

---

## ntapi::ntseapi::NtAccessCheck

*Function*

```rust
fn NtAccessCheck(SecurityDescriptor: PSECURITY_DESCRIPTOR, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, GenericMapping: PGENERIC_MAPPING, PrivilegeSet: PPRIVILEGE_SET, PrivilegeSetLength: PULONG, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS) -> NTSTATUS
```



## ntapi::ntseapi::NtAccessCheckAndAuditAlarm

*Function*

```rust
fn NtAccessCheckAndAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, DesiredAccess: ACCESS_MASK, GenericMapping: PGENERIC_MAPPING, ObjectCreation: BOOLEAN, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtAccessCheckByType

*Function*

```rust
fn NtAccessCheckByType(SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, PrivilegeSet: PPRIVILEGE_SET, PrivilegeSetLength: PULONG, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS) -> NTSTATUS
```



## ntapi::ntseapi::NtAccessCheckByTypeAndAuditAlarm

*Function*

```rust
fn NtAccessCheckByTypeAndAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, DesiredAccess: ACCESS_MASK, AuditType: AUDIT_EVENT_TYPE, Flags: ULONG, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, ObjectCreation: BOOLEAN, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtAccessCheckByTypeResultList

*Function*

```rust
fn NtAccessCheckByTypeResultList(SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, PrivilegeSet: PPRIVILEGE_SET, PrivilegeSetLength: PULONG, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS) -> NTSTATUS
```



## ntapi::ntseapi::NtAccessCheckByTypeResultListAndAuditAlarm

*Function*

```rust
fn NtAccessCheckByTypeResultListAndAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, DesiredAccess: ACCESS_MASK, AuditType: AUDIT_EVENT_TYPE, Flags: ULONG, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, ObjectCreation: BOOLEAN, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtAccessCheckByTypeResultListAndAuditAlarmByHandle

*Function*

```rust
fn NtAccessCheckByTypeResultListAndAuditAlarmByHandle(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ClientToken: HANDLE, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, PrincipalSelfSid: PSID, DesiredAccess: ACCESS_MASK, AuditType: AUDIT_EVENT_TYPE, Flags: ULONG, ObjectTypeList: POBJECT_TYPE_LIST, ObjectTypeListLength: ULONG, GenericMapping: PGENERIC_MAPPING, ObjectCreation: BOOLEAN, GrantedAccess: PACCESS_MASK, AccessStatus: PNTSTATUS, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtAdjustGroupsToken

*Function*

```rust
fn NtAdjustGroupsToken(TokenHandle: HANDLE, ResetToDefault: BOOLEAN, NewState: PTOKEN_GROUPS, BufferLength: ULONG, PreviousState: PTOKEN_GROUPS, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntseapi::NtAdjustPrivilegesToken

*Function*

```rust
fn NtAdjustPrivilegesToken(TokenHandle: HANDLE, DisableAllPrivileges: BOOLEAN, NewState: PTOKEN_PRIVILEGES, BufferLength: ULONG, PreviousState: PTOKEN_PRIVILEGES, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntseapi::NtAdjustTokenClaimsAndDeviceGroups

*Function*

```rust
fn NtAdjustTokenClaimsAndDeviceGroups(TokenHandle: HANDLE, UserResetToDefault: BOOLEAN, DeviceResetToDefault: BOOLEAN, DeviceGroupsResetToDefault: BOOLEAN, NewUserState: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, NewDeviceState: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, NewDeviceGroupsState: PTOKEN_GROUPS, UserBufferLength: ULONG, PreviousUserState: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, DeviceBufferLength: ULONG, PreviousDeviceState: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, DeviceGroupsBufferLength: ULONG, PreviousDeviceGroups: PTOKEN_GROUPS, UserReturnLength: PULONG, DeviceReturnLength: PULONG, DeviceGroupsReturnBufferLength: PULONG) -> NTSTATUS
```



## ntapi::ntseapi::NtCloseObjectAuditAlarm

*Function*

```rust
fn NtCloseObjectAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, GenerateOnClose: BOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtCompareTokens

*Function*

```rust
fn NtCompareTokens(FirstTokenHandle: HANDLE, SecondTokenHandle: HANDLE, Equal: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtCreateLowBoxToken

*Function*

```rust
fn NtCreateLowBoxToken(TokenHandle: PHANDLE, ExistingTokenHandle: HANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, PackageSid: PSID, CapabilityCount: ULONG, Capabilities: PSID_AND_ATTRIBUTES, HandleCount: ULONG, Handles: *mut HANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtCreateToken

*Function*

```rust
fn NtCreateToken(TokenHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TokenType: TOKEN_TYPE, AuthenticationId: PLUID, ExpirationTime: PLARGE_INTEGER, User: PTOKEN_USER, Groups: PTOKEN_GROUPS, Privileges: PTOKEN_PRIVILEGES, Owner: PTOKEN_OWNER, PrimaryGroup: PTOKEN_PRIMARY_GROUP, DefaultDacl: PTOKEN_DEFAULT_DACL, TokenSource: PTOKEN_SOURCE) -> NTSTATUS
```



## ntapi::ntseapi::NtCreateTokenEx

*Function*

```rust
fn NtCreateTokenEx(TokenHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, TokenType: TOKEN_TYPE, AuthenticationId: PLUID, ExpirationTime: PLARGE_INTEGER, User: PTOKEN_USER, Groups: PTOKEN_GROUPS, Privileges: PTOKEN_PRIVILEGES, UserAttributes: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, DeviceAttributes: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, DeviceGroups: PTOKEN_GROUPS, TokenMandatoryPolicy: PTOKEN_MANDATORY_POLICY, Owner: PTOKEN_OWNER, PrimaryGroup: PTOKEN_PRIMARY_GROUP, DefaultDacl: PTOKEN_DEFAULT_DACL, TokenSource: PTOKEN_SOURCE) -> NTSTATUS
```



## ntapi::ntseapi::NtDeleteObjectAuditAlarm

*Function*

```rust
fn NtDeleteObjectAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, GenerateOnClose: BOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtDuplicateToken

*Function*

```rust
fn NtDuplicateToken(ExistingTokenHandle: HANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, EffectiveOnly: BOOLEAN, TokenType: TOKEN_TYPE, NewTokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtFilterToken

*Function*

```rust
fn NtFilterToken(ExistingTokenHandle: HANDLE, Flags: ULONG, SidsToDisable: PTOKEN_GROUPS, PrivilegesToDelete: PTOKEN_PRIVILEGES, RestrictedSids: PTOKEN_GROUPS, NewTokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtFilterTokenEx

*Function*

```rust
fn NtFilterTokenEx(ExistingTokenHandle: HANDLE, Flags: ULONG, SidsToDisable: PTOKEN_GROUPS, PrivilegesToDelete: PTOKEN_PRIVILEGES, RestrictedSids: PTOKEN_GROUPS, DisableUserClaimsCount: ULONG, UserClaimsToDisable: PUNICODE_STRING, DisableDeviceClaimsCount: ULONG, DeviceClaimsToDisable: PUNICODE_STRING, DeviceGroupsToDisable: PTOKEN_GROUPS, RestrictedUserAttributes: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, RestrictedDeviceAttributes: PTOKEN_SECURITY_ATTRIBUTES_INFORMATION, RestrictedDeviceGroups: PTOKEN_GROUPS, NewTokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtGetCachedSigningLevel

*Function*

```rust
fn NtGetCachedSigningLevel(File: HANDLE, Flags: PULONG, SigningLevel: PSE_SIGNING_LEVEL, Thumbprint: PUCHAR, ThumbprintSize: PULONG, ThumbprintAlgorithm: PULONG) -> NTSTATUS
```



## ntapi::ntseapi::NtImpersonateAnonymousToken

*Function*

```rust
fn NtImpersonateAnonymousToken(ThreadHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtOpenObjectAuditAlarm

*Function*

```rust
fn NtOpenObjectAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ObjectTypeName: PUNICODE_STRING, ObjectName: PUNICODE_STRING, SecurityDescriptor: PSECURITY_DESCRIPTOR, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, GrantedAccess: ACCESS_MASK, Privileges: PPRIVILEGE_SET, ObjectCreation: BOOLEAN, AccessGranted: BOOLEAN, GenerateOnClose: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtOpenProcessToken

*Function*

```rust
fn NtOpenProcessToken(ProcessHandle: HANDLE, DesiredAccess: ACCESS_MASK, TokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtOpenProcessTokenEx

*Function*

```rust
fn NtOpenProcessTokenEx(ProcessHandle: HANDLE, DesiredAccess: ACCESS_MASK, HandleAttributes: ULONG, TokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtOpenThreadToken

*Function*

```rust
fn NtOpenThreadToken(ThreadHandle: HANDLE, DesiredAccess: ACCESS_MASK, OpenAsSelf: BOOLEAN, TokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtOpenThreadTokenEx

*Function*

```rust
fn NtOpenThreadTokenEx(ThreadHandle: HANDLE, DesiredAccess: ACCESS_MASK, OpenAsSelf: BOOLEAN, HandleAttributes: ULONG, TokenHandle: PHANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtPrivilegeCheck

*Function*

```rust
fn NtPrivilegeCheck(ClientToken: HANDLE, RequiredPrivileges: PPRIVILEGE_SET, Result: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtPrivilegeObjectAuditAlarm

*Function*

```rust
fn NtPrivilegeObjectAuditAlarm(SubsystemName: PUNICODE_STRING, HandleId: PVOID, ClientToken: HANDLE, DesiredAccess: ACCESS_MASK, Privileges: PPRIVILEGE_SET, AccessGranted: BOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtPrivilegedServiceAuditAlarm

*Function*

```rust
fn NtPrivilegedServiceAuditAlarm(SubsystemName: PUNICODE_STRING, ServiceName: PUNICODE_STRING, ClientToken: HANDLE, Privileges: PPRIVILEGE_SET, AccessGranted: BOOLEAN) -> NTSTATUS
```



## ntapi::ntseapi::NtQueryInformationToken

*Function*

```rust
fn NtQueryInformationToken(TokenHandle: HANDLE, TokenInformationClass: TOKEN_INFORMATION_CLASS, TokenInformation: PVOID, TokenInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntseapi::NtQuerySecurityAttributesToken

*Function*

```rust
fn NtQuerySecurityAttributesToken(TokenHandle: HANDLE, Attributes: PUNICODE_STRING, NumberOfAttributes: ULONG, Buffer: PVOID, Length: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntseapi::NtSetCachedSigningLevel

*Function*

```rust
fn NtSetCachedSigningLevel(Flags: ULONG, InputSigningLevel: SE_SIGNING_LEVEL, SourceFiles: PHANDLE, SourceFileCount: ULONG, TargetFile: HANDLE) -> NTSTATUS
```



## ntapi::ntseapi::NtSetInformationToken

*Function*

```rust
fn NtSetInformationToken(TokenHandle: HANDLE, TokenInformationClass: TOKEN_INFORMATION_CLASS, TokenInformation: PVOID, TokenInformationLength: ULONG) -> NTSTATUS
```



## ntapi::ntseapi::PTOKEN_PROCESS_TRUST_LEVEL

*Type Alias*: `*mut TOKEN_PROCESS_TRUST_LEVEL`



## ntapi::ntseapi::PTOKEN_SECURITY_ATTRIBUTES_INFORMATION

*Type Alias*: `*mut TOKEN_SECURITY_ATTRIBUTES_INFORMATION`



## ntapi::ntseapi::PTOKEN_SECURITY_ATTRIBUTE_FQBN_VALUE

*Type Alias*: `*mut TOKEN_SECURITY_ATTRIBUTE_FQBN_VALUE`



## ntapi::ntseapi::PTOKEN_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE

*Type Alias*: `*mut TOKEN_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`



## ntapi::ntseapi::PTOKEN_SECURITY_ATTRIBUTE_V1

*Type Alias*: `*mut TOKEN_SECURITY_ATTRIBUTE_V1`



## ntapi::ntseapi::SE_ASSIGNPRIMARYTOKEN_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_AUDIT_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_BACKUP_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_CHANGE_NOTIFY_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_CREATE_GLOBAL_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_CREATE_PAGEFILE_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_CREATE_PERMANENT_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_CREATE_SYMBOLIC_LINK_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_CREATE_TOKEN_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_DEBUG_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_DELEGATE_SESSION_USER_IMPERSONATE_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_ENABLE_DELEGATION_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_IMPERSONATE_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_INCREASE_QUOTA_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_INC_BASE_PRIORITY_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_INC_WORKING_SET_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_LOAD_DRIVER_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_LOCK_MEMORY_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_MACHINE_ACCOUNT_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_MANAGE_VOLUME_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_MAX_WELL_KNOWN_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_MIN_WELL_KNOWN_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_PROF_SINGLE_PROCESS_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_RELABEL_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_REMOTE_SHUTDOWN_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_RESTORE_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_SECURITY_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_SHUTDOWN_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_SYNC_AGENT_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_SYSTEMTIME_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_SYSTEM_ENVIRONMENT_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_SYSTEM_PROFILE_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_TAKE_OWNERSHIP_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_TCB_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_TIME_ZONE_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_TRUSTED_CREDMAN_ACCESS_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::SE_UNDOCK_PRIVILEGE

*Constant*: `winapi::shared::ntdef::LONG`



## ntapi::ntseapi::TOKEN_PROCESS_TRUST_LEVEL

*Struct*

**Fields:**
- `TrustLevelSid: winapi::um::winnt::PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_PROCESS_TRUST_LEVEL`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTES_INFORMATION

*Struct*

**Fields:**
- `Version: winapi::shared::ntdef::USHORT`
- `Reserved: winapi::shared::ntdef::USHORT`
- `AttributeCount: winapi::shared::ntdef::ULONG`
- `pAttributeV1: PTOKEN_SECURITY_ATTRIBUTE_V1`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_SECURITY_ATTRIBUTES_INFORMATION`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTES_INFORMATION_VERSION

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTES_INFORMATION_VERSION_V1

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_COMPARE_IGNORE

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_CUSTOM_FLAGS

*Constant*: `u32`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_DISABLED

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_DISABLED_BY_DEFAULT

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_FQBN_VALUE

*Struct*

**Fields:**
- `Version: winapi::shared::basetsd::ULONG64`
- `Name: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_SECURITY_ATTRIBUTE_FQBN_VALUE`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_MANDATORY

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_NON_INHERITABLE

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE

*Struct*

**Fields:**
- `pValue: winapi::shared::ntdef::PVOID`
- `ValueLength: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_TYPE_BOOLEAN

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_TYPE_FQBN

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_TYPE_INT64

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_TYPE_INVALID

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_TYPE_OCTET_STRING

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_TYPE_SID

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_TYPE_STRING

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_TYPE_UINT64

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_USE_FOR_DENY_ONLY

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_V1

*Struct*

**Fields:**
- `Name: winapi::shared::ntdef::UNICODE_STRING`
- `ValueType: winapi::shared::ntdef::USHORT`
- `Reserved: winapi::shared::ntdef::USHORT`
- `Flags: winapi::shared::ntdef::ULONG`
- `ValueCount: winapi::shared::ntdef::ULONG`
- `Values: TOKEN_SECURITY_ATTRIBUTE_V1_Values`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_SECURITY_ATTRIBUTE_V1`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_V1_Values

*Union*

**Fields:**
- `pInt64: winapi::shared::basetsd::PLONG64`
- `pUint64: winapi::shared::basetsd::PULONG64`
- `pString: winapi::shared::ntdef::PUNICODE_STRING`
- `pFqbn: PTOKEN_SECURITY_ATTRIBUTE_FQBN_VALUE`
- `pOctetString: PTOKEN_SECURITY_ATTRIBUTE_OCTET_STRING_VALUE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TOKEN_SECURITY_ATTRIBUTE_V1_Values`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_VALID_FLAGS

*Constant*: `winapi::shared::ntdef::USHORT`



## ntapi::ntseapi::TOKEN_SECURITY_ATTRIBUTE_VALUE_CASE_SENSITIVE

*Constant*: `winapi::shared::ntdef::USHORT`



