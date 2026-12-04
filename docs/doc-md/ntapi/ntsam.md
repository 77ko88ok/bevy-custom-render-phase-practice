**ntapi > ntsam**

# Module: ntsam

## Contents

**Structs**

- [`ALIAS_ADM_COMMENT_INFORMATION`](#alias_adm_comment_information)
- [`ALIAS_EXTENDED_INFORMATION`](#alias_extended_information)
- [`ALIAS_GENERAL_INFORMATION`](#alias_general_information)
- [`ALIAS_NAME_INFORMATION`](#alias_name_information)
- [`DOMAIN_DISPLAY_GROUP`](#domain_display_group)
- [`DOMAIN_DISPLAY_MACHINE`](#domain_display_machine)
- [`DOMAIN_DISPLAY_OEM_GROUP`](#domain_display_oem_group)
- [`DOMAIN_DISPLAY_OEM_USER`](#domain_display_oem_user)
- [`DOMAIN_DISPLAY_USER`](#domain_display_user)
- [`DOMAIN_GENERAL_INFORMATION`](#domain_general_information)
- [`DOMAIN_GENERAL_INFORMATION2`](#domain_general_information2)
- [`DOMAIN_LOCALIZABLE_ACCOUNTS_BASIC`](#domain_localizable_accounts_basic)
- [`DOMAIN_LOCALIZABLE_ACCOUNT_ENTRY`](#domain_localizable_account_entry)
- [`DOMAIN_LOCKOUT_INFORMATION`](#domain_lockout_information)
- [`DOMAIN_LOGOFF_INFORMATION`](#domain_logoff_information)
- [`DOMAIN_MODIFIED_INFORMATION`](#domain_modified_information)
- [`DOMAIN_MODIFIED_INFORMATION2`](#domain_modified_information2)
- [`DOMAIN_NAME_INFORMATION`](#domain_name_information)
- [`DOMAIN_OEM_INFORMATION`](#domain_oem_information)
- [`DOMAIN_REPLICATION_INFORMATION`](#domain_replication_information)
- [`DOMAIN_SERVER_ROLE_INFORMATION`](#domain_server_role_information)
- [`DOMAIN_STATE_INFORMATION`](#domain_state_information)
- [`DOMAIN_UAS_INFORMATION`](#domain_uas_information)
- [`GROUP_ADM_COMMENT_INFORMATION`](#group_adm_comment_information)
- [`GROUP_ATTRIBUTE_INFORMATION`](#group_attribute_information)
- [`GROUP_GENERAL_INFORMATION`](#group_general_information)
- [`GROUP_MEMBERSHIP`](#group_membership)
- [`GROUP_NAME_INFORMATION`](#group_name_information)
- [`SAM_ALIAS_MEMBER_ID`](#sam_alias_member_id)
- [`SAM_BYTE_ARRAY`](#sam_byte_array)
- [`SAM_BYTE_ARRAY_32K`](#sam_byte_array_32k)
- [`SAM_GROUP_MEMBER_ID`](#sam_group_member_id)
- [`SAM_OPERATION_OBJCHG_INPUT`](#sam_operation_objchg_input)
- [`SAM_OPERATION_OBJCHG_OUTPUT`](#sam_operation_objchg_output)
- [`SAM_RID_ENUMERATION`](#sam_rid_enumeration)
- [`SAM_SID_ENUMERATION`](#sam_sid_enumeration)
- [`SAM_VALIDATE_AUTHENTICATION_INPUT_ARG`](#sam_validate_authentication_input_arg)
- [`SAM_VALIDATE_PASSWORD_CHANGE_INPUT_ARG`](#sam_validate_password_change_input_arg)
- [`SAM_VALIDATE_PASSWORD_HASH`](#sam_validate_password_hash)
- [`SAM_VALIDATE_PASSWORD_RESET_INPUT_ARG`](#sam_validate_password_reset_input_arg)
- [`SAM_VALIDATE_PERSISTED_FIELDS`](#sam_validate_persisted_fields)
- [`SAM_VALIDATE_STANDARD_OUTPUT_ARG`](#sam_validate_standard_output_arg)
- [`USER_ACCOUNT_INFORMATION`](#user_account_information)
- [`USER_ACCOUNT_NAME_INFORMATION`](#user_account_name_information)
- [`USER_ADMIN_COMMENT_INFORMATION`](#user_admin_comment_information)
- [`USER_CONTROL_INFORMATION`](#user_control_information)
- [`USER_EXPIRES_INFORMATION`](#user_expires_information)
- [`USER_EXTENDED_INFORMATION`](#user_extended_information)
- [`USER_FULL_NAME_INFORMATION`](#user_full_name_information)
- [`USER_GENERAL_INFORMATION`](#user_general_information)
- [`USER_HOME_INFORMATION`](#user_home_information)
- [`USER_LOGON_HOURS_INFORMATION`](#user_logon_hours_information)
- [`USER_LOGON_INFORMATION`](#user_logon_information)
- [`USER_LOGON_UI_INFORMATION`](#user_logon_ui_information)
- [`USER_NAME_INFORMATION`](#user_name_information)
- [`USER_PARAMETERS_INFORMATION`](#user_parameters_information)
- [`USER_PREFERENCES_INFORMATION`](#user_preferences_information)
- [`USER_PRIMARY_GROUP_INFORMATION`](#user_primary_group_information)
- [`USER_PROFILE_INFORMATION`](#user_profile_information)
- [`USER_PWD_CHANGE_FAILURE_INFORMATION`](#user_pwd_change_failure_information)
- [`USER_SCRIPT_INFORMATION`](#user_script_information)
- [`USER_SET_PASSWORD_INFORMATION`](#user_set_password_information)
- [`USER_WORKSTATIONS_INFORMATION`](#user_workstations_information)

**Unions**

- [`DOMAIN_LOCALIZABLE_ACCOUNTS_INFO_BUFFER`](#domain_localizable_accounts_info_buffer)
- [`SAM_DELTA_DATA`](#sam_delta_data)
- [`SAM_GENERIC_OPERATION_INPUT`](#sam_generic_operation_input)
- [`SAM_GENERIC_OPERATION_OUTPUT`](#sam_generic_operation_output)
- [`SAM_VALIDATE_INPUT_ARG`](#sam_validate_input_arg)
- [`SAM_VALIDATE_OUTPUT_ARG`](#sam_validate_output_arg)

**Functions**

- [`SamAddMemberToAlias`](#samaddmembertoalias)
- [`SamAddMemberToGroup`](#samaddmembertogroup)
- [`SamAddMultipleMembersToAlias`](#samaddmultiplememberstoalias)
- [`SamChangePasswordUser`](#samchangepassworduser)
- [`SamChangePasswordUser2`](#samchangepassworduser2)
- [`SamChangePasswordUser3`](#samchangepassworduser3)
- [`SamCloseHandle`](#samclosehandle)
- [`SamConnect`](#samconnect)
- [`SamCreateAliasInDomain`](#samcreatealiasindomain)
- [`SamCreateGroupInDomain`](#samcreategroupindomain)
- [`SamCreateUser2InDomain`](#samcreateuser2indomain)
- [`SamCreateUserInDomain`](#samcreateuserindomain)
- [`SamDeleteAlias`](#samdeletealias)
- [`SamDeleteGroup`](#samdeletegroup)
- [`SamDeleteUser`](#samdeleteuser)
- [`SamEnumerateAliasesInDomain`](#samenumeratealiasesindomain)
- [`SamEnumerateDomainsInSamServer`](#samenumeratedomainsinsamserver)
- [`SamEnumerateGroupsInDomain`](#samenumerategroupsindomain)
- [`SamEnumerateUsersInDomain`](#samenumerateusersindomain)
- [`SamFreeMemory`](#samfreememory)
- [`SamGetAliasMembership`](#samgetaliasmembership)
- [`SamGetCompatibilityMode`](#samgetcompatibilitymode)
- [`SamGetDisplayEnumerationIndex`](#samgetdisplayenumerationindex)
- [`SamGetGroupsForUser`](#samgetgroupsforuser)
- [`SamGetMembersInAlias`](#samgetmembersinalias)
- [`SamGetMembersInGroup`](#samgetmembersingroup)
- [`SamLookupDomainInSamServer`](#samlookupdomaininsamserver)
- [`SamLookupIdsInDomain`](#samlookupidsindomain)
- [`SamLookupNamesInDomain`](#samlookupnamesindomain)
- [`SamOpenAlias`](#samopenalias)
- [`SamOpenDomain`](#samopendomain)
- [`SamOpenGroup`](#samopengroup)
- [`SamOpenUser`](#samopenuser)
- [`SamPerformGenericOperation`](#samperformgenericoperation)
- [`SamQueryDisplayInformation`](#samquerydisplayinformation)
- [`SamQueryInformationAlias`](#samqueryinformationalias)
- [`SamQueryInformationDomain`](#samqueryinformationdomain)
- [`SamQueryInformationGroup`](#samqueryinformationgroup)
- [`SamQueryInformationUser`](#samqueryinformationuser)
- [`SamQueryLocalizableAccountsInDomain`](#samquerylocalizableaccountsindomain)
- [`SamQuerySecurityObject`](#samquerysecurityobject)
- [`SamRegisterObjectChangeNotification`](#samregisterobjectchangenotification)
- [`SamRemoveMemberFromAlias`](#samremovememberfromalias)
- [`SamRemoveMemberFromForeignDomain`](#samremovememberfromforeigndomain)
- [`SamRemoveMemberFromGroup`](#samremovememberfromgroup)
- [`SamRemoveMultipleMembersFromAlias`](#samremovemultiplemembersfromalias)
- [`SamRidToSid`](#samridtosid)
- [`SamSetInformationAlias`](#samsetinformationalias)
- [`SamSetInformationDomain`](#samsetinformationdomain)
- [`SamSetInformationGroup`](#samsetinformationgroup)
- [`SamSetInformationUser`](#samsetinformationuser)
- [`SamSetMemberAttributesOfGroup`](#samsetmemberattributesofgroup)
- [`SamSetSecurityObject`](#samsetsecurityobject)
- [`SamShutdownSamServer`](#samshutdownsamserver)
- [`SamUnregisterObjectChangeNotification`](#samunregisterobjectchangenotification)
- [`SamValidatePassword`](#samvalidatepassword)

**Constants**

- [`ALIAS_ADD_MEMBER`](#alias_add_member)
- [`ALIAS_ALL_ACCESS`](#alias_all_access)
- [`ALIAS_ALL_ADMIN_COMMENT`](#alias_all_admin_comment)
- [`ALIAS_ALL_MEMBER_COUNT`](#alias_all_member_count)
- [`ALIAS_ALL_NAME`](#alias_all_name)
- [`ALIAS_ALL_SHELL_ADMIN_OBJECT_PROPERTIES`](#alias_all_shell_admin_object_properties)
- [`ALIAS_EXECUTE`](#alias_execute)
- [`ALIAS_LIST_MEMBERS`](#alias_list_members)
- [`ALIAS_READ`](#alias_read)
- [`ALIAS_READ_INFORMATION`](#alias_read_information)
- [`ALIAS_REMOVE_MEMBER`](#alias_remove_member)
- [`ALIAS_WRITE`](#alias_write)
- [`ALIAS_WRITE_ACCOUNT`](#alias_write_account)
- [`AliasAdminCommentInformation`](#aliasadmincommentinformation)
- [`AliasExtendedInformation`](#aliasextendedinformation)
- [`AliasGeneralInformation`](#aliasgeneralinformation)
- [`AliasNameInformation`](#aliasnameinformation)
- [`AliasReplicationInformation`](#aliasreplicationinformation)
- [`DOMAIN_ADMINISTER_SERVER`](#domain_administer_server)
- [`DOMAIN_ALL_ACCESS`](#domain_all_access)
- [`DOMAIN_CREATE_ALIAS`](#domain_create_alias)
- [`DOMAIN_CREATE_GROUP`](#domain_create_group)
- [`DOMAIN_CREATE_USER`](#domain_create_user)
- [`DOMAIN_EXECUTE`](#domain_execute)
- [`DOMAIN_GET_ALIAS_MEMBERSHIP`](#domain_get_alias_membership)
- [`DOMAIN_LIST_ACCOUNTS`](#domain_list_accounts)
- [`DOMAIN_LOOKUP`](#domain_lookup)
- [`DOMAIN_READ`](#domain_read)
- [`DOMAIN_READ_OTHER_PARAMETERS`](#domain_read_other_parameters)
- [`DOMAIN_READ_PASSWORD_PARAMETERS`](#domain_read_password_parameters)
- [`DOMAIN_WRITE`](#domain_write)
- [`DOMAIN_WRITE_OTHER_PARAMETERS`](#domain_write_other_parameters)
- [`DOMAIN_WRITE_PASSWORD_PARAMS`](#domain_write_password_params)
- [`DomainDisplayGroup`](#domaindisplaygroup)
- [`DomainDisplayMachine`](#domaindisplaymachine)
- [`DomainDisplayOemGroup`](#domaindisplayoemgroup)
- [`DomainDisplayOemUser`](#domaindisplayoemuser)
- [`DomainDisplayServer`](#domaindisplayserver)
- [`DomainDisplayUser`](#domaindisplayuser)
- [`DomainGeneralInformation`](#domaingeneralinformation)
- [`DomainGeneralInformation2`](#domaingeneralinformation2)
- [`DomainLocalizableAccountsBasic`](#domainlocalizableaccountsbasic)
- [`DomainLockoutInformation`](#domainlockoutinformation)
- [`DomainLogoffInformation`](#domainlogoffinformation)
- [`DomainModifiedInformation`](#domainmodifiedinformation)
- [`DomainModifiedInformation2`](#domainmodifiedinformation2)
- [`DomainNameInformation`](#domainnameinformation)
- [`DomainOemInformation`](#domainoeminformation)
- [`DomainPasswordComplex`](#domainpasswordcomplex)
- [`DomainPasswordInformation`](#domainpasswordinformation)
- [`DomainPasswordSimple`](#domainpasswordsimple)
- [`DomainReplicationInformation`](#domainreplicationinformation)
- [`DomainServerDisabled`](#domainserverdisabled)
- [`DomainServerEnabled`](#domainserverenabled)
- [`DomainServerRoleBackup`](#domainserverrolebackup)
- [`DomainServerRoleInformation`](#domainserverroleinformation)
- [`DomainServerRolePrimary`](#domainserverroleprimary)
- [`DomainStateInformation`](#domainstateinformation)
- [`DomainUasInformation`](#domainuasinformation)
- [`GROUP_ADD_MEMBER`](#group_add_member)
- [`GROUP_ALL_ACCESS`](#group_all_access)
- [`GROUP_EXECUTE`](#group_execute)
- [`GROUP_LIST_MEMBERS`](#group_list_members)
- [`GROUP_READ`](#group_read)
- [`GROUP_READ_INFORMATION`](#group_read_information)
- [`GROUP_REMOVE_MEMBER`](#group_remove_member)
- [`GROUP_TYPE_ACCOUNT_GROUP`](#group_type_account_group)
- [`GROUP_TYPE_APP_BASIC_GROUP`](#group_type_app_basic_group)
- [`GROUP_TYPE_APP_QUERY_GROUP`](#group_type_app_query_group)
- [`GROUP_TYPE_BUILTIN_LOCAL_GROUP`](#group_type_builtin_local_group)
- [`GROUP_TYPE_RESOURCE_BEHAVOIR`](#group_type_resource_behavoir)
- [`GROUP_TYPE_RESOURCE_GROUP`](#group_type_resource_group)
- [`GROUP_TYPE_SECURITY_ENABLED`](#group_type_security_enabled)
- [`GROUP_TYPE_UNIVERSAL_GROUP`](#group_type_universal_group)
- [`GROUP_WRITE`](#group_write)
- [`GROUP_WRITE_ACCOUNT`](#group_write_account)
- [`GroupAdminCommentInformation`](#groupadmincommentinformation)
- [`GroupAttributeInformation`](#groupattributeinformation)
- [`GroupGeneralInformation`](#groupgeneralinformation)
- [`GroupNameInformation`](#groupnameinformation)
- [`GroupReplicationInformation`](#groupreplicationinformation)
- [`SAM_DELTA_NOTIFY_ROUTINE`](#sam_delta_notify_routine)
- [`SAM_GLOBAL_GROUP_ACCOUNT`](#sam_global_group_account)
- [`SAM_LOCAL_GROUP_ACCOUNT`](#sam_local_group_account)
- [`SAM_MAXIMUM_LOOKUP_COUNT`](#sam_maximum_lookup_count)
- [`SAM_MAXIMUM_LOOKUP_LENGTH`](#sam_maximum_lookup_length)
- [`SAM_MAX_PASSWORD_LENGTH`](#sam_max_password_length)
- [`SAM_PASSWORD_ENCRYPTION_SALT_LEN`](#sam_password_encryption_salt_len)
- [`SAM_PWD_CHANGE_FAILED_BY_FILTER`](#sam_pwd_change_failed_by_filter)
- [`SAM_PWD_CHANGE_FAILURE_REASON_MAX`](#sam_pwd_change_failure_reason_max)
- [`SAM_PWD_CHANGE_FULLNAME_IN_PASSWORD`](#sam_pwd_change_fullname_in_password)
- [`SAM_PWD_CHANGE_MACHINE_PASSWORD_NOT_DEFAULT`](#sam_pwd_change_machine_password_not_default)
- [`SAM_PWD_CHANGE_NOT_COMPLEX`](#sam_pwd_change_not_complex)
- [`SAM_PWD_CHANGE_NO_ERROR`](#sam_pwd_change_no_error)
- [`SAM_PWD_CHANGE_PASSWORD_TOO_LONG`](#sam_pwd_change_password_too_long)
- [`SAM_PWD_CHANGE_PASSWORD_TOO_SHORT`](#sam_pwd_change_password_too_short)
- [`SAM_PWD_CHANGE_PWD_IN_HISTORY`](#sam_pwd_change_pwd_in_history)
- [`SAM_PWD_CHANGE_USERNAME_IN_PASSWORD`](#sam_pwd_change_username_in_password)
- [`SAM_SERVER_ALL_ACCESS`](#sam_server_all_access)
- [`SAM_SERVER_CONNECT`](#sam_server_connect)
- [`SAM_SERVER_CREATE_DOMAIN`](#sam_server_create_domain)
- [`SAM_SERVER_ENUMERATE_DOMAINS`](#sam_server_enumerate_domains)
- [`SAM_SERVER_EXECUTE`](#sam_server_execute)
- [`SAM_SERVER_INITIALIZE`](#sam_server_initialize)
- [`SAM_SERVER_LOOKUP_DOMAIN`](#sam_server_lookup_domain)
- [`SAM_SERVER_READ`](#sam_server_read)
- [`SAM_SERVER_SHUTDOWN`](#sam_server_shutdown)
- [`SAM_SERVER_WRITE`](#sam_server_write)
- [`SAM_SID_COMPATIBILITY_ALL`](#sam_sid_compatibility_all)
- [`SAM_SID_COMPATIBILITY_LAX`](#sam_sid_compatibility_lax)
- [`SAM_SID_COMPATIBILITY_STRICT`](#sam_sid_compatibility_strict)
- [`SAM_USER_ACCOUNT`](#sam_user_account)
- [`SAM_VALIDATE_BAD_PASSWORD_COUNT`](#sam_validate_bad_password_count)
- [`SAM_VALIDATE_BAD_PASSWORD_TIME`](#sam_validate_bad_password_time)
- [`SAM_VALIDATE_LOCKOUT_TIME`](#sam_validate_lockout_time)
- [`SAM_VALIDATE_PASSWORD_HISTORY`](#sam_validate_password_history)
- [`SAM_VALIDATE_PASSWORD_HISTORY_LENGTH`](#sam_validate_password_history_length)
- [`SAM_VALIDATE_PASSWORD_LAST_SET`](#sam_validate_password_last_set)
- [`SamObjectAlias`](#samobjectalias)
- [`SamObjectChangeNotificationOperation`](#samobjectchangenotificationoperation)
- [`SamObjectGroup`](#samobjectgroup)
- [`SamObjectUser`](#samobjectuser)
- [`SamValidateAccountLockedOut`](#samvalidateaccountlockedout)
- [`SamValidateAuthentication`](#samvalidateauthentication)
- [`SamValidatePasswordChange`](#samvalidatepasswordchange)
- [`SamValidatePasswordExpired`](#samvalidatepasswordexpired)
- [`SamValidatePasswordFilterError`](#samvalidatepasswordfiltererror)
- [`SamValidatePasswordIncorrect`](#samvalidatepasswordincorrect)
- [`SamValidatePasswordIsInHistory`](#samvalidatepasswordisinhistory)
- [`SamValidatePasswordMustChange`](#samvalidatepasswordmustchange)
- [`SamValidatePasswordNotComplexEnough`](#samvalidatepasswordnotcomplexenough)
- [`SamValidatePasswordReset`](#samvalidatepasswordreset)
- [`SamValidatePasswordTooLong`](#samvalidatepasswordtoolong)
- [`SamValidatePasswordTooRecent`](#samvalidatepasswordtoorecent)
- [`SamValidatePasswordTooShort`](#samvalidatepasswordtooshort)
- [`SamValidateSuccess`](#samvalidatesuccess)
- [`SecurityDbChange`](#securitydbchange)
- [`SecurityDbChangeMemberAdd`](#securitydbchangememberadd)
- [`SecurityDbChangeMemberDel`](#securitydbchangememberdel)
- [`SecurityDbChangeMemberSet`](#securitydbchangememberset)
- [`SecurityDbChangePassword`](#securitydbchangepassword)
- [`SecurityDbDelete`](#securitydbdelete)
- [`SecurityDbNew`](#securitydbnew)
- [`SecurityDbObjectLsaAccount`](#securitydbobjectlsaaccount)
- [`SecurityDbObjectLsaPolicy`](#securitydbobjectlsapolicy)
- [`SecurityDbObjectLsaSecret`](#securitydbobjectlsasecret)
- [`SecurityDbObjectLsaTDomain`](#securitydbobjectlsatdomain)
- [`SecurityDbObjectSamAlias`](#securitydbobjectsamalias)
- [`SecurityDbObjectSamDomain`](#securitydbobjectsamdomain)
- [`SecurityDbObjectSamGroup`](#securitydbobjectsamgroup)
- [`SecurityDbObjectSamUser`](#securitydbobjectsamuser)
- [`SecurityDbRename`](#securitydbrename)
- [`USER_ALL_ACCESS`](#user_all_access)
- [`USER_ALL_ACCOUNTEXPIRES`](#user_all_accountexpires)
- [`USER_ALL_ADMINCOMMENT`](#user_all_admincomment)
- [`USER_ALL_BADPASSWORDCOUNT`](#user_all_badpasswordcount)
- [`USER_ALL_CODEPAGE`](#user_all_codepage)
- [`USER_ALL_COUNTRYCODE`](#user_all_countrycode)
- [`USER_ALL_FULLNAME`](#user_all_fullname)
- [`USER_ALL_HOMEDIRECTORY`](#user_all_homedirectory)
- [`USER_ALL_HOMEDIRECTORYDRIVE`](#user_all_homedirectorydrive)
- [`USER_ALL_LASTLOGOFF`](#user_all_lastlogoff)
- [`USER_ALL_LASTLOGON`](#user_all_lastlogon)
- [`USER_ALL_LMPASSWORDPRESENT`](#user_all_lmpasswordpresent)
- [`USER_ALL_LOGONCOUNT`](#user_all_logoncount)
- [`USER_ALL_LOGONHOURS`](#user_all_logonhours)
- [`USER_ALL_NTPASSWORDPRESENT`](#user_all_ntpasswordpresent)
- [`USER_ALL_OWFPASSWORD`](#user_all_owfpassword)
- [`USER_ALL_PARAMETERS`](#user_all_parameters)
- [`USER_ALL_PASSWORDCANCHANGE`](#user_all_passwordcanchange)
- [`USER_ALL_PASSWORDEXPIRED`](#user_all_passwordexpired)
- [`USER_ALL_PASSWORDLASTSET`](#user_all_passwordlastset)
- [`USER_ALL_PASSWORDMUSTCHANGE`](#user_all_passwordmustchange)
- [`USER_ALL_PRIMARYGROUPID`](#user_all_primarygroupid)
- [`USER_ALL_PRIVATEDATA`](#user_all_privatedata)
- [`USER_ALL_PROFILEPATH`](#user_all_profilepath)
- [`USER_ALL_READ_ACCOUNT_MASK`](#user_all_read_account_mask)
- [`USER_ALL_READ_CANT_MASK`](#user_all_read_cant_mask)
- [`USER_ALL_READ_GENERAL_MASK`](#user_all_read_general_mask)
- [`USER_ALL_READ_LOGON_MASK`](#user_all_read_logon_mask)
- [`USER_ALL_READ_PREFERENCES_MASK`](#user_all_read_preferences_mask)
- [`USER_ALL_READ_TRUSTED_MASK`](#user_all_read_trusted_mask)
- [`USER_ALL_SCRIPTPATH`](#user_all_scriptpath)
- [`USER_ALL_SECURITYDESCRIPTOR`](#user_all_securitydescriptor)
- [`USER_ALL_UNDEFINED_MASK`](#user_all_undefined_mask)
- [`USER_ALL_USERACCOUNTCONTROL`](#user_all_useraccountcontrol)
- [`USER_ALL_USERCOMMENT`](#user_all_usercomment)
- [`USER_ALL_USERID`](#user_all_userid)
- [`USER_ALL_USERNAME`](#user_all_username)
- [`USER_ALL_WORKSTATIONS`](#user_all_workstations)
- [`USER_ALL_WRITE_ACCOUNT_MASK`](#user_all_write_account_mask)
- [`USER_ALL_WRITE_CANT_MASK`](#user_all_write_cant_mask)
- [`USER_ALL_WRITE_FORCE_PASSWORD_CHANGE_MASK`](#user_all_write_force_password_change_mask)
- [`USER_ALL_WRITE_PREFERENCES_MASK`](#user_all_write_preferences_mask)
- [`USER_ALL_WRITE_TRUSTED_MASK`](#user_all_write_trusted_mask)
- [`USER_CHANGE_PASSWORD`](#user_change_password)
- [`USER_EXECUTE`](#user_execute)
- [`USER_EXTENDED_FIELD_DONT_SHOW_IN_LOGON_UI`](#user_extended_field_dont_show_in_logon_ui)
- [`USER_EXTENDED_FIELD_PASSWORD_HINT`](#user_extended_field_password_hint)
- [`USER_EXTENDED_FIELD_SHELL_ADMIN_OBJECT_PROPERTIES`](#user_extended_field_shell_admin_object_properties)
- [`USER_EXTENDED_FIELD_USER_TILE`](#user_extended_field_user_tile)
- [`USER_FORCE_PASSWORD_CHANGE`](#user_force_password_change)
- [`USER_LIST_GROUPS`](#user_list_groups)
- [`USER_READ`](#user_read)
- [`USER_READ_ACCOUNT`](#user_read_account)
- [`USER_READ_GENERAL`](#user_read_general)
- [`USER_READ_GROUP_INFORMATION`](#user_read_group_information)
- [`USER_READ_LOGON`](#user_read_logon)
- [`USER_READ_PREFERENCES`](#user_read_preferences)
- [`USER_WRITE`](#user_write)
- [`USER_WRITE_ACCOUNT`](#user_write_account)
- [`USER_WRITE_GROUP_INFORMATION`](#user_write_group_information)
- [`USER_WRITE_PREFERENCES`](#user_write_preferences)
- [`UserAccountInformation`](#useraccountinformation)
- [`UserAccountNameInformation`](#useraccountnameinformation)
- [`UserAdminCommentInformation`](#useradmincommentinformation)
- [`UserAllInformation`](#userallinformation)
- [`UserControlInformation`](#usercontrolinformation)
- [`UserExpiresInformation`](#userexpiresinformation)
- [`UserExtendedInformation`](#userextendedinformation)
- [`UserFullNameInformation`](#userfullnameinformation)
- [`UserGeneralInformation`](#usergeneralinformation)
- [`UserHomeInformation`](#userhomeinformation)
- [`UserInternal1Information`](#userinternal1information)
- [`UserInternal2Information`](#userinternal2information)
- [`UserInternal3Information`](#userinternal3information)
- [`UserInternal4Information`](#userinternal4information)
- [`UserInternal4InformationNew`](#userinternal4informationnew)
- [`UserInternal5Information`](#userinternal5information)
- [`UserInternal5InformationNew`](#userinternal5informationnew)
- [`UserInternal6Information`](#userinternal6information)
- [`UserLogonHoursInformation`](#userlogonhoursinformation)
- [`UserLogonInformation`](#userlogoninformation)
- [`UserLogonUIInformation`](#userlogonuiinformation)
- [`UserNameInformation`](#usernameinformation)
- [`UserParametersInformation`](#userparametersinformation)
- [`UserPreferencesInformation`](#userpreferencesinformation)
- [`UserPrimaryGroupInformation`](#userprimarygroupinformation)
- [`UserProfileInformation`](#userprofileinformation)
- [`UserScriptInformation`](#userscriptinformation)
- [`UserSetPasswordInformation`](#usersetpasswordinformation)
- [`UserWorkStationsInformation`](#userworkstationsinformation)

**Type Aliases**

- [`ALIAS_INFORMATION_CLASS`](#alias_information_class)
- [`DOMAIN_DISPLAY_INFORMATION`](#domain_display_information)
- [`DOMAIN_INFORMATION_CLASS`](#domain_information_class)
- [`DOMAIN_LOCALIZABLE_ACCOUNTS_INFORMATION`](#domain_localizable_accounts_information)
- [`DOMAIN_PASSWORD_CONSTRUCTION`](#domain_password_construction)
- [`DOMAIN_SERVER_ENABLE_STATE`](#domain_server_enable_state)
- [`DOMAIN_SERVER_ROLE`](#domain_server_role)
- [`GROUP_INFORMATION_CLASS`](#group_information_class)
- [`PALIAS_ADM_COMMENT_INFORMATION`](#palias_adm_comment_information)
- [`PALIAS_EXTENDED_INFORMATION`](#palias_extended_information)
- [`PALIAS_GENERAL_INFORMATION`](#palias_general_information)
- [`PALIAS_NAME_INFORMATION`](#palias_name_information)
- [`PASSWORD_POLICY_VALIDATION_TYPE`](#password_policy_validation_type)
- [`PDOMAIN_DISPLAY_GROUP`](#pdomain_display_group)
- [`PDOMAIN_DISPLAY_INFORMATION`](#pdomain_display_information)
- [`PDOMAIN_DISPLAY_MACHINE`](#pdomain_display_machine)
- [`PDOMAIN_DISPLAY_OEM_GROUP`](#pdomain_display_oem_group)
- [`PDOMAIN_DISPLAY_OEM_USER`](#pdomain_display_oem_user)
- [`PDOMAIN_DISPLAY_USER`](#pdomain_display_user)
- [`PDOMAIN_GENERAL_INFORMATION`](#pdomain_general_information)
- [`PDOMAIN_GENERAL_INFORMATION2`](#pdomain_general_information2)
- [`PDOMAIN_LOCALIZABLE_ACCOUNTS_BASIC`](#pdomain_localizable_accounts_basic)
- [`PDOMAIN_LOCALIZABLE_ACCOUNTS_INFORMATION`](#pdomain_localizable_accounts_information)
- [`PDOMAIN_LOCALIZABLE_ACCOUNTS_INFO_BUFFER`](#pdomain_localizable_accounts_info_buffer)
- [`PDOMAIN_LOCALIZABLE_ACCOUNT_ENTRY`](#pdomain_localizable_account_entry)
- [`PDOMAIN_LOCKOUT_INFORMATION`](#pdomain_lockout_information)
- [`PDOMAIN_LOGOFF_INFORMATION`](#pdomain_logoff_information)
- [`PDOMAIN_MODIFIED_INFORMATION`](#pdomain_modified_information)
- [`PDOMAIN_MODIFIED_INFORMATION2`](#pdomain_modified_information2)
- [`PDOMAIN_NAME_INFORMATION`](#pdomain_name_information)
- [`PDOMAIN_OEM_INFORMATION`](#pdomain_oem_information)
- [`PDOMAIN_REPLICATION_INFORMATION`](#pdomain_replication_information)
- [`PDOMAIN_SERVER_ENABLE_STATE`](#pdomain_server_enable_state)
- [`PDOMAIN_SERVER_ROLE`](#pdomain_server_role)
- [`PDOMAIN_SERVER_ROLE_INFORMATION`](#pdomain_server_role_information)
- [`PDOMAIN_STATE_INFORMATION`](#pdomain_state_information)
- [`PGROUP_ADM_COMMENT_INFORMATION`](#pgroup_adm_comment_information)
- [`PGROUP_ATTRIBUTE_INFORMATION`](#pgroup_attribute_information)
- [`PGROUP_GENERAL_INFORMATION`](#pgroup_general_information)
- [`PGROUP_MEMBERSHIP`](#pgroup_membership)
- [`PGROUP_NAME_INFORMATION`](#pgroup_name_information)
- [`PSAM_ACCOUNT_TYPE`](#psam_account_type)
- [`PSAM_ALIAS_MEMBER_ID`](#psam_alias_member_id)
- [`PSAM_BYTE_ARRAY`](#psam_byte_array)
- [`PSAM_BYTE_ARRAY_32K`](#psam_byte_array_32k)
- [`PSAM_DELTA_DATA`](#psam_delta_data)
- [`PSAM_DELTA_NOTIFICATION_ROUTINE`](#psam_delta_notification_routine)
- [`PSAM_ENUMERATE_HANDLE`](#psam_enumerate_handle)
- [`PSAM_GENERIC_OPERATION_INPUT`](#psam_generic_operation_input)
- [`PSAM_GENERIC_OPERATION_OUTPUT`](#psam_generic_operation_output)
- [`PSAM_GENERIC_OPERATION_TYPE`](#psam_generic_operation_type)
- [`PSAM_GROUP_MEMBER_ID`](#psam_group_member_id)
- [`PSAM_HANDLE`](#psam_handle)
- [`PSAM_OPERATION_OBJCHG_INPUT`](#psam_operation_objchg_input)
- [`PSAM_OPERATION_OBJCHG_OUTPUT`](#psam_operation_objchg_output)
- [`PSAM_RID_ENUMERATION`](#psam_rid_enumeration)
- [`PSAM_SHELL_OBJECT_PROPERTIES`](#psam_shell_object_properties)
- [`PSAM_SID_ENUMERATION`](#psam_sid_enumeration)
- [`PSAM_USER_TILE`](#psam_user_tile)
- [`PSAM_VALIDATE_AUTHENTICATION_INPUT_ARG`](#psam_validate_authentication_input_arg)
- [`PSAM_VALIDATE_INPUT_ARG`](#psam_validate_input_arg)
- [`PSAM_VALIDATE_OUTPUT_ARG`](#psam_validate_output_arg)
- [`PSAM_VALIDATE_PASSWORD_CHANGE_INPUT_ARG`](#psam_validate_password_change_input_arg)
- [`PSAM_VALIDATE_PASSWORD_HASH`](#psam_validate_password_hash)
- [`PSAM_VALIDATE_PASSWORD_RESET_INPUT_ARG`](#psam_validate_password_reset_input_arg)
- [`PSAM_VALIDATE_PERSISTED_FIELDS`](#psam_validate_persisted_fields)
- [`PSAM_VALIDATE_STANDARD_OUTPUT_ARG`](#psam_validate_standard_output_arg)
- [`PSAM_VALIDATE_VALIDATION_STATUS`](#psam_validate_validation_status)
- [`PSECURITY_DB_DELTA_TYPE`](#psecurity_db_delta_type)
- [`PSECURITY_DB_OBJECT_TYPE`](#psecurity_db_object_type)
- [`PUSER_ACCOUNT_INFORMATION`](#puser_account_information)
- [`PUSER_ACCOUNT_NAME_INFORMATION`](#puser_account_name_information)
- [`PUSER_ADMIN_COMMENT_INFORMATION`](#puser_admin_comment_information)
- [`PUSER_CONTROL_INFORMATION`](#puser_control_information)
- [`PUSER_EXPIRES_INFORMATION`](#puser_expires_information)
- [`PUSER_EXTENDED_INFORMATION`](#puser_extended_information)
- [`PUSER_FULL_NAME_INFORMATION`](#puser_full_name_information)
- [`PUSER_GENERAL_INFORMATION`](#puser_general_information)
- [`PUSER_HOME_INFORMATION`](#puser_home_information)
- [`PUSER_INFORMATION_CLASS`](#puser_information_class)
- [`PUSER_LOGON_HOURS_INFORMATION`](#puser_logon_hours_information)
- [`PUSER_LOGON_INFORMATION`](#puser_logon_information)
- [`PUSER_LOGON_UI_INFORMATION`](#puser_logon_ui_information)
- [`PUSER_NAME_INFORMATION`](#puser_name_information)
- [`PUSER_PARAMETERS_INFORMATION`](#puser_parameters_information)
- [`PUSER_PREFERENCES_INFORMATION`](#puser_preferences_information)
- [`PUSER_PRIMARY_GROUP_INFORMATION`](#puser_primary_group_information)
- [`PUSER_PROFILE_INFORMATION`](#puser_profile_information)
- [`PUSER_PWD_CHANGE_FAILURE_INFORMATION`](#puser_pwd_change_failure_information)
- [`PUSER_SCRIPT_INFORMATION`](#puser_script_information)
- [`PUSER_SET_PASSWORD_INFORMATION`](#puser_set_password_information)
- [`PUSER_WORKSTATIONS_INFORMATION`](#puser_workstations_information)
- [`SAM_ACCOUNT_TYPE`](#sam_account_type)
- [`SAM_ENUMERATE_HANDLE`](#sam_enumerate_handle)
- [`SAM_GENERIC_OPERATION_TYPE`](#sam_generic_operation_type)
- [`SAM_HANDLE`](#sam_handle)
- [`SAM_SHELL_OBJECT_PROPERTIES`](#sam_shell_object_properties)
- [`SAM_USER_TILE`](#sam_user_tile)
- [`SAM_VALIDATE_VALIDATION_STATUS`](#sam_validate_validation_status)
- [`SECURITY_DB_DELTA_TYPE`](#security_db_delta_type)
- [`SECURITY_DB_OBJECT_TYPE`](#security_db_object_type)
- [`USER_INFORMATION_CLASS`](#user_information_class)

---

## ntapi::ntsam::ALIAS_ADD_MEMBER

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::ALIAS_ADM_COMMENT_INFORMATION

*Struct*

**Fields:**
- `AdminComment: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALIAS_ADM_COMMENT_INFORMATION`



## ntapi::ntsam::ALIAS_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::ALIAS_ALL_ADMIN_COMMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::ALIAS_ALL_MEMBER_COUNT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::ALIAS_ALL_NAME

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::ALIAS_ALL_SHELL_ADMIN_OBJECT_PROPERTIES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::ALIAS_EXECUTE

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::ALIAS_EXTENDED_INFORMATION

*Struct*

**Fields:**
- `WhichFields: winapi::shared::ntdef::ULONG`
- `ShellAdminObjectProperties: SAM_SHELL_OBJECT_PROPERTIES`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALIAS_EXTENDED_INFORMATION`



## ntapi::ntsam::ALIAS_GENERAL_INFORMATION

*Struct*

**Fields:**
- `Name: winapi::shared::ntdef::UNICODE_STRING`
- `MemberCount: winapi::shared::ntdef::ULONG`
- `AdminComment: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALIAS_GENERAL_INFORMATION`



## ntapi::ntsam::ALIAS_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntsam::ALIAS_LIST_MEMBERS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::ALIAS_NAME_INFORMATION

*Struct*

**Fields:**
- `Name: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ALIAS_NAME_INFORMATION`



## ntapi::ntsam::ALIAS_READ

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::ALIAS_READ_INFORMATION

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::ALIAS_REMOVE_MEMBER

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::ALIAS_WRITE

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::ALIAS_WRITE_ACCOUNT

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::AliasAdminCommentInformation

*Constant*: `ALIAS_INFORMATION_CLASS`



## ntapi::ntsam::AliasExtendedInformation

*Constant*: `ALIAS_INFORMATION_CLASS`



## ntapi::ntsam::AliasGeneralInformation

*Constant*: `ALIAS_INFORMATION_CLASS`



## ntapi::ntsam::AliasNameInformation

*Constant*: `ALIAS_INFORMATION_CLASS`



## ntapi::ntsam::AliasReplicationInformation

*Constant*: `ALIAS_INFORMATION_CLASS`



## ntapi::ntsam::DOMAIN_ADMINISTER_SERVER

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_ALL_ACCESS

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_CREATE_ALIAS

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_CREATE_GROUP

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_CREATE_USER

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_DISPLAY_GROUP

*Struct*

**Fields:**
- `Index: winapi::shared::ntdef::ULONG`
- `Rid: winapi::shared::ntdef::ULONG`
- `Attributes: winapi::shared::ntdef::ULONG`
- `Group: winapi::shared::ntdef::UNICODE_STRING`
- `Comment: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_DISPLAY_GROUP`



## ntapi::ntsam::DOMAIN_DISPLAY_INFORMATION

*Type Alias*: `u32`



## ntapi::ntsam::DOMAIN_DISPLAY_MACHINE

*Struct*

**Fields:**
- `Index: winapi::shared::ntdef::ULONG`
- `Rid: winapi::shared::ntdef::ULONG`
- `AccountControl: winapi::shared::ntdef::ULONG`
- `Machine: winapi::shared::ntdef::UNICODE_STRING`
- `Comment: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_DISPLAY_MACHINE`



## ntapi::ntsam::DOMAIN_DISPLAY_OEM_GROUP

*Struct*

**Fields:**
- `Index: winapi::shared::ntdef::ULONG`
- `Group: winapi::shared::ntdef::OEM_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_DISPLAY_OEM_GROUP`



## ntapi::ntsam::DOMAIN_DISPLAY_OEM_USER

*Struct*

**Fields:**
- `Index: winapi::shared::ntdef::ULONG`
- `User: winapi::shared::ntdef::OEM_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_DISPLAY_OEM_USER`



## ntapi::ntsam::DOMAIN_DISPLAY_USER

*Struct*

**Fields:**
- `Index: winapi::shared::ntdef::ULONG`
- `Rid: winapi::shared::ntdef::ULONG`
- `AccountControl: winapi::shared::ntdef::ULONG`
- `LogonName: winapi::shared::ntdef::UNICODE_STRING`
- `AdminComment: winapi::shared::ntdef::UNICODE_STRING`
- `FullName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_DISPLAY_USER`



## ntapi::ntsam::DOMAIN_EXECUTE

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_GENERAL_INFORMATION

*Struct*

**Fields:**
- `ForceLogoff: winapi::shared::ntdef::LARGE_INTEGER`
- `OemInformation: winapi::shared::ntdef::UNICODE_STRING`
- `DomainName: winapi::shared::ntdef::UNICODE_STRING`
- `ReplicaSourceNodeName: winapi::shared::ntdef::UNICODE_STRING`
- `DomainModifiedCount: winapi::shared::ntdef::LARGE_INTEGER`
- `DomainServerState: DOMAIN_SERVER_ENABLE_STATE`
- `DomainServerRole: DOMAIN_SERVER_ROLE`
- `UasCompatibilityRequired: winapi::shared::ntdef::BOOLEAN`
- `UserCount: winapi::shared::ntdef::ULONG`
- `GroupCount: winapi::shared::ntdef::ULONG`
- `AliasCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_GENERAL_INFORMATION`



## ntapi::ntsam::DOMAIN_GENERAL_INFORMATION2

*Struct*

**Fields:**
- `I1: DOMAIN_GENERAL_INFORMATION`
- `LockoutDuration: winapi::shared::ntdef::LARGE_INTEGER`
- `LockoutObservationWindow: winapi::shared::ntdef::LARGE_INTEGER`
- `LockoutThreshold: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_GENERAL_INFORMATION2`



## ntapi::ntsam::DOMAIN_GET_ALIAS_MEMBERSHIP

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntsam::DOMAIN_LIST_ACCOUNTS

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_LOCALIZABLE_ACCOUNTS_BASIC

*Struct*

**Fields:**
- `Count: winapi::shared::ntdef::ULONG`
- `Entries: *mut DOMAIN_LOCALIZABLE_ACCOUNT_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_LOCALIZABLE_ACCOUNTS_BASIC`



## ntapi::ntsam::DOMAIN_LOCALIZABLE_ACCOUNTS_INFORMATION

*Type Alias*: `u32`



## ntapi::ntsam::DOMAIN_LOCALIZABLE_ACCOUNTS_INFO_BUFFER

*Union*

**Fields:**
- `Basic: DOMAIN_LOCALIZABLE_ACCOUNTS_BASIC`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_LOCALIZABLE_ACCOUNTS_INFO_BUFFER`



## ntapi::ntsam::DOMAIN_LOCALIZABLE_ACCOUNT_ENTRY

*Struct*

**Fields:**
- `Rid: winapi::shared::ntdef::ULONG`
- `Use: winapi::um::winnt::SID_NAME_USE`
- `Name: winapi::shared::ntdef::UNICODE_STRING`
- `AdminComment: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_LOCALIZABLE_ACCOUNT_ENTRY`



## ntapi::ntsam::DOMAIN_LOCKOUT_INFORMATION

*Struct*

**Fields:**
- `LockoutDuration: winapi::shared::ntdef::LARGE_INTEGER`
- `LockoutObservationWindow: winapi::shared::ntdef::LARGE_INTEGER`
- `LockoutThreshold: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_LOCKOUT_INFORMATION`



## ntapi::ntsam::DOMAIN_LOGOFF_INFORMATION

*Struct*

**Fields:**
- `ForceLogoff: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_LOGOFF_INFORMATION`



## ntapi::ntsam::DOMAIN_LOOKUP

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_MODIFIED_INFORMATION

*Struct*

**Fields:**
- `DomainModifiedCount: winapi::shared::ntdef::LARGE_INTEGER`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_MODIFIED_INFORMATION`



## ntapi::ntsam::DOMAIN_MODIFIED_INFORMATION2

*Struct*

**Fields:**
- `DomainModifiedCount: winapi::shared::ntdef::LARGE_INTEGER`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ModifiedCountAtLastPromotion: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_MODIFIED_INFORMATION2`



## ntapi::ntsam::DOMAIN_NAME_INFORMATION

*Struct*

**Fields:**
- `DomainName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_NAME_INFORMATION`



## ntapi::ntsam::DOMAIN_OEM_INFORMATION

*Struct*

**Fields:**
- `OemInformation: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_OEM_INFORMATION`



## ntapi::ntsam::DOMAIN_PASSWORD_CONSTRUCTION

*Type Alias*: `u32`



## ntapi::ntsam::DOMAIN_READ

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_READ_OTHER_PARAMETERS

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_READ_PASSWORD_PARAMETERS

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_REPLICATION_INFORMATION

*Struct*

**Fields:**
- `ReplicaSourceNodeName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_REPLICATION_INFORMATION`



## ntapi::ntsam::DOMAIN_SERVER_ENABLE_STATE

*Type Alias*: `u32`



## ntapi::ntsam::DOMAIN_SERVER_ROLE

*Type Alias*: `u32`



## ntapi::ntsam::DOMAIN_SERVER_ROLE_INFORMATION

*Struct*

**Fields:**
- `DomainServerRole: DOMAIN_SERVER_ROLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_SERVER_ROLE_INFORMATION`



## ntapi::ntsam::DOMAIN_STATE_INFORMATION

*Struct*

**Fields:**
- `DomainServerState: DOMAIN_SERVER_ENABLE_STATE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_STATE_INFORMATION`



## ntapi::ntsam::DOMAIN_UAS_INFORMATION

*Struct*

**Fields:**
- `UasCompatibilityRequired: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DOMAIN_UAS_INFORMATION`



## ntapi::ntsam::DOMAIN_WRITE

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_WRITE_OTHER_PARAMETERS

*Constant*: `u32`



## ntapi::ntsam::DOMAIN_WRITE_PASSWORD_PARAMS

*Constant*: `u32`



## ntapi::ntsam::DomainDisplayGroup

*Constant*: `DOMAIN_DISPLAY_INFORMATION`



## ntapi::ntsam::DomainDisplayMachine

*Constant*: `DOMAIN_DISPLAY_INFORMATION`



## ntapi::ntsam::DomainDisplayOemGroup

*Constant*: `DOMAIN_DISPLAY_INFORMATION`



## ntapi::ntsam::DomainDisplayOemUser

*Constant*: `DOMAIN_DISPLAY_INFORMATION`



## ntapi::ntsam::DomainDisplayServer

*Constant*: `DOMAIN_DISPLAY_INFORMATION`



## ntapi::ntsam::DomainDisplayUser

*Constant*: `DOMAIN_DISPLAY_INFORMATION`



## ntapi::ntsam::DomainGeneralInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainGeneralInformation2

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainLocalizableAccountsBasic

*Constant*: `DOMAIN_LOCALIZABLE_ACCOUNTS_INFORMATION`



## ntapi::ntsam::DomainLockoutInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainLogoffInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainModifiedInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainModifiedInformation2

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainNameInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainOemInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainPasswordComplex

*Constant*: `DOMAIN_PASSWORD_CONSTRUCTION`



## ntapi::ntsam::DomainPasswordInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainPasswordSimple

*Constant*: `DOMAIN_PASSWORD_CONSTRUCTION`



## ntapi::ntsam::DomainReplicationInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainServerDisabled

*Constant*: `DOMAIN_SERVER_ENABLE_STATE`



## ntapi::ntsam::DomainServerEnabled

*Constant*: `DOMAIN_SERVER_ENABLE_STATE`



## ntapi::ntsam::DomainServerRoleBackup

*Constant*: `DOMAIN_SERVER_ROLE`



## ntapi::ntsam::DomainServerRoleInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainServerRolePrimary

*Constant*: `DOMAIN_SERVER_ROLE`



## ntapi::ntsam::DomainStateInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::DomainUasInformation

*Constant*: `DOMAIN_INFORMATION_CLASS`



## ntapi::ntsam::GROUP_ADD_MEMBER

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::GROUP_ADM_COMMENT_INFORMATION

*Struct*

**Fields:**
- `AdminComment: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GROUP_ADM_COMMENT_INFORMATION`



## ntapi::ntsam::GROUP_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::GROUP_ATTRIBUTE_INFORMATION

*Struct*

**Fields:**
- `Attributes: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GROUP_ATTRIBUTE_INFORMATION`



## ntapi::ntsam::GROUP_EXECUTE

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::GROUP_GENERAL_INFORMATION

*Struct*

**Fields:**
- `Name: winapi::shared::ntdef::UNICODE_STRING`
- `Attributes: winapi::shared::ntdef::ULONG`
- `MemberCount: winapi::shared::ntdef::ULONG`
- `AdminComment: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GROUP_GENERAL_INFORMATION`



## ntapi::ntsam::GROUP_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntsam::GROUP_LIST_MEMBERS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::GROUP_MEMBERSHIP

*Struct*

**Fields:**
- `RelativeId: winapi::shared::ntdef::ULONG`
- `Attributes: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GROUP_MEMBERSHIP`



## ntapi::ntsam::GROUP_NAME_INFORMATION

*Struct*

**Fields:**
- `Name: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GROUP_NAME_INFORMATION`



## ntapi::ntsam::GROUP_READ

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::GROUP_READ_INFORMATION

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::GROUP_REMOVE_MEMBER

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::GROUP_TYPE_ACCOUNT_GROUP

*Constant*: `u32`



## ntapi::ntsam::GROUP_TYPE_APP_BASIC_GROUP

*Constant*: `u32`



## ntapi::ntsam::GROUP_TYPE_APP_QUERY_GROUP

*Constant*: `u32`



## ntapi::ntsam::GROUP_TYPE_BUILTIN_LOCAL_GROUP

*Constant*: `u32`



## ntapi::ntsam::GROUP_TYPE_RESOURCE_BEHAVOIR

*Constant*: `u32`



## ntapi::ntsam::GROUP_TYPE_RESOURCE_GROUP

*Constant*: `u32`



## ntapi::ntsam::GROUP_TYPE_SECURITY_ENABLED

*Constant*: `u32`



## ntapi::ntsam::GROUP_TYPE_UNIVERSAL_GROUP

*Constant*: `u32`



## ntapi::ntsam::GROUP_WRITE

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::GROUP_WRITE_ACCOUNT

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::GroupAdminCommentInformation

*Constant*: `GROUP_INFORMATION_CLASS`



## ntapi::ntsam::GroupAttributeInformation

*Constant*: `GROUP_INFORMATION_CLASS`



## ntapi::ntsam::GroupGeneralInformation

*Constant*: `GROUP_INFORMATION_CLASS`



## ntapi::ntsam::GroupNameInformation

*Constant*: `GROUP_INFORMATION_CLASS`



## ntapi::ntsam::GroupReplicationInformation

*Constant*: `GROUP_INFORMATION_CLASS`



## ntapi::ntsam::PALIAS_ADM_COMMENT_INFORMATION

*Type Alias*: `*mut ALIAS_ADM_COMMENT_INFORMATION`



## ntapi::ntsam::PALIAS_EXTENDED_INFORMATION

*Type Alias*: `*mut ALIAS_EXTENDED_INFORMATION`



## ntapi::ntsam::PALIAS_GENERAL_INFORMATION

*Type Alias*: `*mut ALIAS_GENERAL_INFORMATION`



## ntapi::ntsam::PALIAS_NAME_INFORMATION

*Type Alias*: `*mut ALIAS_NAME_INFORMATION`



## ntapi::ntsam::PASSWORD_POLICY_VALIDATION_TYPE

*Type Alias*: `u32`



## ntapi::ntsam::PDOMAIN_DISPLAY_GROUP

*Type Alias*: `*mut DOMAIN_DISPLAY_GROUP`



## ntapi::ntsam::PDOMAIN_DISPLAY_INFORMATION

*Type Alias*: `*mut DOMAIN_DISPLAY_INFORMATION`



## ntapi::ntsam::PDOMAIN_DISPLAY_MACHINE

*Type Alias*: `*mut DOMAIN_DISPLAY_MACHINE`



## ntapi::ntsam::PDOMAIN_DISPLAY_OEM_GROUP

*Type Alias*: `*mut DOMAIN_DISPLAY_OEM_GROUP`



## ntapi::ntsam::PDOMAIN_DISPLAY_OEM_USER

*Type Alias*: `*mut DOMAIN_DISPLAY_OEM_USER`



## ntapi::ntsam::PDOMAIN_DISPLAY_USER

*Type Alias*: `*mut DOMAIN_DISPLAY_USER`



## ntapi::ntsam::PDOMAIN_GENERAL_INFORMATION

*Type Alias*: `*mut DOMAIN_GENERAL_INFORMATION`



## ntapi::ntsam::PDOMAIN_GENERAL_INFORMATION2

*Type Alias*: `*mut DOMAIN_GENERAL_INFORMATION2`



## ntapi::ntsam::PDOMAIN_LOCALIZABLE_ACCOUNTS_BASIC

*Type Alias*: `*mut DOMAIN_LOCALIZABLE_ACCOUNTS_BASIC`



## ntapi::ntsam::PDOMAIN_LOCALIZABLE_ACCOUNTS_INFORMATION

*Type Alias*: `*mut DOMAIN_LOCALIZABLE_ACCOUNTS_INFORMATION`



## ntapi::ntsam::PDOMAIN_LOCALIZABLE_ACCOUNTS_INFO_BUFFER

*Type Alias*: `*mut DOMAIN_LOCALIZABLE_ACCOUNTS_INFO_BUFFER`



## ntapi::ntsam::PDOMAIN_LOCALIZABLE_ACCOUNT_ENTRY

*Type Alias*: `*mut DOMAIN_LOCALIZABLE_ACCOUNT_ENTRY`



## ntapi::ntsam::PDOMAIN_LOCKOUT_INFORMATION

*Type Alias*: `*mut DOMAIN_LOCKOUT_INFORMATION`



## ntapi::ntsam::PDOMAIN_LOGOFF_INFORMATION

*Type Alias*: `*mut DOMAIN_LOGOFF_INFORMATION`



## ntapi::ntsam::PDOMAIN_MODIFIED_INFORMATION

*Type Alias*: `*mut DOMAIN_MODIFIED_INFORMATION`



## ntapi::ntsam::PDOMAIN_MODIFIED_INFORMATION2

*Type Alias*: `*mut DOMAIN_MODIFIED_INFORMATION2`



## ntapi::ntsam::PDOMAIN_NAME_INFORMATION

*Type Alias*: `*mut DOMAIN_NAME_INFORMATION`



## ntapi::ntsam::PDOMAIN_OEM_INFORMATION

*Type Alias*: `*mut DOMAIN_OEM_INFORMATION`



## ntapi::ntsam::PDOMAIN_REPLICATION_INFORMATION

*Type Alias*: `*mut DOMAIN_REPLICATION_INFORMATION`



## ntapi::ntsam::PDOMAIN_SERVER_ENABLE_STATE

*Type Alias*: `*mut DOMAIN_SERVER_ENABLE_STATE`



## ntapi::ntsam::PDOMAIN_SERVER_ROLE

*Type Alias*: `*mut DOMAIN_SERVER_ROLE`



## ntapi::ntsam::PDOMAIN_SERVER_ROLE_INFORMATION

*Type Alias*: `*mut DOMAIN_SERVER_ROLE_INFORMATION`



## ntapi::ntsam::PDOMAIN_STATE_INFORMATION

*Type Alias*: `*mut DOMAIN_STATE_INFORMATION`



## ntapi::ntsam::PGROUP_ADM_COMMENT_INFORMATION

*Type Alias*: `*mut GROUP_ADM_COMMENT_INFORMATION`



## ntapi::ntsam::PGROUP_ATTRIBUTE_INFORMATION

*Type Alias*: `*mut GROUP_ATTRIBUTE_INFORMATION`



## ntapi::ntsam::PGROUP_GENERAL_INFORMATION

*Type Alias*: `*mut GROUP_GENERAL_INFORMATION`



## ntapi::ntsam::PGROUP_MEMBERSHIP

*Type Alias*: `*mut GROUP_MEMBERSHIP`



## ntapi::ntsam::PGROUP_NAME_INFORMATION

*Type Alias*: `*mut GROUP_NAME_INFORMATION`



## ntapi::ntsam::PSAM_ACCOUNT_TYPE

*Type Alias*: `*mut SAM_ACCOUNT_TYPE`



## ntapi::ntsam::PSAM_ALIAS_MEMBER_ID

*Type Alias*: `*mut SAM_ALIAS_MEMBER_ID`



## ntapi::ntsam::PSAM_BYTE_ARRAY

*Type Alias*: `*mut SAM_BYTE_ARRAY`



## ntapi::ntsam::PSAM_BYTE_ARRAY_32K

*Type Alias*: `*mut SAM_BYTE_ARRAY_32K`



## ntapi::ntsam::PSAM_DELTA_DATA

*Type Alias*: `*mut SAM_DELTA_DATA`



## ntapi::ntsam::PSAM_DELTA_NOTIFICATION_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntsam::PSAM_ENUMERATE_HANDLE

*Type Alias*: `*mut winapi::shared::ntdef::ULONG`



## ntapi::ntsam::PSAM_GENERIC_OPERATION_INPUT

*Type Alias*: `*mut SAM_GENERIC_OPERATION_INPUT`



## ntapi::ntsam::PSAM_GENERIC_OPERATION_OUTPUT

*Type Alias*: `*mut SAM_GENERIC_OPERATION_OUTPUT`



## ntapi::ntsam::PSAM_GENERIC_OPERATION_TYPE

*Type Alias*: `*mut SAM_GENERIC_OPERATION_TYPE`



## ntapi::ntsam::PSAM_GROUP_MEMBER_ID

*Type Alias*: `*mut SAM_GROUP_MEMBER_ID`



## ntapi::ntsam::PSAM_HANDLE

*Type Alias*: `*mut winapi::shared::ntdef::PVOID`



## ntapi::ntsam::PSAM_OPERATION_OBJCHG_INPUT

*Type Alias*: `*mut SAM_OPERATION_OBJCHG_INPUT`



## ntapi::ntsam::PSAM_OPERATION_OBJCHG_OUTPUT

*Type Alias*: `*mut SAM_OPERATION_OBJCHG_OUTPUT`



## ntapi::ntsam::PSAM_RID_ENUMERATION

*Type Alias*: `*mut SAM_RID_ENUMERATION`



## ntapi::ntsam::PSAM_SHELL_OBJECT_PROPERTIES

*Type Alias*: `*mut SAM_BYTE_ARRAY_32K`



## ntapi::ntsam::PSAM_SID_ENUMERATION

*Type Alias*: `*mut SAM_SID_ENUMERATION`



## ntapi::ntsam::PSAM_USER_TILE

*Type Alias*: `*mut SAM_BYTE_ARRAY_32K`



## ntapi::ntsam::PSAM_VALIDATE_AUTHENTICATION_INPUT_ARG

*Type Alias*: `*mut SAM_VALIDATE_AUTHENTICATION_INPUT_ARG`



## ntapi::ntsam::PSAM_VALIDATE_INPUT_ARG

*Type Alias*: `*mut SAM_VALIDATE_INPUT_ARG`



## ntapi::ntsam::PSAM_VALIDATE_OUTPUT_ARG

*Type Alias*: `*mut SAM_VALIDATE_OUTPUT_ARG`



## ntapi::ntsam::PSAM_VALIDATE_PASSWORD_CHANGE_INPUT_ARG

*Type Alias*: `*mut SAM_VALIDATE_PASSWORD_CHANGE_INPUT_ARG`



## ntapi::ntsam::PSAM_VALIDATE_PASSWORD_HASH

*Type Alias*: `*mut SAM_VALIDATE_PASSWORD_HASH`



## ntapi::ntsam::PSAM_VALIDATE_PASSWORD_RESET_INPUT_ARG

*Type Alias*: `*mut SAM_VALIDATE_PASSWORD_RESET_INPUT_ARG`



## ntapi::ntsam::PSAM_VALIDATE_PERSISTED_FIELDS

*Type Alias*: `*mut SAM_VALIDATE_PERSISTED_FIELDS`



## ntapi::ntsam::PSAM_VALIDATE_STANDARD_OUTPUT_ARG

*Type Alias*: `*mut SAM_VALIDATE_STANDARD_OUTPUT_ARG`



## ntapi::ntsam::PSAM_VALIDATE_VALIDATION_STATUS

*Type Alias*: `*mut SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::PSECURITY_DB_DELTA_TYPE

*Type Alias*: `*mut SECURITY_DB_DELTA_TYPE`



## ntapi::ntsam::PSECURITY_DB_OBJECT_TYPE

*Type Alias*: `*mut SECURITY_DB_OBJECT_TYPE`



## ntapi::ntsam::PUSER_ACCOUNT_INFORMATION

*Type Alias*: `*mut USER_ACCOUNT_INFORMATION`



## ntapi::ntsam::PUSER_ACCOUNT_NAME_INFORMATION

*Type Alias*: `*mut USER_ACCOUNT_NAME_INFORMATION`



## ntapi::ntsam::PUSER_ADMIN_COMMENT_INFORMATION

*Type Alias*: `*mut USER_ADMIN_COMMENT_INFORMATION`



## ntapi::ntsam::PUSER_CONTROL_INFORMATION

*Type Alias*: `*mut USER_CONTROL_INFORMATION`



## ntapi::ntsam::PUSER_EXPIRES_INFORMATION

*Type Alias*: `*mut USER_EXPIRES_INFORMATION`



## ntapi::ntsam::PUSER_EXTENDED_INFORMATION

*Type Alias*: `*mut USER_EXTENDED_INFORMATION`



## ntapi::ntsam::PUSER_FULL_NAME_INFORMATION

*Type Alias*: `*mut USER_FULL_NAME_INFORMATION`



## ntapi::ntsam::PUSER_GENERAL_INFORMATION

*Type Alias*: `*mut USER_GENERAL_INFORMATION`



## ntapi::ntsam::PUSER_HOME_INFORMATION

*Type Alias*: `*mut USER_HOME_INFORMATION`



## ntapi::ntsam::PUSER_INFORMATION_CLASS

*Type Alias*: `*mut USER_INFORMATION_CLASS`



## ntapi::ntsam::PUSER_LOGON_HOURS_INFORMATION

*Type Alias*: `*mut USER_LOGON_HOURS_INFORMATION`



## ntapi::ntsam::PUSER_LOGON_INFORMATION

*Type Alias*: `*mut USER_LOGON_INFORMATION`



## ntapi::ntsam::PUSER_LOGON_UI_INFORMATION

*Type Alias*: `*mut USER_LOGON_UI_INFORMATION`



## ntapi::ntsam::PUSER_NAME_INFORMATION

*Type Alias*: `*mut USER_NAME_INFORMATION`



## ntapi::ntsam::PUSER_PARAMETERS_INFORMATION

*Type Alias*: `*mut USER_PARAMETERS_INFORMATION`



## ntapi::ntsam::PUSER_PREFERENCES_INFORMATION

*Type Alias*: `*mut USER_PREFERENCES_INFORMATION`



## ntapi::ntsam::PUSER_PRIMARY_GROUP_INFORMATION

*Type Alias*: `*mut USER_PRIMARY_GROUP_INFORMATION`



## ntapi::ntsam::PUSER_PROFILE_INFORMATION

*Type Alias*: `*mut USER_PROFILE_INFORMATION`



## ntapi::ntsam::PUSER_PWD_CHANGE_FAILURE_INFORMATION

*Type Alias*: `*mut USER_PWD_CHANGE_FAILURE_INFORMATION`



## ntapi::ntsam::PUSER_SCRIPT_INFORMATION

*Type Alias*: `*mut USER_SCRIPT_INFORMATION`



## ntapi::ntsam::PUSER_SET_PASSWORD_INFORMATION

*Type Alias*: `*mut USER_SET_PASSWORD_INFORMATION`



## ntapi::ntsam::PUSER_WORKSTATIONS_INFORMATION

*Type Alias*: `*mut USER_WORKSTATIONS_INFORMATION`



## ntapi::ntsam::SAM_ACCOUNT_TYPE

*Type Alias*: `u32`



## ntapi::ntsam::SAM_ALIAS_MEMBER_ID

*Struct*

**Fields:**
- `MemberSid: winapi::um::winnt::PSID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_ALIAS_MEMBER_ID`



## ntapi::ntsam::SAM_BYTE_ARRAY

*Struct*

**Fields:**
- `Size: winapi::shared::ntdef::ULONG`
- `Data: winapi::shared::ntdef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_BYTE_ARRAY`



## ntapi::ntsam::SAM_BYTE_ARRAY_32K

*Struct*

**Fields:**
- `Size: winapi::shared::ntdef::ULONG`
- `Data: winapi::shared::ntdef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_BYTE_ARRAY_32K`



## ntapi::ntsam::SAM_DELTA_DATA

*Union*

**Fields:**
- `GroupMemberId: SAM_GROUP_MEMBER_ID`
- `AliasMemberId: SAM_ALIAS_MEMBER_ID`
- `AccountControl: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_DELTA_DATA`



## ntapi::ntsam::SAM_DELTA_NOTIFY_ROUTINE

*Constant*: `crate::string::UTF8Const`



## ntapi::ntsam::SAM_ENUMERATE_HANDLE

*Type Alias*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::SAM_GENERIC_OPERATION_INPUT

*Union*

**Fields:**
- `ObjChangeIn: SAM_OPERATION_OBJCHG_INPUT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_GENERIC_OPERATION_INPUT`



## ntapi::ntsam::SAM_GENERIC_OPERATION_OUTPUT

*Union*

**Fields:**
- `ObjChangeOut: SAM_OPERATION_OBJCHG_OUTPUT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_GENERIC_OPERATION_OUTPUT`



## ntapi::ntsam::SAM_GENERIC_OPERATION_TYPE

*Type Alias*: `u32`



## ntapi::ntsam::SAM_GLOBAL_GROUP_ACCOUNT

*Constant*: `u32`



## ntapi::ntsam::SAM_GROUP_MEMBER_ID

*Struct*

**Fields:**
- `MemberRid: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_GROUP_MEMBER_ID`



## ntapi::ntsam::SAM_HANDLE

*Type Alias*: `winapi::shared::ntdef::PVOID`



## ntapi::ntsam::SAM_LOCAL_GROUP_ACCOUNT

*Constant*: `u32`



## ntapi::ntsam::SAM_MAXIMUM_LOOKUP_COUNT

*Constant*: `u32`



## ntapi::ntsam::SAM_MAXIMUM_LOOKUP_LENGTH

*Constant*: `u32`



## ntapi::ntsam::SAM_MAX_PASSWORD_LENGTH

*Constant*: `u32`



## ntapi::ntsam::SAM_OPERATION_OBJCHG_INPUT

*Struct*

**Fields:**
- `Register: winapi::shared::ntdef::BOOLEAN`
- `EventHandle: winapi::shared::basetsd::ULONG64`
- `ObjectType: SECURITY_DB_OBJECT_TYPE`
- `ProcessID: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_OPERATION_OBJCHG_INPUT`



## ntapi::ntsam::SAM_OPERATION_OBJCHG_OUTPUT

*Struct*

**Fields:**
- `Reserved: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_OPERATION_OBJCHG_OUTPUT`



## ntapi::ntsam::SAM_PASSWORD_ENCRYPTION_SALT_LEN

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_FAILED_BY_FILTER

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_FAILURE_REASON_MAX

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_FULLNAME_IN_PASSWORD

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_MACHINE_PASSWORD_NOT_DEFAULT

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_NOT_COMPLEX

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_NO_ERROR

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_PASSWORD_TOO_LONG

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_PASSWORD_TOO_SHORT

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_PWD_IN_HISTORY

*Constant*: `u32`



## ntapi::ntsam::SAM_PWD_CHANGE_USERNAME_IN_PASSWORD

*Constant*: `u32`



## ntapi::ntsam::SAM_RID_ENUMERATION

*Struct*

**Fields:**
- `RelativeId: winapi::shared::ntdef::ULONG`
- `Name: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_RID_ENUMERATION`



## ntapi::ntsam::SAM_SERVER_ALL_ACCESS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SERVER_CONNECT

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SERVER_CREATE_DOMAIN

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SERVER_ENUMERATE_DOMAINS

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SERVER_EXECUTE

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SERVER_INITIALIZE

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SERVER_LOOKUP_DOMAIN

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SERVER_READ

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SERVER_SHUTDOWN

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SERVER_WRITE

*Constant*: `winapi::um::winnt::ACCESS_MASK`



## ntapi::ntsam::SAM_SHELL_OBJECT_PROPERTIES

*Type Alias*: `SAM_BYTE_ARRAY_32K`



## ntapi::ntsam::SAM_SID_COMPATIBILITY_ALL

*Constant*: `u32`



## ntapi::ntsam::SAM_SID_COMPATIBILITY_LAX

*Constant*: `u32`



## ntapi::ntsam::SAM_SID_COMPATIBILITY_STRICT

*Constant*: `u32`



## ntapi::ntsam::SAM_SID_ENUMERATION

*Struct*

**Fields:**
- `Sid: winapi::um::winnt::PSID`
- `Name: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_SID_ENUMERATION`



## ntapi::ntsam::SAM_USER_ACCOUNT

*Constant*: `u32`



## ntapi::ntsam::SAM_USER_TILE

*Type Alias*: `SAM_BYTE_ARRAY_32K`



## ntapi::ntsam::SAM_VALIDATE_AUTHENTICATION_INPUT_ARG

*Struct*

**Fields:**
- `InputPersistedFields: SAM_VALIDATE_PERSISTED_FIELDS`
- `PasswordMatched: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_VALIDATE_AUTHENTICATION_INPUT_ARG`



## ntapi::ntsam::SAM_VALIDATE_BAD_PASSWORD_COUNT

*Constant*: `u32`



## ntapi::ntsam::SAM_VALIDATE_BAD_PASSWORD_TIME

*Constant*: `u32`



## ntapi::ntsam::SAM_VALIDATE_INPUT_ARG

*Union*

**Fields:**
- `ValidateAuthenticationInput: SAM_VALIDATE_AUTHENTICATION_INPUT_ARG`
- `ValidatePasswordChangeInput: SAM_VALIDATE_PASSWORD_CHANGE_INPUT_ARG`
- `ValidatePasswordResetInput: SAM_VALIDATE_PASSWORD_RESET_INPUT_ARG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_VALIDATE_INPUT_ARG`



## ntapi::ntsam::SAM_VALIDATE_LOCKOUT_TIME

*Constant*: `u32`



## ntapi::ntsam::SAM_VALIDATE_OUTPUT_ARG

*Union*

**Fields:**
- `ValidateAuthenticationOutput: SAM_VALIDATE_STANDARD_OUTPUT_ARG`
- `ValidatePasswordChangeOutput: SAM_VALIDATE_STANDARD_OUTPUT_ARG`
- `ValidatePasswordResetOutput: SAM_VALIDATE_STANDARD_OUTPUT_ARG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_VALIDATE_OUTPUT_ARG`



## ntapi::ntsam::SAM_VALIDATE_PASSWORD_CHANGE_INPUT_ARG

*Struct*

**Fields:**
- `InputPersistedFields: SAM_VALIDATE_PERSISTED_FIELDS`
- `ClearPassword: winapi::shared::ntdef::UNICODE_STRING`
- `UserAccountName: winapi::shared::ntdef::UNICODE_STRING`
- `HashedPassword: SAM_VALIDATE_PASSWORD_HASH`
- `PasswordMatch: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_VALIDATE_PASSWORD_CHANGE_INPUT_ARG`



## ntapi::ntsam::SAM_VALIDATE_PASSWORD_HASH

*Struct*

**Fields:**
- `Length: winapi::shared::ntdef::ULONG`
- `Hash: winapi::shared::ntdef::PUCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_VALIDATE_PASSWORD_HASH`



## ntapi::ntsam::SAM_VALIDATE_PASSWORD_HISTORY

*Constant*: `u32`



## ntapi::ntsam::SAM_VALIDATE_PASSWORD_HISTORY_LENGTH

*Constant*: `u32`



## ntapi::ntsam::SAM_VALIDATE_PASSWORD_LAST_SET

*Constant*: `u32`



## ntapi::ntsam::SAM_VALIDATE_PASSWORD_RESET_INPUT_ARG

*Struct*

**Fields:**
- `InputPersistedFields: SAM_VALIDATE_PERSISTED_FIELDS`
- `ClearPassword: winapi::shared::ntdef::UNICODE_STRING`
- `UserAccountName: winapi::shared::ntdef::UNICODE_STRING`
- `HashedPassword: SAM_VALIDATE_PASSWORD_HASH`
- `PasswordMustChangeAtNextLogon: winapi::shared::ntdef::BOOLEAN`
- `ClearLockout: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_VALIDATE_PASSWORD_RESET_INPUT_ARG`



## ntapi::ntsam::SAM_VALIDATE_PERSISTED_FIELDS

*Struct*

**Fields:**
- `PresentFields: winapi::shared::ntdef::ULONG`
- `PasswordLastSet: winapi::shared::ntdef::LARGE_INTEGER`
- `BadPasswordTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LockoutTime: winapi::shared::ntdef::LARGE_INTEGER`
- `BadPasswordCount: winapi::shared::ntdef::ULONG`
- `PasswordHistoryLength: winapi::shared::ntdef::ULONG`
- `PasswordHistory: PSAM_VALIDATE_PASSWORD_HASH`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_VALIDATE_PERSISTED_FIELDS`



## ntapi::ntsam::SAM_VALIDATE_STANDARD_OUTPUT_ARG

*Struct*

**Fields:**
- `ChangedPersistedFields: SAM_VALIDATE_PERSISTED_FIELDS`
- `ValidationStatus: SAM_VALIDATE_VALIDATION_STATUS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SAM_VALIDATE_STANDARD_OUTPUT_ARG`



## ntapi::ntsam::SAM_VALIDATE_VALIDATION_STATUS

*Type Alias*: `u32`



## ntapi::ntsam::SECURITY_DB_DELTA_TYPE

*Type Alias*: `u32`



## ntapi::ntsam::SECURITY_DB_OBJECT_TYPE

*Type Alias*: `u32`



## ntapi::ntsam::SamAddMemberToAlias

*Function*

```rust
fn SamAddMemberToAlias(AliasHandle: SAM_HANDLE, MemberId: PSID) -> NTSTATUS
```



## ntapi::ntsam::SamAddMemberToGroup

*Function*

```rust
fn SamAddMemberToGroup(GroupHandle: SAM_HANDLE, MemberId: ULONG, Attributes: ULONG) -> NTSTATUS
```



## ntapi::ntsam::SamAddMultipleMembersToAlias

*Function*

```rust
fn SamAddMultipleMembersToAlias(AliasHandle: SAM_HANDLE, MemberIds: *mut PSID, MemberCount: ULONG) -> NTSTATUS
```



## ntapi::ntsam::SamChangePasswordUser

*Function*

```rust
fn SamChangePasswordUser(UserHandle: SAM_HANDLE, OldPassword: PUNICODE_STRING, NewPassword: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntsam::SamChangePasswordUser2

*Function*

```rust
fn SamChangePasswordUser2(ServerName: PUNICODE_STRING, UserName: PUNICODE_STRING, OldPassword: PUNICODE_STRING, NewPassword: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntsam::SamChangePasswordUser3

*Function*

```rust
fn SamChangePasswordUser3(ServerName: PUNICODE_STRING, UserName: PUNICODE_STRING, OldPassword: PUNICODE_STRING, NewPassword: PUNICODE_STRING, EffectivePasswordPolicy: *mut PDOMAIN_PASSWORD_INFORMATION, PasswordChangeFailureInfo: *mut PUSER_PWD_CHANGE_FAILURE_INFORMATION) -> NTSTATUS
```



## ntapi::ntsam::SamCloseHandle

*Function*

```rust
fn SamCloseHandle(SamHandle: SAM_HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamConnect

*Function*

```rust
fn SamConnect(ServerName: PUNICODE_STRING, ServerHandle: PSAM_HANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntsam::SamCreateAliasInDomain

*Function*

```rust
fn SamCreateAliasInDomain(DomainHandle: SAM_HANDLE, AccountName: PUNICODE_STRING, DesiredAccess: ACCESS_MASK, AliasHandle: PSAM_HANDLE, RelativeId: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamCreateGroupInDomain

*Function*

```rust
fn SamCreateGroupInDomain(DomainHandle: SAM_HANDLE, AccountName: PUNICODE_STRING, DesiredAccess: ACCESS_MASK, GroupHandle: PSAM_HANDLE, RelativeId: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamCreateUser2InDomain

*Function*

```rust
fn SamCreateUser2InDomain(DomainHandle: SAM_HANDLE, AccountName: PUNICODE_STRING, AccountType: ULONG, DesiredAccess: ACCESS_MASK, UserHandle: PSAM_HANDLE, GrantedAccess: PULONG, RelativeId: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamCreateUserInDomain

*Function*

```rust
fn SamCreateUserInDomain(DomainHandle: SAM_HANDLE, AccountName: PUNICODE_STRING, DesiredAccess: ACCESS_MASK, UserHandle: PSAM_HANDLE, RelativeId: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamDeleteAlias

*Function*

```rust
fn SamDeleteAlias(AliasHandle: SAM_HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamDeleteGroup

*Function*

```rust
fn SamDeleteGroup(GroupHandle: SAM_HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamDeleteUser

*Function*

```rust
fn SamDeleteUser(UserHandle: SAM_HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamEnumerateAliasesInDomain

*Function*

```rust
fn SamEnumerateAliasesInDomain(DomainHandle: SAM_HANDLE, EnumerationContext: PSAM_ENUMERATE_HANDLE, Buffer: *mut PVOID, PreferedMaximumLength: ULONG, CountReturned: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamEnumerateDomainsInSamServer

*Function*

```rust
fn SamEnumerateDomainsInSamServer(ServerHandle: SAM_HANDLE, EnumerationContext: PSAM_ENUMERATE_HANDLE, Buffer: *mut PVOID, PreferedMaximumLength: ULONG, CountReturned: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamEnumerateGroupsInDomain

*Function*

```rust
fn SamEnumerateGroupsInDomain(DomainHandle: SAM_HANDLE, EnumerationContext: PSAM_ENUMERATE_HANDLE, Buffer: *mut PVOID, PreferedMaximumLength: ULONG, CountReturned: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamEnumerateUsersInDomain

*Function*

```rust
fn SamEnumerateUsersInDomain(DomainHandle: SAM_HANDLE, EnumerationContext: PSAM_ENUMERATE_HANDLE, UserAccountControl: ULONG, Buffer: *mut PVOID, PreferedMaximumLength: ULONG, CountReturned: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamFreeMemory

*Function*

```rust
fn SamFreeMemory(Buffer: PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamGetAliasMembership

*Function*

```rust
fn SamGetAliasMembership(DomainHandle: SAM_HANDLE, PassedCount: ULONG, Sids: *mut PSID, MembershipCount: PULONG, Aliases: *mut PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamGetCompatibilityMode

*Function*

```rust
fn SamGetCompatibilityMode(ObjectHandle: SAM_HANDLE, Mode: *mut ULONG) -> NTSTATUS
```



## ntapi::ntsam::SamGetDisplayEnumerationIndex

*Function*

```rust
fn SamGetDisplayEnumerationIndex(DomainHandle: SAM_HANDLE, DisplayInformation: DOMAIN_DISPLAY_INFORMATION, Prefix: PUNICODE_STRING, Index: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamGetGroupsForUser

*Function*

```rust
fn SamGetGroupsForUser(UserHandle: SAM_HANDLE, Groups: *mut PGROUP_MEMBERSHIP, MembershipCount: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamGetMembersInAlias

*Function*

```rust
fn SamGetMembersInAlias(AliasHandle: SAM_HANDLE, MemberIds: *mut *mut PSID, MemberCount: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamGetMembersInGroup

*Function*

```rust
fn SamGetMembersInGroup(GroupHandle: SAM_HANDLE, MemberIds: *mut PULONG, Attributes: *mut PULONG, MemberCount: PULONG) -> NTSTATUS
```



## ntapi::ntsam::SamLookupDomainInSamServer

*Function*

```rust
fn SamLookupDomainInSamServer(ServerHandle: SAM_HANDLE, Name: PUNICODE_STRING, DomainId: *mut PSID) -> NTSTATUS
```



## ntapi::ntsam::SamLookupIdsInDomain

*Function*

```rust
fn SamLookupIdsInDomain(DomainHandle: SAM_HANDLE, Count: ULONG, RelativeIds: PULONG, Names: *mut PUNICODE_STRING, Use: *mut PSID_NAME_USE) -> NTSTATUS
```



## ntapi::ntsam::SamLookupNamesInDomain

*Function*

```rust
fn SamLookupNamesInDomain(DomainHandle: SAM_HANDLE, Count: ULONG, Names: PUNICODE_STRING, RelativeIds: *mut PULONG, Use: *mut PSID_NAME_USE) -> NTSTATUS
```



## ntapi::ntsam::SamObjectAlias

*Constant*: `SAM_ACCOUNT_TYPE`



## ntapi::ntsam::SamObjectChangeNotificationOperation

*Constant*: `SAM_GENERIC_OPERATION_TYPE`



## ntapi::ntsam::SamObjectGroup

*Constant*: `SAM_ACCOUNT_TYPE`



## ntapi::ntsam::SamObjectUser

*Constant*: `SAM_ACCOUNT_TYPE`



## ntapi::ntsam::SamOpenAlias

*Function*

```rust
fn SamOpenAlias(DomainHandle: SAM_HANDLE, DesiredAccess: ACCESS_MASK, AliasId: ULONG, AliasHandle: PSAM_HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamOpenDomain

*Function*

```rust
fn SamOpenDomain(ServerHandle: SAM_HANDLE, DesiredAccess: ACCESS_MASK, DomainId: PSID, DomainHandle: PSAM_HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamOpenGroup

*Function*

```rust
fn SamOpenGroup(DomainHandle: SAM_HANDLE, DesiredAccess: ACCESS_MASK, GroupId: ULONG, GroupHandle: PSAM_HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamOpenUser

*Function*

```rust
fn SamOpenUser(DomainHandle: SAM_HANDLE, DesiredAccess: ACCESS_MASK, UserId: ULONG, UserHandle: PSAM_HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamPerformGenericOperation

*Function*

```rust
fn SamPerformGenericOperation(ServerName: PWSTR, OperationType: SAM_GENERIC_OPERATION_TYPE, OperationIn: PSAM_GENERIC_OPERATION_INPUT, OperationOut: *mut PSAM_GENERIC_OPERATION_OUTPUT) -> NTSTATUS
```



## ntapi::ntsam::SamQueryDisplayInformation

*Function*

```rust
fn SamQueryDisplayInformation(DomainHandle: SAM_HANDLE, DisplayInformation: DOMAIN_DISPLAY_INFORMATION, Index: ULONG, EntryCount: ULONG, PreferredMaximumLength: ULONG, TotalAvailable: PULONG, TotalReturned: PULONG, ReturnedEntryCount: PULONG, SortedBuffer: *mut PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamQueryInformationAlias

*Function*

```rust
fn SamQueryInformationAlias(AliasHandle: SAM_HANDLE, AliasInformationClass: ALIAS_INFORMATION_CLASS, Buffer: *mut PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamQueryInformationDomain

*Function*

```rust
fn SamQueryInformationDomain(DomainHandle: SAM_HANDLE, DomainInformationClass: DOMAIN_INFORMATION_CLASS, Buffer: *mut PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamQueryInformationGroup

*Function*

```rust
fn SamQueryInformationGroup(GroupHandle: SAM_HANDLE, GroupInformationClass: GROUP_INFORMATION_CLASS, Buffer: *mut PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamQueryInformationUser

*Function*

```rust
fn SamQueryInformationUser(UserHandle: SAM_HANDLE, UserInformationClass: USER_INFORMATION_CLASS, Buffer: *mut PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamQueryLocalizableAccountsInDomain

*Function*

```rust
fn SamQueryLocalizableAccountsInDomain(Domain: SAM_HANDLE, Flags: ULONG, LanguageId: ULONG, Class: DOMAIN_LOCALIZABLE_ACCOUNTS_INFORMATION, Buffer: *mut PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamQuerySecurityObject

*Function*

```rust
fn SamQuerySecurityObject(ObjectHandle: SAM_HANDLE, SecurityInformation: SECURITY_INFORMATION, SecurityDescriptor: *mut PSECURITY_DESCRIPTOR) -> NTSTATUS
```



## ntapi::ntsam::SamRegisterObjectChangeNotification

*Function*

```rust
fn SamRegisterObjectChangeNotification(ObjectType: SECURITY_DB_OBJECT_TYPE, NotificationEventHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamRemoveMemberFromAlias

*Function*

```rust
fn SamRemoveMemberFromAlias(AliasHandle: SAM_HANDLE, MemberId: PSID) -> NTSTATUS
```



## ntapi::ntsam::SamRemoveMemberFromForeignDomain

*Function*

```rust
fn SamRemoveMemberFromForeignDomain(DomainHandle: SAM_HANDLE, MemberId: PSID) -> NTSTATUS
```



## ntapi::ntsam::SamRemoveMemberFromGroup

*Function*

```rust
fn SamRemoveMemberFromGroup(GroupHandle: SAM_HANDLE, MemberId: ULONG) -> NTSTATUS
```



## ntapi::ntsam::SamRemoveMultipleMembersFromAlias

*Function*

```rust
fn SamRemoveMultipleMembersFromAlias(AliasHandle: SAM_HANDLE, MemberIds: *mut PSID, MemberCount: ULONG) -> NTSTATUS
```



## ntapi::ntsam::SamRidToSid

*Function*

```rust
fn SamRidToSid(ObjectHandle: SAM_HANDLE, Rid: ULONG, Sid: *mut PSID) -> NTSTATUS
```



## ntapi::ntsam::SamSetInformationAlias

*Function*

```rust
fn SamSetInformationAlias(AliasHandle: SAM_HANDLE, AliasInformationClass: ALIAS_INFORMATION_CLASS, Buffer: PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamSetInformationDomain

*Function*

```rust
fn SamSetInformationDomain(DomainHandle: SAM_HANDLE, DomainInformationClass: DOMAIN_INFORMATION_CLASS, DomainInformation: PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamSetInformationGroup

*Function*

```rust
fn SamSetInformationGroup(GroupHandle: SAM_HANDLE, GroupInformationClass: GROUP_INFORMATION_CLASS, Buffer: PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamSetInformationUser

*Function*

```rust
fn SamSetInformationUser(UserHandle: SAM_HANDLE, UserInformationClass: USER_INFORMATION_CLASS, Buffer: PVOID) -> NTSTATUS
```



## ntapi::ntsam::SamSetMemberAttributesOfGroup

*Function*

```rust
fn SamSetMemberAttributesOfGroup(GroupHandle: SAM_HANDLE, MemberId: ULONG, Attributes: ULONG) -> NTSTATUS
```



## ntapi::ntsam::SamSetSecurityObject

*Function*

```rust
fn SamSetSecurityObject(ObjectHandle: SAM_HANDLE, SecurityInformation: SECURITY_INFORMATION, SecurityDescriptor: PSECURITY_DESCRIPTOR) -> NTSTATUS
```



## ntapi::ntsam::SamShutdownSamServer

*Function*

```rust
fn SamShutdownSamServer(ServerHandle: SAM_HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamUnregisterObjectChangeNotification

*Function*

```rust
fn SamUnregisterObjectChangeNotification(ObjectType: SECURITY_DB_OBJECT_TYPE, NotificationEventHandle: HANDLE) -> NTSTATUS
```



## ntapi::ntsam::SamValidateAccountLockedOut

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidateAuthentication

*Constant*: `PASSWORD_POLICY_VALIDATION_TYPE`



## ntapi::ntsam::SamValidatePassword

*Function*

```rust
fn SamValidatePassword(ServerName: PUNICODE_STRING, ValidationType: PASSWORD_POLICY_VALIDATION_TYPE, InputArg: PSAM_VALIDATE_INPUT_ARG, OutputArg: *mut PSAM_VALIDATE_OUTPUT_ARG) -> NTSTATUS
```



## ntapi::ntsam::SamValidatePasswordChange

*Constant*: `PASSWORD_POLICY_VALIDATION_TYPE`



## ntapi::ntsam::SamValidatePasswordExpired

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidatePasswordFilterError

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidatePasswordIncorrect

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidatePasswordIsInHistory

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidatePasswordMustChange

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidatePasswordNotComplexEnough

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidatePasswordReset

*Constant*: `PASSWORD_POLICY_VALIDATION_TYPE`



## ntapi::ntsam::SamValidatePasswordTooLong

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidatePasswordTooRecent

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidatePasswordTooShort

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SamValidateSuccess

*Constant*: `SAM_VALIDATE_VALIDATION_STATUS`



## ntapi::ntsam::SecurityDbChange

*Constant*: `SECURITY_DB_DELTA_TYPE`



## ntapi::ntsam::SecurityDbChangeMemberAdd

*Constant*: `SECURITY_DB_DELTA_TYPE`



## ntapi::ntsam::SecurityDbChangeMemberDel

*Constant*: `SECURITY_DB_DELTA_TYPE`



## ntapi::ntsam::SecurityDbChangeMemberSet

*Constant*: `SECURITY_DB_DELTA_TYPE`



## ntapi::ntsam::SecurityDbChangePassword

*Constant*: `SECURITY_DB_DELTA_TYPE`



## ntapi::ntsam::SecurityDbDelete

*Constant*: `SECURITY_DB_DELTA_TYPE`



## ntapi::ntsam::SecurityDbNew

*Constant*: `SECURITY_DB_DELTA_TYPE`



## ntapi::ntsam::SecurityDbObjectLsaAccount

*Constant*: `SECURITY_DB_OBJECT_TYPE`



## ntapi::ntsam::SecurityDbObjectLsaPolicy

*Constant*: `SECURITY_DB_OBJECT_TYPE`



## ntapi::ntsam::SecurityDbObjectLsaSecret

*Constant*: `SECURITY_DB_OBJECT_TYPE`



## ntapi::ntsam::SecurityDbObjectLsaTDomain

*Constant*: `SECURITY_DB_OBJECT_TYPE`



## ntapi::ntsam::SecurityDbObjectSamAlias

*Constant*: `SECURITY_DB_OBJECT_TYPE`



## ntapi::ntsam::SecurityDbObjectSamDomain

*Constant*: `SECURITY_DB_OBJECT_TYPE`



## ntapi::ntsam::SecurityDbObjectSamGroup

*Constant*: `SECURITY_DB_OBJECT_TYPE`



## ntapi::ntsam::SecurityDbObjectSamUser

*Constant*: `SECURITY_DB_OBJECT_TYPE`



## ntapi::ntsam::SecurityDbRename

*Constant*: `SECURITY_DB_DELTA_TYPE`



## ntapi::ntsam::USER_ACCOUNT_INFORMATION

*Struct*

**Fields:**
- `UserName: winapi::shared::ntdef::UNICODE_STRING`
- `FullName: winapi::shared::ntdef::UNICODE_STRING`
- `UserId: winapi::shared::ntdef::ULONG`
- `PrimaryGroupId: winapi::shared::ntdef::ULONG`
- `HomeDirectory: winapi::shared::ntdef::UNICODE_STRING`
- `HomeDirectoryDrive: winapi::shared::ntdef::UNICODE_STRING`
- `ScriptPath: winapi::shared::ntdef::UNICODE_STRING`
- `ProfilePath: winapi::shared::ntdef::UNICODE_STRING`
- `AdminComment: winapi::shared::ntdef::UNICODE_STRING`
- `WorkStations: winapi::shared::ntdef::UNICODE_STRING`
- `LastLogon: winapi::shared::ntdef::LARGE_INTEGER`
- `LastLogoff: winapi::shared::ntdef::LARGE_INTEGER`
- `LogonHours: winapi::um::subauth::LOGON_HOURS`
- `BadPasswordCount: winapi::shared::ntdef::USHORT`
- `LogonCount: winapi::shared::ntdef::USHORT`
- `PasswordLastSet: winapi::shared::ntdef::LARGE_INTEGER`
- `AccountExpires: winapi::shared::ntdef::LARGE_INTEGER`
- `UserAccountControl: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_ACCOUNT_INFORMATION`



## ntapi::ntsam::USER_ACCOUNT_NAME_INFORMATION

*Struct*

**Fields:**
- `UserName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_ACCOUNT_NAME_INFORMATION`



## ntapi::ntsam::USER_ADMIN_COMMENT_INFORMATION

*Struct*

**Fields:**
- `AdminComment: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_ADMIN_COMMENT_INFORMATION`



## ntapi::ntsam::USER_ALL_ACCESS

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_ALL_ACCOUNTEXPIRES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_ADMINCOMMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_BADPASSWORDCOUNT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_CODEPAGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_COUNTRYCODE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_FULLNAME

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_HOMEDIRECTORY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_HOMEDIRECTORYDRIVE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_LASTLOGOFF

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_LASTLOGON

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_LMPASSWORDPRESENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_LOGONCOUNT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_LOGONHOURS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_NTPASSWORDPRESENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_OWFPASSWORD

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_PARAMETERS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_PASSWORDCANCHANGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_PASSWORDEXPIRED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_PASSWORDLASTSET

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_PASSWORDMUSTCHANGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_PRIMARYGROUPID

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_PRIVATEDATA

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_PROFILEPATH

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_READ_ACCOUNT_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_READ_CANT_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_READ_GENERAL_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_READ_LOGON_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_READ_PREFERENCES_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_READ_TRUSTED_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_SCRIPTPATH

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_SECURITYDESCRIPTOR

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_UNDEFINED_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_USERACCOUNTCONTROL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_USERCOMMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_USERID

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_USERNAME

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_WORKSTATIONS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_WRITE_ACCOUNT_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_WRITE_CANT_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_WRITE_FORCE_PASSWORD_CHANGE_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_WRITE_PREFERENCES_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_ALL_WRITE_TRUSTED_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_CHANGE_PASSWORD

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_CONTROL_INFORMATION

*Struct*

**Fields:**
- `UserAccountControl: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_CONTROL_INFORMATION`



## ntapi::ntsam::USER_EXECUTE

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_EXPIRES_INFORMATION

*Struct*

**Fields:**
- `AccountExpires: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_EXPIRES_INFORMATION`



## ntapi::ntsam::USER_EXTENDED_FIELD_DONT_SHOW_IN_LOGON_UI

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_EXTENDED_FIELD_PASSWORD_HINT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_EXTENDED_FIELD_SHELL_ADMIN_OBJECT_PROPERTIES

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_EXTENDED_FIELD_USER_TILE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntsam::USER_EXTENDED_INFORMATION

*Struct*

**Fields:**
- `ExtendedWhichFields: winapi::shared::ntdef::ULONG`
- `UserTile: SAM_USER_TILE`
- `PasswordHint: winapi::shared::ntdef::UNICODE_STRING`
- `DontShowInLogonUI: winapi::shared::ntdef::BOOLEAN`
- `ShellAdminObjectProperties: SAM_SHELL_OBJECT_PROPERTIES`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_EXTENDED_INFORMATION`



## ntapi::ntsam::USER_FORCE_PASSWORD_CHANGE

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_FULL_NAME_INFORMATION

*Struct*

**Fields:**
- `FullName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_FULL_NAME_INFORMATION`



## ntapi::ntsam::USER_GENERAL_INFORMATION

*Struct*

**Fields:**
- `UserName: winapi::shared::ntdef::UNICODE_STRING`
- `FullName: winapi::shared::ntdef::UNICODE_STRING`
- `PrimaryGroupId: winapi::shared::ntdef::ULONG`
- `AdminComment: winapi::shared::ntdef::UNICODE_STRING`
- `UserComment: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_GENERAL_INFORMATION`



## ntapi::ntsam::USER_HOME_INFORMATION

*Struct*

**Fields:**
- `HomeDirectory: winapi::shared::ntdef::UNICODE_STRING`
- `HomeDirectoryDrive: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_HOME_INFORMATION`



## ntapi::ntsam::USER_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntsam::USER_LIST_GROUPS

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_LOGON_HOURS_INFORMATION

*Struct*

**Fields:**
- `LogonHours: winapi::um::subauth::LOGON_HOURS`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_LOGON_HOURS_INFORMATION`



## ntapi::ntsam::USER_LOGON_INFORMATION

*Struct*

**Fields:**
- `UserName: winapi::shared::ntdef::UNICODE_STRING`
- `FullName: winapi::shared::ntdef::UNICODE_STRING`
- `UserId: winapi::shared::ntdef::ULONG`
- `PrimaryGroupId: winapi::shared::ntdef::ULONG`
- `HomeDirectory: winapi::shared::ntdef::UNICODE_STRING`
- `HomeDirectoryDrive: winapi::shared::ntdef::UNICODE_STRING`
- `ScriptPath: winapi::shared::ntdef::UNICODE_STRING`
- `ProfilePath: winapi::shared::ntdef::UNICODE_STRING`
- `WorkStations: winapi::shared::ntdef::UNICODE_STRING`
- `LastLogon: winapi::shared::ntdef::LARGE_INTEGER`
- `LastLogoff: winapi::shared::ntdef::LARGE_INTEGER`
- `PasswordLastSet: winapi::shared::ntdef::LARGE_INTEGER`
- `PasswordCanChange: winapi::shared::ntdef::LARGE_INTEGER`
- `PasswordMustChange: winapi::shared::ntdef::LARGE_INTEGER`
- `LogonHours: winapi::um::subauth::LOGON_HOURS`
- `BadPasswordCount: winapi::shared::ntdef::USHORT`
- `LogonCount: winapi::shared::ntdef::USHORT`
- `UserAccountControl: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_LOGON_INFORMATION`



## ntapi::ntsam::USER_LOGON_UI_INFORMATION

*Struct*

**Fields:**
- `PasswordIsBlank: winapi::shared::ntdef::BOOLEAN`
- `AccountIsDisabled: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_LOGON_UI_INFORMATION`



## ntapi::ntsam::USER_NAME_INFORMATION

*Struct*

**Fields:**
- `UserName: winapi::shared::ntdef::UNICODE_STRING`
- `FullName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_NAME_INFORMATION`



## ntapi::ntsam::USER_PARAMETERS_INFORMATION

*Struct*

**Fields:**
- `Parameters: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_PARAMETERS_INFORMATION`



## ntapi::ntsam::USER_PREFERENCES_INFORMATION

*Struct*

**Fields:**
- `UserComment: winapi::shared::ntdef::UNICODE_STRING`
- `Reserved1: winapi::shared::ntdef::UNICODE_STRING`
- `CountryCode: winapi::shared::ntdef::USHORT`
- `CodePage: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_PREFERENCES_INFORMATION`



## ntapi::ntsam::USER_PRIMARY_GROUP_INFORMATION

*Struct*

**Fields:**
- `PrimaryGroupId: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_PRIMARY_GROUP_INFORMATION`



## ntapi::ntsam::USER_PROFILE_INFORMATION

*Struct*

**Fields:**
- `ProfilePath: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_PROFILE_INFORMATION`



## ntapi::ntsam::USER_PWD_CHANGE_FAILURE_INFORMATION

*Struct*

**Fields:**
- `ExtendedFailureReason: winapi::shared::ntdef::ULONG`
- `FilterModuleName: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_PWD_CHANGE_FAILURE_INFORMATION`



## ntapi::ntsam::USER_READ

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_READ_ACCOUNT

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_READ_GENERAL

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_READ_GROUP_INFORMATION

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_READ_LOGON

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_READ_PREFERENCES

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_SCRIPT_INFORMATION

*Struct*

**Fields:**
- `ScriptPath: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_SCRIPT_INFORMATION`



## ntapi::ntsam::USER_SET_PASSWORD_INFORMATION

*Struct*

**Fields:**
- `Password: winapi::shared::ntdef::UNICODE_STRING`
- `PasswordExpired: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_SET_PASSWORD_INFORMATION`



## ntapi::ntsam::USER_WORKSTATIONS_INFORMATION

*Struct*

**Fields:**
- `WorkStations: winapi::shared::ntdef::UNICODE_STRING`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> USER_WORKSTATIONS_INFORMATION`



## ntapi::ntsam::USER_WRITE

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_WRITE_ACCOUNT

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_WRITE_GROUP_INFORMATION

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::USER_WRITE_PREFERENCES

*Constant*: `winapi::shared::minwindef::DWORD`



## ntapi::ntsam::UserAccountInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserAccountNameInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserAdminCommentInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserAllInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserControlInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserExpiresInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserExtendedInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserFullNameInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserGeneralInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserHomeInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserInternal1Information

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserInternal2Information

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserInternal3Information

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserInternal4Information

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserInternal4InformationNew

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserInternal5Information

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserInternal5InformationNew

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserInternal6Information

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserLogonHoursInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserLogonInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserLogonUIInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserNameInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserParametersInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserPreferencesInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserPrimaryGroupInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserProfileInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserScriptInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserSetPasswordInformation

*Constant*: `USER_INFORMATION_CLASS`



## ntapi::ntsam::UserWorkStationsInformation

*Constant*: `USER_INFORMATION_CLASS`



