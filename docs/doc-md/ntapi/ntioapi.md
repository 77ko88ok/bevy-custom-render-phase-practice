**ntapi > ntioapi**

# Module: ntioapi

## Contents

**Structs**

- [`FILE_ACCESS_INFORMATION`](#file_access_information)
- [`FILE_ALIGNMENT_INFORMATION`](#file_alignment_information)
- [`FILE_ALLOCATION_INFORMATION`](#file_allocation_information)
- [`FILE_ALL_INFORMATION`](#file_all_information)
- [`FILE_ATTRIBUTE_TAG_INFORMATION`](#file_attribute_tag_information)
- [`FILE_BASIC_INFORMATION`](#file_basic_information)
- [`FILE_BOTH_DIR_INFORMATION`](#file_both_dir_information)
- [`FILE_CASE_SENSITIVE_INFORMATION`](#file_case_sensitive_information)
- [`FILE_COMPLETION_INFORMATION`](#file_completion_information)
- [`FILE_COMPRESSION_INFORMATION`](#file_compression_information)
- [`FILE_DIRECTORY_INFORMATION`](#file_directory_information)
- [`FILE_DISPOSITION_INFORMATION`](#file_disposition_information)
- [`FILE_EA_INFORMATION`](#file_ea_information)
- [`FILE_END_OF_FILE_INFORMATION`](#file_end_of_file_information)
- [`FILE_FS_ATTRIBUTE_INFORMATION`](#file_fs_attribute_information)
- [`FILE_FS_CONTROL_INFORMATION`](#file_fs_control_information)
- [`FILE_FS_DATA_COPY_INFORMATION`](#file_fs_data_copy_information)
- [`FILE_FS_DEVICE_INFORMATION`](#file_fs_device_information)
- [`FILE_FS_DRIVER_PATH_INFORMATION`](#file_fs_driver_path_information)
- [`FILE_FS_FULL_SIZE_INFORMATION`](#file_fs_full_size_information)
- [`FILE_FS_FULL_SIZE_INFORMATION_EX`](#file_fs_full_size_information_ex)
- [`FILE_FS_LABEL_INFORMATION`](#file_fs_label_information)
- [`FILE_FS_METADATA_SIZE_INFORMATION`](#file_fs_metadata_size_information)
- [`FILE_FS_OBJECTID_INFORMATION`](#file_fs_objectid_information)
- [`FILE_FS_SECTOR_SIZE_INFORMATION`](#file_fs_sector_size_information)
- [`FILE_FS_SIZE_INFORMATION`](#file_fs_size_information)
- [`FILE_FS_VOLUME_FLAGS_INFORMATION`](#file_fs_volume_flags_information)
- [`FILE_FS_VOLUME_INFORMATION`](#file_fs_volume_information)
- [`FILE_FULL_DIR_INFORMATION`](#file_full_dir_information)
- [`FILE_FULL_EA_INFORMATION`](#file_full_ea_information)
- [`FILE_GET_EA_INFORMATION`](#file_get_ea_information)
- [`FILE_GET_QUOTA_INFORMATION`](#file_get_quota_information)
- [`FILE_ID_BOTH_DIR_INFORMATION`](#file_id_both_dir_information)
- [`FILE_ID_EXTD_BOTH_DIR_INFORMATION`](#file_id_extd_both_dir_information)
- [`FILE_ID_EXTD_DIR_INFORMATION`](#file_id_extd_dir_information)
- [`FILE_ID_FULL_DIR_INFORMATION`](#file_id_full_dir_information)
- [`FILE_ID_GLOBAL_TX_DIR_INFORMATION`](#file_id_global_tx_dir_information)
- [`FILE_ID_INFORMATION`](#file_id_information)
- [`FILE_INTEGRITY_STREAM_INFORMATION`](#file_integrity_stream_information)
- [`FILE_INTERNAL_INFORMATION`](#file_internal_information)
- [`FILE_IOSTATUSBLOCK_RANGE_INFORMATION`](#file_iostatusblock_range_information)
- [`FILE_IO_COMPLETION_INFORMATION`](#file_io_completion_information)
- [`FILE_IO_COMPLETION_NOTIFICATION_INFORMATION`](#file_io_completion_notification_information)
- [`FILE_IO_PRIORITY_HINT_INFORMATION`](#file_io_priority_hint_information)
- [`FILE_IO_PRIORITY_HINT_INFORMATION_EX`](#file_io_priority_hint_information_ex)
- [`FILE_IS_REMOTE_DEVICE_INFORMATION`](#file_is_remote_device_information)
- [`FILE_LINKS_INFORMATION`](#file_links_information)
- [`FILE_LINK_ENTRY_FULL_ID_INFORMATION`](#file_link_entry_full_id_information)
- [`FILE_LINK_ENTRY_INFORMATION`](#file_link_entry_information)
- [`FILE_LINK_INFORMATION`](#file_link_information)
- [`FILE_MAILSLOT_PEEK_BUFFER`](#file_mailslot_peek_buffer)
- [`FILE_MAILSLOT_QUERY_INFORMATION`](#file_mailslot_query_information)
- [`FILE_MAILSLOT_SET_INFORMATION`](#file_mailslot_set_information)
- [`FILE_MEMORY_PARTITION_INFORMATION`](#file_memory_partition_information)
- [`FILE_MEMORY_PARTITION_INFORMATION_Flags_s`](#file_memory_partition_information_flags_s)
- [`FILE_MODE_INFORMATION`](#file_mode_information)
- [`FILE_MOVE_CLUSTER_INFORMATION`](#file_move_cluster_information)
- [`FILE_NAMES_INFORMATION`](#file_names_information)
- [`FILE_NAME_INFORMATION`](#file_name_information)
- [`FILE_NETWORK_OPEN_INFORMATION`](#file_network_open_information)
- [`FILE_NETWORK_PHYSICAL_NAME_INFORMATION`](#file_network_physical_name_information)
- [`FILE_NUMA_NODE_INFORMATION`](#file_numa_node_information)
- [`FILE_OBJECTID_INFORMATION`](#file_objectid_information)
- [`FILE_OBJECTID_INFORMATION_u_s`](#file_objectid_information_u_s)
- [`FILE_PIPE_ASSIGN_EVENT_BUFFER`](#file_pipe_assign_event_buffer)
- [`FILE_PIPE_CLIENT_PROCESS_BUFFER`](#file_pipe_client_process_buffer)
- [`FILE_PIPE_CLIENT_PROCESS_BUFFER_EX`](#file_pipe_client_process_buffer_ex)
- [`FILE_PIPE_EVENT_BUFFER`](#file_pipe_event_buffer)
- [`FILE_PIPE_INFORMATION`](#file_pipe_information)
- [`FILE_PIPE_LOCAL_INFORMATION`](#file_pipe_local_information)
- [`FILE_PIPE_PEEK_BUFFER`](#file_pipe_peek_buffer)
- [`FILE_PIPE_REMOTE_INFORMATION`](#file_pipe_remote_information)
- [`FILE_PIPE_WAIT_FOR_BUFFER`](#file_pipe_wait_for_buffer)
- [`FILE_POSITION_INFORMATION`](#file_position_information)
- [`FILE_PROCESS_IDS_USING_FILE_INFORMATION`](#file_process_ids_using_file_information)
- [`FILE_QUOTA_INFORMATION`](#file_quota_information)
- [`FILE_REMOTE_PROTOCOL_INFORMATION`](#file_remote_protocol_information)
- [`FILE_REMOTE_PROTOCOL_INFORMATION_GenericReserved`](#file_remote_protocol_information_genericreserved)
- [`FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2`](#file_remote_protocol_information_protocolspecific_smb2)
- [`FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2_Server`](#file_remote_protocol_information_protocolspecific_smb2_server)
- [`FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2_Share`](#file_remote_protocol_information_protocolspecific_smb2_share)
- [`FILE_RENAME_INFORMATION`](#file_rename_information)
- [`FILE_REPARSE_POINT_INFORMATION`](#file_reparse_point_information)
- [`FILE_SFIO_RESERVE_INFORMATION`](#file_sfio_reserve_information)
- [`FILE_SFIO_VOLUME_INFORMATION`](#file_sfio_volume_information)
- [`FILE_STANDARD_INFORMATION`](#file_standard_information)
- [`FILE_STANDARD_INFORMATION_EX`](#file_standard_information_ex)
- [`FILE_STANDARD_LINK_INFORMATION`](#file_standard_link_information)
- [`FILE_STAT_INFORMATION`](#file_stat_information)
- [`FILE_STAT_LX_INFORMATION`](#file_stat_lx_information)
- [`FILE_STREAM_INFORMATION`](#file_stream_information)
- [`FILE_TRACKING_INFORMATION`](#file_tracking_information)
- [`FILE_VALID_DATA_LENGTH_INFORMATION`](#file_valid_data_length_information)
- [`FILE_VOLUME_NAME_INFORMATION`](#file_volume_name_information)
- [`IO_COMPLETION_BASIC_INFORMATION`](#io_completion_basic_information)
- [`IO_STATUS_BLOCK`](#io_status_block)
- [`REPARSE_DATA_BUFFER`](#reparse_data_buffer)
- [`REPARSE_DATA_BUFFER_u_GenericReparseBuffer`](#reparse_data_buffer_u_genericreparsebuffer)
- [`REPARSE_DATA_BUFFER_u_MountPointReparseBuffer`](#reparse_data_buffer_u_mountpointreparsebuffer)
- [`REPARSE_DATA_BUFFER_u_SymbolicLinkReparseBuffer`](#reparse_data_buffer_u_symboliclinkreparsebuffer)

**Unions**

- [`FILE_MEMORY_PARTITION_INFORMATION_Flags`](#file_memory_partition_information_flags)
- [`FILE_OBJECTID_INFORMATION_u`](#file_objectid_information_u)
- [`FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific`](#file_remote_protocol_information_protocolspecific)
- [`IO_STATUS_BLOCK_u`](#io_status_block_u)
- [`REPARSE_DATA_BUFFER_u`](#reparse_data_buffer_u)

**Functions**

- [`NtAssociateWaitCompletionPacket`](#ntassociatewaitcompletionpacket)
- [`NtCancelIoFile`](#ntcanceliofile)
- [`NtCancelIoFileEx`](#ntcanceliofileex)
- [`NtCancelSynchronousIoFile`](#ntcancelsynchronousiofile)
- [`NtCancelWaitCompletionPacket`](#ntcancelwaitcompletionpacket)
- [`NtCreateFile`](#ntcreatefile)
- [`NtCreateIoCompletion`](#ntcreateiocompletion)
- [`NtCreateMailslotFile`](#ntcreatemailslotfile)
- [`NtCreateNamedPipeFile`](#ntcreatenamedpipefile)
- [`NtCreateWaitCompletionPacket`](#ntcreatewaitcompletionpacket)
- [`NtDeleteFile`](#ntdeletefile)
- [`NtDeviceIoControlFile`](#ntdeviceiocontrolfile)
- [`NtFlushBuffersFile`](#ntflushbuffersfile)
- [`NtFlushBuffersFileEx`](#ntflushbuffersfileex)
- [`NtFsControlFile`](#ntfscontrolfile)
- [`NtLoadDriver`](#ntloaddriver)
- [`NtLockFile`](#ntlockfile)
- [`NtNotifyChangeDirectoryFile`](#ntnotifychangedirectoryfile)
- [`NtNotifyChangeSession`](#ntnotifychangesession)
- [`NtOpenFile`](#ntopenfile)
- [`NtOpenIoCompletion`](#ntopeniocompletion)
- [`NtQueryAttributesFile`](#ntqueryattributesfile)
- [`NtQueryDirectoryFile`](#ntquerydirectoryfile)
- [`NtQueryEaFile`](#ntqueryeafile)
- [`NtQueryFullAttributesFile`](#ntqueryfullattributesfile)
- [`NtQueryInformationByName`](#ntqueryinformationbyname)
- [`NtQueryInformationFile`](#ntqueryinformationfile)
- [`NtQueryIoCompletion`](#ntqueryiocompletion)
- [`NtQueryQuotaInformationFile`](#ntqueryquotainformationfile)
- [`NtQueryVolumeInformationFile`](#ntqueryvolumeinformationfile)
- [`NtReadFile`](#ntreadfile)
- [`NtReadFileScatter`](#ntreadfilescatter)
- [`NtRemoveIoCompletion`](#ntremoveiocompletion)
- [`NtRemoveIoCompletionEx`](#ntremoveiocompletionex)
- [`NtSetEaFile`](#ntseteafile)
- [`NtSetInformationFile`](#ntsetinformationfile)
- [`NtSetIoCompletion`](#ntsetiocompletion)
- [`NtSetIoCompletionEx`](#ntsetiocompletionex)
- [`NtSetQuotaInformationFile`](#ntsetquotainformationfile)
- [`NtSetVolumeInformationFile`](#ntsetvolumeinformationfile)
- [`NtUnloadDriver`](#ntunloaddriver)
- [`NtUnlockFile`](#ntunlockfile)
- [`NtWriteFile`](#ntwritefile)
- [`NtWriteFileGather`](#ntwritefilegather)

**Constants**

- [`CBus`](#cbus)
- [`CHECKSUM_ENFORCEMENT_OFF`](#checksum_enforcement_off)
- [`CbusConfiguration`](#cbusconfiguration)
- [`Cmos`](#cmos)
- [`Compatible`](#compatible)
- [`ConfigurationSpaceUndefined`](#configurationspaceundefined)
- [`DEVICE_NAMED_PIPE`](#device_named_pipe) - "\Device\NamedPipe\"
- [`Eisa`](#eisa)
- [`EisaConfiguration`](#eisaconfiguration)
- [`FILE_128_BYTE_ALIGNMENT`](#file_128_byte_alignment)
- [`FILE_256_BYTE_ALIGNMENT`](#file_256_byte_alignment)
- [`FILE_32_BYTE_ALIGNMENT`](#file_32_byte_alignment)
- [`FILE_512_BYTE_ALIGNMENT`](#file_512_byte_alignment)
- [`FILE_64_BYTE_ALIGNMENT`](#file_64_byte_alignment)
- [`FILE_AUTOGENERATED_DEVICE_NAME`](#file_autogenerated_device_name)
- [`FILE_BYTE_ALIGNMENT`](#file_byte_alignment)
- [`FILE_CHARACTERISTIC_CSV`](#file_characteristic_csv)
- [`FILE_CHARACTERISTIC_PNP_DEVICE`](#file_characteristic_pnp_device)
- [`FILE_CHARACTERISTIC_TS_DEVICE`](#file_characteristic_ts_device)
- [`FILE_CHARACTERISTIC_WEBDAV_DEVICE`](#file_characteristic_webdav_device)
- [`FILE_COMPLETE_IF_OPLOCKED`](#file_complete_if_oplocked)
- [`FILE_COPY_STRUCTURED_STORAGE`](#file_copy_structured_storage)
- [`FILE_CREATE`](#file_create)
- [`FILE_CREATED`](#file_created)
- [`FILE_CREATE_TREE_CONNECTION`](#file_create_tree_connection)
- [`FILE_DELETE_ON_CLOSE`](#file_delete_on_close)
- [`FILE_DEVICE_ALLOW_APPCONTAINER_TRAVERSAL`](#file_device_allow_appcontainer_traversal)
- [`FILE_DEVICE_IS_MOUNTED`](#file_device_is_mounted)
- [`FILE_DEVICE_SECURE_OPEN`](#file_device_secure_open)
- [`FILE_DIRECTORY_FILE`](#file_directory_file)
- [`FILE_DISALLOW_EXCLUSIVE`](#file_disallow_exclusive)
- [`FILE_DOES_NOT_EXIST`](#file_does_not_exist)
- [`FILE_EA_TYPE_ASCII`](#file_ea_type_ascii)
- [`FILE_EA_TYPE_ASN1`](#file_ea_type_asn1)
- [`FILE_EA_TYPE_BINARY`](#file_ea_type_binary)
- [`FILE_EA_TYPE_BITMAP`](#file_ea_type_bitmap)
- [`FILE_EA_TYPE_EA`](#file_ea_type_ea)
- [`FILE_EA_TYPE_FAMILY_IDS`](#file_ea_type_family_ids)
- [`FILE_EA_TYPE_ICON`](#file_ea_type_icon)
- [`FILE_EA_TYPE_METAFILE`](#file_ea_type_metafile)
- [`FILE_EA_TYPE_MVMT`](#file_ea_type_mvmt)
- [`FILE_EA_TYPE_MVST`](#file_ea_type_mvst)
- [`FILE_EXISTS`](#file_exists)
- [`FILE_FLOPPY_DISKETTE`](#file_floppy_diskette)
- [`FILE_ID_GLOBAL_TX_DIR_INFO_FLAG_VISIBLE_OUTSIDE_TX`](#file_id_global_tx_dir_info_flag_visible_outside_tx)
- [`FILE_ID_GLOBAL_TX_DIR_INFO_FLAG_VISIBLE_TO_TX`](#file_id_global_tx_dir_info_flag_visible_to_tx)
- [`FILE_ID_GLOBAL_TX_DIR_INFO_FLAG_WRITELOCKED`](#file_id_global_tx_dir_info_flag_writelocked)
- [`FILE_LONG_ALIGNMENT`](#file_long_alignment)
- [`FILE_MAXIMUM_DISPOSITION`](#file_maximum_disposition)
- [`FILE_NEED_EA`](#file_need_ea)
- [`FILE_NON_DIRECTORY_FILE`](#file_non_directory_file)
- [`FILE_NO_COMPRESSION`](#file_no_compression)
- [`FILE_NO_EA_KNOWLEDGE`](#file_no_ea_knowledge)
- [`FILE_NO_INTERMEDIATE_BUFFERING`](#file_no_intermediate_buffering)
- [`FILE_OCTA_ALIGNMENT`](#file_octa_alignment)
- [`FILE_OPEN`](#file_open)
- [`FILE_OPENED`](#file_opened)
- [`FILE_OPEN_BY_FILE_ID`](#file_open_by_file_id)
- [`FILE_OPEN_FOR_BACKUP_INTENT`](#file_open_for_backup_intent)
- [`FILE_OPEN_FOR_FREE_SPACE_QUERY`](#file_open_for_free_space_query)
- [`FILE_OPEN_FOR_RECOVERY`](#file_open_for_recovery)
- [`FILE_OPEN_IF`](#file_open_if)
- [`FILE_OPEN_NO_RECALL`](#file_open_no_recall)
- [`FILE_OPEN_REPARSE_POINT`](#file_open_reparse_point)
- [`FILE_OPEN_REQUIRING_OPLOCK`](#file_open_requiring_oplock)
- [`FILE_OVERWRITE`](#file_overwrite)
- [`FILE_OVERWRITE_IF`](#file_overwrite_if)
- [`FILE_OVERWRITTEN`](#file_overwritten)
- [`FILE_PIPE_ACCEPT_REMOTE_CLIENTS`](#file_pipe_accept_remote_clients)
- [`FILE_PIPE_BYTE_STREAM_MODE`](#file_pipe_byte_stream_mode)
- [`FILE_PIPE_BYTE_STREAM_TYPE`](#file_pipe_byte_stream_type)
- [`FILE_PIPE_CLIENT_END`](#file_pipe_client_end)
- [`FILE_PIPE_CLOSING_STATE`](#file_pipe_closing_state)
- [`FILE_PIPE_COMPLETE_OPERATION`](#file_pipe_complete_operation)
- [`FILE_PIPE_COMPUTER_NAME_LENGTH`](#file_pipe_computer_name_length)
- [`FILE_PIPE_CONNECTED_STATE`](#file_pipe_connected_state)
- [`FILE_PIPE_DISCONNECTED_STATE`](#file_pipe_disconnected_state)
- [`FILE_PIPE_FULL_DUPLEX`](#file_pipe_full_duplex)
- [`FILE_PIPE_INBOUND`](#file_pipe_inbound)
- [`FILE_PIPE_LISTENING_STATE`](#file_pipe_listening_state)
- [`FILE_PIPE_MESSAGE_MODE`](#file_pipe_message_mode)
- [`FILE_PIPE_MESSAGE_TYPE`](#file_pipe_message_type)
- [`FILE_PIPE_OUTBOUND`](#file_pipe_outbound)
- [`FILE_PIPE_QUEUE_OPERATION`](#file_pipe_queue_operation)
- [`FILE_PIPE_READ_DATA`](#file_pipe_read_data)
- [`FILE_PIPE_REJECT_REMOTE_CLIENTS`](#file_pipe_reject_remote_clients)
- [`FILE_PIPE_SERVER_END`](#file_pipe_server_end)
- [`FILE_PIPE_TYPE_VALID_MASK`](#file_pipe_type_valid_mask)
- [`FILE_PIPE_WRITE_SPACE`](#file_pipe_write_space)
- [`FILE_PORTABLE_DEVICE`](#file_portable_device)
- [`FILE_QUAD_ALIGNMENT`](#file_quad_alignment)
- [`FILE_RANDOM_ACCESS`](#file_random_access)
- [`FILE_READ_ONLY_DEVICE`](#file_read_only_device)
- [`FILE_REMOTE_DEVICE`](#file_remote_device)
- [`FILE_REMOVABLE_MEDIA`](#file_removable_media)
- [`FILE_RESERVE_OPFILTER`](#file_reserve_opfilter)
- [`FILE_SEQUENTIAL_ONLY`](#file_sequential_only)
- [`FILE_SESSION_AWARE`](#file_session_aware)
- [`FILE_SKIP_COMPLETION_PORT_ON_SUCCESS`](#file_skip_completion_port_on_success)
- [`FILE_SKIP_SET_EVENT_ON_HANDLE`](#file_skip_set_event_on_handle)
- [`FILE_SKIP_SET_USER_EVENT_ON_FAST_IO`](#file_skip_set_user_event_on_fast_io)
- [`FILE_STRUCTURED_STORAGE`](#file_structured_storage)
- [`FILE_SUPERSEDE`](#file_supersede)
- [`FILE_SUPERSEDED`](#file_superseded)
- [`FILE_SYNCHRONOUS_IO_ALERT`](#file_synchronous_io_alert)
- [`FILE_SYNCHRONOUS_IO_NONALERT`](#file_synchronous_io_nonalert)
- [`FILE_USE_FILE_POINTER_POSITION`](#file_use_file_pointer_position)
- [`FILE_VIRTUAL_VOLUME`](#file_virtual_volume)
- [`FILE_WORD_ALIGNMENT`](#file_word_alignment)
- [`FILE_WRITE_ONCE_MEDIA`](#file_write_once_media)
- [`FILE_WRITE_THROUGH`](#file_write_through)
- [`FILE_WRITE_TO_END_OF_FILE`](#file_write_to_end_of_file)
- [`FSCTL_MAILSLOT_PEEK`](#fsctl_mailslot_peek)
- [`FSCTL_PIPE_ASSIGN_EVENT`](#fsctl_pipe_assign_event)
- [`FSTL_PIPE_DISCONNECT`](#fstl_pipe_disconnect)
- [`FSTL_PIPE_FLUSH`](#fstl_pipe_flush)
- [`FSTL_PIPE_GET_CONNECTION_ATTRIBUTE`](#fstl_pipe_get_connection_attribute)
- [`FSTL_PIPE_GET_HANDLE_ATTRIBUTE`](#fstl_pipe_get_handle_attribute)
- [`FSTL_PIPE_GET_PIPE_ATTRIBUTE`](#fstl_pipe_get_pipe_attribute)
- [`FSTL_PIPE_IMPERSONATE`](#fstl_pipe_impersonate)
- [`FSTL_PIPE_INTERNAL_READ`](#fstl_pipe_internal_read)
- [`FSTL_PIPE_INTERNAL_READ_OVFLOW`](#fstl_pipe_internal_read_ovflow)
- [`FSTL_PIPE_INTERNAL_TRANSCEIVE`](#fstl_pipe_internal_transceive)
- [`FSTL_PIPE_INTERNAL_WRITE`](#fstl_pipe_internal_write)
- [`FSTL_PIPE_LISTEN`](#fstl_pipe_listen)
- [`FSTL_PIPE_PEEK`](#fstl_pipe_peek)
- [`FSTL_PIPE_QUERY_CLIENT_PROCESS`](#fstl_pipe_query_client_process)
- [`FSTL_PIPE_QUERY_EVENT`](#fstl_pipe_query_event)
- [`FSTL_PIPE_SET_CLIENT_PROCESS`](#fstl_pipe_set_client_process)
- [`FSTL_PIPE_SET_CONNECTION_ATTRIBUTE`](#fstl_pipe_set_connection_attribute)
- [`FSTL_PIPE_SET_HANDLE_ATTRIBUTE`](#fstl_pipe_set_handle_attribute)
- [`FSTL_PIPE_SET_PIPE_ATTRIBUTE`](#fstl_pipe_set_pipe_attribute)
- [`FSTL_PIPE_TRANSCEIVE`](#fstl_pipe_transceive)
- [`FSTL_PIPE_WAIT`](#fstl_pipe_wait)
- [`FileAccessInformation`](#fileaccessinformation)
- [`FileAlignmentInformation`](#filealignmentinformation)
- [`FileAllInformation`](#fileallinformation)
- [`FileAllocationInformation`](#fileallocationinformation)
- [`FileAlternateNameInformation`](#filealternatenameinformation)
- [`FileAttributeTagInformation`](#fileattributetaginformation)
- [`FileBasicInformation`](#filebasicinformation)
- [`FileBothDirectoryInformation`](#filebothdirectoryinformation)
- [`FileCaseSensitiveInformation`](#filecasesensitiveinformation)
- [`FileCaseSensitiveInformationForceAccessCheck`](#filecasesensitiveinformationforceaccesscheck)
- [`FileCompletionInformation`](#filecompletioninformation)
- [`FileCompressionInformation`](#filecompressioninformation)
- [`FileDesiredStorageClassInformation`](#filedesiredstorageclassinformation)
- [`FileDirectoryInformation`](#filedirectoryinformation)
- [`FileDispositionInformation`](#filedispositioninformation)
- [`FileDispositionInformationEx`](#filedispositioninformationex)
- [`FileEaInformation`](#fileeainformation)
- [`FileEndOfFileInformation`](#fileendoffileinformation)
- [`FileFsAttributeInformation`](#filefsattributeinformation)
- [`FileFsControlInformation`](#filefscontrolinformation)
- [`FileFsDataCopyInformation`](#filefsdatacopyinformation)
- [`FileFsDeviceInformation`](#filefsdeviceinformation)
- [`FileFsDriverPathInformation`](#filefsdriverpathinformation)
- [`FileFsFullSizeInformation`](#filefsfullsizeinformation)
- [`FileFsFullSizeInformationEx`](#filefsfullsizeinformationex)
- [`FileFsLabelInformation`](#filefslabelinformation)
- [`FileFsMaximumInformation`](#filefsmaximuminformation)
- [`FileFsMetadataSizeInformation`](#filefsmetadatasizeinformation)
- [`FileFsObjectIdInformation`](#filefsobjectidinformation)
- [`FileFsSectorSizeInformation`](#filefssectorsizeinformation)
- [`FileFsSizeInformation`](#filefssizeinformation)
- [`FileFsVolumeFlagsInformation`](#filefsvolumeflagsinformation)
- [`FileFsVolumeInformation`](#filefsvolumeinformation)
- [`FileFullDirectoryInformation`](#filefulldirectoryinformation)
- [`FileFullEaInformation`](#filefulleainformation)
- [`FileHardLinkFullIdInformation`](#filehardlinkfullidinformation)
- [`FileHardLinkInformation`](#filehardlinkinformation)
- [`FileIdBothDirectoryInformation`](#fileidbothdirectoryinformation)
- [`FileIdExtdBothDirectoryInformation`](#fileidextdbothdirectoryinformation)
- [`FileIdExtdDirectoryInformation`](#fileidextddirectoryinformation)
- [`FileIdFullDirectoryInformation`](#fileidfulldirectoryinformation)
- [`FileIdGlobalTxDirectoryInformation`](#fileidglobaltxdirectoryinformation)
- [`FileIdInformation`](#fileidinformation)
- [`FileInternalInformation`](#fileinternalinformation)
- [`FileIoCompletionNotificationInformation`](#fileiocompletionnotificationinformation)
- [`FileIoPriorityHintInformation`](#fileiopriorityhintinformation)
- [`FileIoStatusBlockRangeInformation`](#fileiostatusblockrangeinformation)
- [`FileIsRemoteDeviceInformation`](#fileisremotedeviceinformation)
- [`FileLinkInformation`](#filelinkinformation)
- [`FileLinkInformationBypassAccessCheck`](#filelinkinformationbypassaccesscheck)
- [`FileLinkInformationEx`](#filelinkinformationex)
- [`FileLinkInformationExBypassAccessCheck`](#filelinkinformationexbypassaccesscheck)
- [`FileMailslotQueryInformation`](#filemailslotqueryinformation)
- [`FileMailslotSetInformation`](#filemailslotsetinformation)
- [`FileMaximumInformation`](#filemaximuminformation)
- [`FileMemoryPartitionInformation`](#filememorypartitioninformation)
- [`FileModeInformation`](#filemodeinformation)
- [`FileMoveClusterInformation`](#filemoveclusterinformation)
- [`FileNameInformation`](#filenameinformation)
- [`FileNamesInformation`](#filenamesinformation)
- [`FileNetworkOpenInformation`](#filenetworkopeninformation)
- [`FileNetworkPhysicalNameInformation`](#filenetworkphysicalnameinformation)
- [`FileNormalizedNameInformation`](#filenormalizednameinformation)
- [`FileNumaNodeInformation`](#filenumanodeinformation)
- [`FileObjectIdInformation`](#fileobjectidinformation)
- [`FilePipeInformation`](#filepipeinformation)
- [`FilePipeLocalInformation`](#filepipelocalinformation)
- [`FilePipeRemoteInformation`](#filepiperemoteinformation)
- [`FilePositionInformation`](#filepositioninformation)
- [`FileProcessIdsUsingFileInformation`](#fileprocessidsusingfileinformation)
- [`FileQuotaInformation`](#filequotainformation)
- [`FileRemoteProtocolInformation`](#fileremoteprotocolinformation)
- [`FileRenameInformation`](#filerenameinformation)
- [`FileRenameInformationBypassAccessCheck`](#filerenameinformationbypassaccesscheck)
- [`FileRenameInformationEx`](#filerenameinformationex)
- [`FileRenameInformationExBypassAccessCheck`](#filerenameinformationexbypassaccesscheck)
- [`FileReparsePointInformation`](#filereparsepointinformation)
- [`FileReplaceCompletionInformation`](#filereplacecompletioninformation)
- [`FileSfioReserveInformation`](#filesfioreserveinformation)
- [`FileSfioVolumeInformation`](#filesfiovolumeinformation)
- [`FileShortNameInformation`](#fileshortnameinformation)
- [`FileStandardInformation`](#filestandardinformation)
- [`FileStandardLinkInformation`](#filestandardlinkinformation)
- [`FileStatInformation`](#filestatinformation)
- [`FileStatLxInformation`](#filestatlxinformation)
- [`FileStorageReserveIdInformation`](#filestoragereserveidinformation)
- [`FileStreamInformation`](#filestreaminformation)
- [`FileTrackingInformation`](#filetrackinginformation)
- [`FileUnusedInformation`](#fileunusedinformation)
- [`FileValidDataLengthInformation`](#filevaliddatalengthinformation)
- [`FileVolumeNameInformation`](#filevolumenameinformation)
- [`IO_COMPLETION_QUERY_STATE`](#io_completion_query_state)
- [`InterfaceTypeUndefined`](#interfacetypeundefined)
- [`Internal`](#internal)
- [`InternalPowerBus`](#internalpowerbus)
- [`IoCompletionBasicInformation`](#iocompletionbasicinformation)
- [`IoPriorityCritical`](#ioprioritycritical)
- [`IoPriorityHigh`](#iopriorityhigh)
- [`IoPriorityLow`](#ioprioritylow)
- [`IoPriorityNormal`](#ioprioritynormal)
- [`IoPriorityVeryLow`](#iopriorityverylow)
- [`IoSessionEventConnected`](#iosessioneventconnected)
- [`IoSessionEventCreated`](#iosessioneventcreated)
- [`IoSessionEventDisconnected`](#iosessioneventdisconnected)
- [`IoSessionEventIgnore`](#iosessioneventignore)
- [`IoSessionEventLogoff`](#iosessioneventlogoff)
- [`IoSessionEventLogon`](#iosessioneventlogon)
- [`IoSessionEventMax`](#iosessioneventmax)
- [`IoSessionEventTerminated`](#iosessioneventterminated)
- [`IoSessionStateConnected`](#iosessionstateconnected)
- [`IoSessionStateCreated`](#iosessionstatecreated)
- [`IoSessionStateDisconnected`](#iosessionstatedisconnected)
- [`IoSessionStateDisconnectedLoggedOn`](#iosessionstatedisconnectedloggedon)
- [`IoSessionStateInitialized`](#iosessionstateinitialized)
- [`IoSessionStateLoggedOff`](#iosessionstateloggedoff)
- [`IoSessionStateLoggedOn`](#iosessionstateloggedon)
- [`IoSessionStateMax`](#iosessionstatemax)
- [`IoSessionStateTerminated`](#iosessionstateterminated)
- [`Isa`](#isa)
- [`MAILSLOT_CLASS_FIRSTCLASS`](#mailslot_class_firstclass)
- [`MAILSLOT_CLASS_SECONDCLASS`](#mailslot_class_secondclass)
- [`MAILSLOT_SIZE_AUTO`](#mailslot_size_auto)
- [`MAXIMUM_FILENAME_LENGTH`](#maximum_filename_length)
- [`MPIBus`](#mpibus)
- [`MPIConfiguration`](#mpiconfiguration)
- [`MPSABus`](#mpsabus)
- [`MPSAConfiguration`](#mpsaconfiguration)
- [`MaxIoPriorityTypes`](#maxioprioritytypes)
- [`MaximumBusDataType`](#maximumbusdatatype)
- [`MaximumDmaSpeed`](#maximumdmaspeed)
- [`MaximumDmaWidth`](#maximumdmawidth)
- [`MaximumInterfaceType`](#maximuminterfacetype)
- [`MicroChannel`](#microchannel)
- [`NuBus`](#nubus)
- [`NuBusConfiguration`](#nubusconfiguration)
- [`PCIBus`](#pcibus)
- [`PCIConfiguration`](#pciconfiguration)
- [`PCMCIABus`](#pcmciabus)
- [`PCMCIAConfiguration`](#pcmciaconfiguration)
- [`PNPBus`](#pnpbus)
- [`PNPISABus`](#pnpisabus)
- [`PNPISAConfiguration`](#pnpisaconfiguration)
- [`Pos`](#pos)
- [`ProcessorInternal`](#processorinternal)
- [`SSINFO_FLAGS_ALIGNED_DEVICE`](#ssinfo_flags_aligned_device)
- [`SSINFO_FLAGS_PARTITION_ALIGNED_ON_DEVICE`](#ssinfo_flags_partition_aligned_on_device)
- [`SSINFO_OFFSET_UNKNOWN`](#ssinfo_offset_unknown)
- [`SYMLINK_FLAG_RELATIVE`](#symlink_flag_relative)
- [`SgiInternalConfiguration`](#sgiinternalconfiguration)
- [`TurboChannel`](#turbochannel)
- [`TypeA`](#typea)
- [`TypeB`](#typeb)
- [`TypeC`](#typec)
- [`TypeF`](#typef)
- [`VMEBus`](#vmebus)
- [`VMEConfiguration`](#vmeconfiguration)
- [`Vmcs`](#vmcs)
- [`Width16Bits`](#width16bits)
- [`Width32Bits`](#width32bits)
- [`Width8Bits`](#width8bits)

**Type Aliases**

- [`BUS_DATA_TYPE`](#bus_data_type)
- [`DMA_SPEED`](#dma_speed)
- [`DMA_WIDTH`](#dma_width)
- [`FILE_INFORMATION_CLASS`](#file_information_class)
- [`FS_INFORMATION_CLASS`](#fs_information_class)
- [`INTERFACE_TYPE`](#interface_type)
- [`IO_COMPLETION_INFORMATION_CLASS`](#io_completion_information_class)
- [`IO_PRIORITY_HINT`](#io_priority_hint)
- [`IO_SESSION_EVENT`](#io_session_event)
- [`IO_SESSION_STATE`](#io_session_state)
- [`PBUS_DATA_TYPE`](#pbus_data_type)
- [`PDMA_SPEED`](#pdma_speed)
- [`PDMA_WIDTH`](#pdma_width)
- [`PFILE_ACCESS_INFORMATION`](#pfile_access_information)
- [`PFILE_ALIGNMENT_INFORMATION`](#pfile_alignment_information)
- [`PFILE_ALLOCATION_INFORMATION`](#pfile_allocation_information)
- [`PFILE_ALL_INFORMATION`](#pfile_all_information)
- [`PFILE_ATTRIBUTE_TAG_INFORMATION`](#pfile_attribute_tag_information)
- [`PFILE_BASIC_INFORMATION`](#pfile_basic_information)
- [`PFILE_BOTH_DIR_INFORMATION`](#pfile_both_dir_information)
- [`PFILE_CASE_SENSITIVE_INFORMATION`](#pfile_case_sensitive_information)
- [`PFILE_COMPLETION_INFORMATION`](#pfile_completion_information)
- [`PFILE_COMPRESSION_INFORMATION`](#pfile_compression_information)
- [`PFILE_DIRECTORY_INFORMATION`](#pfile_directory_information)
- [`PFILE_DISPOSITION_INFORMATION`](#pfile_disposition_information)
- [`PFILE_EA_INFORMATION`](#pfile_ea_information)
- [`PFILE_END_OF_FILE_INFORMATION`](#pfile_end_of_file_information)
- [`PFILE_FS_ATTRIBUTE_INFORMATION`](#pfile_fs_attribute_information)
- [`PFILE_FS_CONTROL_INFORMATION`](#pfile_fs_control_information)
- [`PFILE_FS_DATA_COPY_INFORMATION`](#pfile_fs_data_copy_information)
- [`PFILE_FS_DEVICE_INFORMATION`](#pfile_fs_device_information)
- [`PFILE_FS_DRIVER_PATH_INFORMATION`](#pfile_fs_driver_path_information)
- [`PFILE_FS_FULL_SIZE_INFORMATION`](#pfile_fs_full_size_information)
- [`PFILE_FS_FULL_SIZE_INFORMATION_EX`](#pfile_fs_full_size_information_ex)
- [`PFILE_FS_LABEL_INFORMATION`](#pfile_fs_label_information)
- [`PFILE_FS_METADATA_SIZE_INFORMATION`](#pfile_fs_metadata_size_information)
- [`PFILE_FS_OBJECTID_INFORMATION`](#pfile_fs_objectid_information)
- [`PFILE_FS_SECTOR_SIZE_INFORMATION`](#pfile_fs_sector_size_information)
- [`PFILE_FS_SIZE_INFORMATION`](#pfile_fs_size_information)
- [`PFILE_FS_VOLUME_FLAGS_INFORMATION`](#pfile_fs_volume_flags_information)
- [`PFILE_FS_VOLUME_INFORMATION`](#pfile_fs_volume_information)
- [`PFILE_FULL_DIR_INFORMATION`](#pfile_full_dir_information)
- [`PFILE_FULL_EA_INFORMATION`](#pfile_full_ea_information)
- [`PFILE_GET_EA_INFORMATION`](#pfile_get_ea_information)
- [`PFILE_GET_QUOTA_INFORMATION`](#pfile_get_quota_information)
- [`PFILE_ID_BOTH_DIR_INFORMATION`](#pfile_id_both_dir_information)
- [`PFILE_ID_EXTD_BOTH_DIR_INFORMATION`](#pfile_id_extd_both_dir_information)
- [`PFILE_ID_EXTD_DIR_INFORMATION`](#pfile_id_extd_dir_information)
- [`PFILE_ID_FULL_DIR_INFORMATION`](#pfile_id_full_dir_information)
- [`PFILE_ID_GLOBAL_TX_DIR_INFORMATION`](#pfile_id_global_tx_dir_information)
- [`PFILE_ID_INFORMATION`](#pfile_id_information)
- [`PFILE_INFORMATION_CLASS`](#pfile_information_class)
- [`PFILE_INTEGRITY_STREAM_INFORMATION`](#pfile_integrity_stream_information)
- [`PFILE_INTERNAL_INFORMATION`](#pfile_internal_information)
- [`PFILE_IOSTATUSBLOCK_RANGE_INFORMATION`](#pfile_iostatusblock_range_information)
- [`PFILE_IO_COMPLETION_INFORMATION`](#pfile_io_completion_information)
- [`PFILE_IO_COMPLETION_NOTIFICATION_INFORMATION`](#pfile_io_completion_notification_information)
- [`PFILE_IO_PRIORITY_HINT_INFORMATION`](#pfile_io_priority_hint_information)
- [`PFILE_IO_PRIORITY_HINT_INFORMATION_EX`](#pfile_io_priority_hint_information_ex)
- [`PFILE_IS_REMOTE_DEVICE_INFORMATION`](#pfile_is_remote_device_information)
- [`PFILE_LINKS_INFORMATION`](#pfile_links_information)
- [`PFILE_LINK_ENTRY_FULL_ID_INFORMATION`](#pfile_link_entry_full_id_information)
- [`PFILE_LINK_ENTRY_INFORMATION`](#pfile_link_entry_information)
- [`PFILE_LINK_INFORMATION`](#pfile_link_information)
- [`PFILE_MAILSLOT_PEEK_BUFFER`](#pfile_mailslot_peek_buffer)
- [`PFILE_MAILSLOT_QUERY_INFORMATION`](#pfile_mailslot_query_information)
- [`PFILE_MAILSLOT_SET_INFORMATION`](#pfile_mailslot_set_information)
- [`PFILE_MEMORY_PARTITION_INFORMATION`](#pfile_memory_partition_information)
- [`PFILE_MODE_INFORMATION`](#pfile_mode_information)
- [`PFILE_MOVE_CLUSTER_INFORMATION`](#pfile_move_cluster_information)
- [`PFILE_NAMES_INFORMATION`](#pfile_names_information)
- [`PFILE_NAME_INFORMATION`](#pfile_name_information)
- [`PFILE_NETWORK_OPEN_INFORMATION`](#pfile_network_open_information)
- [`PFILE_NETWORK_PHYSICAL_NAME_INFORMATION`](#pfile_network_physical_name_information)
- [`PFILE_NUMA_NODE_INFORMATION`](#pfile_numa_node_information)
- [`PFILE_OBJECTID_INFORMATION`](#pfile_objectid_information)
- [`PFILE_PIPE_ASSIGN_EVENT_BUFFER`](#pfile_pipe_assign_event_buffer)
- [`PFILE_PIPE_CLIENT_PROCESS_BUFFER`](#pfile_pipe_client_process_buffer)
- [`PFILE_PIPE_CLIENT_PROCESS_BUFFER_EX`](#pfile_pipe_client_process_buffer_ex)
- [`PFILE_PIPE_EVENT_BUFFER`](#pfile_pipe_event_buffer)
- [`PFILE_PIPE_INFORMATION`](#pfile_pipe_information)
- [`PFILE_PIPE_LOCAL_INFORMATION`](#pfile_pipe_local_information)
- [`PFILE_PIPE_PEEK_BUFFER`](#pfile_pipe_peek_buffer)
- [`PFILE_PIPE_REMOTE_INFORMATION`](#pfile_pipe_remote_information)
- [`PFILE_PIPE_WAIT_FOR_BUFFER`](#pfile_pipe_wait_for_buffer)
- [`PFILE_POSITION_INFORMATION`](#pfile_position_information)
- [`PFILE_PROCESS_IDS_USING_FILE_INFORMATION`](#pfile_process_ids_using_file_information)
- [`PFILE_QUOTA_INFORMATION`](#pfile_quota_information)
- [`PFILE_REMOTE_PROTOCOL_INFORMATION`](#pfile_remote_protocol_information)
- [`PFILE_RENAME_INFORMATION`](#pfile_rename_information)
- [`PFILE_REPARSE_POINT_INFORMATION`](#pfile_reparse_point_information)
- [`PFILE_SFIO_RESERVE_INFORMATION`](#pfile_sfio_reserve_information)
- [`PFILE_SFIO_VOLUME_INFORMATION`](#pfile_sfio_volume_information)
- [`PFILE_STANDARD_INFORMATION`](#pfile_standard_information)
- [`PFILE_STANDARD_INFORMATION_EX`](#pfile_standard_information_ex)
- [`PFILE_STANDARD_LINK_INFORMATION`](#pfile_standard_link_information)
- [`PFILE_STAT_INFORMATION`](#pfile_stat_information)
- [`PFILE_STAT_LX_INFORMATION`](#pfile_stat_lx_information)
- [`PFILE_STREAM_INFORMATION`](#pfile_stream_information)
- [`PFILE_TRACKING_INFORMATION`](#pfile_tracking_information)
- [`PFILE_VALID_DATA_LENGTH_INFORMATION`](#pfile_valid_data_length_information)
- [`PFILE_VOLUME_NAME_INFORMATION`](#pfile_volume_name_information)
- [`PFS_INFORMATION_CLASS`](#pfs_information_class)
- [`PINTERFACE_TYPE`](#pinterface_type)
- [`PIO_APC_ROUTINE`](#pio_apc_routine)
- [`PIO_COMPLETION_BASIC_INFORMATION`](#pio_completion_basic_information)
- [`PIO_STATUS_BLOCK`](#pio_status_block)
- [`PREPARSE_DATA_BUFFER`](#preparse_data_buffer)

---

## ntapi::ntioapi::BUS_DATA_TYPE

*Type Alias*: `u32`



## ntapi::ntioapi::CBus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::CHECKSUM_ENFORCEMENT_OFF

*Constant*: `u32`



## ntapi::ntioapi::CbusConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::Cmos

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::Compatible

*Constant*: `DMA_SPEED`



## ntapi::ntioapi::ConfigurationSpaceUndefined

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::DEVICE_NAMED_PIPE

*Constant*: `crate::string::UTF16Const`

"\Device\NamedPipe\"



## ntapi::ntioapi::DMA_SPEED

*Type Alias*: `u32`



## ntapi::ntioapi::DMA_WIDTH

*Type Alias*: `u32`



## ntapi::ntioapi::Eisa

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::EisaConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::FILE_128_BYTE_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_256_BYTE_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_32_BYTE_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_512_BYTE_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_64_BYTE_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_ACCESS_INFORMATION

*Struct*

**Fields:**
- `AccessFlags: winapi::um::winnt::ACCESS_MASK`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ACCESS_INFORMATION`



## ntapi::ntioapi::FILE_ALIGNMENT_INFORMATION

*Struct*

**Fields:**
- `AlignmentRequirement: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ALIGNMENT_INFORMATION`



## ntapi::ntioapi::FILE_ALLOCATION_INFORMATION

*Struct*

**Fields:**
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ALLOCATION_INFORMATION`



## ntapi::ntioapi::FILE_ALL_INFORMATION

*Struct*

**Fields:**
- `BasicInformation: FILE_BASIC_INFORMATION`
- `StandardInformation: FILE_STANDARD_INFORMATION`
- `InternalInformation: FILE_INTERNAL_INFORMATION`
- `EaInformation: FILE_EA_INFORMATION`
- `AccessInformation: FILE_ACCESS_INFORMATION`
- `PositionInformation: FILE_POSITION_INFORMATION`
- `ModeInformation: FILE_MODE_INFORMATION`
- `AlignmentInformation: FILE_ALIGNMENT_INFORMATION`
- `NameInformation: FILE_NAME_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ALL_INFORMATION`



## ntapi::ntioapi::FILE_ATTRIBUTE_TAG_INFORMATION

*Struct*

**Fields:**
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `ReparseTag: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ATTRIBUTE_TAG_INFORMATION`



## ntapi::ntioapi::FILE_AUTOGENERATED_DEVICE_NAME

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_BASIC_INFORMATION

*Struct*

**Fields:**
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_BASIC_INFORMATION`



## ntapi::ntioapi::FILE_BOTH_DIR_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `FileIndex: winapi::shared::ntdef::ULONG`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `EaSize: winapi::shared::ntdef::ULONG`
- `ShortNameLength: winapi::shared::ntdef::CCHAR`
- `ShortName: [winapi::shared::ntdef::WCHAR; 12]`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_BOTH_DIR_INFORMATION`



## ntapi::ntioapi::FILE_BYTE_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_CASE_SENSITIVE_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_CASE_SENSITIVE_INFORMATION`



## ntapi::ntioapi::FILE_CHARACTERISTIC_CSV

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_CHARACTERISTIC_PNP_DEVICE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_CHARACTERISTIC_TS_DEVICE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_CHARACTERISTIC_WEBDAV_DEVICE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_COMPLETE_IF_OPLOCKED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_COMPLETION_INFORMATION

*Struct*

**Fields:**
- `Port: winapi::shared::ntdef::HANDLE`
- `Key: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_COMPLETION_INFORMATION`



## ntapi::ntioapi::FILE_COMPRESSION_INFORMATION

*Struct*

**Fields:**
- `CompressedFileSize: winapi::shared::ntdef::LARGE_INTEGER`
- `CompressionFormat: winapi::shared::ntdef::USHORT`
- `CompressionUnitShift: winapi::shared::ntdef::UCHAR`
- `ChunkShift: winapi::shared::ntdef::UCHAR`
- `ClusterShift: winapi::shared::ntdef::UCHAR`
- `Reserved: [winapi::shared::ntdef::UCHAR; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_COMPRESSION_INFORMATION`



## ntapi::ntioapi::FILE_COPY_STRUCTURED_STORAGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_CREATE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_CREATED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_CREATE_TREE_CONNECTION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_DELETE_ON_CLOSE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_DEVICE_ALLOW_APPCONTAINER_TRAVERSAL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_DEVICE_IS_MOUNTED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_DEVICE_SECURE_OPEN

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_DIRECTORY_FILE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_DIRECTORY_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `FileIndex: winapi::shared::ntdef::ULONG`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_DIRECTORY_INFORMATION`



## ntapi::ntioapi::FILE_DISALLOW_EXCLUSIVE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_DISPOSITION_INFORMATION

*Struct*

**Fields:**
- `DeleteFileA: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_DISPOSITION_INFORMATION`



## ntapi::ntioapi::FILE_DOES_NOT_EXIST

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_INFORMATION

*Struct*

**Fields:**
- `EaSize: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_EA_INFORMATION`



## ntapi::ntioapi::FILE_EA_TYPE_ASCII

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_TYPE_ASN1

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_TYPE_BINARY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_TYPE_BITMAP

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_TYPE_EA

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_TYPE_FAMILY_IDS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_TYPE_ICON

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_TYPE_METAFILE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_TYPE_MVMT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_EA_TYPE_MVST

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_END_OF_FILE_INFORMATION

*Struct*

**Fields:**
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_END_OF_FILE_INFORMATION`



## ntapi::ntioapi::FILE_EXISTS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_FLOPPY_DISKETTE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_FS_ATTRIBUTE_INFORMATION

*Struct*

**Fields:**
- `FileSystemAttributes: winapi::shared::ntdef::ULONG`
- `MaximumComponentNameLength: winapi::shared::ntdef::LONG`
- `FileSystemNameLength: winapi::shared::ntdef::ULONG`
- `FileSystemName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_ATTRIBUTE_INFORMATION`



## ntapi::ntioapi::FILE_FS_CONTROL_INFORMATION

*Struct*

**Fields:**
- `FreeSpaceStartFiltering: winapi::shared::ntdef::LARGE_INTEGER`
- `FreeSpaceThreshold: winapi::shared::ntdef::LARGE_INTEGER`
- `FreeSpaceStopFiltering: winapi::shared::ntdef::LARGE_INTEGER`
- `DefaultQuotaThreshold: winapi::shared::ntdef::LARGE_INTEGER`
- `DefaultQuotaLimit: winapi::shared::ntdef::LARGE_INTEGER`
- `FileSystemControlFlags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_CONTROL_INFORMATION`



## ntapi::ntioapi::FILE_FS_DATA_COPY_INFORMATION

*Struct*

**Fields:**
- `NumberOfCopies: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_DATA_COPY_INFORMATION`



## ntapi::ntioapi::FILE_FS_DEVICE_INFORMATION

*Struct*

**Fields:**
- `DeviceType: winapi::shared::minwindef::DWORD`
- `Characteristics: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_DEVICE_INFORMATION`



## ntapi::ntioapi::FILE_FS_DRIVER_PATH_INFORMATION

*Struct*

**Fields:**
- `DriverInPath: winapi::shared::ntdef::BOOLEAN`
- `DriverNameLength: winapi::shared::ntdef::ULONG`
- `DriverName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_DRIVER_PATH_INFORMATION`



## ntapi::ntioapi::FILE_FS_FULL_SIZE_INFORMATION

*Struct*

**Fields:**
- `TotalAllocationUnits: winapi::shared::ntdef::LARGE_INTEGER`
- `CallerAvailableAllocationUnits: winapi::shared::ntdef::LARGE_INTEGER`
- `ActualAvailableAllocationUnits: winapi::shared::ntdef::LARGE_INTEGER`
- `SectorsPerAllocationUnit: winapi::shared::ntdef::ULONG`
- `BytesPerSector: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_FULL_SIZE_INFORMATION`



## ntapi::ntioapi::FILE_FS_FULL_SIZE_INFORMATION_EX

*Struct*

**Fields:**
- `ActualTotalAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `ActualAvailableAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `ActualPoolUnavailableAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `CallerTotalAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `CallerAvailableAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `CallerPoolUnavailableAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `UsedAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `TotalReservedAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `VolumeStorageReserveAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `AvailableCommittedAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `PoolAvailableAllocationUnits: winapi::shared::ntdef::ULONGLONG`
- `SectorsPerAllocationUnit: winapi::shared::ntdef::ULONG`
- `BytesPerSector: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_FULL_SIZE_INFORMATION_EX`



## ntapi::ntioapi::FILE_FS_LABEL_INFORMATION

*Struct*

**Fields:**
- `VolumeLabelLength: winapi::shared::ntdef::ULONG`
- `VolumeLabel: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_LABEL_INFORMATION`



## ntapi::ntioapi::FILE_FS_METADATA_SIZE_INFORMATION

*Struct*

**Fields:**
- `TotalMetadataAllocationUnits: winapi::shared::ntdef::LARGE_INTEGER`
- `SectorsPerAllocationUnit: winapi::shared::ntdef::ULONG`
- `BytesPerSector: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_METADATA_SIZE_INFORMATION`



## ntapi::ntioapi::FILE_FS_OBJECTID_INFORMATION

*Struct*

**Fields:**
- `ObjectId: [winapi::shared::ntdef::UCHAR; 16]`
- `ExtendedInfo: [winapi::shared::ntdef::UCHAR; 48]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_OBJECTID_INFORMATION`



## ntapi::ntioapi::FILE_FS_SECTOR_SIZE_INFORMATION

*Struct*

**Fields:**
- `LogicalBytesPerSector: winapi::shared::ntdef::ULONG`
- `PhysicalBytesPerSectorForAtomicity: winapi::shared::ntdef::ULONG`
- `PhysicalBytesPerSectorForPerformance: winapi::shared::ntdef::ULONG`
- `FileSystemEffectivePhysicalBytesPerSectorForAtomicity: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::ULONG`
- `ByteOffsetForSectorAlignment: winapi::shared::ntdef::ULONG`
- `ByteOffsetForPartitionAlignment: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_SECTOR_SIZE_INFORMATION`



## ntapi::ntioapi::FILE_FS_SIZE_INFORMATION

*Struct*

**Fields:**
- `TotalAllocationUnits: winapi::shared::ntdef::LARGE_INTEGER`
- `AvailableAllocationUnits: winapi::shared::ntdef::LARGE_INTEGER`
- `SectorsPerAllocationUnit: winapi::shared::ntdef::ULONG`
- `BytesPerSector: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_SIZE_INFORMATION`



## ntapi::ntioapi::FILE_FS_VOLUME_FLAGS_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_VOLUME_FLAGS_INFORMATION`



## ntapi::ntioapi::FILE_FS_VOLUME_INFORMATION

*Struct*

**Fields:**
- `VolumeCreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `VolumeSerialNumber: winapi::shared::ntdef::ULONG`
- `VolumeLabelLength: winapi::shared::ntdef::ULONG`
- `SupportsObjects: winapi::shared::ntdef::BOOLEAN`
- `VolumeLabel: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FS_VOLUME_INFORMATION`



## ntapi::ntioapi::FILE_FULL_DIR_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `FileIndex: winapi::shared::ntdef::ULONG`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `EaSize: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FULL_DIR_INFORMATION`



## ntapi::ntioapi::FILE_FULL_EA_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `Flags: winapi::shared::ntdef::UCHAR`
- `EaNameLength: winapi::shared::ntdef::UCHAR`
- `EaValueLength: winapi::shared::ntdef::USHORT`
- `EaName: [winapi::shared::ntdef::CHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_FULL_EA_INFORMATION`



## ntapi::ntioapi::FILE_GET_EA_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `EaNameLength: winapi::shared::ntdef::UCHAR`
- `EaName: [winapi::shared::ntdef::CHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_GET_EA_INFORMATION`



## ntapi::ntioapi::FILE_GET_QUOTA_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `SidLength: winapi::shared::ntdef::ULONG`
- `Sid: winapi::um::winnt::SID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_GET_QUOTA_INFORMATION`



## ntapi::ntioapi::FILE_ID_BOTH_DIR_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `FileIndex: winapi::shared::ntdef::ULONG`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `EaSize: winapi::shared::ntdef::ULONG`
- `ShortNameLength: winapi::shared::ntdef::CCHAR`
- `ShortName: [winapi::shared::ntdef::WCHAR; 12]`
- `FileId: winapi::shared::ntdef::LARGE_INTEGER`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ID_BOTH_DIR_INFORMATION`



## ntapi::ntioapi::FILE_ID_EXTD_BOTH_DIR_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `FileIndex: winapi::shared::ntdef::ULONG`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `EaSize: winapi::shared::ntdef::ULONG`
- `ReparsePointTag: winapi::shared::ntdef::ULONG`
- `FileId: winapi::um::winnt::FILE_ID_128`
- `ShortNameLength: winapi::shared::ntdef::CCHAR`
- `ShortName: [winapi::shared::ntdef::WCHAR; 12]`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ID_EXTD_BOTH_DIR_INFORMATION`



## ntapi::ntioapi::FILE_ID_EXTD_DIR_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `FileIndex: winapi::shared::ntdef::ULONG`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `EaSize: winapi::shared::ntdef::ULONG`
- `ReparsePointTag: winapi::shared::ntdef::ULONG`
- `FileId: winapi::um::winnt::FILE_ID_128`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ID_EXTD_DIR_INFORMATION`



## ntapi::ntioapi::FILE_ID_FULL_DIR_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `FileIndex: winapi::shared::ntdef::ULONG`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `EaSize: winapi::shared::ntdef::ULONG`
- `FileId: winapi::shared::ntdef::LARGE_INTEGER`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ID_FULL_DIR_INFORMATION`



## ntapi::ntioapi::FILE_ID_GLOBAL_TX_DIR_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `FileIndex: winapi::shared::ntdef::ULONG`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileId: winapi::shared::ntdef::LARGE_INTEGER`
- `LockingTransactionId: winapi::shared::guiddef::GUID`
- `TxInfoFlags: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ID_GLOBAL_TX_DIR_INFORMATION`



## ntapi::ntioapi::FILE_ID_GLOBAL_TX_DIR_INFO_FLAG_VISIBLE_OUTSIDE_TX

*Constant*: `u32`



## ntapi::ntioapi::FILE_ID_GLOBAL_TX_DIR_INFO_FLAG_VISIBLE_TO_TX

*Constant*: `u32`



## ntapi::ntioapi::FILE_ID_GLOBAL_TX_DIR_INFO_FLAG_WRITELOCKED

*Constant*: `u32`



## ntapi::ntioapi::FILE_ID_INFORMATION

*Struct*

**Fields:**
- `VolumeSerialNumber: winapi::shared::ntdef::ULONGLONG`
- `FileId: winapi::um::winnt::FILE_ID_128`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_ID_INFORMATION`



## ntapi::ntioapi::FILE_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntioapi::FILE_INTEGRITY_STREAM_INFORMATION

*Struct*

**Fields:**
- `ChecksumAlgorithm: winapi::shared::ntdef::USHORT`
- `ChecksumChunkShift: winapi::shared::ntdef::UCHAR`
- `ClusterShift: winapi::shared::ntdef::UCHAR`
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_INTEGRITY_STREAM_INFORMATION`



## ntapi::ntioapi::FILE_INTERNAL_INFORMATION

*Struct*

**Fields:**
- `IndexNumber: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_INTERNAL_INFORMATION`



## ntapi::ntioapi::FILE_IOSTATUSBLOCK_RANGE_INFORMATION

*Struct*

**Fields:**
- `IoStatusBlockRange: winapi::shared::ntdef::PUCHAR`
- `Length: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_IOSTATUSBLOCK_RANGE_INFORMATION`



## ntapi::ntioapi::FILE_IO_COMPLETION_INFORMATION

*Struct*

**Fields:**
- `KeyContext: winapi::shared::ntdef::PVOID`
- `ApcContext: winapi::shared::ntdef::PVOID`
- `IoStatusBlock: IO_STATUS_BLOCK`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_IO_COMPLETION_INFORMATION`



## ntapi::ntioapi::FILE_IO_COMPLETION_NOTIFICATION_INFORMATION

*Struct*

**Fields:**
- `Flags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_IO_COMPLETION_NOTIFICATION_INFORMATION`



## ntapi::ntioapi::FILE_IO_PRIORITY_HINT_INFORMATION

*Struct*

**Fields:**
- `PriorityHint: IO_PRIORITY_HINT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_IO_PRIORITY_HINT_INFORMATION`



## ntapi::ntioapi::FILE_IO_PRIORITY_HINT_INFORMATION_EX

*Struct*

**Fields:**
- `PriorityHint: IO_PRIORITY_HINT`
- `BoostOutstanding: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_IO_PRIORITY_HINT_INFORMATION_EX`



## ntapi::ntioapi::FILE_IS_REMOTE_DEVICE_INFORMATION

*Struct*

**Fields:**
- `IsRemote: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_IS_REMOTE_DEVICE_INFORMATION`



## ntapi::ntioapi::FILE_LINKS_INFORMATION

*Struct*

**Fields:**
- `BytesNeeded: winapi::shared::ntdef::ULONG`
- `EntriesReturned: winapi::shared::ntdef::ULONG`
- `Entry: FILE_LINK_ENTRY_INFORMATION`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_LINKS_INFORMATION`



## ntapi::ntioapi::FILE_LINK_ENTRY_FULL_ID_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `ParentFileId: winapi::um::winnt::FILE_ID_128`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_LINK_ENTRY_FULL_ID_INFORMATION`



## ntapi::ntioapi::FILE_LINK_ENTRY_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `ParentFileId: winapi::shared::ntdef::LONGLONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_LINK_ENTRY_INFORMATION`



## ntapi::ntioapi::FILE_LINK_INFORMATION

*Struct*

**Fields:**
- `ReplaceIfExists: winapi::shared::ntdef::BOOLEAN`
- `RootDirectory: winapi::shared::ntdef::HANDLE`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_LINK_INFORMATION`



## ntapi::ntioapi::FILE_LONG_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_MAILSLOT_PEEK_BUFFER

*Struct*

**Fields:**
- `ReadDataAvailable: winapi::shared::ntdef::ULONG`
- `NumberOfMessages: winapi::shared::ntdef::ULONG`
- `MessageLength: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_MAILSLOT_PEEK_BUFFER`



## ntapi::ntioapi::FILE_MAILSLOT_QUERY_INFORMATION

*Struct*

**Fields:**
- `MaximumMessageSize: winapi::shared::ntdef::ULONG`
- `MailslotQuota: winapi::shared::ntdef::ULONG`
- `NextMessageSize: winapi::shared::ntdef::ULONG`
- `MessagesAvailable: winapi::shared::ntdef::ULONG`
- `ReadTimeout: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_MAILSLOT_QUERY_INFORMATION`



## ntapi::ntioapi::FILE_MAILSLOT_SET_INFORMATION

*Struct*

**Fields:**
- `ReadTimeout: winapi::shared::ntdef::PLARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_MAILSLOT_SET_INFORMATION`



## ntapi::ntioapi::FILE_MAXIMUM_DISPOSITION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_MEMORY_PARTITION_INFORMATION

*Struct*

**Fields:**
- `OwnerPartitionHandle: winapi::shared::ntdef::HANDLE`
- `Flags: FILE_MEMORY_PARTITION_INFORMATION_Flags`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_MEMORY_PARTITION_INFORMATION`



## ntapi::ntioapi::FILE_MEMORY_PARTITION_INFORMATION_Flags

*Union*

**Fields:**
- `s: FILE_MEMORY_PARTITION_INFORMATION_Flags_s`
- `AllFlags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_MEMORY_PARTITION_INFORMATION_Flags`



## ntapi::ntioapi::FILE_MEMORY_PARTITION_INFORMATION_Flags_s

*Struct*

**Fields:**
- `NoCrossPartitionAccess: winapi::shared::ntdef::UCHAR`
- `Spare: [winapi::shared::ntdef::UCHAR; 3]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_MEMORY_PARTITION_INFORMATION_Flags_s`



## ntapi::ntioapi::FILE_MODE_INFORMATION

*Struct*

**Fields:**
- `Mode: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_MODE_INFORMATION`



## ntapi::ntioapi::FILE_MOVE_CLUSTER_INFORMATION

*Struct*

**Fields:**
- `ClusterCount: winapi::shared::ntdef::ULONG`
- `RootDirectory: winapi::shared::ntdef::HANDLE`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_MOVE_CLUSTER_INFORMATION`



## ntapi::ntioapi::FILE_NAMES_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `FileIndex: winapi::shared::ntdef::ULONG`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_NAMES_INFORMATION`



## ntapi::ntioapi::FILE_NAME_INFORMATION

*Struct*

**Fields:**
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_NAME_INFORMATION`



## ntapi::ntioapi::FILE_NEED_EA

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_NETWORK_OPEN_INFORMATION

*Struct*

**Fields:**
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_NETWORK_OPEN_INFORMATION`



## ntapi::ntioapi::FILE_NETWORK_PHYSICAL_NAME_INFORMATION

*Struct*

**Fields:**
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_NETWORK_PHYSICAL_NAME_INFORMATION`



## ntapi::ntioapi::FILE_NON_DIRECTORY_FILE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_NO_COMPRESSION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_NO_EA_KNOWLEDGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_NO_INTERMEDIATE_BUFFERING

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_NUMA_NODE_INFORMATION

*Struct*

**Fields:**
- `NodeNumber: winapi::shared::ntdef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_NUMA_NODE_INFORMATION`



## ntapi::ntioapi::FILE_OBJECTID_INFORMATION

*Struct*

**Fields:**
- `FileReference: winapi::shared::ntdef::LONGLONG`
- `ObjectId: [winapi::shared::ntdef::UCHAR; 16]`
- `u: FILE_OBJECTID_INFORMATION_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_OBJECTID_INFORMATION`



## ntapi::ntioapi::FILE_OBJECTID_INFORMATION_u

*Union*

**Fields:**
- `s: FILE_OBJECTID_INFORMATION_u_s`
- `ExtendedInfo: [winapi::shared::ntdef::UCHAR; 48]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_OBJECTID_INFORMATION_u`



## ntapi::ntioapi::FILE_OBJECTID_INFORMATION_u_s

*Struct*

**Fields:**
- `BirthVolumeId: [winapi::shared::ntdef::UCHAR; 16]`
- `BirthObjectId: [winapi::shared::ntdef::UCHAR; 16]`
- `DomainId: [winapi::shared::ntdef::UCHAR; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_OBJECTID_INFORMATION_u_s`



## ntapi::ntioapi::FILE_OCTA_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPEN

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPENED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPEN_BY_FILE_ID

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPEN_FOR_BACKUP_INTENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPEN_FOR_FREE_SPACE_QUERY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPEN_FOR_RECOVERY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPEN_IF

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPEN_NO_RECALL

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPEN_REPARSE_POINT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OPEN_REQUIRING_OPLOCK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OVERWRITE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OVERWRITE_IF

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_OVERWRITTEN

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_ACCEPT_REMOTE_CLIENTS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_ASSIGN_EVENT_BUFFER

*Struct*

**Fields:**
- `EventHandle: winapi::shared::ntdef::HANDLE`
- `KeyValue: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PIPE_ASSIGN_EVENT_BUFFER`



## ntapi::ntioapi::FILE_PIPE_BYTE_STREAM_MODE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_BYTE_STREAM_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_CLIENT_END

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_CLIENT_PROCESS_BUFFER

*Struct*

**Fields:**
- `ClientSession: winapi::shared::ntdef::PVOID`
- `ClientProcess: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PIPE_CLIENT_PROCESS_BUFFER`



## ntapi::ntioapi::FILE_PIPE_CLIENT_PROCESS_BUFFER_EX

*Struct*

**Fields:**
- `ClientSession: winapi::shared::ntdef::PVOID`
- `ClientProcess: winapi::shared::ntdef::PVOID`
- `ClientComputerNameLength: winapi::shared::ntdef::USHORT`
- `ClientComputerBuffer: [winapi::shared::ntdef::WCHAR; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PIPE_CLIENT_PROCESS_BUFFER_EX`



## ntapi::ntioapi::FILE_PIPE_CLOSING_STATE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_COMPLETE_OPERATION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_COMPUTER_NAME_LENGTH

*Constant*: `usize`



## ntapi::ntioapi::FILE_PIPE_CONNECTED_STATE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_DISCONNECTED_STATE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_EVENT_BUFFER

*Struct*

**Fields:**
- `NamedPipeState: winapi::shared::ntdef::ULONG`
- `EntryType: winapi::shared::ntdef::ULONG`
- `ByteCount: winapi::shared::ntdef::ULONG`
- `KeyValue: winapi::shared::ntdef::ULONG`
- `NumberRequests: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PIPE_EVENT_BUFFER`



## ntapi::ntioapi::FILE_PIPE_FULL_DUPLEX

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_INBOUND

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_INFORMATION

*Struct*

**Fields:**
- `ReadMode: winapi::shared::ntdef::ULONG`
- `CompletionMode: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PIPE_INFORMATION`



## ntapi::ntioapi::FILE_PIPE_LISTENING_STATE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_LOCAL_INFORMATION

*Struct*

**Fields:**
- `NamedPipeType: winapi::shared::ntdef::ULONG`
- `NamedPipeConfiguration: winapi::shared::ntdef::ULONG`
- `MaximumInstances: winapi::shared::ntdef::ULONG`
- `CurrentInstances: winapi::shared::ntdef::ULONG`
- `InboundQuota: winapi::shared::ntdef::ULONG`
- `ReadDataAvailable: winapi::shared::ntdef::ULONG`
- `OutboundQuota: winapi::shared::ntdef::ULONG`
- `WriteQuotaAvailable: winapi::shared::ntdef::ULONG`
- `NamedPipeState: winapi::shared::ntdef::ULONG`
- `NamedPipeEnd: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PIPE_LOCAL_INFORMATION`



## ntapi::ntioapi::FILE_PIPE_MESSAGE_MODE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_MESSAGE_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_OUTBOUND

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_PEEK_BUFFER

*Struct*

**Fields:**
- `NamedPipeState: winapi::shared::ntdef::ULONG`
- `ReadDataAvailable: winapi::shared::ntdef::ULONG`
- `NumberOfMessages: winapi::shared::ntdef::ULONG`
- `MessageLength: winapi::shared::ntdef::ULONG`
- `Data: [winapi::shared::ntdef::CHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PIPE_PEEK_BUFFER`



## ntapi::ntioapi::FILE_PIPE_QUEUE_OPERATION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_READ_DATA

*Constant*: `u32`



## ntapi::ntioapi::FILE_PIPE_REJECT_REMOTE_CLIENTS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_REMOTE_INFORMATION

*Struct*

**Fields:**
- `CollectDataTime: winapi::shared::ntdef::LARGE_INTEGER`
- `MaximumCollectionCount: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PIPE_REMOTE_INFORMATION`



## ntapi::ntioapi::FILE_PIPE_SERVER_END

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_TYPE_VALID_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_PIPE_WAIT_FOR_BUFFER

*Struct*

**Fields:**
- `Timeout: winapi::shared::ntdef::LARGE_INTEGER`
- `NameLength: winapi::shared::ntdef::ULONG`
- `TimeoutSpecified: winapi::shared::ntdef::BOOLEAN`
- `Name: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PIPE_WAIT_FOR_BUFFER`



## ntapi::ntioapi::FILE_PIPE_WRITE_SPACE

*Constant*: `u32`



## ntapi::ntioapi::FILE_PORTABLE_DEVICE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_POSITION_INFORMATION

*Struct*

**Fields:**
- `CurrentByteOffset: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_POSITION_INFORMATION`



## ntapi::ntioapi::FILE_PROCESS_IDS_USING_FILE_INFORMATION

*Struct*

**Fields:**
- `NumberOfProcessIdsInList: winapi::shared::ntdef::ULONG`
- `ProcessIdList: [winapi::shared::basetsd::ULONG_PTR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_PROCESS_IDS_USING_FILE_INFORMATION`



## ntapi::ntioapi::FILE_QUAD_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_QUOTA_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `SidLength: winapi::shared::ntdef::ULONG`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `QuotaUsed: winapi::shared::ntdef::LARGE_INTEGER`
- `QuotaThreshold: winapi::shared::ntdef::LARGE_INTEGER`
- `QuotaLimit: winapi::shared::ntdef::LARGE_INTEGER`
- `Sid: winapi::um::winnt::SID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_QUOTA_INFORMATION`



## ntapi::ntioapi::FILE_RANDOM_ACCESS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_READ_ONLY_DEVICE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_REMOTE_DEVICE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_REMOTE_PROTOCOL_INFORMATION

*Struct*

**Fields:**
- `StructureVersion: winapi::shared::ntdef::USHORT`
- `StructureSize: winapi::shared::ntdef::USHORT`
- `Protocol: winapi::shared::ntdef::ULONG`
- `ProtocolMajorVersion: winapi::shared::ntdef::USHORT`
- `ProtocolMinorVersion: winapi::shared::ntdef::USHORT`
- `ProtocolRevision: winapi::shared::ntdef::USHORT`
- `Reserved: winapi::shared::ntdef::USHORT`
- `Flags: winapi::shared::ntdef::ULONG`
- `GenericReserved: FILE_REMOTE_PROTOCOL_INFORMATION_GenericReserved`
- `ProtocolSpecific: FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_REMOTE_PROTOCOL_INFORMATION`



## ntapi::ntioapi::FILE_REMOTE_PROTOCOL_INFORMATION_GenericReserved

*Struct*

**Fields:**
- `Reserved: [winapi::shared::ntdef::ULONG; 8]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_REMOTE_PROTOCOL_INFORMATION_GenericReserved`



## ntapi::ntioapi::FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific

*Union*

**Fields:**
- `Smb2: FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2`
- `Reserved: [winapi::shared::ntdef::ULONG; 16]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific`



## ntapi::ntioapi::FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2

*Struct*

**Fields:**
- `Server: FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2_Server`
- `Share: FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2_Share`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2`



## ntapi::ntioapi::FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2_Server

*Struct*

**Fields:**
- `Capabilities: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2_Server`



## ntapi::ntioapi::FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2_Share

*Struct*

**Fields:**
- `Capabilities: winapi::shared::ntdef::ULONG`
- `CachingFlags: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_REMOTE_PROTOCOL_INFORMATION_ProtocolSpecific_Smb2_Share`



## ntapi::ntioapi::FILE_REMOVABLE_MEDIA

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_RENAME_INFORMATION

*Struct*

**Fields:**
- `ReplaceIfExists: winapi::shared::ntdef::BOOLEAN`
- `RootDirectory: winapi::shared::ntdef::HANDLE`
- `FileNameLength: winapi::shared::ntdef::ULONG`
- `FileName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_RENAME_INFORMATION`



## ntapi::ntioapi::FILE_REPARSE_POINT_INFORMATION

*Struct*

**Fields:**
- `FileReference: winapi::shared::ntdef::LONGLONG`
- `Tag: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_REPARSE_POINT_INFORMATION`



## ntapi::ntioapi::FILE_RESERVE_OPFILTER

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_SEQUENTIAL_ONLY

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_SESSION_AWARE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_SFIO_RESERVE_INFORMATION

*Struct*

**Fields:**
- `RequestsPerPeriod: winapi::shared::ntdef::ULONG`
- `Period: winapi::shared::ntdef::ULONG`
- `RetryFailures: winapi::shared::ntdef::BOOLEAN`
- `Discardable: winapi::shared::ntdef::BOOLEAN`
- `RequestSize: winapi::shared::ntdef::ULONG`
- `NumOutstandingRequests: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_SFIO_RESERVE_INFORMATION`



## ntapi::ntioapi::FILE_SFIO_VOLUME_INFORMATION

*Struct*

**Fields:**
- `MaximumRequestsPerPeriod: winapi::shared::ntdef::ULONG`
- `MinimumPeriod: winapi::shared::ntdef::ULONG`
- `MinimumTransferSize: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_SFIO_VOLUME_INFORMATION`



## ntapi::ntioapi::FILE_SKIP_COMPLETION_PORT_ON_SUCCESS

*Constant*: `u32`



## ntapi::ntioapi::FILE_SKIP_SET_EVENT_ON_HANDLE

*Constant*: `u32`



## ntapi::ntioapi::FILE_SKIP_SET_USER_EVENT_ON_FAST_IO

*Constant*: `u32`



## ntapi::ntioapi::FILE_STANDARD_INFORMATION

*Struct*

**Fields:**
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `NumberOfLinks: winapi::shared::ntdef::ULONG`
- `DeletePending: winapi::shared::ntdef::BOOLEAN`
- `Directory: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_STANDARD_INFORMATION`



## ntapi::ntioapi::FILE_STANDARD_INFORMATION_EX

*Struct*

**Fields:**
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `NumberOfLinks: winapi::shared::ntdef::ULONG`
- `DeletePending: winapi::shared::ntdef::BOOLEAN`
- `Directory: winapi::shared::ntdef::BOOLEAN`
- `AlternateStream: winapi::shared::ntdef::BOOLEAN`
- `MetadataAttribute: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_STANDARD_INFORMATION_EX`



## ntapi::ntioapi::FILE_STANDARD_LINK_INFORMATION

*Struct*

**Fields:**
- `NumberOfAccessibleLinks: winapi::shared::ntdef::ULONG`
- `TotalNumberOfLinks: winapi::shared::ntdef::ULONG`
- `DeletePending: winapi::shared::ntdef::BOOLEAN`
- `Directory: winapi::shared::ntdef::BOOLEAN`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_STANDARD_LINK_INFORMATION`



## ntapi::ntioapi::FILE_STAT_INFORMATION

*Struct*

**Fields:**
- `FileId: winapi::shared::ntdef::LARGE_INTEGER`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `ReparseTag: winapi::shared::ntdef::ULONG`
- `NumberOfLinks: winapi::shared::ntdef::ULONG`
- `EffectiveAccess: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_STAT_INFORMATION`



## ntapi::ntioapi::FILE_STAT_LX_INFORMATION

*Struct*

**Fields:**
- `FileId: winapi::shared::ntdef::LARGE_INTEGER`
- `CreationTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastAccessTime: winapi::shared::ntdef::LARGE_INTEGER`
- `LastWriteTime: winapi::shared::ntdef::LARGE_INTEGER`
- `ChangeTime: winapi::shared::ntdef::LARGE_INTEGER`
- `AllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `EndOfFile: winapi::shared::ntdef::LARGE_INTEGER`
- `FileAttributes: winapi::shared::ntdef::ULONG`
- `ReparseTag: winapi::shared::ntdef::ULONG`
- `NumberOfLinks: winapi::shared::ntdef::ULONG`
- `EffectiveAccess: winapi::shared::ntdef::ULONG`
- `LxFlags: winapi::shared::ntdef::ULONG`
- `LxUid: winapi::shared::ntdef::ULONG`
- `LxGid: winapi::shared::ntdef::ULONG`
- `LxMode: winapi::shared::ntdef::ULONG`
- `LxDeviceIdMajor: winapi::shared::ntdef::ULONG`
- `LxDeviceIdMinor: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_STAT_LX_INFORMATION`



## ntapi::ntioapi::FILE_STREAM_INFORMATION

*Struct*

**Fields:**
- `NextEntryOffset: winapi::shared::ntdef::ULONG`
- `StreamNameLength: winapi::shared::ntdef::ULONG`
- `StreamSize: winapi::shared::ntdef::LARGE_INTEGER`
- `StreamAllocationSize: winapi::shared::ntdef::LARGE_INTEGER`
- `StreamName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_STREAM_INFORMATION`



## ntapi::ntioapi::FILE_STRUCTURED_STORAGE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_SUPERSEDE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_SUPERSEDED

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_SYNCHRONOUS_IO_ALERT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_SYNCHRONOUS_IO_NONALERT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_TRACKING_INFORMATION

*Struct*

**Fields:**
- `DestinationFile: winapi::shared::ntdef::HANDLE`
- `ObjectInformationLength: winapi::shared::ntdef::ULONG`
- `ObjectInformation: [winapi::shared::ntdef::CHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_TRACKING_INFORMATION`



## ntapi::ntioapi::FILE_USE_FILE_POINTER_POSITION

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_VALID_DATA_LENGTH_INFORMATION

*Struct*

**Fields:**
- `ValidDataLength: winapi::shared::ntdef::LARGE_INTEGER`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_VALID_DATA_LENGTH_INFORMATION`



## ntapi::ntioapi::FILE_VIRTUAL_VOLUME

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_VOLUME_NAME_INFORMATION

*Struct*

**Fields:**
- `DeviceNameLength: winapi::shared::ntdef::ULONG`
- `DeviceName: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILE_VOLUME_NAME_INFORMATION`



## ntapi::ntioapi::FILE_WORD_ALIGNMENT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_WRITE_ONCE_MEDIA

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_WRITE_THROUGH

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FILE_WRITE_TO_END_OF_FILE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntioapi::FSCTL_MAILSLOT_PEEK

*Constant*: `u32`



## ntapi::ntioapi::FSCTL_PIPE_ASSIGN_EVENT

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_DISCONNECT

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_FLUSH

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_GET_CONNECTION_ATTRIBUTE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_GET_HANDLE_ATTRIBUTE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_GET_PIPE_ATTRIBUTE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_IMPERSONATE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_INTERNAL_READ

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_INTERNAL_READ_OVFLOW

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_INTERNAL_TRANSCEIVE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_INTERNAL_WRITE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_LISTEN

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_PEEK

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_QUERY_CLIENT_PROCESS

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_QUERY_EVENT

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_SET_CLIENT_PROCESS

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_SET_CONNECTION_ATTRIBUTE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_SET_HANDLE_ATTRIBUTE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_SET_PIPE_ATTRIBUTE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_TRANSCEIVE

*Constant*: `u32`



## ntapi::ntioapi::FSTL_PIPE_WAIT

*Constant*: `u32`



## ntapi::ntioapi::FS_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntioapi::FileAccessInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileAlignmentInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileAllInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileAllocationInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileAlternateNameInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileAttributeTagInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileBasicInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileBothDirectoryInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileCaseSensitiveInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileCaseSensitiveInformationForceAccessCheck

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileCompletionInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileCompressionInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileDesiredStorageClassInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileDirectoryInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileDispositionInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileDispositionInformationEx

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileEaInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileEndOfFileInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsAttributeInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsControlInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsDataCopyInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsDeviceInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsDriverPathInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsFullSizeInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsFullSizeInformationEx

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsLabelInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsMaximumInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsMetadataSizeInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsObjectIdInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsSectorSizeInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsSizeInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsVolumeFlagsInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFsVolumeInformation

*Constant*: `FS_INFORMATION_CLASS`



## ntapi::ntioapi::FileFullDirectoryInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileFullEaInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileHardLinkFullIdInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileHardLinkInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIdBothDirectoryInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIdExtdBothDirectoryInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIdExtdDirectoryInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIdFullDirectoryInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIdGlobalTxDirectoryInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIdInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileInternalInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIoCompletionNotificationInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIoPriorityHintInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIoStatusBlockRangeInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileIsRemoteDeviceInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileLinkInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileLinkInformationBypassAccessCheck

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileLinkInformationEx

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileLinkInformationExBypassAccessCheck

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileMailslotQueryInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileMailslotSetInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileMaximumInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileMemoryPartitionInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileModeInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileMoveClusterInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileNameInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileNamesInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileNetworkOpenInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileNetworkPhysicalNameInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileNormalizedNameInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileNumaNodeInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileObjectIdInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FilePipeInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FilePipeLocalInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FilePipeRemoteInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FilePositionInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileProcessIdsUsingFileInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileQuotaInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileRemoteProtocolInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileRenameInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileRenameInformationBypassAccessCheck

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileRenameInformationEx

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileRenameInformationExBypassAccessCheck

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileReparsePointInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileReplaceCompletionInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileSfioReserveInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileSfioVolumeInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileShortNameInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileStandardInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileStandardLinkInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileStatInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileStatLxInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileStorageReserveIdInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileStreamInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileTrackingInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileUnusedInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileValidDataLengthInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::FileVolumeNameInformation

*Constant*: `FILE_INFORMATION_CLASS`



## ntapi::ntioapi::INTERFACE_TYPE

*Type Alias*: `u32`



## ntapi::ntioapi::IO_COMPLETION_BASIC_INFORMATION

*Struct*

**Fields:**
- `Depth: winapi::shared::ntdef::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IO_COMPLETION_BASIC_INFORMATION`



## ntapi::ntioapi::IO_COMPLETION_INFORMATION_CLASS

*Type Alias*: `u32`



## ntapi::ntioapi::IO_COMPLETION_QUERY_STATE

*Constant*: `u32`



## ntapi::ntioapi::IO_PRIORITY_HINT

*Type Alias*: `u32`



## ntapi::ntioapi::IO_SESSION_EVENT

*Type Alias*: `u32`



## ntapi::ntioapi::IO_SESSION_STATE

*Type Alias*: `u32`



## ntapi::ntioapi::IO_STATUS_BLOCK

*Struct*

**Fields:**
- `u: IO_STATUS_BLOCK_u`
- `Information: winapi::shared::basetsd::ULONG_PTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IO_STATUS_BLOCK`



## ntapi::ntioapi::IO_STATUS_BLOCK_u

*Union*

**Fields:**
- `Status: winapi::shared::ntdef::NTSTATUS`
- `Pointer: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> IO_STATUS_BLOCK_u`



## ntapi::ntioapi::InterfaceTypeUndefined

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::Internal

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::InternalPowerBus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::IoCompletionBasicInformation

*Constant*: `IO_COMPLETION_INFORMATION_CLASS`



## ntapi::ntioapi::IoPriorityCritical

*Constant*: `IO_PRIORITY_HINT`



## ntapi::ntioapi::IoPriorityHigh

*Constant*: `IO_PRIORITY_HINT`



## ntapi::ntioapi::IoPriorityLow

*Constant*: `IO_PRIORITY_HINT`



## ntapi::ntioapi::IoPriorityNormal

*Constant*: `IO_PRIORITY_HINT`



## ntapi::ntioapi::IoPriorityVeryLow

*Constant*: `IO_PRIORITY_HINT`



## ntapi::ntioapi::IoSessionEventConnected

*Constant*: `IO_SESSION_EVENT`



## ntapi::ntioapi::IoSessionEventCreated

*Constant*: `IO_SESSION_EVENT`



## ntapi::ntioapi::IoSessionEventDisconnected

*Constant*: `IO_SESSION_EVENT`



## ntapi::ntioapi::IoSessionEventIgnore

*Constant*: `IO_SESSION_EVENT`



## ntapi::ntioapi::IoSessionEventLogoff

*Constant*: `IO_SESSION_EVENT`



## ntapi::ntioapi::IoSessionEventLogon

*Constant*: `IO_SESSION_EVENT`



## ntapi::ntioapi::IoSessionEventMax

*Constant*: `IO_SESSION_EVENT`



## ntapi::ntioapi::IoSessionEventTerminated

*Constant*: `IO_SESSION_EVENT`



## ntapi::ntioapi::IoSessionStateConnected

*Constant*: `IO_SESSION_STATE`



## ntapi::ntioapi::IoSessionStateCreated

*Constant*: `IO_SESSION_STATE`



## ntapi::ntioapi::IoSessionStateDisconnected

*Constant*: `IO_SESSION_STATE`



## ntapi::ntioapi::IoSessionStateDisconnectedLoggedOn

*Constant*: `IO_SESSION_STATE`



## ntapi::ntioapi::IoSessionStateInitialized

*Constant*: `IO_SESSION_STATE`



## ntapi::ntioapi::IoSessionStateLoggedOff

*Constant*: `IO_SESSION_STATE`



## ntapi::ntioapi::IoSessionStateLoggedOn

*Constant*: `IO_SESSION_STATE`



## ntapi::ntioapi::IoSessionStateMax

*Constant*: `IO_SESSION_STATE`



## ntapi::ntioapi::IoSessionStateTerminated

*Constant*: `IO_SESSION_STATE`



## ntapi::ntioapi::Isa

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::MAILSLOT_CLASS_FIRSTCLASS

*Constant*: `u32`



## ntapi::ntioapi::MAILSLOT_CLASS_SECONDCLASS

*Constant*: `u32`



## ntapi::ntioapi::MAILSLOT_SIZE_AUTO

*Constant*: `u32`



## ntapi::ntioapi::MAXIMUM_FILENAME_LENGTH

*Constant*: `u32`



## ntapi::ntioapi::MPIBus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::MPIConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::MPSABus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::MPSAConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::MaxIoPriorityTypes

*Constant*: `IO_PRIORITY_HINT`



## ntapi::ntioapi::MaximumBusDataType

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::MaximumDmaSpeed

*Constant*: `DMA_SPEED`



## ntapi::ntioapi::MaximumDmaWidth

*Constant*: `DMA_WIDTH`



## ntapi::ntioapi::MaximumInterfaceType

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::MicroChannel

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::NtAssociateWaitCompletionPacket

*Function*

```rust
fn NtAssociateWaitCompletionPacket(WaitCompletionPacketHandle: HANDLE, IoCompletionHandle: HANDLE, TargetObjectHandle: HANDLE, KeyContext: PVOID, ApcContext: PVOID, IoStatus: NTSTATUS, IoStatusInformation: ULONG_PTR, AlreadySignaled: PBOOLEAN) -> NTSTATUS
```



## ntapi::ntioapi::NtCancelIoFile

*Function*

```rust
fn NtCancelIoFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntioapi::NtCancelIoFileEx

*Function*

```rust
fn NtCancelIoFileEx(FileHandle: HANDLE, IoRequestToCancel: PIO_STATUS_BLOCK, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntioapi::NtCancelSynchronousIoFile

*Function*

```rust
fn NtCancelSynchronousIoFile(ThreadHandle: HANDLE, IoRequestToCancel: PIO_STATUS_BLOCK, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntioapi::NtCancelWaitCompletionPacket

*Function*

```rust
fn NtCancelWaitCompletionPacket(WaitCompletionPacketHandle: HANDLE, RemoveSignaledPacket: BOOLEAN) -> NTSTATUS
```



## ntapi::ntioapi::NtCreateFile

*Function*

```rust
fn NtCreateFile(FileHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, IoStatusBlock: PIO_STATUS_BLOCK, AllocationSize: PLARGE_INTEGER, FileAttributes: ULONG, ShareAccess: ULONG, CreateDisposition: ULONG, CreateOptions: ULONG, EaBuffer: PVOID, EaLength: ULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtCreateIoCompletion

*Function*

```rust
fn NtCreateIoCompletion(IoCompletionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, Count: ULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtCreateMailslotFile

*Function*

```rust
fn NtCreateMailslotFile(FileHandle: PHANDLE, DesiredAccess: ULONG, ObjectAttributes: POBJECT_ATTRIBUTES, IoStatusBlock: PIO_STATUS_BLOCK, CreateOptions: ULONG, MailslotQuota: ULONG, MaximumMessageSize: ULONG, ReadTimeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntioapi::NtCreateNamedPipeFile

*Function*

```rust
fn NtCreateNamedPipeFile(FileHandle: PHANDLE, DesiredAccess: ULONG, ObjectAttributes: POBJECT_ATTRIBUTES, IoStatusBlock: PIO_STATUS_BLOCK, ShareAccess: ULONG, CreateDisposition: ULONG, CreateOptions: ULONG, NamedPipeType: ULONG, ReadMode: ULONG, CompletionMode: ULONG, MaximumInstances: ULONG, InboundQuota: ULONG, OutboundQuota: ULONG, DefaultTimeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntioapi::NtCreateWaitCompletionPacket

*Function*

```rust
fn NtCreateWaitCompletionPacket(WaitCompletionPacketHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntioapi::NtDeleteFile

*Function*

```rust
fn NtDeleteFile(ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntioapi::NtDeviceIoControlFile

*Function*

```rust
fn NtDeviceIoControlFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, IoControlCode: ULONG, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtFlushBuffersFile

*Function*

```rust
fn NtFlushBuffersFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntioapi::NtFlushBuffersFileEx

*Function*

```rust
fn NtFlushBuffersFileEx(FileHandle: HANDLE, Flags: ULONG, Parameters: PVOID, ParametersSize: ULONG, IoStatusBlock: PIO_STATUS_BLOCK) -> NTSTATUS
```



## ntapi::ntioapi::NtFsControlFile

*Function*

```rust
fn NtFsControlFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, FsControlCode: ULONG, InputBuffer: PVOID, InputBufferLength: ULONG, OutputBuffer: PVOID, OutputBufferLength: ULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtLoadDriver

*Function*

```rust
fn NtLoadDriver(DriverServiceName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntioapi::NtLockFile

*Function*

```rust
fn NtLockFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, ByteOffset: PLARGE_INTEGER, Length: PLARGE_INTEGER, Key: ULONG, FailImmediately: BOOLEAN, ExclusiveLock: BOOLEAN) -> NTSTATUS
```



## ntapi::ntioapi::NtNotifyChangeDirectoryFile

*Function*

```rust
fn NtNotifyChangeDirectoryFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, CompletionFilter: ULONG, WatchTree: BOOLEAN) -> NTSTATUS
```



## ntapi::ntioapi::NtNotifyChangeSession

*Function*

```rust
fn NtNotifyChangeSession(SessionHandle: HANDLE, ChangeSequenceNumber: ULONG, ChangeTimeStamp: PLARGE_INTEGER, Event: IO_SESSION_EVENT, NewState: IO_SESSION_STATE, PreviousState: IO_SESSION_STATE, Payload: PVOID, PayloadSize: ULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtOpenFile

*Function*

```rust
fn NtOpenFile(FileHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES, IoStatusBlock: PIO_STATUS_BLOCK, ShareAccess: ULONG, OpenOptions: ULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtOpenIoCompletion

*Function*

```rust
fn NtOpenIoCompletion(IoCompletionHandle: PHANDLE, DesiredAccess: ACCESS_MASK, ObjectAttributes: POBJECT_ATTRIBUTES) -> NTSTATUS
```



## ntapi::ntioapi::NtQueryAttributesFile

*Function*

```rust
fn NtQueryAttributesFile(ObjectAttributes: POBJECT_ATTRIBUTES, FileInformation: PFILE_BASIC_INFORMATION) -> NTSTATUS
```



## ntapi::ntioapi::NtQueryDirectoryFile

*Function*

```rust
fn NtQueryDirectoryFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, FileInformation: PVOID, Length: ULONG, FileInformationClass: FILE_INFORMATION_CLASS, ReturnSingleEntry: BOOLEAN, FileName: PUNICODE_STRING, RestartScan: BOOLEAN) -> NTSTATUS
```



## ntapi::ntioapi::NtQueryEaFile

*Function*

```rust
fn NtQueryEaFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, ReturnSingleEntry: BOOLEAN, EaList: PVOID, EaListLength: ULONG, EaIndex: PULONG, RestartScan: BOOLEAN) -> NTSTATUS
```



## ntapi::ntioapi::NtQueryFullAttributesFile

*Function*

```rust
fn NtQueryFullAttributesFile(ObjectAttributes: POBJECT_ATTRIBUTES, FileInformation: PFILE_NETWORK_OPEN_INFORMATION) -> NTSTATUS
```



## ntapi::ntioapi::NtQueryInformationByName

*Function*

```rust
fn NtQueryInformationByName(ObjectAttributes: POBJECT_ATTRIBUTES, IoStatusBlock: PIO_STATUS_BLOCK, FileInformation: PVOID, Length: ULONG, FileInformationClass: FILE_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntioapi::NtQueryInformationFile

*Function*

```rust
fn NtQueryInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, FileInformation: PVOID, Length: ULONG, FileInformationClass: FILE_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntioapi::NtQueryIoCompletion

*Function*

```rust
fn NtQueryIoCompletion(IoCompletionHandle: HANDLE, IoCompletionInformationClass: IO_COMPLETION_INFORMATION_CLASS, IoCompletionInformation: PVOID, IoCompletionInformationLength: ULONG, ReturnLength: PULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtQueryQuotaInformationFile

*Function*

```rust
fn NtQueryQuotaInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, ReturnSingleEntry: BOOLEAN, SidList: PVOID, SidListLength: ULONG, StartSid: PSID, RestartScan: BOOLEAN) -> NTSTATUS
```



## ntapi::ntioapi::NtQueryVolumeInformationFile

*Function*

```rust
fn NtQueryVolumeInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, FsInformation: PVOID, Length: ULONG, FsInformationClass: FS_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntioapi::NtReadFile

*Function*

```rust
fn NtReadFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, ByteOffset: PLARGE_INTEGER, Key: PULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtReadFileScatter

*Function*

```rust
fn NtReadFileScatter(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, SegmentArray: PFILE_SEGMENT_ELEMENT, Length: ULONG, ByteOffset: PLARGE_INTEGER, Key: PULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtRemoveIoCompletion

*Function*

```rust
fn NtRemoveIoCompletion(IoCompletionHandle: HANDLE, KeyContext: *mut PVOID, ApcContext: *mut PVOID, IoStatusBlock: PIO_STATUS_BLOCK, Timeout: PLARGE_INTEGER) -> NTSTATUS
```



## ntapi::ntioapi::NtRemoveIoCompletionEx

*Function*

```rust
fn NtRemoveIoCompletionEx(IoCompletionHandle: HANDLE, IoCompletionInformation: PFILE_IO_COMPLETION_INFORMATION, Count: ULONG, NumEntriesRemoved: PULONG, Timeout: PLARGE_INTEGER, Alertable: BOOLEAN) -> NTSTATUS
```



## ntapi::ntioapi::NtSetEaFile

*Function*

```rust
fn NtSetEaFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtSetInformationFile

*Function*

```rust
fn NtSetInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, FileInformation: PVOID, Length: ULONG, FileInformationClass: FILE_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntioapi::NtSetIoCompletion

*Function*

```rust
fn NtSetIoCompletion(IoCompletionHandle: HANDLE, KeyContext: PVOID, ApcContext: PVOID, IoStatus: NTSTATUS, IoStatusInformation: ULONG_PTR) -> NTSTATUS
```



## ntapi::ntioapi::NtSetIoCompletionEx

*Function*

```rust
fn NtSetIoCompletionEx(IoCompletionHandle: HANDLE, IoCompletionPacketHandle: HANDLE, KeyContext: PVOID, ApcContext: PVOID, IoStatus: NTSTATUS, IoStatusInformation: ULONG_PTR) -> NTSTATUS
```



## ntapi::ntioapi::NtSetQuotaInformationFile

*Function*

```rust
fn NtSetQuotaInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtSetVolumeInformationFile

*Function*

```rust
fn NtSetVolumeInformationFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, FsInformation: PVOID, Length: ULONG, FsInformationClass: FS_INFORMATION_CLASS) -> NTSTATUS
```



## ntapi::ntioapi::NtUnloadDriver

*Function*

```rust
fn NtUnloadDriver(DriverServiceName: PUNICODE_STRING) -> NTSTATUS
```



## ntapi::ntioapi::NtUnlockFile

*Function*

```rust
fn NtUnlockFile(FileHandle: HANDLE, IoStatusBlock: PIO_STATUS_BLOCK, ByteOffset: PLARGE_INTEGER, Length: PLARGE_INTEGER, Key: ULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtWriteFile

*Function*

```rust
fn NtWriteFile(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, Buffer: PVOID, Length: ULONG, ByteOffset: PLARGE_INTEGER, Key: PULONG) -> NTSTATUS
```



## ntapi::ntioapi::NtWriteFileGather

*Function*

```rust
fn NtWriteFileGather(FileHandle: HANDLE, Event: HANDLE, ApcRoutine: PIO_APC_ROUTINE, ApcContext: PVOID, IoStatusBlock: PIO_STATUS_BLOCK, SegmentArray: PFILE_SEGMENT_ELEMENT, Length: ULONG, ByteOffset: PLARGE_INTEGER, Key: PULONG) -> NTSTATUS
```



## ntapi::ntioapi::NuBus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::NuBusConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::PBUS_DATA_TYPE

*Type Alias*: `*mut BUS_DATA_TYPE`



## ntapi::ntioapi::PCIBus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::PCIConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::PCMCIABus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::PCMCIAConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::PDMA_SPEED

*Type Alias*: `*mut DMA_SPEED`



## ntapi::ntioapi::PDMA_WIDTH

*Type Alias*: `*mut DMA_WIDTH`



## ntapi::ntioapi::PFILE_ACCESS_INFORMATION

*Type Alias*: `*mut FILE_ACCESS_INFORMATION`



## ntapi::ntioapi::PFILE_ALIGNMENT_INFORMATION

*Type Alias*: `*mut FILE_ALIGNMENT_INFORMATION`



## ntapi::ntioapi::PFILE_ALLOCATION_INFORMATION

*Type Alias*: `*mut FILE_ALLOCATION_INFORMATION`



## ntapi::ntioapi::PFILE_ALL_INFORMATION

*Type Alias*: `*mut FILE_ALL_INFORMATION`



## ntapi::ntioapi::PFILE_ATTRIBUTE_TAG_INFORMATION

*Type Alias*: `*mut FILE_ATTRIBUTE_TAG_INFORMATION`



## ntapi::ntioapi::PFILE_BASIC_INFORMATION

*Type Alias*: `*mut FILE_BASIC_INFORMATION`



## ntapi::ntioapi::PFILE_BOTH_DIR_INFORMATION

*Type Alias*: `*mut FILE_BOTH_DIR_INFORMATION`



## ntapi::ntioapi::PFILE_CASE_SENSITIVE_INFORMATION

*Type Alias*: `*mut FILE_CASE_SENSITIVE_INFORMATION`



## ntapi::ntioapi::PFILE_COMPLETION_INFORMATION

*Type Alias*: `*mut FILE_COMPLETION_INFORMATION`



## ntapi::ntioapi::PFILE_COMPRESSION_INFORMATION

*Type Alias*: `*mut FILE_COMPRESSION_INFORMATION`



## ntapi::ntioapi::PFILE_DIRECTORY_INFORMATION

*Type Alias*: `*mut FILE_DIRECTORY_INFORMATION`



## ntapi::ntioapi::PFILE_DISPOSITION_INFORMATION

*Type Alias*: `*mut FILE_DISPOSITION_INFORMATION`



## ntapi::ntioapi::PFILE_EA_INFORMATION

*Type Alias*: `*mut FILE_EA_INFORMATION`



## ntapi::ntioapi::PFILE_END_OF_FILE_INFORMATION

*Type Alias*: `*mut FILE_END_OF_FILE_INFORMATION`



## ntapi::ntioapi::PFILE_FS_ATTRIBUTE_INFORMATION

*Type Alias*: `*mut FILE_FS_ATTRIBUTE_INFORMATION`



## ntapi::ntioapi::PFILE_FS_CONTROL_INFORMATION

*Type Alias*: `*mut FILE_FS_CONTROL_INFORMATION`



## ntapi::ntioapi::PFILE_FS_DATA_COPY_INFORMATION

*Type Alias*: `*mut FILE_FS_DATA_COPY_INFORMATION`



## ntapi::ntioapi::PFILE_FS_DEVICE_INFORMATION

*Type Alias*: `*mut FILE_FS_DEVICE_INFORMATION`



## ntapi::ntioapi::PFILE_FS_DRIVER_PATH_INFORMATION

*Type Alias*: `*mut FILE_FS_DRIVER_PATH_INFORMATION`



## ntapi::ntioapi::PFILE_FS_FULL_SIZE_INFORMATION

*Type Alias*: `*mut FILE_FS_FULL_SIZE_INFORMATION`



## ntapi::ntioapi::PFILE_FS_FULL_SIZE_INFORMATION_EX

*Type Alias*: `*mut FILE_FS_FULL_SIZE_INFORMATION_EX`



## ntapi::ntioapi::PFILE_FS_LABEL_INFORMATION

*Type Alias*: `*mut FILE_FS_LABEL_INFORMATION`



## ntapi::ntioapi::PFILE_FS_METADATA_SIZE_INFORMATION

*Type Alias*: `*mut FILE_FS_METADATA_SIZE_INFORMATION`



## ntapi::ntioapi::PFILE_FS_OBJECTID_INFORMATION

*Type Alias*: `*mut FILE_FS_OBJECTID_INFORMATION`



## ntapi::ntioapi::PFILE_FS_SECTOR_SIZE_INFORMATION

*Type Alias*: `*mut FILE_FS_SECTOR_SIZE_INFORMATION`



## ntapi::ntioapi::PFILE_FS_SIZE_INFORMATION

*Type Alias*: `*mut FILE_FS_SIZE_INFORMATION`



## ntapi::ntioapi::PFILE_FS_VOLUME_FLAGS_INFORMATION

*Type Alias*: `*mut FILE_FS_VOLUME_FLAGS_INFORMATION`



## ntapi::ntioapi::PFILE_FS_VOLUME_INFORMATION

*Type Alias*: `*mut FILE_FS_VOLUME_INFORMATION`



## ntapi::ntioapi::PFILE_FULL_DIR_INFORMATION

*Type Alias*: `*mut FILE_FULL_DIR_INFORMATION`



## ntapi::ntioapi::PFILE_FULL_EA_INFORMATION

*Type Alias*: `*mut FILE_FULL_EA_INFORMATION`



## ntapi::ntioapi::PFILE_GET_EA_INFORMATION

*Type Alias*: `*mut FILE_GET_EA_INFORMATION`



## ntapi::ntioapi::PFILE_GET_QUOTA_INFORMATION

*Type Alias*: `*mut FILE_GET_QUOTA_INFORMATION`



## ntapi::ntioapi::PFILE_ID_BOTH_DIR_INFORMATION

*Type Alias*: `*mut FILE_ID_BOTH_DIR_INFORMATION`



## ntapi::ntioapi::PFILE_ID_EXTD_BOTH_DIR_INFORMATION

*Type Alias*: `*mut FILE_ID_EXTD_BOTH_DIR_INFORMATION`



## ntapi::ntioapi::PFILE_ID_EXTD_DIR_INFORMATION

*Type Alias*: `*mut FILE_ID_EXTD_DIR_INFORMATION`



## ntapi::ntioapi::PFILE_ID_FULL_DIR_INFORMATION

*Type Alias*: `*mut FILE_ID_FULL_DIR_INFORMATION`



## ntapi::ntioapi::PFILE_ID_GLOBAL_TX_DIR_INFORMATION

*Type Alias*: `*mut FILE_ID_GLOBAL_TX_DIR_INFORMATION`



## ntapi::ntioapi::PFILE_ID_INFORMATION

*Type Alias*: `*mut FILE_ID_INFORMATION`



## ntapi::ntioapi::PFILE_INFORMATION_CLASS

*Type Alias*: `*mut FILE_INFORMATION_CLASS`



## ntapi::ntioapi::PFILE_INTEGRITY_STREAM_INFORMATION

*Type Alias*: `*mut FILE_INTEGRITY_STREAM_INFORMATION`



## ntapi::ntioapi::PFILE_INTERNAL_INFORMATION

*Type Alias*: `*mut FILE_INTERNAL_INFORMATION`



## ntapi::ntioapi::PFILE_IOSTATUSBLOCK_RANGE_INFORMATION

*Type Alias*: `*mut FILE_IOSTATUSBLOCK_RANGE_INFORMATION`



## ntapi::ntioapi::PFILE_IO_COMPLETION_INFORMATION

*Type Alias*: `*mut FILE_IO_COMPLETION_INFORMATION`



## ntapi::ntioapi::PFILE_IO_COMPLETION_NOTIFICATION_INFORMATION

*Type Alias*: `*mut FILE_IO_COMPLETION_NOTIFICATION_INFORMATION`



## ntapi::ntioapi::PFILE_IO_PRIORITY_HINT_INFORMATION

*Type Alias*: `*mut FILE_IO_PRIORITY_HINT_INFORMATION`



## ntapi::ntioapi::PFILE_IO_PRIORITY_HINT_INFORMATION_EX

*Type Alias*: `*mut FILE_IO_PRIORITY_HINT_INFORMATION_EX`



## ntapi::ntioapi::PFILE_IS_REMOTE_DEVICE_INFORMATION

*Type Alias*: `*mut FILE_IS_REMOTE_DEVICE_INFORMATION`



## ntapi::ntioapi::PFILE_LINKS_INFORMATION

*Type Alias*: `*mut FILE_LINKS_INFORMATION`



## ntapi::ntioapi::PFILE_LINK_ENTRY_FULL_ID_INFORMATION

*Type Alias*: `*mut FILE_LINK_ENTRY_FULL_ID_INFORMATION`



## ntapi::ntioapi::PFILE_LINK_ENTRY_INFORMATION

*Type Alias*: `*mut FILE_LINK_ENTRY_INFORMATION`



## ntapi::ntioapi::PFILE_LINK_INFORMATION

*Type Alias*: `*mut FILE_LINK_INFORMATION`



## ntapi::ntioapi::PFILE_MAILSLOT_PEEK_BUFFER

*Type Alias*: `*mut FILE_MAILSLOT_PEEK_BUFFER`



## ntapi::ntioapi::PFILE_MAILSLOT_QUERY_INFORMATION

*Type Alias*: `*mut FILE_MAILSLOT_QUERY_INFORMATION`



## ntapi::ntioapi::PFILE_MAILSLOT_SET_INFORMATION

*Type Alias*: `*mut FILE_MAILSLOT_SET_INFORMATION`



## ntapi::ntioapi::PFILE_MEMORY_PARTITION_INFORMATION

*Type Alias*: `*mut FILE_MEMORY_PARTITION_INFORMATION`



## ntapi::ntioapi::PFILE_MODE_INFORMATION

*Type Alias*: `*mut FILE_MODE_INFORMATION`



## ntapi::ntioapi::PFILE_MOVE_CLUSTER_INFORMATION

*Type Alias*: `*mut FILE_MOVE_CLUSTER_INFORMATION`



## ntapi::ntioapi::PFILE_NAMES_INFORMATION

*Type Alias*: `*mut FILE_NAMES_INFORMATION`



## ntapi::ntioapi::PFILE_NAME_INFORMATION

*Type Alias*: `*mut FILE_NAME_INFORMATION`



## ntapi::ntioapi::PFILE_NETWORK_OPEN_INFORMATION

*Type Alias*: `*mut FILE_NETWORK_OPEN_INFORMATION`



## ntapi::ntioapi::PFILE_NETWORK_PHYSICAL_NAME_INFORMATION

*Type Alias*: `*mut FILE_NETWORK_PHYSICAL_NAME_INFORMATION`



## ntapi::ntioapi::PFILE_NUMA_NODE_INFORMATION

*Type Alias*: `*mut FILE_NUMA_NODE_INFORMATION`



## ntapi::ntioapi::PFILE_OBJECTID_INFORMATION

*Type Alias*: `*mut FILE_OBJECTID_INFORMATION`



## ntapi::ntioapi::PFILE_PIPE_ASSIGN_EVENT_BUFFER

*Type Alias*: `*mut FILE_PIPE_ASSIGN_EVENT_BUFFER`



## ntapi::ntioapi::PFILE_PIPE_CLIENT_PROCESS_BUFFER

*Type Alias*: `*mut FILE_PIPE_CLIENT_PROCESS_BUFFER`



## ntapi::ntioapi::PFILE_PIPE_CLIENT_PROCESS_BUFFER_EX

*Type Alias*: `*mut FILE_PIPE_CLIENT_PROCESS_BUFFER_EX`



## ntapi::ntioapi::PFILE_PIPE_EVENT_BUFFER

*Type Alias*: `*mut FILE_PIPE_EVENT_BUFFER`



## ntapi::ntioapi::PFILE_PIPE_INFORMATION

*Type Alias*: `*mut FILE_PIPE_INFORMATION`



## ntapi::ntioapi::PFILE_PIPE_LOCAL_INFORMATION

*Type Alias*: `*mut FILE_PIPE_LOCAL_INFORMATION`



## ntapi::ntioapi::PFILE_PIPE_PEEK_BUFFER

*Type Alias*: `*mut FILE_PIPE_PEEK_BUFFER`



## ntapi::ntioapi::PFILE_PIPE_REMOTE_INFORMATION

*Type Alias*: `*mut FILE_PIPE_REMOTE_INFORMATION`



## ntapi::ntioapi::PFILE_PIPE_WAIT_FOR_BUFFER

*Type Alias*: `*mut FILE_PIPE_WAIT_FOR_BUFFER`



## ntapi::ntioapi::PFILE_POSITION_INFORMATION

*Type Alias*: `*mut FILE_POSITION_INFORMATION`



## ntapi::ntioapi::PFILE_PROCESS_IDS_USING_FILE_INFORMATION

*Type Alias*: `*mut FILE_PROCESS_IDS_USING_FILE_INFORMATION`



## ntapi::ntioapi::PFILE_QUOTA_INFORMATION

*Type Alias*: `*mut FILE_QUOTA_INFORMATION`



## ntapi::ntioapi::PFILE_REMOTE_PROTOCOL_INFORMATION

*Type Alias*: `*mut FILE_REMOTE_PROTOCOL_INFORMATION`



## ntapi::ntioapi::PFILE_RENAME_INFORMATION

*Type Alias*: `*mut FILE_RENAME_INFORMATION`



## ntapi::ntioapi::PFILE_REPARSE_POINT_INFORMATION

*Type Alias*: `*mut FILE_REPARSE_POINT_INFORMATION`



## ntapi::ntioapi::PFILE_SFIO_RESERVE_INFORMATION

*Type Alias*: `*mut FILE_SFIO_RESERVE_INFORMATION`



## ntapi::ntioapi::PFILE_SFIO_VOLUME_INFORMATION

*Type Alias*: `*mut FILE_SFIO_VOLUME_INFORMATION`



## ntapi::ntioapi::PFILE_STANDARD_INFORMATION

*Type Alias*: `*mut FILE_STANDARD_INFORMATION`



## ntapi::ntioapi::PFILE_STANDARD_INFORMATION_EX

*Type Alias*: `*mut FILE_STANDARD_INFORMATION_EX`



## ntapi::ntioapi::PFILE_STANDARD_LINK_INFORMATION

*Type Alias*: `*mut FILE_STANDARD_LINK_INFORMATION`



## ntapi::ntioapi::PFILE_STAT_INFORMATION

*Type Alias*: `*mut FILE_STAT_INFORMATION`



## ntapi::ntioapi::PFILE_STAT_LX_INFORMATION

*Type Alias*: `*mut FILE_STAT_LX_INFORMATION`



## ntapi::ntioapi::PFILE_STREAM_INFORMATION

*Type Alias*: `*mut FILE_STREAM_INFORMATION`



## ntapi::ntioapi::PFILE_TRACKING_INFORMATION

*Type Alias*: `*mut FILE_TRACKING_INFORMATION`



## ntapi::ntioapi::PFILE_VALID_DATA_LENGTH_INFORMATION

*Type Alias*: `*mut FILE_VALID_DATA_LENGTH_INFORMATION`



## ntapi::ntioapi::PFILE_VOLUME_NAME_INFORMATION

*Type Alias*: `*mut FILE_VOLUME_NAME_INFORMATION`



## ntapi::ntioapi::PFS_INFORMATION_CLASS

*Type Alias*: `*mut FS_INFORMATION_CLASS`



## ntapi::ntioapi::PINTERFACE_TYPE

*Type Alias*: `*mut INTERFACE_TYPE`



## ntapi::ntioapi::PIO_APC_ROUTINE

*Type Alias*: `Option<fn(...)>`



## ntapi::ntioapi::PIO_COMPLETION_BASIC_INFORMATION

*Type Alias*: `*mut IO_COMPLETION_BASIC_INFORMATION`



## ntapi::ntioapi::PIO_STATUS_BLOCK

*Type Alias*: `*mut IO_STATUS_BLOCK`



## ntapi::ntioapi::PNPBus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::PNPISABus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::PNPISAConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::PREPARSE_DATA_BUFFER

*Type Alias*: `*mut REPARSE_DATA_BUFFER`



## ntapi::ntioapi::Pos

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::ProcessorInternal

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::REPARSE_DATA_BUFFER

*Struct*

**Fields:**
- `ReparseTag: winapi::shared::ntdef::ULONG`
- `ReparseDataLength: winapi::shared::ntdef::USHORT`
- `Reserved: winapi::shared::ntdef::USHORT`
- `u: REPARSE_DATA_BUFFER_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REPARSE_DATA_BUFFER`



## ntapi::ntioapi::REPARSE_DATA_BUFFER_u

*Union*

**Fields:**
- `SymbolicLinkReparseBuffer: REPARSE_DATA_BUFFER_u_SymbolicLinkReparseBuffer`
- `MountPointReparseBuffer: REPARSE_DATA_BUFFER_u_MountPointReparseBuffer`
- `GenericReparseBuffer: REPARSE_DATA_BUFFER_u_GenericReparseBuffer`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REPARSE_DATA_BUFFER_u`



## ntapi::ntioapi::REPARSE_DATA_BUFFER_u_GenericReparseBuffer

*Struct*

**Fields:**
- `DataBuffer: [winapi::shared::ntdef::UCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REPARSE_DATA_BUFFER_u_GenericReparseBuffer`



## ntapi::ntioapi::REPARSE_DATA_BUFFER_u_MountPointReparseBuffer

*Struct*

**Fields:**
- `SubstituteNameOffset: winapi::shared::ntdef::USHORT`
- `SubstituteNameLength: winapi::shared::ntdef::USHORT`
- `PrintNameOffset: winapi::shared::ntdef::USHORT`
- `PrintNameLength: winapi::shared::ntdef::USHORT`
- `PathBuffer: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REPARSE_DATA_BUFFER_u_MountPointReparseBuffer`



## ntapi::ntioapi::REPARSE_DATA_BUFFER_u_SymbolicLinkReparseBuffer

*Struct*

**Fields:**
- `SubstituteNameOffset: winapi::shared::ntdef::USHORT`
- `SubstituteNameLength: winapi::shared::ntdef::USHORT`
- `PrintNameOffset: winapi::shared::ntdef::USHORT`
- `PrintNameLength: winapi::shared::ntdef::USHORT`
- `Flags: winapi::shared::ntdef::ULONG`
- `PathBuffer: [winapi::shared::ntdef::WCHAR; 1]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> REPARSE_DATA_BUFFER_u_SymbolicLinkReparseBuffer`



## ntapi::ntioapi::SSINFO_FLAGS_ALIGNED_DEVICE

*Constant*: `u32`



## ntapi::ntioapi::SSINFO_FLAGS_PARTITION_ALIGNED_ON_DEVICE

*Constant*: `u32`



## ntapi::ntioapi::SSINFO_OFFSET_UNKNOWN

*Constant*: `u32`



## ntapi::ntioapi::SYMLINK_FLAG_RELATIVE

*Constant*: `u32`



## ntapi::ntioapi::SgiInternalConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::TurboChannel

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::TypeA

*Constant*: `DMA_SPEED`



## ntapi::ntioapi::TypeB

*Constant*: `DMA_SPEED`



## ntapi::ntioapi::TypeC

*Constant*: `DMA_SPEED`



## ntapi::ntioapi::TypeF

*Constant*: `DMA_SPEED`



## ntapi::ntioapi::VMEBus

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::VMEConfiguration

*Constant*: `BUS_DATA_TYPE`



## ntapi::ntioapi::Vmcs

*Constant*: `INTERFACE_TYPE`



## ntapi::ntioapi::Width16Bits

*Constant*: `DMA_WIDTH`



## ntapi::ntioapi::Width32Bits

*Constant*: `DMA_WIDTH`



## ntapi::ntioapi::Width8Bits

*Constant*: `DMA_WIDTH`



