**winapi > um > ntsecapi**

# Module: um::ntsecapi

## Contents

**Structs**

- [`AUDIT_POLICY_INFORMATION`](#audit_policy_information)
- [`CENTRAL_ACCESS_POLICY`](#central_access_policy)
- [`CENTRAL_ACCESS_POLICY_ENTRY`](#central_access_policy_entry)
- [`DOMAIN_PASSWORD_INFORMATION`](#domain_password_information)
- [`KDC_PROXY_CACHE_ENTRY_DATA`](#kdc_proxy_cache_entry_data)
- [`KERB_ADD_BINDING_CACHE_ENTRY_EX_REQUEST`](#kerb_add_binding_cache_entry_ex_request)
- [`KERB_ADD_BINDING_CACHE_ENTRY_REQUEST`](#kerb_add_binding_cache_entry_request)
- [`KERB_ADD_CREDENTIALS_REQUEST`](#kerb_add_credentials_request)
- [`KERB_ADD_CREDENTIALS_REQUEST_EX`](#kerb_add_credentials_request_ex)
- [`KERB_AUTH_DATA`](#kerb_auth_data)
- [`KERB_BINDING_CACHE_ENTRY_DATA`](#kerb_binding_cache_entry_data)
- [`KERB_CERTIFICATE_HASHINFO`](#kerb_certificate_hashinfo)
- [`KERB_CERTIFICATE_INFO`](#kerb_certificate_info)
- [`KERB_CERTIFICATE_LOGON`](#kerb_certificate_logon)
- [`KERB_CERTIFICATE_S4U_LOGON`](#kerb_certificate_s4u_logon)
- [`KERB_CERTIFICATE_UNLOCK_LOGON`](#kerb_certificate_unlock_logon)
- [`KERB_CHANGEPASSWORD_REQUEST`](#kerb_changepassword_request)
- [`KERB_CLEANUP_MACHINE_PKINIT_CREDS_REQUEST`](#kerb_cleanup_machine_pkinit_creds_request)
- [`KERB_CRYPTO_KEY`](#kerb_crypto_key)
- [`KERB_CRYPTO_KEY32`](#kerb_crypto_key32)
- [`KERB_DECRYPT_REQUEST`](#kerb_decrypt_request)
- [`KERB_DECRYPT_RESPONSE`](#kerb_decrypt_response)
- [`KERB_EXTERNAL_NAME`](#kerb_external_name)
- [`KERB_EXTERNAL_TICKET`](#kerb_external_ticket)
- [`KERB_INTERACTIVE_LOGON`](#kerb_interactive_logon)
- [`KERB_INTERACTIVE_PROFILE`](#kerb_interactive_profile)
- [`KERB_INTERACTIVE_UNLOCK_LOGON`](#kerb_interactive_unlock_logon)
- [`KERB_NET_ADDRESS`](#kerb_net_address)
- [`KERB_NET_ADDRESSES`](#kerb_net_addresses)
- [`KERB_PURGE_BINDING_CACHE_REQUEST`](#kerb_purge_binding_cache_request)
- [`KERB_PURGE_KDC_PROXY_CACHE_REQUEST`](#kerb_purge_kdc_proxy_cache_request)
- [`KERB_PURGE_KDC_PROXY_CACHE_RESPONSE`](#kerb_purge_kdc_proxy_cache_response)
- [`KERB_PURGE_TKT_CACHE_EX_REQUEST`](#kerb_purge_tkt_cache_ex_request)
- [`KERB_PURGE_TKT_CACHE_REQUEST`](#kerb_purge_tkt_cache_request)
- [`KERB_QUERY_BINDING_CACHE_REQUEST`](#kerb_query_binding_cache_request)
- [`KERB_QUERY_BINDING_CACHE_RESPONSE`](#kerb_query_binding_cache_response)
- [`KERB_QUERY_DOMAIN_EXTENDED_POLICIES_REQUEST`](#kerb_query_domain_extended_policies_request)
- [`KERB_QUERY_DOMAIN_EXTENDED_POLICIES_RESPONSE`](#kerb_query_domain_extended_policies_response)
- [`KERB_QUERY_KDC_PROXY_CACHE_REQUEST`](#kerb_query_kdc_proxy_cache_request)
- [`KERB_QUERY_KDC_PROXY_CACHE_RESPONSE`](#kerb_query_kdc_proxy_cache_response)
- [`KERB_QUERY_S4U2PROXY_CACHE_REQUEST`](#kerb_query_s4u2proxy_cache_request)
- [`KERB_QUERY_S4U2PROXY_CACHE_RESPONSE`](#kerb_query_s4u2proxy_cache_response)
- [`KERB_QUERY_TKT_CACHE_EX2_RESPONSE`](#kerb_query_tkt_cache_ex2_response)
- [`KERB_QUERY_TKT_CACHE_EX3_RESPONSE`](#kerb_query_tkt_cache_ex3_response)
- [`KERB_QUERY_TKT_CACHE_EX_RESPONSE`](#kerb_query_tkt_cache_ex_response)
- [`KERB_QUERY_TKT_CACHE_REQUEST`](#kerb_query_tkt_cache_request)
- [`KERB_QUERY_TKT_CACHE_RESPONSE`](#kerb_query_tkt_cache_response)
- [`KERB_REFRESH_SCCRED_REQUEST`](#kerb_refresh_sccred_request)
- [`KERB_RETRIEVE_TKT_REQUEST`](#kerb_retrieve_tkt_request)
- [`KERB_RETRIEVE_TKT_RESPONSE`](#kerb_retrieve_tkt_response)
- [`KERB_S4U2PROXY_CACHE_ENTRY_INFO`](#kerb_s4u2proxy_cache_entry_info)
- [`KERB_S4U2PROXY_CRED`](#kerb_s4u2proxy_cred)
- [`KERB_S4U_LOGON`](#kerb_s4u_logon)
- [`KERB_SETPASSWORD_EX_REQUEST`](#kerb_setpassword_ex_request)
- [`KERB_SETPASSWORD_REQUEST`](#kerb_setpassword_request)
- [`KERB_SMART_CARD_LOGON`](#kerb_smart_card_logon)
- [`KERB_SMART_CARD_PROFILE`](#kerb_smart_card_profile)
- [`KERB_SMART_CARD_UNLOCK_LOGON`](#kerb_smart_card_unlock_logon)
- [`KERB_SUBMIT_TKT_REQUEST`](#kerb_submit_tkt_request)
- [`KERB_TICKET_CACHE_INFO`](#kerb_ticket_cache_info)
- [`KERB_TICKET_CACHE_INFO_EX`](#kerb_ticket_cache_info_ex)
- [`KERB_TICKET_CACHE_INFO_EX2`](#kerb_ticket_cache_info_ex2)
- [`KERB_TICKET_CACHE_INFO_EX3`](#kerb_ticket_cache_info_ex3)
- [`KERB_TICKET_LOGON`](#kerb_ticket_logon)
- [`KERB_TICKET_PROFILE`](#kerb_ticket_profile)
- [`KERB_TICKET_UNLOCK_LOGON`](#kerb_ticket_unlock_logon)
- [`KERB_TRANSFER_CRED_REQUEST`](#kerb_transfer_cred_request)
- [`LSA_AUTH_INFORMATION`](#lsa_auth_information)
- [`LSA_ENUMERATION_INFORMATION`](#lsa_enumeration_information)
- [`LSA_FOREST_TRUST_BINARY_DATA`](#lsa_forest_trust_binary_data)
- [`LSA_FOREST_TRUST_COLLISION_INFORMATION`](#lsa_forest_trust_collision_information)
- [`LSA_FOREST_TRUST_COLLISION_RECORD`](#lsa_forest_trust_collision_record)
- [`LSA_FOREST_TRUST_DOMAIN_INFO`](#lsa_forest_trust_domain_info)
- [`LSA_FOREST_TRUST_INFORMATION`](#lsa_forest_trust_information)
- [`LSA_FOREST_TRUST_RECORD`](#lsa_forest_trust_record)
- [`LSA_FOREST_TRUST_RECORD_ForestTrustData`](#lsa_forest_trust_record_foresttrustdata)
- [`LSA_LAST_INTER_LOGON_INFO`](#lsa_last_inter_logon_info)
- [`LSA_TRANSLATED_SID`](#lsa_translated_sid)
- [`MSV1_0_AV_PAIR`](#msv1_0_av_pair)
- [`MSV1_0_CHANGEPASSWORD_REQUEST`](#msv1_0_changepassword_request)
- [`MSV1_0_CHANGEPASSWORD_RESPONSE`](#msv1_0_changepassword_response)
- [`MSV1_0_INTERACTIVE_LOGON`](#msv1_0_interactive_logon)
- [`MSV1_0_INTERACTIVE_PROFILE`](#msv1_0_interactive_profile)
- [`MSV1_0_LM20_LOGON`](#msv1_0_lm20_logon)
- [`MSV1_0_LM20_LOGON_PROFILE`](#msv1_0_lm20_logon_profile)
- [`MSV1_0_NTLM3_RESPONSE`](#msv1_0_ntlm3_response)
- [`MSV1_0_PASSTHROUGH_REQUEST`](#msv1_0_passthrough_request)
- [`MSV1_0_PASSTHROUGH_RESPONSE`](#msv1_0_passthrough_response)
- [`MSV1_0_S4U_LOGON`](#msv1_0_s4u_logon)
- [`MSV1_0_SUBAUTH_LOGON`](#msv1_0_subauth_logon)
- [`MSV1_0_SUBAUTH_REQUEST`](#msv1_0_subauth_request)
- [`MSV1_0_SUBAUTH_RESPONSE`](#msv1_0_subauth_response)
- [`MSV1_0_SUPPLEMENTAL_CREDENTIAL`](#msv1_0_supplemental_credential)
- [`NEGOTIATE_CALLER_NAME_REQUEST`](#negotiate_caller_name_request)
- [`NEGOTIATE_CALLER_NAME_RESPONSE`](#negotiate_caller_name_response)
- [`NEGOTIATE_PACKAGE_PREFIX`](#negotiate_package_prefix)
- [`NEGOTIATE_PACKAGE_PREFIXES`](#negotiate_package_prefixes)
- [`PKU2U_CERTIFICATE_S4U_LOGON`](#pku2u_certificate_s4u_logon)
- [`PKU2U_CERT_BLOB`](#pku2u_cert_blob)
- [`PKU2U_CREDUI_CONTEXT`](#pku2u_credui_context)
- [`POLICY_AUDIT_CATEGORIES_INFO`](#policy_audit_categories_info)
- [`POLICY_AUDIT_EVENTS_INFO`](#policy_audit_events_info)
- [`POLICY_AUDIT_FULL_QUERY_INFO`](#policy_audit_full_query_info)
- [`POLICY_AUDIT_FULL_SET_INFO`](#policy_audit_full_set_info)
- [`POLICY_AUDIT_LOG_INFO`](#policy_audit_log_info)
- [`POLICY_AUDIT_SID_ARRAY`](#policy_audit_sid_array)
- [`POLICY_AUDIT_SUBCATEGORIES_INFO`](#policy_audit_subcategories_info)
- [`POLICY_DEFAULT_QUOTA_INFO`](#policy_default_quota_info)
- [`POLICY_DOMAIN_EFS_INFO`](#policy_domain_efs_info)
- [`POLICY_DOMAIN_KERBEROS_TICKET_INFO`](#policy_domain_kerberos_ticket_info)
- [`POLICY_LSA_SERVER_ROLE_INFO`](#policy_lsa_server_role_info)
- [`POLICY_MODIFICATION_INFO`](#policy_modification_info)
- [`POLICY_PD_ACCOUNT_INFO`](#policy_pd_account_info)
- [`POLICY_PRIMARY_DOMAIN_INFO`](#policy_primary_domain_info)
- [`POLICY_REPLICA_SOURCE_INFO`](#policy_replica_source_info)
- [`SECURITY_LOGON_SESSION_DATA`](#security_logon_session_data)
- [`TRUSTED_CONTROLLERS_INFO`](#trusted_controllers_info)
- [`TRUSTED_DOMAIN_AUTH_INFORMATION`](#trusted_domain_auth_information)
- [`TRUSTED_DOMAIN_FULL_INFORMATION`](#trusted_domain_full_information)
- [`TRUSTED_DOMAIN_FULL_INFORMATION2`](#trusted_domain_full_information2)
- [`TRUSTED_DOMAIN_INFORMATION_EX`](#trusted_domain_information_ex)
- [`TRUSTED_DOMAIN_INFORMATION_EX2`](#trusted_domain_information_ex2)
- [`TRUSTED_DOMAIN_NAME_INFO`](#trusted_domain_name_info)
- [`TRUSTED_DOMAIN_SUPPORTED_ENCRYPTION_TYPES`](#trusted_domain_supported_encryption_types)
- [`TRUSTED_PASSWORD_INFO`](#trusted_password_info)
- [`TRUSTED_POSIX_OFFSET_INFO`](#trusted_posix_offset_info)

**Functions**

- [`AuditComputeEffectivePolicyBySid`](#auditcomputeeffectivepolicybysid)
- [`AuditComputeEffectivePolicyByToken`](#auditcomputeeffectivepolicybytoken)
- [`AuditEnumerateCategories`](#auditenumeratecategories)
- [`AuditEnumeratePerUserPolicy`](#auditenumerateperuserpolicy)
- [`AuditEnumerateSubCategories`](#auditenumeratesubcategories)
- [`AuditFree`](#auditfree)
- [`AuditLookupCategoryGuidFromCategoryId`](#auditlookupcategoryguidfromcategoryid)
- [`AuditLookupCategoryIdFromCategoryGuid`](#auditlookupcategoryidfromcategoryguid)
- [`AuditLookupCategoryNameA`](#auditlookupcategorynamea)
- [`AuditLookupCategoryNameW`](#auditlookupcategorynamew)
- [`AuditLookupSubCategoryNameA`](#auditlookupsubcategorynamea)
- [`AuditLookupSubCategoryNameW`](#auditlookupsubcategorynamew)
- [`AuditQueryGlobalSaclA`](#auditqueryglobalsacla)
- [`AuditQueryGlobalSaclW`](#auditqueryglobalsaclw)
- [`AuditQueryPerUserPolicy`](#auditqueryperuserpolicy)
- [`AuditQuerySecurity`](#auditquerysecurity)
- [`AuditQuerySystemPolicy`](#auditquerysystempolicy)
- [`AuditSetGlobalSaclA`](#auditsetglobalsacla)
- [`AuditSetGlobalSaclW`](#auditsetglobalsaclw)
- [`AuditSetPerUserPolicy`](#auditsetperuserpolicy)
- [`AuditSetSecurity`](#auditsetsecurity)
- [`AuditSetSystemPolicy`](#auditsetsystempolicy)
- [`SystemFunction036`](#systemfunction036)
- [`SystemFunction040`](#systemfunction040)
- [`SystemFunction041`](#systemfunction041)

**Constants**

- [`AUDIT_ENUMERATE_USERS`](#audit_enumerate_users)
- [`AUDIT_GENERIC_ALL`](#audit_generic_all)
- [`AUDIT_GENERIC_EXECUTE`](#audit_generic_execute)
- [`AUDIT_GENERIC_READ`](#audit_generic_read)
- [`AUDIT_GENERIC_WRITE`](#audit_generic_write)
- [`AUDIT_QUERY_MISC_POLICY`](#audit_query_misc_policy)
- [`AUDIT_QUERY_SYSTEM_POLICY`](#audit_query_system_policy)
- [`AUDIT_QUERY_USER_POLICY`](#audit_query_user_policy)
- [`AUDIT_SET_MISC_POLICY`](#audit_set_misc_policy)
- [`AUDIT_SET_SYSTEM_POLICY`](#audit_set_system_policy)
- [`AUDIT_SET_USER_POLICY`](#audit_set_user_policy)
- [`AuditCategoryAccountLogon`](#auditcategoryaccountlogon)
- [`AuditCategoryAccountManagement`](#auditcategoryaccountmanagement)
- [`AuditCategoryDetailedTracking`](#auditcategorydetailedtracking)
- [`AuditCategoryDirectoryServiceAccess`](#auditcategorydirectoryserviceaccess)
- [`AuditCategoryLogon`](#auditcategorylogon)
- [`AuditCategoryObjectAccess`](#auditcategoryobjectaccess)
- [`AuditCategoryPolicyChange`](#auditcategorypolicychange)
- [`AuditCategoryPrivilegeUse`](#auditcategoryprivilegeuse)
- [`AuditCategorySystem`](#auditcategorysystem)
- [`Audit_AccountLogon`](#audit_accountlogon)
- [`Audit_AccountLogon_CredentialValidation`](#audit_accountlogon_credentialvalidation)
- [`Audit_AccountLogon_KerbCredentialValidation`](#audit_accountlogon_kerbcredentialvalidation)
- [`Audit_AccountLogon_Kerberos`](#audit_accountlogon_kerberos)
- [`Audit_AccountLogon_Others`](#audit_accountlogon_others)
- [`Audit_AccountManagement`](#audit_accountmanagement)
- [`Audit_AccountManagement_ApplicationGroup`](#audit_accountmanagement_applicationgroup)
- [`Audit_AccountManagement_ComputerAccount`](#audit_accountmanagement_computeraccount)
- [`Audit_AccountManagement_DistributionGroup`](#audit_accountmanagement_distributiongroup)
- [`Audit_AccountManagement_Others`](#audit_accountmanagement_others)
- [`Audit_AccountManagement_SecurityGroup`](#audit_accountmanagement_securitygroup)
- [`Audit_AccountManagement_UserAccount`](#audit_accountmanagement_useraccount)
- [`Audit_DSAccess_DSAccess`](#audit_dsaccess_dsaccess)
- [`Audit_DetailedTracking`](#audit_detailedtracking)
- [`Audit_DetailedTracking_DpapiActivity`](#audit_detailedtracking_dpapiactivity)
- [`Audit_DetailedTracking_ProcessCreation`](#audit_detailedtracking_processcreation)
- [`Audit_DetailedTracking_ProcessTermination`](#audit_detailedtracking_processtermination)
- [`Audit_DetailedTracking_RpcCall`](#audit_detailedtracking_rpccall)
- [`Audit_DirectoryServiceAccess`](#audit_directoryserviceaccess)
- [`Audit_DsAccess_AdAuditChanges`](#audit_dsaccess_adauditchanges)
- [`Audit_Ds_DetailedReplication`](#audit_ds_detailedreplication)
- [`Audit_Ds_Replication`](#audit_ds_replication)
- [`Audit_Logon`](#audit_logon)
- [`Audit_Logon_AccountLockout`](#audit_logon_accountlockout)
- [`Audit_Logon_Claims`](#audit_logon_claims)
- [`Audit_Logon_IPSecMainMode`](#audit_logon_ipsecmainmode)
- [`Audit_Logon_IPSecQuickMode`](#audit_logon_ipsecquickmode)
- [`Audit_Logon_IPSecUserMode`](#audit_logon_ipsecusermode)
- [`Audit_Logon_Logoff`](#audit_logon_logoff)
- [`Audit_Logon_Logon`](#audit_logon_logon)
- [`Audit_Logon_NPS`](#audit_logon_nps)
- [`Audit_Logon_Others`](#audit_logon_others)
- [`Audit_Logon_SpecialLogon`](#audit_logon_speciallogon)
- [`Audit_ObjectAccess`](#audit_objectaccess)
- [`Audit_ObjectAccess_ApplicationGenerated`](#audit_objectaccess_applicationgenerated)
- [`Audit_ObjectAccess_CbacStaging`](#audit_objectaccess_cbacstaging)
- [`Audit_ObjectAccess_CertificationServices`](#audit_objectaccess_certificationservices)
- [`Audit_ObjectAccess_DetailedFileShare`](#audit_objectaccess_detailedfileshare)
- [`Audit_ObjectAccess_FileSystem`](#audit_objectaccess_filesystem)
- [`Audit_ObjectAccess_FirewallConnection`](#audit_objectaccess_firewallconnection)
- [`Audit_ObjectAccess_FirewallPacketDrops`](#audit_objectaccess_firewallpacketdrops)
- [`Audit_ObjectAccess_Handle`](#audit_objectaccess_handle)
- [`Audit_ObjectAccess_Kernel`](#audit_objectaccess_kernel)
- [`Audit_ObjectAccess_Other`](#audit_objectaccess_other)
- [`Audit_ObjectAccess_Registry`](#audit_objectaccess_registry)
- [`Audit_ObjectAccess_RemovableStorage`](#audit_objectaccess_removablestorage)
- [`Audit_ObjectAccess_Sam`](#audit_objectaccess_sam)
- [`Audit_ObjectAccess_Share`](#audit_objectaccess_share)
- [`Audit_PolicyChange`](#audit_policychange)
- [`Audit_PolicyChange_AuditPolicy`](#audit_policychange_auditpolicy)
- [`Audit_PolicyChange_AuthenticationPolicy`](#audit_policychange_authenticationpolicy)
- [`Audit_PolicyChange_AuthorizationPolicy`](#audit_policychange_authorizationpolicy)
- [`Audit_PolicyChange_MpsscvRulePolicy`](#audit_policychange_mpsscvrulepolicy)
- [`Audit_PolicyChange_Others`](#audit_policychange_others)
- [`Audit_PolicyChange_WfpIPSecPolicy`](#audit_policychange_wfpipsecpolicy)
- [`Audit_PrivilegeUse`](#audit_privilegeuse)
- [`Audit_PrivilegeUse_NonSensitive`](#audit_privilegeuse_nonsensitive)
- [`Audit_PrivilegeUse_Others`](#audit_privilegeuse_others)
- [`Audit_PrivilegeUse_Sensitive`](#audit_privilegeuse_sensitive)
- [`Audit_System`](#audit_system)
- [`Audit_System_IPSecDriverEvents`](#audit_system_ipsecdriverevents)
- [`Audit_System_Integrity`](#audit_system_integrity)
- [`Audit_System_Others`](#audit_system_others)
- [`Audit_System_SecurityStateChange`](#audit_system_securitystatechange)
- [`Audit_System_SecuritySubsystemExtension`](#audit_system_securitysubsystemextension)
- [`CENTRAL_ACCESS_POLICY_OWNER_RIGHTS_PRESENT_FLAG`](#central_access_policy_owner_rights_present_flag)
- [`CENTRAL_ACCESS_POLICY_STAGED_FLAG`](#central_access_policy_staged_flag)
- [`CENTRAL_ACCESS_POLICY_STAGED_OWNER_RIGHTS_PRESENT_FLAG`](#central_access_policy_staged_owner_rights_present_flag)
- [`CENTRAL_ACCESS_POLICY_VALID_FLAG_MASK`](#central_access_policy_valid_flag_mask)
- [`CertHashInfo`](#certhashinfo)
- [`CollisionOther`](#collisionother)
- [`CollisionTdo`](#collisiontdo)
- [`CollisionXref`](#collisionxref)
- [`DOMAIN_LOCKOUT_ADMINS`](#domain_lockout_admins)
- [`DOMAIN_NO_LM_OWF_CHANGE`](#domain_no_lm_owf_change)
- [`DOMAIN_PASSWORD_COMPLEX`](#domain_password_complex)
- [`DOMAIN_PASSWORD_NO_ANON_CHANGE`](#domain_password_no_anon_change)
- [`DOMAIN_PASSWORD_NO_CLEAR_CHANGE`](#domain_password_no_clear_change)
- [`DOMAIN_PASSWORD_STORE_CLEARTEXT`](#domain_password_store_cleartext)
- [`DOMAIN_REFUSE_PASSWORD_CHANGE`](#domain_refuse_password_change)
- [`DS_UNKNOWN_ADDRESS_TYPE`](#ds_unknown_address_type)
- [`ForestTrustDomainInfo`](#foresttrustdomaininfo)
- [`ForestTrustRecordTypeLast`](#foresttrustrecordtypelast)
- [`ForestTrustTopLevelName`](#foresttrusttoplevelname)
- [`ForestTrustTopLevelNameEx`](#foresttrusttoplevelnameex)
- [`KERBEROS_REVISION`](#kerberos_revision)
- [`KERBEROS_VERSION`](#kerberos_version)
- [`KERB_CERTIFICATE_LOGON_FLAG_CHECK_DUPLICATES`](#kerb_certificate_logon_flag_check_duplicates)
- [`KERB_CERTIFICATE_LOGON_FLAG_USE_CERTIFICATE_INFO`](#kerb_certificate_logon_flag_use_certificate_info)
- [`KERB_CERTIFICATE_S4U_LOGON_FLAG_CHECK_DUPLICATES`](#kerb_certificate_s4u_logon_flag_check_duplicates)
- [`KERB_CERTIFICATE_S4U_LOGON_FLAG_CHECK_LOGONHOURS`](#kerb_certificate_s4u_logon_flag_check_logonhours)
- [`KERB_CERTIFICATE_S4U_LOGON_FLAG_FAIL_IF_NT_AUTH_POLICY_REQUIRED`](#kerb_certificate_s4u_logon_flag_fail_if_nt_auth_policy_required)
- [`KERB_CERTIFICATE_S4U_LOGON_FLAG_IDENTIFY`](#kerb_certificate_s4u_logon_flag_identify)
- [`KERB_CHECKSUM_CRC32`](#kerb_checksum_crc32)
- [`KERB_CHECKSUM_DES_MAC`](#kerb_checksum_des_mac)
- [`KERB_CHECKSUM_DES_MAC_MD5`](#kerb_checksum_des_mac_md5)
- [`KERB_CHECKSUM_HMAC_MD5`](#kerb_checksum_hmac_md5)
- [`KERB_CHECKSUM_HMAC_SHA1_96_AES128`](#kerb_checksum_hmac_sha1_96_aes128)
- [`KERB_CHECKSUM_HMAC_SHA1_96_AES128_Ki`](#kerb_checksum_hmac_sha1_96_aes128_ki)
- [`KERB_CHECKSUM_HMAC_SHA1_96_AES256`](#kerb_checksum_hmac_sha1_96_aes256)
- [`KERB_CHECKSUM_HMAC_SHA1_96_AES256_Ki`](#kerb_checksum_hmac_sha1_96_aes256_ki)
- [`KERB_CHECKSUM_KRB_DES_MAC`](#kerb_checksum_krb_des_mac)
- [`KERB_CHECKSUM_KRB_DES_MAC_K`](#kerb_checksum_krb_des_mac_k)
- [`KERB_CHECKSUM_LM`](#kerb_checksum_lm)
- [`KERB_CHECKSUM_MD25`](#kerb_checksum_md25)
- [`KERB_CHECKSUM_MD4`](#kerb_checksum_md4)
- [`KERB_CHECKSUM_MD5`](#kerb_checksum_md5)
- [`KERB_CHECKSUM_MD5_DES`](#kerb_checksum_md5_des)
- [`KERB_CHECKSUM_MD5_HMAC`](#kerb_checksum_md5_hmac)
- [`KERB_CHECKSUM_NONE`](#kerb_checksum_none)
- [`KERB_CHECKSUM_RC4_MD5`](#kerb_checksum_rc4_md5)
- [`KERB_CHECKSUM_REAL_CRC32`](#kerb_checksum_real_crc32)
- [`KERB_CHECKSUM_SHA1`](#kerb_checksum_sha1)
- [`KERB_CHECKSUM_SHA1_NEW`](#kerb_checksum_sha1_new)
- [`KERB_DECRYPT_FLAG_DEFAULT_KEY`](#kerb_decrypt_flag_default_key)
- [`KERB_ETYPE_AES128_CTS_HMAC_SHA1_96`](#kerb_etype_aes128_cts_hmac_sha1_96)
- [`KERB_ETYPE_AES128_CTS_HMAC_SHA1_96_PLAIN`](#kerb_etype_aes128_cts_hmac_sha1_96_plain)
- [`KERB_ETYPE_AES256_CTS_HMAC_SHA1_96`](#kerb_etype_aes256_cts_hmac_sha1_96)
- [`KERB_ETYPE_AES256_CTS_HMAC_SHA1_96_PLAIN`](#kerb_etype_aes256_cts_hmac_sha1_96_plain)
- [`KERB_ETYPE_DES3_CBC_MD5`](#kerb_etype_des3_cbc_md5)
- [`KERB_ETYPE_DES3_CBC_SHA1`](#kerb_etype_des3_cbc_sha1)
- [`KERB_ETYPE_DES3_CBC_SHA1_KD`](#kerb_etype_des3_cbc_sha1_kd)
- [`KERB_ETYPE_DES_CBC_CRC`](#kerb_etype_des_cbc_crc)
- [`KERB_ETYPE_DES_CBC_MD4`](#kerb_etype_des_cbc_md4)
- [`KERB_ETYPE_DES_CBC_MD5`](#kerb_etype_des_cbc_md5)
- [`KERB_ETYPE_DES_CBC_MD5_NT`](#kerb_etype_des_cbc_md5_nt)
- [`KERB_ETYPE_DES_EDE3_CBC_ENV`](#kerb_etype_des_ede3_cbc_env)
- [`KERB_ETYPE_DES_PLAIN`](#kerb_etype_des_plain)
- [`KERB_ETYPE_DSA_SHA1_CMS`](#kerb_etype_dsa_sha1_cms)
- [`KERB_ETYPE_DSA_SIGN`](#kerb_etype_dsa_sign)
- [`KERB_ETYPE_NULL`](#kerb_etype_null)
- [`KERB_ETYPE_PKCS7_PUB`](#kerb_etype_pkcs7_pub)
- [`KERB_ETYPE_RC2_CBC_ENV`](#kerb_etype_rc2_cbc_env)
- [`KERB_ETYPE_RC4_HMAC_NT`](#kerb_etype_rc4_hmac_nt)
- [`KERB_ETYPE_RC4_HMAC_NT_EXP`](#kerb_etype_rc4_hmac_nt_exp)
- [`KERB_ETYPE_RC4_HMAC_OLD`](#kerb_etype_rc4_hmac_old)
- [`KERB_ETYPE_RC4_HMAC_OLD_EXP`](#kerb_etype_rc4_hmac_old_exp)
- [`KERB_ETYPE_RC4_LM`](#kerb_etype_rc4_lm)
- [`KERB_ETYPE_RC4_MD4`](#kerb_etype_rc4_md4)
- [`KERB_ETYPE_RC4_PLAIN`](#kerb_etype_rc4_plain)
- [`KERB_ETYPE_RC4_PLAIN2`](#kerb_etype_rc4_plain2)
- [`KERB_ETYPE_RC4_PLAIN_EXP`](#kerb_etype_rc4_plain_exp)
- [`KERB_ETYPE_RC4_PLAIN_OLD`](#kerb_etype_rc4_plain_old)
- [`KERB_ETYPE_RC4_PLAIN_OLD_EXP`](#kerb_etype_rc4_plain_old_exp)
- [`KERB_ETYPE_RC4_SHA`](#kerb_etype_rc4_sha)
- [`KERB_ETYPE_RSA_ENV`](#kerb_etype_rsa_env)
- [`KERB_ETYPE_RSA_ES_OEAP_ENV`](#kerb_etype_rsa_es_oeap_env)
- [`KERB_ETYPE_RSA_MD5_CMS`](#kerb_etype_rsa_md5_cms)
- [`KERB_ETYPE_RSA_PRIV`](#kerb_etype_rsa_priv)
- [`KERB_ETYPE_RSA_PUB`](#kerb_etype_rsa_pub)
- [`KERB_ETYPE_RSA_PUB_MD5`](#kerb_etype_rsa_pub_md5)
- [`KERB_ETYPE_RSA_PUB_SHA1`](#kerb_etype_rsa_pub_sha1)
- [`KERB_ETYPE_RSA_SHA1_CMS`](#kerb_etype_rsa_sha1_cms)
- [`KERB_PURGE_ALL_TICKETS`](#kerb_purge_all_tickets)
- [`KERB_REFRESH_SCCRED_GETTGT`](#kerb_refresh_sccred_gettgt)
- [`KERB_REFRESH_SCCRED_RELEASE`](#kerb_refresh_sccred_release)
- [`KERB_REQUEST_ADD_CREDENTIAL`](#kerb_request_add_credential)
- [`KERB_REQUEST_REMOVE_CREDENTIAL`](#kerb_request_remove_credential)
- [`KERB_REQUEST_REPLACE_CREDENTIAL`](#kerb_request_replace_credential)
- [`KERB_RETRIEVE_TICKET_AS_KERB_CRED`](#kerb_retrieve_ticket_as_kerb_cred)
- [`KERB_RETRIEVE_TICKET_CACHE_TICKET`](#kerb_retrieve_ticket_cache_ticket)
- [`KERB_RETRIEVE_TICKET_DEFAULT`](#kerb_retrieve_ticket_default)
- [`KERB_RETRIEVE_TICKET_DONT_USE_CACHE`](#kerb_retrieve_ticket_dont_use_cache)
- [`KERB_RETRIEVE_TICKET_MAX_LIFETIME`](#kerb_retrieve_ticket_max_lifetime)
- [`KERB_RETRIEVE_TICKET_USE_CACHE_ONLY`](#kerb_retrieve_ticket_use_cache_only)
- [`KERB_RETRIEVE_TICKET_USE_CREDHANDLE`](#kerb_retrieve_ticket_use_credhandle)
- [`KERB_RETRIEVE_TICKET_WITH_SEC_CRED`](#kerb_retrieve_ticket_with_sec_cred)
- [`KERB_S4U2PROXY_CACHE_ENTRY_INFO_FLAG_NEGATIVE`](#kerb_s4u2proxy_cache_entry_info_flag_negative)
- [`KERB_S4U2PROXY_CRED_FLAG_NEGATIVE`](#kerb_s4u2proxy_cred_flag_negative)
- [`KERB_S4U_LOGON_FLAG_CHECK_LOGONHOURS`](#kerb_s4u_logon_flag_check_logonhours)
- [`KERB_S4U_LOGON_FLAG_IDENTIFY`](#kerb_s4u_logon_flag_identify)
- [`KERB_SETPASS_USE_CREDHANDLE`](#kerb_setpass_use_credhandle)
- [`KERB_SETPASS_USE_LOGONID`](#kerb_setpass_use_logonid)
- [`KERB_TICKET_FLAGS_cname_in_pa_data`](#kerb_ticket_flags_cname_in_pa_data)
- [`KERB_TICKET_FLAGS_enc_pa_rep`](#kerb_ticket_flags_enc_pa_rep)
- [`KERB_TICKET_FLAGS_forwardable`](#kerb_ticket_flags_forwardable)
- [`KERB_TICKET_FLAGS_forwarded`](#kerb_ticket_flags_forwarded)
- [`KERB_TICKET_FLAGS_hw_authent`](#kerb_ticket_flags_hw_authent)
- [`KERB_TICKET_FLAGS_initial`](#kerb_ticket_flags_initial)
- [`KERB_TICKET_FLAGS_invalid`](#kerb_ticket_flags_invalid)
- [`KERB_TICKET_FLAGS_may_postdate`](#kerb_ticket_flags_may_postdate)
- [`KERB_TICKET_FLAGS_name_canonicalize`](#kerb_ticket_flags_name_canonicalize)
- [`KERB_TICKET_FLAGS_ok_as_delegate`](#kerb_ticket_flags_ok_as_delegate)
- [`KERB_TICKET_FLAGS_postdated`](#kerb_ticket_flags_postdated)
- [`KERB_TICKET_FLAGS_pre_authent`](#kerb_ticket_flags_pre_authent)
- [`KERB_TICKET_FLAGS_proxiable`](#kerb_ticket_flags_proxiable)
- [`KERB_TICKET_FLAGS_proxy`](#kerb_ticket_flags_proxy)
- [`KERB_TICKET_FLAGS_renewable`](#kerb_ticket_flags_renewable)
- [`KERB_TICKET_FLAGS_reserved`](#kerb_ticket_flags_reserved)
- [`KERB_TICKET_FLAGS_reserved1`](#kerb_ticket_flags_reserved1)
- [`KERB_TRANSFER_CRED_CLEANUP_CREDENTIALS`](#kerb_transfer_cred_cleanup_credentials)
- [`KERB_TRANSFER_CRED_WITH_TICKETS`](#kerb_transfer_cred_with_tickets)
- [`KERB_USE_DEFAULT_TICKET_FLAGS`](#kerb_use_default_ticket_flags)
- [`KERB_WRAP_NO_ENCRYPT`](#kerb_wrap_no_encrypt)
- [`KRB_NT_ENTERPRISE_PRINCIPAL`](#krb_nt_enterprise_principal)
- [`KRB_NT_ENT_PRINCIPAL_AND_ID`](#krb_nt_ent_principal_and_id)
- [`KRB_NT_MS_BRANCH_ID`](#krb_nt_ms_branch_id)
- [`KRB_NT_MS_PRINCIPAL`](#krb_nt_ms_principal)
- [`KRB_NT_MS_PRINCIPAL_AND_ID`](#krb_nt_ms_principal_and_id)
- [`KRB_NT_PRINCIPAL`](#krb_nt_principal)
- [`KRB_NT_PRINCIPAL_AND_ID`](#krb_nt_principal_and_id)
- [`KRB_NT_SRV_HST`](#krb_nt_srv_hst)
- [`KRB_NT_SRV_INST`](#krb_nt_srv_inst)
- [`KRB_NT_SRV_INST_AND_ID`](#krb_nt_srv_inst_and_id)
- [`KRB_NT_SRV_XHST`](#krb_nt_srv_xhst)
- [`KRB_NT_UID`](#krb_nt_uid)
- [`KRB_NT_UNKNOWN`](#krb_nt_unknown)
- [`KRB_NT_WELLKNOWN`](#krb_nt_wellknown)
- [`KRB_NT_X500_PRINCIPAL`](#krb_nt_x500_principal)
- [`KerbAddBindingCacheEntryExMessage`](#kerbaddbindingcacheentryexmessage)
- [`KerbAddBindingCacheEntryMessage`](#kerbaddbindingcacheentrymessage)
- [`KerbAddExtraCredentialsExMessage`](#kerbaddextracredentialsexmessage)
- [`KerbAddExtraCredentialsMessage`](#kerbaddextracredentialsmessage)
- [`KerbCertificateLogon`](#kerbcertificatelogon)
- [`KerbCertificateS4ULogon`](#kerbcertificates4ulogon)
- [`KerbCertificateUnlockLogon`](#kerbcertificateunlocklogon)
- [`KerbChangeMachinePasswordMessage`](#kerbchangemachinepasswordmessage)
- [`KerbChangePasswordMessage`](#kerbchangepasswordmessage)
- [`KerbCleanupMachinePkinitCredsMessage`](#kerbcleanupmachinepkinitcredsmessage)
- [`KerbDebugRequestMessage`](#kerbdebugrequestmessage)
- [`KerbDecryptDataMessage`](#kerbdecryptdatamessage)
- [`KerbInteractiveLogon`](#kerbinteractivelogon)
- [`KerbInteractiveProfile`](#kerbinteractiveprofile)
- [`KerbLuidLogon`](#kerbluidlogon)
- [`KerbNoElevationLogon`](#kerbnoelevationlogon)
- [`KerbPinKdcMessage`](#kerbpinkdcmessage)
- [`KerbProxyLogon`](#kerbproxylogon)
- [`KerbPurgeBindingCacheMessage`](#kerbpurgebindingcachemessage)
- [`KerbPurgeKdcProxyCacheMessage`](#kerbpurgekdcproxycachemessage)
- [`KerbPurgeTicketCacheExMessage`](#kerbpurgeticketcacheexmessage)
- [`KerbPurgeTicketCacheMessage`](#kerbpurgeticketcachemessage)
- [`KerbQueryBindingCacheMessage`](#kerbquerybindingcachemessage)
- [`KerbQueryDomainExtendedPoliciesMessage`](#kerbquerydomainextendedpoliciesmessage)
- [`KerbQueryKdcProxyCacheMessage`](#kerbquerykdcproxycachemessage)
- [`KerbQueryS4U2ProxyCacheMessage`](#kerbquerys4u2proxycachemessage)
- [`KerbQuerySupplementalCredentialsMessage`](#kerbquerysupplementalcredentialsmessage)
- [`KerbQueryTicketCacheEx2Message`](#kerbqueryticketcacheex2message)
- [`KerbQueryTicketCacheEx3Message`](#kerbqueryticketcacheex3message)
- [`KerbQueryTicketCacheExMessage`](#kerbqueryticketcacheexmessage)
- [`KerbQueryTicketCacheMessage`](#kerbqueryticketcachemessage)
- [`KerbRefreshSmartcardCredentialsMessage`](#kerbrefreshsmartcardcredentialsmessage)
- [`KerbRetrieveEncodedTicketMessage`](#kerbretrieveencodedticketmessage)
- [`KerbRetrieveTicketMessage`](#kerbretrieveticketmessage)
- [`KerbS4ULogon`](#kerbs4ulogon)
- [`KerbSetPasswordExMessage`](#kerbsetpasswordexmessage)
- [`KerbSetPasswordMessage`](#kerbsetpasswordmessage)
- [`KerbSmartCardLogon`](#kerbsmartcardlogon)
- [`KerbSmartCardProfile`](#kerbsmartcardprofile)
- [`KerbSmartCardUnlockLogon`](#kerbsmartcardunlocklogon)
- [`KerbSubmitTicketMessage`](#kerbsubmitticketmessage)
- [`KerbTicketLogon`](#kerbticketlogon)
- [`KerbTicketProfile`](#kerbticketprofile)
- [`KerbTicketUnlockLogon`](#kerbticketunlocklogon)
- [`KerbTransferCredentialsMessage`](#kerbtransfercredentialsmessage)
- [`KerbUnpinAllKdcsMessage`](#kerbunpinallkdcsmessage)
- [`KerbUpdateAddressesMessage`](#kerbupdateaddressesmessage)
- [`KerbVerifyCredentialsMessage`](#kerbverifycredentialsmessage)
- [`KerbVerifyPacMessage`](#kerbverifypacmessage)
- [`KerbWorkstationUnlockLogon`](#kerbworkstationunlocklogon)
- [`LOGON_CACHED_ACCOUNT`](#logon_cached_account)
- [`LOGON_EXTRA_SIDS`](#logon_extra_sids)
- [`LOGON_GRACE_LOGON`](#logon_grace_logon)
- [`LOGON_GUEST`](#logon_guest)
- [`LOGON_LM_V2`](#logon_lm_v2)
- [`LOGON_MANAGED_SERVICE`](#logon_managed_service)
- [`LOGON_NOENCRYPTION`](#logon_noencryption)
- [`LOGON_NO_ELEVATION`](#logon_no_elevation)
- [`LOGON_NO_OPTIMIZED`](#logon_no_optimized)
- [`LOGON_NTLMV2_ENABLED`](#logon_ntlmv2_enabled)
- [`LOGON_NTLM_V2`](#logon_ntlm_v2)
- [`LOGON_NT_V2`](#logon_nt_v2)
- [`LOGON_OPTIMIZED`](#logon_optimized)
- [`LOGON_PKINIT`](#logon_pkinit)
- [`LOGON_PROFILE_PATH_RETURNED`](#logon_profile_path_returned)
- [`LOGON_RESOURCE_GROUPS`](#logon_resource_groups)
- [`LOGON_SERVER_TRUST_ACCOUNT`](#logon_server_trust_account)
- [`LOGON_SUBAUTH_SESSION_KEY`](#logon_subauth_session_key)
- [`LOGON_USED_LM_PASSWORD`](#logon_used_lm_password)
- [`LOGON_WINLOGON`](#logon_winlogon)
- [`LSASETCAPS_RELOAD_FLAG`](#lsasetcaps_reload_flag)
- [`LSASETCAPS_VALID_FLAG_MASK`](#lsasetcaps_valid_flag_mask)
- [`LSA_FTRECORD_DISABLED_REASONS`](#lsa_ftrecord_disabled_reasons)
- [`LSA_NB_DISABLED_ADMIN`](#lsa_nb_disabled_admin)
- [`LSA_NB_DISABLED_CONFLICT`](#lsa_nb_disabled_conflict)
- [`LSA_SID_DISABLED_ADMIN`](#lsa_sid_disabled_admin)
- [`LSA_SID_DISABLED_CONFLICT`](#lsa_sid_disabled_conflict)
- [`LSA_TLN_DISABLED_ADMIN`](#lsa_tln_disabled_admin)
- [`LSA_TLN_DISABLED_CONFLICT`](#lsa_tln_disabled_conflict)
- [`LSA_TLN_DISABLED_NEW`](#lsa_tln_disabled_new)
- [`MAX_FOREST_TRUST_BINARY_DATA_SIZE`](#max_forest_trust_binary_data_size)
- [`MAX_RECORDS_IN_FOREST_TRUST_INFO`](#max_records_in_forest_trust_info)
- [`MSV1_0_ALLOW_FORCE_GUEST`](#msv1_0_allow_force_guest)
- [`MSV1_0_ALLOW_MSVCHAPV2`](#msv1_0_allow_msvchapv2)
- [`MSV1_0_ALLOW_SERVER_TRUST_ACCOUNT`](#msv1_0_allow_server_trust_account)
- [`MSV1_0_ALLOW_WORKSTATION_TRUST_ACCOUNT`](#msv1_0_allow_workstation_trust_account)
- [`MSV1_0_CHALLENGE_LENGTH`](#msv1_0_challenge_length)
- [`MSV1_0_CHECK_LOGONHOURS_FOR_S4U`](#msv1_0_check_logonhours_for_s4u)
- [`MSV1_0_CLEARTEXT_PASSWORD_ALLOWED`](#msv1_0_cleartext_password_allowed)
- [`MSV1_0_CLEARTEXT_PASSWORD_SUPPLIED`](#msv1_0_cleartext_password_supplied)
- [`MSV1_0_DISABLE_PERSONAL_FALLBACK`](#msv1_0_disable_personal_fallback)
- [`MSV1_0_DONT_TRY_GUEST_ACCOUNT`](#msv1_0_dont_try_guest_account)
- [`MSV1_0_INTERNET_DOMAIN`](#msv1_0_internet_domain)
- [`MSV1_0_LANMAN_SESSION_KEY_LENGTH`](#msv1_0_lanman_session_key_length)
- [`MSV1_0_MNS_LOGON`](#msv1_0_mns_logon)
- [`MSV1_0_NTLM3_OWF_LENGTH`](#msv1_0_ntlm3_owf_length)
- [`MSV1_0_NTLM3_RESPONSE_LENGTH`](#msv1_0_ntlm3_response_length)
- [`MSV1_0_OWF_PASSWORD_LENGTH`](#msv1_0_owf_password_length)
- [`MSV1_0_RETURN_PASSWORD_EXPIRY`](#msv1_0_return_password_expiry)
- [`MSV1_0_RETURN_PROFILE_PATH`](#msv1_0_return_profile_path)
- [`MSV1_0_RETURN_USER_PARAMETERS`](#msv1_0_return_user_parameters)
- [`MSV1_0_S4U2SELF`](#msv1_0_s4u2self)
- [`MSV1_0_SUBAUTHENTICATION_DLL`](#msv1_0_subauthentication_dll)
- [`MSV1_0_SUBAUTHENTICATION_DLL_EX`](#msv1_0_subauthentication_dll_ex)
- [`MSV1_0_SUBAUTHENTICATION_DLL_IIS`](#msv1_0_subauthentication_dll_iis)
- [`MSV1_0_SUBAUTHENTICATION_DLL_RAS`](#msv1_0_subauthentication_dll_ras)
- [`MSV1_0_SUBAUTHENTICATION_DLL_SHIFT`](#msv1_0_subauthentication_dll_shift)
- [`MSV1_0_TRY_GUEST_ACCOUNT_ONLY`](#msv1_0_try_guest_account_only)
- [`MSV1_0_TRY_SPECIFIED_DOMAIN_ONLY`](#msv1_0_try_specified_domain_only)
- [`MSV1_0_UPDATE_LOGON_STATISTICS`](#msv1_0_update_logon_statistics)
- [`MSV1_0_USER_SESSION_KEY_LENGTH`](#msv1_0_user_session_key_length)
- [`MSV1_0_USE_CLIENT_CHALLENGE`](#msv1_0_use_client_challenge)
- [`MSV1_0_USE_DOMAIN_FOR_ROUTING_ONLY`](#msv1_0_use_domain_for_routing_only)
- [`MsV1_0CacheLogon`](#msv1_0cachelogon)
- [`MsV1_0CacheLookup`](#msv1_0cachelookup)
- [`MsV1_0CacheLookupEx`](#msv1_0cachelookupex)
- [`MsV1_0ChangeCachedPassword`](#msv1_0changecachedpassword)
- [`MsV1_0ChangePassword`](#msv1_0changepassword)
- [`MsV1_0ClearCachedCredentials`](#msv1_0clearcachedcredentials)
- [`MsV1_0ConfigLocalAliases`](#msv1_0configlocalaliases)
- [`MsV1_0DeriveCredential`](#msv1_0derivecredential)
- [`MsV1_0EnumerateUsers`](#msv1_0enumerateusers)
- [`MsV1_0GenericPassthrough`](#msv1_0genericpassthrough)
- [`MsV1_0GetCredentialKey`](#msv1_0getcredentialkey)
- [`MsV1_0GetUserInfo`](#msv1_0getuserinfo)
- [`MsV1_0InteractiveLogon`](#msv1_0interactivelogon)
- [`MsV1_0InteractiveProfile`](#msv1_0interactiveprofile)
- [`MsV1_0Lm20ChallengeRequest`](#msv1_0lm20challengerequest)
- [`MsV1_0Lm20GetChallengeResponse`](#msv1_0lm20getchallengeresponse)
- [`MsV1_0Lm20Logon`](#msv1_0lm20logon)
- [`MsV1_0Lm20LogonProfile`](#msv1_0lm20logonprofile)
- [`MsV1_0LookupToken`](#msv1_0lookuptoken)
- [`MsV1_0LuidLogon`](#msv1_0luidlogon)
- [`MsV1_0NetworkLogon`](#msv1_0networklogon)
- [`MsV1_0NoElevationLogon`](#msv1_0noelevationlogon)
- [`MsV1_0ReLogonUsers`](#msv1_0relogonusers)
- [`MsV1_0S4ULogon`](#msv1_0s4ulogon)
- [`MsV1_0SetProcessOption`](#msv1_0setprocessoption)
- [`MsV1_0SetThreadOption`](#msv1_0setthreadoption)
- [`MsV1_0SmartCardProfile`](#msv1_0smartcardprofile)
- [`MsV1_0SubAuth`](#msv1_0subauth)
- [`MsV1_0SubAuthLogon`](#msv1_0subauthlogon)
- [`MsV1_0ValidateAuth`](#msv1_0validateauth)
- [`MsV1_0VirtualLogon`](#msv1_0virtuallogon)
- [`MsV1_0WorkstationUnlockLogon`](#msv1_0workstationunlocklogon)
- [`MsvAvChannelBindings`](#msvavchannelbindings)
- [`MsvAvDnsComputerName`](#msvavdnscomputername)
- [`MsvAvDnsDomainName`](#msvavdnsdomainname)
- [`MsvAvDnsTreeName`](#msvavdnstreename)
- [`MsvAvEOL`](#msvaveol)
- [`MsvAvFlags`](#msvavflags)
- [`MsvAvNbComputerName`](#msvavnbcomputername)
- [`MsvAvNbDomainName`](#msvavnbdomainname)
- [`MsvAvRestrictions`](#msvavrestrictions)
- [`MsvAvTargetName`](#msvavtargetname)
- [`MsvAvTimestamp`](#msvavtimestamp)
- [`NEGOTIATE_MAX_PREFIX`](#negotiate_max_prefix)
- [`NegCallPackageMax`](#negcallpackagemax)
- [`NegEnumPackagePrefixes`](#negenumpackageprefixes)
- [`NegGetCallerName`](#neggetcallername)
- [`NegTransferCredentials`](#negtransfercredentials)
- [`PER_USER_AUDIT_FAILURE_EXCLUDE`](#per_user_audit_failure_exclude)
- [`PER_USER_AUDIT_FAILURE_INCLUDE`](#per_user_audit_failure_include)
- [`PER_USER_AUDIT_NONE`](#per_user_audit_none)
- [`PER_USER_AUDIT_SUCCESS_EXCLUDE`](#per_user_audit_success_exclude)
- [`PER_USER_AUDIT_SUCCESS_INCLUDE`](#per_user_audit_success_include)
- [`PER_USER_POLICY_UNCHANGED`](#per_user_policy_unchanged)
- [`PKU2U_CREDUI_CONTEXT_VERSION`](#pku2u_credui_context_version)
- [`POLICY_ALL_ACCESS`](#policy_all_access)
- [`POLICY_AUDIT_EVENT_FAILURE`](#policy_audit_event_failure)
- [`POLICY_AUDIT_EVENT_MASK`](#policy_audit_event_mask)
- [`POLICY_AUDIT_EVENT_NONE`](#policy_audit_event_none)
- [`POLICY_AUDIT_EVENT_SUCCESS`](#policy_audit_event_success)
- [`POLICY_AUDIT_EVENT_UNCHANGED`](#policy_audit_event_unchanged)
- [`POLICY_AUDIT_LOG_ADMIN`](#policy_audit_log_admin)
- [`POLICY_CREATE_ACCOUNT`](#policy_create_account)
- [`POLICY_CREATE_PRIVILEGE`](#policy_create_privilege)
- [`POLICY_CREATE_SECRET`](#policy_create_secret)
- [`POLICY_EXECUTE`](#policy_execute)
- [`POLICY_GET_PRIVATE_INFORMATION`](#policy_get_private_information)
- [`POLICY_LOOKUP_NAMES`](#policy_lookup_names)
- [`POLICY_NOTIFICATION`](#policy_notification)
- [`POLICY_READ`](#policy_read)
- [`POLICY_SERVER_ADMIN`](#policy_server_admin)
- [`POLICY_SET_AUDIT_REQUIREMENTS`](#policy_set_audit_requirements)
- [`POLICY_SET_DEFAULT_QUOTA_LIMITS`](#policy_set_default_quota_limits)
- [`POLICY_TRUST_ADMIN`](#policy_trust_admin)
- [`POLICY_VIEW_AUDIT_INFORMATION`](#policy_view_audit_information)
- [`POLICY_VIEW_LOCAL_INFORMATION`](#policy_view_local_information)
- [`POLICY_WRITE`](#policy_write)
- [`Pku2uCertificateS4ULogon`](#pku2ucertificates4ulogon)
- [`PolicyAccountDomainInformation`](#policyaccountdomaininformation)
- [`PolicyAuditEventsInformation`](#policyauditeventsinformation)
- [`PolicyAuditFullQueryInformation`](#policyauditfullqueryinformation)
- [`PolicyAuditFullSetInformation`](#policyauditfullsetinformation)
- [`PolicyAuditLogInformation`](#policyauditloginformation)
- [`PolicyDefaultQuotaInformation`](#policydefaultquotainformation)
- [`PolicyDnsDomainInformation`](#policydnsdomaininformation)
- [`PolicyDnsDomainInformationInt`](#policydnsdomaininformationint)
- [`PolicyDomainEfsInformation`](#policydomainefsinformation)
- [`PolicyDomainKerberosTicketInformation`](#policydomainkerberosticketinformation)
- [`PolicyLastEntry`](#policylastentry)
- [`PolicyLocalAccountDomainInformation`](#policylocalaccountdomaininformation)
- [`PolicyLsaServerRoleInformation`](#policylsaserverroleinformation)
- [`PolicyModificationInformation`](#policymodificationinformation)
- [`PolicyNotifyAccountDomainInformation`](#policynotifyaccountdomaininformation)
- [`PolicyNotifyAuditEventsInformation`](#policynotifyauditeventsinformation)
- [`PolicyNotifyDnsDomainInformation`](#policynotifydnsdomaininformation)
- [`PolicyNotifyDomainEfsInformation`](#policynotifydomainefsinformation)
- [`PolicyNotifyDomainKerberosTicketInformation`](#policynotifydomainkerberosticketinformation)
- [`PolicyNotifyGlobalSaclInformation`](#policynotifyglobalsaclinformation)
- [`PolicyNotifyMachineAccountPasswordInformation`](#policynotifymachineaccountpasswordinformation)
- [`PolicyNotifyMax`](#policynotifymax)
- [`PolicyNotifyServerRoleInformation`](#policynotifyserverroleinformation)
- [`PolicyPdAccountInformation`](#policypdaccountinformation)
- [`PolicyPrimaryDomainInformation`](#policyprimarydomaininformation)
- [`PolicyReplicaSourceInformation`](#policyreplicasourceinformation)
- [`PolicyServerRoleBackup`](#policyserverrolebackup)
- [`PolicyServerRolePrimary`](#policyserverroleprimary)
- [`RTL_ENCRYPT_MEMORY_SIZE`](#rtl_encrypt_memory_size)
- [`RTL_ENCRYPT_OPTION_CROSS_PROCESS`](#rtl_encrypt_option_cross_process)
- [`RTL_ENCRYPT_OPTION_SAME_LOGON`](#rtl_encrypt_option_same_logon)
- [`TRUST_ATTRIBUTES_USER`](#trust_attributes_user)
- [`TRUST_ATTRIBUTES_VALID`](#trust_attributes_valid)
- [`TRUST_ATTRIBUTE_CROSS_ORGANIZATION`](#trust_attribute_cross_organization)
- [`TRUST_ATTRIBUTE_CROSS_ORGANIZATION_NO_TGT_DELEGATION`](#trust_attribute_cross_organization_no_tgt_delegation)
- [`TRUST_ATTRIBUTE_FOREST_TRANSITIVE`](#trust_attribute_forest_transitive)
- [`TRUST_ATTRIBUTE_NON_TRANSITIVE`](#trust_attribute_non_transitive)
- [`TRUST_ATTRIBUTE_QUARANTINED_DOMAIN`](#trust_attribute_quarantined_domain)
- [`TRUST_ATTRIBUTE_TREAT_AS_EXTERNAL`](#trust_attribute_treat_as_external)
- [`TRUST_ATTRIBUTE_TRUST_USES_AES_KEYS`](#trust_attribute_trust_uses_aes_keys)
- [`TRUST_ATTRIBUTE_TRUST_USES_RC4_ENCRYPTION`](#trust_attribute_trust_uses_rc4_encryption)
- [`TRUST_ATTRIBUTE_UPLEVEL_ONLY`](#trust_attribute_uplevel_only)
- [`TRUST_ATTRIBUTE_WITHIN_FOREST`](#trust_attribute_within_forest)
- [`TRUST_AUTH_TYPE_CLEAR`](#trust_auth_type_clear)
- [`TRUST_AUTH_TYPE_NONE`](#trust_auth_type_none)
- [`TRUST_AUTH_TYPE_NT4OWF`](#trust_auth_type_nt4owf)
- [`TRUST_AUTH_TYPE_VERSION`](#trust_auth_type_version)
- [`TRUST_DIRECTION_BIDIRECTIONAL`](#trust_direction_bidirectional)
- [`TRUST_DIRECTION_DISABLED`](#trust_direction_disabled)
- [`TRUST_DIRECTION_INBOUND`](#trust_direction_inbound)
- [`TRUST_DIRECTION_OUTBOUND`](#trust_direction_outbound)
- [`TRUST_TYPE_DOWNLEVEL`](#trust_type_downlevel)
- [`TRUST_TYPE_MIT`](#trust_type_mit)
- [`TRUST_TYPE_UPLEVEL`](#trust_type_uplevel)
- [`TrustedControllersInformation`](#trustedcontrollersinformation)
- [`TrustedDomainAuthInformation`](#trusteddomainauthinformation)
- [`TrustedDomainAuthInformationInternal`](#trusteddomainauthinformationinternal)
- [`TrustedDomainFullInformation`](#trusteddomainfullinformation)
- [`TrustedDomainFullInformation2Internal`](#trusteddomainfullinformation2internal)
- [`TrustedDomainFullInformationInternal`](#trusteddomainfullinformationinternal)
- [`TrustedDomainInformationBasic`](#trusteddomaininformationbasic)
- [`TrustedDomainInformationEx`](#trusteddomaininformationex)
- [`TrustedDomainInformationEx2Internal`](#trusteddomaininformationex2internal)
- [`TrustedDomainNameInformation`](#trusteddomainnameinformation)
- [`TrustedDomainSupportedEncryptionTypes`](#trusteddomainsupportedencryptiontypes)
- [`TrustedPasswordInformation`](#trustedpasswordinformation)
- [`TrustedPosixOffsetInformation`](#trustedposixoffsetinformation)
- [`VALID_PER_USER_AUDIT_POLICY_FLAG`](#valid_per_user_audit_policy_flag)

**Type Aliases**

- [`KERB_CERTIFICATE_INFO_TYPE`](#kerb_certificate_info_type)
- [`KERB_LOGON_SUBMIT_TYPE`](#kerb_logon_submit_type)
- [`KERB_PROFILE_BUFFER_TYPE`](#kerb_profile_buffer_type)
- [`KERB_PROTOCOL_MESSAGE_TYPE`](#kerb_protocol_message_type)
- [`LPAUDIT_POLICY_INFORMATION`](#lpaudit_policy_information)
- [`LSA_ENUMERATION_HANDLE`](#lsa_enumeration_handle)
- [`LSA_FOREST_TRUST_COLLISION_RECORD_TYPE`](#lsa_forest_trust_collision_record_type)
- [`LSA_FOREST_TRUST_RECORD_TYPE`](#lsa_forest_trust_record_type)
- [`LSA_HANDLE`](#lsa_handle)
- [`MSV1_0_AVID`](#msv1_0_avid)
- [`MSV1_0_LOGON_SUBMIT_TYPE`](#msv1_0_logon_submit_type)
- [`MSV1_0_PROFILE_BUFFER_TYPE`](#msv1_0_profile_buffer_type)
- [`MSV1_0_PROTOCOL_MESSAGE_TYPE`](#msv1_0_protocol_message_type)
- [`NEGOTIATE_MESSAGES`](#negotiate_messages)
- [`PAUDIT_POLICY_INFORMATION`](#paudit_policy_information)
- [`PCAUDIT_POLICY_INFORMATION`](#pcaudit_policy_information)
- [`PCCENTRAL_ACCESS_POLICY`](#pccentral_access_policy)
- [`PCCENTRAL_ACCESS_POLICY_ENTRY`](#pccentral_access_policy_entry)
- [`PCENTRAL_ACCESS_POLICY`](#pcentral_access_policy)
- [`PCENTRAL_ACCESS_POLICY_ENTRY`](#pcentral_access_policy_entry)
- [`PDOMAIN_PASSWORD_INFORMATION`](#pdomain_password_information)
- [`PKDC_PROXY_CACHE_ENTRY_DATA`](#pkdc_proxy_cache_entry_data)
- [`PKERB_ADD_BINDING_CACHE_ENTRY_EX_REQUEST`](#pkerb_add_binding_cache_entry_ex_request)
- [`PKERB_ADD_BINDING_CACHE_ENTRY_REQUEST`](#pkerb_add_binding_cache_entry_request)
- [`PKERB_ADD_CREDENTIALS_REQUEST`](#pkerb_add_credentials_request)
- [`PKERB_ADD_CREDENTIALS_REQUEST_EX`](#pkerb_add_credentials_request_ex)
- [`PKERB_AUTH_DATA`](#pkerb_auth_data)
- [`PKERB_BINDING_CACHE_ENTRY_DATA`](#pkerb_binding_cache_entry_data)
- [`PKERB_CERTIFICATE_HASHINFO`](#pkerb_certificate_hashinfo)
- [`PKERB_CERTIFICATE_INFO`](#pkerb_certificate_info)
- [`PKERB_CERTIFICATE_INFO_TYPE`](#pkerb_certificate_info_type)
- [`PKERB_CERTIFICATE_LOGON`](#pkerb_certificate_logon)
- [`PKERB_CERTIFICATE_S4U_LOGON`](#pkerb_certificate_s4u_logon)
- [`PKERB_CERTIFICATE_UNLOCK_LOGON`](#pkerb_certificate_unlock_logon)
- [`PKERB_CHANGEPASSWORD_REQUEST`](#pkerb_changepassword_request)
- [`PKERB_CLEANUP_MACHINE_PKINIT_CREDS_REQUEST`](#pkerb_cleanup_machine_pkinit_creds_request)
- [`PKERB_CRYPTO_KEY`](#pkerb_crypto_key)
- [`PKERB_CRYPTO_KEY32`](#pkerb_crypto_key32)
- [`PKERB_DECRYPT_REQUEST`](#pkerb_decrypt_request)
- [`PKERB_DECRYPT_RESPONSE`](#pkerb_decrypt_response)
- [`PKERB_EXTERNAL_NAME`](#pkerb_external_name)
- [`PKERB_EXTERNAL_TICKET`](#pkerb_external_ticket)
- [`PKERB_INTERACTIVE_LOGON`](#pkerb_interactive_logon)
- [`PKERB_INTERACTIVE_PROFILE`](#pkerb_interactive_profile)
- [`PKERB_INTERACTIVE_UNLOCK_LOGON`](#pkerb_interactive_unlock_logon)
- [`PKERB_LOGON_SUBMIT_TYPE`](#pkerb_logon_submit_type)
- [`PKERB_NET_ADDRESS`](#pkerb_net_address)
- [`PKERB_NET_ADDRESSES`](#pkerb_net_addresses)
- [`PKERB_PROFILE_BUFFER_TYPE`](#pkerb_profile_buffer_type)
- [`PKERB_PROTOCOL_MESSAGE_TYPE`](#pkerb_protocol_message_type)
- [`PKERB_PURGE_BINDING_CACHE_REQUEST`](#pkerb_purge_binding_cache_request)
- [`PKERB_PURGE_KDC_PROXY_CACHE_REQUEST`](#pkerb_purge_kdc_proxy_cache_request)
- [`PKERB_PURGE_KDC_PROXY_CACHE_RESPONSE`](#pkerb_purge_kdc_proxy_cache_response)
- [`PKERB_PURGE_TKT_CACHE_EX_REQUEST`](#pkerb_purge_tkt_cache_ex_request)
- [`PKERB_PURGE_TKT_CACHE_REQUEST`](#pkerb_purge_tkt_cache_request)
- [`PKERB_QUERY_BINDING_CACHE_REQUEST`](#pkerb_query_binding_cache_request)
- [`PKERB_QUERY_BINDING_CACHE_RESPONSE`](#pkerb_query_binding_cache_response)
- [`PKERB_QUERY_DOMAIN_EXTENDED_POLICIES_REQUEST`](#pkerb_query_domain_extended_policies_request)
- [`PKERB_QUERY_DOMAIN_EXTENDED_POLICIES_RESPONSE`](#pkerb_query_domain_extended_policies_response)
- [`PKERB_QUERY_KDC_PROXY_CACHE_REQUEST`](#pkerb_query_kdc_proxy_cache_request)
- [`PKERB_QUERY_KDC_PROXY_CACHE_RESPONSE`](#pkerb_query_kdc_proxy_cache_response)
- [`PKERB_QUERY_S4U2PROXY_CACHE_REQUEST`](#pkerb_query_s4u2proxy_cache_request)
- [`PKERB_QUERY_S4U2PROXY_CACHE_RESPONSE`](#pkerb_query_s4u2proxy_cache_response)
- [`PKERB_QUERY_TKT_CACHE_EX2_RESPONSE`](#pkerb_query_tkt_cache_ex2_response)
- [`PKERB_QUERY_TKT_CACHE_EX3_RESPONSE`](#pkerb_query_tkt_cache_ex3_response)
- [`PKERB_QUERY_TKT_CACHE_EX_RESPONSE`](#pkerb_query_tkt_cache_ex_response)
- [`PKERB_QUERY_TKT_CACHE_REQUEST`](#pkerb_query_tkt_cache_request)
- [`PKERB_QUERY_TKT_CACHE_RESPONSE`](#pkerb_query_tkt_cache_response)
- [`PKERB_REFRESH_SCCRED_REQUEST`](#pkerb_refresh_sccred_request)
- [`PKERB_RETRIEVE_TKT_REQUEST`](#pkerb_retrieve_tkt_request)
- [`PKERB_RETRIEVE_TKT_RESPONSE`](#pkerb_retrieve_tkt_response)
- [`PKERB_S4U2PROXY_CACHE_ENTRY_INFO`](#pkerb_s4u2proxy_cache_entry_info)
- [`PKERB_S4U2PROXY_CRED`](#pkerb_s4u2proxy_cred)
- [`PKERB_S4U_LOGON`](#pkerb_s4u_logon)
- [`PKERB_SETPASSWORD_EX_REQUEST`](#pkerb_setpassword_ex_request)
- [`PKERB_SETPASSWORD_REQUEST`](#pkerb_setpassword_request)
- [`PKERB_SMART_CARD_LOGON`](#pkerb_smart_card_logon)
- [`PKERB_SMART_CARD_PROFILE`](#pkerb_smart_card_profile)
- [`PKERB_SMART_CARD_UNLOCK_LOGON`](#pkerb_smart_card_unlock_logon)
- [`PKERB_SUBMIT_TKT_REQUEST`](#pkerb_submit_tkt_request)
- [`PKERB_TICKET_CACHE_INFO`](#pkerb_ticket_cache_info)
- [`PKERB_TICKET_CACHE_INFO_EX`](#pkerb_ticket_cache_info_ex)
- [`PKERB_TICKET_CACHE_INFO_EX2`](#pkerb_ticket_cache_info_ex2)
- [`PKERB_TICKET_CACHE_INFO_EX3`](#pkerb_ticket_cache_info_ex3)
- [`PKERB_TICKET_LOGON`](#pkerb_ticket_logon)
- [`PKERB_TICKET_PROFILE`](#pkerb_ticket_profile)
- [`PKERB_TICKET_UNLOCK_LOGON`](#pkerb_ticket_unlock_logon)
- [`PKERB_TRANSFER_CRED_REQUEST`](#pkerb_transfer_cred_request)
- [`PKU2U_LOGON_SUBMIT_TYPE`](#pku2u_logon_submit_type)
- [`PLSA_AUTH_INFORMATION`](#plsa_auth_information)
- [`PLSA_ENUMERATION_HANDLE`](#plsa_enumeration_handle)
- [`PLSA_ENUMERATION_INFORMATION`](#plsa_enumeration_information)
- [`PLSA_FOREST_TRUST_BINARY_DATA`](#plsa_forest_trust_binary_data)
- [`PLSA_FOREST_TRUST_COLLISION_INFORMATION`](#plsa_forest_trust_collision_information)
- [`PLSA_FOREST_TRUST_COLLISION_RECORD`](#plsa_forest_trust_collision_record)
- [`PLSA_FOREST_TRUST_DOMAIN_INFO`](#plsa_forest_trust_domain_info)
- [`PLSA_FOREST_TRUST_INFORMATION`](#plsa_forest_trust_information)
- [`PLSA_FOREST_TRUST_RECORD`](#plsa_forest_trust_record)
- [`PLSA_HANDLE`](#plsa_handle)
- [`PLSA_LAST_INTER_LOGON_INFO`](#plsa_last_inter_logon_info)
- [`PLSA_TRANSLATED_SID`](#plsa_translated_sid)
- [`PMSV1_0_AV_PAIR`](#pmsv1_0_av_pair)
- [`PMSV1_0_CHANGEPASSWORD_REQUEST`](#pmsv1_0_changepassword_request)
- [`PMSV1_0_CHANGEPASSWORD_RESPONSE`](#pmsv1_0_changepassword_response)
- [`PMSV1_0_INTERACTIVE_LOGON`](#pmsv1_0_interactive_logon)
- [`PMSV1_0_INTERACTIVE_PROFILE`](#pmsv1_0_interactive_profile)
- [`PMSV1_0_LM20_LOGON`](#pmsv1_0_lm20_logon)
- [`PMSV1_0_LM20_LOGON_PROFILE`](#pmsv1_0_lm20_logon_profile)
- [`PMSV1_0_LOGON_SUBMIT_TYPE`](#pmsv1_0_logon_submit_type)
- [`PMSV1_0_NTLM3_RESPONSE`](#pmsv1_0_ntlm3_response)
- [`PMSV1_0_PASSTHROUGH_REQUEST`](#pmsv1_0_passthrough_request)
- [`PMSV1_0_PASSTHROUGH_RESPONSE`](#pmsv1_0_passthrough_response)
- [`PMSV1_0_PROFILE_BUFFER_TYPE`](#pmsv1_0_profile_buffer_type)
- [`PMSV1_0_PROTOCOL_MESSAGE_TYPE`](#pmsv1_0_protocol_message_type)
- [`PMSV1_0_S4U_LOGON`](#pmsv1_0_s4u_logon)
- [`PMSV1_0_SUBAUTH_LOGON`](#pmsv1_0_subauth_logon)
- [`PMSV1_0_SUBAUTH_REQUEST`](#pmsv1_0_subauth_request)
- [`PMSV1_0_SUBAUTH_RESPONSE`](#pmsv1_0_subauth_response)
- [`PMSV1_0_SUPPLEMENTAL_CREDENTIAL`](#pmsv1_0_supplemental_credential)
- [`PNEGOTIATE_CALLER_NAME_REQUEST`](#pnegotiate_caller_name_request)
- [`PNEGOTIATE_CALLER_NAME_RESPONSE`](#pnegotiate_caller_name_response)
- [`PNEGOTIATE_PACKAGE_PREFIX`](#pnegotiate_package_prefix)
- [`PNEGOTIATE_PACKAGE_PREFIXES`](#pnegotiate_package_prefixes)
- [`POLICY_AUDIT_EVENT_OPTIONS`](#policy_audit_event_options)
- [`POLICY_AUDIT_EVENT_TYPE`](#policy_audit_event_type)
- [`POLICY_DOMAIN_INFORMATION_CLASS`](#policy_domain_information_class)
- [`POLICY_INFORMATION_CLASS`](#policy_information_class)
- [`POLICY_LSA_SERVER_ROLE`](#policy_lsa_server_role)
- [`POLICY_NOTIFICATION_INFORMATION_CLASS`](#policy_notification_information_class)
- [`PPKU2U_CERTIFICATE_S4U_LOGON`](#ppku2u_certificate_s4u_logon)
- [`PPKU2U_CERT_BLOB`](#ppku2u_cert_blob)
- [`PPKU2U_CREDUI_CONTEXT`](#ppku2u_credui_context)
- [`PPKU2U_LOGON_SUBMIT_TYPE`](#ppku2u_logon_submit_type)
- [`PPOLICY_AUDIT_CATEGORIES_INFO`](#ppolicy_audit_categories_info)
- [`PPOLICY_AUDIT_EVENTS_INFO`](#ppolicy_audit_events_info)
- [`PPOLICY_AUDIT_EVENT_OPTIONS`](#ppolicy_audit_event_options)
- [`PPOLICY_AUDIT_EVENT_TYPE`](#ppolicy_audit_event_type)
- [`PPOLICY_AUDIT_FULL_QUERY_INFO`](#ppolicy_audit_full_query_info)
- [`PPOLICY_AUDIT_FULL_SET_INFO`](#ppolicy_audit_full_set_info)
- [`PPOLICY_AUDIT_LOG_INFO`](#ppolicy_audit_log_info)
- [`PPOLICY_AUDIT_SID_ARRAY`](#ppolicy_audit_sid_array)
- [`PPOLICY_AUDIT_SUBCATEGORIES_INFO`](#ppolicy_audit_subcategories_info)
- [`PPOLICY_DEFAULT_QUOTA_INFO`](#ppolicy_default_quota_info)
- [`PPOLICY_DOMAIN_EFS_INFO`](#ppolicy_domain_efs_info)
- [`PPOLICY_DOMAIN_INFORMATION_CLASS`](#ppolicy_domain_information_class)
- [`PPOLICY_DOMAIN_KERBEROS_TICKET_INFO`](#ppolicy_domain_kerberos_ticket_info)
- [`PPOLICY_INFORMATION_CLASS`](#ppolicy_information_class)
- [`PPOLICY_LSA_SERVER_ROLE`](#ppolicy_lsa_server_role)
- [`PPOLICY_LSA_SERVER_ROLE_INFO`](#ppolicy_lsa_server_role_info)
- [`PPOLICY_MODIFICATION_INFO`](#ppolicy_modification_info)
- [`PPOLICY_NOTIFICATION_INFORMATION_CLASS`](#ppolicy_notification_information_class)
- [`PPOLICY_PD_ACCOUNT_INFO`](#ppolicy_pd_account_info)
- [`PPOLICY_PRIMARY_DOMAIN_INFO`](#ppolicy_primary_domain_info)
- [`PPOLICY_REPLICA_SOURCE_INFO`](#ppolicy_replica_source_info)
- [`PSAM_INIT_NOTIFICATION_ROUTINE`](#psam_init_notification_routine)
- [`PSAM_PASSWORD_FILTER_ROUTINE`](#psam_password_filter_routine)
- [`PSAM_PASSWORD_NOTIFICATION_ROUTINE`](#psam_password_notification_routine)
- [`PSECURITY_LOGON_SESSION_DATA`](#psecurity_logon_session_data)
- [`PTRUSTED_CONTROLLERS_INFO`](#ptrusted_controllers_info)
- [`PTRUSTED_DOMAIN_AUTH_INFORMATION`](#ptrusted_domain_auth_information)
- [`PTRUSTED_DOMAIN_FULL_INFORMATION`](#ptrusted_domain_full_information)
- [`PTRUSTED_DOMAIN_FULL_INFORMATION2`](#ptrusted_domain_full_information2)
- [`PTRUSTED_DOMAIN_INFORMATION_BASIC`](#ptrusted_domain_information_basic)
- [`PTRUSTED_DOMAIN_INFORMATION_EX`](#ptrusted_domain_information_ex)
- [`PTRUSTED_DOMAIN_INFORMATION_EX2`](#ptrusted_domain_information_ex2)
- [`PTRUSTED_DOMAIN_NAME_INFO`](#ptrusted_domain_name_info)
- [`PTRUSTED_DOMAIN_SUPPORTED_ENCRYPTION_TYPES`](#ptrusted_domain_supported_encryption_types)
- [`PTRUSTED_INFORMATION_CLASS`](#ptrusted_information_class)
- [`PTRUSTED_PASSWORD_INFO`](#ptrusted_password_info)
- [`PTRUSTED_POSIX_OFFSET_INFO`](#ptrusted_posix_offset_info)
- [`TRUSTED_DOMAIN_INFORMATION_BASIC`](#trusted_domain_information_basic)
- [`TRUSTED_INFORMATION_CLASS`](#trusted_information_class)

---

## winapi::um::ntsecapi::AUDIT_ENUMERATE_USERS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_GENERIC_ALL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_GENERIC_EXECUTE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_GENERIC_READ

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_GENERIC_WRITE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_POLICY_INFORMATION

*Struct*

**Fields:**
- `AuditSubCategoryGuid: shared::guiddef::GUID`
- `AuditingInformation: shared::minwindef::ULONG`
- `AuditCategoryGuid: shared::guiddef::GUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> AUDIT_POLICY_INFORMATION`



## winapi::um::ntsecapi::AUDIT_QUERY_MISC_POLICY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_QUERY_SYSTEM_POLICY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_QUERY_USER_POLICY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_SET_MISC_POLICY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_SET_SYSTEM_POLICY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AUDIT_SET_USER_POLICY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::AuditCategoryAccountLogon

*Constant*: `POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::AuditCategoryAccountManagement

*Constant*: `POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::AuditCategoryDetailedTracking

*Constant*: `POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::AuditCategoryDirectoryServiceAccess

*Constant*: `POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::AuditCategoryLogon

*Constant*: `POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::AuditCategoryObjectAccess

*Constant*: `POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::AuditCategoryPolicyChange

*Constant*: `POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::AuditCategoryPrivilegeUse

*Constant*: `POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::AuditCategorySystem

*Constant*: `POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::AuditComputeEffectivePolicyBySid

*Function*

```rust
fn AuditComputeEffectivePolicyBySid(pSid: *const SID, pSubCategoryGuids: *const GUID, dwPolicyCount: ULONG, ppAuditPolicy: *mut PAUDIT_POLICY_INFORMATION) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditComputeEffectivePolicyByToken

*Function*

```rust
fn AuditComputeEffectivePolicyByToken(hTokenHandle: HANDLE, pSubCategoryGuids: *const GUID, dwPolicyCount: ULONG, ppAuditPolicy: *mut PAUDIT_POLICY_INFORMATION) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditEnumerateCategories

*Function*

```rust
fn AuditEnumerateCategories(ppAuditCategoriesArray: *mut *mut GUID, pdwCountReturned: PULONG) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditEnumeratePerUserPolicy

*Function*

```rust
fn AuditEnumeratePerUserPolicy(ppAuditSidArray: *mut PPOLICY_AUDIT_SID_ARRAY) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditEnumerateSubCategories

*Function*

```rust
fn AuditEnumerateSubCategories(pAuditCategoryGuid: *const GUID, bRetrieveAllSubCategories: BOOLEAN, ppAuditSubCategoriesArray: *mut *mut GUID, pdwCountReturned: PULONG) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditFree

*Function*

```rust
fn AuditFree(Buffer: PVOID)
```



## winapi::um::ntsecapi::AuditLookupCategoryGuidFromCategoryId

*Function*

```rust
fn AuditLookupCategoryGuidFromCategoryId(AuditCategoryId: POLICY_AUDIT_EVENT_TYPE, pAuditCategoryGuid: *mut GUID) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditLookupCategoryIdFromCategoryGuid

*Function*

```rust
fn AuditLookupCategoryIdFromCategoryGuid(pAuditCategoryGuid: *const GUID, pAuditCategoryId: PPOLICY_AUDIT_EVENT_TYPE) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditLookupCategoryNameA

*Function*

```rust
fn AuditLookupCategoryNameA(pAuditCategoryGuid: *const GUID, ppszCategoryName: *mut PSTR) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditLookupCategoryNameW

*Function*

```rust
fn AuditLookupCategoryNameW(pAuditCategoryGuid: *const GUID, ppszCategoryName: *mut PWSTR) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditLookupSubCategoryNameA

*Function*

```rust
fn AuditLookupSubCategoryNameA(pAuditSubCategoryGuid: *const GUID, ppszSubCategoryName: *mut PSTR) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditLookupSubCategoryNameW

*Function*

```rust
fn AuditLookupSubCategoryNameW(pAuditSubCategoryGuid: *const GUID, ppszSubCategoryName: *mut PWSTR) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditQueryGlobalSaclA

*Function*

```rust
fn AuditQueryGlobalSaclA(ObjectTypeName: PCSTR, Acl: *mut PACL) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditQueryGlobalSaclW

*Function*

```rust
fn AuditQueryGlobalSaclW(ObjectTypeName: PCWSTR, Acl: *mut PACL) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditQueryPerUserPolicy

*Function*

```rust
fn AuditQueryPerUserPolicy(pSid: *const SID, pSubCategoryGuids: *const GUID, PolicyCount: ULONG, ppAuditPolicy: *mut PAUDIT_POLICY_INFORMATION) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditQuerySecurity

*Function*

```rust
fn AuditQuerySecurity(SecurityInformation: SECURITY_INFORMATION, ppSecurityDescriptor: *mut PSECURITY_DESCRIPTOR) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditQuerySystemPolicy

*Function*

```rust
fn AuditQuerySystemPolicy(pSubCategoryGuids: *const GUID, PolicyCount: ULONG, ppAuditPolicy: *mut PAUDIT_POLICY_INFORMATION) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditSetGlobalSaclA

*Function*

```rust
fn AuditSetGlobalSaclA(ObjectTypeName: PCSTR, Acl: PACL) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditSetGlobalSaclW

*Function*

```rust
fn AuditSetGlobalSaclW(ObjectTypeName: PCWSTR, Acl: PACL) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditSetPerUserPolicy

*Function*

```rust
fn AuditSetPerUserPolicy(pSid: *const SID, pAuditPolicy: PCAUDIT_POLICY_INFORMATION, PolicyCount: ULONG) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditSetSecurity

*Function*

```rust
fn AuditSetSecurity(SecurityInformation: SECURITY_INFORMATION, pSecurityDescriptor: PSECURITY_DESCRIPTOR) -> BOOLEAN
```



## winapi::um::ntsecapi::AuditSetSystemPolicy

*Function*

```rust
fn AuditSetSystemPolicy(pAuditPolicy: PCAUDIT_POLICY_INFORMATION, PolicyCount: ULONG) -> BOOLEAN
```



## winapi::um::ntsecapi::Audit_AccountLogon

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountLogon_CredentialValidation

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountLogon_KerbCredentialValidation

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountLogon_Kerberos

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountLogon_Others

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountManagement

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountManagement_ApplicationGroup

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountManagement_ComputerAccount

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountManagement_DistributionGroup

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountManagement_Others

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountManagement_SecurityGroup

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_AccountManagement_UserAccount

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_DSAccess_DSAccess

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_DetailedTracking

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_DetailedTracking_DpapiActivity

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_DetailedTracking_ProcessCreation

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_DetailedTracking_ProcessTermination

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_DetailedTracking_RpcCall

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_DirectoryServiceAccess

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_DsAccess_AdAuditChanges

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Ds_DetailedReplication

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Ds_Replication

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_AccountLockout

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_Claims

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_IPSecMainMode

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_IPSecQuickMode

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_IPSecUserMode

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_Logoff

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_Logon

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_NPS

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_Others

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_Logon_SpecialLogon

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_ApplicationGenerated

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_CbacStaging

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_CertificationServices

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_DetailedFileShare

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_FileSystem

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_FirewallConnection

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_FirewallPacketDrops

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_Handle

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_Kernel

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_Other

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_Registry

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_RemovableStorage

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_Sam

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_ObjectAccess_Share

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PolicyChange

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PolicyChange_AuditPolicy

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PolicyChange_AuthenticationPolicy

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PolicyChange_AuthorizationPolicy

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PolicyChange_MpsscvRulePolicy

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PolicyChange_Others

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PolicyChange_WfpIPSecPolicy

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PrivilegeUse

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PrivilegeUse_NonSensitive

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PrivilegeUse_Others

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_PrivilegeUse_Sensitive

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_System

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_System_IPSecDriverEvents

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_System_Integrity

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_System_Others

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_System_SecurityStateChange

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::Audit_System_SecuritySubsystemExtension

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::um::ntsecapi::CENTRAL_ACCESS_POLICY

*Struct*

**Fields:**
- `CAPID: um::winnt::PSID`
- `Name: um::lsalookup::LSA_UNICODE_STRING`
- `Description: um::lsalookup::LSA_UNICODE_STRING`
- `ChangeId: um::lsalookup::LSA_UNICODE_STRING`
- `Flags: shared::minwindef::ULONG`
- `CAPECount: shared::minwindef::ULONG`
- `CAPEs: *mut PCENTRAL_ACCESS_POLICY_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CENTRAL_ACCESS_POLICY`



## winapi::um::ntsecapi::CENTRAL_ACCESS_POLICY_ENTRY

*Struct*

**Fields:**
- `Name: um::lsalookup::LSA_UNICODE_STRING`
- `Description: um::lsalookup::LSA_UNICODE_STRING`
- `ChangeId: um::lsalookup::LSA_UNICODE_STRING`
- `LengthAppliesTo: shared::minwindef::ULONG`
- `AppliesTo: shared::minwindef::PUCHAR`
- `LengthSD: shared::minwindef::ULONG`
- `SD: um::winnt::PSECURITY_DESCRIPTOR`
- `LengthStagedSD: shared::minwindef::ULONG`
- `StagedSD: um::winnt::PSECURITY_DESCRIPTOR`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CENTRAL_ACCESS_POLICY_ENTRY`



## winapi::um::ntsecapi::CENTRAL_ACCESS_POLICY_OWNER_RIGHTS_PRESENT_FLAG

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::CENTRAL_ACCESS_POLICY_STAGED_FLAG

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::CENTRAL_ACCESS_POLICY_STAGED_OWNER_RIGHTS_PRESENT_FLAG

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::CENTRAL_ACCESS_POLICY_VALID_FLAG_MASK

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::CertHashInfo

*Constant*: `KERB_CERTIFICATE_INFO_TYPE`



## winapi::um::ntsecapi::CollisionOther

*Constant*: `LSA_FOREST_TRUST_COLLISION_RECORD_TYPE`



## winapi::um::ntsecapi::CollisionTdo

*Constant*: `LSA_FOREST_TRUST_COLLISION_RECORD_TYPE`



## winapi::um::ntsecapi::CollisionXref

*Constant*: `LSA_FOREST_TRUST_COLLISION_RECORD_TYPE`



## winapi::um::ntsecapi::DOMAIN_LOCKOUT_ADMINS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::DOMAIN_NO_LM_OWF_CHANGE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::DOMAIN_PASSWORD_COMPLEX

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::DOMAIN_PASSWORD_INFORMATION

*Struct*

**Fields:**
- `MinPasswordLength: shared::minwindef::USHORT`
- `PasswordHistoryLength: shared::minwindef::USHORT`
- `PasswordProperties: shared::minwindef::ULONG`
- `MaxPasswordAge: um::winnt::LARGE_INTEGER`
- `MinPasswordAge: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_PASSWORD_INFORMATION`



## winapi::um::ntsecapi::DOMAIN_PASSWORD_NO_ANON_CHANGE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::DOMAIN_PASSWORD_NO_CLEAR_CHANGE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::DOMAIN_PASSWORD_STORE_CLEARTEXT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::DOMAIN_REFUSE_PASSWORD_CHANGE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::DS_UNKNOWN_ADDRESS_TYPE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::ForestTrustDomainInfo

*Constant*: `LSA_FOREST_TRUST_RECORD_TYPE`



## winapi::um::ntsecapi::ForestTrustRecordTypeLast

*Constant*: `LSA_FOREST_TRUST_RECORD_TYPE`



## winapi::um::ntsecapi::ForestTrustTopLevelName

*Constant*: `LSA_FOREST_TRUST_RECORD_TYPE`



## winapi::um::ntsecapi::ForestTrustTopLevelNameEx

*Constant*: `LSA_FOREST_TRUST_RECORD_TYPE`



## winapi::um::ntsecapi::KDC_PROXY_CACHE_ENTRY_DATA

*Struct*

**Fields:**
- `SinceLastUsed: shared::basetsd::ULONG64`
- `DomainName: um::subauth::UNICODE_STRING`
- `ProxyServerName: um::subauth::UNICODE_STRING`
- `ProxyServerVdir: um::subauth::UNICODE_STRING`
- `ProxyServerPort: shared::minwindef::USHORT`
- `LogonId: um::winnt::LUID`
- `CredUserName: um::subauth::UNICODE_STRING`
- `CredDomainName: um::subauth::UNICODE_STRING`
- `GlobalCache: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KDC_PROXY_CACHE_ENTRY_DATA`



## winapi::um::ntsecapi::KERBEROS_REVISION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERBEROS_VERSION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_ADD_BINDING_CACHE_ENTRY_EX_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `RealmName: um::subauth::UNICODE_STRING`
- `KdcAddress: um::subauth::UNICODE_STRING`
- `AddressType: shared::minwindef::ULONG`
- `DcFlags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_ADD_BINDING_CACHE_ENTRY_EX_REQUEST`



## winapi::um::ntsecapi::KERB_ADD_BINDING_CACHE_ENTRY_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `RealmName: um::subauth::UNICODE_STRING`
- `KdcAddress: um::subauth::UNICODE_STRING`
- `AddressType: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_ADD_BINDING_CACHE_ENTRY_REQUEST`



## winapi::um::ntsecapi::KERB_ADD_CREDENTIALS_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `UserName: um::subauth::UNICODE_STRING`
- `DomainName: um::subauth::UNICODE_STRING`
- `Password: um::subauth::UNICODE_STRING`
- `LogonId: um::winnt::LUID`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_ADD_CREDENTIALS_REQUEST`



## winapi::um::ntsecapi::KERB_ADD_CREDENTIALS_REQUEST_EX

*Struct*

**Fields:**
- `Credentials: KERB_ADD_CREDENTIALS_REQUEST`
- `PrincipalNameCount: shared::minwindef::ULONG`
- `PrincipalNames: [um::subauth::UNICODE_STRING; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_ADD_CREDENTIALS_REQUEST_EX`



## winapi::um::ntsecapi::KERB_AUTH_DATA

*Struct*

**Fields:**
- `Type: shared::minwindef::ULONG`
- `Length: shared::minwindef::ULONG`
- `Data: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_AUTH_DATA`



## winapi::um::ntsecapi::KERB_BINDING_CACHE_ENTRY_DATA

*Struct*

**Fields:**
- `DiscoveryTime: shared::basetsd::ULONG64`
- `RealmName: um::subauth::UNICODE_STRING`
- `KdcAddress: um::subauth::UNICODE_STRING`
- `AddressType: shared::minwindef::ULONG`
- `Flags: shared::minwindef::ULONG`
- `DcFlags: shared::minwindef::ULONG`
- `CacheFlags: shared::minwindef::ULONG`
- `KdcName: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_BINDING_CACHE_ENTRY_DATA`



## winapi::um::ntsecapi::KERB_CERTIFICATE_HASHINFO

*Struct*

**Fields:**
- `StoreNameLength: shared::minwindef::USHORT`
- `HashLength: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_CERTIFICATE_HASHINFO`



## winapi::um::ntsecapi::KERB_CERTIFICATE_INFO

*Struct*

**Fields:**
- `CertInfoSize: shared::minwindef::ULONG`
- `InfoType: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_CERTIFICATE_INFO`



## winapi::um::ntsecapi::KERB_CERTIFICATE_INFO_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::KERB_CERTIFICATE_LOGON

*Struct*

**Fields:**
- `MessageType: KERB_LOGON_SUBMIT_TYPE`
- `DomainName: um::subauth::UNICODE_STRING`
- `UserName: um::subauth::UNICODE_STRING`
- `Pin: um::subauth::UNICODE_STRING`
- `Flags: shared::minwindef::ULONG`
- `CspDataLength: shared::minwindef::ULONG`
- `CspData: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_CERTIFICATE_LOGON`



## winapi::um::ntsecapi::KERB_CERTIFICATE_LOGON_FLAG_CHECK_DUPLICATES

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_CERTIFICATE_LOGON_FLAG_USE_CERTIFICATE_INFO

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_CERTIFICATE_S4U_LOGON

*Struct*

**Fields:**
- `MessageType: KERB_LOGON_SUBMIT_TYPE`
- `Flags: shared::minwindef::ULONG`
- `UserPrincipalName: um::subauth::UNICODE_STRING`
- `DomainName: um::subauth::UNICODE_STRING`
- `CertificateLength: shared::minwindef::ULONG`
- `Certificate: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_CERTIFICATE_S4U_LOGON`



## winapi::um::ntsecapi::KERB_CERTIFICATE_S4U_LOGON_FLAG_CHECK_DUPLICATES

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_CERTIFICATE_S4U_LOGON_FLAG_CHECK_LOGONHOURS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_CERTIFICATE_S4U_LOGON_FLAG_FAIL_IF_NT_AUTH_POLICY_REQUIRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_CERTIFICATE_S4U_LOGON_FLAG_IDENTIFY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_CERTIFICATE_UNLOCK_LOGON

*Struct*

**Fields:**
- `Logon: KERB_CERTIFICATE_LOGON`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_CERTIFICATE_UNLOCK_LOGON`



## winapi::um::ntsecapi::KERB_CHANGEPASSWORD_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `DomainName: um::subauth::UNICODE_STRING`
- `AccountName: um::subauth::UNICODE_STRING`
- `OldPassword: um::subauth::UNICODE_STRING`
- `NewPassword: um::subauth::UNICODE_STRING`
- `Impersonating: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_CHANGEPASSWORD_REQUEST`



## winapi::um::ntsecapi::KERB_CHECKSUM_CRC32

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_DES_MAC

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_DES_MAC_MD5

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_HMAC_MD5

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_HMAC_SHA1_96_AES128

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_HMAC_SHA1_96_AES128_Ki

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_HMAC_SHA1_96_AES256

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_HMAC_SHA1_96_AES256_Ki

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_KRB_DES_MAC

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_KRB_DES_MAC_K

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_LM

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_MD25

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_MD4

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_MD5

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_MD5_DES

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_MD5_HMAC

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_NONE

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_RC4_MD5

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_REAL_CRC32

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_SHA1

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CHECKSUM_SHA1_NEW

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_CLEANUP_MACHINE_PKINIT_CREDS_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_CLEANUP_MACHINE_PKINIT_CREDS_REQUEST`



## winapi::um::ntsecapi::KERB_CRYPTO_KEY

*Struct*

**Fields:**
- `KeyType: um::winnt::LONG`
- `Length: shared::minwindef::ULONG`
- `Value: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_CRYPTO_KEY`



## winapi::um::ntsecapi::KERB_CRYPTO_KEY32

*Struct*

**Fields:**
- `KeyType: um::winnt::LONG`
- `Length: shared::minwindef::ULONG`
- `Offset: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_CRYPTO_KEY32`



## winapi::um::ntsecapi::KERB_DECRYPT_FLAG_DEFAULT_KEY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_DECRYPT_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `LogonId: um::winnt::LUID`
- `Flags: shared::minwindef::ULONG`
- `CryptoType: um::winnt::LONG`
- `KeyUsage: um::winnt::LONG`
- `Key: KERB_CRYPTO_KEY`
- `EncryptedDataSize: shared::minwindef::ULONG`
- `InitialVectorSize: shared::minwindef::ULONG`
- `InitialVector: shared::minwindef::PUCHAR`
- `EncryptedData: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_DECRYPT_REQUEST`



## winapi::um::ntsecapi::KERB_DECRYPT_RESPONSE

*Struct*

**Fields:**
- `DecryptedData: [shared::minwindef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_DECRYPT_RESPONSE`



## winapi::um::ntsecapi::KERB_ETYPE_AES128_CTS_HMAC_SHA1_96

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_AES128_CTS_HMAC_SHA1_96_PLAIN

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_AES256_CTS_HMAC_SHA1_96

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_AES256_CTS_HMAC_SHA1_96_PLAIN

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DES3_CBC_MD5

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DES3_CBC_SHA1

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DES3_CBC_SHA1_KD

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DES_CBC_CRC

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DES_CBC_MD4

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DES_CBC_MD5

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DES_CBC_MD5_NT

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DES_EDE3_CBC_ENV

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DES_PLAIN

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DSA_SHA1_CMS

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_DSA_SIGN

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_NULL

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_PKCS7_PUB

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC2_CBC_ENV

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_HMAC_NT

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_HMAC_NT_EXP

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_HMAC_OLD

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_HMAC_OLD_EXP

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_LM

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_MD4

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_PLAIN

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_PLAIN2

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_PLAIN_EXP

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_PLAIN_OLD

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_PLAIN_OLD_EXP

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RC4_SHA

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RSA_ENV

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RSA_ES_OEAP_ENV

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RSA_MD5_CMS

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RSA_PRIV

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RSA_PUB

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RSA_PUB_MD5

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RSA_PUB_SHA1

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_ETYPE_RSA_SHA1_CMS

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KERB_EXTERNAL_NAME

*Struct*

**Fields:**
- `NameType: um::winnt::SHORT`
- `NameCount: shared::minwindef::USHORT`
- `Names: [um::subauth::UNICODE_STRING; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_EXTERNAL_NAME`



## winapi::um::ntsecapi::KERB_EXTERNAL_TICKET

*Struct*

**Fields:**
- `ServiceName: PKERB_EXTERNAL_NAME`
- `TargetName: PKERB_EXTERNAL_NAME`
- `ClientName: PKERB_EXTERNAL_NAME`
- `DomainName: um::subauth::UNICODE_STRING`
- `TargetDomainName: um::subauth::UNICODE_STRING`
- `AltTargetDomainName: um::subauth::UNICODE_STRING`
- `SessionKey: KERB_CRYPTO_KEY`
- `TicketFlags: shared::minwindef::ULONG`
- `Flags: shared::minwindef::ULONG`
- `KeyExpirationTime: um::winnt::LARGE_INTEGER`
- `StartTime: um::winnt::LARGE_INTEGER`
- `EndTime: um::winnt::LARGE_INTEGER`
- `RenewUntil: um::winnt::LARGE_INTEGER`
- `TimeSkew: um::winnt::LARGE_INTEGER`
- `EncodedTicketSize: shared::minwindef::ULONG`
- `EncodedTicket: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_EXTERNAL_TICKET`



## winapi::um::ntsecapi::KERB_INTERACTIVE_LOGON

*Struct*

**Fields:**
- `MessageType: KERB_LOGON_SUBMIT_TYPE`
- `LogonDomainName: um::subauth::UNICODE_STRING`
- `UserName: um::subauth::UNICODE_STRING`
- `Password: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_INTERACTIVE_LOGON`



## winapi::um::ntsecapi::KERB_INTERACTIVE_PROFILE

*Struct*

**Fields:**
- `MessageType: KERB_PROFILE_BUFFER_TYPE`
- `LogonCount: shared::minwindef::USHORT`
- `BadPasswordCount: shared::minwindef::USHORT`
- `LogonTime: um::winnt::LARGE_INTEGER`
- `LogoffTime: um::winnt::LARGE_INTEGER`
- `KickOffTime: um::winnt::LARGE_INTEGER`
- `PasswordLastSet: um::winnt::LARGE_INTEGER`
- `PasswordCanChange: um::winnt::LARGE_INTEGER`
- `PasswordMustChange: um::winnt::LARGE_INTEGER`
- `LogonScript: um::subauth::UNICODE_STRING`
- `HomeDirectory: um::subauth::UNICODE_STRING`
- `FullName: um::subauth::UNICODE_STRING`
- `ProfilePath: um::subauth::UNICODE_STRING`
- `HomeDirectoryDrive: um::subauth::UNICODE_STRING`
- `LogonServer: um::subauth::UNICODE_STRING`
- `UserFlags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_INTERACTIVE_PROFILE`



## winapi::um::ntsecapi::KERB_INTERACTIVE_UNLOCK_LOGON

*Struct*

**Fields:**
- `Logon: KERB_INTERACTIVE_LOGON`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_INTERACTIVE_UNLOCK_LOGON`



## winapi::um::ntsecapi::KERB_LOGON_SUBMIT_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::KERB_NET_ADDRESS

*Struct*

**Fields:**
- `Family: shared::minwindef::ULONG`
- `Length: shared::minwindef::ULONG`
- `Address: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_NET_ADDRESS`



## winapi::um::ntsecapi::KERB_NET_ADDRESSES

*Struct*

**Fields:**
- `Number: shared::minwindef::ULONG`
- `Addresses: [KERB_NET_ADDRESS; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_NET_ADDRESSES`



## winapi::um::ntsecapi::KERB_PROFILE_BUFFER_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::KERB_PROTOCOL_MESSAGE_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::KERB_PURGE_ALL_TICKETS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_PURGE_BINDING_CACHE_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_PURGE_BINDING_CACHE_REQUEST`



## winapi::um::ntsecapi::KERB_PURGE_KDC_PROXY_CACHE_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `Flags: shared::minwindef::ULONG`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_PURGE_KDC_PROXY_CACHE_REQUEST`



## winapi::um::ntsecapi::KERB_PURGE_KDC_PROXY_CACHE_RESPONSE

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `CountOfPurged: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_PURGE_KDC_PROXY_CACHE_RESPONSE`



## winapi::um::ntsecapi::KERB_PURGE_TKT_CACHE_EX_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `LogonId: um::winnt::LUID`
- `Flags: shared::minwindef::ULONG`
- `TicketTemplate: KERB_TICKET_CACHE_INFO_EX`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_PURGE_TKT_CACHE_EX_REQUEST`



## winapi::um::ntsecapi::KERB_PURGE_TKT_CACHE_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `LogonId: um::winnt::LUID`
- `ServerName: um::subauth::UNICODE_STRING`
- `RealmName: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_PURGE_TKT_CACHE_REQUEST`



## winapi::um::ntsecapi::KERB_QUERY_BINDING_CACHE_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_BINDING_CACHE_REQUEST`



## winapi::um::ntsecapi::KERB_QUERY_BINDING_CACHE_RESPONSE

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `CountOfEntries: shared::minwindef::ULONG`
- `Entries: PKERB_BINDING_CACHE_ENTRY_DATA`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_BINDING_CACHE_RESPONSE`



## winapi::um::ntsecapi::KERB_QUERY_DOMAIN_EXTENDED_POLICIES_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `Flags: shared::minwindef::ULONG`
- `DomainName: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_DOMAIN_EXTENDED_POLICIES_REQUEST`



## winapi::um::ntsecapi::KERB_QUERY_DOMAIN_EXTENDED_POLICIES_RESPONSE

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `Flags: shared::minwindef::ULONG`
- `ExtendedPolicies: shared::minwindef::ULONG`
- `DsFlags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_DOMAIN_EXTENDED_POLICIES_RESPONSE`



## winapi::um::ntsecapi::KERB_QUERY_KDC_PROXY_CACHE_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `Flags: shared::minwindef::ULONG`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_KDC_PROXY_CACHE_REQUEST`



## winapi::um::ntsecapi::KERB_QUERY_KDC_PROXY_CACHE_RESPONSE

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `CountOfEntries: shared::minwindef::ULONG`
- `Entries: PKDC_PROXY_CACHE_ENTRY_DATA`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_KDC_PROXY_CACHE_RESPONSE`



## winapi::um::ntsecapi::KERB_QUERY_S4U2PROXY_CACHE_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `Flags: shared::minwindef::ULONG`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_S4U2PROXY_CACHE_REQUEST`



## winapi::um::ntsecapi::KERB_QUERY_S4U2PROXY_CACHE_RESPONSE

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `CountOfCreds: shared::minwindef::ULONG`
- `Creds: PKERB_S4U2PROXY_CRED`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_S4U2PROXY_CACHE_RESPONSE`



## winapi::um::ntsecapi::KERB_QUERY_TKT_CACHE_EX2_RESPONSE

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `CountOfTickets: shared::minwindef::ULONG`
- `Tickets: [KERB_TICKET_CACHE_INFO_EX2; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_TKT_CACHE_EX2_RESPONSE`



## winapi::um::ntsecapi::KERB_QUERY_TKT_CACHE_EX3_RESPONSE

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `CountOfTickets: shared::minwindef::ULONG`
- `Tickets: [KERB_TICKET_CACHE_INFO_EX3; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_TKT_CACHE_EX3_RESPONSE`



## winapi::um::ntsecapi::KERB_QUERY_TKT_CACHE_EX_RESPONSE

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `CountOfTickets: shared::minwindef::ULONG`
- `Tickets: [KERB_TICKET_CACHE_INFO_EX; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_TKT_CACHE_EX_RESPONSE`



## winapi::um::ntsecapi::KERB_QUERY_TKT_CACHE_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_TKT_CACHE_REQUEST`



## winapi::um::ntsecapi::KERB_QUERY_TKT_CACHE_RESPONSE

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `CountOfTickets: shared::minwindef::ULONG`
- `Tickets: [KERB_TICKET_CACHE_INFO; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_QUERY_TKT_CACHE_RESPONSE`



## winapi::um::ntsecapi::KERB_REFRESH_SCCRED_GETTGT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_REFRESH_SCCRED_RELEASE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_REFRESH_SCCRED_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `CredentialBlob: um::subauth::UNICODE_STRING`
- `LogonId: um::winnt::LUID`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_REFRESH_SCCRED_REQUEST`



## winapi::um::ntsecapi::KERB_REQUEST_ADD_CREDENTIAL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_REQUEST_REMOVE_CREDENTIAL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_REQUEST_REPLACE_CREDENTIAL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_RETRIEVE_TICKET_AS_KERB_CRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_RETRIEVE_TICKET_CACHE_TICKET

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_RETRIEVE_TICKET_DEFAULT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_RETRIEVE_TICKET_DONT_USE_CACHE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_RETRIEVE_TICKET_MAX_LIFETIME

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_RETRIEVE_TICKET_USE_CACHE_ONLY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_RETRIEVE_TICKET_USE_CREDHANDLE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_RETRIEVE_TICKET_WITH_SEC_CRED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_RETRIEVE_TKT_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `LogonId: um::winnt::LUID`
- `TargetName: um::subauth::UNICODE_STRING`
- `TicketFlags: shared::minwindef::ULONG`
- `CacheOptions: shared::minwindef::ULONG`
- `EncryptionType: um::winnt::LONG`
- `CredentialsHandle: shared::sspi::SecHandle`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_RETRIEVE_TKT_REQUEST`



## winapi::um::ntsecapi::KERB_RETRIEVE_TKT_RESPONSE

*Struct*

**Fields:**
- `Ticket: KERB_EXTERNAL_TICKET`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_RETRIEVE_TKT_RESPONSE`



## winapi::um::ntsecapi::KERB_S4U2PROXY_CACHE_ENTRY_INFO

*Struct*

**Fields:**
- `ServerName: um::subauth::UNICODE_STRING`
- `Flags: shared::minwindef::ULONG`
- `LastStatus: shared::ntdef::NTSTATUS`
- `Expiry: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_S4U2PROXY_CACHE_ENTRY_INFO`



## winapi::um::ntsecapi::KERB_S4U2PROXY_CACHE_ENTRY_INFO_FLAG_NEGATIVE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_S4U2PROXY_CRED

*Struct*

**Fields:**
- `UserName: um::subauth::UNICODE_STRING`
- `DomainName: um::subauth::UNICODE_STRING`
- `Flags: shared::minwindef::ULONG`
- `LastStatus: shared::ntdef::NTSTATUS`
- `Expiry: um::winnt::LARGE_INTEGER`
- `CountOfEntries: shared::minwindef::ULONG`
- `Entries: PKERB_S4U2PROXY_CACHE_ENTRY_INFO`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_S4U2PROXY_CRED`



## winapi::um::ntsecapi::KERB_S4U2PROXY_CRED_FLAG_NEGATIVE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_S4U_LOGON

*Struct*

**Fields:**
- `MessageType: KERB_LOGON_SUBMIT_TYPE`
- `Flags: shared::minwindef::ULONG`
- `ClientUpn: um::subauth::UNICODE_STRING`
- `ClientRealm: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_S4U_LOGON`



## winapi::um::ntsecapi::KERB_S4U_LOGON_FLAG_CHECK_LOGONHOURS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_S4U_LOGON_FLAG_IDENTIFY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_SETPASSWORD_EX_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `LogonId: um::winnt::LUID`
- `CredentialsHandle: shared::sspi::SecHandle`
- `Flags: shared::minwindef::ULONG`
- `AccountRealm: um::subauth::UNICODE_STRING`
- `AccountName: um::subauth::UNICODE_STRING`
- `Password: um::subauth::UNICODE_STRING`
- `ClientRealm: um::subauth::UNICODE_STRING`
- `ClientName: um::subauth::UNICODE_STRING`
- `Impersonating: um::winnt::BOOLEAN`
- `KdcAddress: um::subauth::UNICODE_STRING`
- `KdcAddressType: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_SETPASSWORD_EX_REQUEST`



## winapi::um::ntsecapi::KERB_SETPASSWORD_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `LogonId: um::winnt::LUID`
- `CredentialsHandle: shared::sspi::SecHandle`
- `Flags: shared::minwindef::ULONG`
- `DomainName: um::subauth::UNICODE_STRING`
- `AccountName: um::subauth::UNICODE_STRING`
- `Password: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_SETPASSWORD_REQUEST`



## winapi::um::ntsecapi::KERB_SETPASS_USE_CREDHANDLE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_SETPASS_USE_LOGONID

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_SMART_CARD_LOGON

*Struct*

**Fields:**
- `MessageType: KERB_LOGON_SUBMIT_TYPE`
- `Pin: um::subauth::UNICODE_STRING`
- `CspDataLength: shared::minwindef::ULONG`
- `CspData: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_SMART_CARD_LOGON`



## winapi::um::ntsecapi::KERB_SMART_CARD_PROFILE

*Struct*

**Fields:**
- `Profile: KERB_INTERACTIVE_PROFILE`
- `CertificateSize: shared::minwindef::ULONG`
- `CertificateData: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_SMART_CARD_PROFILE`



## winapi::um::ntsecapi::KERB_SMART_CARD_UNLOCK_LOGON

*Struct*

**Fields:**
- `Logon: KERB_SMART_CARD_LOGON`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_SMART_CARD_UNLOCK_LOGON`



## winapi::um::ntsecapi::KERB_SUBMIT_TKT_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `LogonId: um::winnt::LUID`
- `Flags: shared::minwindef::ULONG`
- `Key: KERB_CRYPTO_KEY32`
- `KerbCredSize: shared::minwindef::ULONG`
- `KerbCredOffset: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_SUBMIT_TKT_REQUEST`



## winapi::um::ntsecapi::KERB_TICKET_CACHE_INFO

*Struct*

**Fields:**
- `ServerName: um::subauth::UNICODE_STRING`
- `RealmName: um::subauth::UNICODE_STRING`
- `StartTime: um::winnt::LARGE_INTEGER`
- `EndTime: um::winnt::LARGE_INTEGER`
- `RenewTime: um::winnt::LARGE_INTEGER`
- `EncryptionType: um::winnt::LONG`
- `TicketFlags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_TICKET_CACHE_INFO`



## winapi::um::ntsecapi::KERB_TICKET_CACHE_INFO_EX

*Struct*

**Fields:**
- `ClientName: um::subauth::UNICODE_STRING`
- `ClientRealm: um::subauth::UNICODE_STRING`
- `ServerName: um::subauth::UNICODE_STRING`
- `ServerRealm: um::subauth::UNICODE_STRING`
- `StartTime: um::winnt::LARGE_INTEGER`
- `EndTime: um::winnt::LARGE_INTEGER`
- `RenewTime: um::winnt::LARGE_INTEGER`
- `EncryptionType: um::winnt::LONG`
- `TicketFlags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_TICKET_CACHE_INFO_EX`



## winapi::um::ntsecapi::KERB_TICKET_CACHE_INFO_EX2

*Struct*

**Fields:**
- `ClientName: um::subauth::UNICODE_STRING`
- `ClientRealm: um::subauth::UNICODE_STRING`
- `ServerName: um::subauth::UNICODE_STRING`
- `ServerRealm: um::subauth::UNICODE_STRING`
- `StartTime: um::winnt::LARGE_INTEGER`
- `EndTime: um::winnt::LARGE_INTEGER`
- `RenewTime: um::winnt::LARGE_INTEGER`
- `EncryptionType: um::winnt::LONG`
- `TicketFlags: shared::minwindef::ULONG`
- `SessionKeyType: shared::minwindef::ULONG`
- `BranchId: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_TICKET_CACHE_INFO_EX2`



## winapi::um::ntsecapi::KERB_TICKET_CACHE_INFO_EX3

*Struct*

**Fields:**
- `ClientName: um::subauth::UNICODE_STRING`
- `ClientRealm: um::subauth::UNICODE_STRING`
- `ServerName: um::subauth::UNICODE_STRING`
- `ServerRealm: um::subauth::UNICODE_STRING`
- `StartTime: um::winnt::LARGE_INTEGER`
- `EndTime: um::winnt::LARGE_INTEGER`
- `RenewTime: um::winnt::LARGE_INTEGER`
- `EncryptionType: um::winnt::LONG`
- `TicketFlags: shared::minwindef::ULONG`
- `SessionKeyType: shared::minwindef::ULONG`
- `BranchId: shared::minwindef::ULONG`
- `CacheFlags: shared::minwindef::ULONG`
- `KdcCalled: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_TICKET_CACHE_INFO_EX3`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_cname_in_pa_data

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_enc_pa_rep

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_forwardable

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_forwarded

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_hw_authent

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_initial

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_invalid

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_may_postdate

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_name_canonicalize

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_ok_as_delegate

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_postdated

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_pre_authent

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_proxiable

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_proxy

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_renewable

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_reserved

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_FLAGS_reserved1

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TICKET_LOGON

*Struct*

**Fields:**
- `MessageType: KERB_LOGON_SUBMIT_TYPE`
- `Flags: shared::minwindef::ULONG`
- `ServiceTicketLength: shared::minwindef::ULONG`
- `TicketGrantingTicketLength: shared::minwindef::ULONG`
- `ServiceTicket: shared::minwindef::PUCHAR`
- `TicketGrantingTicket: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_TICKET_LOGON`



## winapi::um::ntsecapi::KERB_TICKET_PROFILE

*Struct*

**Fields:**
- `Profile: KERB_INTERACTIVE_PROFILE`
- `SessionKey: KERB_CRYPTO_KEY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_TICKET_PROFILE`



## winapi::um::ntsecapi::KERB_TICKET_UNLOCK_LOGON

*Struct*

**Fields:**
- `Logon: KERB_TICKET_LOGON`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_TICKET_UNLOCK_LOGON`



## winapi::um::ntsecapi::KERB_TRANSFER_CRED_CLEANUP_CREDENTIALS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_TRANSFER_CRED_REQUEST

*Struct*

**Fields:**
- `MessageType: KERB_PROTOCOL_MESSAGE_TYPE`
- `OriginLogonId: um::winnt::LUID`
- `DestinationLogonId: um::winnt::LUID`
- `Flags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KERB_TRANSFER_CRED_REQUEST`



## winapi::um::ntsecapi::KERB_TRANSFER_CRED_WITH_TICKETS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_USE_DEFAULT_TICKET_FLAGS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KERB_WRAP_NO_ENCRYPT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::KRB_NT_ENTERPRISE_PRINCIPAL

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_ENT_PRINCIPAL_AND_ID

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_MS_BRANCH_ID

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_MS_PRINCIPAL

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_MS_PRINCIPAL_AND_ID

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_PRINCIPAL

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_PRINCIPAL_AND_ID

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_SRV_HST

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_SRV_INST

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_SRV_INST_AND_ID

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_SRV_XHST

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_UID

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_UNKNOWN

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_WELLKNOWN

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KRB_NT_X500_PRINCIPAL

*Constant*: `um::winnt::LONG`



## winapi::um::ntsecapi::KerbAddBindingCacheEntryExMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbAddBindingCacheEntryMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbAddExtraCredentialsExMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbAddExtraCredentialsMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbCertificateLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbCertificateS4ULogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbCertificateUnlockLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbChangeMachinePasswordMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbChangePasswordMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbCleanupMachinePkinitCredsMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbDebugRequestMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbDecryptDataMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbInteractiveLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbInteractiveProfile

*Constant*: `KERB_PROFILE_BUFFER_TYPE`



## winapi::um::ntsecapi::KerbLuidLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbNoElevationLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbPinKdcMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbProxyLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbPurgeBindingCacheMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbPurgeKdcProxyCacheMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbPurgeTicketCacheExMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbPurgeTicketCacheMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbQueryBindingCacheMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbQueryDomainExtendedPoliciesMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbQueryKdcProxyCacheMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbQueryS4U2ProxyCacheMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbQuerySupplementalCredentialsMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbQueryTicketCacheEx2Message

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbQueryTicketCacheEx3Message

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbQueryTicketCacheExMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbQueryTicketCacheMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbRefreshSmartcardCredentialsMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbRetrieveEncodedTicketMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbRetrieveTicketMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbS4ULogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbSetPasswordExMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbSetPasswordMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbSmartCardLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbSmartCardProfile

*Constant*: `KERB_PROFILE_BUFFER_TYPE`



## winapi::um::ntsecapi::KerbSmartCardUnlockLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbSubmitTicketMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbTicketLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbTicketProfile

*Constant*: `KERB_PROFILE_BUFFER_TYPE`



## winapi::um::ntsecapi::KerbTicketUnlockLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::KerbTransferCredentialsMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbUnpinAllKdcsMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbUpdateAddressesMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbVerifyCredentialsMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbVerifyPacMessage

*Constant*: `KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::KerbWorkstationUnlockLogon

*Constant*: `KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::LOGON_CACHED_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_EXTRA_SIDS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_GRACE_LOGON

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_GUEST

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_LM_V2

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_MANAGED_SERVICE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_NOENCRYPTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_NO_ELEVATION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_NO_OPTIMIZED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_NTLMV2_ENABLED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_NTLM_V2

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_NT_V2

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_OPTIMIZED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_PKINIT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_PROFILE_PATH_RETURNED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_RESOURCE_GROUPS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_SERVER_TRUST_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_SUBAUTH_SESSION_KEY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_USED_LM_PASSWORD

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LOGON_WINLOGON

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LPAUDIT_POLICY_INFORMATION

*Type Alias*: `PAUDIT_POLICY_INFORMATION`



## winapi::um::ntsecapi::LSASETCAPS_RELOAD_FLAG

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSASETCAPS_VALID_FLAG_MASK

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_AUTH_INFORMATION

*Struct*

**Fields:**
- `LastUpdateTime: um::winnt::LARGE_INTEGER`
- `AuthType: shared::minwindef::ULONG`
- `AuthInfoLength: shared::minwindef::ULONG`
- `AuthInfo: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_AUTH_INFORMATION`



## winapi::um::ntsecapi::LSA_ENUMERATION_HANDLE

*Type Alias*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_ENUMERATION_INFORMATION

*Struct*

**Fields:**
- `Sid: um::winnt::PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_ENUMERATION_INFORMATION`



## winapi::um::ntsecapi::LSA_FOREST_TRUST_BINARY_DATA

*Struct*

**Fields:**
- `Length: shared::minwindef::ULONG`
- `Buffer: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_FOREST_TRUST_BINARY_DATA`



## winapi::um::ntsecapi::LSA_FOREST_TRUST_COLLISION_INFORMATION

*Struct*

**Fields:**
- `RecordCount: shared::minwindef::ULONG`
- `Entries: *mut PLSA_FOREST_TRUST_COLLISION_RECORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_FOREST_TRUST_COLLISION_INFORMATION`



## winapi::um::ntsecapi::LSA_FOREST_TRUST_COLLISION_RECORD

*Struct*

**Fields:**
- `Index: shared::minwindef::ULONG`
- `Type: LSA_FOREST_TRUST_COLLISION_RECORD_TYPE`
- `Flags: shared::minwindef::ULONG`
- `Name: um::lsalookup::LSA_UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_FOREST_TRUST_COLLISION_RECORD`



## winapi::um::ntsecapi::LSA_FOREST_TRUST_COLLISION_RECORD_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::LSA_FOREST_TRUST_DOMAIN_INFO

*Struct*

**Fields:**
- `Sid: um::winnt::PSID`
- `DnsName: um::lsalookup::LSA_UNICODE_STRING`
- `NetbiosName: um::lsalookup::LSA_UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_FOREST_TRUST_DOMAIN_INFO`



## winapi::um::ntsecapi::LSA_FOREST_TRUST_INFORMATION

*Struct*

**Fields:**
- `RecordCount: shared::minwindef::ULONG`
- `Entries: *mut PLSA_FOREST_TRUST_RECORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_FOREST_TRUST_INFORMATION`



## winapi::um::ntsecapi::LSA_FOREST_TRUST_RECORD

*Struct*

**Fields:**
- `Flags: shared::minwindef::ULONG`
- `ForestTrustType: LSA_FOREST_TRUST_RECORD_TYPE`
- `Time: um::winnt::LARGE_INTEGER`
- `ForestTrustData: LSA_FOREST_TRUST_RECORD_ForestTrustData`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_FOREST_TRUST_RECORD`



## winapi::um::ntsecapi::LSA_FOREST_TRUST_RECORD_ForestTrustData

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn TopLevelName(self: &Self) -> &LSA_UNICODE_STRING`
- `fn TopLevelName_mut(self: & mut Self) -> & mut LSA_UNICODE_STRING`
- `fn DomainInfo(self: &Self) -> &LSA_FOREST_TRUST_DOMAIN_INFO`
- `fn DomainInfo_mut(self: & mut Self) -> & mut LSA_FOREST_TRUST_DOMAIN_INFO`
- `fn Data(self: &Self) -> &LSA_FOREST_TRUST_BINARY_DATA`
- `fn Data_mut(self: & mut Self) -> & mut LSA_FOREST_TRUST_BINARY_DATA`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_FOREST_TRUST_RECORD_ForestTrustData`



## winapi::um::ntsecapi::LSA_FOREST_TRUST_RECORD_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::LSA_FTRECORD_DISABLED_REASONS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_HANDLE

*Type Alias*: `um::winnt::PVOID`



## winapi::um::ntsecapi::LSA_LAST_INTER_LOGON_INFO

*Struct*

**Fields:**
- `LastSuccessfulLogon: um::winnt::LARGE_INTEGER`
- `LastFailedLogon: um::winnt::LARGE_INTEGER`
- `FailedAttemptCountSinceLastSuccessfulLogon: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_LAST_INTER_LOGON_INFO`



## winapi::um::ntsecapi::LSA_NB_DISABLED_ADMIN

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_NB_DISABLED_CONFLICT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_SID_DISABLED_ADMIN

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_SID_DISABLED_CONFLICT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_TLN_DISABLED_ADMIN

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_TLN_DISABLED_CONFLICT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_TLN_DISABLED_NEW

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::LSA_TRANSLATED_SID

*Struct*

**Fields:**
- `Use: um::winnt::SID_NAME_USE`
- `RelativeId: shared::minwindef::ULONG`
- `DomainIndex: um::winnt::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LSA_TRANSLATED_SID`



## winapi::um::ntsecapi::MAX_FOREST_TRUST_BINARY_DATA_SIZE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MAX_RECORDS_IN_FOREST_TRUST_INFO

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_ALLOW_FORCE_GUEST

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_ALLOW_MSVCHAPV2

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_ALLOW_SERVER_TRUST_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_ALLOW_WORKSTATION_TRUST_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_AVID

*Type Alias*: `u32`



## winapi::um::ntsecapi::MSV1_0_AV_PAIR

*Struct*

**Fields:**
- `AvId: shared::minwindef::USHORT`
- `AvLen: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_AV_PAIR`



## winapi::um::ntsecapi::MSV1_0_CHALLENGE_LENGTH

*Constant*: `usize`



## winapi::um::ntsecapi::MSV1_0_CHANGEPASSWORD_REQUEST

*Struct*

**Fields:**
- `MessageType: MSV1_0_PROTOCOL_MESSAGE_TYPE`
- `DomainName: um::subauth::UNICODE_STRING`
- `AccountName: um::subauth::UNICODE_STRING`
- `OldPassword: um::subauth::UNICODE_STRING`
- `NewPassword: um::subauth::UNICODE_STRING`
- `Impersonating: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_CHANGEPASSWORD_REQUEST`



## winapi::um::ntsecapi::MSV1_0_CHANGEPASSWORD_RESPONSE

*Struct*

**Fields:**
- `MessageType: MSV1_0_PROTOCOL_MESSAGE_TYPE`
- `PasswordInfoValid: um::winnt::BOOLEAN`
- `DomainPasswordInfo: DOMAIN_PASSWORD_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_CHANGEPASSWORD_RESPONSE`



## winapi::um::ntsecapi::MSV1_0_CHECK_LOGONHOURS_FOR_S4U

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_CLEARTEXT_PASSWORD_ALLOWED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_CLEARTEXT_PASSWORD_SUPPLIED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_DISABLE_PERSONAL_FALLBACK

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_DONT_TRY_GUEST_ACCOUNT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_INTERACTIVE_LOGON

*Struct*

**Fields:**
- `MessageType: MSV1_0_LOGON_SUBMIT_TYPE`
- `LogonDomainName: um::subauth::UNICODE_STRING`
- `UserName: um::subauth::UNICODE_STRING`
- `Password: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_INTERACTIVE_LOGON`



## winapi::um::ntsecapi::MSV1_0_INTERACTIVE_PROFILE

*Struct*

**Fields:**
- `MessageType: MSV1_0_PROFILE_BUFFER_TYPE`
- `LogonCount: shared::minwindef::USHORT`
- `BadPasswordCount: shared::minwindef::USHORT`
- `LogonTime: um::winnt::LARGE_INTEGER`
- `LogoffTime: um::winnt::LARGE_INTEGER`
- `KickOffTime: um::winnt::LARGE_INTEGER`
- `PasswordLastSet: um::winnt::LARGE_INTEGER`
- `PasswordCanChange: um::winnt::LARGE_INTEGER`
- `PasswordMustChange: um::winnt::LARGE_INTEGER`
- `LogonScript: um::subauth::UNICODE_STRING`
- `HomeDirectory: um::subauth::UNICODE_STRING`
- `FullName: um::subauth::UNICODE_STRING`
- `ProfilePath: um::subauth::UNICODE_STRING`
- `HomeDirectoryDrive: um::subauth::UNICODE_STRING`
- `LogonServer: um::subauth::UNICODE_STRING`
- `UserFlags: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_INTERACTIVE_PROFILE`



## winapi::um::ntsecapi::MSV1_0_INTERNET_DOMAIN

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_LANMAN_SESSION_KEY_LENGTH

*Constant*: `usize`



## winapi::um::ntsecapi::MSV1_0_LM20_LOGON

*Struct*

**Fields:**
- `MessageType: MSV1_0_LOGON_SUBMIT_TYPE`
- `LogonDomainName: um::subauth::UNICODE_STRING`
- `UserName: um::subauth::UNICODE_STRING`
- `Workstation: um::subauth::UNICODE_STRING`
- `ChallengeToClient: [shared::minwindef::UCHAR; 8]`
- `CaseSensitiveChallengeResponse: um::subauth::STRING`
- `CaseInsensitiveChallengeResponse: um::subauth::STRING`
- `ParameterControl: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_LM20_LOGON`



## winapi::um::ntsecapi::MSV1_0_LM20_LOGON_PROFILE

*Struct*

**Fields:**
- `MessageType: MSV1_0_PROFILE_BUFFER_TYPE`
- `KickOffTime: um::winnt::LARGE_INTEGER`
- `LogoffTime: um::winnt::LARGE_INTEGER`
- `UserFlags: shared::minwindef::ULONG`
- `UserSessionKey: [shared::minwindef::UCHAR; 16]`
- `LogonDomainName: um::subauth::UNICODE_STRING`
- `LanmanSessionKey: [shared::minwindef::UCHAR; 8]`
- `LogonServer: um::subauth::UNICODE_STRING`
- `UserParameters: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_LM20_LOGON_PROFILE`



## winapi::um::ntsecapi::MSV1_0_LOGON_SUBMIT_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::MSV1_0_MNS_LOGON

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_NTLM3_OWF_LENGTH

*Constant*: `usize`



## winapi::um::ntsecapi::MSV1_0_NTLM3_RESPONSE

*Struct*

**Fields:**
- `Response: [shared::minwindef::UCHAR; 16]`
- `RespType: shared::minwindef::UCHAR`
- `HiRespType: shared::minwindef::UCHAR`
- `Flags: shared::minwindef::USHORT`
- `MsgWord: shared::minwindef::ULONG`
- `TimeStamp: um::winnt::ULONGLONG`
- `ChallengeFromClient: [shared::minwindef::UCHAR; 8]`
- `AvPairsOff: shared::minwindef::ULONG`
- `Buffer: [shared::minwindef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_NTLM3_RESPONSE`



## winapi::um::ntsecapi::MSV1_0_NTLM3_RESPONSE_LENGTH

*Constant*: `usize`



## winapi::um::ntsecapi::MSV1_0_OWF_PASSWORD_LENGTH

*Constant*: `usize`



## winapi::um::ntsecapi::MSV1_0_PASSTHROUGH_REQUEST

*Struct*

**Fields:**
- `MessageType: MSV1_0_PROTOCOL_MESSAGE_TYPE`
- `DomainName: um::subauth::UNICODE_STRING`
- `PackageName: um::subauth::UNICODE_STRING`
- `DataLength: shared::minwindef::ULONG`
- `LogonData: shared::minwindef::PUCHAR`
- `Pad: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_PASSTHROUGH_REQUEST`



## winapi::um::ntsecapi::MSV1_0_PASSTHROUGH_RESPONSE

*Struct*

**Fields:**
- `MessageType: MSV1_0_PROTOCOL_MESSAGE_TYPE`
- `Pad: shared::minwindef::ULONG`
- `DataLength: shared::minwindef::ULONG`
- `ValidationData: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_PASSTHROUGH_RESPONSE`



## winapi::um::ntsecapi::MSV1_0_PROFILE_BUFFER_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::MSV1_0_PROTOCOL_MESSAGE_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::MSV1_0_RETURN_PASSWORD_EXPIRY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_RETURN_PROFILE_PATH

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_RETURN_USER_PARAMETERS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_S4U2SELF

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_S4U_LOGON

*Struct*

**Fields:**
- `MessageType: MSV1_0_LOGON_SUBMIT_TYPE`
- `MSV1_0_LOGON_SUBMIT_TYPE: shared::minwindef::ULONG`
- `UserPrincipalName: um::subauth::UNICODE_STRING`
- `DomainName: um::subauth::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_S4U_LOGON`



## winapi::um::ntsecapi::MSV1_0_SUBAUTHENTICATION_DLL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_SUBAUTHENTICATION_DLL_EX

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_SUBAUTHENTICATION_DLL_IIS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_SUBAUTHENTICATION_DLL_RAS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_SUBAUTHENTICATION_DLL_SHIFT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_SUBAUTH_LOGON

*Struct*

**Fields:**
- `MessageType: MSV1_0_LOGON_SUBMIT_TYPE`
- `LogonDomainName: um::subauth::UNICODE_STRING`
- `UserName: um::subauth::UNICODE_STRING`
- `Workstation: um::subauth::UNICODE_STRING`
- `ChallengeToClient: [shared::minwindef::UCHAR; 8]`
- `AuthenticationInfo1: um::subauth::STRING`
- `AuthenticationInfo2: um::subauth::STRING`
- `ParameterControl: shared::minwindef::ULONG`
- `SubAuthPackageId: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_SUBAUTH_LOGON`



## winapi::um::ntsecapi::MSV1_0_SUBAUTH_REQUEST

*Struct*

**Fields:**
- `MessageType: MSV1_0_PROTOCOL_MESSAGE_TYPE`
- `SubAuthPackageId: shared::minwindef::ULONG`
- `SubAuthInfoLength: shared::minwindef::ULONG`
- `SubAuthSubmitBuffer: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_SUBAUTH_REQUEST`



## winapi::um::ntsecapi::MSV1_0_SUBAUTH_RESPONSE

*Struct*

**Fields:**
- `MessageType: MSV1_0_PROTOCOL_MESSAGE_TYPE`
- `SubAuthInfoLength: shared::minwindef::ULONG`
- `SubAuthReturnBuffer: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_SUBAUTH_RESPONSE`



## winapi::um::ntsecapi::MSV1_0_SUPPLEMENTAL_CREDENTIAL

*Struct*

**Fields:**
- `Version: shared::minwindef::ULONG`
- `Flags: shared::minwindef::ULONG`
- `LmPassword: [shared::minwindef::UCHAR; 16]`
- `NtPassword: [shared::minwindef::UCHAR; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MSV1_0_SUPPLEMENTAL_CREDENTIAL`



## winapi::um::ntsecapi::MSV1_0_TRY_GUEST_ACCOUNT_ONLY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_TRY_SPECIFIED_DOMAIN_ONLY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_UPDATE_LOGON_STATISTICS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_USER_SESSION_KEY_LENGTH

*Constant*: `usize`



## winapi::um::ntsecapi::MSV1_0_USE_CLIENT_CHALLENGE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MSV1_0_USE_DOMAIN_FOR_ROUTING_ONLY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::MsV1_0CacheLogon

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0CacheLookup

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0CacheLookupEx

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0ChangeCachedPassword

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0ChangePassword

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0ClearCachedCredentials

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0ConfigLocalAliases

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0DeriveCredential

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0EnumerateUsers

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0GenericPassthrough

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0GetCredentialKey

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0GetUserInfo

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0InteractiveLogon

*Constant*: `MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::MsV1_0InteractiveProfile

*Constant*: `MSV1_0_PROFILE_BUFFER_TYPE`



## winapi::um::ntsecapi::MsV1_0Lm20ChallengeRequest

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0Lm20GetChallengeResponse

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0Lm20Logon

*Constant*: `MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::MsV1_0Lm20LogonProfile

*Constant*: `MSV1_0_PROFILE_BUFFER_TYPE`



## winapi::um::ntsecapi::MsV1_0LookupToken

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0LuidLogon

*Constant*: `MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::MsV1_0NetworkLogon

*Constant*: `MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::MsV1_0NoElevationLogon

*Constant*: `MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::MsV1_0ReLogonUsers

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0S4ULogon

*Constant*: `MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::MsV1_0SetProcessOption

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0SetThreadOption

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0SmartCardProfile

*Constant*: `MSV1_0_PROFILE_BUFFER_TYPE`



## winapi::um::ntsecapi::MsV1_0SubAuth

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0SubAuthLogon

*Constant*: `MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::MsV1_0ValidateAuth

*Constant*: `MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::MsV1_0VirtualLogon

*Constant*: `MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::MsV1_0WorkstationUnlockLogon

*Constant*: `MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::MsvAvChannelBindings

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvDnsComputerName

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvDnsDomainName

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvDnsTreeName

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvEOL

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvFlags

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvNbComputerName

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvNbDomainName

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvRestrictions

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvTargetName

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::MsvAvTimestamp

*Constant*: `MSV1_0_AVID`



## winapi::um::ntsecapi::NEGOTIATE_CALLER_NAME_REQUEST

*Struct*

**Fields:**
- `MessageType: shared::minwindef::ULONG`
- `LogonId: um::winnt::LUID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NEGOTIATE_CALLER_NAME_REQUEST`



## winapi::um::ntsecapi::NEGOTIATE_CALLER_NAME_RESPONSE

*Struct*

**Fields:**
- `MessageType: shared::minwindef::ULONG`
- `CallerName: um::winnt::PWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NEGOTIATE_CALLER_NAME_RESPONSE`



## winapi::um::ntsecapi::NEGOTIATE_MAX_PREFIX

*Constant*: `usize`



## winapi::um::ntsecapi::NEGOTIATE_MESSAGES

*Type Alias*: `u32`



## winapi::um::ntsecapi::NEGOTIATE_PACKAGE_PREFIX

*Struct*

**Fields:**
- `PackageId: shared::basetsd::ULONG_PTR`
- `PackageDataA: um::winnt::PVOID`
- `PackageDataW: um::winnt::PVOID`
- `PrefixLen: shared::basetsd::ULONG_PTR`
- `Prefix: [shared::minwindef::UCHAR; 32]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NEGOTIATE_PACKAGE_PREFIX`



## winapi::um::ntsecapi::NEGOTIATE_PACKAGE_PREFIXES

*Struct*

**Fields:**
- `MessageType: shared::minwindef::ULONG`
- `PrefixCount: shared::minwindef::ULONG`
- `Offset: shared::minwindef::ULONG`
- `Pad: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NEGOTIATE_PACKAGE_PREFIXES`



## winapi::um::ntsecapi::NegCallPackageMax

*Constant*: `NEGOTIATE_MESSAGES`



## winapi::um::ntsecapi::NegEnumPackagePrefixes

*Constant*: `NEGOTIATE_MESSAGES`



## winapi::um::ntsecapi::NegGetCallerName

*Constant*: `NEGOTIATE_MESSAGES`



## winapi::um::ntsecapi::NegTransferCredentials

*Constant*: `NEGOTIATE_MESSAGES`



## winapi::um::ntsecapi::PAUDIT_POLICY_INFORMATION

*Type Alias*: `*mut AUDIT_POLICY_INFORMATION`



## winapi::um::ntsecapi::PCAUDIT_POLICY_INFORMATION

*Type Alias*: `*const AUDIT_POLICY_INFORMATION`



## winapi::um::ntsecapi::PCCENTRAL_ACCESS_POLICY

*Type Alias*: `*const CENTRAL_ACCESS_POLICY`



## winapi::um::ntsecapi::PCCENTRAL_ACCESS_POLICY_ENTRY

*Type Alias*: `*const CENTRAL_ACCESS_POLICY_ENTRY`



## winapi::um::ntsecapi::PCENTRAL_ACCESS_POLICY

*Type Alias*: `*mut CENTRAL_ACCESS_POLICY`



## winapi::um::ntsecapi::PCENTRAL_ACCESS_POLICY_ENTRY

*Type Alias*: `*mut CENTRAL_ACCESS_POLICY_ENTRY`



## winapi::um::ntsecapi::PDOMAIN_PASSWORD_INFORMATION

*Type Alias*: `*mut DOMAIN_PASSWORD_INFORMATION`



## winapi::um::ntsecapi::PER_USER_AUDIT_FAILURE_EXCLUDE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::PER_USER_AUDIT_FAILURE_INCLUDE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::PER_USER_AUDIT_NONE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::PER_USER_AUDIT_SUCCESS_EXCLUDE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::PER_USER_AUDIT_SUCCESS_INCLUDE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::PER_USER_POLICY_UNCHANGED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::PKDC_PROXY_CACHE_ENTRY_DATA

*Type Alias*: `*mut KDC_PROXY_CACHE_ENTRY_DATA`



## winapi::um::ntsecapi::PKERB_ADD_BINDING_CACHE_ENTRY_EX_REQUEST

*Type Alias*: `*mut KERB_ADD_BINDING_CACHE_ENTRY_EX_REQUEST`



## winapi::um::ntsecapi::PKERB_ADD_BINDING_CACHE_ENTRY_REQUEST

*Type Alias*: `*mut KERB_ADD_BINDING_CACHE_ENTRY_REQUEST`



## winapi::um::ntsecapi::PKERB_ADD_CREDENTIALS_REQUEST

*Type Alias*: `*mut KERB_ADD_CREDENTIALS_REQUEST`



## winapi::um::ntsecapi::PKERB_ADD_CREDENTIALS_REQUEST_EX

*Type Alias*: `*mut KERB_ADD_CREDENTIALS_REQUEST_EX`



## winapi::um::ntsecapi::PKERB_AUTH_DATA

*Type Alias*: `*mut KERB_AUTH_DATA`



## winapi::um::ntsecapi::PKERB_BINDING_CACHE_ENTRY_DATA

*Type Alias*: `*mut KERB_BINDING_CACHE_ENTRY_DATA`



## winapi::um::ntsecapi::PKERB_CERTIFICATE_HASHINFO

*Type Alias*: `*mut KERB_CERTIFICATE_HASHINFO`



## winapi::um::ntsecapi::PKERB_CERTIFICATE_INFO

*Type Alias*: `*mut KERB_CERTIFICATE_INFO`



## winapi::um::ntsecapi::PKERB_CERTIFICATE_INFO_TYPE

*Type Alias*: `*mut KERB_CERTIFICATE_INFO_TYPE`



## winapi::um::ntsecapi::PKERB_CERTIFICATE_LOGON

*Type Alias*: `*mut KERB_CERTIFICATE_LOGON`



## winapi::um::ntsecapi::PKERB_CERTIFICATE_S4U_LOGON

*Type Alias*: `*mut KERB_CERTIFICATE_S4U_LOGON`



## winapi::um::ntsecapi::PKERB_CERTIFICATE_UNLOCK_LOGON

*Type Alias*: `*mut KERB_CERTIFICATE_UNLOCK_LOGON`



## winapi::um::ntsecapi::PKERB_CHANGEPASSWORD_REQUEST

*Type Alias*: `*mut KERB_CHANGEPASSWORD_REQUEST`



## winapi::um::ntsecapi::PKERB_CLEANUP_MACHINE_PKINIT_CREDS_REQUEST

*Type Alias*: `*mut KERB_CLEANUP_MACHINE_PKINIT_CREDS_REQUEST`



## winapi::um::ntsecapi::PKERB_CRYPTO_KEY

*Type Alias*: `*mut KERB_CRYPTO_KEY`



## winapi::um::ntsecapi::PKERB_CRYPTO_KEY32

*Type Alias*: `*mut KERB_CRYPTO_KEY32`



## winapi::um::ntsecapi::PKERB_DECRYPT_REQUEST

*Type Alias*: `*mut KERB_DECRYPT_REQUEST`



## winapi::um::ntsecapi::PKERB_DECRYPT_RESPONSE

*Type Alias*: `*mut KERB_DECRYPT_RESPONSE`



## winapi::um::ntsecapi::PKERB_EXTERNAL_NAME

*Type Alias*: `*mut KERB_EXTERNAL_NAME`



## winapi::um::ntsecapi::PKERB_EXTERNAL_TICKET

*Type Alias*: `*mut KERB_EXTERNAL_TICKET`



## winapi::um::ntsecapi::PKERB_INTERACTIVE_LOGON

*Type Alias*: `*mut KERB_INTERACTIVE_LOGON`



## winapi::um::ntsecapi::PKERB_INTERACTIVE_PROFILE

*Type Alias*: `*mut KERB_INTERACTIVE_PROFILE`



## winapi::um::ntsecapi::PKERB_INTERACTIVE_UNLOCK_LOGON

*Type Alias*: `*mut KERB_INTERACTIVE_UNLOCK_LOGON`



## winapi::um::ntsecapi::PKERB_LOGON_SUBMIT_TYPE

*Type Alias*: `*mut KERB_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::PKERB_NET_ADDRESS

*Type Alias*: `*mut KERB_NET_ADDRESS`



## winapi::um::ntsecapi::PKERB_NET_ADDRESSES

*Type Alias*: `*mut KERB_NET_ADDRESSES`



## winapi::um::ntsecapi::PKERB_PROFILE_BUFFER_TYPE

*Type Alias*: `*mut KERB_PROFILE_BUFFER_TYPE`



## winapi::um::ntsecapi::PKERB_PROTOCOL_MESSAGE_TYPE

*Type Alias*: `*mut KERB_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::PKERB_PURGE_BINDING_CACHE_REQUEST

*Type Alias*: `*mut KERB_PURGE_BINDING_CACHE_REQUEST`



## winapi::um::ntsecapi::PKERB_PURGE_KDC_PROXY_CACHE_REQUEST

*Type Alias*: `*mut KERB_PURGE_KDC_PROXY_CACHE_REQUEST`



## winapi::um::ntsecapi::PKERB_PURGE_KDC_PROXY_CACHE_RESPONSE

*Type Alias*: `*mut KERB_PURGE_KDC_PROXY_CACHE_RESPONSE`



## winapi::um::ntsecapi::PKERB_PURGE_TKT_CACHE_EX_REQUEST

*Type Alias*: `*mut KERB_PURGE_TKT_CACHE_EX_REQUEST`



## winapi::um::ntsecapi::PKERB_PURGE_TKT_CACHE_REQUEST

*Type Alias*: `*mut KERB_PURGE_TKT_CACHE_REQUEST`



## winapi::um::ntsecapi::PKERB_QUERY_BINDING_CACHE_REQUEST

*Type Alias*: `*mut KERB_QUERY_BINDING_CACHE_REQUEST`



## winapi::um::ntsecapi::PKERB_QUERY_BINDING_CACHE_RESPONSE

*Type Alias*: `*mut KERB_QUERY_BINDING_CACHE_RESPONSE`



## winapi::um::ntsecapi::PKERB_QUERY_DOMAIN_EXTENDED_POLICIES_REQUEST

*Type Alias*: `*mut KERB_QUERY_DOMAIN_EXTENDED_POLICIES_REQUEST`



## winapi::um::ntsecapi::PKERB_QUERY_DOMAIN_EXTENDED_POLICIES_RESPONSE

*Type Alias*: `*mut KERB_QUERY_DOMAIN_EXTENDED_POLICIES_RESPONSE`



## winapi::um::ntsecapi::PKERB_QUERY_KDC_PROXY_CACHE_REQUEST

*Type Alias*: `*mut KERB_QUERY_KDC_PROXY_CACHE_REQUEST`



## winapi::um::ntsecapi::PKERB_QUERY_KDC_PROXY_CACHE_RESPONSE

*Type Alias*: `*mut KERB_QUERY_KDC_PROXY_CACHE_RESPONSE`



## winapi::um::ntsecapi::PKERB_QUERY_S4U2PROXY_CACHE_REQUEST

*Type Alias*: `*mut KERB_QUERY_S4U2PROXY_CACHE_REQUEST`



## winapi::um::ntsecapi::PKERB_QUERY_S4U2PROXY_CACHE_RESPONSE

*Type Alias*: `*mut KERB_QUERY_S4U2PROXY_CACHE_RESPONSE`



## winapi::um::ntsecapi::PKERB_QUERY_TKT_CACHE_EX2_RESPONSE

*Type Alias*: `*mut KERB_QUERY_TKT_CACHE_EX2_RESPONSE`



## winapi::um::ntsecapi::PKERB_QUERY_TKT_CACHE_EX3_RESPONSE

*Type Alias*: `*mut KERB_QUERY_TKT_CACHE_EX3_RESPONSE`



## winapi::um::ntsecapi::PKERB_QUERY_TKT_CACHE_EX_RESPONSE

*Type Alias*: `*mut KERB_QUERY_TKT_CACHE_EX_RESPONSE`



## winapi::um::ntsecapi::PKERB_QUERY_TKT_CACHE_REQUEST

*Type Alias*: `*mut KERB_QUERY_TKT_CACHE_REQUEST`



## winapi::um::ntsecapi::PKERB_QUERY_TKT_CACHE_RESPONSE

*Type Alias*: `*mut KERB_QUERY_TKT_CACHE_RESPONSE`



## winapi::um::ntsecapi::PKERB_REFRESH_SCCRED_REQUEST

*Type Alias*: `*mut KERB_REFRESH_SCCRED_REQUEST`



## winapi::um::ntsecapi::PKERB_RETRIEVE_TKT_REQUEST

*Type Alias*: `*mut KERB_RETRIEVE_TKT_REQUEST`



## winapi::um::ntsecapi::PKERB_RETRIEVE_TKT_RESPONSE

*Type Alias*: `*mut KERB_RETRIEVE_TKT_RESPONSE`



## winapi::um::ntsecapi::PKERB_S4U2PROXY_CACHE_ENTRY_INFO

*Type Alias*: `*mut KERB_S4U2PROXY_CACHE_ENTRY_INFO`



## winapi::um::ntsecapi::PKERB_S4U2PROXY_CRED

*Type Alias*: `*mut KERB_S4U2PROXY_CRED`



## winapi::um::ntsecapi::PKERB_S4U_LOGON

*Type Alias*: `*mut KERB_S4U_LOGON`



## winapi::um::ntsecapi::PKERB_SETPASSWORD_EX_REQUEST

*Type Alias*: `*mut KERB_SETPASSWORD_EX_REQUEST`



## winapi::um::ntsecapi::PKERB_SETPASSWORD_REQUEST

*Type Alias*: `*mut KERB_SETPASSWORD_REQUEST`



## winapi::um::ntsecapi::PKERB_SMART_CARD_LOGON

*Type Alias*: `*mut KERB_SMART_CARD_LOGON`



## winapi::um::ntsecapi::PKERB_SMART_CARD_PROFILE

*Type Alias*: `*mut KERB_SMART_CARD_PROFILE`



## winapi::um::ntsecapi::PKERB_SMART_CARD_UNLOCK_LOGON

*Type Alias*: `*mut KERB_SMART_CARD_UNLOCK_LOGON`



## winapi::um::ntsecapi::PKERB_SUBMIT_TKT_REQUEST

*Type Alias*: `*mut KERB_SUBMIT_TKT_REQUEST`



## winapi::um::ntsecapi::PKERB_TICKET_CACHE_INFO

*Type Alias*: `*mut KERB_TICKET_CACHE_INFO`



## winapi::um::ntsecapi::PKERB_TICKET_CACHE_INFO_EX

*Type Alias*: `*mut KERB_TICKET_CACHE_INFO_EX`



## winapi::um::ntsecapi::PKERB_TICKET_CACHE_INFO_EX2

*Type Alias*: `*mut KERB_TICKET_CACHE_INFO_EX2`



## winapi::um::ntsecapi::PKERB_TICKET_CACHE_INFO_EX3

*Type Alias*: `*mut KERB_TICKET_CACHE_INFO_EX3`



## winapi::um::ntsecapi::PKERB_TICKET_LOGON

*Type Alias*: `*mut KERB_TICKET_LOGON`



## winapi::um::ntsecapi::PKERB_TICKET_PROFILE

*Type Alias*: `*mut KERB_TICKET_PROFILE`



## winapi::um::ntsecapi::PKERB_TICKET_UNLOCK_LOGON

*Type Alias*: `*mut KERB_TICKET_UNLOCK_LOGON`



## winapi::um::ntsecapi::PKERB_TRANSFER_CRED_REQUEST

*Type Alias*: `*mut KERB_TRANSFER_CRED_REQUEST`



## winapi::um::ntsecapi::PKU2U_CERTIFICATE_S4U_LOGON

*Struct*

**Fields:**
- `MessageType: PKU2U_LOGON_SUBMIT_TYPE`
- `Flags: shared::minwindef::ULONG`
- `UserPrincipalName: um::subauth::UNICODE_STRING`
- `DomainName: um::subauth::UNICODE_STRING`
- `CertificateLength: shared::minwindef::ULONG`
- `Certificate: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PKU2U_CERTIFICATE_S4U_LOGON`



## winapi::um::ntsecapi::PKU2U_CERT_BLOB

*Struct*

**Fields:**
- `CertOffset: shared::minwindef::ULONG`
- `CertLength: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PKU2U_CERT_BLOB`



## winapi::um::ntsecapi::PKU2U_CREDUI_CONTEXT

*Struct*

**Fields:**
- `Version: shared::basetsd::ULONG64`
- `cbHeaderLength: shared::minwindef::USHORT`
- `cbStructureLength: shared::minwindef::ULONG`
- `CertArrayCount: shared::minwindef::USHORT`
- `CertArrayOffset: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PKU2U_CREDUI_CONTEXT`



## winapi::um::ntsecapi::PKU2U_CREDUI_CONTEXT_VERSION

*Constant*: `shared::basetsd::ULONG64`



## winapi::um::ntsecapi::PKU2U_LOGON_SUBMIT_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::PLSA_AUTH_INFORMATION

*Type Alias*: `*mut LSA_AUTH_INFORMATION`



## winapi::um::ntsecapi::PLSA_ENUMERATION_HANDLE

*Type Alias*: `*mut shared::minwindef::ULONG`



## winapi::um::ntsecapi::PLSA_ENUMERATION_INFORMATION

*Type Alias*: `*mut LSA_ENUMERATION_INFORMATION`



## winapi::um::ntsecapi::PLSA_FOREST_TRUST_BINARY_DATA

*Type Alias*: `*mut LSA_FOREST_TRUST_BINARY_DATA`



## winapi::um::ntsecapi::PLSA_FOREST_TRUST_COLLISION_INFORMATION

*Type Alias*: `*mut LSA_FOREST_TRUST_COLLISION_INFORMATION`



## winapi::um::ntsecapi::PLSA_FOREST_TRUST_COLLISION_RECORD

*Type Alias*: `*mut LSA_FOREST_TRUST_COLLISION_RECORD`



## winapi::um::ntsecapi::PLSA_FOREST_TRUST_DOMAIN_INFO

*Type Alias*: `*mut LSA_FOREST_TRUST_DOMAIN_INFO`



## winapi::um::ntsecapi::PLSA_FOREST_TRUST_INFORMATION

*Type Alias*: `*mut LSA_FOREST_TRUST_INFORMATION`



## winapi::um::ntsecapi::PLSA_FOREST_TRUST_RECORD

*Type Alias*: `*mut LSA_FOREST_TRUST_RECORD`



## winapi::um::ntsecapi::PLSA_HANDLE

*Type Alias*: `*mut um::winnt::PVOID`



## winapi::um::ntsecapi::PLSA_LAST_INTER_LOGON_INFO

*Type Alias*: `*mut LSA_LAST_INTER_LOGON_INFO`



## winapi::um::ntsecapi::PLSA_TRANSLATED_SID

*Type Alias*: `*mut LSA_TRANSLATED_SID`



## winapi::um::ntsecapi::PMSV1_0_AV_PAIR

*Type Alias*: `*mut MSV1_0_AV_PAIR`



## winapi::um::ntsecapi::PMSV1_0_CHANGEPASSWORD_REQUEST

*Type Alias*: `*mut MSV1_0_CHANGEPASSWORD_REQUEST`



## winapi::um::ntsecapi::PMSV1_0_CHANGEPASSWORD_RESPONSE

*Type Alias*: `*mut MSV1_0_CHANGEPASSWORD_RESPONSE`



## winapi::um::ntsecapi::PMSV1_0_INTERACTIVE_LOGON

*Type Alias*: `*mut MSV1_0_INTERACTIVE_LOGON`



## winapi::um::ntsecapi::PMSV1_0_INTERACTIVE_PROFILE

*Type Alias*: `*mut MSV1_0_INTERACTIVE_PROFILE`



## winapi::um::ntsecapi::PMSV1_0_LM20_LOGON

*Type Alias*: `*mut MSV1_0_LM20_LOGON`



## winapi::um::ntsecapi::PMSV1_0_LM20_LOGON_PROFILE

*Type Alias*: `*mut MSV1_0_LM20_LOGON_PROFILE`



## winapi::um::ntsecapi::PMSV1_0_LOGON_SUBMIT_TYPE

*Type Alias*: `*mut MSV1_0_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::PMSV1_0_NTLM3_RESPONSE

*Type Alias*: `*mut MSV1_0_NTLM3_RESPONSE`



## winapi::um::ntsecapi::PMSV1_0_PASSTHROUGH_REQUEST

*Type Alias*: `*mut MSV1_0_PASSTHROUGH_REQUEST`



## winapi::um::ntsecapi::PMSV1_0_PASSTHROUGH_RESPONSE

*Type Alias*: `*mut MSV1_0_PASSTHROUGH_RESPONSE`



## winapi::um::ntsecapi::PMSV1_0_PROFILE_BUFFER_TYPE

*Type Alias*: `*mut MSV1_0_PROFILE_BUFFER_TYPE`



## winapi::um::ntsecapi::PMSV1_0_PROTOCOL_MESSAGE_TYPE

*Type Alias*: `*mut MSV1_0_PROTOCOL_MESSAGE_TYPE`



## winapi::um::ntsecapi::PMSV1_0_S4U_LOGON

*Type Alias*: `*mut MSV1_0_S4U_LOGON`



## winapi::um::ntsecapi::PMSV1_0_SUBAUTH_LOGON

*Type Alias*: `*mut MSV1_0_SUBAUTH_LOGON`



## winapi::um::ntsecapi::PMSV1_0_SUBAUTH_REQUEST

*Type Alias*: `*mut MSV1_0_SUBAUTH_REQUEST`



## winapi::um::ntsecapi::PMSV1_0_SUBAUTH_RESPONSE

*Type Alias*: `*mut MSV1_0_SUBAUTH_RESPONSE`



## winapi::um::ntsecapi::PMSV1_0_SUPPLEMENTAL_CREDENTIAL

*Type Alias*: `*mut MSV1_0_SUPPLEMENTAL_CREDENTIAL`



## winapi::um::ntsecapi::PNEGOTIATE_CALLER_NAME_REQUEST

*Type Alias*: `*mut NEGOTIATE_CALLER_NAME_REQUEST`



## winapi::um::ntsecapi::PNEGOTIATE_CALLER_NAME_RESPONSE

*Type Alias*: `*mut NEGOTIATE_CALLER_NAME_RESPONSE`



## winapi::um::ntsecapi::PNEGOTIATE_PACKAGE_PREFIX

*Type Alias*: `*mut NEGOTIATE_PACKAGE_PREFIX`



## winapi::um::ntsecapi::PNEGOTIATE_PACKAGE_PREFIXES

*Type Alias*: `*mut NEGOTIATE_PACKAGE_PREFIXES`



## winapi::um::ntsecapi::POLICY_ALL_ACCESS

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_AUDIT_CATEGORIES_INFO

*Struct*

**Fields:**
- `MaximumSubCategoryCount: shared::minwindef::ULONG`
- `SubCategoriesInfo: PPOLICY_AUDIT_SUBCATEGORIES_INFO`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_AUDIT_CATEGORIES_INFO`



## winapi::um::ntsecapi::POLICY_AUDIT_EVENTS_INFO

*Struct*

**Fields:**
- `AuditingMode: um::winnt::BOOLEAN`
- `EventAuditingOptions: PPOLICY_AUDIT_EVENT_OPTIONS`
- `MaximumAuditEventCount: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_AUDIT_EVENTS_INFO`



## winapi::um::ntsecapi::POLICY_AUDIT_EVENT_FAILURE

*Constant*: `POLICY_AUDIT_EVENT_OPTIONS`



## winapi::um::ntsecapi::POLICY_AUDIT_EVENT_MASK

*Constant*: `POLICY_AUDIT_EVENT_OPTIONS`



## winapi::um::ntsecapi::POLICY_AUDIT_EVENT_NONE

*Constant*: `POLICY_AUDIT_EVENT_OPTIONS`



## winapi::um::ntsecapi::POLICY_AUDIT_EVENT_OPTIONS

*Type Alias*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::POLICY_AUDIT_EVENT_SUCCESS

*Constant*: `POLICY_AUDIT_EVENT_OPTIONS`



## winapi::um::ntsecapi::POLICY_AUDIT_EVENT_TYPE

*Type Alias*: `u32`



## winapi::um::ntsecapi::POLICY_AUDIT_EVENT_UNCHANGED

*Constant*: `POLICY_AUDIT_EVENT_OPTIONS`



## winapi::um::ntsecapi::POLICY_AUDIT_FULL_QUERY_INFO

*Struct*

**Fields:**
- `ShutDownOnFull: um::winnt::BOOLEAN`
- `LogIsFull: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_AUDIT_FULL_QUERY_INFO`



## winapi::um::ntsecapi::POLICY_AUDIT_FULL_SET_INFO

*Struct*

**Fields:**
- `ShutDownOnFull: um::winnt::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_AUDIT_FULL_SET_INFO`



## winapi::um::ntsecapi::POLICY_AUDIT_LOG_ADMIN

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_AUDIT_LOG_INFO

*Struct*

**Fields:**
- `AuditLogPercentFull: shared::minwindef::ULONG`
- `MaximumLogSize: shared::minwindef::ULONG`
- `AuditRetentionPeriod: um::winnt::LARGE_INTEGER`
- `AuditLogFullShutdownInProgress: um::winnt::BOOLEAN`
- `TimeToShutdown: um::winnt::LARGE_INTEGER`
- `NextAuditRecordId: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_AUDIT_LOG_INFO`



## winapi::um::ntsecapi::POLICY_AUDIT_SID_ARRAY

*Struct*

**Fields:**
- `UsersCount: shared::minwindef::ULONG`
- `UserSidArray: *mut um::winnt::PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_AUDIT_SID_ARRAY`



## winapi::um::ntsecapi::POLICY_AUDIT_SUBCATEGORIES_INFO

*Struct*

**Fields:**
- `MaximumSubCategoryCount: shared::minwindef::ULONG`
- `EventAuditingOptions: PPOLICY_AUDIT_EVENT_OPTIONS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_AUDIT_SUBCATEGORIES_INFO`



## winapi::um::ntsecapi::POLICY_CREATE_ACCOUNT

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_CREATE_PRIVILEGE

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_CREATE_SECRET

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_DEFAULT_QUOTA_INFO

*Struct*

**Fields:**
- `QuotaLimits: um::winnt::QUOTA_LIMITS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_DEFAULT_QUOTA_INFO`



## winapi::um::ntsecapi::POLICY_DOMAIN_EFS_INFO

*Struct*

**Fields:**
- `InfoLength: shared::minwindef::ULONG`
- `EfsBlob: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_DOMAIN_EFS_INFO`



## winapi::um::ntsecapi::POLICY_DOMAIN_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::ntsecapi::POLICY_DOMAIN_KERBEROS_TICKET_INFO

*Struct*

**Fields:**
- `AuthenticationOptions: shared::minwindef::ULONG`
- `MaxServiceTicketAge: um::winnt::LARGE_INTEGER`
- `MaxTicketAge: um::winnt::LARGE_INTEGER`
- `MaxRenewAge: um::winnt::LARGE_INTEGER`
- `MaxClockSkew: um::winnt::LARGE_INTEGER`
- `Reserved: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_DOMAIN_KERBEROS_TICKET_INFO`



## winapi::um::ntsecapi::POLICY_EXECUTE

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_GET_PRIVATE_INFORMATION

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::ntsecapi::POLICY_LOOKUP_NAMES

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_LSA_SERVER_ROLE

*Type Alias*: `u32`



## winapi::um::ntsecapi::POLICY_LSA_SERVER_ROLE_INFO

*Struct*

**Fields:**
- `LsaServerRole: POLICY_LSA_SERVER_ROLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_LSA_SERVER_ROLE_INFO`



## winapi::um::ntsecapi::POLICY_MODIFICATION_INFO

*Struct*

**Fields:**
- `ModifiedId: um::winnt::LARGE_INTEGER`
- `DatabaseCreationTime: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_MODIFICATION_INFO`



## winapi::um::ntsecapi::POLICY_NOTIFICATION

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_NOTIFICATION_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::ntsecapi::POLICY_PD_ACCOUNT_INFO

*Struct*

**Fields:**
- `Name: um::lsalookup::LSA_UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_PD_ACCOUNT_INFO`



## winapi::um::ntsecapi::POLICY_PRIMARY_DOMAIN_INFO

*Struct*

**Fields:**
- `Name: um::lsalookup::LSA_UNICODE_STRING`
- `Sid: um::winnt::PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_PRIMARY_DOMAIN_INFO`



## winapi::um::ntsecapi::POLICY_READ

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_REPLICA_SOURCE_INFO

*Struct*

**Fields:**
- `ReplicaSource: um::lsalookup::LSA_UNICODE_STRING`
- `ReplicaAccountName: um::lsalookup::LSA_UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> POLICY_REPLICA_SOURCE_INFO`



## winapi::um::ntsecapi::POLICY_SERVER_ADMIN

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_SET_AUDIT_REQUIREMENTS

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_SET_DEFAULT_QUOTA_LIMITS

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_TRUST_ADMIN

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_VIEW_AUDIT_INFORMATION

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_VIEW_LOCAL_INFORMATION

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::POLICY_WRITE

*Constant*: `um::winnt::ACCESS_MASK`



## winapi::um::ntsecapi::PPKU2U_CERTIFICATE_S4U_LOGON

*Type Alias*: `*mut PKU2U_CERTIFICATE_S4U_LOGON`



## winapi::um::ntsecapi::PPKU2U_CERT_BLOB

*Type Alias*: `*mut PKU2U_CERT_BLOB`



## winapi::um::ntsecapi::PPKU2U_CREDUI_CONTEXT

*Type Alias*: `*mut PKU2U_CREDUI_CONTEXT`



## winapi::um::ntsecapi::PPKU2U_LOGON_SUBMIT_TYPE

*Type Alias*: `*mut PKU2U_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::PPOLICY_AUDIT_CATEGORIES_INFO

*Type Alias*: `*mut POLICY_AUDIT_CATEGORIES_INFO`



## winapi::um::ntsecapi::PPOLICY_AUDIT_EVENTS_INFO

*Type Alias*: `*mut POLICY_AUDIT_EVENTS_INFO`



## winapi::um::ntsecapi::PPOLICY_AUDIT_EVENT_OPTIONS

*Type Alias*: `*mut shared::minwindef::ULONG`



## winapi::um::ntsecapi::PPOLICY_AUDIT_EVENT_TYPE

*Type Alias*: `*mut POLICY_AUDIT_EVENT_TYPE`



## winapi::um::ntsecapi::PPOLICY_AUDIT_FULL_QUERY_INFO

*Type Alias*: `*mut POLICY_AUDIT_FULL_QUERY_INFO`



## winapi::um::ntsecapi::PPOLICY_AUDIT_FULL_SET_INFO

*Type Alias*: `*mut POLICY_AUDIT_FULL_SET_INFO`



## winapi::um::ntsecapi::PPOLICY_AUDIT_LOG_INFO

*Type Alias*: `*mut POLICY_AUDIT_LOG_INFO`



## winapi::um::ntsecapi::PPOLICY_AUDIT_SID_ARRAY

*Type Alias*: `*mut POLICY_AUDIT_SID_ARRAY`



## winapi::um::ntsecapi::PPOLICY_AUDIT_SUBCATEGORIES_INFO

*Type Alias*: `*mut POLICY_AUDIT_SUBCATEGORIES_INFO`



## winapi::um::ntsecapi::PPOLICY_DEFAULT_QUOTA_INFO

*Type Alias*: `*mut POLICY_DEFAULT_QUOTA_INFO`



## winapi::um::ntsecapi::PPOLICY_DOMAIN_EFS_INFO

*Type Alias*: `*mut POLICY_DOMAIN_EFS_INFO`



## winapi::um::ntsecapi::PPOLICY_DOMAIN_INFORMATION_CLASS

*Type Alias*: `*mut POLICY_DOMAIN_INFORMATION_CLASS`



## winapi::um::ntsecapi::PPOLICY_DOMAIN_KERBEROS_TICKET_INFO

*Type Alias*: `*mut POLICY_DOMAIN_KERBEROS_TICKET_INFO`



## winapi::um::ntsecapi::PPOLICY_INFORMATION_CLASS

*Type Alias*: `*mut POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PPOLICY_LSA_SERVER_ROLE

*Type Alias*: `*mut POLICY_LSA_SERVER_ROLE`



## winapi::um::ntsecapi::PPOLICY_LSA_SERVER_ROLE_INFO

*Type Alias*: `*mut POLICY_LSA_SERVER_ROLE_INFO`



## winapi::um::ntsecapi::PPOLICY_MODIFICATION_INFO

*Type Alias*: `*mut POLICY_MODIFICATION_INFO`



## winapi::um::ntsecapi::PPOLICY_NOTIFICATION_INFORMATION_CLASS

*Type Alias*: `*mut POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PPOLICY_PD_ACCOUNT_INFO

*Type Alias*: `*mut POLICY_PD_ACCOUNT_INFO`



## winapi::um::ntsecapi::PPOLICY_PRIMARY_DOMAIN_INFO

*Type Alias*: `*mut POLICY_PRIMARY_DOMAIN_INFO`



## winapi::um::ntsecapi::PPOLICY_REPLICA_SOURCE_INFO

*Type Alias*: `*mut POLICY_REPLICA_SOURCE_INFO`



## winapi::um::ntsecapi::PSAM_INIT_NOTIFICATION_ROUTINE

*Type Alias*: `Option<fn(...)>`



## winapi::um::ntsecapi::PSAM_PASSWORD_FILTER_ROUTINE

*Type Alias*: `Option<fn(...)>`



## winapi::um::ntsecapi::PSAM_PASSWORD_NOTIFICATION_ROUTINE

*Type Alias*: `Option<fn(...)>`



## winapi::um::ntsecapi::PSECURITY_LOGON_SESSION_DATA

*Type Alias*: `*mut SECURITY_LOGON_SESSION_DATA`



## winapi::um::ntsecapi::PTRUSTED_CONTROLLERS_INFO

*Type Alias*: `*mut TRUSTED_CONTROLLERS_INFO`



## winapi::um::ntsecapi::PTRUSTED_DOMAIN_AUTH_INFORMATION

*Type Alias*: `*mut TRUSTED_DOMAIN_AUTH_INFORMATION`



## winapi::um::ntsecapi::PTRUSTED_DOMAIN_FULL_INFORMATION

*Type Alias*: `*mut TRUSTED_DOMAIN_FULL_INFORMATION`



## winapi::um::ntsecapi::PTRUSTED_DOMAIN_FULL_INFORMATION2

*Type Alias*: `*mut TRUSTED_DOMAIN_FULL_INFORMATION2`



## winapi::um::ntsecapi::PTRUSTED_DOMAIN_INFORMATION_BASIC

*Type Alias*: `um::lsalookup::PLSA_TRUST_INFORMATION`



## winapi::um::ntsecapi::PTRUSTED_DOMAIN_INFORMATION_EX

*Type Alias*: `*mut TRUSTED_DOMAIN_INFORMATION_EX`



## winapi::um::ntsecapi::PTRUSTED_DOMAIN_INFORMATION_EX2

*Type Alias*: `*mut TRUSTED_DOMAIN_INFORMATION_EX2`



## winapi::um::ntsecapi::PTRUSTED_DOMAIN_NAME_INFO

*Type Alias*: `*mut TRUSTED_DOMAIN_NAME_INFO`



## winapi::um::ntsecapi::PTRUSTED_DOMAIN_SUPPORTED_ENCRYPTION_TYPES

*Type Alias*: `*mut TRUSTED_DOMAIN_SUPPORTED_ENCRYPTION_TYPES`



## winapi::um::ntsecapi::PTRUSTED_INFORMATION_CLASS

*Type Alias*: `*mut TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::PTRUSTED_PASSWORD_INFO

*Type Alias*: `*mut TRUSTED_PASSWORD_INFO`



## winapi::um::ntsecapi::PTRUSTED_POSIX_OFFSET_INFO

*Type Alias*: `*mut TRUSTED_POSIX_OFFSET_INFO`



## winapi::um::ntsecapi::Pku2uCertificateS4ULogon

*Constant*: `PKU2U_LOGON_SUBMIT_TYPE`



## winapi::um::ntsecapi::PolicyAccountDomainInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyAuditEventsInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyAuditFullQueryInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyAuditFullSetInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyAuditLogInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyDefaultQuotaInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyDnsDomainInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyDnsDomainInformationInt

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyDomainEfsInformation

*Constant*: `POLICY_DOMAIN_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyDomainKerberosTicketInformation

*Constant*: `POLICY_DOMAIN_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyLastEntry

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyLocalAccountDomainInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyLsaServerRoleInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyModificationInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyNotifyAccountDomainInformation

*Constant*: `POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyNotifyAuditEventsInformation

*Constant*: `POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyNotifyDnsDomainInformation

*Constant*: `POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyNotifyDomainEfsInformation

*Constant*: `POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyNotifyDomainKerberosTicketInformation

*Constant*: `POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyNotifyGlobalSaclInformation

*Constant*: `POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyNotifyMachineAccountPasswordInformation

*Constant*: `POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyNotifyMax

*Constant*: `POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyNotifyServerRoleInformation

*Constant*: `POLICY_NOTIFICATION_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyPdAccountInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyPrimaryDomainInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyReplicaSourceInformation

*Constant*: `POLICY_INFORMATION_CLASS`



## winapi::um::ntsecapi::PolicyServerRoleBackup

*Constant*: `POLICY_LSA_SERVER_ROLE`



## winapi::um::ntsecapi::PolicyServerRolePrimary

*Constant*: `POLICY_LSA_SERVER_ROLE`



## winapi::um::ntsecapi::RTL_ENCRYPT_MEMORY_SIZE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::RTL_ENCRYPT_OPTION_CROSS_PROCESS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::RTL_ENCRYPT_OPTION_SAME_LOGON

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::SECURITY_LOGON_SESSION_DATA

*Struct*

**Fields:**
- `Size: shared::minwindef::ULONG`
- `LogonId: um::winnt::LUID`
- `UserName: um::lsalookup::LSA_UNICODE_STRING`
- `LogonDomain: um::lsalookup::LSA_UNICODE_STRING`
- `AuthenticationPackage: um::lsalookup::LSA_UNICODE_STRING`
- `LogonType: shared::minwindef::ULONG`
- `Session: shared::minwindef::ULONG`
- `Sid: um::winnt::PSID`
- `LogonTime: um::winnt::LARGE_INTEGER`
- `LogonServer: um::lsalookup::LSA_UNICODE_STRING`
- `DnsDomainName: um::lsalookup::LSA_UNICODE_STRING`
- `Upn: um::lsalookup::LSA_UNICODE_STRING`
- `UserFlags: shared::minwindef::ULONG`
- `LastLogonInfo: LSA_LAST_INTER_LOGON_INFO`
- `LogonScript: um::lsalookup::LSA_UNICODE_STRING`
- `ProfilePath: um::lsalookup::LSA_UNICODE_STRING`
- `HomeDirectory: um::lsalookup::LSA_UNICODE_STRING`
- `HomeDirectoryDrive: um::lsalookup::LSA_UNICODE_STRING`
- `LogoffTime: um::winnt::LARGE_INTEGER`
- `KickOffTime: um::winnt::LARGE_INTEGER`
- `PasswordLastSet: um::winnt::LARGE_INTEGER`
- `PasswordCanChange: um::winnt::LARGE_INTEGER`
- `PasswordMustChange: um::winnt::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SECURITY_LOGON_SESSION_DATA`



## winapi::um::ntsecapi::SystemFunction036

*Function*

```rust
fn SystemFunction036(RandomBuffer: PVOID, RandomBufferLength: ULONG) -> BOOLEAN
```



## winapi::um::ntsecapi::SystemFunction040

*Function*

```rust
fn SystemFunction040(Memory: PVOID, MemorySize: ULONG, OptionFlags: ULONG) -> NTSTATUS
```



## winapi::um::ntsecapi::SystemFunction041

*Function*

```rust
fn SystemFunction041(Memory: PVOID, MemorySize: ULONG, OptionFlags: ULONG) -> NTSTATUS
```



## winapi::um::ntsecapi::TRUSTED_CONTROLLERS_INFO

*Struct*

**Fields:**
- `Entries: shared::minwindef::ULONG`
- `Names: um::lsalookup::PLSA_UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_CONTROLLERS_INFO`



## winapi::um::ntsecapi::TRUSTED_DOMAIN_AUTH_INFORMATION

*Struct*

**Fields:**
- `IncomingAuthInfos: shared::minwindef::ULONG`
- `IncomingAuthenticationInformation: PLSA_AUTH_INFORMATION`
- `IncomingPreviousAuthenticationInformation: PLSA_AUTH_INFORMATION`
- `OutgoingAuthInfos: shared::minwindef::ULONG`
- `OutgoingAuthenticationInformation: PLSA_AUTH_INFORMATION`
- `OutgoingPreviousAuthenticationInformation: PLSA_AUTH_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_DOMAIN_AUTH_INFORMATION`



## winapi::um::ntsecapi::TRUSTED_DOMAIN_FULL_INFORMATION

*Struct*

**Fields:**
- `Information: TRUSTED_DOMAIN_INFORMATION_EX`
- `PosixOffset: TRUSTED_POSIX_OFFSET_INFO`
- `AuthInformation: TRUSTED_DOMAIN_AUTH_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_DOMAIN_FULL_INFORMATION`



## winapi::um::ntsecapi::TRUSTED_DOMAIN_FULL_INFORMATION2

*Struct*

**Fields:**
- `Information: TRUSTED_DOMAIN_INFORMATION_EX2`
- `PosixOffset: TRUSTED_POSIX_OFFSET_INFO`
- `AuthInformation: TRUSTED_DOMAIN_AUTH_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_DOMAIN_FULL_INFORMATION2`



## winapi::um::ntsecapi::TRUSTED_DOMAIN_INFORMATION_BASIC

*Type Alias*: `um::lsalookup::LSA_TRUST_INFORMATION`



## winapi::um::ntsecapi::TRUSTED_DOMAIN_INFORMATION_EX

*Struct*

**Fields:**
- `Name: um::lsalookup::LSA_UNICODE_STRING`
- `FlatName: um::lsalookup::LSA_UNICODE_STRING`
- `Sid: um::winnt::PSID`
- `TrustDirection: shared::minwindef::ULONG`
- `TrustType: shared::minwindef::ULONG`
- `TrustAttributes: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_DOMAIN_INFORMATION_EX`



## winapi::um::ntsecapi::TRUSTED_DOMAIN_INFORMATION_EX2

*Struct*

**Fields:**
- `Name: um::lsalookup::LSA_UNICODE_STRING`
- `FlatName: um::lsalookup::LSA_UNICODE_STRING`
- `Sid: um::winnt::PSID`
- `TrustDirection: shared::minwindef::ULONG`
- `TrustType: shared::minwindef::ULONG`
- `TrustAttributes: shared::minwindef::ULONG`
- `ForestTrustLength: shared::minwindef::ULONG`
- `ForestTrustInfo: shared::minwindef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_DOMAIN_INFORMATION_EX2`



## winapi::um::ntsecapi::TRUSTED_DOMAIN_NAME_INFO

*Struct*

**Fields:**
- `Name: um::lsalookup::LSA_UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_DOMAIN_NAME_INFO`



## winapi::um::ntsecapi::TRUSTED_DOMAIN_SUPPORTED_ENCRYPTION_TYPES

*Struct*

**Fields:**
- `SupportedEncryptionTypes: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_DOMAIN_SUPPORTED_ENCRYPTION_TYPES`



## winapi::um::ntsecapi::TRUSTED_INFORMATION_CLASS

*Type Alias*: `u32`



## winapi::um::ntsecapi::TRUSTED_PASSWORD_INFO

*Struct*

**Fields:**
- `Password: um::lsalookup::LSA_UNICODE_STRING`
- `OldPassword: um::lsalookup::LSA_UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_PASSWORD_INFO`



## winapi::um::ntsecapi::TRUSTED_POSIX_OFFSET_INFO

*Struct*

**Fields:**
- `Offset: shared::minwindef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> TRUSTED_POSIX_OFFSET_INFO`



## winapi::um::ntsecapi::TRUST_ATTRIBUTES_USER

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTES_VALID

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_CROSS_ORGANIZATION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_CROSS_ORGANIZATION_NO_TGT_DELEGATION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_FOREST_TRANSITIVE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_NON_TRANSITIVE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_QUARANTINED_DOMAIN

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_TREAT_AS_EXTERNAL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_TRUST_USES_AES_KEYS

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_TRUST_USES_RC4_ENCRYPTION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_UPLEVEL_ONLY

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_ATTRIBUTE_WITHIN_FOREST

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_AUTH_TYPE_CLEAR

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_AUTH_TYPE_NONE

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_AUTH_TYPE_NT4OWF

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_AUTH_TYPE_VERSION

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_DIRECTION_BIDIRECTIONAL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_DIRECTION_DISABLED

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_DIRECTION_INBOUND

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_DIRECTION_OUTBOUND

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_TYPE_DOWNLEVEL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_TYPE_MIT

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TRUST_TYPE_UPLEVEL

*Constant*: `shared::minwindef::ULONG`



## winapi::um::ntsecapi::TrustedControllersInformation

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainAuthInformation

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainAuthInformationInternal

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainFullInformation

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainFullInformation2Internal

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainFullInformationInternal

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainInformationBasic

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainInformationEx

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainInformationEx2Internal

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainNameInformation

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedDomainSupportedEncryptionTypes

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedPasswordInformation

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::TrustedPosixOffsetInformation

*Constant*: `TRUSTED_INFORMATION_CLASS`



## winapi::um::ntsecapi::VALID_PER_USER_AUDIT_POLICY_FLAG

*Constant*: `shared::minwindef::ULONG`



