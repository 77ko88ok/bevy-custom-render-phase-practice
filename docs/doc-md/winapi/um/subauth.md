**winapi > um > subauth**

# Module: um::subauth

## Contents

**Structs**

- [`CLEAR_BLOCK`](#clear_block)
- [`CYPHER_BLOCK`](#cypher_block)
- [`LM_OWF_PASSWORD`](#lm_owf_password)
- [`LOGON_HOURS`](#logon_hours)
- [`MSV1_0_VALIDATION_INFO`](#msv1_0_validation_info)
- [`NETLOGON_GENERIC_INFO`](#netlogon_generic_info)
- [`NETLOGON_INTERACTIVE_INFO`](#netlogon_interactive_info)
- [`NETLOGON_LOGON_IDENTITY_INFO`](#netlogon_logon_identity_info)
- [`NETLOGON_NETWORK_INFO`](#netlogon_network_info)
- [`NETLOGON_SERVICE_INFO`](#netlogon_service_info)
- [`OLD_LARGE_INTEGER`](#old_large_integer)
- [`SR_SECURITY_DESCRIPTOR`](#sr_security_descriptor)
- [`STRING`](#string)
- [`UNICODE_STRING`](#unicode_string)
- [`USER_ALL_INFORMATION`](#user_all_information)
- [`USER_SESSION_KEY`](#user_session_key)

**Constants**

- [`CLEAR_BLOCK_LENGTH`](#clear_block_length)
- [`CYPHER_BLOCK_LENGTH`](#cypher_block_length)
- [`MSV1_0_GUEST_LOGON`](#msv1_0_guest_logon)
- [`MSV1_0_PASSTHRU`](#msv1_0_passthru)
- [`MSV1_0_SUBAUTH_ACCOUNT_DISABLED`](#msv1_0_subauth_account_disabled)
- [`MSV1_0_SUBAUTH_ACCOUNT_EXPIRY`](#msv1_0_subauth_account_expiry)
- [`MSV1_0_SUBAUTH_ACCOUNT_TYPE`](#msv1_0_subauth_account_type)
- [`MSV1_0_SUBAUTH_LOCKOUT`](#msv1_0_subauth_lockout)
- [`MSV1_0_SUBAUTH_LOGON_HOURS`](#msv1_0_subauth_logon_hours)
- [`MSV1_0_SUBAUTH_PASSWORD`](#msv1_0_subauth_password)
- [`MSV1_0_SUBAUTH_PASSWORD_EXPIRY`](#msv1_0_subauth_password_expiry)
- [`MSV1_0_SUBAUTH_WORKSTATIONS`](#msv1_0_subauth_workstations)
- [`MSV1_0_VALIDATION_KICKOFF_TIME`](#msv1_0_validation_kickoff_time)
- [`MSV1_0_VALIDATION_LOGOFF_TIME`](#msv1_0_validation_logoff_time)
- [`MSV1_0_VALIDATION_LOGON_DOMAIN`](#msv1_0_validation_logon_domain)
- [`MSV1_0_VALIDATION_LOGON_SERVER`](#msv1_0_validation_logon_server)
- [`MSV1_0_VALIDATION_SESSION_KEY`](#msv1_0_validation_session_key)
- [`MSV1_0_VALIDATION_USER_FLAGS`](#msv1_0_validation_user_flags)
- [`MSV1_0_VALIDATION_USER_ID`](#msv1_0_validation_user_id)
- [`NEXT_FREE_ACCOUNT_CONTROL_BIT`](#next_free_account_control_bit)
- [`NetlogonGenericInformation`](#netlogongenericinformation)
- [`NetlogonInteractiveInformation`](#netlogoninteractiveinformation)
- [`NetlogonInteractiveTransitiveInformation`](#netlogoninteractivetransitiveinformation)
- [`NetlogonNetworkInformation`](#netlogonnetworkinformation)
- [`NetlogonNetworkTransitiveInformation`](#netlogonnetworktransitiveinformation)
- [`NetlogonServiceInformation`](#netlogonserviceinformation)
- [`NetlogonServiceTransitiveInformation`](#netlogonservicetransitiveinformation)
- [`SAM_DAYS_PER_WEEK`](#sam_days_per_week)
- [`SAM_HOURS_PER_WEEK`](#sam_hours_per_week)
- [`SAM_MINUTES_PER_WEEK`](#sam_minutes_per_week)
- [`USER_ACCOUNT_AUTO_LOCKED`](#user_account_auto_locked)
- [`USER_ACCOUNT_DISABLED`](#user_account_disabled)
- [`USER_ACCOUNT_TYPE_MASK`](#user_account_type_mask)
- [`USER_ALL_PARAMETERS`](#user_all_parameters)
- [`USER_COMPUTED_ACCOUNT_CONTROL_BITS`](#user_computed_account_control_bits)
- [`USER_DONT_EXPIRE_PASSWORD`](#user_dont_expire_password)
- [`USER_DONT_REQUIRE_PREAUTH`](#user_dont_require_preauth)
- [`USER_ENCRYPTED_TEXT_PASSWORD_ALLOWED`](#user_encrypted_text_password_allowed)
- [`USER_HOME_DIRECTORY_REQUIRED`](#user_home_directory_required)
- [`USER_INTERDOMAIN_TRUST_ACCOUNT`](#user_interdomain_trust_account)
- [`USER_MACHINE_ACCOUNT_MASK`](#user_machine_account_mask)
- [`USER_MNS_LOGON_ACCOUNT`](#user_mns_logon_account)
- [`USER_NORMAL_ACCOUNT`](#user_normal_account)
- [`USER_NOT_DELEGATED`](#user_not_delegated)
- [`USER_NO_AUTH_DATA_REQUIRED`](#user_no_auth_data_required)
- [`USER_PARTIAL_SECRETS_ACCOUNT`](#user_partial_secrets_account)
- [`USER_PASSWORD_EXPIRED`](#user_password_expired)
- [`USER_PASSWORD_NOT_REQUIRED`](#user_password_not_required)
- [`USER_SERVER_TRUST_ACCOUNT`](#user_server_trust_account)
- [`USER_SESSION_KEY_LENGTH`](#user_session_key_length)
- [`USER_SMARTCARD_REQUIRED`](#user_smartcard_required)
- [`USER_TEMP_DUPLICATE_ACCOUNT`](#user_temp_duplicate_account)
- [`USER_TRUSTED_FOR_DELEGATION`](#user_trusted_for_delegation)
- [`USER_TRUSTED_TO_AUTHENTICATE_FOR_DELEGATION`](#user_trusted_to_authenticate_for_delegation)
- [`USER_USE_AES_KEYS`](#user_use_aes_keys)
- [`USER_USE_DES_KEY_ONLY`](#user_use_des_key_only)
- [`USER_WORKSTATION_TRUST_ACCOUNT`](#user_workstation_trust_account)

**Type Aliases**

- [`LM_CHALLENGE`](#lm_challenge)
- [`NETLOGON_LOGON_INFO_CLASS`](#netlogon_logon_info_class)
- [`NT_CHALLENGE`](#nt_challenge)
- [`NT_OWF_PASSWORD`](#nt_owf_password)
- [`PCLEAR_BLOCK`](#pclear_block)
- [`PCYPHER_BLOCK`](#pcypher_block)
- [`PLM_CHALLENGE`](#plm_challenge)
- [`PLM_OWF_PASSWORD`](#plm_owf_password)
- [`PLOGON_HOURS`](#plogon_hours)
- [`PMSV1_0_VALIDATION_INFO`](#pmsv1_0_validation_info)
- [`PNETLOGON_GENERIC_INFO`](#pnetlogon_generic_info)
- [`PNETLOGON_INTERACTIVE_INFO`](#pnetlogon_interactive_info)
- [`PNETLOGON_LOGON_IDENTITY_INFO`](#pnetlogon_logon_identity_info)
- [`PNETLOGON_NETWORK_INFO`](#pnetlogon_network_info)
- [`PNETLOGON_SERVICE_INFO`](#pnetlogon_service_info)
- [`PNT_CHALLENGE`](#pnt_challenge)
- [`PNT_OWF_PASSWORD`](#pnt_owf_password)
- [`POLD_LARGE_INTEGER`](#pold_large_integer)
- [`PSAM_HANDLE`](#psam_handle)
- [`PSR_SECURITY_DESCRIPTOR`](#psr_security_descriptor)
- [`PSTRING`](#pstring)
- [`PUNICODE_STRING`](#punicode_string)
- [`PUSER_ALL_INFORMATION`](#puser_all_information)
- [`PUSER_SESSION_KEY`](#puser_session_key)
- [`SAM_HANDLE`](#sam_handle)

---

## winapi::um::subauth::CLEAR_BLOCK

*Struct*

**Fields:**
- `data: [um::winnt::CHAR; 8]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLEAR_BLOCK`



## winapi::um::subauth::CLEAR_BLOCK_LENGTH

*Constant*: `usize`



## winapi::um::subauth::CYPHER_BLOCK

*Struct*

**Fields:**
- `data: [um::winnt::CHAR; 8]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CYPHER_BLOCK`



## winapi::um::subauth::CYPHER_BLOCK_LENGTH

*Constant*: `usize`



## winapi::um::subauth::LM_CHALLENGE

*Type Alias*: `CLEAR_BLOCK`



## winapi::um::subauth::LM_OWF_PASSWORD

*Struct*

**Fields:**
- `data: [CYPHER_BLOCK; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LM_OWF_PASSWORD`



## winapi::um::subauth::LOGON_HOURS

*Struct*

**Fields:**
- `UnitsPerWeek: shared::minwindef::USHORT`
- `LogonHours: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LOGON_HOURS`



## winapi::um::subauth::MSV1_0_GUEST_LOGON

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_PASSTHRU

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_SUBAUTH_ACCOUNT_DISABLED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_SUBAUTH_ACCOUNT_EXPIRY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_SUBAUTH_ACCOUNT_TYPE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_SUBAUTH_LOCKOUT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_SUBAUTH_LOGON_HOURS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_SUBAUTH_PASSWORD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_SUBAUTH_PASSWORD_EXPIRY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_SUBAUTH_WORKSTATIONS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_VALIDATION_INFO

*Struct*

**Fields:**
- `LogoffTime: um::winnt::LARGE_INTEGER`
- `KickoffTime: um::winnt::LARGE_INTEGER`
- `LogonServer: UNICODE_STRING`
- `LogonDomainName: UNICODE_STRING`
- `SessionKey: USER_SESSION_KEY`
- `Authoritative: um::winnt::BOOLEAN`
- `UserFlags: shared::minwindef::ULONG`
- `WhichFields: shared::minwindef::ULONG`
- `UserId: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_VALIDATION_INFO`



## winapi::um::subauth::MSV1_0_VALIDATION_KICKOFF_TIME

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_VALIDATION_LOGOFF_TIME

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_VALIDATION_LOGON_DOMAIN

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_VALIDATION_LOGON_SERVER

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_VALIDATION_SESSION_KEY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_VALIDATION_USER_FLAGS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::MSV1_0_VALIDATION_USER_ID

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::NETLOGON_GENERIC_INFO

*Struct*

**Fields:**
- `Identity: NETLOGON_LOGON_IDENTITY_INFO`
- `PackageName: UNICODE_STRING`
- `DataLength: shared::minwindef::ULONG`
- `LogonData: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NETLOGON_GENERIC_INFO`



## winapi::um::subauth::NETLOGON_INTERACTIVE_INFO

*Struct*

**Fields:**
- `Identity: NETLOGON_LOGON_IDENTITY_INFO`
- `LmOwfPassword: LM_OWF_PASSWORD`
- `NtOwfPassword: NT_OWF_PASSWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NETLOGON_INTERACTIVE_INFO`



## winapi::um::subauth::NETLOGON_LOGON_IDENTITY_INFO

*Struct*

**Fields:**
- `LogonDomainName: UNICODE_STRING`
- `ParameterControl: shared::minwindef::ULONG`
- `LogonId: OLD_LARGE_INTEGER`
- `UserName: UNICODE_STRING`
- `Workstation: UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NETLOGON_LOGON_IDENTITY_INFO`



## winapi::um::subauth::NETLOGON_LOGON_INFO_CLASS

*Type Alias*: `u32`



## winapi::um::subauth::NETLOGON_NETWORK_INFO

*Struct*

**Fields:**
- `Identity: NETLOGON_LOGON_IDENTITY_INFO`
- `LmChallenge: LM_CHALLENGE`
- `NtChallengeResponse: STRING`
- `LmChallengeResponse: STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NETLOGON_NETWORK_INFO`



## winapi::um::subauth::NETLOGON_SERVICE_INFO

*Struct*

**Fields:**
- `Identity: NETLOGON_LOGON_IDENTITY_INFO`
- `LmOwfPassword: LM_OWF_PASSWORD`
- `NtOwfPassword: NT_OWF_PASSWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NETLOGON_SERVICE_INFO`



## winapi::um::subauth::NEXT_FREE_ACCOUNT_CONTROL_BIT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::NT_CHALLENGE

*Type Alias*: `LM_CHALLENGE`



## winapi::um::subauth::NT_OWF_PASSWORD

*Type Alias*: `LM_OWF_PASSWORD`



## winapi::um::subauth::NetlogonGenericInformation

*Constant*: `NETLOGON_LOGON_INFO_CLASS`



## winapi::um::subauth::NetlogonInteractiveInformation

*Constant*: `NETLOGON_LOGON_INFO_CLASS`



## winapi::um::subauth::NetlogonInteractiveTransitiveInformation

*Constant*: `NETLOGON_LOGON_INFO_CLASS`



## winapi::um::subauth::NetlogonNetworkInformation

*Constant*: `NETLOGON_LOGON_INFO_CLASS`



## winapi::um::subauth::NetlogonNetworkTransitiveInformation

*Constant*: `NETLOGON_LOGON_INFO_CLASS`



## winapi::um::subauth::NetlogonServiceInformation

*Constant*: `NETLOGON_LOGON_INFO_CLASS`



## winapi::um::subauth::NetlogonServiceTransitiveInformation

*Constant*: `NETLOGON_LOGON_INFO_CLASS`



## winapi::um::subauth::OLD_LARGE_INTEGER

*Struct*

**Fields:**
- `LowPart: shared::minwindef::ULONG`
- `HighPart: um::winnt::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OLD_LARGE_INTEGER`



## winapi::um::subauth::PCLEAR_BLOCK

*Type Alias*: `*mut CLEAR_BLOCK`



## winapi::um::subauth::PCYPHER_BLOCK

*Type Alias*: `*mut CYPHER_BLOCK`



## winapi::um::subauth::PLM_CHALLENGE

*Type Alias*: `*mut LM_CHALLENGE`



## winapi::um::subauth::PLM_OWF_PASSWORD

*Type Alias*: `*mut LM_OWF_PASSWORD`



## winapi::um::subauth::PLOGON_HOURS

*Type Alias*: `*mut LOGON_HOURS`



## winapi::um::subauth::PMSV1_0_VALIDATION_INFO

*Type Alias*: `*mut MSV1_0_VALIDATION_INFO`



## winapi::um::subauth::PNETLOGON_GENERIC_INFO

*Type Alias*: `*mut NETLOGON_GENERIC_INFO`



## winapi::um::subauth::PNETLOGON_INTERACTIVE_INFO

*Type Alias*: `*mut NETLOGON_INTERACTIVE_INFO`



## winapi::um::subauth::PNETLOGON_LOGON_IDENTITY_INFO

*Type Alias*: `*mut NETLOGON_LOGON_IDENTITY_INFO`



## winapi::um::subauth::PNETLOGON_NETWORK_INFO

*Type Alias*: `*mut NETLOGON_NETWORK_INFO`



## winapi::um::subauth::PNETLOGON_SERVICE_INFO

*Type Alias*: `*mut NETLOGON_SERVICE_INFO`



## winapi::um::subauth::PNT_CHALLENGE

*Type Alias*: `*mut NT_CHALLENGE`



## winapi::um::subauth::PNT_OWF_PASSWORD

*Type Alias*: `*mut NT_OWF_PASSWORD`



## winapi::um::subauth::POLD_LARGE_INTEGER

*Type Alias*: `*mut OLD_LARGE_INTEGER`



## winapi::um::subauth::PSAM_HANDLE

*Type Alias*: `*mut um::winnt::PVOID`



## winapi::um::subauth::PSR_SECURITY_DESCRIPTOR

*Type Alias*: `*mut SR_SECURITY_DESCRIPTOR`



## winapi::um::subauth::PSTRING

*Type Alias*: `*mut STRING`



## winapi::um::subauth::PUNICODE_STRING

*Type Alias*: `*mut UNICODE_STRING`



## winapi::um::subauth::PUSER_ALL_INFORMATION

*Type Alias*: `*mut USER_ALL_INFORMATION`



## winapi::um::subauth::PUSER_SESSION_KEY

*Type Alias*: `*mut USER_SESSION_KEY`



## winapi::um::subauth::SAM_DAYS_PER_WEEK

*Constant*: `shared::minwindef::USHORT`



## winapi::um::subauth::SAM_HANDLE

*Type Alias*: `um::winnt::PVOID`



## winapi::um::subauth::SAM_HOURS_PER_WEEK

*Constant*: `shared::minwindef::USHORT`



## winapi::um::subauth::SAM_MINUTES_PER_WEEK

*Constant*: `shared::minwindef::USHORT`



## winapi::um::subauth::SR_SECURITY_DESCRIPTOR

*Struct*

**Fields:**
- `Length: shared::minwindef::ULONG`
- `SecurityDescriptor: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SR_SECURITY_DESCRIPTOR`



## winapi::um::subauth::STRING

*Struct*

**Fields:**
- `Length: shared::minwindef::USHORT`
- `MaximumLength: shared::minwindef::USHORT`
- `Buffer: um::winnt::PCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> STRING`



## winapi::um::subauth::UNICODE_STRING

*Struct*

**Fields:**
- `Length: shared::minwindef::USHORT`
- `MaximumLength: shared::minwindef::USHORT`
- `Buffer: um::winnt::PWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UNICODE_STRING`



## winapi::um::subauth::USER_ACCOUNT_AUTO_LOCKED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_ACCOUNT_DISABLED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_ACCOUNT_TYPE_MASK

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_ALL_INFORMATION

*Struct*

**Fields:**
- `LastLogon: um::winnt::LARGE_INTEGER`
- `LastLogoff: um::winnt::LARGE_INTEGER`
- `PasswordLastSet: um::winnt::LARGE_INTEGER`
- `AccountExpires: um::winnt::LARGE_INTEGER`
- `PasswordCanChange: um::winnt::LARGE_INTEGER`
- `PasswordMustChange: um::winnt::LARGE_INTEGER`
- `UserName: UNICODE_STRING`
- `FullName: UNICODE_STRING`
- `HomeDirectory: UNICODE_STRING`
- `HomeDirectoryDrive: UNICODE_STRING`
- `ScriptPath: UNICODE_STRING`
- `ProfilePath: UNICODE_STRING`
- `AdminComment: UNICODE_STRING`
- `WorkStations: UNICODE_STRING`
- `UserComment: UNICODE_STRING`
- `Parameters: UNICODE_STRING`
- `LmPassword: UNICODE_STRING`
- `NtPassword: UNICODE_STRING`
- `PrivateData: UNICODE_STRING`
- `SecurityDescriptor: SR_SECURITY_DESCRIPTOR`
- `UserId: shared::minwindef::ULONG`
- `PrimaryGroupId: shared::minwindef::ULONG`
- `UserAccountControl: shared::minwindef::ULONG`
- `WhichFields: shared::minwindef::ULONG`
- `LogonHours: LOGON_HOURS`
- `BadPasswordCount: shared::minwindef::USHORT`
- `LogonCount: shared::minwindef::USHORT`
- `CountryCode: shared::minwindef::USHORT`
- `CodePage: shared::minwindef::USHORT`
- `LmPasswordPresent: um::winnt::BOOLEAN`
- `NtPasswordPresent: um::winnt::BOOLEAN`
- `PasswordExpired: um::winnt::BOOLEAN`
- `PrivateDataSensitive: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_ALL_INFORMATION`



## winapi::um::subauth::USER_ALL_PARAMETERS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_COMPUTED_ACCOUNT_CONTROL_BITS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_DONT_EXPIRE_PASSWORD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_DONT_REQUIRE_PREAUTH

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_ENCRYPTED_TEXT_PASSWORD_ALLOWED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_HOME_DIRECTORY_REQUIRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_INTERDOMAIN_TRUST_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_MACHINE_ACCOUNT_MASK

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_MNS_LOGON_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_NORMAL_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_NOT_DELEGATED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_NO_AUTH_DATA_REQUIRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_PARTIAL_SECRETS_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_PASSWORD_EXPIRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_PASSWORD_NOT_REQUIRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_SERVER_TRUST_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_SESSION_KEY

*Struct*

**Fields:**
- `data: [CYPHER_BLOCK; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_SESSION_KEY`



## winapi::um::subauth::USER_SESSION_KEY_LENGTH

*Constant*: `usize`



## winapi::um::subauth::USER_SMARTCARD_REQUIRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_TEMP_DUPLICATE_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_TRUSTED_FOR_DELEGATION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_TRUSTED_TO_AUTHENTICATE_FOR_DELEGATION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_USE_AES_KEYS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_USE_DES_KEY_ONLY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::subauth::USER_WORKSTATION_TRUST_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



