**winapi > shared > ntdef**

# Module: shared::ntdef

## Contents

**Structs**

- [`CSTRING`](#cstring)
- [`FLOAT128`](#float128)
- [`GROUP_AFFINITY`](#group_affinity)
- [`LARGE_INTEGER`](#large_integer)
- [`LARGE_INTEGER_s`](#large_integer_s)
- [`LARGE_INTEGER_u`](#large_integer_u)
- [`LIST_ENTRY`](#list_entry)
- [`LIST_ENTRY32`](#list_entry32)
- [`LIST_ENTRY64`](#list_entry64)
- [`LUID`](#luid)
- [`OBJECTID`](#objectid)
- [`OBJECT_ATTRIBUTES`](#object_attributes)
- [`OBJECT_ATTRIBUTES32`](#object_attributes32)
- [`OBJECT_ATTRIBUTES64`](#object_attributes64)
- [`PROCESSOR_NUMBER`](#processor_number)
- [`QUAD`](#quad)
- [`RTL_BALANCED_NODE`](#rtl_balanced_node)
- [`RTL_BALANCED_NODE_s`](#rtl_balanced_node_s)
- [`RTL_BALANCED_NODE_u`](#rtl_balanced_node_u)
- [`SINGLE_LIST_ENTRY`](#single_list_entry)
- [`SINGLE_LIST_ENTRY32`](#single_list_entry32)
- [`STRING`](#string)
- [`STRING32`](#string32)
- [`STRING64`](#string64)
- [`ULARGE_INTEGER`](#ularge_integer)
- [`ULARGE_INTEGER_s`](#ularge_integer_s)
- [`ULARGE_INTEGER_u`](#ularge_integer_u)
- [`UNICODE_STRING`](#unicode_string)
- [`WNF_STATE_NAME`](#wnf_state_name)

**Functions**

- [`InitializeObjectAttributes`](#initializeobjectattributes)
- [`LANGIDFROMLCID`](#langidfromlcid)
- [`ListEntry32To64`](#listentry32to64)
- [`ListEntry64To32`](#listentry64to32)
- [`MAKELANGID`](#makelangid)
- [`MAKELCID`](#makelcid)
- [`MAKESORTLCID`](#makesortlcid)
- [`NT_ERROR`](#nt_error)
- [`NT_INFORMATION`](#nt_information)
- [`NT_SUCCESS`](#nt_success)
- [`NT_WARNING`](#nt_warning)
- [`PRIMARYLANGID`](#primarylangid)
- [`RTL_BALANCED_NODE_GET_PARENT_POINTER`](#rtl_balanced_node_get_parent_pointer)
- [`SORTIDFROMLCID`](#sortidfromlcid)
- [`SORTVERSIONFROMLCID`](#sortversionfromlcid)
- [`SUBLANGID`](#sublangid)

**Constants**

- [`ALL_PROCESSOR_GROUPS`](#all_processor_groups)
- [`ANSI_NULL`](#ansi_null)
- [`APPLICATION_ERROR_MASK`](#application_error_mask)
- [`BackOffice`](#backoffice)
- [`Blade`](#blade)
- [`CommunicationServer`](#communicationserver)
- [`ComputeServer`](#computeserver)
- [`DEFAULT_COMPARTMENT_ID`](#default_compartment_id)
- [`DataCenter`](#datacenter)
- [`ERROR_SEVERITY_ERROR`](#error_severity_error)
- [`ERROR_SEVERITY_INFORMATIONAL`](#error_severity_informational)
- [`ERROR_SEVERITY_SUCCESS`](#error_severity_success)
- [`ERROR_SEVERITY_WARNING`](#error_severity_warning)
- [`EmbeddedNT`](#embeddednt)
- [`EmbeddedRestricted`](#embeddedrestricted)
- [`Enterprise`](#enterprise)
- [`FALSE`](#false)
- [`LANG_AFRIKAANS`](#lang_afrikaans)
- [`LANG_ALBANIAN`](#lang_albanian)
- [`LANG_ALSATIAN`](#lang_alsatian)
- [`LANG_AMHARIC`](#lang_amharic)
- [`LANG_ARABIC`](#lang_arabic)
- [`LANG_ARMENIAN`](#lang_armenian)
- [`LANG_ASSAMESE`](#lang_assamese)
- [`LANG_AZERBAIJANI`](#lang_azerbaijani)
- [`LANG_AZERI`](#lang_azeri)
- [`LANG_BANGLA`](#lang_bangla)
- [`LANG_BASHKIR`](#lang_bashkir)
- [`LANG_BASQUE`](#lang_basque)
- [`LANG_BELARUSIAN`](#lang_belarusian)
- [`LANG_BENGALI`](#lang_bengali)
- [`LANG_BOSNIAN`](#lang_bosnian)
- [`LANG_BOSNIAN_NEUTRAL`](#lang_bosnian_neutral)
- [`LANG_BRETON`](#lang_breton)
- [`LANG_BULGARIAN`](#lang_bulgarian)
- [`LANG_CATALAN`](#lang_catalan)
- [`LANG_CENTRAL_KURDISH`](#lang_central_kurdish)
- [`LANG_CHEROKEE`](#lang_cherokee)
- [`LANG_CHINESE`](#lang_chinese)
- [`LANG_CHINESE_SIMPLIFIED`](#lang_chinese_simplified)
- [`LANG_CHINESE_TRADITIONAL`](#lang_chinese_traditional)
- [`LANG_CORSICAN`](#lang_corsican)
- [`LANG_CROATIAN`](#lang_croatian)
- [`LANG_CZECH`](#lang_czech)
- [`LANG_DANISH`](#lang_danish)
- [`LANG_DARI`](#lang_dari)
- [`LANG_DIVEHI`](#lang_divehi)
- [`LANG_DUTCH`](#lang_dutch)
- [`LANG_ENGLISH`](#lang_english)
- [`LANG_ESTONIAN`](#lang_estonian)
- [`LANG_FAEROESE`](#lang_faeroese)
- [`LANG_FARSI`](#lang_farsi)
- [`LANG_FILIPINO`](#lang_filipino)
- [`LANG_FINNISH`](#lang_finnish)
- [`LANG_FRENCH`](#lang_french)
- [`LANG_FRISIAN`](#lang_frisian)
- [`LANG_FULAH`](#lang_fulah)
- [`LANG_GALICIAN`](#lang_galician)
- [`LANG_GEORGIAN`](#lang_georgian)
- [`LANG_GERMAN`](#lang_german)
- [`LANG_GREEK`](#lang_greek)
- [`LANG_GREENLANDIC`](#lang_greenlandic)
- [`LANG_GUJARATI`](#lang_gujarati)
- [`LANG_HAUSA`](#lang_hausa)
- [`LANG_HAWAIIAN`](#lang_hawaiian)
- [`LANG_HEBREW`](#lang_hebrew)
- [`LANG_HINDI`](#lang_hindi)
- [`LANG_HUNGARIAN`](#lang_hungarian)
- [`LANG_ICELANDIC`](#lang_icelandic)
- [`LANG_IGBO`](#lang_igbo)
- [`LANG_INDONESIAN`](#lang_indonesian)
- [`LANG_INUKTITUT`](#lang_inuktitut)
- [`LANG_INVARIANT`](#lang_invariant)
- [`LANG_IRISH`](#lang_irish)
- [`LANG_ITALIAN`](#lang_italian)
- [`LANG_JAPANESE`](#lang_japanese)
- [`LANG_KANNADA`](#lang_kannada)
- [`LANG_KASHMIRI`](#lang_kashmiri)
- [`LANG_KAZAK`](#lang_kazak)
- [`LANG_KHMER`](#lang_khmer)
- [`LANG_KICHE`](#lang_kiche)
- [`LANG_KINYARWANDA`](#lang_kinyarwanda)
- [`LANG_KONKANI`](#lang_konkani)
- [`LANG_KOREAN`](#lang_korean)
- [`LANG_KYRGYZ`](#lang_kyrgyz)
- [`LANG_LAO`](#lang_lao)
- [`LANG_LATVIAN`](#lang_latvian)
- [`LANG_LITHUANIAN`](#lang_lithuanian)
- [`LANG_LOWER_SORBIAN`](#lang_lower_sorbian)
- [`LANG_LUXEMBOURGISH`](#lang_luxembourgish)
- [`LANG_MACEDONIAN`](#lang_macedonian)
- [`LANG_MALAY`](#lang_malay)
- [`LANG_MALAYALAM`](#lang_malayalam)
- [`LANG_MALTESE`](#lang_maltese)
- [`LANG_MANIPURI`](#lang_manipuri)
- [`LANG_MAORI`](#lang_maori)
- [`LANG_MAPUDUNGUN`](#lang_mapudungun)
- [`LANG_MARATHI`](#lang_marathi)
- [`LANG_MOHAWK`](#lang_mohawk)
- [`LANG_MONGOLIAN`](#lang_mongolian)
- [`LANG_NEPALI`](#lang_nepali)
- [`LANG_NEUTRAL`](#lang_neutral)
- [`LANG_NORWEGIAN`](#lang_norwegian)
- [`LANG_OCCITAN`](#lang_occitan)
- [`LANG_ODIA`](#lang_odia)
- [`LANG_ORIYA`](#lang_oriya)
- [`LANG_PASHTO`](#lang_pashto)
- [`LANG_PERSIAN`](#lang_persian)
- [`LANG_POLISH`](#lang_polish)
- [`LANG_PORTUGUESE`](#lang_portuguese)
- [`LANG_PULAR`](#lang_pular)
- [`LANG_PUNJABI`](#lang_punjabi)
- [`LANG_QUECHUA`](#lang_quechua)
- [`LANG_ROMANIAN`](#lang_romanian)
- [`LANG_ROMANSH`](#lang_romansh)
- [`LANG_RUSSIAN`](#lang_russian)
- [`LANG_SAKHA`](#lang_sakha)
- [`LANG_SAMI`](#lang_sami)
- [`LANG_SANSKRIT`](#lang_sanskrit)
- [`LANG_SCOTTISH_GAELIC`](#lang_scottish_gaelic)
- [`LANG_SERBIAN`](#lang_serbian)
- [`LANG_SERBIAN_NEUTRAL`](#lang_serbian_neutral)
- [`LANG_SINDHI`](#lang_sindhi)
- [`LANG_SINHALESE`](#lang_sinhalese)
- [`LANG_SLOVAK`](#lang_slovak)
- [`LANG_SLOVENIAN`](#lang_slovenian)
- [`LANG_SOTHO`](#lang_sotho)
- [`LANG_SPANISH`](#lang_spanish)
- [`LANG_SWAHILI`](#lang_swahili)
- [`LANG_SWEDISH`](#lang_swedish)
- [`LANG_SYRIAC`](#lang_syriac)
- [`LANG_SYSTEM_DEFAULT`](#lang_system_default)
- [`LANG_TAJIK`](#lang_tajik)
- [`LANG_TAMAZIGHT`](#lang_tamazight)
- [`LANG_TAMIL`](#lang_tamil)
- [`LANG_TATAR`](#lang_tatar)
- [`LANG_TELUGU`](#lang_telugu)
- [`LANG_THAI`](#lang_thai)
- [`LANG_TIBETAN`](#lang_tibetan)
- [`LANG_TIGRIGNA`](#lang_tigrigna)
- [`LANG_TIGRINYA`](#lang_tigrinya)
- [`LANG_TSWANA`](#lang_tswana)
- [`LANG_TURKISH`](#lang_turkish)
- [`LANG_TURKMEN`](#lang_turkmen)
- [`LANG_UIGHUR`](#lang_uighur)
- [`LANG_UKRAINIAN`](#lang_ukrainian)
- [`LANG_UPPER_SORBIAN`](#lang_upper_sorbian)
- [`LANG_URDU`](#lang_urdu)
- [`LANG_USER_DEFAULT`](#lang_user_default)
- [`LANG_UZBEK`](#lang_uzbek)
- [`LANG_VALENCIAN`](#lang_valencian)
- [`LANG_VIETNAMESE`](#lang_vietnamese)
- [`LANG_WELSH`](#lang_welsh)
- [`LANG_WOLOF`](#lang_wolof)
- [`LANG_XHOSA`](#lang_xhosa)
- [`LANG_YAKUT`](#lang_yakut)
- [`LANG_YI`](#lang_yi)
- [`LANG_YORUBA`](#lang_yoruba)
- [`LANG_ZULU`](#lang_zulu)
- [`LOCALE_CUSTOM_DEFAULT`](#locale_custom_default)
- [`LOCALE_CUSTOM_UI_DEFAULT`](#locale_custom_ui_default)
- [`LOCALE_CUSTOM_UNSPECIFIED`](#locale_custom_unspecified)
- [`LOCALE_INVARIANT`](#locale_invariant)
- [`LOCALE_NAME_MAX_LENGTH`](#locale_name_max_length)
- [`LOCALE_NEUTRAL`](#locale_neutral)
- [`LOCALE_SYSTEM_DEFAULT`](#locale_system_default)
- [`LOCALE_TRANSIENT_KEYBOARD1`](#locale_transient_keyboard1)
- [`LOCALE_TRANSIENT_KEYBOARD2`](#locale_transient_keyboard2)
- [`LOCALE_TRANSIENT_KEYBOARD3`](#locale_transient_keyboard3)
- [`LOCALE_TRANSIENT_KEYBOARD4`](#locale_transient_keyboard4)
- [`LOCALE_UNASSIGNED_LCID`](#locale_unassigned_lcid)
- [`LOCALE_USER_DEFAULT`](#locale_user_default)
- [`MAXCHAR`](#maxchar)
- [`MAXIMUM_PROCESSORS`](#maximum_processors)
- [`MAXIMUM_PROC_PER_GROUP`](#maximum_proc_per_group)
- [`MAXLONG`](#maxlong)
- [`MAXLONGLONG`](#maxlonglong)
- [`MAXSHORT`](#maxshort)
- [`MAXUCHAR`](#maxuchar)
- [`MAXULONG`](#maxulong)
- [`MAXUSHORT`](#maxushort)
- [`MAX_NATURAL_ALIGNMENT`](#max_natural_alignment)
- [`MAX_UCSCHAR`](#max_ucschar)
- [`MEMORY_ALLOCATION_ALIGNMENT`](#memory_allocation_alignment)
- [`MINCHAR`](#minchar)
- [`MINLONG`](#minlong)
- [`MINSHORT`](#minshort)
- [`MIN_UCSCHAR`](#min_ucschar)
- [`MaxSuiteType`](#maxsuitetype)
- [`NLS_VALID_LOCALE_MASK`](#nls_valid_locale_mask)
- [`NULL`](#null)
- [`NULL64`](#null64)
- [`NotificationEvent`](#notificationevent)
- [`NotificationTimer`](#notificationtimer)
- [`NtProductLanManNt`](#ntproductlanmannt)
- [`NtProductServer`](#ntproductserver)
- [`NtProductWinNt`](#ntproductwinnt)
- [`OBJ_CASE_INSENSITIVE`](#obj_case_insensitive)
- [`OBJ_DONT_REPARSE`](#obj_dont_reparse)
- [`OBJ_EXCLUSIVE`](#obj_exclusive)
- [`OBJ_FORCE_ACCESS_CHECK`](#obj_force_access_check)
- [`OBJ_HANDLE_TAGBITS`](#obj_handle_tagbits)
- [`OBJ_IGNORE_IMPERSONATED_DEVICEMAP`](#obj_ignore_impersonated_devicemap)
- [`OBJ_INHERIT`](#obj_inherit)
- [`OBJ_KERNEL_HANDLE`](#obj_kernel_handle)
- [`OBJ_OPENIF`](#obj_openif)
- [`OBJ_OPENLINK`](#obj_openlink)
- [`OBJ_PERMANENT`](#obj_permanent)
- [`OBJ_VALID_ATTRIBUTES`](#obj_valid_attributes)
- [`PRODUCT_ARM64_SERVER`](#product_arm64_server)
- [`PRODUCT_AZURE_NANO_SERVER`](#product_azure_nano_server)
- [`PRODUCT_AZURE_SERVER_CORE`](#product_azure_server_core)
- [`PRODUCT_BUSINESS`](#product_business)
- [`PRODUCT_BUSINESS_N`](#product_business_n)
- [`PRODUCT_CLOUD_HOST_INFRASTRUCTURE_SERVER`](#product_cloud_host_infrastructure_server)
- [`PRODUCT_CLOUD_STORAGE_SERVER`](#product_cloud_storage_server)
- [`PRODUCT_CLUSTER_SERVER`](#product_cluster_server)
- [`PRODUCT_CLUSTER_SERVER_V`](#product_cluster_server_v)
- [`PRODUCT_CONNECTED_CAR`](#product_connected_car)
- [`PRODUCT_CORE`](#product_core)
- [`PRODUCT_CORE_ARM`](#product_core_arm)
- [`PRODUCT_CORE_CONNECTED`](#product_core_connected)
- [`PRODUCT_CORE_CONNECTED_COUNTRYSPECIFIC`](#product_core_connected_countryspecific)
- [`PRODUCT_CORE_CONNECTED_N`](#product_core_connected_n)
- [`PRODUCT_CORE_CONNECTED_SINGLELANGUAGE`](#product_core_connected_singlelanguage)
- [`PRODUCT_CORE_COUNTRYSPECIFIC`](#product_core_countryspecific)
- [`PRODUCT_CORE_N`](#product_core_n)
- [`PRODUCT_CORE_SINGLELANGUAGE`](#product_core_singlelanguage)
- [`PRODUCT_DATACENTER_A_SERVER_CORE`](#product_datacenter_a_server_core)
- [`PRODUCT_DATACENTER_EVALUATION_SERVER`](#product_datacenter_evaluation_server)
- [`PRODUCT_DATACENTER_EVALUATION_SERVER_CORE`](#product_datacenter_evaluation_server_core)
- [`PRODUCT_DATACENTER_NANO_SERVER`](#product_datacenter_nano_server)
- [`PRODUCT_DATACENTER_SERVER`](#product_datacenter_server)
- [`PRODUCT_DATACENTER_SERVER_CORE`](#product_datacenter_server_core)
- [`PRODUCT_DATACENTER_SERVER_CORE_V`](#product_datacenter_server_core_v)
- [`PRODUCT_DATACENTER_SERVER_V`](#product_datacenter_server_v)
- [`PRODUCT_DATACENTER_WS_SERVER_CORE`](#product_datacenter_ws_server_core)
- [`PRODUCT_EDUCATION`](#product_education)
- [`PRODUCT_EDUCATION_N`](#product_education_n)
- [`PRODUCT_EMBEDDED`](#product_embedded)
- [`PRODUCT_EMBEDDED_A`](#product_embedded_a)
- [`PRODUCT_EMBEDDED_AUTOMOTIVE`](#product_embedded_automotive)
- [`PRODUCT_EMBEDDED_E`](#product_embedded_e)
- [`PRODUCT_EMBEDDED_EVAL`](#product_embedded_eval)
- [`PRODUCT_EMBEDDED_E_EVAL`](#product_embedded_e_eval)
- [`PRODUCT_EMBEDDED_INDUSTRY`](#product_embedded_industry)
- [`PRODUCT_EMBEDDED_INDUSTRY_A`](#product_embedded_industry_a)
- [`PRODUCT_EMBEDDED_INDUSTRY_A_E`](#product_embedded_industry_a_e)
- [`PRODUCT_EMBEDDED_INDUSTRY_E`](#product_embedded_industry_e)
- [`PRODUCT_EMBEDDED_INDUSTRY_EVAL`](#product_embedded_industry_eval)
- [`PRODUCT_EMBEDDED_INDUSTRY_E_EVAL`](#product_embedded_industry_e_eval)
- [`PRODUCT_ENTERPRISE`](#product_enterprise)
- [`PRODUCT_ENTERPRISE_E`](#product_enterprise_e)
- [`PRODUCT_ENTERPRISE_EVALUATION`](#product_enterprise_evaluation)
- [`PRODUCT_ENTERPRISE_N`](#product_enterprise_n)
- [`PRODUCT_ENTERPRISE_N_EVALUATION`](#product_enterprise_n_evaluation)
- [`PRODUCT_ENTERPRISE_S`](#product_enterprise_s)
- [`PRODUCT_ENTERPRISE_SERVER`](#product_enterprise_server)
- [`PRODUCT_ENTERPRISE_SERVER_CORE`](#product_enterprise_server_core)
- [`PRODUCT_ENTERPRISE_SERVER_CORE_V`](#product_enterprise_server_core_v)
- [`PRODUCT_ENTERPRISE_SERVER_IA64`](#product_enterprise_server_ia64)
- [`PRODUCT_ENTERPRISE_SERVER_V`](#product_enterprise_server_v)
- [`PRODUCT_ENTERPRISE_SUBSCRIPTION`](#product_enterprise_subscription)
- [`PRODUCT_ENTERPRISE_SUBSCRIPTION_N`](#product_enterprise_subscription_n)
- [`PRODUCT_ENTERPRISE_S_EVALUATION`](#product_enterprise_s_evaluation)
- [`PRODUCT_ENTERPRISE_S_N`](#product_enterprise_s_n)
- [`PRODUCT_ENTERPRISE_S_N_EVALUATION`](#product_enterprise_s_n_evaluation)
- [`PRODUCT_ESSENTIALBUSINESS_SERVER_ADDL`](#product_essentialbusiness_server_addl)
- [`PRODUCT_ESSENTIALBUSINESS_SERVER_ADDLSVC`](#product_essentialbusiness_server_addlsvc)
- [`PRODUCT_ESSENTIALBUSINESS_SERVER_MGMT`](#product_essentialbusiness_server_mgmt)
- [`PRODUCT_ESSENTIALBUSINESS_SERVER_MGMTSVC`](#product_essentialbusiness_server_mgmtsvc)
- [`PRODUCT_HOLOGRAPHIC`](#product_holographic)
- [`PRODUCT_HOME_BASIC`](#product_home_basic)
- [`PRODUCT_HOME_BASIC_E`](#product_home_basic_e)
- [`PRODUCT_HOME_BASIC_N`](#product_home_basic_n)
- [`PRODUCT_HOME_PREMIUM`](#product_home_premium)
- [`PRODUCT_HOME_PREMIUM_E`](#product_home_premium_e)
- [`PRODUCT_HOME_PREMIUM_N`](#product_home_premium_n)
- [`PRODUCT_HOME_PREMIUM_SERVER`](#product_home_premium_server)
- [`PRODUCT_HOME_SERVER`](#product_home_server)
- [`PRODUCT_HYPERV`](#product_hyperv)
- [`PRODUCT_INDUSTRY_HANDHELD`](#product_industry_handheld)
- [`PRODUCT_IOTUAP`](#product_iotuap)
- [`PRODUCT_MEDIUMBUSINESS_SERVER_MANAGEMENT`](#product_mediumbusiness_server_management)
- [`PRODUCT_MEDIUMBUSINESS_SERVER_MESSAGING`](#product_mediumbusiness_server_messaging)
- [`PRODUCT_MEDIUMBUSINESS_SERVER_SECURITY`](#product_mediumbusiness_server_security)
- [`PRODUCT_MOBILE_CORE`](#product_mobile_core)
- [`PRODUCT_MULTIPOINT_PREMIUM_SERVER`](#product_multipoint_premium_server)
- [`PRODUCT_MULTIPOINT_STANDARD_SERVER`](#product_multipoint_standard_server)
- [`PRODUCT_NANO_SERVER`](#product_nano_server)
- [`PRODUCT_PPI_PRO`](#product_ppi_pro)
- [`PRODUCT_PROFESSIONAL`](#product_professional)
- [`PRODUCT_PROFESSIONAL_E`](#product_professional_e)
- [`PRODUCT_PROFESSIONAL_EMBEDDED`](#product_professional_embedded)
- [`PRODUCT_PROFESSIONAL_N`](#product_professional_n)
- [`PRODUCT_PROFESSIONAL_S`](#product_professional_s)
- [`PRODUCT_PROFESSIONAL_STUDENT`](#product_professional_student)
- [`PRODUCT_PROFESSIONAL_STUDENT_N`](#product_professional_student_n)
- [`PRODUCT_PROFESSIONAL_S_N`](#product_professional_s_n)
- [`PRODUCT_PROFESSIONAL_WMC`](#product_professional_wmc)
- [`PRODUCT_PRO_CHINA`](#product_pro_china)
- [`PRODUCT_PRO_FOR_EDUCATION`](#product_pro_for_education)
- [`PRODUCT_PRO_FOR_EDUCATION_N`](#product_pro_for_education_n)
- [`PRODUCT_PRO_SINGLE_LANGUAGE`](#product_pro_single_language)
- [`PRODUCT_PRO_WORKSTATION`](#product_pro_workstation)
- [`PRODUCT_PRO_WORKSTATION_N`](#product_pro_workstation_n)
- [`PRODUCT_SB_SOLUTION_SERVER`](#product_sb_solution_server)
- [`PRODUCT_SB_SOLUTION_SERVER_EM`](#product_sb_solution_server_em)
- [`PRODUCT_SERVER_FOR_SB_SOLUTIONS`](#product_server_for_sb_solutions)
- [`PRODUCT_SERVER_FOR_SB_SOLUTIONS_EM`](#product_server_for_sb_solutions_em)
- [`PRODUCT_SERVER_FOR_SMALLBUSINESS`](#product_server_for_smallbusiness)
- [`PRODUCT_SERVER_FOR_SMALLBUSINESS_V`](#product_server_for_smallbusiness_v)
- [`PRODUCT_SERVER_FOUNDATION`](#product_server_foundation)
- [`PRODUCT_SMALLBUSINESS_SERVER`](#product_smallbusiness_server)
- [`PRODUCT_SMALLBUSINESS_SERVER_PREMIUM`](#product_smallbusiness_server_premium)
- [`PRODUCT_SMALLBUSINESS_SERVER_PREMIUM_CORE`](#product_smallbusiness_server_premium_core)
- [`PRODUCT_SOLUTION_EMBEDDEDSERVER`](#product_solution_embeddedserver)
- [`PRODUCT_SOLUTION_EMBEDDEDSERVER_CORE`](#product_solution_embeddedserver_core)
- [`PRODUCT_STANDARD_A_SERVER_CORE`](#product_standard_a_server_core)
- [`PRODUCT_STANDARD_EVALUATION_SERVER`](#product_standard_evaluation_server)
- [`PRODUCT_STANDARD_EVALUATION_SERVER_CORE`](#product_standard_evaluation_server_core)
- [`PRODUCT_STANDARD_NANO_SERVER`](#product_standard_nano_server)
- [`PRODUCT_STANDARD_SERVER`](#product_standard_server)
- [`PRODUCT_STANDARD_SERVER_CORE`](#product_standard_server_core)
- [`PRODUCT_STANDARD_SERVER_CORE_V`](#product_standard_server_core_v)
- [`PRODUCT_STANDARD_SERVER_SOLUTIONS`](#product_standard_server_solutions)
- [`PRODUCT_STANDARD_SERVER_SOLUTIONS_CORE`](#product_standard_server_solutions_core)
- [`PRODUCT_STANDARD_SERVER_V`](#product_standard_server_v)
- [`PRODUCT_STANDARD_WS_SERVER_CORE`](#product_standard_ws_server_core)
- [`PRODUCT_STARTER`](#product_starter)
- [`PRODUCT_STARTER_E`](#product_starter_e)
- [`PRODUCT_STARTER_N`](#product_starter_n)
- [`PRODUCT_STORAGE_ENTERPRISE_SERVER`](#product_storage_enterprise_server)
- [`PRODUCT_STORAGE_ENTERPRISE_SERVER_CORE`](#product_storage_enterprise_server_core)
- [`PRODUCT_STORAGE_EXPRESS_SERVER`](#product_storage_express_server)
- [`PRODUCT_STORAGE_EXPRESS_SERVER_CORE`](#product_storage_express_server_core)
- [`PRODUCT_STORAGE_STANDARD_EVALUATION_SERVER`](#product_storage_standard_evaluation_server)
- [`PRODUCT_STORAGE_STANDARD_SERVER`](#product_storage_standard_server)
- [`PRODUCT_STORAGE_STANDARD_SERVER_CORE`](#product_storage_standard_server_core)
- [`PRODUCT_STORAGE_WORKGROUP_EVALUATION_SERVER`](#product_storage_workgroup_evaluation_server)
- [`PRODUCT_STORAGE_WORKGROUP_SERVER`](#product_storage_workgroup_server)
- [`PRODUCT_STORAGE_WORKGROUP_SERVER_CORE`](#product_storage_workgroup_server_core)
- [`PRODUCT_THINPC`](#product_thinpc)
- [`PRODUCT_ULTIMATE`](#product_ultimate)
- [`PRODUCT_ULTIMATE_E`](#product_ultimate_e)
- [`PRODUCT_ULTIMATE_N`](#product_ultimate_n)
- [`PRODUCT_UNDEFINED`](#product_undefined)
- [`PRODUCT_UNLICENSED`](#product_unlicensed)
- [`PRODUCT_UTILITY_VM`](#product_utility_vm)
- [`PRODUCT_WEB_SERVER`](#product_web_server)
- [`PRODUCT_WEB_SERVER_CORE`](#product_web_server_core)
- [`Personal`](#personal)
- [`PhoneNT`](#phonent)
- [`RTL_BALANCED_NODE_RESERVED_PARENT_MASK`](#rtl_balanced_node_reserved_parent_mask)
- [`SORT_CHINESE_BIG5`](#sort_chinese_big5)
- [`SORT_CHINESE_BOPOMOFO`](#sort_chinese_bopomofo)
- [`SORT_CHINESE_PRC`](#sort_chinese_prc)
- [`SORT_CHINESE_PRCP`](#sort_chinese_prcp)
- [`SORT_CHINESE_RADICALSTROKE`](#sort_chinese_radicalstroke)
- [`SORT_CHINESE_UNICODE`](#sort_chinese_unicode)
- [`SORT_DEFAULT`](#sort_default)
- [`SORT_GEORGIAN_MODERN`](#sort_georgian_modern)
- [`SORT_GEORGIAN_TRADITIONAL`](#sort_georgian_traditional)
- [`SORT_GERMAN_PHONE_BOOK`](#sort_german_phone_book)
- [`SORT_HUNGARIAN_DEFAULT`](#sort_hungarian_default)
- [`SORT_HUNGARIAN_TECHNICAL`](#sort_hungarian_technical)
- [`SORT_INVARIANT_MATH`](#sort_invariant_math)
- [`SORT_JAPANESE_RADICALSTROKE`](#sort_japanese_radicalstroke)
- [`SORT_JAPANESE_UNICODE`](#sort_japanese_unicode)
- [`SORT_JAPANESE_XJIS`](#sort_japanese_xjis)
- [`SORT_KOREAN_KSC`](#sort_korean_ksc)
- [`SORT_KOREAN_UNICODE`](#sort_korean_unicode)
- [`SUBLANG_AFRIKAANS_SOUTH_AFRICA`](#sublang_afrikaans_south_africa)
- [`SUBLANG_ALBANIAN_ALBANIA`](#sublang_albanian_albania)
- [`SUBLANG_ALSATIAN_FRANCE`](#sublang_alsatian_france)
- [`SUBLANG_AMHARIC_ETHIOPIA`](#sublang_amharic_ethiopia)
- [`SUBLANG_ARABIC_ALGERIA`](#sublang_arabic_algeria)
- [`SUBLANG_ARABIC_BAHRAIN`](#sublang_arabic_bahrain)
- [`SUBLANG_ARABIC_EGYPT`](#sublang_arabic_egypt)
- [`SUBLANG_ARABIC_IRAQ`](#sublang_arabic_iraq)
- [`SUBLANG_ARABIC_JORDAN`](#sublang_arabic_jordan)
- [`SUBLANG_ARABIC_KUWAIT`](#sublang_arabic_kuwait)
- [`SUBLANG_ARABIC_LEBANON`](#sublang_arabic_lebanon)
- [`SUBLANG_ARABIC_LIBYA`](#sublang_arabic_libya)
- [`SUBLANG_ARABIC_MOROCCO`](#sublang_arabic_morocco)
- [`SUBLANG_ARABIC_OMAN`](#sublang_arabic_oman)
- [`SUBLANG_ARABIC_QATAR`](#sublang_arabic_qatar)
- [`SUBLANG_ARABIC_SAUDI_ARABIA`](#sublang_arabic_saudi_arabia)
- [`SUBLANG_ARABIC_SYRIA`](#sublang_arabic_syria)
- [`SUBLANG_ARABIC_TUNISIA`](#sublang_arabic_tunisia)
- [`SUBLANG_ARABIC_UAE`](#sublang_arabic_uae)
- [`SUBLANG_ARABIC_YEMEN`](#sublang_arabic_yemen)
- [`SUBLANG_ARMENIAN_ARMENIA`](#sublang_armenian_armenia)
- [`SUBLANG_ASSAMESE_INDIA`](#sublang_assamese_india)
- [`SUBLANG_AZERBAIJANI_AZERBAIJAN_CYRILLIC`](#sublang_azerbaijani_azerbaijan_cyrillic)
- [`SUBLANG_AZERBAIJANI_AZERBAIJAN_LATIN`](#sublang_azerbaijani_azerbaijan_latin)
- [`SUBLANG_AZERI_CYRILLIC`](#sublang_azeri_cyrillic)
- [`SUBLANG_AZERI_LATIN`](#sublang_azeri_latin)
- [`SUBLANG_BANGLA_BANGLADESH`](#sublang_bangla_bangladesh)
- [`SUBLANG_BANGLA_INDIA`](#sublang_bangla_india)
- [`SUBLANG_BASHKIR_RUSSIA`](#sublang_bashkir_russia)
- [`SUBLANG_BASQUE_BASQUE`](#sublang_basque_basque)
- [`SUBLANG_BELARUSIAN_BELARUS`](#sublang_belarusian_belarus)
- [`SUBLANG_BENGALI_BANGLADESH`](#sublang_bengali_bangladesh)
- [`SUBLANG_BENGALI_INDIA`](#sublang_bengali_india)
- [`SUBLANG_BOSNIAN_BOSNIA_HERZEGOVINA_CYRILLIC`](#sublang_bosnian_bosnia_herzegovina_cyrillic)
- [`SUBLANG_BOSNIAN_BOSNIA_HERZEGOVINA_LATIN`](#sublang_bosnian_bosnia_herzegovina_latin)
- [`SUBLANG_BRETON_FRANCE`](#sublang_breton_france)
- [`SUBLANG_BULGARIAN_BULGARIA`](#sublang_bulgarian_bulgaria)
- [`SUBLANG_CATALAN_CATALAN`](#sublang_catalan_catalan)
- [`SUBLANG_CENTRAL_KURDISH_IRAQ`](#sublang_central_kurdish_iraq)
- [`SUBLANG_CHEROKEE_CHEROKEE`](#sublang_cherokee_cherokee)
- [`SUBLANG_CHINESE_HONGKONG`](#sublang_chinese_hongkong)
- [`SUBLANG_CHINESE_MACAU`](#sublang_chinese_macau)
- [`SUBLANG_CHINESE_SIMPLIFIED`](#sublang_chinese_simplified)
- [`SUBLANG_CHINESE_SINGAPORE`](#sublang_chinese_singapore)
- [`SUBLANG_CHINESE_TRADITIONAL`](#sublang_chinese_traditional)
- [`SUBLANG_CORSICAN_FRANCE`](#sublang_corsican_france)
- [`SUBLANG_CROATIAN_BOSNIA_HERZEGOVINA_LATIN`](#sublang_croatian_bosnia_herzegovina_latin)
- [`SUBLANG_CROATIAN_CROATIA`](#sublang_croatian_croatia)
- [`SUBLANG_CUSTOM_DEFAULT`](#sublang_custom_default)
- [`SUBLANG_CUSTOM_UNSPECIFIED`](#sublang_custom_unspecified)
- [`SUBLANG_CZECH_CZECH_REPUBLIC`](#sublang_czech_czech_republic)
- [`SUBLANG_DANISH_DENMARK`](#sublang_danish_denmark)
- [`SUBLANG_DARI_AFGHANISTAN`](#sublang_dari_afghanistan)
- [`SUBLANG_DEFAULT`](#sublang_default)
- [`SUBLANG_DIVEHI_MALDIVES`](#sublang_divehi_maldives)
- [`SUBLANG_DUTCH`](#sublang_dutch)
- [`SUBLANG_DUTCH_BELGIAN`](#sublang_dutch_belgian)
- [`SUBLANG_ENGLISH_AUS`](#sublang_english_aus)
- [`SUBLANG_ENGLISH_BELIZE`](#sublang_english_belize)
- [`SUBLANG_ENGLISH_CAN`](#sublang_english_can)
- [`SUBLANG_ENGLISH_CARIBBEAN`](#sublang_english_caribbean)
- [`SUBLANG_ENGLISH_EIRE`](#sublang_english_eire)
- [`SUBLANG_ENGLISH_INDIA`](#sublang_english_india)
- [`SUBLANG_ENGLISH_JAMAICA`](#sublang_english_jamaica)
- [`SUBLANG_ENGLISH_MALAYSIA`](#sublang_english_malaysia)
- [`SUBLANG_ENGLISH_NZ`](#sublang_english_nz)
- [`SUBLANG_ENGLISH_PHILIPPINES`](#sublang_english_philippines)
- [`SUBLANG_ENGLISH_SINGAPORE`](#sublang_english_singapore)
- [`SUBLANG_ENGLISH_SOUTH_AFRICA`](#sublang_english_south_africa)
- [`SUBLANG_ENGLISH_TRINIDAD`](#sublang_english_trinidad)
- [`SUBLANG_ENGLISH_UK`](#sublang_english_uk)
- [`SUBLANG_ENGLISH_US`](#sublang_english_us)
- [`SUBLANG_ENGLISH_ZIMBABWE`](#sublang_english_zimbabwe)
- [`SUBLANG_ESTONIAN_ESTONIA`](#sublang_estonian_estonia)
- [`SUBLANG_FAEROESE_FAROE_ISLANDS`](#sublang_faeroese_faroe_islands)
- [`SUBLANG_FILIPINO_PHILIPPINES`](#sublang_filipino_philippines)
- [`SUBLANG_FINNISH_FINLAND`](#sublang_finnish_finland)
- [`SUBLANG_FRENCH`](#sublang_french)
- [`SUBLANG_FRENCH_BELGIAN`](#sublang_french_belgian)
- [`SUBLANG_FRENCH_CANADIAN`](#sublang_french_canadian)
- [`SUBLANG_FRENCH_LUXEMBOURG`](#sublang_french_luxembourg)
- [`SUBLANG_FRENCH_MONACO`](#sublang_french_monaco)
- [`SUBLANG_FRENCH_SWISS`](#sublang_french_swiss)
- [`SUBLANG_FRISIAN_NETHERLANDS`](#sublang_frisian_netherlands)
- [`SUBLANG_FULAH_SENEGAL`](#sublang_fulah_senegal)
- [`SUBLANG_GALICIAN_GALICIAN`](#sublang_galician_galician)
- [`SUBLANG_GEORGIAN_GEORGIA`](#sublang_georgian_georgia)
- [`SUBLANG_GERMAN`](#sublang_german)
- [`SUBLANG_GERMAN_AUSTRIAN`](#sublang_german_austrian)
- [`SUBLANG_GERMAN_LIECHTENSTEIN`](#sublang_german_liechtenstein)
- [`SUBLANG_GERMAN_LUXEMBOURG`](#sublang_german_luxembourg)
- [`SUBLANG_GERMAN_SWISS`](#sublang_german_swiss)
- [`SUBLANG_GREEK_GREECE`](#sublang_greek_greece)
- [`SUBLANG_GREENLANDIC_GREENLAND`](#sublang_greenlandic_greenland)
- [`SUBLANG_GUJARATI_INDIA`](#sublang_gujarati_india)
- [`SUBLANG_HAUSA_NIGERIA_LATIN`](#sublang_hausa_nigeria_latin)
- [`SUBLANG_HAWAIIAN_US`](#sublang_hawaiian_us)
- [`SUBLANG_HEBREW_ISRAEL`](#sublang_hebrew_israel)
- [`SUBLANG_HINDI_INDIA`](#sublang_hindi_india)
- [`SUBLANG_HUNGARIAN_HUNGARY`](#sublang_hungarian_hungary)
- [`SUBLANG_ICELANDIC_ICELAND`](#sublang_icelandic_iceland)
- [`SUBLANG_IGBO_NIGERIA`](#sublang_igbo_nigeria)
- [`SUBLANG_INDONESIAN_INDONESIA`](#sublang_indonesian_indonesia)
- [`SUBLANG_INUKTITUT_CANADA`](#sublang_inuktitut_canada)
- [`SUBLANG_INUKTITUT_CANADA_LATIN`](#sublang_inuktitut_canada_latin)
- [`SUBLANG_IRISH_IRELAND`](#sublang_irish_ireland)
- [`SUBLANG_ITALIAN`](#sublang_italian)
- [`SUBLANG_ITALIAN_SWISS`](#sublang_italian_swiss)
- [`SUBLANG_JAPANESE_JAPAN`](#sublang_japanese_japan)
- [`SUBLANG_KANNADA_INDIA`](#sublang_kannada_india)
- [`SUBLANG_KASHMIRI_INDIA`](#sublang_kashmiri_india)
- [`SUBLANG_KASHMIRI_SASIA`](#sublang_kashmiri_sasia)
- [`SUBLANG_KAZAK_KAZAKHSTAN`](#sublang_kazak_kazakhstan)
- [`SUBLANG_KHMER_CAMBODIA`](#sublang_khmer_cambodia)
- [`SUBLANG_KICHE_GUATEMALA`](#sublang_kiche_guatemala)
- [`SUBLANG_KINYARWANDA_RWANDA`](#sublang_kinyarwanda_rwanda)
- [`SUBLANG_KONKANI_INDIA`](#sublang_konkani_india)
- [`SUBLANG_KOREAN`](#sublang_korean)
- [`SUBLANG_KYRGYZ_KYRGYZSTAN`](#sublang_kyrgyz_kyrgyzstan)
- [`SUBLANG_LAO_LAO`](#sublang_lao_lao)
- [`SUBLANG_LATVIAN_LATVIA`](#sublang_latvian_latvia)
- [`SUBLANG_LITHUANIAN`](#sublang_lithuanian)
- [`SUBLANG_LOWER_SORBIAN_GERMANY`](#sublang_lower_sorbian_germany)
- [`SUBLANG_LUXEMBOURGISH_LUXEMBOURG`](#sublang_luxembourgish_luxembourg)
- [`SUBLANG_MACEDONIAN_MACEDONIA`](#sublang_macedonian_macedonia)
- [`SUBLANG_MALAYALAM_INDIA`](#sublang_malayalam_india)
- [`SUBLANG_MALAY_BRUNEI_DARUSSALAM`](#sublang_malay_brunei_darussalam)
- [`SUBLANG_MALAY_MALAYSIA`](#sublang_malay_malaysia)
- [`SUBLANG_MALTESE_MALTA`](#sublang_maltese_malta)
- [`SUBLANG_MAORI_NEW_ZEALAND`](#sublang_maori_new_zealand)
- [`SUBLANG_MAPUDUNGUN_CHILE`](#sublang_mapudungun_chile)
- [`SUBLANG_MARATHI_INDIA`](#sublang_marathi_india)
- [`SUBLANG_MOHAWK_MOHAWK`](#sublang_mohawk_mohawk)
- [`SUBLANG_MONGOLIAN_CYRILLIC_MONGOLIA`](#sublang_mongolian_cyrillic_mongolia)
- [`SUBLANG_MONGOLIAN_PRC`](#sublang_mongolian_prc)
- [`SUBLANG_NEPALI_INDIA`](#sublang_nepali_india)
- [`SUBLANG_NEPALI_NEPAL`](#sublang_nepali_nepal)
- [`SUBLANG_NEUTRAL`](#sublang_neutral)
- [`SUBLANG_NORWEGIAN_BOKMAL`](#sublang_norwegian_bokmal)
- [`SUBLANG_NORWEGIAN_NYNORSK`](#sublang_norwegian_nynorsk)
- [`SUBLANG_OCCITAN_FRANCE`](#sublang_occitan_france)
- [`SUBLANG_ODIA_INDIA`](#sublang_odia_india)
- [`SUBLANG_ORIYA_INDIA`](#sublang_oriya_india)
- [`SUBLANG_PASHTO_AFGHANISTAN`](#sublang_pashto_afghanistan)
- [`SUBLANG_PERSIAN_IRAN`](#sublang_persian_iran)
- [`SUBLANG_POLISH_POLAND`](#sublang_polish_poland)
- [`SUBLANG_PORTUGUESE`](#sublang_portuguese)
- [`SUBLANG_PORTUGUESE_BRAZILIAN`](#sublang_portuguese_brazilian)
- [`SUBLANG_PULAR_SENEGAL`](#sublang_pular_senegal)
- [`SUBLANG_PUNJABI_INDIA`](#sublang_punjabi_india)
- [`SUBLANG_PUNJABI_PAKISTAN`](#sublang_punjabi_pakistan)
- [`SUBLANG_QUECHUA_BOLIVIA`](#sublang_quechua_bolivia)
- [`SUBLANG_QUECHUA_ECUADOR`](#sublang_quechua_ecuador)
- [`SUBLANG_QUECHUA_PERU`](#sublang_quechua_peru)
- [`SUBLANG_ROMANIAN_ROMANIA`](#sublang_romanian_romania)
- [`SUBLANG_ROMANSH_SWITZERLAND`](#sublang_romansh_switzerland)
- [`SUBLANG_RUSSIAN_RUSSIA`](#sublang_russian_russia)
- [`SUBLANG_SAKHA_RUSSIA`](#sublang_sakha_russia)
- [`SUBLANG_SAMI_INARI_FINLAND`](#sublang_sami_inari_finland)
- [`SUBLANG_SAMI_LULE_NORWAY`](#sublang_sami_lule_norway)
- [`SUBLANG_SAMI_LULE_SWEDEN`](#sublang_sami_lule_sweden)
- [`SUBLANG_SAMI_NORTHERN_FINLAND`](#sublang_sami_northern_finland)
- [`SUBLANG_SAMI_NORTHERN_NORWAY`](#sublang_sami_northern_norway)
- [`SUBLANG_SAMI_NORTHERN_SWEDEN`](#sublang_sami_northern_sweden)
- [`SUBLANG_SAMI_SKOLT_FINLAND`](#sublang_sami_skolt_finland)
- [`SUBLANG_SAMI_SOUTHERN_NORWAY`](#sublang_sami_southern_norway)
- [`SUBLANG_SAMI_SOUTHERN_SWEDEN`](#sublang_sami_southern_sweden)
- [`SUBLANG_SANSKRIT_INDIA`](#sublang_sanskrit_india)
- [`SUBLANG_SCOTTISH_GAELIC`](#sublang_scottish_gaelic)
- [`SUBLANG_SERBIAN_BOSNIA_HERZEGOVINA_CYRILLIC`](#sublang_serbian_bosnia_herzegovina_cyrillic)
- [`SUBLANG_SERBIAN_BOSNIA_HERZEGOVINA_LATIN`](#sublang_serbian_bosnia_herzegovina_latin)
- [`SUBLANG_SERBIAN_CROATIA`](#sublang_serbian_croatia)
- [`SUBLANG_SERBIAN_CYRILLIC`](#sublang_serbian_cyrillic)
- [`SUBLANG_SERBIAN_LATIN`](#sublang_serbian_latin)
- [`SUBLANG_SERBIAN_MONTENEGRO_CYRILLIC`](#sublang_serbian_montenegro_cyrillic)
- [`SUBLANG_SERBIAN_MONTENEGRO_LATIN`](#sublang_serbian_montenegro_latin)
- [`SUBLANG_SERBIAN_SERBIA_CYRILLIC`](#sublang_serbian_serbia_cyrillic)
- [`SUBLANG_SERBIAN_SERBIA_LATIN`](#sublang_serbian_serbia_latin)
- [`SUBLANG_SINDHI_AFGHANISTAN`](#sublang_sindhi_afghanistan)
- [`SUBLANG_SINDHI_INDIA`](#sublang_sindhi_india)
- [`SUBLANG_SINDHI_PAKISTAN`](#sublang_sindhi_pakistan)
- [`SUBLANG_SINHALESE_SRI_LANKA`](#sublang_sinhalese_sri_lanka)
- [`SUBLANG_SLOVAK_SLOVAKIA`](#sublang_slovak_slovakia)
- [`SUBLANG_SLOVENIAN_SLOVENIA`](#sublang_slovenian_slovenia)
- [`SUBLANG_SOTHO_NORTHERN_SOUTH_AFRICA`](#sublang_sotho_northern_south_africa)
- [`SUBLANG_SPANISH`](#sublang_spanish)
- [`SUBLANG_SPANISH_ARGENTINA`](#sublang_spanish_argentina)
- [`SUBLANG_SPANISH_BOLIVIA`](#sublang_spanish_bolivia)
- [`SUBLANG_SPANISH_CHILE`](#sublang_spanish_chile)
- [`SUBLANG_SPANISH_COLOMBIA`](#sublang_spanish_colombia)
- [`SUBLANG_SPANISH_COSTA_RICA`](#sublang_spanish_costa_rica)
- [`SUBLANG_SPANISH_DOMINICAN_REPUBLIC`](#sublang_spanish_dominican_republic)
- [`SUBLANG_SPANISH_ECUADOR`](#sublang_spanish_ecuador)
- [`SUBLANG_SPANISH_EL_SALVADOR`](#sublang_spanish_el_salvador)
- [`SUBLANG_SPANISH_GUATEMALA`](#sublang_spanish_guatemala)
- [`SUBLANG_SPANISH_HONDURAS`](#sublang_spanish_honduras)
- [`SUBLANG_SPANISH_MEXICAN`](#sublang_spanish_mexican)
- [`SUBLANG_SPANISH_MODERN`](#sublang_spanish_modern)
- [`SUBLANG_SPANISH_NICARAGUA`](#sublang_spanish_nicaragua)
- [`SUBLANG_SPANISH_PANAMA`](#sublang_spanish_panama)
- [`SUBLANG_SPANISH_PARAGUAY`](#sublang_spanish_paraguay)
- [`SUBLANG_SPANISH_PERU`](#sublang_spanish_peru)
- [`SUBLANG_SPANISH_PUERTO_RICO`](#sublang_spanish_puerto_rico)
- [`SUBLANG_SPANISH_URUGUAY`](#sublang_spanish_uruguay)
- [`SUBLANG_SPANISH_US`](#sublang_spanish_us)
- [`SUBLANG_SPANISH_VENEZUELA`](#sublang_spanish_venezuela)
- [`SUBLANG_SWAHILI_KENYA`](#sublang_swahili_kenya)
- [`SUBLANG_SWEDISH`](#sublang_swedish)
- [`SUBLANG_SWEDISH_FINLAND`](#sublang_swedish_finland)
- [`SUBLANG_SYRIAC_SYRIA`](#sublang_syriac_syria)
- [`SUBLANG_SYS_DEFAULT`](#sublang_sys_default)
- [`SUBLANG_TAJIK_TAJIKISTAN`](#sublang_tajik_tajikistan)
- [`SUBLANG_TAMAZIGHT_ALGERIA_LATIN`](#sublang_tamazight_algeria_latin)
- [`SUBLANG_TAMAZIGHT_MOROCCO_TIFINAGH`](#sublang_tamazight_morocco_tifinagh)
- [`SUBLANG_TAMIL_INDIA`](#sublang_tamil_india)
- [`SUBLANG_TAMIL_SRI_LANKA`](#sublang_tamil_sri_lanka)
- [`SUBLANG_TATAR_RUSSIA`](#sublang_tatar_russia)
- [`SUBLANG_TELUGU_INDIA`](#sublang_telugu_india)
- [`SUBLANG_THAI_THAILAND`](#sublang_thai_thailand)
- [`SUBLANG_TIBETAN_PRC`](#sublang_tibetan_prc)
- [`SUBLANG_TIGRIGNA_ERITREA`](#sublang_tigrigna_eritrea)
- [`SUBLANG_TIGRINYA_ERITREA`](#sublang_tigrinya_eritrea)
- [`SUBLANG_TIGRINYA_ETHIOPIA`](#sublang_tigrinya_ethiopia)
- [`SUBLANG_TSWANA_BOTSWANA`](#sublang_tswana_botswana)
- [`SUBLANG_TSWANA_SOUTH_AFRICA`](#sublang_tswana_south_africa)
- [`SUBLANG_TURKISH_TURKEY`](#sublang_turkish_turkey)
- [`SUBLANG_TURKMEN_TURKMENISTAN`](#sublang_turkmen_turkmenistan)
- [`SUBLANG_UIGHUR_PRC`](#sublang_uighur_prc)
- [`SUBLANG_UI_CUSTOM_DEFAULT`](#sublang_ui_custom_default)
- [`SUBLANG_UKRAINIAN_UKRAINE`](#sublang_ukrainian_ukraine)
- [`SUBLANG_UPPER_SORBIAN_GERMANY`](#sublang_upper_sorbian_germany)
- [`SUBLANG_URDU_INDIA`](#sublang_urdu_india)
- [`SUBLANG_URDU_PAKISTAN`](#sublang_urdu_pakistan)
- [`SUBLANG_UZBEK_CYRILLIC`](#sublang_uzbek_cyrillic)
- [`SUBLANG_UZBEK_LATIN`](#sublang_uzbek_latin)
- [`SUBLANG_VALENCIAN_VALENCIA`](#sublang_valencian_valencia)
- [`SUBLANG_VIETNAMESE_VIETNAM`](#sublang_vietnamese_vietnam)
- [`SUBLANG_WELSH_UNITED_KINGDOM`](#sublang_welsh_united_kingdom)
- [`SUBLANG_WOLOF_SENEGAL`](#sublang_wolof_senegal)
- [`SUBLANG_XHOSA_SOUTH_AFRICA`](#sublang_xhosa_south_africa)
- [`SUBLANG_YAKUT_RUSSIA`](#sublang_yakut_russia)
- [`SUBLANG_YI_PRC`](#sublang_yi_prc)
- [`SUBLANG_YORUBA_NIGERIA`](#sublang_yoruba_nigeria)
- [`SUBLANG_ZULU_SOUTH_AFRICA`](#sublang_zulu_south_africa)
- [`SYSTEM_CACHE_ALIGNMENT_SIZE`](#system_cache_alignment_size)
- [`SecurityAppliance`](#securityappliance)
- [`SingleUserTS`](#singleuserts)
- [`SmallBusiness`](#smallbusiness)
- [`SmallBusinessRestricted`](#smallbusinessrestricted)
- [`StorageServer`](#storageserver)
- [`SynchronizationEvent`](#synchronizationevent)
- [`SynchronizationTimer`](#synchronizationtimer)
- [`TRUE`](#true)
- [`TerminalServer`](#terminalserver)
- [`UCSCHAR_INVALID_CHARACTER`](#ucschar_invalid_character)
- [`UNICODE_NULL`](#unicode_null)
- [`UNICODE_STRING_MAX_BYTES`](#unicode_string_max_bytes)
- [`UNICODE_STRING_MAX_CHARS`](#unicode_string_max_chars)
- [`UNSPECIFIED_COMPARTMENT_ID`](#unspecified_compartment_id)
- [`VER_SERVER_NT`](#ver_server_nt)
- [`VER_SUITE_BACKOFFICE`](#ver_suite_backoffice)
- [`VER_SUITE_BLADE`](#ver_suite_blade)
- [`VER_SUITE_COMMUNICATIONS`](#ver_suite_communications)
- [`VER_SUITE_COMPUTE_SERVER`](#ver_suite_compute_server)
- [`VER_SUITE_DATACENTER`](#ver_suite_datacenter)
- [`VER_SUITE_EMBEDDEDNT`](#ver_suite_embeddednt)
- [`VER_SUITE_EMBEDDED_RESTRICTED`](#ver_suite_embedded_restricted)
- [`VER_SUITE_ENTERPRISE`](#ver_suite_enterprise)
- [`VER_SUITE_PERSONAL`](#ver_suite_personal)
- [`VER_SUITE_SECURITY_APPLIANCE`](#ver_suite_security_appliance)
- [`VER_SUITE_SINGLEUSERTS`](#ver_suite_singleuserts)
- [`VER_SUITE_SMALLBUSINESS`](#ver_suite_smallbusiness)
- [`VER_SUITE_SMALLBUSINESS_RESTRICTED`](#ver_suite_smallbusiness_restricted)
- [`VER_SUITE_STORAGE_SERVER`](#ver_suite_storage_server)
- [`VER_SUITE_TERMINAL`](#ver_suite_terminal)
- [`VER_SUITE_WH_SERVER`](#ver_suite_wh_server)
- [`VER_WORKSTATION_NT`](#ver_workstation_nt)
- [`WHServer`](#whserver)
- [`WaitAll`](#waitall)
- [`WaitAny`](#waitany)
- [`WaitDequeue`](#waitdequeue)
- [`WaitNotification`](#waitnotification)

**Type Aliases**

- [`ANSI_STRING`](#ansi_string)
- [`ANSI_STRING32`](#ansi_string32)
- [`ANSI_STRING64`](#ansi_string64)
- [`BOOLEAN`](#boolean)
- [`CANSI_STRING`](#cansi_string)
- [`CCHAR`](#cchar)
- [`CHAR`](#char)
- [`CLONG`](#clong)
- [`COMPARTMENT_ID`](#compartment_id)
- [`CSHORT`](#cshort)
- [`DOUBLE`](#double)
- [`DWORDLONG`](#dwordlong)
- [`EVENT_TYPE`](#event_type)
- [`FCHAR`](#fchar)
- [`FLONG`](#flong)
- [`FSHORT`](#fshort)
- [`HANDLE`](#handle)
- [`HRESULT`](#hresult)
- [`INT`](#int)
- [`KIRQL`](#kirql)
- [`LANGID`](#langid)
- [`LCID`](#lcid)
- [`LOGICAL`](#logical)
- [`LONG`](#long)
- [`LONGLONG`](#longlong)
- [`LPCCH`](#lpcch)
- [`LPCH`](#lpch)
- [`LPCSTR`](#lpcstr)
- [`LPCUWCHAR`](#lpcuwchar)
- [`LPCUWSTR`](#lpcuwstr)
- [`LPCWCH`](#lpcwch)
- [`LPCWCHAR`](#lpcwchar)
- [`LPCWSTR`](#lpcwstr)
- [`LPSTR`](#lpstr)
- [`LPTSTR`](#lptstr)
- [`LPUWSTR`](#lpuwstr)
- [`LPWCH`](#lpwch)
- [`LPWSTR`](#lpwstr)
- [`NPSTR`](#npstr)
- [`NTSTATUS`](#ntstatus)
- [`NT_PRODUCT_TYPE`](#nt_product_type)
- [`NWPSTR`](#nwpstr)
- [`OEM_STRING`](#oem_string)
- [`PANSI_STRING`](#pansi_string)
- [`PANSI_STRING32`](#pansi_string32)
- [`PANSI_STRING64`](#pansi_string64)
- [`PBOOLEAN`](#pboolean)
- [`PCANSI_STRING`](#pcansi_string)
- [`PCCH`](#pcch)
- [`PCCHAR`](#pcchar)
- [`PCH`](#pch)
- [`PCHAR`](#pchar)
- [`PCLONG`](#pclong)
- [`PCNTSTATUS`](#pcntstatus)
- [`PCNZCH`](#pcnzch)
- [`PCNZWCH`](#pcnzwch)
- [`PCOBJECT_ATTRIBUTES`](#pcobject_attributes)
- [`PCOBJECT_ATTRIBUTES32`](#pcobject_attributes32)
- [`PCOBJECT_ATTRIBUTES64`](#pcobject_attributes64)
- [`PCOEM_STRING`](#pcoem_string)
- [`PCOMPARTMENT_ID`](#pcompartment_id)
- [`PCSCHAR`](#pcschar)
- [`PCSHORT`](#pcshort)
- [`PCSTR`](#pcstr)
- [`PCSTRING`](#pcstring)
- [`PCSZ`](#pcsz)
- [`PCUCHAR`](#pcuchar)
- [`PCUCSCHAR`](#pcucschar)
- [`PCUCSSTR`](#pcucsstr)
- [`PCULONG`](#pculong)
- [`PCUNICODE_STRING`](#pcunicode_string)
- [`PCUNZWCH`](#pcunzwch)
- [`PCUQUAD`](#pcuquad)
- [`PCUSHORT`](#pcushort)
- [`PCUUCSCHAR`](#pcuucschar)
- [`PCUUCSSTR`](#pcuucsstr)
- [`PCUWCHAR`](#pcuwchar)
- [`PCUWSTR`](#pcuwstr)
- [`PCUZZWSTR`](#pcuzzwstr)
- [`PCWCH`](#pcwch)
- [`PCWCHAR`](#pcwchar)
- [`PCWNF_STATE_NAME`](#pcwnf_state_name)
- [`PCWSTR`](#pcwstr)
- [`PCZPCSTR`](#pczpcstr)
- [`PCZPCWSTR`](#pczpcwstr)
- [`PCZPSTR`](#pczpstr)
- [`PCZPWSTR`](#pczpwstr)
- [`PCZZSTR`](#pczzstr)
- [`PCZZWSTR`](#pczzwstr)
- [`PDWORDLONG`](#pdwordlong)
- [`PFLOAT128`](#pfloat128)
- [`PGROUP_AFFINITY`](#pgroup_affinity)
- [`PHANDLE`](#phandle)
- [`PHYSICAL_ADDRESS`](#physical_address)
- [`PKIRQL`](#pkirql)
- [`PLARGE_INTEGER`](#plarge_integer)
- [`PLCID`](#plcid)
- [`PLIST_ENTRY`](#plist_entry)
- [`PLIST_ENTRY32`](#plist_entry32)
- [`PLIST_ENTRY64`](#plist_entry64)
- [`PLOGICAL`](#plogical)
- [`PLONG`](#plong)
- [`PLONGLONG`](#plonglong)
- [`PLUID`](#pluid)
- [`PNTSTATUS`](#pntstatus)
- [`PNT_PRODUCT_TYPE`](#pnt_product_type)
- [`PNZCH`](#pnzch)
- [`PNZWCH`](#pnzwch)
- [`POBJECT_ATTRIBUTES`](#pobject_attributes)
- [`POBJECT_ATTRIBUTES32`](#pobject_attributes32)
- [`POBJECT_ATTRIBUTES64`](#pobject_attributes64)
- [`POEM_STRING`](#poem_string)
- [`PPHYSICAL_ADDRESS`](#pphysical_address)
- [`PPROCESSOR_NUMBER`](#pprocessor_number)
- [`PQUAD`](#pquad)
- [`PRLIST_ENTRY`](#prlist_entry)
- [`PRTL_BALANCED_NODE`](#prtl_balanced_node)
- [`PRTL_REFERENCE_COUNT`](#prtl_reference_count)
- [`PSCHAR`](#pschar)
- [`PSHORT`](#pshort)
- [`PSINGLE_LIST_ENTRY`](#psingle_list_entry)
- [`PSINGLE_LIST_ENTRY32`](#psingle_list_entry32)
- [`PSTR`](#pstr)
- [`PSTRING`](#pstring)
- [`PSTRING32`](#pstring32)
- [`PSTRING64`](#pstring64)
- [`PSZ`](#psz)
- [`PTIME`](#ptime)
- [`PUCHAR`](#puchar)
- [`PUCSCHAR`](#pucschar)
- [`PUCSSTR`](#pucsstr)
- [`PULARGE_INTEGER`](#pularge_integer)
- [`PULONG`](#pulong)
- [`PULONGLONG`](#pulonglong)
- [`PUNICODE_STRING`](#punicode_string)
- [`PUNICODE_STRING32`](#punicode_string32)
- [`PUNICODE_STRING64`](#punicode_string64)
- [`PUNZWCH`](#punzwch)
- [`PUQUAD`](#puquad)
- [`PUSHORT`](#pushort)
- [`PUUCSCHAR`](#puucschar)
- [`PUUCSSTR`](#puucsstr)
- [`PUWSTR`](#puwstr)
- [`PUZZWSTR`](#puzzwstr)
- [`PVOID`](#pvoid)
- [`PVOID64`](#pvoid64)
- [`PWCH`](#pwch)
- [`PWCHAR`](#pwchar)
- [`PWNF_STATE_NAME`](#pwnf_state_name)
- [`PWSTR`](#pwstr)
- [`PZPCSTR`](#pzpcstr)
- [`PZPCWSTR`](#pzpcwstr)
- [`PZPSTR`](#pzpstr)
- [`PZPWSTR`](#pzpwstr)
- [`PZZSTR`](#pzzstr)
- [`PZZWSTR`](#pzzwstr)
- [`RTL_REFERENCE_COUNT`](#rtl_reference_count)
- [`RTL_STRING_LENGTH_TYPE`](#rtl_string_length_type)
- [`SCHAR`](#schar)
- [`SECURITY_STATUS`](#security_status)
- [`SHORT`](#short)
- [`SUITE_TYPE`](#suite_type)
- [`TIME`](#time)
- [`TIMER_TYPE`](#timer_type)
- [`UCHAR`](#uchar)
- [`UCSCHAR`](#ucschar)
- [`ULONG`](#ulong)
- [`ULONGLONG`](#ulonglong)
- [`UNICODE_STRING32`](#unicode_string32)
- [`UNICODE_STRING64`](#unicode_string64)
- [`UQUAD`](#uquad)
- [`USHORT`](#ushort)
- [`USN`](#usn)
- [`VOID`](#void)
- [`WAIT_TYPE`](#wait_type)
- [`WCHAR`](#wchar)

---

## winapi::shared::ntdef::ALL_PROCESSOR_GROUPS

*Constant*: `USHORT`



## winapi::shared::ntdef::ANSI_NULL

*Constant*: `CHAR`



## winapi::shared::ntdef::ANSI_STRING

*Type Alias*: `STRING`



## winapi::shared::ntdef::ANSI_STRING32

*Type Alias*: `STRING32`



## winapi::shared::ntdef::ANSI_STRING64

*Type Alias*: `STRING64`



## winapi::shared::ntdef::APPLICATION_ERROR_MASK

*Constant*: `ULONG`



## winapi::shared::ntdef::BOOLEAN

*Type Alias*: `UCHAR`



## winapi::shared::ntdef::BackOffice

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::Blade

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::CANSI_STRING

*Type Alias*: `STRING`



## winapi::shared::ntdef::CCHAR

*Type Alias*: `ctypes::c_char`



## winapi::shared::ntdef::CHAR

*Type Alias*: `ctypes::c_char`



## winapi::shared::ntdef::CLONG

*Type Alias*: `ULONG`



## winapi::shared::ntdef::COMPARTMENT_ID

*Type Alias*: `u32`



## winapi::shared::ntdef::CSHORT

*Type Alias*: `ctypes::c_short`



## winapi::shared::ntdef::CSTRING

*Struct*

**Fields:**
- `Length: USHORT`
- `MaximumLength: USHORT`
- `Buffer: *const ctypes::c_char`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CSTRING`



## winapi::shared::ntdef::CommunicationServer

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::ComputeServer

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::DEFAULT_COMPARTMENT_ID

*Constant*: `COMPARTMENT_ID`



## winapi::shared::ntdef::DOUBLE

*Type Alias*: `ctypes::c_double`



## winapi::shared::ntdef::DWORDLONG

*Type Alias*: `ULONGLONG`



## winapi::shared::ntdef::DataCenter

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::ERROR_SEVERITY_ERROR

*Constant*: `ULONG`



## winapi::shared::ntdef::ERROR_SEVERITY_INFORMATIONAL

*Constant*: `ULONG`



## winapi::shared::ntdef::ERROR_SEVERITY_SUCCESS

*Constant*: `ULONG`



## winapi::shared::ntdef::ERROR_SEVERITY_WARNING

*Constant*: `ULONG`



## winapi::shared::ntdef::EVENT_TYPE

*Type Alias*: `u32`



## winapi::shared::ntdef::EmbeddedNT

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::EmbeddedRestricted

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::Enterprise

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::FALSE

*Constant*: `BOOLEAN`



## winapi::shared::ntdef::FCHAR

*Type Alias*: `UCHAR`



## winapi::shared::ntdef::FLOAT128

*Struct*

**Fields:**
- `LowPart: ctypes::__int64`
- `HighPart: ctypes::__int64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FLOAT128`



## winapi::shared::ntdef::FLONG

*Type Alias*: `ULONG`



## winapi::shared::ntdef::FSHORT

*Type Alias*: `USHORT`



## winapi::shared::ntdef::GROUP_AFFINITY

*Struct*

**Fields:**
- `Mask: shared::basetsd::KAFFINITY`
- `Group: USHORT`
- `Reserved: [USHORT; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GROUP_AFFINITY`



## winapi::shared::ntdef::HANDLE

*Type Alias*: `*mut ctypes::c_void`



## winapi::shared::ntdef::HRESULT

*Type Alias*: `ctypes::c_long`



## winapi::shared::ntdef::INT

*Type Alias*: `ctypes::c_int`



## winapi::shared::ntdef::InitializeObjectAttributes

*Function*

```rust
fn InitializeObjectAttributes(p: POBJECT_ATTRIBUTES, n: PUNICODE_STRING, a: ULONG, r: HANDLE, s: PVOID)
```



## winapi::shared::ntdef::KIRQL

*Type Alias*: `UCHAR`



## winapi::shared::ntdef::LANGID

*Type Alias*: `USHORT`



## winapi::shared::ntdef::LANGIDFROMLCID

*Function*

```rust
fn LANGIDFROMLCID(lcid: LCID) -> LANGID
```



## winapi::shared::ntdef::LANG_AFRIKAANS

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ALBANIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ALSATIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_AMHARIC

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ARABIC

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ARMENIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ASSAMESE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_AZERBAIJANI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_AZERI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_BANGLA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_BASHKIR

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_BASQUE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_BELARUSIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_BENGALI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_BOSNIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_BOSNIAN_NEUTRAL

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_BRETON

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_BULGARIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_CATALAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_CENTRAL_KURDISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_CHEROKEE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_CHINESE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_CHINESE_SIMPLIFIED

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_CHINESE_TRADITIONAL

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_CORSICAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_CROATIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_CZECH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_DANISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_DARI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_DIVEHI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_DUTCH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ENGLISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ESTONIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_FAEROESE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_FARSI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_FILIPINO

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_FINNISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_FRENCH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_FRISIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_FULAH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_GALICIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_GEORGIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_GERMAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_GREEK

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_GREENLANDIC

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_GUJARATI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_HAUSA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_HAWAIIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_HEBREW

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_HINDI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_HUNGARIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ICELANDIC

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_IGBO

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_INDONESIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_INUKTITUT

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_INVARIANT

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_IRISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ITALIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_JAPANESE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_KANNADA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_KASHMIRI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_KAZAK

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_KHMER

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_KICHE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_KINYARWANDA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_KONKANI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_KOREAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_KYRGYZ

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_LAO

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_LATVIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_LITHUANIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_LOWER_SORBIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_LUXEMBOURGISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MACEDONIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MALAY

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MALAYALAM

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MALTESE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MANIPURI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MAORI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MAPUDUNGUN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MARATHI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MOHAWK

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_MONGOLIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_NEPALI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_NEUTRAL

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_NORWEGIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_OCCITAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ODIA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ORIYA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_PASHTO

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_PERSIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_POLISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_PORTUGUESE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_PULAR

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_PUNJABI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_QUECHUA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ROMANIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ROMANSH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_RUSSIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SAKHA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SAMI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SANSKRIT

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SCOTTISH_GAELIC

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SERBIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SERBIAN_NEUTRAL

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SINDHI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SINHALESE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SLOVAK

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SLOVENIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SOTHO

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SPANISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SWAHILI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SWEDISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SYRIAC

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_SYSTEM_DEFAULT

*Constant*: `LANGID`



## winapi::shared::ntdef::LANG_TAJIK

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TAMAZIGHT

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TAMIL

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TATAR

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TELUGU

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_THAI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TIBETAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TIGRIGNA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TIGRINYA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TSWANA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TURKISH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_TURKMEN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_UIGHUR

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_UKRAINIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_UPPER_SORBIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_URDU

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_USER_DEFAULT

*Constant*: `LANGID`



## winapi::shared::ntdef::LANG_UZBEK

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_VALENCIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_VIETNAMESE

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_WELSH

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_WOLOF

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_XHOSA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_YAKUT

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_YI

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_YORUBA

*Constant*: `USHORT`



## winapi::shared::ntdef::LANG_ZULU

*Constant*: `USHORT`



## winapi::shared::ntdef::LARGE_INTEGER

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s(self: &Self) -> &LARGE_INTEGER_s`
- `fn s_mut(self: & mut Self) -> & mut LARGE_INTEGER_s`
- `fn u(self: &Self) -> &LARGE_INTEGER_u`
- `fn u_mut(self: & mut Self) -> & mut LARGE_INTEGER_u`
- `fn QuadPart(self: &Self) -> &LONGLONG`
- `fn QuadPart_mut(self: & mut Self) -> & mut LONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LARGE_INTEGER`



## winapi::shared::ntdef::LARGE_INTEGER_s

*Struct*

**Fields:**
- `LowPart: ULONG`
- `HighPart: LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LARGE_INTEGER_s`



## winapi::shared::ntdef::LARGE_INTEGER_u

*Struct*

**Fields:**
- `LowPart: ULONG`
- `HighPart: LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LARGE_INTEGER_u`



## winapi::shared::ntdef::LCID

*Type Alias*: `ULONG`



## winapi::shared::ntdef::LIST_ENTRY

*Struct*

**Fields:**
- `Flink: *mut LIST_ENTRY`
- `Blink: *mut LIST_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LIST_ENTRY`



## winapi::shared::ntdef::LIST_ENTRY32

*Struct*

**Fields:**
- `Flink: ULONG`
- `Blink: ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LIST_ENTRY32`



## winapi::shared::ntdef::LIST_ENTRY64

*Struct*

**Fields:**
- `Flink: ULONGLONG`
- `Blink: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LIST_ENTRY64`



## winapi::shared::ntdef::LOCALE_CUSTOM_DEFAULT

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_CUSTOM_UI_DEFAULT

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_CUSTOM_UNSPECIFIED

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_INVARIANT

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_NAME_MAX_LENGTH

*Constant*: `usize`



## winapi::shared::ntdef::LOCALE_NEUTRAL

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_SYSTEM_DEFAULT

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_TRANSIENT_KEYBOARD1

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_TRANSIENT_KEYBOARD2

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_TRANSIENT_KEYBOARD3

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_TRANSIENT_KEYBOARD4

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_UNASSIGNED_LCID

*Constant*: `LCID`



## winapi::shared::ntdef::LOCALE_USER_DEFAULT

*Constant*: `LCID`



## winapi::shared::ntdef::LOGICAL

*Type Alias*: `ULONG`



## winapi::shared::ntdef::LONG

*Type Alias*: `ctypes::c_long`



## winapi::shared::ntdef::LONGLONG

*Type Alias*: `ctypes::__int64`



## winapi::shared::ntdef::LPCCH

*Type Alias*: `*const CHAR`



## winapi::shared::ntdef::LPCH

*Type Alias*: `*mut CHAR`



## winapi::shared::ntdef::LPCSTR

*Type Alias*: `*const CHAR`



## winapi::shared::ntdef::LPCUWCHAR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::LPCUWSTR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::LPCWCH

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::LPCWCHAR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::LPCWSTR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::LPSTR

*Type Alias*: `*mut CHAR`



## winapi::shared::ntdef::LPTSTR

*Type Alias*: `LPSTR`



## winapi::shared::ntdef::LPUWSTR

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::LPWCH

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::LPWSTR

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::LUID

*Struct*

**Fields:**
- `LowPart: ULONG`
- `HighPart: LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> LUID`



## winapi::shared::ntdef::ListEntry32To64

*Function*

```rust
fn ListEntry32To64(l32: PLIST_ENTRY32, l64: PLIST_ENTRY64)
```



## winapi::shared::ntdef::ListEntry64To32

*Function*

```rust
fn ListEntry64To32(l64: PLIST_ENTRY64, l32: PLIST_ENTRY32)
```



## winapi::shared::ntdef::MAKELANGID

*Function*

```rust
fn MAKELANGID(p: USHORT, s: USHORT) -> LANGID
```



## winapi::shared::ntdef::MAKELCID

*Function*

```rust
fn MAKELCID(lgid: LANGID, srtid: USHORT) -> LCID
```



## winapi::shared::ntdef::MAKESORTLCID

*Function*

```rust
fn MAKESORTLCID(lgid: LANGID, srtid: USHORT, ver: USHORT) -> LCID
```



## winapi::shared::ntdef::MAXCHAR

*Constant*: `CHAR`



## winapi::shared::ntdef::MAXIMUM_PROCESSORS

*Constant*: `UCHAR`



## winapi::shared::ntdef::MAXIMUM_PROC_PER_GROUP

*Constant*: `UCHAR`



## winapi::shared::ntdef::MAXLONG

*Constant*: `LONG`



## winapi::shared::ntdef::MAXLONGLONG

*Constant*: `LONGLONG`



## winapi::shared::ntdef::MAXSHORT

*Constant*: `SHORT`



## winapi::shared::ntdef::MAXUCHAR

*Constant*: `UCHAR`



## winapi::shared::ntdef::MAXULONG

*Constant*: `ULONG`



## winapi::shared::ntdef::MAXUSHORT

*Constant*: `USHORT`



## winapi::shared::ntdef::MAX_NATURAL_ALIGNMENT

*Constant*: `usize`



## winapi::shared::ntdef::MAX_UCSCHAR

*Constant*: `UCSCHAR`



## winapi::shared::ntdef::MEMORY_ALLOCATION_ALIGNMENT

*Constant*: `usize`



## winapi::shared::ntdef::MINCHAR

*Constant*: `CHAR`



## winapi::shared::ntdef::MINLONG

*Constant*: `LONG`



## winapi::shared::ntdef::MINSHORT

*Constant*: `SHORT`



## winapi::shared::ntdef::MIN_UCSCHAR

*Constant*: `UCSCHAR`



## winapi::shared::ntdef::MaxSuiteType

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::NLS_VALID_LOCALE_MASK

*Constant*: `ULONG`



## winapi::shared::ntdef::NPSTR

*Type Alias*: `*mut CHAR`



## winapi::shared::ntdef::NTSTATUS

*Type Alias*: `LONG`



## winapi::shared::ntdef::NT_ERROR

*Function*

```rust
fn NT_ERROR(Status: NTSTATUS) -> bool
```



## winapi::shared::ntdef::NT_INFORMATION

*Function*

```rust
fn NT_INFORMATION(Status: NTSTATUS) -> bool
```



## winapi::shared::ntdef::NT_PRODUCT_TYPE

*Type Alias*: `u32`



## winapi::shared::ntdef::NT_SUCCESS

*Function*

```rust
fn NT_SUCCESS(Status: NTSTATUS) -> bool
```



## winapi::shared::ntdef::NT_WARNING

*Function*

```rust
fn NT_WARNING(Status: NTSTATUS) -> bool
```



## winapi::shared::ntdef::NULL

*Constant*: `PVOID`



## winapi::shared::ntdef::NULL64

*Constant*: `PVOID64`



## winapi::shared::ntdef::NWPSTR

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::NotificationEvent

*Constant*: `EVENT_TYPE`



## winapi::shared::ntdef::NotificationTimer

*Constant*: `TIMER_TYPE`



## winapi::shared::ntdef::NtProductLanManNt

*Constant*: `NT_PRODUCT_TYPE`



## winapi::shared::ntdef::NtProductServer

*Constant*: `NT_PRODUCT_TYPE`



## winapi::shared::ntdef::NtProductWinNt

*Constant*: `NT_PRODUCT_TYPE`



## winapi::shared::ntdef::OBJECTID

*Struct*

**Fields:**
- `Lineage: shared::guiddef::GUID`
- `Uniquifier: ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECTID`



## winapi::shared::ntdef::OBJECT_ATTRIBUTES

*Struct*

**Fields:**
- `Length: ULONG`
- `RootDirectory: HANDLE`
- `ObjectName: PUNICODE_STRING`
- `Attributes: ULONG`
- `SecurityDescriptor: PVOID`
- `SecurityQualityOfService: PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_ATTRIBUTES`



## winapi::shared::ntdef::OBJECT_ATTRIBUTES32

*Struct*

**Fields:**
- `Length: ULONG`
- `RootDirectory: ULONG`
- `ObjectName: ULONG`
- `Attributes: ULONG`
- `SecurityDescriptor: ULONG`
- `SecurityQualityOfService: ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_ATTRIBUTES32`



## winapi::shared::ntdef::OBJECT_ATTRIBUTES64

*Struct*

**Fields:**
- `Length: ULONG`
- `RootDirectory: shared::basetsd::ULONG64`
- `ObjectName: shared::basetsd::ULONG64`
- `Attributes: ULONG`
- `SecurityDescriptor: shared::basetsd::ULONG64`
- `SecurityQualityOfService: shared::basetsd::ULONG64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> OBJECT_ATTRIBUTES64`



## winapi::shared::ntdef::OBJ_CASE_INSENSITIVE

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_DONT_REPARSE

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_EXCLUSIVE

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_FORCE_ACCESS_CHECK

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_HANDLE_TAGBITS

*Constant*: `usize`



## winapi::shared::ntdef::OBJ_IGNORE_IMPERSONATED_DEVICEMAP

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_INHERIT

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_KERNEL_HANDLE

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_OPENIF

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_OPENLINK

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_PERMANENT

*Constant*: `ULONG`



## winapi::shared::ntdef::OBJ_VALID_ATTRIBUTES

*Constant*: `ULONG`



## winapi::shared::ntdef::OEM_STRING

*Type Alias*: `STRING`



## winapi::shared::ntdef::PANSI_STRING

*Type Alias*: `PSTRING`



## winapi::shared::ntdef::PANSI_STRING32

*Type Alias*: `*mut ANSI_STRING32`



## winapi::shared::ntdef::PANSI_STRING64

*Type Alias*: `*mut ANSI_STRING64`



## winapi::shared::ntdef::PBOOLEAN

*Type Alias*: `*mut BOOLEAN`



## winapi::shared::ntdef::PCANSI_STRING

*Type Alias*: `PSTRING`



## winapi::shared::ntdef::PCCH

*Type Alias*: `*const CHAR`



## winapi::shared::ntdef::PCCHAR

*Type Alias*: `*mut CCHAR`



## winapi::shared::ntdef::PCH

*Type Alias*: `*mut CHAR`



## winapi::shared::ntdef::PCHAR

*Type Alias*: `*mut CHAR`



## winapi::shared::ntdef::PCLONG

*Type Alias*: `*mut CLONG`



## winapi::shared::ntdef::PCNTSTATUS

*Type Alias*: `*const NTSTATUS`



## winapi::shared::ntdef::PCNZCH

*Type Alias*: `*const CHAR`



## winapi::shared::ntdef::PCNZWCH

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::PCOBJECT_ATTRIBUTES

*Type Alias*: `*const OBJECT_ATTRIBUTES`



## winapi::shared::ntdef::PCOBJECT_ATTRIBUTES32

*Type Alias*: `*const OBJECT_ATTRIBUTES32`



## winapi::shared::ntdef::PCOBJECT_ATTRIBUTES64

*Type Alias*: `*const OBJECT_ATTRIBUTES64`



## winapi::shared::ntdef::PCOEM_STRING

*Type Alias*: `*const STRING`



## winapi::shared::ntdef::PCOMPARTMENT_ID

*Type Alias*: `*mut COMPARTMENT_ID`



## winapi::shared::ntdef::PCSCHAR

*Type Alias*: `*const SCHAR`



## winapi::shared::ntdef::PCSHORT

*Type Alias*: `*mut CSHORT`



## winapi::shared::ntdef::PCSTR

*Type Alias*: `*const CHAR`



## winapi::shared::ntdef::PCSTRING

*Type Alias*: `*mut CSTRING`



## winapi::shared::ntdef::PCSZ

*Type Alias*: `*const ctypes::c_char`



## winapi::shared::ntdef::PCUCHAR

*Type Alias*: `*const UCHAR`



## winapi::shared::ntdef::PCUCSCHAR

*Type Alias*: `*const UCSCHAR`



## winapi::shared::ntdef::PCUCSSTR

*Type Alias*: `*const UCSCHAR`



## winapi::shared::ntdef::PCULONG

*Type Alias*: `*const ULONG`



## winapi::shared::ntdef::PCUNICODE_STRING

*Type Alias*: `*const UNICODE_STRING`



## winapi::shared::ntdef::PCUNZWCH

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::PCUQUAD

*Type Alias*: `*const UQUAD`



## winapi::shared::ntdef::PCUSHORT

*Type Alias*: `*const USHORT`



## winapi::shared::ntdef::PCUUCSCHAR

*Type Alias*: `*const UCSCHAR`



## winapi::shared::ntdef::PCUUCSSTR

*Type Alias*: `*const UCSCHAR`



## winapi::shared::ntdef::PCUWCHAR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::PCUWSTR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::PCUZZWSTR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::PCWCH

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::PCWCHAR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::PCWNF_STATE_NAME

*Type Alias*: `*const WNF_STATE_NAME`



## winapi::shared::ntdef::PCWSTR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::PCZPCSTR

*Type Alias*: `*const PCSTR`



## winapi::shared::ntdef::PCZPCWSTR

*Type Alias*: `*const PCWSTR`



## winapi::shared::ntdef::PCZPSTR

*Type Alias*: `*const PSTR`



## winapi::shared::ntdef::PCZPWSTR

*Type Alias*: `*const PWSTR`



## winapi::shared::ntdef::PCZZSTR

*Type Alias*: `*const CHAR`



## winapi::shared::ntdef::PCZZWSTR

*Type Alias*: `*const WCHAR`



## winapi::shared::ntdef::PDWORDLONG

*Type Alias*: `*mut DWORDLONG`



## winapi::shared::ntdef::PFLOAT128

*Type Alias*: `*mut FLOAT128`



## winapi::shared::ntdef::PGROUP_AFFINITY

*Type Alias*: `*mut GROUP_AFFINITY`



## winapi::shared::ntdef::PHANDLE

*Type Alias*: `*mut HANDLE`



## winapi::shared::ntdef::PHYSICAL_ADDRESS

*Type Alias*: `LARGE_INTEGER`



## winapi::shared::ntdef::PKIRQL

*Type Alias*: `*mut KIRQL`



## winapi::shared::ntdef::PLARGE_INTEGER

*Type Alias*: `*mut LARGE_INTEGER`



## winapi::shared::ntdef::PLCID

*Type Alias*: `PULONG`



## winapi::shared::ntdef::PLIST_ENTRY

*Type Alias*: `*mut LIST_ENTRY`



## winapi::shared::ntdef::PLIST_ENTRY32

*Type Alias*: `*mut LIST_ENTRY32`



## winapi::shared::ntdef::PLIST_ENTRY64

*Type Alias*: `*mut LIST_ENTRY64`



## winapi::shared::ntdef::PLOGICAL

*Type Alias*: `*mut ULONG`



## winapi::shared::ntdef::PLONG

*Type Alias*: `*mut LONG`



## winapi::shared::ntdef::PLONGLONG

*Type Alias*: `*mut LONGLONG`



## winapi::shared::ntdef::PLUID

*Type Alias*: `*mut LUID`



## winapi::shared::ntdef::PNTSTATUS

*Type Alias*: `*mut NTSTATUS`



## winapi::shared::ntdef::PNT_PRODUCT_TYPE

*Type Alias*: `*mut NT_PRODUCT_TYPE`



## winapi::shared::ntdef::PNZCH

*Type Alias*: `*mut CHAR`



## winapi::shared::ntdef::PNZWCH

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::POBJECT_ATTRIBUTES

*Type Alias*: `*mut OBJECT_ATTRIBUTES`



## winapi::shared::ntdef::POBJECT_ATTRIBUTES32

*Type Alias*: `*mut OBJECT_ATTRIBUTES32`



## winapi::shared::ntdef::POBJECT_ATTRIBUTES64

*Type Alias*: `*mut OBJECT_ATTRIBUTES64`



## winapi::shared::ntdef::POEM_STRING

*Type Alias*: `PSTRING`



## winapi::shared::ntdef::PPHYSICAL_ADDRESS

*Type Alias*: `*mut PHYSICAL_ADDRESS`



## winapi::shared::ntdef::PPROCESSOR_NUMBER

*Type Alias*: `*mut PROCESSOR_NUMBER`



## winapi::shared::ntdef::PQUAD

*Type Alias*: `*mut QUAD`



## winapi::shared::ntdef::PRIMARYLANGID

*Function*

```rust
fn PRIMARYLANGID(lgid: LANGID) -> USHORT
```



## winapi::shared::ntdef::PRLIST_ENTRY

*Type Alias*: `*mut LIST_ENTRY`



## winapi::shared::ntdef::PROCESSOR_NUMBER

*Struct*

**Fields:**
- `Group: USHORT`
- `Number: UCHAR`
- `Reserved: UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> PROCESSOR_NUMBER`



## winapi::shared::ntdef::PRODUCT_ARM64_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_AZURE_NANO_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_AZURE_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_BUSINESS

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_BUSINESS_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CLOUD_HOST_INFRASTRUCTURE_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CLOUD_STORAGE_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CLUSTER_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CLUSTER_SERVER_V

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CONNECTED_CAR

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CORE_ARM

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CORE_CONNECTED

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CORE_CONNECTED_COUNTRYSPECIFIC

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CORE_CONNECTED_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CORE_CONNECTED_SINGLELANGUAGE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CORE_COUNTRYSPECIFIC

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CORE_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_CORE_SINGLELANGUAGE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_DATACENTER_A_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_DATACENTER_EVALUATION_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_DATACENTER_EVALUATION_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_DATACENTER_NANO_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_DATACENTER_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_DATACENTER_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_DATACENTER_SERVER_CORE_V

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_DATACENTER_SERVER_V

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_DATACENTER_WS_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EDUCATION

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EDUCATION_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_A

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_AUTOMOTIVE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_E

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_EVAL

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_E_EVAL

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_INDUSTRY

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_INDUSTRY_A

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_INDUSTRY_A_E

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_INDUSTRY_E

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_INDUSTRY_EVAL

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_EMBEDDED_INDUSTRY_E_EVAL

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_E

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_EVALUATION

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_N_EVALUATION

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_S

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_SERVER_CORE_V

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_SERVER_IA64

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_SERVER_V

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_SUBSCRIPTION

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_SUBSCRIPTION_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_S_EVALUATION

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_S_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ENTERPRISE_S_N_EVALUATION

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ESSENTIALBUSINESS_SERVER_ADDL

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ESSENTIALBUSINESS_SERVER_ADDLSVC

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ESSENTIALBUSINESS_SERVER_MGMT

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ESSENTIALBUSINESS_SERVER_MGMTSVC

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HOLOGRAPHIC

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HOME_BASIC

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HOME_BASIC_E

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HOME_BASIC_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HOME_PREMIUM

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HOME_PREMIUM_E

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HOME_PREMIUM_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HOME_PREMIUM_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HOME_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_HYPERV

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_INDUSTRY_HANDHELD

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_IOTUAP

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_MEDIUMBUSINESS_SERVER_MANAGEMENT

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_MEDIUMBUSINESS_SERVER_MESSAGING

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_MEDIUMBUSINESS_SERVER_SECURITY

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_MOBILE_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_MULTIPOINT_PREMIUM_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_MULTIPOINT_STANDARD_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_NANO_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PPI_PRO

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PROFESSIONAL

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PROFESSIONAL_E

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PROFESSIONAL_EMBEDDED

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PROFESSIONAL_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PROFESSIONAL_S

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PROFESSIONAL_STUDENT

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PROFESSIONAL_STUDENT_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PROFESSIONAL_S_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PROFESSIONAL_WMC

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PRO_CHINA

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PRO_FOR_EDUCATION

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PRO_FOR_EDUCATION_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PRO_SINGLE_LANGUAGE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PRO_WORKSTATION

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_PRO_WORKSTATION_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SB_SOLUTION_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SB_SOLUTION_SERVER_EM

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SERVER_FOR_SB_SOLUTIONS

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SERVER_FOR_SB_SOLUTIONS_EM

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SERVER_FOR_SMALLBUSINESS

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SERVER_FOR_SMALLBUSINESS_V

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SERVER_FOUNDATION

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SMALLBUSINESS_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SMALLBUSINESS_SERVER_PREMIUM

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SMALLBUSINESS_SERVER_PREMIUM_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SOLUTION_EMBEDDEDSERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_SOLUTION_EMBEDDEDSERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_A_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_EVALUATION_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_EVALUATION_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_NANO_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_SERVER_CORE_V

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_SERVER_SOLUTIONS

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_SERVER_SOLUTIONS_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_SERVER_V

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STANDARD_WS_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STARTER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STARTER_E

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STARTER_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_ENTERPRISE_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_ENTERPRISE_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_EXPRESS_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_EXPRESS_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_STANDARD_EVALUATION_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_STANDARD_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_STANDARD_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_WORKGROUP_EVALUATION_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_WORKGROUP_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_STORAGE_WORKGROUP_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_THINPC

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ULTIMATE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ULTIMATE_E

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_ULTIMATE_N

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_UNDEFINED

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_UNLICENSED

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_UTILITY_VM

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_WEB_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::PRODUCT_WEB_SERVER_CORE

*Constant*: `ULONG`



## winapi::shared::ntdef::PRTL_BALANCED_NODE

*Type Alias*: `*mut RTL_BALANCED_NODE`



## winapi::shared::ntdef::PRTL_REFERENCE_COUNT

*Type Alias*: `*mut RTL_REFERENCE_COUNT`



## winapi::shared::ntdef::PSCHAR

*Type Alias*: `*mut SCHAR`



## winapi::shared::ntdef::PSHORT

*Type Alias*: `*mut SHORT`



## winapi::shared::ntdef::PSINGLE_LIST_ENTRY

*Type Alias*: `*mut SINGLE_LIST_ENTRY`



## winapi::shared::ntdef::PSINGLE_LIST_ENTRY32

*Type Alias*: `*mut SINGLE_LIST_ENTRY32`



## winapi::shared::ntdef::PSTR

*Type Alias*: `*mut CHAR`



## winapi::shared::ntdef::PSTRING

*Type Alias*: `*mut STRING`



## winapi::shared::ntdef::PSTRING32

*Type Alias*: `*mut STRING32`



## winapi::shared::ntdef::PSTRING64

*Type Alias*: `*mut STRING64`



## winapi::shared::ntdef::PSZ

*Type Alias*: `*mut CHAR`



## winapi::shared::ntdef::PTIME

*Type Alias*: `*mut TIME`



## winapi::shared::ntdef::PUCHAR

*Type Alias*: `*mut UCHAR`



## winapi::shared::ntdef::PUCSCHAR

*Type Alias*: `*mut UCSCHAR`



## winapi::shared::ntdef::PUCSSTR

*Type Alias*: `*mut UCSCHAR`



## winapi::shared::ntdef::PULARGE_INTEGER

*Type Alias*: `*mut ULARGE_INTEGER`



## winapi::shared::ntdef::PULONG

*Type Alias*: `*mut ULONG`



## winapi::shared::ntdef::PULONGLONG

*Type Alias*: `*mut ULONGLONG`



## winapi::shared::ntdef::PUNICODE_STRING

*Type Alias*: `*mut UNICODE_STRING`



## winapi::shared::ntdef::PUNICODE_STRING32

*Type Alias*: `*mut UNICODE_STRING32`



## winapi::shared::ntdef::PUNICODE_STRING64

*Type Alias*: `*mut UNICODE_STRING64`



## winapi::shared::ntdef::PUNZWCH

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::PUQUAD

*Type Alias*: `*mut UQUAD`



## winapi::shared::ntdef::PUSHORT

*Type Alias*: `*mut USHORT`



## winapi::shared::ntdef::PUUCSCHAR

*Type Alias*: `*mut UCSCHAR`



## winapi::shared::ntdef::PUUCSSTR

*Type Alias*: `*mut UCSCHAR`



## winapi::shared::ntdef::PUWSTR

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::PUZZWSTR

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::PVOID

*Type Alias*: `*mut ctypes::c_void`



## winapi::shared::ntdef::PVOID64

*Type Alias*: `u64`



## winapi::shared::ntdef::PWCH

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::PWCHAR

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::PWNF_STATE_NAME

*Type Alias*: `*mut WNF_STATE_NAME`



## winapi::shared::ntdef::PWSTR

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::PZPCSTR

*Type Alias*: `*mut PCSTR`



## winapi::shared::ntdef::PZPCWSTR

*Type Alias*: `*mut PCWSTR`



## winapi::shared::ntdef::PZPSTR

*Type Alias*: `*mut PSTR`



## winapi::shared::ntdef::PZPWSTR

*Type Alias*: `*mut PWSTR`



## winapi::shared::ntdef::PZZSTR

*Type Alias*: `*mut CHAR`



## winapi::shared::ntdef::PZZWSTR

*Type Alias*: `*mut WCHAR`



## winapi::shared::ntdef::Personal

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::PhoneNT

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::QUAD

*Struct*

**Fields:**
- `UseThisFieldToCopy: ctypes::__int64`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> QUAD`



## winapi::shared::ntdef::RTL_BALANCED_NODE

*Struct*

**Fields:**
- `u: RTL_BALANCED_NODE_u`
- `ParentValue: shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BALANCED_NODE`



## winapi::shared::ntdef::RTL_BALANCED_NODE_GET_PARENT_POINTER

*Function*

```rust
fn RTL_BALANCED_NODE_GET_PARENT_POINTER(Node: PRTL_BALANCED_NODE) -> PRTL_BALANCED_NODE
```



## winapi::shared::ntdef::RTL_BALANCED_NODE_RESERVED_PARENT_MASK

*Constant*: `shared::basetsd::ULONG_PTR`



## winapi::shared::ntdef::RTL_BALANCED_NODE_s

*Struct*

**Fields:**
- `Left: *mut RTL_BALANCED_NODE`
- `Right: *mut RTL_BALANCED_NODE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BALANCED_NODE_s`



## winapi::shared::ntdef::RTL_BALANCED_NODE_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Children(self: &Self) -> &[*mut RTL_BALANCED_NODE; 2]`
- `fn Children_mut(self: & mut Self) -> & mut [*mut RTL_BALANCED_NODE; 2]`
- `fn s(self: &Self) -> &RTL_BALANCED_NODE_s`
- `fn s_mut(self: & mut Self) -> & mut RTL_BALANCED_NODE_s`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> RTL_BALANCED_NODE_u`



## winapi::shared::ntdef::RTL_REFERENCE_COUNT

*Type Alias*: `shared::basetsd::LONG_PTR`



## winapi::shared::ntdef::RTL_STRING_LENGTH_TYPE

*Type Alias*: `USHORT`



## winapi::shared::ntdef::SCHAR

*Type Alias*: `ctypes::c_schar`



## winapi::shared::ntdef::SECURITY_STATUS

*Type Alias*: `ctypes::c_long`



## winapi::shared::ntdef::SHORT

*Type Alias*: `ctypes::c_short`



## winapi::shared::ntdef::SINGLE_LIST_ENTRY

*Struct*

**Fields:**
- `Next: *mut SINGLE_LIST_ENTRY`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SINGLE_LIST_ENTRY`



## winapi::shared::ntdef::SINGLE_LIST_ENTRY32

*Struct*

**Fields:**
- `Next: ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> SINGLE_LIST_ENTRY32`



## winapi::shared::ntdef::SORTIDFROMLCID

*Function*

```rust
fn SORTIDFROMLCID(lcid: LCID) -> USHORT
```



## winapi::shared::ntdef::SORTVERSIONFROMLCID

*Function*

```rust
fn SORTVERSIONFROMLCID(lcid: LCID) -> USHORT
```



## winapi::shared::ntdef::SORT_CHINESE_BIG5

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_CHINESE_BOPOMOFO

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_CHINESE_PRC

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_CHINESE_PRCP

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_CHINESE_RADICALSTROKE

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_CHINESE_UNICODE

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_DEFAULT

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_GEORGIAN_MODERN

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_GEORGIAN_TRADITIONAL

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_GERMAN_PHONE_BOOK

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_HUNGARIAN_DEFAULT

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_HUNGARIAN_TECHNICAL

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_INVARIANT_MATH

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_JAPANESE_RADICALSTROKE

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_JAPANESE_UNICODE

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_JAPANESE_XJIS

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_KOREAN_KSC

*Constant*: `USHORT`



## winapi::shared::ntdef::SORT_KOREAN_UNICODE

*Constant*: `USHORT`



## winapi::shared::ntdef::STRING

*Struct*

**Fields:**
- `Length: USHORT`
- `MaximumLength: USHORT`
- `Buffer: PCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> STRING`



## winapi::shared::ntdef::STRING32

*Struct*

**Fields:**
- `Length: USHORT`
- `MaximumLength: USHORT`
- `Buffer: ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> STRING32`



## winapi::shared::ntdef::STRING64

*Struct*

**Fields:**
- `Length: USHORT`
- `MaximumLength: USHORT`
- `Buffer: ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> STRING64`



## winapi::shared::ntdef::SUBLANGID

*Function*

```rust
fn SUBLANGID(lgid: LANGID) -> USHORT
```



## winapi::shared::ntdef::SUBLANG_AFRIKAANS_SOUTH_AFRICA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ALBANIAN_ALBANIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ALSATIAN_FRANCE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_AMHARIC_ETHIOPIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_ALGERIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_BAHRAIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_EGYPT

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_IRAQ

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_JORDAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_KUWAIT

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_LEBANON

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_LIBYA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_MOROCCO

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_OMAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_QATAR

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_SAUDI_ARABIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_SYRIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_TUNISIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_UAE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARABIC_YEMEN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ARMENIAN_ARMENIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ASSAMESE_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_AZERBAIJANI_AZERBAIJAN_CYRILLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_AZERBAIJANI_AZERBAIJAN_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_AZERI_CYRILLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_AZERI_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BANGLA_BANGLADESH

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BANGLA_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BASHKIR_RUSSIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BASQUE_BASQUE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BELARUSIAN_BELARUS

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BENGALI_BANGLADESH

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BENGALI_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BOSNIAN_BOSNIA_HERZEGOVINA_CYRILLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BOSNIAN_BOSNIA_HERZEGOVINA_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BRETON_FRANCE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_BULGARIAN_BULGARIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CATALAN_CATALAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CENTRAL_KURDISH_IRAQ

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CHEROKEE_CHEROKEE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CHINESE_HONGKONG

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CHINESE_MACAU

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CHINESE_SIMPLIFIED

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CHINESE_SINGAPORE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CHINESE_TRADITIONAL

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CORSICAN_FRANCE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CROATIAN_BOSNIA_HERZEGOVINA_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CROATIAN_CROATIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CUSTOM_DEFAULT

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CUSTOM_UNSPECIFIED

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_CZECH_CZECH_REPUBLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_DANISH_DENMARK

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_DARI_AFGHANISTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_DEFAULT

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_DIVEHI_MALDIVES

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_DUTCH

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_DUTCH_BELGIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_AUS

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_BELIZE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_CAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_CARIBBEAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_EIRE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_JAMAICA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_MALAYSIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_NZ

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_PHILIPPINES

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_SINGAPORE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_SOUTH_AFRICA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_TRINIDAD

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_UK

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_US

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ENGLISH_ZIMBABWE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ESTONIAN_ESTONIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FAEROESE_FAROE_ISLANDS

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FILIPINO_PHILIPPINES

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FINNISH_FINLAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FRENCH

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FRENCH_BELGIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FRENCH_CANADIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FRENCH_LUXEMBOURG

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FRENCH_MONACO

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FRENCH_SWISS

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FRISIAN_NETHERLANDS

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_FULAH_SENEGAL

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GALICIAN_GALICIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GEORGIAN_GEORGIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GERMAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GERMAN_AUSTRIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GERMAN_LIECHTENSTEIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GERMAN_LUXEMBOURG

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GERMAN_SWISS

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GREEK_GREECE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GREENLANDIC_GREENLAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_GUJARATI_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_HAUSA_NIGERIA_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_HAWAIIAN_US

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_HEBREW_ISRAEL

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_HINDI_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_HUNGARIAN_HUNGARY

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ICELANDIC_ICELAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_IGBO_NIGERIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_INDONESIAN_INDONESIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_INUKTITUT_CANADA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_INUKTITUT_CANADA_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_IRISH_IRELAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ITALIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ITALIAN_SWISS

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_JAPANESE_JAPAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KANNADA_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KASHMIRI_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KASHMIRI_SASIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KAZAK_KAZAKHSTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KHMER_CAMBODIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KICHE_GUATEMALA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KINYARWANDA_RWANDA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KONKANI_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KOREAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_KYRGYZ_KYRGYZSTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_LAO_LAO

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_LATVIAN_LATVIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_LITHUANIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_LOWER_SORBIAN_GERMANY

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_LUXEMBOURGISH_LUXEMBOURG

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MACEDONIAN_MACEDONIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MALAYALAM_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MALAY_BRUNEI_DARUSSALAM

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MALAY_MALAYSIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MALTESE_MALTA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MAORI_NEW_ZEALAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MAPUDUNGUN_CHILE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MARATHI_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MOHAWK_MOHAWK

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MONGOLIAN_CYRILLIC_MONGOLIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_MONGOLIAN_PRC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_NEPALI_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_NEPALI_NEPAL

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_NEUTRAL

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_NORWEGIAN_BOKMAL

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_NORWEGIAN_NYNORSK

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_OCCITAN_FRANCE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ODIA_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ORIYA_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_PASHTO_AFGHANISTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_PERSIAN_IRAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_POLISH_POLAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_PORTUGUESE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_PORTUGUESE_BRAZILIAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_PULAR_SENEGAL

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_PUNJABI_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_PUNJABI_PAKISTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_QUECHUA_BOLIVIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_QUECHUA_ECUADOR

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_QUECHUA_PERU

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ROMANIAN_ROMANIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ROMANSH_SWITZERLAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_RUSSIAN_RUSSIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAKHA_RUSSIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAMI_INARI_FINLAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAMI_LULE_NORWAY

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAMI_LULE_SWEDEN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAMI_NORTHERN_FINLAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAMI_NORTHERN_NORWAY

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAMI_NORTHERN_SWEDEN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAMI_SKOLT_FINLAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAMI_SOUTHERN_NORWAY

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SAMI_SOUTHERN_SWEDEN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SANSKRIT_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SCOTTISH_GAELIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SERBIAN_BOSNIA_HERZEGOVINA_CYRILLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SERBIAN_BOSNIA_HERZEGOVINA_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SERBIAN_CROATIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SERBIAN_CYRILLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SERBIAN_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SERBIAN_MONTENEGRO_CYRILLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SERBIAN_MONTENEGRO_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SERBIAN_SERBIA_CYRILLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SERBIAN_SERBIA_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SINDHI_AFGHANISTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SINDHI_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SINDHI_PAKISTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SINHALESE_SRI_LANKA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SLOVAK_SLOVAKIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SLOVENIAN_SLOVENIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SOTHO_NORTHERN_SOUTH_AFRICA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_ARGENTINA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_BOLIVIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_CHILE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_COLOMBIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_COSTA_RICA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_DOMINICAN_REPUBLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_ECUADOR

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_EL_SALVADOR

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_GUATEMALA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_HONDURAS

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_MEXICAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_MODERN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_NICARAGUA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_PANAMA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_PARAGUAY

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_PERU

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_PUERTO_RICO

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_URUGUAY

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_US

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SPANISH_VENEZUELA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SWAHILI_KENYA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SWEDISH

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SWEDISH_FINLAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SYRIAC_SYRIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_SYS_DEFAULT

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TAJIK_TAJIKISTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TAMAZIGHT_ALGERIA_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TAMAZIGHT_MOROCCO_TIFINAGH

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TAMIL_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TAMIL_SRI_LANKA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TATAR_RUSSIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TELUGU_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_THAI_THAILAND

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TIBETAN_PRC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TIGRIGNA_ERITREA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TIGRINYA_ERITREA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TIGRINYA_ETHIOPIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TSWANA_BOTSWANA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TSWANA_SOUTH_AFRICA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TURKISH_TURKEY

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_TURKMEN_TURKMENISTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_UIGHUR_PRC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_UI_CUSTOM_DEFAULT

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_UKRAINIAN_UKRAINE

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_UPPER_SORBIAN_GERMANY

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_URDU_INDIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_URDU_PAKISTAN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_UZBEK_CYRILLIC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_UZBEK_LATIN

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_VALENCIAN_VALENCIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_VIETNAMESE_VIETNAM

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_WELSH_UNITED_KINGDOM

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_WOLOF_SENEGAL

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_XHOSA_SOUTH_AFRICA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_YAKUT_RUSSIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_YI_PRC

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_YORUBA_NIGERIA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUBLANG_ZULU_SOUTH_AFRICA

*Constant*: `USHORT`



## winapi::shared::ntdef::SUITE_TYPE

*Type Alias*: `u32`



## winapi::shared::ntdef::SYSTEM_CACHE_ALIGNMENT_SIZE

*Constant*: `usize`



## winapi::shared::ntdef::SecurityAppliance

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::SingleUserTS

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::SmallBusiness

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::SmallBusinessRestricted

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::StorageServer

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::SynchronizationEvent

*Constant*: `EVENT_TYPE`



## winapi::shared::ntdef::SynchronizationTimer

*Constant*: `TIMER_TYPE`



## winapi::shared::ntdef::TIME

*Type Alias*: `LARGE_INTEGER`



## winapi::shared::ntdef::TIMER_TYPE

*Type Alias*: `u32`



## winapi::shared::ntdef::TRUE

*Constant*: `BOOLEAN`



## winapi::shared::ntdef::TerminalServer

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::UCHAR

*Type Alias*: `ctypes::c_uchar`



## winapi::shared::ntdef::UCSCHAR

*Type Alias*: `ctypes::c_ulong`



## winapi::shared::ntdef::UCSCHAR_INVALID_CHARACTER

*Constant*: `UCSCHAR`



## winapi::shared::ntdef::ULARGE_INTEGER

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn s(self: &Self) -> &ULARGE_INTEGER_s`
- `fn s_mut(self: & mut Self) -> & mut ULARGE_INTEGER_s`
- `fn u(self: &Self) -> &ULARGE_INTEGER_s`
- `fn u_mut(self: & mut Self) -> & mut ULARGE_INTEGER_s`
- `fn QuadPart(self: &Self) -> &ULONGLONG`
- `fn QuadPart_mut(self: & mut Self) -> & mut ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ULARGE_INTEGER`



## winapi::shared::ntdef::ULARGE_INTEGER_s

*Struct*

**Fields:**
- `LowPart: ULONG`
- `HighPart: ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ULARGE_INTEGER_s`



## winapi::shared::ntdef::ULARGE_INTEGER_u

*Struct*

**Fields:**
- `LowPart: ULONG`
- `HighPart: ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> ULARGE_INTEGER_u`



## winapi::shared::ntdef::ULONG

*Type Alias*: `ctypes::c_ulong`



## winapi::shared::ntdef::ULONGLONG

*Type Alias*: `ctypes::__uint64`



## winapi::shared::ntdef::UNICODE_NULL

*Constant*: `WCHAR`



## winapi::shared::ntdef::UNICODE_STRING

*Struct*

**Fields:**
- `Length: USHORT`
- `MaximumLength: USHORT`
- `Buffer: PWCH`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UNICODE_STRING`



## winapi::shared::ntdef::UNICODE_STRING32

*Type Alias*: `STRING32`



## winapi::shared::ntdef::UNICODE_STRING64

*Type Alias*: `STRING64`



## winapi::shared::ntdef::UNICODE_STRING_MAX_BYTES

*Constant*: `USHORT`



## winapi::shared::ntdef::UNICODE_STRING_MAX_CHARS

*Constant*: `usize`



## winapi::shared::ntdef::UNSPECIFIED_COMPARTMENT_ID

*Constant*: `COMPARTMENT_ID`



## winapi::shared::ntdef::UQUAD

*Type Alias*: `QUAD`



## winapi::shared::ntdef::USHORT

*Type Alias*: `ctypes::c_ushort`



## winapi::shared::ntdef::USN

*Type Alias*: `LONGLONG`



## winapi::shared::ntdef::VER_SERVER_NT

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_BACKOFFICE

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_BLADE

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_COMMUNICATIONS

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_COMPUTE_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_DATACENTER

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_EMBEDDEDNT

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_EMBEDDED_RESTRICTED

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_ENTERPRISE

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_PERSONAL

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_SECURITY_APPLIANCE

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_SINGLEUSERTS

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_SMALLBUSINESS

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_SMALLBUSINESS_RESTRICTED

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_STORAGE_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_TERMINAL

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_SUITE_WH_SERVER

*Constant*: `ULONG`



## winapi::shared::ntdef::VER_WORKSTATION_NT

*Constant*: `ULONG`



## winapi::shared::ntdef::VOID

*Type Alias*: `ctypes::c_void`



## winapi::shared::ntdef::WAIT_TYPE

*Type Alias*: `u32`



## winapi::shared::ntdef::WCHAR

*Type Alias*: `ctypes::wchar_t`



## winapi::shared::ntdef::WHServer

*Constant*: `SUITE_TYPE`



## winapi::shared::ntdef::WNF_STATE_NAME

*Struct*

**Fields:**
- `Data: [ULONG; 2]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> WNF_STATE_NAME`



## winapi::shared::ntdef::WaitAll

*Constant*: `WAIT_TYPE`



## winapi::shared::ntdef::WaitAny

*Constant*: `WAIT_TYPE`



## winapi::shared::ntdef::WaitDequeue

*Constant*: `WAIT_TYPE`



## winapi::shared::ntdef::WaitNotification

*Constant*: `WAIT_TYPE`



