**winapi > shared > sspi**

# Module: shared::sspi

## Contents

**Structs**

- [`CREDUIWIN_MARSHALED_CONTEXT`](#creduiwin_marshaled_context)
- [`SECURITY_STRING`](#security_string)
- [`SEC_APPLICATION_PROTOCOLS`](#sec_application_protocols)
- [`SEC_APPLICATION_PROTOCOL_LIST`](#sec_application_protocol_list)
- [`SEC_CHANNEL_BINDINGS`](#sec_channel_bindings)
- [`SEC_NEGOTIATION_INFO`](#sec_negotiation_info)
- [`SEC_WINNT_AUTH_BYTE_VECTOR`](#sec_winnt_auth_byte_vector)
- [`SEC_WINNT_AUTH_CERTIFICATE_DATA`](#sec_winnt_auth_certificate_data)
- [`SEC_WINNT_AUTH_DATA`](#sec_winnt_auth_data)
- [`SEC_WINNT_AUTH_DATA_PASSWORD`](#sec_winnt_auth_data_password)
- [`SEC_WINNT_AUTH_PACKED_CREDENTIALS`](#sec_winnt_auth_packed_credentials)
- [`SEC_WINNT_AUTH_SHORT_VECTOR`](#sec_winnt_auth_short_vector)
- [`SEC_WINNT_CREDUI_CONTEXT`](#sec_winnt_credui_context)
- [`SEC_WINNT_CREDUI_CONTEXT_VECTOR`](#sec_winnt_credui_context_vector)
- [`SecBuffer`](#secbuffer)
- [`SecBufferDesc`](#secbufferdesc)
- [`SecHandle`](#sechandle)
- [`SecPkgContext_AccessToken`](#secpkgcontext_accesstoken)
- [`SecPkgContext_ApplicationProtocol`](#secpkgcontext_applicationprotocol)
- [`SecPkgContext_AuthorityA`](#secpkgcontext_authoritya)
- [`SecPkgContext_AuthorityW`](#secpkgcontext_authorityw)
- [`SecPkgContext_AuthzID`](#secpkgcontext_authzid)
- [`SecPkgContext_Bindings`](#secpkgcontext_bindings)
- [`SecPkgContext_ClientSpecifiedTarget`](#secpkgcontext_clientspecifiedtarget)
- [`SecPkgContext_CredInfo`](#secpkgcontext_credinfo)
- [`SecPkgContext_CredentialNameA`](#secpkgcontext_credentialnamea)
- [`SecPkgContext_CredentialNameW`](#secpkgcontext_credentialnamew)
- [`SecPkgContext_DceInfo`](#secpkgcontext_dceinfo)
- [`SecPkgContext_Flags`](#secpkgcontext_flags)
- [`SecPkgContext_KeyInfoA`](#secpkgcontext_keyinfoa)
- [`SecPkgContext_KeyInfoW`](#secpkgcontext_keyinfow)
- [`SecPkgContext_LastClientTokenStatus`](#secpkgcontext_lastclienttokenstatus)
- [`SecPkgContext_Lifespan`](#secpkgcontext_lifespan)
- [`SecPkgContext_LogoffTime`](#secpkgcontext_logofftime)
- [`SecPkgContext_NamesA`](#secpkgcontext_namesa)
- [`SecPkgContext_NamesW`](#secpkgcontext_namesw)
- [`SecPkgContext_NativeNamesA`](#secpkgcontext_nativenamesa)
- [`SecPkgContext_NativeNamesW`](#secpkgcontext_nativenamesw)
- [`SecPkgContext_NegoKeys`](#secpkgcontext_negokeys)
- [`SecPkgContext_NegoPackageInfo`](#secpkgcontext_negopackageinfo)
- [`SecPkgContext_NegoStatus`](#secpkgcontext_negostatus)
- [`SecPkgContext_NegotiationInfoA`](#secpkgcontext_negotiationinfoa)
- [`SecPkgContext_NegotiationInfoW`](#secpkgcontext_negotiationinfow)
- [`SecPkgContext_PackageInfoA`](#secpkgcontext_packageinfoa)
- [`SecPkgContext_PackageInfoW`](#secpkgcontext_packageinfow)
- [`SecPkgContext_PasswordExpiry`](#secpkgcontext_passwordexpiry)
- [`SecPkgContext_ProtoInfoA`](#secpkgcontext_protoinfoa)
- [`SecPkgContext_ProtoInfoW`](#secpkgcontext_protoinfow)
- [`SecPkgContext_SessionKey`](#secpkgcontext_sessionkey)
- [`SecPkgContext_Sizes`](#secpkgcontext_sizes)
- [`SecPkgContext_StreamSizes`](#secpkgcontext_streamsizes)
- [`SecPkgContext_SubjectAttributes`](#secpkgcontext_subjectattributes)
- [`SecPkgContext_Target`](#secpkgcontext_target)
- [`SecPkgContext_TargetInformation`](#secpkgcontext_targetinformation)
- [`SecPkgContext_UserFlags`](#secpkgcontext_userflags)
- [`SecPkgCredentials_Cert`](#secpkgcredentials_cert)
- [`SecPkgCredentials_KdcProxySettingsW`](#secpkgcredentials_kdcproxysettingsw)
- [`SecPkgCredentials_NamesA`](#secpkgcredentials_namesa)
- [`SecPkgCredentials_NamesW`](#secpkgcredentials_namesw)
- [`SecPkgCredentials_SSIProviderA`](#secpkgcredentials_ssiprovidera)
- [`SecPkgCredentials_SSIProviderW`](#secpkgcredentials_ssiproviderw)
- [`SecPkgInfoA`](#secpkginfoa)
- [`SecPkgInfoW`](#secpkginfow)

**Functions**

- [`AcceptSecurityContext`](#acceptsecuritycontext)
- [`AcquireCredentialsHandleA`](#acquirecredentialshandlea)
- [`AcquireCredentialsHandleW`](#acquirecredentialshandlew)
- [`AddCredentialsA`](#addcredentialsa)
- [`AddCredentialsW`](#addcredentialsw)
- [`ApplyControlToken`](#applycontroltoken)
- [`ChangeAccountPasswordA`](#changeaccountpassworda)
- [`ChangeAccountPasswordW`](#changeaccountpasswordw)
- [`CompleteAuthToken`](#completeauthtoken)
- [`DecryptMessage`](#decryptmessage)
- [`DeleteSecurityContext`](#deletesecuritycontext)
- [`EncryptMessage`](#encryptmessage)
- [`EnumerateSecurityPackagesA`](#enumeratesecuritypackagesa)
- [`EnumerateSecurityPackagesW`](#enumeratesecuritypackagesw)
- [`ExportSecurityContext`](#exportsecuritycontext)
- [`FreeContextBuffer`](#freecontextbuffer)
- [`FreeCredentialsHandle`](#freecredentialshandle)
- [`ImpersonateSecurityContext`](#impersonatesecuritycontext)
- [`ImportSecurityContextA`](#importsecuritycontexta)
- [`ImportSecurityContextW`](#importsecuritycontextw)
- [`InitializeSecurityContextA`](#initializesecuritycontexta)
- [`InitializeSecurityContextW`](#initializesecuritycontextw)
- [`MakeSignature`](#makesignature)
- [`QueryContextAttributesA`](#querycontextattributesa)
- [`QueryContextAttributesW`](#querycontextattributesw)
- [`QueryCredentialsAttributesA`](#querycredentialsattributesa)
- [`QueryCredentialsAttributesW`](#querycredentialsattributesw)
- [`QuerySecurityContextToken`](#querysecuritycontexttoken)
- [`QuerySecurityPackageInfoA`](#querysecuritypackageinfoa)
- [`QuerySecurityPackageInfoW`](#querysecuritypackageinfow)
- [`RevertSecurityContext`](#revertsecuritycontext)
- [`SetContextAttributesA`](#setcontextattributesa)
- [`SetContextAttributesW`](#setcontextattributesw)
- [`SetCredentialsAttributesA`](#setcredentialsattributesa)
- [`SetCredentialsAttributesW`](#setcredentialsattributesw)
- [`SspiGetCredUIContext`](#sspigetcreduicontext)
- [`SspiIsPromptingNeeded`](#sspiispromptingneeded)
- [`SspiPromptForCredentialsA`](#sspipromptforcredentialsa)
- [`SspiPromptForCredentialsW`](#sspipromptforcredentialsw)
- [`SspiUnmarshalCredUIContext`](#sspiunmarshalcreduicontext)
- [`SspiUpdateCredentials`](#sspiupdatecredentials)
- [`VerifySignature`](#verifysignature)

**Constants**

- [`ASC_REQ_ALLOCATE_MEMORY`](#asc_req_allocate_memory)
- [`ASC_REQ_ALLOW_CONTEXT_REPLAY`](#asc_req_allow_context_replay)
- [`ASC_REQ_ALLOW_MISSING_BINDINGS`](#asc_req_allow_missing_bindings)
- [`ASC_REQ_ALLOW_NON_USER_LOGONS`](#asc_req_allow_non_user_logons)
- [`ASC_REQ_ALLOW_NULL_SESSION`](#asc_req_allow_null_session)
- [`ASC_REQ_CALL_LEVEL`](#asc_req_call_level)
- [`ASC_REQ_CONFIDENTIALITY`](#asc_req_confidentiality)
- [`ASC_REQ_CONNECTION`](#asc_req_connection)
- [`ASC_REQ_DATAGRAM`](#asc_req_datagram)
- [`ASC_REQ_DELEGATE`](#asc_req_delegate)
- [`ASC_REQ_EXTENDED_ERROR`](#asc_req_extended_error)
- [`ASC_REQ_FRAGMENT_SUPPLIED`](#asc_req_fragment_supplied)
- [`ASC_REQ_FRAGMENT_TO_FIT`](#asc_req_fragment_to_fit)
- [`ASC_REQ_IDENTIFY`](#asc_req_identify)
- [`ASC_REQ_INTEGRITY`](#asc_req_integrity)
- [`ASC_REQ_LICENSING`](#asc_req_licensing)
- [`ASC_REQ_MUTUAL_AUTH`](#asc_req_mutual_auth)
- [`ASC_REQ_NO_TOKEN`](#asc_req_no_token)
- [`ASC_REQ_PROXY_BINDINGS`](#asc_req_proxy_bindings)
- [`ASC_REQ_REPLAY_DETECT`](#asc_req_replay_detect)
- [`ASC_REQ_SEQUENCE_DETECT`](#asc_req_sequence_detect)
- [`ASC_REQ_SESSION_TICKET`](#asc_req_session_ticket)
- [`ASC_REQ_STREAM`](#asc_req_stream)
- [`ASC_REQ_USE_DCE_STYLE`](#asc_req_use_dce_style)
- [`ASC_REQ_USE_SESSION_KEY`](#asc_req_use_session_key)
- [`ASC_RET_ALLOCATED_MEMORY`](#asc_ret_allocated_memory)
- [`ASC_RET_ALLOW_CONTEXT_REPLAY`](#asc_ret_allow_context_replay)
- [`ASC_RET_ALLOW_NON_USER_LOGONS`](#asc_ret_allow_non_user_logons)
- [`ASC_RET_CALL_LEVEL`](#asc_ret_call_level)
- [`ASC_RET_CONFIDENTIALITY`](#asc_ret_confidentiality)
- [`ASC_RET_CONNECTION`](#asc_ret_connection)
- [`ASC_RET_DATAGRAM`](#asc_ret_datagram)
- [`ASC_RET_DELEGATE`](#asc_ret_delegate)
- [`ASC_RET_EXTENDED_ERROR`](#asc_ret_extended_error)
- [`ASC_RET_FRAGMENT_ONLY`](#asc_ret_fragment_only)
- [`ASC_RET_IDENTIFY`](#asc_ret_identify)
- [`ASC_RET_INTEGRITY`](#asc_ret_integrity)
- [`ASC_RET_LICENSING`](#asc_ret_licensing)
- [`ASC_RET_MUTUAL_AUTH`](#asc_ret_mutual_auth)
- [`ASC_RET_NO_ADDITIONAL_TOKEN`](#asc_ret_no_additional_token)
- [`ASC_RET_NO_TOKEN`](#asc_ret_no_token)
- [`ASC_RET_NULL_SESSION`](#asc_ret_null_session)
- [`ASC_RET_REPLAY_DETECT`](#asc_ret_replay_detect)
- [`ASC_RET_SEQUENCE_DETECT`](#asc_ret_sequence_detect)
- [`ASC_RET_SESSION_TICKET`](#asc_ret_session_ticket)
- [`ASC_RET_STREAM`](#asc_ret_stream)
- [`ASC_RET_THIRD_LEG_FAILED`](#asc_ret_third_leg_failed)
- [`ASC_RET_USED_DCE_STYLE`](#asc_ret_used_dce_style)
- [`ASC_RET_USE_SESSION_KEY`](#asc_ret_use_session_key)
- [`ISC_REQ_ALLOCATE_MEMORY`](#isc_req_allocate_memory)
- [`ISC_REQ_CALL_LEVEL`](#isc_req_call_level)
- [`ISC_REQ_CONFIDENTIALITY`](#isc_req_confidentiality)
- [`ISC_REQ_CONFIDENTIALITY_ONLY`](#isc_req_confidentiality_only)
- [`ISC_REQ_CONNECTION`](#isc_req_connection)
- [`ISC_REQ_DATAGRAM`](#isc_req_datagram)
- [`ISC_REQ_DELEGATE`](#isc_req_delegate)
- [`ISC_REQ_EXTENDED_ERROR`](#isc_req_extended_error)
- [`ISC_REQ_FORWARD_CREDENTIALS`](#isc_req_forward_credentials)
- [`ISC_REQ_FRAGMENT_SUPPLIED`](#isc_req_fragment_supplied)
- [`ISC_REQ_FRAGMENT_TO_FIT`](#isc_req_fragment_to_fit)
- [`ISC_REQ_IDENTIFY`](#isc_req_identify)
- [`ISC_REQ_INTEGRITY`](#isc_req_integrity)
- [`ISC_REQ_MANUAL_CRED_VALIDATION`](#isc_req_manual_cred_validation)
- [`ISC_REQ_MUTUAL_AUTH`](#isc_req_mutual_auth)
- [`ISC_REQ_NO_INTEGRITY`](#isc_req_no_integrity)
- [`ISC_REQ_NULL_SESSION`](#isc_req_null_session)
- [`ISC_REQ_PROMPT_FOR_CREDS`](#isc_req_prompt_for_creds)
- [`ISC_REQ_REPLAY_DETECT`](#isc_req_replay_detect)
- [`ISC_REQ_RESERVED1`](#isc_req_reserved1)
- [`ISC_REQ_SEQUENCE_DETECT`](#isc_req_sequence_detect)
- [`ISC_REQ_STREAM`](#isc_req_stream)
- [`ISC_REQ_UNVERIFIED_TARGET_NAME`](#isc_req_unverified_target_name)
- [`ISC_REQ_USE_DCE_STYLE`](#isc_req_use_dce_style)
- [`ISC_REQ_USE_HTTP_STYLE`](#isc_req_use_http_style)
- [`ISC_REQ_USE_SESSION_KEY`](#isc_req_use_session_key)
- [`ISC_REQ_USE_SUPPLIED_CREDS`](#isc_req_use_supplied_creds)
- [`ISC_RET_ALLOCATED_MEMORY`](#isc_ret_allocated_memory)
- [`ISC_RET_CALL_LEVEL`](#isc_ret_call_level)
- [`ISC_RET_CONFIDENTIALITY`](#isc_ret_confidentiality)
- [`ISC_RET_CONFIDENTIALITY_ONLY`](#isc_ret_confidentiality_only)
- [`ISC_RET_CONNECTION`](#isc_ret_connection)
- [`ISC_RET_DATAGRAM`](#isc_ret_datagram)
- [`ISC_RET_DELEGATE`](#isc_ret_delegate)
- [`ISC_RET_EXTENDED_ERROR`](#isc_ret_extended_error)
- [`ISC_RET_FORWARD_CREDENTIALS`](#isc_ret_forward_credentials)
- [`ISC_RET_FRAGMENT_ONLY`](#isc_ret_fragment_only)
- [`ISC_RET_IDENTIFY`](#isc_ret_identify)
- [`ISC_RET_INTEGRITY`](#isc_ret_integrity)
- [`ISC_RET_INTERMEDIATE_RETURN`](#isc_ret_intermediate_return)
- [`ISC_RET_MANUAL_CRED_VALIDATION`](#isc_ret_manual_cred_validation)
- [`ISC_RET_MUTUAL_AUTH`](#isc_ret_mutual_auth)
- [`ISC_RET_NO_ADDITIONAL_TOKEN`](#isc_ret_no_additional_token)
- [`ISC_RET_NULL_SESSION`](#isc_ret_null_session)
- [`ISC_RET_REAUTHENTICATION`](#isc_ret_reauthentication)
- [`ISC_RET_REPLAY_DETECT`](#isc_ret_replay_detect)
- [`ISC_RET_RESERVED1`](#isc_ret_reserved1)
- [`ISC_RET_SEQUENCE_DETECT`](#isc_ret_sequence_detect)
- [`ISC_RET_STREAM`](#isc_ret_stream)
- [`ISC_RET_USED_COLLECTED_CREDS`](#isc_ret_used_collected_creds)
- [`ISC_RET_USED_DCE_STYLE`](#isc_ret_used_dce_style)
- [`ISC_RET_USED_HTTP_STYLE`](#isc_ret_used_http_style)
- [`ISC_RET_USED_SUPPLIED_CREDS`](#isc_ret_used_supplied_creds)
- [`ISC_RET_USE_SESSION_KEY`](#isc_ret_use_session_key)
- [`KDC_PROXY_SETTINGS_FLAGS_FORCEPROXY`](#kdc_proxy_settings_flags_forceproxy)
- [`KDC_PROXY_SETTINGS_V1`](#kdc_proxy_settings_v1)
- [`MAX_PROTOCOL_ID_SIZE`](#max_protocol_id_size)
- [`SECBUFFER_ALERT`](#secbuffer_alert)
- [`SECBUFFER_APPLICATION_PROTOCOLS`](#secbuffer_application_protocols)
- [`SECBUFFER_ATTRMASK`](#secbuffer_attrmask)
- [`SECBUFFER_CHANGE_PASS_RESPONSE`](#secbuffer_change_pass_response)
- [`SECBUFFER_CHANNEL_BINDINGS`](#secbuffer_channel_bindings)
- [`SECBUFFER_DATA`](#secbuffer_data)
- [`SECBUFFER_EMPTY`](#secbuffer_empty)
- [`SECBUFFER_EXTRA`](#secbuffer_extra)
- [`SECBUFFER_MECHLIST`](#secbuffer_mechlist)
- [`SECBUFFER_MECHLIST_SIGNATURE`](#secbuffer_mechlist_signature)
- [`SECBUFFER_MISSING`](#secbuffer_missing)
- [`SECBUFFER_NEGOTIATION_INFO`](#secbuffer_negotiation_info)
- [`SECBUFFER_PADDING`](#secbuffer_padding)
- [`SECBUFFER_PKG_PARAMS`](#secbuffer_pkg_params)
- [`SECBUFFER_READONLY`](#secbuffer_readonly)
- [`SECBUFFER_READONLY_WITH_CHECKSUM`](#secbuffer_readonly_with_checksum)
- [`SECBUFFER_RESERVED`](#secbuffer_reserved)
- [`SECBUFFER_STREAM`](#secbuffer_stream)
- [`SECBUFFER_STREAM_HEADER`](#secbuffer_stream_header)
- [`SECBUFFER_STREAM_TRAILER`](#secbuffer_stream_trailer)
- [`SECBUFFER_TARGET`](#secbuffer_target)
- [`SECBUFFER_TARGET_HOST`](#secbuffer_target_host)
- [`SECBUFFER_TOKEN`](#secbuffer_token)
- [`SECBUFFER_VERSION`](#secbuffer_version)
- [`SECPKG_ATTR_ACCESS_TOKEN`](#secpkg_attr_access_token)
- [`SECPKG_ATTR_APPLICATION_PROTOCOL`](#secpkg_attr_application_protocol)
- [`SECPKG_ATTR_AUTHENTICATION_ID`](#secpkg_attr_authentication_id)
- [`SECPKG_ATTR_AUTHORITY`](#secpkg_attr_authority)
- [`SECPKG_ATTR_CLIENT_SPECIFIED_TARGET`](#secpkg_attr_client_specified_target)
- [`SECPKG_ATTR_CONTEXT_DELETED`](#secpkg_attr_context_deleted)
- [`SECPKG_ATTR_CREDENTIAL_NAME`](#secpkg_attr_credential_name)
- [`SECPKG_ATTR_DATAGRAM_SIZES`](#secpkg_attr_datagram_sizes)
- [`SECPKG_ATTR_DCE_INFO`](#secpkg_attr_dce_info)
- [`SECPKG_ATTR_DTLS_MTU`](#secpkg_attr_dtls_mtu)
- [`SECPKG_ATTR_ENDPOINT_BINDINGS`](#secpkg_attr_endpoint_bindings)
- [`SECPKG_ATTR_FLAGS`](#secpkg_attr_flags)
- [`SECPKG_ATTR_KEY_INFO`](#secpkg_attr_key_info)
- [`SECPKG_ATTR_LAST_CLIENT_TOKEN_STATUS`](#secpkg_attr_last_client_token_status)
- [`SECPKG_ATTR_LIFESPAN`](#secpkg_attr_lifespan)
- [`SECPKG_ATTR_LOGOFF_TIME`](#secpkg_attr_logoff_time)
- [`SECPKG_ATTR_NAMES`](#secpkg_attr_names)
- [`SECPKG_ATTR_NATIVE_NAMES`](#secpkg_attr_native_names)
- [`SECPKG_ATTR_NEGOTIATION_INFO`](#secpkg_attr_negotiation_info)
- [`SECPKG_ATTR_NEGO_INFO_FLAG_NO_KERBEROS`](#secpkg_attr_nego_info_flag_no_kerberos)
- [`SECPKG_ATTR_NEGO_INFO_FLAG_NO_NTLM`](#secpkg_attr_nego_info_flag_no_ntlm)
- [`SECPKG_ATTR_NEGO_KEYS`](#secpkg_attr_nego_keys)
- [`SECPKG_ATTR_NEGO_PKG_INFO`](#secpkg_attr_nego_pkg_info)
- [`SECPKG_ATTR_NEGO_STATUS`](#secpkg_attr_nego_status)
- [`SECPKG_ATTR_PACKAGE_INFO`](#secpkg_attr_package_info)
- [`SECPKG_ATTR_PASSWORD_EXPIRY`](#secpkg_attr_password_expiry)
- [`SECPKG_ATTR_PROMPTING_NEEDED`](#secpkg_attr_prompting_needed)
- [`SECPKG_ATTR_PROTO_INFO`](#secpkg_attr_proto_info)
- [`SECPKG_ATTR_SESSION_KEY`](#secpkg_attr_session_key)
- [`SECPKG_ATTR_SIZES`](#secpkg_attr_sizes)
- [`SECPKG_ATTR_STREAM_SIZES`](#secpkg_attr_stream_sizes)
- [`SECPKG_ATTR_SUBJECT_SECURITY_ATTRIBUTES`](#secpkg_attr_subject_security_attributes)
- [`SECPKG_ATTR_TARGET`](#secpkg_attr_target)
- [`SECPKG_ATTR_TARGET_INFORMATION`](#secpkg_attr_target_information)
- [`SECPKG_ATTR_UNIQUE_BINDINGS`](#secpkg_attr_unique_bindings)
- [`SECPKG_ATTR_USER_FLAGS`](#secpkg_attr_user_flags)
- [`SECPKG_ATTR_USE_VALIDATED`](#secpkg_attr_use_validated)
- [`SECPKG_CALLFLAGS_APPCONTAINER`](#secpkg_callflags_appcontainer)
- [`SECPKG_CALLFLAGS_APPCONTAINER_AUTHCAPABLE`](#secpkg_callflags_appcontainer_authcapable)
- [`SECPKG_CALLFLAGS_FORCE_SUPPLIED`](#secpkg_callflags_force_supplied)
- [`SECPKG_CONTEXT_EXPORT_DELETE_OLD`](#secpkg_context_export_delete_old)
- [`SECPKG_CONTEXT_EXPORT_RESET_NEW`](#secpkg_context_export_reset_new)
- [`SECPKG_CONTEXT_EXPORT_TO_KERNEL`](#secpkg_context_export_to_kernel)
- [`SECPKG_CRED_ATTR_CERT`](#secpkg_cred_attr_cert)
- [`SECPKG_CRED_ATTR_KDC_PROXY_SETTINGS`](#secpkg_cred_attr_kdc_proxy_settings)
- [`SECPKG_CRED_ATTR_NAMES`](#secpkg_cred_attr_names)
- [`SECPKG_CRED_ATTR_SSI_PROVIDER`](#secpkg_cred_attr_ssi_provider)
- [`SECPKG_CRED_AUTOLOGON_RESTRICTED`](#secpkg_cred_autologon_restricted)
- [`SECPKG_CRED_BOTH`](#secpkg_cred_both)
- [`SECPKG_CRED_DEFAULT`](#secpkg_cred_default)
- [`SECPKG_CRED_INBOUND`](#secpkg_cred_inbound)
- [`SECPKG_CRED_OUTBOUND`](#secpkg_cred_outbound)
- [`SECPKG_CRED_PROCESS_POLICY_ONLY`](#secpkg_cred_process_policy_only)
- [`SECPKG_CRED_RESERVED`](#secpkg_cred_reserved)
- [`SECPKG_FLAG_ACCEPT_WIN32_NAME`](#secpkg_flag_accept_win32_name)
- [`SECPKG_FLAG_APPCONTAINER_CHECKS`](#secpkg_flag_appcontainer_checks)
- [`SECPKG_FLAG_APPCONTAINER_PASSTHROUGH`](#secpkg_flag_appcontainer_passthrough)
- [`SECPKG_FLAG_ASCII_BUFFERS`](#secpkg_flag_ascii_buffers)
- [`SECPKG_FLAG_CLIENT_ONLY`](#secpkg_flag_client_only)
- [`SECPKG_FLAG_CONNECTION`](#secpkg_flag_connection)
- [`SECPKG_FLAG_DATAGRAM`](#secpkg_flag_datagram)
- [`SECPKG_FLAG_DELEGATION`](#secpkg_flag_delegation)
- [`SECPKG_FLAG_EXTENDED_ERROR`](#secpkg_flag_extended_error)
- [`SECPKG_FLAG_FRAGMENT`](#secpkg_flag_fragment)
- [`SECPKG_FLAG_GSS_COMPATIBLE`](#secpkg_flag_gss_compatible)
- [`SECPKG_FLAG_IMPERSONATION`](#secpkg_flag_impersonation)
- [`SECPKG_FLAG_INTEGRITY`](#secpkg_flag_integrity)
- [`SECPKG_FLAG_LOGON`](#secpkg_flag_logon)
- [`SECPKG_FLAG_MULTI_REQUIRED`](#secpkg_flag_multi_required)
- [`SECPKG_FLAG_MUTUAL_AUTH`](#secpkg_flag_mutual_auth)
- [`SECPKG_FLAG_NEGOTIABLE`](#secpkg_flag_negotiable)
- [`SECPKG_FLAG_NEGOTIABLE2`](#secpkg_flag_negotiable2)
- [`SECPKG_FLAG_NEGO_EXTENDER`](#secpkg_flag_nego_extender)
- [`SECPKG_FLAG_PRIVACY`](#secpkg_flag_privacy)
- [`SECPKG_FLAG_READONLY_WITH_CHECKSUM`](#secpkg_flag_readonly_with_checksum)
- [`SECPKG_FLAG_RESTRICTED_TOKENS`](#secpkg_flag_restricted_tokens)
- [`SECPKG_FLAG_STREAM`](#secpkg_flag_stream)
- [`SECPKG_FLAG_TOKEN_ONLY`](#secpkg_flag_token_only)
- [`SECPKG_ID_NONE`](#secpkg_id_none)
- [`SECPKG_NEGOTIATION_COMPLETE`](#secpkg_negotiation_complete)
- [`SECPKG_NEGOTIATION_DIRECT`](#secpkg_negotiation_direct)
- [`SECPKG_NEGOTIATION_IN_PROGRESS`](#secpkg_negotiation_in_progress)
- [`SECPKG_NEGOTIATION_OPTIMISTIC`](#secpkg_negotiation_optimistic)
- [`SECPKG_NEGOTIATION_TRY_MULTICRED`](#secpkg_negotiation_try_multicred)
- [`SECURITY_NATIVE_DREP`](#security_native_drep)
- [`SECURITY_NETWORK_DREP`](#security_network_drep)
- [`SEC_DELETED_HANDLE`](#sec_deleted_handle)
- [`SEC_WINNT_AUTH_DATA_TYPE_CERT`](#sec_winnt_auth_data_type_cert)
- [`SEC_WINNT_AUTH_DATA_TYPE_CSP_DATA`](#sec_winnt_auth_data_type_csp_data)
- [`SEC_WINNT_AUTH_DATA_TYPE_PASSWORD`](#sec_winnt_auth_data_type_password)
- [`SecApplicationProtocolNegotiationExt_ALPN`](#secapplicationprotocolnegotiationext_alpn)
- [`SecApplicationProtocolNegotiationExt_NPN`](#secapplicationprotocolnegotiationext_npn)
- [`SecApplicationProtocolNegotiationExt_None`](#secapplicationprotocolnegotiationext_none)
- [`SecApplicationProtocolNegotiationStatus_None`](#secapplicationprotocolnegotiationstatus_none)
- [`SecApplicationProtocolNegotiationStatus_SelectedClientOnly`](#secapplicationprotocolnegotiationstatus_selectedclientonly)
- [`SecApplicationProtocolNegotiationStatus_Success`](#secapplicationprotocolnegotiationstatus_success)
- [`SecDirectory`](#secdirectory)
- [`SecFull`](#secfull)
- [`SecObject`](#secobject)
- [`SecPkgAttrLastClientTokenMaybe`](#secpkgattrlastclienttokenmaybe)
- [`SecPkgAttrLastClientTokenNo`](#secpkgattrlastclienttokenno)
- [`SecPkgAttrLastClientTokenYes`](#secpkgattrlastclienttokenyes)
- [`SecPkgCredClass_Ephemeral`](#secpkgcredclass_ephemeral)
- [`SecPkgCredClass_Explicit`](#secpkgcredclass_explicit)
- [`SecPkgCredClass_None`](#secpkgcredclass_none)
- [`SecPkgCredClass_PersistedGeneric`](#secpkgcredclass_persistedgeneric)
- [`SecPkgCredClass_PersistedSpecific`](#secpkgcredclass_persistedspecific)
- [`SecService`](#secservice)
- [`SecTree`](#sectree)

**Type Aliases**

- [`ACQUIRE_CREDENTIALS_HANDLE_FN_A`](#acquire_credentials_handle_fn_a)
- [`ACQUIRE_CREDENTIALS_HANDLE_FN_W`](#acquire_credentials_handle_fn_w)
- [`ADD_CREDENTIALS_FN_A`](#add_credentials_fn_a)
- [`ADD_CREDENTIALS_FN_W`](#add_credentials_fn_w)
- [`CHANGE_PASSWORD_FN_A`](#change_password_fn_a)
- [`CHANGE_PASSWORD_FN_W`](#change_password_fn_w)
- [`CredHandle`](#credhandle)
- [`CtxtHandle`](#ctxthandle)
- [`FREE_CREDENTIALS_HANDLE_FN`](#free_credentials_handle_fn)
- [`PCREDUIWIN_MARSHALED_CONTEXT`](#pcreduiwin_marshaled_context)
- [`PCredHandle`](#pcredhandle)
- [`PCtxtHandle`](#pctxthandle)
- [`PSECPKG_ATTR_LCT_STATUS`](#psecpkg_attr_lct_status)
- [`PSECPKG_CRED_CLASS`](#psecpkg_cred_class)
- [`PSECURITY_INTEGER`](#psecurity_integer)
- [`PSECURITY_STRING`](#psecurity_string)
- [`PSEC_APPLICATION_PROTOCOLS`](#psec_application_protocols)
- [`PSEC_APPLICATION_PROTOCOL_LIST`](#psec_application_protocol_list)
- [`PSEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT`](#psec_application_protocol_negotiation_ext)
- [`PSEC_APPLICATION_PROTOCOL_NEGOTIATION_STATUS`](#psec_application_protocol_negotiation_status)
- [`PSEC_CHANNEL_BINDINGS`](#psec_channel_bindings)
- [`PSEC_NEGOTIATION_INFO`](#psec_negotiation_info)
- [`PSEC_WINNT_AUTH_BYTE_VECTOR`](#psec_winnt_auth_byte_vector)
- [`PSEC_WINNT_AUTH_CERTIFICATE_DATA`](#psec_winnt_auth_certificate_data)
- [`PSEC_WINNT_AUTH_DATA`](#psec_winnt_auth_data)
- [`PSEC_WINNT_AUTH_DATA_PASSWORD`](#psec_winnt_auth_data_password)
- [`PSEC_WINNT_AUTH_IDENTITY_OPAQUE`](#psec_winnt_auth_identity_opaque)
- [`PSEC_WINNT_AUTH_PACKED_CREDENTIALS`](#psec_winnt_auth_packed_credentials)
- [`PSEC_WINNT_AUTH_SHORT_VECTOR`](#psec_winnt_auth_short_vector)
- [`PSEC_WINNT_CREDUI_CONTEXT`](#psec_winnt_credui_context)
- [`PSEC_WINNT_CREDUI_CONTEXT_VECTOR`](#psec_winnt_credui_context_vector)
- [`PSecBuffer`](#psecbuffer)
- [`PSecBufferDesc`](#psecbufferdesc)
- [`PSecDelegationType`](#psecdelegationtype)
- [`PSecHandle`](#psechandle)
- [`PSecPkgContext_AccessToken`](#psecpkgcontext_accesstoken)
- [`PSecPkgContext_ApplicationProtocol`](#psecpkgcontext_applicationprotocol)
- [`PSecPkgContext_AuthorityA`](#psecpkgcontext_authoritya)
- [`PSecPkgContext_AuthorityW`](#psecpkgcontext_authorityw)
- [`PSecPkgContext_AuthzID`](#psecpkgcontext_authzid)
- [`PSecPkgContext_Bindings`](#psecpkgcontext_bindings)
- [`PSecPkgContext_ClientSpecifiedTarget`](#psecpkgcontext_clientspecifiedtarget)
- [`PSecPkgContext_CredInfo`](#psecpkgcontext_credinfo)
- [`PSecPkgContext_CredentialNameA`](#psecpkgcontext_credentialnamea)
- [`PSecPkgContext_CredentialNameW`](#psecpkgcontext_credentialnamew)
- [`PSecPkgContext_DatagramSizes`](#psecpkgcontext_datagramsizes)
- [`PSecPkgContext_DceInfo`](#psecpkgcontext_dceinfo)
- [`PSecPkgContext_Flags`](#psecpkgcontext_flags)
- [`PSecPkgContext_KeyInfoA`](#psecpkgcontext_keyinfoa)
- [`PSecPkgContext_KeyInfoW`](#psecpkgcontext_keyinfow)
- [`PSecPkgContext_LastClientTokenStatus`](#psecpkgcontext_lastclienttokenstatus)
- [`PSecPkgContext_Lifespan`](#psecpkgcontext_lifespan)
- [`PSecPkgContext_LogoffTime`](#psecpkgcontext_logofftime)
- [`PSecPkgContext_NamesA`](#psecpkgcontext_namesa)
- [`PSecPkgContext_NamesW`](#psecpkgcontext_namesw)
- [`PSecPkgContext_NativeNamesA`](#psecpkgcontext_nativenamesa)
- [`PSecPkgContext_NativeNamesW`](#psecpkgcontext_nativenamesw)
- [`PSecPkgContext_NegoKeys`](#psecpkgcontext_negokeys)
- [`PSecPkgContext_NegoPackageInfo`](#psecpkgcontext_negopackageinfo)
- [`PSecPkgContext_NegoStatus`](#psecpkgcontext_negostatus)
- [`PSecPkgContext_NegotiationInfoA`](#psecpkgcontext_negotiationinfoa)
- [`PSecPkgContext_NegotiationInfoW`](#psecpkgcontext_negotiationinfow)
- [`PSecPkgContext_PackageInfoA`](#psecpkgcontext_packageinfoa)
- [`PSecPkgContext_PackageInfoW`](#psecpkgcontext_packageinfow)
- [`PSecPkgContext_PasswordExpiry`](#psecpkgcontext_passwordexpiry)
- [`PSecPkgContext_ProtoInfoA`](#psecpkgcontext_protoinfoa)
- [`PSecPkgContext_ProtoInfoW`](#psecpkgcontext_protoinfow)
- [`PSecPkgContext_SessionKey`](#psecpkgcontext_sessionkey)
- [`PSecPkgContext_Sizes`](#psecpkgcontext_sizes)
- [`PSecPkgContext_StreamSizes`](#psecpkgcontext_streamsizes)
- [`PSecPkgContext_SubjectAttributes`](#psecpkgcontext_subjectattributes)
- [`PSecPkgContext_Target`](#psecpkgcontext_target)
- [`PSecPkgContext_TargetInformation`](#psecpkgcontext_targetinformation)
- [`PSecPkgContext_UserFlags`](#psecpkgcontext_userflags)
- [`PSecPkgCredentials_Cert`](#psecpkgcredentials_cert)
- [`PSecPkgCredentials_KdcProxySettingsW`](#psecpkgcredentials_kdcproxysettingsw)
- [`PSecPkgCredentials_NamesA`](#psecpkgcredentials_namesa)
- [`PSecPkgCredentials_NamesW`](#psecpkgcredentials_namesw)
- [`PSecPkgCredentials_SSIProviderA`](#psecpkgcredentials_ssiprovidera)
- [`PSecPkgCredentials_SSIProviderW`](#psecpkgcredentials_ssiproviderw)
- [`PSecPkgInfoA`](#psecpkginfoa)
- [`PSecPkgInfoW`](#psecpkginfow)
- [`PTimeStamp`](#ptimestamp)
- [`SECPKG_ATTR_LCT_STATUS`](#secpkg_attr_lct_status)
- [`SECPKG_CRED_CLASS`](#secpkg_cred_class)
- [`SECURITY_INTEGER`](#security_integer)
- [`SECURITY_STATUS`](#security_status)
- [`SEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT`](#sec_application_protocol_negotiation_ext)
- [`SEC_APPLICATION_PROTOCOL_NEGOTIATION_STATUS`](#sec_application_protocol_negotiation_status)
- [`SEC_CHAR`](#sec_char)
- [`SEC_GET_KEY_FN`](#sec_get_key_fn)
- [`SEC_WCHAR`](#sec_wchar)
- [`SecDelegationType`](#secdelegationtype)
- [`SecPkgContext_DatagramSizes`](#secpkgcontext_datagramsizes)
- [`TimeStamp`](#timestamp)

---

## winapi::shared::sspi::ACQUIRE_CREDENTIALS_HANDLE_FN_A

*Type Alias*: `Option<fn(...)>`



## winapi::shared::sspi::ACQUIRE_CREDENTIALS_HANDLE_FN_W

*Type Alias*: `Option<fn(...)>`



## winapi::shared::sspi::ADD_CREDENTIALS_FN_A

*Type Alias*: `Option<fn(...)>`



## winapi::shared::sspi::ADD_CREDENTIALS_FN_W

*Type Alias*: `Option<fn(...)>`



## winapi::shared::sspi::ASC_REQ_ALLOCATE_MEMORY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_ALLOW_CONTEXT_REPLAY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_ALLOW_MISSING_BINDINGS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_ALLOW_NON_USER_LOGONS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_ALLOW_NULL_SESSION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_CALL_LEVEL

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_CONFIDENTIALITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_CONNECTION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_DATAGRAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_DELEGATE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_EXTENDED_ERROR

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_FRAGMENT_SUPPLIED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_FRAGMENT_TO_FIT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_IDENTIFY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_INTEGRITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_LICENSING

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_MUTUAL_AUTH

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_NO_TOKEN

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_PROXY_BINDINGS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_REPLAY_DETECT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_SEQUENCE_DETECT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_SESSION_TICKET

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_STREAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_USE_DCE_STYLE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_REQ_USE_SESSION_KEY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_ALLOCATED_MEMORY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_ALLOW_CONTEXT_REPLAY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_ALLOW_NON_USER_LOGONS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_CALL_LEVEL

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_CONFIDENTIALITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_CONNECTION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_DATAGRAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_DELEGATE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_EXTENDED_ERROR

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_FRAGMENT_ONLY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_IDENTIFY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_INTEGRITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_LICENSING

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_MUTUAL_AUTH

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_NO_ADDITIONAL_TOKEN

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_NO_TOKEN

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_NULL_SESSION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_REPLAY_DETECT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_SEQUENCE_DETECT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_SESSION_TICKET

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_STREAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_THIRD_LEG_FAILED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_USED_DCE_STYLE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ASC_RET_USE_SESSION_KEY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::AcceptSecurityContext

*Function*

```rust
fn AcceptSecurityContext(phCredential: PCredHandle, phContext: PCtxtHandle, pInput: PSecBufferDesc, fContextReq: c_ulong, TargetDataRep: c_ulong, phNewContext: PCtxtHandle, pOutput: PSecBufferDesc, pfContextAttr: *mut c_ulong, ptsExpiry: PTimeStamp) -> SECURITY_STATUS
```



## winapi::shared::sspi::AcquireCredentialsHandleA

*Function*

```rust
fn AcquireCredentialsHandleA(pszPrincipal: LPSTR, pszPackage: LPSTR, fCredentialUse: c_ulong, pvLogonId: *mut c_void, pAuthData: *mut c_void, pGetKeyFn: SEC_GET_KEY_FN, pvGetKeyArgument: *mut c_void, phCredential: PCredHandle, ptsExpiry: PTimeStamp) -> SECURITY_STATUS
```



## winapi::shared::sspi::AcquireCredentialsHandleW

*Function*

```rust
fn AcquireCredentialsHandleW(pszPrincipal: LPWSTR, pszPackage: LPWSTR, fCredentialUse: c_ulong, pvLogonId: *mut c_void, pAuthData: *mut c_void, pGetKeyFn: SEC_GET_KEY_FN, pvGetKeyArgument: *mut c_void, phCredential: PCredHandle, ptsExpiry: PTimeStamp) -> SECURITY_STATUS
```



## winapi::shared::sspi::AddCredentialsA

*Function*

```rust
fn AddCredentialsA(hCredentials: PCredHandle, pszPrincipal: LPSTR, pszPackage: LPSTR, fCredentialUse: c_ulong, pAuthData: *mut c_void, pGetKeyFn: SEC_GET_KEY_FN, pvGetKeyArgument: *mut c_void, ptsExpiry: PTimeStamp) -> SECURITY_STATUS
```



## winapi::shared::sspi::AddCredentialsW

*Function*

```rust
fn AddCredentialsW(hCredentials: PCredHandle, pszPrincipal: LPWSTR, pszPackage: LPWSTR, fCredentialUse: c_ulong, pAuthData: *mut c_void, pGetKeyFn: SEC_GET_KEY_FN, pvGetKeyArgument: *mut c_void, ptsExpiry: PTimeStamp) -> SECURITY_STATUS
```



## winapi::shared::sspi::ApplyControlToken

*Function*

```rust
fn ApplyControlToken(phContext: PCtxtHandle, pInput: PSecBufferDesc) -> SECURITY_STATUS
```



## winapi::shared::sspi::CHANGE_PASSWORD_FN_A

*Type Alias*: `Option<fn(...)>`



## winapi::shared::sspi::CHANGE_PASSWORD_FN_W

*Type Alias*: `Option<fn(...)>`



## winapi::shared::sspi::CREDUIWIN_MARSHALED_CONTEXT

*Struct*

**Fields:**
- `StructureType: shared::guiddef::GUID`
- `cbHeaderLength: shared::minwindef::USHORT`
- `LogonId: um::winnt::LUID`
- `MarshaledDataType: shared::guiddef::GUID`
- `MarshaledDataOffset: shared::minwindef::ULONG`
- `MarshaledDataLength: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CREDUIWIN_MARSHALED_CONTEXT`



## winapi::shared::sspi::ChangeAccountPasswordA

*Function*

```rust
fn ChangeAccountPasswordA(pszPackageName: *mut SEC_CHAR, pszDomainName: *mut SEC_CHAR, pszAccountName: *mut SEC_CHAR, pszOldPassword: *mut SEC_CHAR, pszNewPassword: *mut SEC_CHAR, bImpersonating: BOOLEAN, dwReserved: c_ulong, pOutput: PSecBufferDesc) -> SECURITY_STATUS
```



## winapi::shared::sspi::ChangeAccountPasswordW

*Function*

```rust
fn ChangeAccountPasswordW(pszPackageName: *mut SEC_WCHAR, pszDomainName: *mut SEC_WCHAR, pszAccountName: *mut SEC_WCHAR, pszOldPassword: *mut SEC_WCHAR, pszNewPassword: *mut SEC_WCHAR, bImpersonating: BOOLEAN, dwReserved: c_ulong, pOutput: PSecBufferDesc) -> SECURITY_STATUS
```



## winapi::shared::sspi::CompleteAuthToken

*Function*

```rust
fn CompleteAuthToken(phContext: PCtxtHandle, pToken: PSecBufferDesc) -> SECURITY_STATUS
```



## winapi::shared::sspi::CredHandle

*Type Alias*: `SecHandle`



## winapi::shared::sspi::CtxtHandle

*Type Alias*: `SecHandle`



## winapi::shared::sspi::DecryptMessage

*Function*

```rust
fn DecryptMessage(phContext: PCtxtHandle, pMessage: PSecBufferDesc, MessageSeqNo: c_ulong, pfQOP: *mut c_ulong) -> SECURITY_STATUS
```



## winapi::shared::sspi::DeleteSecurityContext

*Function*

```rust
fn DeleteSecurityContext(phContext: PCtxtHandle) -> SECURITY_STATUS
```



## winapi::shared::sspi::EncryptMessage

*Function*

```rust
fn EncryptMessage(phContext: PCtxtHandle, fQOP: c_ulong, pMessage: PSecBufferDesc, MessageSeqNo: c_ulong) -> SECURITY_STATUS
```



## winapi::shared::sspi::EnumerateSecurityPackagesA

*Function*

```rust
fn EnumerateSecurityPackagesA(pcPackages: *mut c_ulong, ppPackageInfo: *mut PSecPkgInfoA) -> SECURITY_STATUS
```



## winapi::shared::sspi::EnumerateSecurityPackagesW

*Function*

```rust
fn EnumerateSecurityPackagesW(pcPackages: *mut c_ulong, ppPackageInfo: *mut PSecPkgInfoW) -> SECURITY_STATUS
```



## winapi::shared::sspi::ExportSecurityContext

*Function*

```rust
fn ExportSecurityContext(phContext: PCtxtHandle, fFlags: ULONG, pPackedContext: PSecBuffer, pToken: *mut *mut c_void) -> SECURITY_STATUS
```



## winapi::shared::sspi::FREE_CREDENTIALS_HANDLE_FN

*Type Alias*: `Option<fn(...)>`



## winapi::shared::sspi::FreeContextBuffer

*Function*

```rust
fn FreeContextBuffer(pvContextBuffer: PVOID) -> SECURITY_STATUS
```



## winapi::shared::sspi::FreeCredentialsHandle

*Function*

```rust
fn FreeCredentialsHandle(phCredential: PCredHandle) -> SECURITY_STATUS
```



## winapi::shared::sspi::ISC_REQ_ALLOCATE_MEMORY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_CALL_LEVEL

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_CONFIDENTIALITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_CONFIDENTIALITY_ONLY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_CONNECTION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_DATAGRAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_DELEGATE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_EXTENDED_ERROR

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_FORWARD_CREDENTIALS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_FRAGMENT_SUPPLIED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_FRAGMENT_TO_FIT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_IDENTIFY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_INTEGRITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_MANUAL_CRED_VALIDATION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_MUTUAL_AUTH

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_NO_INTEGRITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_NULL_SESSION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_PROMPT_FOR_CREDS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_REPLAY_DETECT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_RESERVED1

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_SEQUENCE_DETECT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_STREAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_UNVERIFIED_TARGET_NAME

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_USE_DCE_STYLE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_USE_HTTP_STYLE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_USE_SESSION_KEY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_REQ_USE_SUPPLIED_CREDS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_ALLOCATED_MEMORY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_CALL_LEVEL

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_CONFIDENTIALITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_CONFIDENTIALITY_ONLY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_CONNECTION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_DATAGRAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_DELEGATE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_EXTENDED_ERROR

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_FORWARD_CREDENTIALS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_FRAGMENT_ONLY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_IDENTIFY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_INTEGRITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_INTERMEDIATE_RETURN

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_MANUAL_CRED_VALIDATION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_MUTUAL_AUTH

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_NO_ADDITIONAL_TOKEN

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_NULL_SESSION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_REAUTHENTICATION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_REPLAY_DETECT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_RESERVED1

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_SEQUENCE_DETECT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_STREAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_USED_COLLECTED_CREDS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_USED_DCE_STYLE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_USED_HTTP_STYLE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_USED_SUPPLIED_CREDS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ISC_RET_USE_SESSION_KEY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::ImpersonateSecurityContext

*Function*

```rust
fn ImpersonateSecurityContext(phContext: PCtxtHandle) -> SECURITY_STATUS
```



## winapi::shared::sspi::ImportSecurityContextA

*Function*

```rust
fn ImportSecurityContextA(pszPackage: LPSTR, pPackedContext: PSecBuffer, Token: *mut c_void, phContext: PCtxtHandle) -> SECURITY_STATUS
```



## winapi::shared::sspi::ImportSecurityContextW

*Function*

```rust
fn ImportSecurityContextW(pszPackage: LPWSTR, pPackedContext: PSecBuffer, Token: *mut c_void, phContext: PCtxtHandle) -> SECURITY_STATUS
```



## winapi::shared::sspi::InitializeSecurityContextA

*Function*

```rust
fn InitializeSecurityContextA(phCredential: PCredHandle, phContext: PCtxtHandle, pszTargetName: *mut SEC_CHAR, fContextReq: c_ulong, Reserved1: c_ulong, TargetDataRep: c_ulong, pInput: PSecBufferDesc, Reserved2: c_ulong, phNewContext: PCtxtHandle, pOutput: PSecBufferDesc, pfContextAttr: *mut c_ulong, ptsExpiry: PTimeStamp) -> SECURITY_STATUS
```



## winapi::shared::sspi::InitializeSecurityContextW

*Function*

```rust
fn InitializeSecurityContextW(phCredential: PCredHandle, phContext: PCtxtHandle, pszTargetName: *mut SEC_WCHAR, fContextReq: c_ulong, Reserved1: c_ulong, TargetDataRep: c_ulong, pInput: PSecBufferDesc, Reserved2: c_ulong, phNewContext: PCtxtHandle, pOutput: PSecBufferDesc, pfContextAttr: *mut c_ulong, ptsExpiry: PTimeStamp) -> SECURITY_STATUS
```



## winapi::shared::sspi::KDC_PROXY_SETTINGS_FLAGS_FORCEPROXY

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::sspi::KDC_PROXY_SETTINGS_V1

*Constant*: `shared::minwindef::ULONG`



## winapi::shared::sspi::MAX_PROTOCOL_ID_SIZE

*Constant*: `usize`



## winapi::shared::sspi::MakeSignature

*Function*

```rust
fn MakeSignature(phContext: PCtxtHandle, fQOP: c_ulong, pMessage: PSecBufferDesc, MessageSeqNo: c_ulong) -> SECURITY_STATUS
```



## winapi::shared::sspi::PCREDUIWIN_MARSHALED_CONTEXT

*Type Alias*: `*mut CREDUIWIN_MARSHALED_CONTEXT`



## winapi::shared::sspi::PCredHandle

*Type Alias*: `PSecHandle`



## winapi::shared::sspi::PCtxtHandle

*Type Alias*: `PSecHandle`



## winapi::shared::sspi::PSECPKG_ATTR_LCT_STATUS

*Type Alias*: `*mut SECPKG_ATTR_LCT_STATUS`



## winapi::shared::sspi::PSECPKG_CRED_CLASS

*Type Alias*: `*mut SECPKG_CRED_CLASS`



## winapi::shared::sspi::PSECURITY_INTEGER

*Type Alias*: `*mut um::winnt::LARGE_INTEGER`



## winapi::shared::sspi::PSECURITY_STRING

*Type Alias*: `*mut SECURITY_STRING`



## winapi::shared::sspi::PSEC_APPLICATION_PROTOCOLS

*Type Alias*: `*mut SEC_APPLICATION_PROTOCOLS`



## winapi::shared::sspi::PSEC_APPLICATION_PROTOCOL_LIST

*Type Alias*: `*mut SEC_APPLICATION_PROTOCOL_LIST`



## winapi::shared::sspi::PSEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT

*Type Alias*: `*mut SEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT`



## winapi::shared::sspi::PSEC_APPLICATION_PROTOCOL_NEGOTIATION_STATUS

*Type Alias*: `*mut SEC_APPLICATION_PROTOCOL_NEGOTIATION_STATUS`



## winapi::shared::sspi::PSEC_CHANNEL_BINDINGS

*Type Alias*: `*mut SEC_CHANNEL_BINDINGS`



## winapi::shared::sspi::PSEC_NEGOTIATION_INFO

*Type Alias*: `*mut SEC_NEGOTIATION_INFO`



## winapi::shared::sspi::PSEC_WINNT_AUTH_BYTE_VECTOR

*Type Alias*: `*mut SEC_WINNT_AUTH_BYTE_VECTOR`



## winapi::shared::sspi::PSEC_WINNT_AUTH_CERTIFICATE_DATA

*Type Alias*: `*mut SEC_WINNT_AUTH_CERTIFICATE_DATA`



## winapi::shared::sspi::PSEC_WINNT_AUTH_DATA

*Type Alias*: `*mut SEC_WINNT_AUTH_DATA`



## winapi::shared::sspi::PSEC_WINNT_AUTH_DATA_PASSWORD

*Type Alias*: `*mut SEC_WINNT_AUTH_DATA_PASSWORD`



## winapi::shared::sspi::PSEC_WINNT_AUTH_IDENTITY_OPAQUE

*Type Alias*: `um::winnt::PVOID`



## winapi::shared::sspi::PSEC_WINNT_AUTH_PACKED_CREDENTIALS

*Type Alias*: `*mut SEC_WINNT_AUTH_PACKED_CREDENTIALS`



## winapi::shared::sspi::PSEC_WINNT_AUTH_SHORT_VECTOR

*Type Alias*: `*mut SEC_WINNT_AUTH_SHORT_VECTOR`



## winapi::shared::sspi::PSEC_WINNT_CREDUI_CONTEXT

*Type Alias*: `*mut SEC_WINNT_CREDUI_CONTEXT`



## winapi::shared::sspi::PSEC_WINNT_CREDUI_CONTEXT_VECTOR

*Type Alias*: `*mut SEC_WINNT_CREDUI_CONTEXT_VECTOR`



## winapi::shared::sspi::PSecBuffer

*Type Alias*: `*mut SecBuffer`



## winapi::shared::sspi::PSecBufferDesc

*Type Alias*: `*mut SecBufferDesc`



## winapi::shared::sspi::PSecDelegationType

*Type Alias*: `*mut SecDelegationType`



## winapi::shared::sspi::PSecHandle

*Type Alias*: `*mut SecHandle`



## winapi::shared::sspi::PSecPkgContext_AccessToken

*Type Alias*: `*mut SecPkgContext_AccessToken`



## winapi::shared::sspi::PSecPkgContext_ApplicationProtocol

*Type Alias*: `*mut SecPkgContext_ApplicationProtocol`



## winapi::shared::sspi::PSecPkgContext_AuthorityA

*Type Alias*: `*mut SecPkgContext_AuthorityA`



## winapi::shared::sspi::PSecPkgContext_AuthorityW

*Type Alias*: `*mut SecPkgContext_AuthorityW`



## winapi::shared::sspi::PSecPkgContext_AuthzID

*Type Alias*: `*mut SecPkgContext_AuthzID`



## winapi::shared::sspi::PSecPkgContext_Bindings

*Type Alias*: `*mut SecPkgContext_Bindings`



## winapi::shared::sspi::PSecPkgContext_ClientSpecifiedTarget

*Type Alias*: `*mut SecPkgContext_ClientSpecifiedTarget`



## winapi::shared::sspi::PSecPkgContext_CredInfo

*Type Alias*: `*mut SecPkgContext_CredInfo`



## winapi::shared::sspi::PSecPkgContext_CredentialNameA

*Type Alias*: `*mut SecPkgContext_CredentialNameA`



## winapi::shared::sspi::PSecPkgContext_CredentialNameW

*Type Alias*: `*mut SecPkgContext_CredentialNameW`



## winapi::shared::sspi::PSecPkgContext_DatagramSizes

*Type Alias*: `PSecPkgContext_StreamSizes`



## winapi::shared::sspi::PSecPkgContext_DceInfo

*Type Alias*: `*mut SecPkgContext_DceInfo`



## winapi::shared::sspi::PSecPkgContext_Flags

*Type Alias*: `*mut SecPkgContext_Flags`



## winapi::shared::sspi::PSecPkgContext_KeyInfoA

*Type Alias*: `*mut SecPkgContext_KeyInfoA`



## winapi::shared::sspi::PSecPkgContext_KeyInfoW

*Type Alias*: `*mut SecPkgContext_KeyInfoW`



## winapi::shared::sspi::PSecPkgContext_LastClientTokenStatus

*Type Alias*: `*mut SecPkgContext_LastClientTokenStatus`



## winapi::shared::sspi::PSecPkgContext_Lifespan

*Type Alias*: `*mut SecPkgContext_Lifespan`



## winapi::shared::sspi::PSecPkgContext_LogoffTime

*Type Alias*: `*mut SecPkgContext_LogoffTime`



## winapi::shared::sspi::PSecPkgContext_NamesA

*Type Alias*: `*mut SecPkgContext_NamesA`



## winapi::shared::sspi::PSecPkgContext_NamesW

*Type Alias*: `*mut SecPkgContext_NamesW`



## winapi::shared::sspi::PSecPkgContext_NativeNamesA

*Type Alias*: `*mut SecPkgContext_NativeNamesA`



## winapi::shared::sspi::PSecPkgContext_NativeNamesW

*Type Alias*: `*mut SecPkgContext_NativeNamesW`



## winapi::shared::sspi::PSecPkgContext_NegoKeys

*Type Alias*: `*mut SecPkgContext_NegoKeys`



## winapi::shared::sspi::PSecPkgContext_NegoPackageInfo

*Type Alias*: `*mut SecPkgContext_NegoPackageInfo`



## winapi::shared::sspi::PSecPkgContext_NegoStatus

*Type Alias*: `*mut SecPkgContext_NegoStatus`



## winapi::shared::sspi::PSecPkgContext_NegotiationInfoA

*Type Alias*: `*mut SecPkgContext_NegotiationInfoA`



## winapi::shared::sspi::PSecPkgContext_NegotiationInfoW

*Type Alias*: `*mut SecPkgContext_NegotiationInfoW`



## winapi::shared::sspi::PSecPkgContext_PackageInfoA

*Type Alias*: `*mut SecPkgContext_PackageInfoA`



## winapi::shared::sspi::PSecPkgContext_PackageInfoW

*Type Alias*: `*mut SecPkgContext_PackageInfoW`



## winapi::shared::sspi::PSecPkgContext_PasswordExpiry

*Type Alias*: `*mut SecPkgContext_PasswordExpiry`



## winapi::shared::sspi::PSecPkgContext_ProtoInfoA

*Type Alias*: `*mut SecPkgContext_ProtoInfoA`



## winapi::shared::sspi::PSecPkgContext_ProtoInfoW

*Type Alias*: `*mut SecPkgContext_ProtoInfoW`



## winapi::shared::sspi::PSecPkgContext_SessionKey

*Type Alias*: `*mut SecPkgContext_SessionKey`



## winapi::shared::sspi::PSecPkgContext_Sizes

*Type Alias*: `*mut SecPkgContext_Sizes`



## winapi::shared::sspi::PSecPkgContext_StreamSizes

*Type Alias*: `*mut SecPkgContext_StreamSizes`



## winapi::shared::sspi::PSecPkgContext_SubjectAttributes

*Type Alias*: `*mut SecPkgContext_SubjectAttributes`



## winapi::shared::sspi::PSecPkgContext_Target

*Type Alias*: `*mut SecPkgContext_Target`



## winapi::shared::sspi::PSecPkgContext_TargetInformation

*Type Alias*: `*mut SecPkgContext_TargetInformation`



## winapi::shared::sspi::PSecPkgContext_UserFlags

*Type Alias*: `*mut SecPkgContext_UserFlags`



## winapi::shared::sspi::PSecPkgCredentials_Cert

*Type Alias*: `*mut SecPkgCredentials_Cert`



## winapi::shared::sspi::PSecPkgCredentials_KdcProxySettingsW

*Type Alias*: `*mut SecPkgCredentials_KdcProxySettingsW`



## winapi::shared::sspi::PSecPkgCredentials_NamesA

*Type Alias*: `*mut SecPkgCredentials_NamesA`



## winapi::shared::sspi::PSecPkgCredentials_NamesW

*Type Alias*: `*mut SecPkgCredentials_NamesW`



## winapi::shared::sspi::PSecPkgCredentials_SSIProviderA

*Type Alias*: `*mut SecPkgCredentials_SSIProviderA`



## winapi::shared::sspi::PSecPkgCredentials_SSIProviderW

*Type Alias*: `*mut SecPkgCredentials_SSIProviderW`



## winapi::shared::sspi::PSecPkgInfoA

*Type Alias*: `*mut SecPkgInfoA`



## winapi::shared::sspi::PSecPkgInfoW

*Type Alias*: `*mut SecPkgInfoW`



## winapi::shared::sspi::PTimeStamp

*Type Alias*: `*mut SECURITY_INTEGER`



## winapi::shared::sspi::QueryContextAttributesA

*Function*

```rust
fn QueryContextAttributesA(phContext: PCtxtHandle, ulAttribute: c_ulong, pBuffer: *mut c_void) -> SECURITY_STATUS
```



## winapi::shared::sspi::QueryContextAttributesW

*Function*

```rust
fn QueryContextAttributesW(phContext: PCtxtHandle, ulAttribute: c_ulong, pBuffer: *mut c_void) -> SECURITY_STATUS
```



## winapi::shared::sspi::QueryCredentialsAttributesA

*Function*

```rust
fn QueryCredentialsAttributesA(phCredential: PCredHandle, ulAttribute: c_ulong, pBuffer: *mut c_void) -> SECURITY_STATUS
```



## winapi::shared::sspi::QueryCredentialsAttributesW

*Function*

```rust
fn QueryCredentialsAttributesW(phCredential: PCredHandle, ulAttribute: c_ulong, pBuffer: *mut c_void) -> SECURITY_STATUS
```



## winapi::shared::sspi::QuerySecurityContextToken

*Function*

```rust
fn QuerySecurityContextToken(phContext: PCtxtHandle, Token: *mut *mut c_void) -> SECURITY_STATUS
```



## winapi::shared::sspi::QuerySecurityPackageInfoA

*Function*

```rust
fn QuerySecurityPackageInfoA(pszPackageName: LPSTR, ppPackageInfo: *mut PSecPkgInfoA) -> SECURITY_STATUS
```



## winapi::shared::sspi::QuerySecurityPackageInfoW

*Function*

```rust
fn QuerySecurityPackageInfoW(pszPackageName: LPWSTR, ppPackageInfo: *mut PSecPkgInfoW) -> SECURITY_STATUS
```



## winapi::shared::sspi::RevertSecurityContext

*Function*

```rust
fn RevertSecurityContext(phContext: PCtxtHandle) -> SECURITY_STATUS
```



## winapi::shared::sspi::SECBUFFER_ALERT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_APPLICATION_PROTOCOLS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_ATTRMASK

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_CHANGE_PASS_RESPONSE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_CHANNEL_BINDINGS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_DATA

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_EMPTY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_EXTRA

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_MECHLIST

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_MECHLIST_SIGNATURE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_MISSING

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_NEGOTIATION_INFO

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_PADDING

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_PKG_PARAMS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_READONLY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_READONLY_WITH_CHECKSUM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_RESERVED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_STREAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_STREAM_HEADER

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_STREAM_TRAILER

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_TARGET

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_TARGET_HOST

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_TOKEN

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECBUFFER_VERSION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_ACCESS_TOKEN

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_APPLICATION_PROTOCOL

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_AUTHENTICATION_ID

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_AUTHORITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_CLIENT_SPECIFIED_TARGET

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_CONTEXT_DELETED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_CREDENTIAL_NAME

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_DATAGRAM_SIZES

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_DCE_INFO

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_DTLS_MTU

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_ENDPOINT_BINDINGS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_FLAGS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_KEY_INFO

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_LAST_CLIENT_TOKEN_STATUS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_LCT_STATUS

*Type Alias*: `u32`



## winapi::shared::sspi::SECPKG_ATTR_LIFESPAN

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_LOGOFF_TIME

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_NAMES

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_NATIVE_NAMES

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_NEGOTIATION_INFO

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_NEGO_INFO_FLAG_NO_KERBEROS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_NEGO_INFO_FLAG_NO_NTLM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_NEGO_KEYS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_NEGO_PKG_INFO

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_NEGO_STATUS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_PACKAGE_INFO

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_PASSWORD_EXPIRY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_PROMPTING_NEEDED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_PROTO_INFO

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_SESSION_KEY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_SIZES

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_STREAM_SIZES

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_SUBJECT_SECURITY_ATTRIBUTES

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_TARGET

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_TARGET_INFORMATION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_UNIQUE_BINDINGS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_USER_FLAGS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ATTR_USE_VALIDATED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CALLFLAGS_APPCONTAINER

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CALLFLAGS_APPCONTAINER_AUTHCAPABLE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CALLFLAGS_FORCE_SUPPLIED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CONTEXT_EXPORT_DELETE_OLD

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CONTEXT_EXPORT_RESET_NEW

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CONTEXT_EXPORT_TO_KERNEL

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_ATTR_CERT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_ATTR_KDC_PROXY_SETTINGS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_ATTR_NAMES

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_ATTR_SSI_PROVIDER

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_AUTOLOGON_RESTRICTED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_BOTH

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_CLASS

*Type Alias*: `u32`



## winapi::shared::sspi::SECPKG_CRED_DEFAULT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_INBOUND

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_OUTBOUND

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_PROCESS_POLICY_ONLY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_CRED_RESERVED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_ACCEPT_WIN32_NAME

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_APPCONTAINER_CHECKS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_APPCONTAINER_PASSTHROUGH

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_ASCII_BUFFERS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_CLIENT_ONLY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_CONNECTION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_DATAGRAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_DELEGATION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_EXTENDED_ERROR

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_FRAGMENT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_GSS_COMPATIBLE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_IMPERSONATION

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_INTEGRITY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_LOGON

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_MULTI_REQUIRED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_MUTUAL_AUTH

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_NEGOTIABLE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_NEGOTIABLE2

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_NEGO_EXTENDER

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_PRIVACY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_READONLY_WITH_CHECKSUM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_RESTRICTED_TOKENS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_STREAM

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_FLAG_TOKEN_ONLY

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_ID_NONE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_NEGOTIATION_COMPLETE

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_NEGOTIATION_DIRECT

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_NEGOTIATION_IN_PROGRESS

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_NEGOTIATION_OPTIMISTIC

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECPKG_NEGOTIATION_TRY_MULTICRED

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECURITY_INTEGER

*Type Alias*: `um::winnt::LARGE_INTEGER`



## winapi::shared::sspi::SECURITY_NATIVE_DREP

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECURITY_NETWORK_DREP

*Constant*: `ctypes::c_ulong`



## winapi::shared::sspi::SECURITY_STATUS

*Type Alias*: `um::winnt::LONG`



## winapi::shared::sspi::SECURITY_STRING

*Struct*

**Fields:**
- `Length: ctypes::c_ushort`
- `MaximumLength: ctypes::c_ushort`
- `Buffer: *mut ctypes::c_ushort`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECURITY_STRING`



## winapi::shared::sspi::SEC_APPLICATION_PROTOCOLS

*Struct*

**Fields:**
- `ProtocolListsSize: ctypes::c_ulong`
- `ProtocolLists: [SEC_APPLICATION_PROTOCOL_LIST; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_APPLICATION_PROTOCOLS`



## winapi::shared::sspi::SEC_APPLICATION_PROTOCOL_LIST

*Struct*

**Fields:**
- `ProtoNegoExt: SEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT`
- `ProtocolListSize: ctypes::c_ushort`
- `ProtocolList: [ctypes::c_uchar; 0]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_APPLICATION_PROTOCOL_LIST`



## winapi::shared::sspi::SEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT

*Type Alias*: `u32`



## winapi::shared::sspi::SEC_APPLICATION_PROTOCOL_NEGOTIATION_STATUS

*Type Alias*: `u32`



## winapi::shared::sspi::SEC_CHANNEL_BINDINGS

*Struct*

**Fields:**
- `dwInitiatorAddrType: ctypes::c_ulong`
- `cbInitiatorLength: ctypes::c_ulong`
- `dwInitiatorOffset: ctypes::c_ulong`
- `dwAcceptorAddrType: ctypes::c_ulong`
- `cbAcceptorLength: ctypes::c_ulong`
- `dwAcceptorOffset: ctypes::c_ulong`
- `cbApplicationDataLength: ctypes::c_ulong`
- `dwApplicationDataOffset: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_CHANNEL_BINDINGS`



## winapi::shared::sspi::SEC_CHAR

*Type Alias*: `um::winnt::CHAR`



## winapi::shared::sspi::SEC_DELETED_HANDLE

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::shared::sspi::SEC_GET_KEY_FN

*Type Alias*: `Option<fn(...)>`



## winapi::shared::sspi::SEC_NEGOTIATION_INFO

*Struct*

**Fields:**
- `Size: ctypes::c_ulong`
- `NameLength: ctypes::c_ulong`
- `Name: *mut SEC_WCHAR`
- `Reserved: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_NEGOTIATION_INFO`



## winapi::shared::sspi::SEC_WCHAR

*Type Alias*: `um::winnt::WCHAR`



## winapi::shared::sspi::SEC_WINNT_AUTH_BYTE_VECTOR

*Struct*

**Fields:**
- `ByteArrayOffset: ctypes::c_ulong`
- `ByteArrayLength: ctypes::c_ushort`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_WINNT_AUTH_BYTE_VECTOR`



## winapi::shared::sspi::SEC_WINNT_AUTH_CERTIFICATE_DATA

*Struct*

**Fields:**
- `cbHeaderLength: ctypes::c_ushort`
- `cbStructureLength: ctypes::c_ushort`
- `Certificate: SEC_WINNT_AUTH_BYTE_VECTOR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_WINNT_AUTH_CERTIFICATE_DATA`



## winapi::shared::sspi::SEC_WINNT_AUTH_DATA

*Struct*

**Fields:**
- `CredType: shared::guiddef::GUID`
- `CredData: SEC_WINNT_AUTH_BYTE_VECTOR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_WINNT_AUTH_DATA`



## winapi::shared::sspi::SEC_WINNT_AUTH_DATA_PASSWORD

*Struct*

**Fields:**
- `UnicodePassword: SEC_WINNT_AUTH_BYTE_VECTOR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_WINNT_AUTH_DATA_PASSWORD`



## winapi::shared::sspi::SEC_WINNT_AUTH_DATA_TYPE_CERT

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::shared::sspi::SEC_WINNT_AUTH_DATA_TYPE_CSP_DATA

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::shared::sspi::SEC_WINNT_AUTH_DATA_TYPE_PASSWORD

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::shared::sspi::SEC_WINNT_AUTH_PACKED_CREDENTIALS

*Struct*

**Fields:**
- `cbHeaderLength: ctypes::c_ushort`
- `cbStructureLength: ctypes::c_ushort`
- `AuthData: SEC_WINNT_AUTH_DATA`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_WINNT_AUTH_PACKED_CREDENTIALS`



## winapi::shared::sspi::SEC_WINNT_AUTH_SHORT_VECTOR

*Struct*

**Fields:**
- `ShortArrayOffset: shared::minwindef::ULONG`
- `ShortArrayCount: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_WINNT_AUTH_SHORT_VECTOR`



## winapi::shared::sspi::SEC_WINNT_CREDUI_CONTEXT

*Struct*

**Fields:**
- `cbHeaderLength: shared::minwindef::USHORT`
- `CredUIContextHandle: um::winnt::HANDLE`
- `UIInfo: um::wincred::PCREDUI_INFOW`
- `dwAuthError: shared::minwindef::ULONG`
- `pInputAuthIdentity: PSEC_WINNT_AUTH_IDENTITY_OPAQUE`
- `TargetName: um::subauth::PUNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_WINNT_CREDUI_CONTEXT`



## winapi::shared::sspi::SEC_WINNT_CREDUI_CONTEXT_VECTOR

*Struct*

**Fields:**
- `CredUIContextArrayOffset: shared::minwindef::ULONG`
- `CredUIContextCount: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SEC_WINNT_CREDUI_CONTEXT_VECTOR`



## winapi::shared::sspi::SecApplicationProtocolNegotiationExt_ALPN

*Constant*: `SEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT`



## winapi::shared::sspi::SecApplicationProtocolNegotiationExt_NPN

*Constant*: `SEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT`



## winapi::shared::sspi::SecApplicationProtocolNegotiationExt_None

*Constant*: `SEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT`



## winapi::shared::sspi::SecApplicationProtocolNegotiationStatus_None

*Constant*: `SEC_APPLICATION_PROTOCOL_NEGOTIATION_STATUS`



## winapi::shared::sspi::SecApplicationProtocolNegotiationStatus_SelectedClientOnly

*Constant*: `SEC_APPLICATION_PROTOCOL_NEGOTIATION_STATUS`



## winapi::shared::sspi::SecApplicationProtocolNegotiationStatus_Success

*Constant*: `SEC_APPLICATION_PROTOCOL_NEGOTIATION_STATUS`



## winapi::shared::sspi::SecBuffer

*Struct*

**Fields:**
- `cbBuffer: ctypes::c_ulong`
- `BufferType: ctypes::c_ulong`
- `pvBuffer: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecBuffer`



## winapi::shared::sspi::SecBufferDesc

*Struct*

**Fields:**
- `ulVersion: ctypes::c_ulong`
- `cBuffers: ctypes::c_ulong`
- `pBuffers: PSecBuffer`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecBufferDesc`



## winapi::shared::sspi::SecDelegationType

*Type Alias*: `u32`



## winapi::shared::sspi::SecDirectory

*Constant*: `SecDelegationType`



## winapi::shared::sspi::SecFull

*Constant*: `SecDelegationType`



## winapi::shared::sspi::SecHandle

*Struct*

**Fields:**
- `dwLower: shared::basetsd::ULONG_PTR`
- `dwUpper: shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecHandle`



## winapi::shared::sspi::SecObject

*Constant*: `SecDelegationType`



## winapi::shared::sspi::SecPkgAttrLastClientTokenMaybe

*Constant*: `SECPKG_ATTR_LCT_STATUS`



## winapi::shared::sspi::SecPkgAttrLastClientTokenNo

*Constant*: `SECPKG_ATTR_LCT_STATUS`



## winapi::shared::sspi::SecPkgAttrLastClientTokenYes

*Constant*: `SECPKG_ATTR_LCT_STATUS`



## winapi::shared::sspi::SecPkgContext_AccessToken

*Struct*

**Fields:**
- `AccessToken: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_AccessToken`



## winapi::shared::sspi::SecPkgContext_ApplicationProtocol

*Struct*

**Fields:**
- `ProtoNegoStatus: SEC_APPLICATION_PROTOCOL_NEGOTIATION_STATUS`
- `ProtoNegoExt: SEC_APPLICATION_PROTOCOL_NEGOTIATION_EXT`
- `ProtocolIdSize: ctypes::c_uchar`
- `ProtocolId: [ctypes::c_uchar; 255]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_ApplicationProtocol`



## winapi::shared::sspi::SecPkgContext_AuthorityA

*Struct*

**Fields:**
- `sAuthorityName: *mut SEC_CHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_AuthorityA`



## winapi::shared::sspi::SecPkgContext_AuthorityW

*Struct*

**Fields:**
- `sAuthorityName: *mut SEC_WCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_AuthorityW`



## winapi::shared::sspi::SecPkgContext_AuthzID

*Struct*

**Fields:**
- `AuthzIDLength: ctypes::c_ulong`
- `AuthzID: *mut ctypes::c_char`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_AuthzID`



## winapi::shared::sspi::SecPkgContext_Bindings

*Struct*

**Fields:**
- `BindingsLength: ctypes::c_ulong`
- `Bindings: *mut SEC_CHANNEL_BINDINGS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_Bindings`



## winapi::shared::sspi::SecPkgContext_ClientSpecifiedTarget

*Struct*

**Fields:**
- `sTargetName: *mut SEC_WCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_ClientSpecifiedTarget`



## winapi::shared::sspi::SecPkgContext_CredInfo

*Struct*

**Fields:**
- `CredClass: SECPKG_CRED_CLASS`
- `IsPromptingNeeded: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_CredInfo`



## winapi::shared::sspi::SecPkgContext_CredentialNameA

*Struct*

**Fields:**
- `CredentialType: ctypes::c_ulong`
- `sCredentialName: *mut SEC_CHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_CredentialNameA`



## winapi::shared::sspi::SecPkgContext_CredentialNameW

*Struct*

**Fields:**
- `CredentialType: ctypes::c_ulong`
- `sCredentialName: *mut SEC_WCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_CredentialNameW`



## winapi::shared::sspi::SecPkgContext_DatagramSizes

*Type Alias*: `SecPkgContext_StreamSizes`



## winapi::shared::sspi::SecPkgContext_DceInfo

*Struct*

**Fields:**
- `AuthzSvc: ctypes::c_ulong`
- `pPac: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_DceInfo`



## winapi::shared::sspi::SecPkgContext_Flags

*Struct*

**Fields:**
- `Flags: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_Flags`



## winapi::shared::sspi::SecPkgContext_KeyInfoA

*Struct*

**Fields:**
- `sSignatureAlgorithmName: *mut SEC_CHAR`
- `sEncryptAlgorithmName: *mut SEC_CHAR`
- `KeySize: ctypes::c_ulong`
- `SignatureAlgorithm: ctypes::c_ulong`
- `EncryptAlgorithm: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_KeyInfoA`



## winapi::shared::sspi::SecPkgContext_KeyInfoW

*Struct*

**Fields:**
- `sSignatureAlgorithmName: *mut SEC_WCHAR`
- `sEncryptAlgorithmName: *mut SEC_WCHAR`
- `KeySize: ctypes::c_ulong`
- `SignatureAlgorithm: ctypes::c_ulong`
- `EncryptAlgorithm: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_KeyInfoW`



## winapi::shared::sspi::SecPkgContext_LastClientTokenStatus

*Struct*

**Fields:**
- `LastClientTokenStatus: SECPKG_ATTR_LCT_STATUS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_LastClientTokenStatus`



## winapi::shared::sspi::SecPkgContext_Lifespan

*Struct*

**Fields:**
- `tsStart: TimeStamp`
- `tsExpiry: TimeStamp`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_Lifespan`



## winapi::shared::sspi::SecPkgContext_LogoffTime

*Struct*

**Fields:**
- `tsLogoffTime: TimeStamp`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_LogoffTime`



## winapi::shared::sspi::SecPkgContext_NamesA

*Struct*

**Fields:**
- `sUserName: *mut SEC_CHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_NamesA`



## winapi::shared::sspi::SecPkgContext_NamesW

*Struct*

**Fields:**
- `sUserName: *mut SEC_WCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_NamesW`



## winapi::shared::sspi::SecPkgContext_NativeNamesA

*Struct*

**Fields:**
- `sClientName: *mut SEC_CHAR`
- `sServerName: *mut SEC_CHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_NativeNamesA`



## winapi::shared::sspi::SecPkgContext_NativeNamesW

*Struct*

**Fields:**
- `sClientName: *mut SEC_WCHAR`
- `sServerName: *mut SEC_WCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_NativeNamesW`



## winapi::shared::sspi::SecPkgContext_NegoKeys

*Struct*

**Fields:**
- `KeyType: ctypes::c_ulong`
- `KeyLength: ctypes::c_ushort`
- `KeyValue: *mut ctypes::c_uchar`
- `VerifyKeyType: ctypes::c_ulong`
- `VerifyKeyLength: ctypes::c_ushort`
- `VerifyKeyValue: *mut ctypes::c_uchar`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_NegoKeys`



## winapi::shared::sspi::SecPkgContext_NegoPackageInfo

*Struct*

**Fields:**
- `PackageMask: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_NegoPackageInfo`



## winapi::shared::sspi::SecPkgContext_NegoStatus

*Struct*

**Fields:**
- `LastStatus: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_NegoStatus`



## winapi::shared::sspi::SecPkgContext_NegotiationInfoA

*Struct*

**Fields:**
- `PackageInfo: PSecPkgInfoA`
- `NegotiationState: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_NegotiationInfoA`



## winapi::shared::sspi::SecPkgContext_NegotiationInfoW

*Struct*

**Fields:**
- `PackageInfo: PSecPkgInfoW`
- `NegotiationState: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_NegotiationInfoW`



## winapi::shared::sspi::SecPkgContext_PackageInfoA

*Struct*

**Fields:**
- `PackageInfo: PSecPkgInfoA`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_PackageInfoA`



## winapi::shared::sspi::SecPkgContext_PackageInfoW

*Struct*

**Fields:**
- `PackageInfo: PSecPkgInfoW`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_PackageInfoW`



## winapi::shared::sspi::SecPkgContext_PasswordExpiry

*Struct*

**Fields:**
- `tsPasswordExpires: TimeStamp`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_PasswordExpiry`



## winapi::shared::sspi::SecPkgContext_ProtoInfoA

*Struct*

**Fields:**
- `sProtocolName: *mut SEC_CHAR`
- `majorVersion: ctypes::c_ulong`
- `minorVersion: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_ProtoInfoA`



## winapi::shared::sspi::SecPkgContext_ProtoInfoW

*Struct*

**Fields:**
- `sProtocolName: *mut SEC_WCHAR`
- `majorVersion: ctypes::c_ulong`
- `minorVersion: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_ProtoInfoW`



## winapi::shared::sspi::SecPkgContext_SessionKey

*Struct*

**Fields:**
- `SessionKeyLength: ctypes::c_ulong`
- `SessionKey: *mut ctypes::c_uchar`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_SessionKey`



## winapi::shared::sspi::SecPkgContext_Sizes

*Struct*

**Fields:**
- `cbMaxToken: ctypes::c_ulong`
- `cbMaxSignature: ctypes::c_ulong`
- `cbBlockSize: ctypes::c_ulong`
- `cbSecurityTrailer: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_Sizes`



## winapi::shared::sspi::SecPkgContext_StreamSizes

*Struct*

**Fields:**
- `cbHeader: ctypes::c_ulong`
- `cbTrailer: ctypes::c_ulong`
- `cbMaximumMessage: ctypes::c_ulong`
- `cBuffers: ctypes::c_ulong`
- `cbBlockSize: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_StreamSizes`



## winapi::shared::sspi::SecPkgContext_SubjectAttributes

*Struct*

**Fields:**
- `AttributeInfo: *mut ctypes::c_void`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_SubjectAttributes`



## winapi::shared::sspi::SecPkgContext_Target

*Struct*

**Fields:**
- `TargetLength: ctypes::c_ulong`
- `Target: *mut ctypes::c_char`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_Target`



## winapi::shared::sspi::SecPkgContext_TargetInformation

*Struct*

**Fields:**
- `MarshalledTargetInfoLength: ctypes::c_ulong`
- `MarshalledTargetInfo: *mut ctypes::c_uchar`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_TargetInformation`



## winapi::shared::sspi::SecPkgContext_UserFlags

*Struct*

**Fields:**
- `UserFlags: ctypes::c_ulong`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgContext_UserFlags`



## winapi::shared::sspi::SecPkgCredClass_Ephemeral

*Constant*: `SECPKG_CRED_CLASS`



## winapi::shared::sspi::SecPkgCredClass_Explicit

*Constant*: `SECPKG_CRED_CLASS`



## winapi::shared::sspi::SecPkgCredClass_None

*Constant*: `SECPKG_CRED_CLASS`



## winapi::shared::sspi::SecPkgCredClass_PersistedGeneric

*Constant*: `SECPKG_CRED_CLASS`



## winapi::shared::sspi::SecPkgCredClass_PersistedSpecific

*Constant*: `SECPKG_CRED_CLASS`



## winapi::shared::sspi::SecPkgCredentials_Cert

*Struct*

**Fields:**
- `EncodedCertSize: ctypes::c_ulong`
- `EncodedCert: *mut ctypes::c_uchar`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgCredentials_Cert`



## winapi::shared::sspi::SecPkgCredentials_KdcProxySettingsW

*Struct*

**Fields:**
- `Version: shared::minwindef::ULONG`
- `Flags: shared::minwindef::ULONG`
- `ProxyServerOffset: shared::minwindef::USHORT`
- `ProxyServerLength: shared::minwindef::USHORT`
- `ClientTlsCredOffset: shared::minwindef::USHORT`
- `ClientTlsCredLength: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgCredentials_KdcProxySettingsW`



## winapi::shared::sspi::SecPkgCredentials_NamesA

*Struct*

**Fields:**
- `sUserName: *mut SEC_CHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgCredentials_NamesA`



## winapi::shared::sspi::SecPkgCredentials_NamesW

*Struct*

**Fields:**
- `sUserName: *mut SEC_WCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgCredentials_NamesW`



## winapi::shared::sspi::SecPkgCredentials_SSIProviderA

*Struct*

**Fields:**
- `sProviderName: *mut SEC_CHAR`
- `ProviderInfoLength: ctypes::c_ulong`
- `ProviderInfo: *mut ctypes::c_char`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgCredentials_SSIProviderA`



## winapi::shared::sspi::SecPkgCredentials_SSIProviderW

*Struct*

**Fields:**
- `sProviderName: *mut SEC_WCHAR`
- `ProviderInfoLength: ctypes::c_ulong`
- `ProviderInfo: *mut ctypes::c_char`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgCredentials_SSIProviderW`



## winapi::shared::sspi::SecPkgInfoA

*Struct*

**Fields:**
- `fCapabilities: ctypes::c_ulong`
- `wVersion: ctypes::c_ushort`
- `wRPCID: ctypes::c_ushort`
- `cbMaxToken: ctypes::c_ulong`
- `Name: *mut SEC_CHAR`
- `Comment: *mut SEC_CHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgInfoA`



## winapi::shared::sspi::SecPkgInfoW

*Struct*

**Fields:**
- `fCapabilities: ctypes::c_ulong`
- `wVersion: ctypes::c_ushort`
- `wRPCID: ctypes::c_ushort`
- `cbMaxToken: ctypes::c_ulong`
- `Name: *mut SEC_WCHAR`
- `Comment: *mut SEC_WCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SecPkgInfoW`



## winapi::shared::sspi::SecService

*Constant*: `SecDelegationType`



## winapi::shared::sspi::SecTree

*Constant*: `SecDelegationType`



## winapi::shared::sspi::SetContextAttributesA

*Function*

```rust
fn SetContextAttributesA(phContext: PCtxtHandle, ulAttribute: c_ulong, pBuffer: *mut c_void, cbBuffer: c_ulong) -> SECURITY_STATUS
```



## winapi::shared::sspi::SetContextAttributesW

*Function*

```rust
fn SetContextAttributesW(phContext: PCtxtHandle, ulAttribute: c_ulong, pBuffer: *mut c_void, cbBuffer: c_ulong) -> SECURITY_STATUS
```



## winapi::shared::sspi::SetCredentialsAttributesA

*Function*

```rust
fn SetCredentialsAttributesA(phCredential: PCredHandle, ulAttribute: c_ulong, pBuffer: *mut c_void, cbBuffer: c_ulong) -> SECURITY_STATUS
```



## winapi::shared::sspi::SetCredentialsAttributesW

*Function*

```rust
fn SetCredentialsAttributesW(phCredential: PCredHandle, ulAttribute: c_ulong, pBuffer: *mut c_void, cbBuffer: c_ulong) -> SECURITY_STATUS
```



## winapi::shared::sspi::SspiGetCredUIContext

*Function*

```rust
fn SspiGetCredUIContext(ContextHandle: HANDLE, CredType: *mut GUID, LogonId: *mut LUID, CredUIContexts: *mut PSEC_WINNT_CREDUI_CONTEXT_VECTOR, TokenHandle: *mut HANDLE) -> SECURITY_STATUS
```



## winapi::shared::sspi::SspiIsPromptingNeeded

*Function*

```rust
fn SspiIsPromptingNeeded(ErrorOrNtStatus: c_ulong) -> BOOLEAN
```



## winapi::shared::sspi::SspiPromptForCredentialsA

*Function*

```rust
fn SspiPromptForCredentialsA(pszTargetName: PCSTR, pUiInfo: PCREDUI_INFOA, dwAuthError: c_ulong, pszPackage: PCSTR, pInputAuthIdentity: PSEC_WINNT_AUTH_IDENTITY_OPAQUE, ppAuthIdentity: *mut PSEC_WINNT_AUTH_IDENTITY_OPAQUE, pfSave: *mut c_int, dwFlags: c_ulong) -> c_ulong
```



## winapi::shared::sspi::SspiPromptForCredentialsW

*Function*

```rust
fn SspiPromptForCredentialsW(pszTargetName: PCWSTR, pUiInfo: PCREDUI_INFOW, dwAuthError: c_ulong, pszPackage: PCWSTR, pInputAuthIdentity: PSEC_WINNT_AUTH_IDENTITY_OPAQUE, ppAuthIdentity: *mut PSEC_WINNT_AUTH_IDENTITY_OPAQUE, pfSave: *mut c_int, dwFlags: c_ulong) -> c_ulong
```



## winapi::shared::sspi::SspiUnmarshalCredUIContext

*Function*

```rust
fn SspiUnmarshalCredUIContext(MarshaledCredUIContext: PUCHAR, MarshaledCredUIContextLength: ULONG, CredUIContext: *mut PSEC_WINNT_CREDUI_CONTEXT) -> SECURITY_STATUS
```



## winapi::shared::sspi::SspiUpdateCredentials

*Function*

```rust
fn SspiUpdateCredentials(ContextHandle: HANDLE, CredType: *mut GUID, FlatCredUIContextLength: ULONG, FlatCredUIContext: PUCHAR) -> SECURITY_STATUS
```



## winapi::shared::sspi::TimeStamp

*Type Alias*: `SECURITY_INTEGER`



## winapi::shared::sspi::VerifySignature

*Function*

```rust
fn VerifySignature(phContext: PCtxtHandle, pMessage: PSecBufferDesc, MessageSeqNo: c_ulong, pfQOP: *mut c_ulong) -> SECURITY_STATUS
```



