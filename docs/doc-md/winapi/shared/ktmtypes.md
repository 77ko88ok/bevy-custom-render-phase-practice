**winapi > shared > ktmtypes**

# Module: shared::ktmtypes

## Contents

**Structs**

- [`KCRM_MARSHAL_HEADER`](#kcrm_marshal_header)
- [`KCRM_PROTOCOL_BLOB`](#kcrm_protocol_blob)
- [`KCRM_TRANSACTION_BLOB`](#kcrm_transaction_blob)
- [`TRANSACTION_NOTIFICATION`](#transaction_notification)
- [`TRANSACTION_NOTIFICATION_MARSHAL_ARGUMENT`](#transaction_notification_marshal_argument)
- [`TRANSACTION_NOTIFICATION_PROPAGATE_ARGUMENT`](#transaction_notification_propagate_argument)
- [`TRANSACTION_NOTIFICATION_RECOVERY_ARGUMENT`](#transaction_notification_recovery_argument)
- [`TRANSACTION_NOTIFICATION_SAVEPOINT_ARGUMENT`](#transaction_notification_savepoint_argument)
- [`TRANSACTION_NOTIFICATION_TM_ONLINE_ARGUMENT`](#transaction_notification_tm_online_argument)

**Constants**

- [`CRM_PROTOCOL_DYNAMIC_MARSHAL_INFO`](#crm_protocol_dynamic_marshal_info)
- [`CRM_PROTOCOL_EXPLICIT_MARSHAL_ONLY`](#crm_protocol_explicit_marshal_only)
- [`CRM_PROTOCOL_MAXIMUM_OPTION`](#crm_protocol_maximum_option)
- [`ENLISTMENT_MAXIMUM_OPTION`](#enlistment_maximum_option)
- [`ENLISTMENT_OBJECT_PATH`](#enlistment_object_path)
- [`ENLISTMENT_SUPERIOR`](#enlistment_superior)
- [`KTM_MARSHAL_BLOB_VERSION_MAJOR`](#ktm_marshal_blob_version_major)
- [`KTM_MARSHAL_BLOB_VERSION_MINOR`](#ktm_marshal_blob_version_minor)
- [`MAX_RESOURCEMANAGER_DESCRIPTION_LENGTH`](#max_resourcemanager_description_length)
- [`MAX_TRANSACTION_DESCRIPTION_LENGTH`](#max_transaction_description_length)
- [`RESOURCE_MANAGER_COMMUNICATION`](#resource_manager_communication)
- [`RESOURCE_MANAGER_MAXIMUM_OPTION`](#resource_manager_maximum_option)
- [`RESOURCE_MANAGER_OBJECT_PATH`](#resource_manager_object_path)
- [`RESOURCE_MANAGER_VOLATILE`](#resource_manager_volatile)
- [`TRANSACTIONMANAGER_OBJECT_PATH`](#transactionmanager_object_path)
- [`TRANSACTION_DO_NOT_PROMOTE`](#transaction_do_not_promote)
- [`TRANSACTION_MANAGER_COMMIT_DEFAULT`](#transaction_manager_commit_default)
- [`TRANSACTION_MANAGER_COMMIT_LOWEST`](#transaction_manager_commit_lowest)
- [`TRANSACTION_MANAGER_COMMIT_SYSTEM_HIVES`](#transaction_manager_commit_system_hives)
- [`TRANSACTION_MANAGER_COMMIT_SYSTEM_VOLUME`](#transaction_manager_commit_system_volume)
- [`TRANSACTION_MANAGER_CORRUPT_FOR_PROGRESS`](#transaction_manager_corrupt_for_progress)
- [`TRANSACTION_MANAGER_CORRUPT_FOR_RECOVERY`](#transaction_manager_corrupt_for_recovery)
- [`TRANSACTION_MANAGER_MAXIMUM_OPTION`](#transaction_manager_maximum_option)
- [`TRANSACTION_MANAGER_VOLATILE`](#transaction_manager_volatile)
- [`TRANSACTION_MAXIMUM_OPTION`](#transaction_maximum_option)
- [`TRANSACTION_NOTIFICATION_TM_ONLINE_FLAG_IS_CLUSTERED`](#transaction_notification_tm_online_flag_is_clustered)
- [`TRANSACTION_NOTIFY_COMMIT`](#transaction_notify_commit)
- [`TRANSACTION_NOTIFY_COMMIT_COMPLETE`](#transaction_notify_commit_complete)
- [`TRANSACTION_NOTIFY_COMMIT_FINALIZE`](#transaction_notify_commit_finalize)
- [`TRANSACTION_NOTIFY_COMMIT_REQUEST`](#transaction_notify_commit_request)
- [`TRANSACTION_NOTIFY_DELEGATE_COMMIT`](#transaction_notify_delegate_commit)
- [`TRANSACTION_NOTIFY_ENLIST_MASK`](#transaction_notify_enlist_mask)
- [`TRANSACTION_NOTIFY_ENLIST_PREPREPARE`](#transaction_notify_enlist_preprepare)
- [`TRANSACTION_NOTIFY_INDOUBT`](#transaction_notify_indoubt)
- [`TRANSACTION_NOTIFY_LAST_RECOVER`](#transaction_notify_last_recover)
- [`TRANSACTION_NOTIFY_MARSHAL`](#transaction_notify_marshal)
- [`TRANSACTION_NOTIFY_MASK`](#transaction_notify_mask)
- [`TRANSACTION_NOTIFY_PREPARE`](#transaction_notify_prepare)
- [`TRANSACTION_NOTIFY_PREPARE_COMPLETE`](#transaction_notify_prepare_complete)
- [`TRANSACTION_NOTIFY_PREPREPARE`](#transaction_notify_preprepare)
- [`TRANSACTION_NOTIFY_PREPREPARE_COMPLETE`](#transaction_notify_preprepare_complete)
- [`TRANSACTION_NOTIFY_PROMOTE`](#transaction_notify_promote)
- [`TRANSACTION_NOTIFY_PROMOTE_NEW`](#transaction_notify_promote_new)
- [`TRANSACTION_NOTIFY_PROPAGATE_PULL`](#transaction_notify_propagate_pull)
- [`TRANSACTION_NOTIFY_PROPAGATE_PUSH`](#transaction_notify_propagate_push)
- [`TRANSACTION_NOTIFY_RECOVER`](#transaction_notify_recover)
- [`TRANSACTION_NOTIFY_RECOVER_QUERY`](#transaction_notify_recover_query)
- [`TRANSACTION_NOTIFY_REQUEST_OUTCOME`](#transaction_notify_request_outcome)
- [`TRANSACTION_NOTIFY_RM_DISCONNECTED`](#transaction_notify_rm_disconnected)
- [`TRANSACTION_NOTIFY_ROLLBACK`](#transaction_notify_rollback)
- [`TRANSACTION_NOTIFY_ROLLBACK_COMPLETE`](#transaction_notify_rollback_complete)
- [`TRANSACTION_NOTIFY_SINGLE_PHASE_COMMIT`](#transaction_notify_single_phase_commit)
- [`TRANSACTION_NOTIFY_TM_ONLINE`](#transaction_notify_tm_online)
- [`TRANSACTION_OBJECT_PATH`](#transaction_object_path)

**Type Aliases**

- [`CRM_PROTOCOL_ID`](#crm_protocol_id)
- [`NOTIFICATION_MASK`](#notification_mask)
- [`PCRM_PROTOCOL_ID`](#pcrm_protocol_id)
- [`PKCRM_MARSHAL_HEADER`](#pkcrm_marshal_header)
- [`PKCRM_PROTOCOL_BLOB`](#pkcrm_protocol_blob)
- [`PKCRM_TRANSACTION_BLOB`](#pkcrm_transaction_blob)
- [`PRKCRM_MARSHAL_HEADER`](#prkcrm_marshal_header)
- [`PRKCRM_PROTOCOL_BLOB`](#prkcrm_protocol_blob)
- [`PRKCRM_TRANSACTION_BLOB`](#prkcrm_transaction_blob)
- [`PSAVEPOINT_ID`](#psavepoint_id)
- [`PTRANSACTION_NOTIFICATION`](#ptransaction_notification)
- [`PTRANSACTION_NOTIFICATION_MARSHAL_ARGUMENT`](#ptransaction_notification_marshal_argument)
- [`PTRANSACTION_NOTIFICATION_PROMOTE_ARGUMENT`](#ptransaction_notification_promote_argument)
- [`PTRANSACTION_NOTIFICATION_PROPAGATE_ARGUMENT`](#ptransaction_notification_propagate_argument)
- [`PTRANSACTION_NOTIFICATION_RECOVERY_ARGUMENT`](#ptransaction_notification_recovery_argument)
- [`PTRANSACTION_NOTIFICATION_SAVEPOINT_ARGUMENT`](#ptransaction_notification_savepoint_argument)
- [`PTRANSACTION_NOTIFICATION_TM_ONLINE_ARGUMENT`](#ptransaction_notification_tm_online_argument)
- [`PUOW`](#puow)
- [`SAVEPOINT_ID`](#savepoint_id)
- [`TRANSACTION_NOTIFICATION_PROMOTE_ARGUMENT`](#transaction_notification_promote_argument)
- [`UOW`](#uow)

---

## winapi::shared::ktmtypes::CRM_PROTOCOL_DYNAMIC_MARSHAL_INFO

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::ktmtypes::CRM_PROTOCOL_EXPLICIT_MARSHAL_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::ktmtypes::CRM_PROTOCOL_ID

*Type Alias*: `shared::guiddef::GUID`



## winapi::shared::ktmtypes::CRM_PROTOCOL_MAXIMUM_OPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::ktmtypes::ENLISTMENT_MAXIMUM_OPTION

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::ENLISTMENT_OBJECT_PATH

*Constant*: `&'static str`



## winapi::shared::ktmtypes::ENLISTMENT_SUPERIOR

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::KCRM_MARSHAL_HEADER

*Struct*

**Fields:**
- `VersionMajor: shared::minwindef::ULONG`
- `VersionMinor: shared::minwindef::ULONG`
- `NumProtocols: shared::minwindef::ULONG`
- `Unused: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KCRM_MARSHAL_HEADER`



## winapi::shared::ktmtypes::KCRM_PROTOCOL_BLOB

*Struct*

**Fields:**
- `ProtocolId: CRM_PROTOCOL_ID`
- `StaticInfoLength: shared::minwindef::ULONG`
- `TransactionIdInfoLength: shared::minwindef::ULONG`
- `Unused1: shared::minwindef::ULONG`
- `Unused2: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KCRM_PROTOCOL_BLOB`



## winapi::shared::ktmtypes::KCRM_TRANSACTION_BLOB

*Struct*

**Fields:**
- `UOW: UOW`
- `TmIdentity: shared::guiddef::GUID`
- `IsolationLevel: shared::minwindef::ULONG`
- `IsolationFlags: shared::minwindef::ULONG`
- `Timeout: shared::minwindef::ULONG`
- `Description: [um::winnt::WCHAR; 64]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KCRM_TRANSACTION_BLOB`



## winapi::shared::ktmtypes::KTM_MARSHAL_BLOB_VERSION_MAJOR

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::KTM_MARSHAL_BLOB_VERSION_MINOR

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::MAX_RESOURCEMANAGER_DESCRIPTION_LENGTH

*Constant*: `usize`



## winapi::shared::ktmtypes::MAX_TRANSACTION_DESCRIPTION_LENGTH

*Constant*: `usize`



## winapi::shared::ktmtypes::NOTIFICATION_MASK

*Type Alias*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::PCRM_PROTOCOL_ID

*Type Alias*: `*mut shared::guiddef::GUID`



## winapi::shared::ktmtypes::PKCRM_MARSHAL_HEADER

*Type Alias*: `*mut KCRM_MARSHAL_HEADER`



## winapi::shared::ktmtypes::PKCRM_PROTOCOL_BLOB

*Type Alias*: `*mut KCRM_PROTOCOL_BLOB`



## winapi::shared::ktmtypes::PKCRM_TRANSACTION_BLOB

*Type Alias*: `*mut KCRM_TRANSACTION_BLOB`



## winapi::shared::ktmtypes::PRKCRM_MARSHAL_HEADER

*Type Alias*: `*mut KCRM_MARSHAL_HEADER`



## winapi::shared::ktmtypes::PRKCRM_PROTOCOL_BLOB

*Type Alias*: `*mut KCRM_PROTOCOL_BLOB`



## winapi::shared::ktmtypes::PRKCRM_TRANSACTION_BLOB

*Type Alias*: `*mut KCRM_TRANSACTION_BLOB`



## winapi::shared::ktmtypes::PSAVEPOINT_ID

*Type Alias*: `*mut shared::minwindef::ULONG`



## winapi::shared::ktmtypes::PTRANSACTION_NOTIFICATION

*Type Alias*: `*mut TRANSACTION_NOTIFICATION`



## winapi::shared::ktmtypes::PTRANSACTION_NOTIFICATION_MARSHAL_ARGUMENT

*Type Alias*: `*mut TRANSACTION_NOTIFICATION_MARSHAL_ARGUMENT`



## winapi::shared::ktmtypes::PTRANSACTION_NOTIFICATION_PROMOTE_ARGUMENT

*Type Alias*: `*mut TRANSACTION_NOTIFICATION_PROPAGATE_ARGUMENT`



## winapi::shared::ktmtypes::PTRANSACTION_NOTIFICATION_PROPAGATE_ARGUMENT

*Type Alias*: `*mut TRANSACTION_NOTIFICATION_PROPAGATE_ARGUMENT`



## winapi::shared::ktmtypes::PTRANSACTION_NOTIFICATION_RECOVERY_ARGUMENT

*Type Alias*: `*mut TRANSACTION_NOTIFICATION_RECOVERY_ARGUMENT`



## winapi::shared::ktmtypes::PTRANSACTION_NOTIFICATION_SAVEPOINT_ARGUMENT

*Type Alias*: `*mut TRANSACTION_NOTIFICATION_SAVEPOINT_ARGUMENT`



## winapi::shared::ktmtypes::PTRANSACTION_NOTIFICATION_TM_ONLINE_ARGUMENT

*Type Alias*: `*mut TRANSACTION_NOTIFICATION_TM_ONLINE_ARGUMENT`



## winapi::shared::ktmtypes::PUOW

*Type Alias*: `*mut shared::guiddef::GUID`



## winapi::shared::ktmtypes::RESOURCE_MANAGER_COMMUNICATION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::ktmtypes::RESOURCE_MANAGER_MAXIMUM_OPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::ktmtypes::RESOURCE_MANAGER_OBJECT_PATH

*Constant*: `&'static str`



## winapi::shared::ktmtypes::RESOURCE_MANAGER_VOLATILE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::ktmtypes::SAVEPOINT_ID

*Type Alias*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTIONMANAGER_OBJECT_PATH

*Constant*: `&'static str`



## winapi::shared::ktmtypes::TRANSACTION_DO_NOT_PROMOTE

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::ktmtypes::TRANSACTION_MANAGER_COMMIT_DEFAULT

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_MANAGER_COMMIT_LOWEST

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_MANAGER_COMMIT_SYSTEM_HIVES

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_MANAGER_COMMIT_SYSTEM_VOLUME

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_MANAGER_CORRUPT_FOR_PROGRESS

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_MANAGER_CORRUPT_FOR_RECOVERY

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_MANAGER_MAXIMUM_OPTION

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_MANAGER_VOLATILE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_MAXIMUM_OPTION

*Constant*: `shared::minwindef::DWORD`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFICATION

*Struct*

**Fields:**
- `TransactionKey: um::winnt::PVOID`
- `TransactionNotification: shared::minwindef::ULONG`
- `TmVirtualClock: um::winnt::LARGE_INTEGER`
- `ArgumentLength: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_NOTIFICATION`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFICATION_MARSHAL_ARGUMENT

*Struct*

**Fields:**
- `MarshalCookie: shared::minwindef::ULONG`
- `UOW: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_NOTIFICATION_MARSHAL_ARGUMENT`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFICATION_PROMOTE_ARGUMENT

*Type Alias*: `TRANSACTION_NOTIFICATION_PROPAGATE_ARGUMENT`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFICATION_PROPAGATE_ARGUMENT

*Struct*

**Fields:**
- `PropagationCookie: shared::minwindef::ULONG`
- `UOW: shared::guiddef::GUID`
- `TmIdentity: shared::guiddef::GUID`
- `BufferLength: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_NOTIFICATION_PROPAGATE_ARGUMENT`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFICATION_RECOVERY_ARGUMENT

*Struct*

**Fields:**
- `EnlistmentId: shared::guiddef::GUID`
- `UOW: UOW`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_NOTIFICATION_RECOVERY_ARGUMENT`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFICATION_SAVEPOINT_ARGUMENT

*Struct*

**Fields:**
- `SavepointId: SAVEPOINT_ID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_NOTIFICATION_SAVEPOINT_ARGUMENT`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFICATION_TM_ONLINE_ARGUMENT

*Struct*

**Fields:**
- `TmIdentity: shared::guiddef::GUID`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRANSACTION_NOTIFICATION_TM_ONLINE_ARGUMENT`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFICATION_TM_ONLINE_FLAG_IS_CLUSTERED

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_COMMIT

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_COMMIT_COMPLETE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_COMMIT_FINALIZE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_COMMIT_REQUEST

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_DELEGATE_COMMIT

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_ENLIST_MASK

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_ENLIST_PREPREPARE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_INDOUBT

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_LAST_RECOVER

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_MARSHAL

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_MASK

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_PREPARE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_PREPARE_COMPLETE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_PREPREPARE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_PREPREPARE_COMPLETE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_PROMOTE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_PROMOTE_NEW

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_PROPAGATE_PULL

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_PROPAGATE_PUSH

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_RECOVER

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_RECOVER_QUERY

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_REQUEST_OUTCOME

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_RM_DISCONNECTED

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_ROLLBACK

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_ROLLBACK_COMPLETE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_SINGLE_PHASE_COMMIT

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_NOTIFY_TM_ONLINE

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::ktmtypes::TRANSACTION_OBJECT_PATH

*Constant*: `&'static str`



## winapi::shared::ktmtypes::UOW

*Type Alias*: `shared::guiddef::GUID`



