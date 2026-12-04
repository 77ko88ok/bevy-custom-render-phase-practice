**winapi > um > wincred**

# Module: um::wincred

## Contents

**Structs**

- [`BINARY_BLOB_CREDENTIAL_INFO`](#binary_blob_credential_info)
- [`CERT_CREDENTIAL_INFO`](#cert_credential_info)
- [`CREDENTIALA`](#credentiala)
- [`CREDENTIALW`](#credentialw)
- [`CREDENTIAL_ATTRIBUTEA`](#credential_attributea)
- [`CREDENTIAL_ATTRIBUTEW`](#credential_attributew)
- [`CREDENTIAL_TARGET_INFORMATIONA`](#credential_target_informationa)
- [`CREDENTIAL_TARGET_INFORMATIONW`](#credential_target_informationw)
- [`CREDUI_INFOA`](#credui_infoa)
- [`CREDUI_INFOW`](#credui_infow)
- [`USERNAME_TARGET_CREDENTIAL_INFO`](#username_target_credential_info)

**Functions**

- [`CredDeleteA`](#creddeletea)
- [`CredDeleteW`](#creddeletew)
- [`CredEnumerateA`](#credenumeratea)
- [`CredEnumerateW`](#credenumeratew)
- [`CredFindBestCredentialA`](#credfindbestcredentiala)
- [`CredFindBestCredentialW`](#credfindbestcredentialw)
- [`CredFree`](#credfree)
- [`CredGetSessionTypes`](#credgetsessiontypes)
- [`CredGetTargetInfoA`](#credgettargetinfoa)
- [`CredGetTargetInfoW`](#credgettargetinfow)
- [`CredIsMarshaledCredentialA`](#credismarshaledcredentiala)
- [`CredIsMarshaledCredentialW`](#credismarshaledcredentialw)
- [`CredIsProtectedA`](#credisprotecteda)
- [`CredIsProtectedW`](#credisprotectedw)
- [`CredMarshalCredentialA`](#credmarshalcredentiala)
- [`CredMarshalCredentialW`](#credmarshalcredentialw)
- [`CredPackAuthenticationBufferA`](#credpackauthenticationbuffera)
- [`CredPackAuthenticationBufferW`](#credpackauthenticationbufferw)
- [`CredProtectA`](#credprotecta)
- [`CredProtectW`](#credprotectw)
- [`CredReadA`](#credreada)
- [`CredReadDomainCredentialsA`](#credreaddomaincredentialsa)
- [`CredReadDomainCredentialsW`](#credreaddomaincredentialsw)
- [`CredReadW`](#credreadw)
- [`CredRenameA`](#credrenamea)
- [`CredRenameW`](#credrenamew)
- [`CredUICmdLinePromptForCredentialsA`](#creduicmdlinepromptforcredentialsa)
- [`CredUICmdLinePromptForCredentialsW`](#creduicmdlinepromptforcredentialsw)
- [`CredUIConfirmCredentialsA`](#creduiconfirmcredentialsa)
- [`CredUIConfirmCredentialsW`](#creduiconfirmcredentialsw)
- [`CredUIParseUserNameA`](#creduiparseusernamea)
- [`CredUIParseUserNameW`](#creduiparseusernamew)
- [`CredUIPromptForCredentialsA`](#creduipromptforcredentialsa)
- [`CredUIPromptForCredentialsW`](#creduipromptforcredentialsw)
- [`CredUIPromptForWindowsCredentialsA`](#creduipromptforwindowscredentialsa)
- [`CredUIPromptForWindowsCredentialsW`](#creduipromptforwindowscredentialsw)
- [`CredUIReadSSOCredW`](#creduireadssocredw)
- [`CredUIStoreSSOCredW`](#creduistoressocredw)
- [`CredUnPackAuthenticationBufferA`](#credunpackauthenticationbuffera)
- [`CredUnPackAuthenticationBufferW`](#credunpackauthenticationbufferw)
- [`CredUnmarshalCredentialA`](#credunmarshalcredentiala)
- [`CredUnmarshalCredentialW`](#credunmarshalcredentialw)
- [`CredUnprotectA`](#credunprotecta)
- [`CredUnprotectW`](#credunprotectw)
- [`CredWriteA`](#credwritea)
- [`CredWriteDomainCredentialsA`](#credwritedomaincredentialsa)
- [`CredWriteDomainCredentialsW`](#credwritedomaincredentialsw)
- [`CredWriteW`](#credwritew)

**Constants**

- [`BinaryBlobCredential`](#binaryblobcredential)
- [`CERT_HASH_LENGTH`](#cert_hash_length)
- [`CREDUIWIN_AUTHPACKAGE_ONLY`](#creduiwin_authpackage_only)
- [`CREDUIWIN_CHECKBOX`](#creduiwin_checkbox)
- [`CREDUIWIN_ENUMERATE_ADMINS`](#creduiwin_enumerate_admins)
- [`CREDUIWIN_ENUMERATE_CURRENT_USER`](#creduiwin_enumerate_current_user)
- [`CREDUIWIN_GENERIC`](#creduiwin_generic)
- [`CREDUIWIN_IN_CRED_ONLY`](#creduiwin_in_cred_only)
- [`CREDUIWIN_PACK_32_WOW`](#creduiwin_pack_32_wow)
- [`CREDUIWIN_PREPROMPTING`](#creduiwin_preprompting)
- [`CREDUIWIN_SECURE_PROMPT`](#creduiwin_secure_prompt)
- [`CREDUIWIN_VALID_FLAGS`](#creduiwin_valid_flags)
- [`CREDUI_FLAGS_ALWAYS_SHOW_UI`](#credui_flags_always_show_ui)
- [`CREDUI_FLAGS_COMPLETE_USERNAME`](#credui_flags_complete_username)
- [`CREDUI_FLAGS_DO_NOT_PERSIST`](#credui_flags_do_not_persist)
- [`CREDUI_FLAGS_EXCLUDE_CERTIFICATES`](#credui_flags_exclude_certificates)
- [`CREDUI_FLAGS_EXPECT_CONFIRMATION`](#credui_flags_expect_confirmation)
- [`CREDUI_FLAGS_GENERIC_CREDENTIALS`](#credui_flags_generic_credentials)
- [`CREDUI_FLAGS_INCORRECT_PASSWORD`](#credui_flags_incorrect_password)
- [`CREDUI_FLAGS_KEEP_USERNAME`](#credui_flags_keep_username)
- [`CREDUI_FLAGS_PASSWORD_ONLY_OK`](#credui_flags_password_only_ok)
- [`CREDUI_FLAGS_PERSIST`](#credui_flags_persist)
- [`CREDUI_FLAGS_PROMPT_VALID`](#credui_flags_prompt_valid)
- [`CREDUI_FLAGS_REQUEST_ADMINISTRATOR`](#credui_flags_request_administrator)
- [`CREDUI_FLAGS_REQUIRE_CERTIFICATE`](#credui_flags_require_certificate)
- [`CREDUI_FLAGS_REQUIRE_SMARTCARD`](#credui_flags_require_smartcard)
- [`CREDUI_FLAGS_SERVER_CREDENTIAL`](#credui_flags_server_credential)
- [`CREDUI_FLAGS_SHOW_SAVE_CHECK_BOX`](#credui_flags_show_save_check_box)
- [`CREDUI_FLAGS_USERNAME_TARGET_CREDENTIALS`](#credui_flags_username_target_credentials)
- [`CREDUI_FLAGS_VALIDATE_USERNAME`](#credui_flags_validate_username)
- [`CREDUI_MAX_CAPTION_LENGTH`](#credui_max_caption_length)
- [`CREDUI_MAX_DOMAIN_TARGET_LENGTH`](#credui_max_domain_target_length)
- [`CREDUI_MAX_GENERIC_TARGET_LENGTH`](#credui_max_generic_target_length)
- [`CREDUI_MAX_MESSAGE_LENGTH`](#credui_max_message_length)
- [`CREDUI_MAX_PASSWORD_LENGTH`](#credui_max_password_length)
- [`CREDUI_MAX_USERNAME_LENGTH`](#credui_max_username_length)
- [`CRED_ALLOW_NAME_RESOLUTION`](#cred_allow_name_resolution)
- [`CRED_CACHE_TARGET_INFORMATION`](#cred_cache_target_information)
- [`CRED_ENUMERATE_ALL_CREDENTIALS`](#cred_enumerate_all_credentials)
- [`CRED_FLAGS_OWF_CRED_BLOB`](#cred_flags_owf_cred_blob)
- [`CRED_FLAGS_PASSWORD_FOR_CERT`](#cred_flags_password_for_cert)
- [`CRED_FLAGS_PROMPT_NOW`](#cred_flags_prompt_now)
- [`CRED_FLAGS_REQUIRE_CONFIRMATION`](#cred_flags_require_confirmation)
- [`CRED_FLAGS_USERNAME_TARGET`](#cred_flags_username_target)
- [`CRED_FLAGS_VALID_FLAGS`](#cred_flags_valid_flags)
- [`CRED_FLAGS_VALID_INPUT_FLAGS`](#cred_flags_valid_input_flags)
- [`CRED_FLAGS_WILDCARD_MATCH`](#cred_flags_wildcard_match)
- [`CRED_LOGON_TYPES_MASK`](#cred_logon_types_mask)
- [`CRED_MAX_ATTRIBUTES`](#cred_max_attributes)
- [`CRED_MAX_CREDENTIAL_BLOB_SIZE`](#cred_max_credential_blob_size)
- [`CRED_MAX_DOMAIN_TARGET_NAME_LENGTH`](#cred_max_domain_target_name_length)
- [`CRED_MAX_GENERIC_TARGET_NAME_LENGTH`](#cred_max_generic_target_name_length)
- [`CRED_MAX_STRING_LENGTH`](#cred_max_string_length)
- [`CRED_MAX_TARGETNAME_ATTRIBUTE_LENGTH`](#cred_max_targetname_attribute_length)
- [`CRED_MAX_TARGETNAME_NAMESPACE_LENGTH`](#cred_max_targetname_namespace_length)
- [`CRED_MAX_USERNAME_LENGTH`](#cred_max_username_length)
- [`CRED_MAX_VALUE_SIZE`](#cred_max_value_size)
- [`CRED_PACK_GENERIC_CREDENTIALS`](#cred_pack_generic_credentials)
- [`CRED_PACK_ID_PROVIDER_CREDENTIALS`](#cred_pack_id_provider_credentials)
- [`CRED_PACK_PROTECTED_CREDENTIALS`](#cred_pack_protected_credentials)
- [`CRED_PACK_WOW_BUFFER`](#cred_pack_wow_buffer)
- [`CRED_PERSIST_ENTERPRISE`](#cred_persist_enterprise)
- [`CRED_PERSIST_LOCAL_MACHINE`](#cred_persist_local_machine)
- [`CRED_PERSIST_NONE`](#cred_persist_none)
- [`CRED_PERSIST_SESSION`](#cred_persist_session)
- [`CRED_PRESERVE_CREDENTIAL_BLOB`](#cred_preserve_credential_blob)
- [`CRED_TI_CREATE_EXPLICIT_CRED`](#cred_ti_create_explicit_cred)
- [`CRED_TI_DOMAIN_FORMAT_UNKNOWN`](#cred_ti_domain_format_unknown)
- [`CRED_TI_ONLY_PASSWORD_REQUIRED`](#cred_ti_only_password_required)
- [`CRED_TI_SERVER_FORMAT_UNKNOWN`](#cred_ti_server_format_unknown)
- [`CRED_TI_USERNAME_TARGET`](#cred_ti_username_target)
- [`CRED_TI_VALID_FLAGS`](#cred_ti_valid_flags)
- [`CRED_TI_WORKGROUP_MEMBER`](#cred_ti_workgroup_member)
- [`CRED_TYPE_DOMAIN_CERTIFICATE`](#cred_type_domain_certificate)
- [`CRED_TYPE_DOMAIN_EXTENDED`](#cred_type_domain_extended)
- [`CRED_TYPE_DOMAIN_PASSWORD`](#cred_type_domain_password)
- [`CRED_TYPE_DOMAIN_VISIBLE_PASSWORD`](#cred_type_domain_visible_password)
- [`CRED_TYPE_GENERIC`](#cred_type_generic)
- [`CRED_TYPE_GENERIC_CERTIFICATE`](#cred_type_generic_certificate)
- [`CRED_TYPE_MAXIMUM`](#cred_type_maximum)
- [`CRED_TYPE_MAXIMUM_EX`](#cred_type_maximum_ex)
- [`CertCredential`](#certcredential)
- [`CredTrustedProtection`](#credtrustedprotection)
- [`CredUnprotected`](#credunprotected)
- [`CredUserProtection`](#creduserprotection)
- [`NERR_BASE`](#nerr_base)
- [`NERR_PasswordExpired`](#nerr_passwordexpired)
- [`UsernameForPackedCredentials`](#usernameforpackedcredentials)
- [`UsernameTargetCredential`](#usernametargetcredential)

**Type Aliases**

- [`CRED_MARSHAL_TYPE`](#cred_marshal_type)
- [`CRED_PROTECTION_TYPE`](#cred_protection_type)
- [`PBINARY_BLOB_CREDENTIAL_INFO`](#pbinary_blob_credential_info)
- [`PCERT_CREDENTIAL_INFO`](#pcert_credential_info)
- [`PCREDENTIALA`](#pcredentiala)
- [`PCREDENTIALW`](#pcredentialw)
- [`PCREDENTIAL_ATTRIBUTEA`](#pcredential_attributea)
- [`PCREDENTIAL_ATTRIBUTEW`](#pcredential_attributew)
- [`PCREDENTIAL_TARGET_INFORMATIONA`](#pcredential_target_informationa)
- [`PCREDENTIAL_TARGET_INFORMATIONW`](#pcredential_target_informationw)
- [`PCREDUI_INFOA`](#pcredui_infoa)
- [`PCREDUI_INFOW`](#pcredui_infow)
- [`PCRED_MARSHAL_TYPE`](#pcred_marshal_type)
- [`PCRED_PROTECTION_TYPE`](#pcred_protection_type)
- [`PUSERNAME_TARGET_CREDENTIAL_INFO`](#pusername_target_credential_info)

---

## winapi::um::wincred::BINARY_BLOB_CREDENTIAL_INFO

*Struct*

**Fields:**
- `cbBlob: shared::minwindef::ULONG`
- `pbBlob: shared::minwindef::LPBYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> BINARY_BLOB_CREDENTIAL_INFO`



## winapi::um::wincred::BinaryBlobCredential

*Constant*: `CRED_MARSHAL_TYPE`



## winapi::um::wincred::CERT_CREDENTIAL_INFO

*Struct*

**Fields:**
- `cbSize: shared::minwindef::ULONG`
- `rgbHashOfCert: [shared::minwindef::UCHAR; 20]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CERT_CREDENTIAL_INFO`



## winapi::um::wincred::CERT_HASH_LENGTH

*Constant*: `usize`



## winapi::um::wincred::CREDENTIALA

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`
- `Type: shared::minwindef::DWORD`
- `TargetName: um::winnt::LPSTR`
- `Comment: um::winnt::LPSTR`
- `LastWritten: shared::minwindef::FILETIME`
- `CredentialBlobSize: shared::minwindef::DWORD`
- `CredentialBlob: shared::minwindef::LPBYTE`
- `Persist: shared::minwindef::DWORD`
- `AttributeCount: shared::minwindef::DWORD`
- `Attributes: PCREDENTIAL_ATTRIBUTEA`
- `TargetAlias: um::winnt::LPSTR`
- `UserName: um::winnt::LPSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREDENTIALA`



## winapi::um::wincred::CREDENTIALW

*Struct*

**Fields:**
- `Flags: shared::minwindef::DWORD`
- `Type: shared::minwindef::DWORD`
- `TargetName: um::winnt::LPWSTR`
- `Comment: um::winnt::LPWSTR`
- `LastWritten: shared::minwindef::FILETIME`
- `CredentialBlobSize: shared::minwindef::DWORD`
- `CredentialBlob: shared::minwindef::LPBYTE`
- `Persist: shared::minwindef::DWORD`
- `AttributeCount: shared::minwindef::DWORD`
- `Attributes: PCREDENTIAL_ATTRIBUTEW`
- `TargetAlias: um::winnt::LPWSTR`
- `UserName: um::winnt::LPWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREDENTIALW`



## winapi::um::wincred::CREDENTIAL_ATTRIBUTEA

*Struct*

**Fields:**
- `Keyword: um::winnt::LPSTR`
- `Flags: shared::minwindef::DWORD`
- `ValueSize: shared::minwindef::DWORD`
- `Value: shared::minwindef::LPBYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREDENTIAL_ATTRIBUTEA`



## winapi::um::wincred::CREDENTIAL_ATTRIBUTEW

*Struct*

**Fields:**
- `Keyword: um::winnt::LPWSTR`
- `Flags: shared::minwindef::DWORD`
- `ValueSize: shared::minwindef::DWORD`
- `Value: shared::minwindef::LPBYTE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREDENTIAL_ATTRIBUTEW`



## winapi::um::wincred::CREDENTIAL_TARGET_INFORMATIONA

*Struct*

**Fields:**
- `TargetName: um::winnt::LPSTR`
- `NetbiosServerName: um::winnt::LPSTR`
- `DnsServerName: um::winnt::LPSTR`
- `NetbiosDomainName: um::winnt::LPSTR`
- `DnsDomainName: um::winnt::LPSTR`
- `DnsTreeName: um::winnt::LPSTR`
- `PackageName: um::winnt::LPSTR`
- `Flags: shared::minwindef::ULONG`
- `CredTypeCount: shared::minwindef::DWORD`
- `CredTypes: shared::minwindef::LPDWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREDENTIAL_TARGET_INFORMATIONA`



## winapi::um::wincred::CREDENTIAL_TARGET_INFORMATIONW

*Struct*

**Fields:**
- `TargetName: um::winnt::LPWSTR`
- `NetbiosServerName: um::winnt::LPWSTR`
- `DnsServerName: um::winnt::LPWSTR`
- `NetbiosDomainName: um::winnt::LPWSTR`
- `DnsDomainName: um::winnt::LPWSTR`
- `DnsTreeName: um::winnt::LPWSTR`
- `PackageName: um::winnt::LPWSTR`
- `Flags: shared::minwindef::ULONG`
- `CredTypeCount: shared::minwindef::DWORD`
- `CredTypes: shared::minwindef::LPDWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREDENTIAL_TARGET_INFORMATIONW`



## winapi::um::wincred::CREDUIWIN_AUTHPACKAGE_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUIWIN_CHECKBOX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUIWIN_ENUMERATE_ADMINS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUIWIN_ENUMERATE_CURRENT_USER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUIWIN_GENERIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUIWIN_IN_CRED_ONLY

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUIWIN_PACK_32_WOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUIWIN_PREPROMPTING

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUIWIN_SECURE_PROMPT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUIWIN_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_ALWAYS_SHOW_UI

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_COMPLETE_USERNAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_DO_NOT_PERSIST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_EXCLUDE_CERTIFICATES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_EXPECT_CONFIRMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_GENERIC_CREDENTIALS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_INCORRECT_PASSWORD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_KEEP_USERNAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_PASSWORD_ONLY_OK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_PERSIST

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_PROMPT_VALID

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_REQUEST_ADMINISTRATOR

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_REQUIRE_CERTIFICATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_REQUIRE_SMARTCARD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_SERVER_CREDENTIAL

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_SHOW_SAVE_CHECK_BOX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_USERNAME_TARGET_CREDENTIALS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_FLAGS_VALIDATE_USERNAME

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_INFOA

*Struct*

**Fields:**
- `cbSize: shared::minwindef::DWORD`
- `hwndParent: shared::windef::HWND`
- `pszMessageText: um::winnt::PCSTR`
- `pszCaptionText: um::winnt::PCSTR`
- `hbmBanner: shared::windef::HBITMAP`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREDUI_INFOA`



## winapi::um::wincred::CREDUI_INFOW

*Struct*

**Fields:**
- `cbSize: shared::minwindef::DWORD`
- `hwndParent: shared::windef::HWND`
- `pszMessageText: um::winnt::PCWSTR`
- `pszCaptionText: um::winnt::PCWSTR`
- `hbmBanner: shared::windef::HBITMAP`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREDUI_INFOW`



## winapi::um::wincred::CREDUI_MAX_CAPTION_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_MAX_DOMAIN_TARGET_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_MAX_GENERIC_TARGET_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_MAX_MESSAGE_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_MAX_PASSWORD_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CREDUI_MAX_USERNAME_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_ALLOW_NAME_RESOLUTION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_CACHE_TARGET_INFORMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_ENUMERATE_ALL_CREDENTIALS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_FLAGS_OWF_CRED_BLOB

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_FLAGS_PASSWORD_FOR_CERT

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_FLAGS_PROMPT_NOW

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_FLAGS_REQUIRE_CONFIRMATION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_FLAGS_USERNAME_TARGET

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_FLAGS_VALID_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_FLAGS_VALID_INPUT_FLAGS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_FLAGS_WILDCARD_MATCH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_LOGON_TYPES_MASK

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_MARSHAL_TYPE

*Type Alias*: `u32`



## winapi::um::wincred::CRED_MAX_ATTRIBUTES

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_MAX_CREDENTIAL_BLOB_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_MAX_DOMAIN_TARGET_NAME_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_MAX_GENERIC_TARGET_NAME_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_MAX_STRING_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_MAX_TARGETNAME_ATTRIBUTE_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_MAX_TARGETNAME_NAMESPACE_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_MAX_USERNAME_LENGTH

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_MAX_VALUE_SIZE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PACK_GENERIC_CREDENTIALS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PACK_ID_PROVIDER_CREDENTIALS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PACK_PROTECTED_CREDENTIALS

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PACK_WOW_BUFFER

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PERSIST_ENTERPRISE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PERSIST_LOCAL_MACHINE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PERSIST_NONE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PERSIST_SESSION

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PRESERVE_CREDENTIAL_BLOB

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_PROTECTION_TYPE

*Type Alias*: `u32`



## winapi::um::wincred::CRED_TI_CREATE_EXPLICIT_CRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::wincred::CRED_TI_DOMAIN_FORMAT_UNKNOWN

*Constant*: `shared::minwindef::ULONG`



## winapi::um::wincred::CRED_TI_ONLY_PASSWORD_REQUIRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::wincred::CRED_TI_SERVER_FORMAT_UNKNOWN

*Constant*: `shared::minwindef::ULONG`



## winapi::um::wincred::CRED_TI_USERNAME_TARGET

*Constant*: `shared::minwindef::ULONG`



## winapi::um::wincred::CRED_TI_VALID_FLAGS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::wincred::CRED_TI_WORKGROUP_MEMBER

*Constant*: `shared::minwindef::ULONG`



## winapi::um::wincred::CRED_TYPE_DOMAIN_CERTIFICATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_TYPE_DOMAIN_EXTENDED

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_TYPE_DOMAIN_PASSWORD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_TYPE_DOMAIN_VISIBLE_PASSWORD

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_TYPE_GENERIC

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_TYPE_GENERIC_CERTIFICATE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_TYPE_MAXIMUM

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CRED_TYPE_MAXIMUM_EX

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::CertCredential

*Constant*: `CRED_MARSHAL_TYPE`



## winapi::um::wincred::CredDeleteA

*Function*

```rust
fn CredDeleteA(TargetName: LPCSTR, Type: DWORD, Flags: DWORD) -> BOOL
```



## winapi::um::wincred::CredDeleteW

*Function*

```rust
fn CredDeleteW(TargetName: LPCWSTR, Type: DWORD, Flags: DWORD) -> BOOL
```



## winapi::um::wincred::CredEnumerateA

*Function*

```rust
fn CredEnumerateA(Filter: LPCSTR, Flags: DWORD, Count: *mut DWORD, Credential: *mut *mut PCREDENTIALA) -> BOOL
```



## winapi::um::wincred::CredEnumerateW

*Function*

```rust
fn CredEnumerateW(Filter: LPCWSTR, Flags: DWORD, Count: *mut DWORD, Credential: *mut *mut PCREDENTIALW) -> BOOL
```



## winapi::um::wincred::CredFindBestCredentialA

*Function*

```rust
fn CredFindBestCredentialA(TargetName: LPCSTR, Type: DWORD, Flags: DWORD, Credential: *mut PCREDENTIALA) -> BOOL
```



## winapi::um::wincred::CredFindBestCredentialW

*Function*

```rust
fn CredFindBestCredentialW(TargetName: LPCWSTR, Type: DWORD, Flags: DWORD, Credential: *mut PCREDENTIALW) -> BOOL
```



## winapi::um::wincred::CredFree

*Function*

```rust
fn CredFree(Buffer: PVOID)
```



## winapi::um::wincred::CredGetSessionTypes

*Function*

```rust
fn CredGetSessionTypes(MaximumPersistCount: DWORD, MaximumPersist: LPDWORD) -> BOOL
```



## winapi::um::wincred::CredGetTargetInfoA

*Function*

```rust
fn CredGetTargetInfoA(TargetName: LPCSTR, Flags: DWORD, TargetInfo: *mut PCREDENTIAL_TARGET_INFORMATIONA) -> BOOL
```



## winapi::um::wincred::CredGetTargetInfoW

*Function*

```rust
fn CredGetTargetInfoW(TargetName: LPCWSTR, Flags: DWORD, TargetInfo: *mut PCREDENTIAL_TARGET_INFORMATIONW) -> BOOL
```



## winapi::um::wincred::CredIsMarshaledCredentialA

*Function*

```rust
fn CredIsMarshaledCredentialA(MarshaledCredential: LPCSTR) -> BOOL
```



## winapi::um::wincred::CredIsMarshaledCredentialW

*Function*

```rust
fn CredIsMarshaledCredentialW(MarshaledCredential: LPCWSTR) -> BOOL
```



## winapi::um::wincred::CredIsProtectedA

*Function*

```rust
fn CredIsProtectedA(pszProtectedCredentials: LPSTR, pProtectionType: *mut CRED_PROTECTION_TYPE) -> BOOL
```



## winapi::um::wincred::CredIsProtectedW

*Function*

```rust
fn CredIsProtectedW(pszProtectedCredentials: LPWSTR, pProtectionType: *mut CRED_PROTECTION_TYPE) -> BOOL
```



## winapi::um::wincred::CredMarshalCredentialA

*Function*

```rust
fn CredMarshalCredentialA(CredType: CRED_MARSHAL_TYPE, Credential: PVOID, MarhaledCredential: *mut LPSTR) -> BOOL
```



## winapi::um::wincred::CredMarshalCredentialW

*Function*

```rust
fn CredMarshalCredentialW(CredType: CRED_MARSHAL_TYPE, Credential: PVOID, MarhaledCredential: *mut LPWSTR) -> BOOL
```



## winapi::um::wincred::CredPackAuthenticationBufferA

*Function*

```rust
fn CredPackAuthenticationBufferA(dwFlags: DWORD, pszUserName: LPSTR, pszPassword: LPSTR, pPackedCredentials: PBYTE, pcbPackedCredentials: *mut DWORD) -> BOOL
```



## winapi::um::wincred::CredPackAuthenticationBufferW

*Function*

```rust
fn CredPackAuthenticationBufferW(dwFlags: DWORD, pszUserName: LPWSTR, pszPassword: LPWSTR, pPackedCredentials: PBYTE, pcbPackedCredentials: *mut DWORD) -> BOOL
```



## winapi::um::wincred::CredProtectA

*Function*

```rust
fn CredProtectA(fAsSelf: BOOL, pszCredentials: LPSTR, cchCredentials: DWORD, pszProtectedCredentials: LPSTR, pcchMaxChars: *mut DWORD, ProtectionType: *mut CRED_PROTECTION_TYPE) -> BOOL
```



## winapi::um::wincred::CredProtectW

*Function*

```rust
fn CredProtectW(fAsSelf: BOOL, pszCredentials: LPWSTR, cchCredentials: DWORD, pszProtectedCredentials: LPWSTR, pcchMaxChars: *mut DWORD, ProtectionType: *mut CRED_PROTECTION_TYPE) -> BOOL
```



## winapi::um::wincred::CredReadA

*Function*

```rust
fn CredReadA(TargetName: LPCSTR, Type: DWORD, Flags: DWORD, Credential: *mut PCREDENTIALA) -> BOOL
```



## winapi::um::wincred::CredReadDomainCredentialsA

*Function*

```rust
fn CredReadDomainCredentialsA(TargetInfo: PCREDENTIAL_TARGET_INFORMATIONA, Flags: DWORD, Count: *mut DWORD, Credential: *mut *mut PCREDENTIALA) -> BOOL
```



## winapi::um::wincred::CredReadDomainCredentialsW

*Function*

```rust
fn CredReadDomainCredentialsW(TargetInfo: PCREDENTIAL_TARGET_INFORMATIONW, Flags: DWORD, Count: *mut DWORD, Credential: *mut *mut PCREDENTIALW) -> BOOL
```



## winapi::um::wincred::CredReadW

*Function*

```rust
fn CredReadW(TargetName: LPCWSTR, Type: DWORD, Flags: DWORD, Credential: *mut PCREDENTIALW) -> BOOL
```



## winapi::um::wincred::CredRenameA

*Function*

```rust
fn CredRenameA(OldTargetName: LPCSTR, NewTargetName: LPCSTR, Type: DWORD, Flags: DWORD) -> BOOL
```



## winapi::um::wincred::CredRenameW

*Function*

```rust
fn CredRenameW(OldTargetName: LPCWSTR, NewTargetName: LPCWSTR, Type: DWORD, Flags: DWORD) -> BOOL
```



## winapi::um::wincred::CredTrustedProtection

*Constant*: `CRED_PROTECTION_TYPE`



## winapi::um::wincred::CredUICmdLinePromptForCredentialsA

*Function*

```rust
fn CredUICmdLinePromptForCredentialsA(pszTargetName: PCSTR, pContext: PCtxtHandle, dwAuthError: DWORD, UserName: PSTR, ulUserBufferSize: ULONG, pszPassword: PSTR, ulPasswordBufferSize: ULONG, pfSave: PBOOL, dwFlags: DWORD) -> DWORD
```



## winapi::um::wincred::CredUICmdLinePromptForCredentialsW

*Function*

```rust
fn CredUICmdLinePromptForCredentialsW(pszTargetName: PCWSTR, pContext: PCtxtHandle, dwAuthError: DWORD, UserName: PWSTR, ulUserBufferSize: ULONG, pszPassword: PWSTR, ulPasswordBufferSize: ULONG, pfSave: PBOOL, dwFlags: DWORD) -> DWORD
```



## winapi::um::wincred::CredUIConfirmCredentialsA

*Function*

```rust
fn CredUIConfirmCredentialsA(pszTargetName: PCSTR, bConfirm: BOOL) -> DWORD
```



## winapi::um::wincred::CredUIConfirmCredentialsW

*Function*

```rust
fn CredUIConfirmCredentialsW(pszTargetName: PCWSTR, bConfirm: BOOL) -> DWORD
```



## winapi::um::wincred::CredUIParseUserNameA

*Function*

```rust
fn CredUIParseUserNameA(userName: PCSTR, user: *mut CHAR, userBufferSize: ULONG, domain: *mut CHAR, domainBufferSize: ULONG) -> DWORD
```



## winapi::um::wincred::CredUIParseUserNameW

*Function*

```rust
fn CredUIParseUserNameW(userName: PCWSTR, user: *mut WCHAR, userBufferSize: ULONG, domain: *mut WCHAR, domainBufferSize: ULONG) -> DWORD
```



## winapi::um::wincred::CredUIPromptForCredentialsA

*Function*

```rust
fn CredUIPromptForCredentialsA(pUiInfo: PCREDUI_INFOA, pszTargetName: PCSTR, pContext: PCtxtHandle, dwAuthError: DWORD, pszUserName: PSTR, ulUserNameBufferSize: ULONG, pszPassword: PSTR, ulPasswordBufferSize: ULONG, save: *mut BOOL, dwFlags: DWORD) -> DWORD
```



## winapi::um::wincred::CredUIPromptForCredentialsW

*Function*

```rust
fn CredUIPromptForCredentialsW(pUiInfo: PCREDUI_INFOW, pszTargetName: PCWSTR, pContext: PCtxtHandle, dwAuthError: DWORD, pszUserName: PWSTR, ulUserNameBufferSize: ULONG, pszPassword: PWSTR, ulPasswordBufferSize: ULONG, save: *mut BOOL, dwFlags: DWORD) -> DWORD
```



## winapi::um::wincred::CredUIPromptForWindowsCredentialsA

*Function*

```rust
fn CredUIPromptForWindowsCredentialsA(pUiInfo: PCREDUI_INFOA, dwAuthError: DWORD, pulAuthPackage: *mut ULONG, pvInAuthBuffer: LPCVOID, ulInAuthBufferSize: ULONG, ppvOutAuthBuffer: *mut LPVOID, pulOutAuthBufferSize: *mut ULONG, pfSave: *mut BOOL, dwFlags: DWORD) -> DWORD
```



## winapi::um::wincred::CredUIPromptForWindowsCredentialsW

*Function*

```rust
fn CredUIPromptForWindowsCredentialsW(pUiInfo: PCREDUI_INFOW, dwAuthError: DWORD, pulAuthPackage: *mut ULONG, pvInAuthBuffer: LPCVOID, ulInAuthBufferSize: ULONG, ppvOutAuthBuffer: *mut LPVOID, pulOutAuthBufferSize: *mut ULONG, pfSave: *mut BOOL, dwFlags: DWORD) -> DWORD
```



## winapi::um::wincred::CredUIReadSSOCredW

*Function*

```rust
fn CredUIReadSSOCredW(pszRealm: PCWSTR, ppszUsername: *mut PWSTR) -> DWORD
```



## winapi::um::wincred::CredUIStoreSSOCredW

*Function*

```rust
fn CredUIStoreSSOCredW(pszRealm: PCWSTR, pszUsername: PCWSTR, pszPassword: PCWSTR, bPersist: BOOL) -> DWORD
```



## winapi::um::wincred::CredUnPackAuthenticationBufferA

*Function*

```rust
fn CredUnPackAuthenticationBufferA(dwFlags: DWORD, pAuthBuffer: PVOID, cbAuthBuffer: DWORD, pszUserName: LPSTR, pcchlMaxUserName: *mut DWORD, pszDomainName: LPSTR, pcchMaxDomainName: *mut DWORD, pszPassword: LPSTR, pcchMaxPassword: *mut DWORD) -> BOOL
```



## winapi::um::wincred::CredUnPackAuthenticationBufferW

*Function*

```rust
fn CredUnPackAuthenticationBufferW(dwFlags: DWORD, pAuthBuffer: PVOID, cbAuthBuffer: DWORD, pszUserName: LPWSTR, pcchlMaxUserName: *mut DWORD, pszDomainName: LPWSTR, pcchMaxDomainName: *mut DWORD, pszPassword: LPWSTR, pcchMaxPassword: *mut DWORD) -> BOOL
```



## winapi::um::wincred::CredUnmarshalCredentialA

*Function*

```rust
fn CredUnmarshalCredentialA(MarshaledCredential: LPCSTR, CredType: PCRED_MARSHAL_TYPE, Credential: *mut PVOID) -> BOOL
```



## winapi::um::wincred::CredUnmarshalCredentialW

*Function*

```rust
fn CredUnmarshalCredentialW(MarshaledCredential: LPCWSTR, CredType: PCRED_MARSHAL_TYPE, Credential: *mut PVOID) -> BOOL
```



## winapi::um::wincred::CredUnprotectA

*Function*

```rust
fn CredUnprotectA(fAsSelf: BOOL, pszProtectedCredentials: LPSTR, cchCredentials: DWORD, pszCredentials: LPSTR, pcchMaxChars: *mut DWORD) -> BOOL
```



## winapi::um::wincred::CredUnprotectW

*Function*

```rust
fn CredUnprotectW(fAsSelf: BOOL, pszProtectedCredentials: LPWSTR, cchCredentials: DWORD, pszCredentials: LPWSTR, pcchMaxChars: *mut DWORD) -> BOOL
```



## winapi::um::wincred::CredUnprotected

*Constant*: `CRED_PROTECTION_TYPE`



## winapi::um::wincred::CredUserProtection

*Constant*: `CRED_PROTECTION_TYPE`



## winapi::um::wincred::CredWriteA

*Function*

```rust
fn CredWriteA(Credential: PCREDENTIALA, Flags: DWORD) -> BOOL
```



## winapi::um::wincred::CredWriteDomainCredentialsA

*Function*

```rust
fn CredWriteDomainCredentialsA(TargetInfo: PCREDENTIAL_TARGET_INFORMATIONA, Credential: PCREDENTIALA, Flags: DWORD) -> BOOL
```



## winapi::um::wincred::CredWriteDomainCredentialsW

*Function*

```rust
fn CredWriteDomainCredentialsW(TargetInfo: PCREDENTIAL_TARGET_INFORMATIONW, Credential: PCREDENTIALW, Flags: DWORD) -> BOOL
```



## winapi::um::wincred::CredWriteW

*Function*

```rust
fn CredWriteW(Credential: PCREDENTIALW, Flags: DWORD) -> BOOL
```



## winapi::um::wincred::NERR_BASE

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::NERR_PasswordExpired

*Constant*: `shared::minwindef::DWORD`



## winapi::um::wincred::PBINARY_BLOB_CREDENTIAL_INFO

*Type Alias*: `*mut BINARY_BLOB_CREDENTIAL_INFO`



## winapi::um::wincred::PCERT_CREDENTIAL_INFO

*Type Alias*: `*mut CERT_CREDENTIAL_INFO`



## winapi::um::wincred::PCREDENTIALA

*Type Alias*: `*mut CREDENTIALA`



## winapi::um::wincred::PCREDENTIALW

*Type Alias*: `*mut CREDENTIALW`



## winapi::um::wincred::PCREDENTIAL_ATTRIBUTEA

*Type Alias*: `*mut CREDENTIAL_ATTRIBUTEA`



## winapi::um::wincred::PCREDENTIAL_ATTRIBUTEW

*Type Alias*: `*mut CREDENTIAL_ATTRIBUTEW`



## winapi::um::wincred::PCREDENTIAL_TARGET_INFORMATIONA

*Type Alias*: `*mut CREDENTIAL_TARGET_INFORMATIONA`



## winapi::um::wincred::PCREDENTIAL_TARGET_INFORMATIONW

*Type Alias*: `*mut CREDENTIAL_TARGET_INFORMATIONW`



## winapi::um::wincred::PCREDUI_INFOA

*Type Alias*: `*mut CREDUI_INFOA`



## winapi::um::wincred::PCREDUI_INFOW

*Type Alias*: `*mut CREDUI_INFOW`



## winapi::um::wincred::PCRED_MARSHAL_TYPE

*Type Alias*: `*mut CRED_MARSHAL_TYPE`



## winapi::um::wincred::PCRED_PROTECTION_TYPE

*Type Alias*: `*mut CRED_PROTECTION_TYPE`



## winapi::um::wincred::PUSERNAME_TARGET_CREDENTIAL_INFO

*Type Alias*: `*mut USERNAME_TARGET_CREDENTIAL_INFO`



## winapi::um::wincred::USERNAME_TARGET_CREDENTIAL_INFO

*Struct*

**Fields:**
- `UserName: um::winnt::LPWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USERNAME_TARGET_CREDENTIAL_INFO`



## winapi::um::wincred::UsernameForPackedCredentials

*Constant*: `CRED_MARSHAL_TYPE`



## winapi::um::wincred::UsernameTargetCredential

*Constant*: `CRED_MARSHAL_TYPE`



