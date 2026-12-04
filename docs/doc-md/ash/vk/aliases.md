**ash > vk > aliases**

# Module: vk::aliases

## Contents

**Type Aliases**

- [`AabbPositionsNV`](#aabbpositionsnv)
- [`AccelerationStructureInstanceNV`](#accelerationstructureinstancenv)
- [`AccelerationStructureTypeNV`](#accelerationstructuretypenv)
- [`AccessFlags2KHR`](#accessflags2khr)
- [`AttachmentDescription2KHR`](#attachmentdescription2khr)
- [`AttachmentDescriptionStencilLayoutKHR`](#attachmentdescriptionstencillayoutkhr)
- [`AttachmentReference2KHR`](#attachmentreference2khr)
- [`AttachmentReferenceStencilLayoutKHR`](#attachmentreferencestencillayoutkhr)
- [`AttachmentSampleCountInfoNV`](#attachmentsamplecountinfonv)
- [`BindBufferMemoryDeviceGroupInfoKHR`](#bindbuffermemorydevicegroupinfokhr)
- [`BindBufferMemoryInfoKHR`](#bindbuffermemoryinfokhr)
- [`BindImageMemoryDeviceGroupInfoKHR`](#bindimagememorydevicegroupinfokhr)
- [`BindImageMemoryInfoKHR`](#bindimagememoryinfokhr)
- [`BindImagePlaneMemoryInfoKHR`](#bindimageplanememoryinfokhr)
- [`BlitImageInfo2KHR`](#blitimageinfo2khr)
- [`BufferCopy2KHR`](#buffercopy2khr)
- [`BufferDeviceAddressInfoEXT`](#bufferdeviceaddressinfoext)
- [`BufferDeviceAddressInfoKHR`](#bufferdeviceaddressinfokhr)
- [`BufferImageCopy2KHR`](#bufferimagecopy2khr)
- [`BufferMemoryBarrier2KHR`](#buffermemorybarrier2khr)
- [`BufferMemoryRequirementsInfo2KHR`](#buffermemoryrequirementsinfo2khr)
- [`BufferOpaqueCaptureAddressCreateInfoKHR`](#bufferopaquecaptureaddresscreateinfokhr)
- [`BuildAccelerationStructureFlagsNV`](#buildaccelerationstructureflagsnv)
- [`CalibratedTimestampInfoEXT`](#calibratedtimestampinfoext)
- [`ChromaLocationKHR`](#chromalocationkhr)
- [`CommandBufferInheritanceRenderingInfoKHR`](#commandbufferinheritancerenderinginfokhr)
- [`CommandBufferSubmitInfoKHR`](#commandbuffersubmitinfokhr)
- [`CommandPoolTrimFlagsKHR`](#commandpooltrimflagskhr)
- [`ComponentTypeNV`](#componenttypenv)
- [`ConformanceVersionKHR`](#conformanceversionkhr)
- [`CopyAccelerationStructureModeNV`](#copyaccelerationstructuremodenv)
- [`CopyBufferInfo2KHR`](#copybufferinfo2khr)
- [`CopyBufferToImageInfo2KHR`](#copybuffertoimageinfo2khr)
- [`CopyImageInfo2KHR`](#copyimageinfo2khr)
- [`CopyImageToBufferInfo2KHR`](#copyimagetobufferinfo2khr)
- [`DependencyInfoKHR`](#dependencyinfokhr)
- [`DescriptorBindingFlagsEXT`](#descriptorbindingflagsext)
- [`DescriptorPoolInlineUniformBlockCreateInfoEXT`](#descriptorpoolinlineuniformblockcreateinfoext)
- [`DescriptorSetLayoutBindingFlagsCreateInfoEXT`](#descriptorsetlayoutbindingflagscreateinfoext)
- [`DescriptorSetLayoutSupportKHR`](#descriptorsetlayoutsupportkhr)
- [`DescriptorSetVariableDescriptorCountAllocateInfoEXT`](#descriptorsetvariabledescriptorcountallocateinfoext)
- [`DescriptorSetVariableDescriptorCountLayoutSupportEXT`](#descriptorsetvariabledescriptorcountlayoutsupportext)
- [`DescriptorUpdateTemplateCreateFlagsKHR`](#descriptorupdatetemplatecreateflagskhr)
- [`DescriptorUpdateTemplateCreateInfoKHR`](#descriptorupdatetemplatecreateinfokhr)
- [`DescriptorUpdateTemplateEntryKHR`](#descriptorupdatetemplateentrykhr)
- [`DescriptorUpdateTemplateKHR`](#descriptorupdatetemplatekhr)
- [`DescriptorUpdateTemplateTypeKHR`](#descriptorupdatetemplatetypekhr)
- [`DeviceBufferMemoryRequirementsKHR`](#devicebuffermemoryrequirementskhr)
- [`DeviceGroupBindSparseInfoKHR`](#devicegroupbindsparseinfokhr)
- [`DeviceGroupCommandBufferBeginInfoKHR`](#devicegroupcommandbufferbegininfokhr)
- [`DeviceGroupDeviceCreateInfoKHR`](#devicegroupdevicecreateinfokhr)
- [`DeviceGroupRenderPassBeginInfoKHR`](#devicegrouprenderpassbegininfokhr)
- [`DeviceGroupSubmitInfoKHR`](#devicegroupsubmitinfokhr)
- [`DeviceImageMemoryRequirementsKHR`](#deviceimagememoryrequirementskhr)
- [`DeviceMemoryOpaqueCaptureAddressInfoKHR`](#devicememoryopaquecaptureaddressinfokhr)
- [`DevicePrivateDataCreateInfoEXT`](#deviceprivatedatacreateinfoext)
- [`DeviceQueueGlobalPriorityCreateInfoEXT`](#devicequeueglobalprioritycreateinfoext)
- [`DriverIdKHR`](#driveridkhr)
- [`ExportFenceCreateInfoKHR`](#exportfencecreateinfokhr)
- [`ExportMemoryAllocateInfoKHR`](#exportmemoryallocateinfokhr)
- [`ExportSemaphoreCreateInfoKHR`](#exportsemaphorecreateinfokhr)
- [`ExternalBufferPropertiesKHR`](#externalbufferpropertieskhr)
- [`ExternalFenceFeatureFlagsKHR`](#externalfencefeatureflagskhr)
- [`ExternalFenceHandleTypeFlagsKHR`](#externalfencehandletypeflagskhr)
- [`ExternalFencePropertiesKHR`](#externalfencepropertieskhr)
- [`ExternalImageFormatPropertiesKHR`](#externalimageformatpropertieskhr)
- [`ExternalMemoryBufferCreateInfoKHR`](#externalmemorybuffercreateinfokhr)
- [`ExternalMemoryFeatureFlagsKHR`](#externalmemoryfeatureflagskhr)
- [`ExternalMemoryHandleTypeFlagsKHR`](#externalmemoryhandletypeflagskhr)
- [`ExternalMemoryImageCreateInfoKHR`](#externalmemoryimagecreateinfokhr)
- [`ExternalMemoryPropertiesKHR`](#externalmemorypropertieskhr)
- [`ExternalSemaphoreFeatureFlagsKHR`](#externalsemaphorefeatureflagskhr)
- [`ExternalSemaphoreHandleTypeFlagsKHR`](#externalsemaphorehandletypeflagskhr)
- [`ExternalSemaphorePropertiesKHR`](#externalsemaphorepropertieskhr)
- [`FenceImportFlagsKHR`](#fenceimportflagskhr)
- [`FormatFeatureFlags2KHR`](#formatfeatureflags2khr)
- [`FormatProperties2KHR`](#formatproperties2khr)
- [`FormatProperties3KHR`](#formatproperties3khr)
- [`FramebufferAttachmentImageInfoKHR`](#framebufferattachmentimageinfokhr)
- [`FramebufferAttachmentsCreateInfoKHR`](#framebufferattachmentscreateinfokhr)
- [`GeometryFlagsNV`](#geometryflagsnv)
- [`GeometryInstanceFlagsNV`](#geometryinstanceflagsnv)
- [`GeometryTypeNV`](#geometrytypenv)
- [`ImageBlit2KHR`](#imageblit2khr)
- [`ImageCopy2KHR`](#imagecopy2khr)
- [`ImageFormatListCreateInfoKHR`](#imageformatlistcreateinfokhr)
- [`ImageFormatProperties2KHR`](#imageformatproperties2khr)
- [`ImageMemoryBarrier2KHR`](#imagememorybarrier2khr)
- [`ImageMemoryRequirementsInfo2KHR`](#imagememoryrequirementsinfo2khr)
- [`ImagePlaneMemoryRequirementsInfoKHR`](#imageplanememoryrequirementsinfokhr)
- [`ImageResolve2KHR`](#imageresolve2khr)
- [`ImageSparseMemoryRequirementsInfo2KHR`](#imagesparsememoryrequirementsinfo2khr)
- [`ImageStencilUsageCreateInfoEXT`](#imagestencilusagecreateinfoext)
- [`ImageSubresource2EXT`](#imagesubresource2ext)
- [`ImageViewUsageCreateInfoKHR`](#imageviewusagecreateinfokhr)
- [`InputAttachmentAspectReferenceKHR`](#inputattachmentaspectreferencekhr)
- [`LineRasterizationModeEXT`](#linerasterizationmodeext)
- [`MemoryAllocateFlagsInfoKHR`](#memoryallocateflagsinfokhr)
- [`MemoryAllocateFlagsKHR`](#memoryallocateflagskhr)
- [`MemoryBarrier2KHR`](#memorybarrier2khr)
- [`MemoryDedicatedAllocateInfoKHR`](#memorydedicatedallocateinfokhr)
- [`MemoryDedicatedRequirementsKHR`](#memorydedicatedrequirementskhr)
- [`MemoryOpaqueCaptureAddressAllocateInfoKHR`](#memoryopaquecaptureaddressallocateinfokhr)
- [`MemoryRequirements2KHR`](#memoryrequirements2khr)
- [`MutableDescriptorTypeCreateInfoVALVE`](#mutabledescriptortypecreateinfovalve)
- [`MutableDescriptorTypeListVALVE`](#mutabledescriptortypelistvalve)
- [`PeerMemoryFeatureFlagsKHR`](#peermemoryfeatureflagskhr)
- [`PhysicalDevice16BitStorageFeaturesKHR`](#physicaldevice16bitstoragefeatureskhr)
- [`PhysicalDevice8BitStorageFeaturesKHR`](#physicaldevice8bitstoragefeatureskhr)
- [`PhysicalDeviceBufferAddressFeaturesEXT`](#physicaldevicebufferaddressfeaturesext)
- [`PhysicalDeviceBufferDeviceAddressFeaturesKHR`](#physicaldevicebufferdeviceaddressfeatureskhr)
- [`PhysicalDeviceDepthStencilResolvePropertiesKHR`](#physicaldevicedepthstencilresolvepropertieskhr)
- [`PhysicalDeviceDescriptorIndexingFeaturesEXT`](#physicaldevicedescriptorindexingfeaturesext)
- [`PhysicalDeviceDescriptorIndexingPropertiesEXT`](#physicaldevicedescriptorindexingpropertiesext)
- [`PhysicalDeviceDriverPropertiesKHR`](#physicaldevicedriverpropertieskhr)
- [`PhysicalDeviceDynamicRenderingFeaturesKHR`](#physicaldevicedynamicrenderingfeatureskhr)
- [`PhysicalDeviceExternalBufferInfoKHR`](#physicaldeviceexternalbufferinfokhr)
- [`PhysicalDeviceExternalFenceInfoKHR`](#physicaldeviceexternalfenceinfokhr)
- [`PhysicalDeviceExternalImageFormatInfoKHR`](#physicaldeviceexternalimageformatinfokhr)
- [`PhysicalDeviceExternalSemaphoreInfoKHR`](#physicaldeviceexternalsemaphoreinfokhr)
- [`PhysicalDeviceFeatures2KHR`](#physicaldevicefeatures2khr)
- [`PhysicalDeviceFloat16Int8FeaturesKHR`](#physicaldevicefloat16int8featureskhr)
- [`PhysicalDeviceFloatControlsPropertiesKHR`](#physicaldevicefloatcontrolspropertieskhr)
- [`PhysicalDeviceFragmentShaderBarycentricFeaturesNV`](#physicaldevicefragmentshaderbarycentricfeaturesnv)
- [`PhysicalDeviceGlobalPriorityQueryFeaturesEXT`](#physicaldeviceglobalpriorityqueryfeaturesext)
- [`PhysicalDeviceGroupPropertiesKHR`](#physicaldevicegrouppropertieskhr)
- [`PhysicalDeviceHostQueryResetFeaturesEXT`](#physicaldevicehostqueryresetfeaturesext)
- [`PhysicalDeviceIDPropertiesKHR`](#physicaldeviceidpropertieskhr)
- [`PhysicalDeviceImageFormatInfo2KHR`](#physicaldeviceimageformatinfo2khr)
- [`PhysicalDeviceImageRobustnessFeaturesEXT`](#physicaldeviceimagerobustnessfeaturesext)
- [`PhysicalDeviceImagelessFramebufferFeaturesKHR`](#physicaldeviceimagelessframebufferfeatureskhr)
- [`PhysicalDeviceIndexTypeUint8FeaturesEXT`](#physicaldeviceindextypeuint8featuresext)
- [`PhysicalDeviceInlineUniformBlockFeaturesEXT`](#physicaldeviceinlineuniformblockfeaturesext)
- [`PhysicalDeviceInlineUniformBlockPropertiesEXT`](#physicaldeviceinlineuniformblockpropertiesext)
- [`PhysicalDeviceLineRasterizationFeaturesEXT`](#physicaldevicelinerasterizationfeaturesext)
- [`PhysicalDeviceLineRasterizationPropertiesEXT`](#physicaldevicelinerasterizationpropertiesext)
- [`PhysicalDeviceMaintenance3PropertiesKHR`](#physicaldevicemaintenance3propertieskhr)
- [`PhysicalDeviceMaintenance4FeaturesKHR`](#physicaldevicemaintenance4featureskhr)
- [`PhysicalDeviceMaintenance4PropertiesKHR`](#physicaldevicemaintenance4propertieskhr)
- [`PhysicalDeviceMemoryProperties2KHR`](#physicaldevicememoryproperties2khr)
- [`PhysicalDeviceMultiviewFeaturesKHR`](#physicaldevicemultiviewfeatureskhr)
- [`PhysicalDeviceMultiviewPropertiesKHR`](#physicaldevicemultiviewpropertieskhr)
- [`PhysicalDeviceMutableDescriptorTypeFeaturesVALVE`](#physicaldevicemutabledescriptortypefeaturesvalve)
- [`PhysicalDevicePipelineCreationCacheControlFeaturesEXT`](#physicaldevicepipelinecreationcachecontrolfeaturesext)
- [`PhysicalDevicePointClippingPropertiesKHR`](#physicaldevicepointclippingpropertieskhr)
- [`PhysicalDevicePrivateDataFeaturesEXT`](#physicaldeviceprivatedatafeaturesext)
- [`PhysicalDeviceProperties2KHR`](#physicaldeviceproperties2khr)
- [`PhysicalDeviceRasterizationOrderAttachmentAccessFeaturesARM`](#physicaldevicerasterizationorderattachmentaccessfeaturesarm)
- [`PhysicalDeviceSamplerFilterMinmaxPropertiesEXT`](#physicaldevicesamplerfilterminmaxpropertiesext)
- [`PhysicalDeviceSamplerYcbcrConversionFeaturesKHR`](#physicaldevicesamplerycbcrconversionfeatureskhr)
- [`PhysicalDeviceScalarBlockLayoutFeaturesEXT`](#physicaldevicescalarblocklayoutfeaturesext)
- [`PhysicalDeviceSeparateDepthStencilLayoutsFeaturesKHR`](#physicaldeviceseparatedepthstencillayoutsfeatureskhr)
- [`PhysicalDeviceShaderAtomicInt64FeaturesKHR`](#physicaldeviceshaderatomicint64featureskhr)
- [`PhysicalDeviceShaderDemoteToHelperInvocationFeaturesEXT`](#physicaldeviceshaderdemotetohelperinvocationfeaturesext)
- [`PhysicalDeviceShaderDrawParameterFeatures`](#physicaldeviceshaderdrawparameterfeatures)
- [`PhysicalDeviceShaderFloat16Int8FeaturesKHR`](#physicaldeviceshaderfloat16int8featureskhr)
- [`PhysicalDeviceShaderIntegerDotProductFeaturesKHR`](#physicaldeviceshaderintegerdotproductfeatureskhr)
- [`PhysicalDeviceShaderIntegerDotProductPropertiesKHR`](#physicaldeviceshaderintegerdotproductpropertieskhr)
- [`PhysicalDeviceShaderSubgroupExtendedTypesFeaturesKHR`](#physicaldeviceshadersubgroupextendedtypesfeatureskhr)
- [`PhysicalDeviceShaderTerminateInvocationFeaturesKHR`](#physicaldeviceshaderterminateinvocationfeatureskhr)
- [`PhysicalDeviceSparseImageFormatInfo2KHR`](#physicaldevicesparseimageformatinfo2khr)
- [`PhysicalDeviceSubgroupSizeControlFeaturesEXT`](#physicaldevicesubgroupsizecontrolfeaturesext)
- [`PhysicalDeviceSubgroupSizeControlPropertiesEXT`](#physicaldevicesubgroupsizecontrolpropertiesext)
- [`PhysicalDeviceSynchronization2FeaturesKHR`](#physicaldevicesynchronization2featureskhr)
- [`PhysicalDeviceTexelBufferAlignmentPropertiesEXT`](#physicaldevicetexelbufferalignmentpropertiesext)
- [`PhysicalDeviceTextureCompressionASTCHDRFeaturesEXT`](#physicaldevicetexturecompressionastchdrfeaturesext)
- [`PhysicalDeviceTimelineSemaphoreFeaturesKHR`](#physicaldevicetimelinesemaphorefeatureskhr)
- [`PhysicalDeviceTimelineSemaphorePropertiesKHR`](#physicaldevicetimelinesemaphorepropertieskhr)
- [`PhysicalDeviceToolPropertiesEXT`](#physicaldevicetoolpropertiesext)
- [`PhysicalDeviceUniformBufferStandardLayoutFeaturesKHR`](#physicaldeviceuniformbufferstandardlayoutfeatureskhr)
- [`PhysicalDeviceVariablePointerFeatures`](#physicaldevicevariablepointerfeatures)
- [`PhysicalDeviceVariablePointerFeaturesKHR`](#physicaldevicevariablepointerfeatureskhr)
- [`PhysicalDeviceVariablePointersFeaturesKHR`](#physicaldevicevariablepointersfeatureskhr)
- [`PhysicalDeviceVertexAttributeDivisorFeaturesEXT`](#physicaldevicevertexattributedivisorfeaturesext)
- [`PhysicalDeviceVulkanMemoryModelFeaturesKHR`](#physicaldevicevulkanmemorymodelfeatureskhr)
- [`PhysicalDeviceZeroInitializeWorkgroupMemoryFeaturesKHR`](#physicaldevicezeroinitializeworkgroupmemoryfeatureskhr)
- [`PipelineCreationFeedbackCreateInfoEXT`](#pipelinecreationfeedbackcreateinfoext)
- [`PipelineCreationFeedbackEXT`](#pipelinecreationfeedbackext)
- [`PipelineCreationFeedbackFlagsEXT`](#pipelinecreationfeedbackflagsext)
- [`PipelineInfoEXT`](#pipelineinfoext)
- [`PipelineRasterizationLineStateCreateInfoEXT`](#pipelinerasterizationlinestatecreateinfoext)
- [`PipelineRenderingCreateInfoKHR`](#pipelinerenderingcreateinfokhr)
- [`PipelineShaderStageRequiredSubgroupSizeCreateInfoEXT`](#pipelineshaderstagerequiredsubgroupsizecreateinfoext)
- [`PipelineStageFlags2KHR`](#pipelinestageflags2khr)
- [`PipelineTessellationDomainOriginStateCreateInfoKHR`](#pipelinetessellationdomainoriginstatecreateinfokhr)
- [`PipelineVertexInputDivisorStateCreateInfoEXT`](#pipelinevertexinputdivisorstatecreateinfoext)
- [`PointClippingBehaviorKHR`](#pointclippingbehaviorkhr)
- [`PrivateDataSlotCreateFlagsEXT`](#privatedataslotcreateflagsext)
- [`PrivateDataSlotCreateInfoEXT`](#privatedataslotcreateinfoext)
- [`PrivateDataSlotEXT`](#privatedataslotext)
- [`QueryPoolCreateInfoINTEL`](#querypoolcreateinfointel)
- [`QueueFamilyGlobalPriorityPropertiesEXT`](#queuefamilyglobalprioritypropertiesext)
- [`QueueFamilyProperties2KHR`](#queuefamilyproperties2khr)
- [`QueueGlobalPriorityEXT`](#queueglobalpriorityext)
- [`RayTracingShaderGroupTypeNV`](#raytracingshadergrouptypenv)
- [`RenderPassAttachmentBeginInfoKHR`](#renderpassattachmentbegininfokhr)
- [`RenderPassCreateInfo2KHR`](#renderpasscreateinfo2khr)
- [`RenderPassInputAttachmentAspectCreateInfoKHR`](#renderpassinputattachmentaspectcreateinfokhr)
- [`RenderPassMultiviewCreateInfoKHR`](#renderpassmultiviewcreateinfokhr)
- [`RenderingAttachmentInfoKHR`](#renderingattachmentinfokhr)
- [`RenderingFlagsKHR`](#renderingflagskhr)
- [`RenderingInfoKHR`](#renderinginfokhr)
- [`ResolveImageInfo2KHR`](#resolveimageinfo2khr)
- [`ResolveModeFlagsKHR`](#resolvemodeflagskhr)
- [`SamplerReductionModeCreateInfoEXT`](#samplerreductionmodecreateinfoext)
- [`SamplerReductionModeEXT`](#samplerreductionmodeext)
- [`SamplerYcbcrConversionCreateInfoKHR`](#samplerycbcrconversioncreateinfokhr)
- [`SamplerYcbcrConversionImageFormatPropertiesKHR`](#samplerycbcrconversionimageformatpropertieskhr)
- [`SamplerYcbcrConversionInfoKHR`](#samplerycbcrconversioninfokhr)
- [`SamplerYcbcrConversionKHR`](#samplerycbcrconversionkhr)
- [`SamplerYcbcrModelConversionKHR`](#samplerycbcrmodelconversionkhr)
- [`SamplerYcbcrRangeKHR`](#samplerycbcrrangekhr)
- [`ScopeNV`](#scopenv)
- [`SemaphoreImportFlagsKHR`](#semaphoreimportflagskhr)
- [`SemaphoreSignalInfoKHR`](#semaphoresignalinfokhr)
- [`SemaphoreSubmitInfoKHR`](#semaphoresubmitinfokhr)
- [`SemaphoreTypeCreateInfoKHR`](#semaphoretypecreateinfokhr)
- [`SemaphoreTypeKHR`](#semaphoretypekhr)
- [`SemaphoreWaitFlagsKHR`](#semaphorewaitflagskhr)
- [`SemaphoreWaitInfoKHR`](#semaphorewaitinfokhr)
- [`ShaderFloatControlsIndependenceKHR`](#shaderfloatcontrolsindependencekhr)
- [`ShaderRequiredSubgroupSizeCreateInfoEXT`](#shaderrequiredsubgroupsizecreateinfoext)
- [`SparseImageFormatProperties2KHR`](#sparseimageformatproperties2khr)
- [`SparseImageMemoryRequirements2KHR`](#sparseimagememoryrequirements2khr)
- [`SubmitFlagsKHR`](#submitflagskhr)
- [`SubmitInfo2KHR`](#submitinfo2khr)
- [`SubpassBeginInfoKHR`](#subpassbegininfokhr)
- [`SubpassDependency2KHR`](#subpassdependency2khr)
- [`SubpassDescription2KHR`](#subpassdescription2khr)
- [`SubpassDescriptionDepthStencilResolveKHR`](#subpassdescriptiondepthstencilresolvekhr)
- [`SubpassEndInfoKHR`](#subpassendinfokhr)
- [`SubresourceLayout2EXT`](#subresourcelayout2ext)
- [`TessellationDomainOriginKHR`](#tessellationdomainoriginkhr)
- [`TimeDomainEXT`](#timedomainext)
- [`TimelineSemaphoreSubmitInfoKHR`](#timelinesemaphoresubmitinfokhr)
- [`ToolPurposeFlagsEXT`](#toolpurposeflagsext)
- [`TransformMatrixNV`](#transformmatrixnv)
- [`VertexInputBindingDivisorDescriptionEXT`](#vertexinputbindingdivisordescriptionext)
- [`WriteDescriptorSetInlineUniformBlockEXT`](#writedescriptorsetinlineuniformblockext)

---

## ash::vk::aliases::AabbPositionsNV

*Type Alias*: `AabbPositionsKHR`



## ash::vk::aliases::AccelerationStructureInstanceNV

*Type Alias*: `AccelerationStructureInstanceKHR`



## ash::vk::aliases::AccelerationStructureTypeNV

*Type Alias*: `AccelerationStructureTypeKHR`



## ash::vk::aliases::AccessFlags2KHR

*Type Alias*: `AccessFlags2`



## ash::vk::aliases::AttachmentDescription2KHR

*Type Alias*: `AttachmentDescription2<'a>`



## ash::vk::aliases::AttachmentDescriptionStencilLayoutKHR

*Type Alias*: `AttachmentDescriptionStencilLayout<'a>`



## ash::vk::aliases::AttachmentReference2KHR

*Type Alias*: `AttachmentReference2<'a>`



## ash::vk::aliases::AttachmentReferenceStencilLayoutKHR

*Type Alias*: `AttachmentReferenceStencilLayout<'a>`



## ash::vk::aliases::AttachmentSampleCountInfoNV

*Type Alias*: `AttachmentSampleCountInfoAMD<'a>`



## ash::vk::aliases::BindBufferMemoryDeviceGroupInfoKHR

*Type Alias*: `BindBufferMemoryDeviceGroupInfo<'a>`



## ash::vk::aliases::BindBufferMemoryInfoKHR

*Type Alias*: `BindBufferMemoryInfo<'a>`



## ash::vk::aliases::BindImageMemoryDeviceGroupInfoKHR

*Type Alias*: `BindImageMemoryDeviceGroupInfo<'a>`



## ash::vk::aliases::BindImageMemoryInfoKHR

*Type Alias*: `BindImageMemoryInfo<'a>`



## ash::vk::aliases::BindImagePlaneMemoryInfoKHR

*Type Alias*: `BindImagePlaneMemoryInfo<'a>`



## ash::vk::aliases::BlitImageInfo2KHR

*Type Alias*: `BlitImageInfo2<'a>`



## ash::vk::aliases::BufferCopy2KHR

*Type Alias*: `BufferCopy2<'a>`



## ash::vk::aliases::BufferDeviceAddressInfoEXT

*Type Alias*: `BufferDeviceAddressInfo<'a>`



## ash::vk::aliases::BufferDeviceAddressInfoKHR

*Type Alias*: `BufferDeviceAddressInfo<'a>`



## ash::vk::aliases::BufferImageCopy2KHR

*Type Alias*: `BufferImageCopy2<'a>`



## ash::vk::aliases::BufferMemoryBarrier2KHR

*Type Alias*: `BufferMemoryBarrier2<'a>`



## ash::vk::aliases::BufferMemoryRequirementsInfo2KHR

*Type Alias*: `BufferMemoryRequirementsInfo2<'a>`



## ash::vk::aliases::BufferOpaqueCaptureAddressCreateInfoKHR

*Type Alias*: `BufferOpaqueCaptureAddressCreateInfo<'a>`



## ash::vk::aliases::BuildAccelerationStructureFlagsNV

*Type Alias*: `BuildAccelerationStructureFlagsKHR`



## ash::vk::aliases::CalibratedTimestampInfoEXT

*Type Alias*: `CalibratedTimestampInfoKHR<'a>`



## ash::vk::aliases::ChromaLocationKHR

*Type Alias*: `ChromaLocation`



## ash::vk::aliases::CommandBufferInheritanceRenderingInfoKHR

*Type Alias*: `CommandBufferInheritanceRenderingInfo<'a>`



## ash::vk::aliases::CommandBufferSubmitInfoKHR

*Type Alias*: `CommandBufferSubmitInfo<'a>`



## ash::vk::aliases::CommandPoolTrimFlagsKHR

*Type Alias*: `CommandPoolTrimFlags`



## ash::vk::aliases::ComponentTypeNV

*Type Alias*: `ComponentTypeKHR`



## ash::vk::aliases::ConformanceVersionKHR

*Type Alias*: `ConformanceVersion`



## ash::vk::aliases::CopyAccelerationStructureModeNV

*Type Alias*: `CopyAccelerationStructureModeKHR`



## ash::vk::aliases::CopyBufferInfo2KHR

*Type Alias*: `CopyBufferInfo2<'a>`



## ash::vk::aliases::CopyBufferToImageInfo2KHR

*Type Alias*: `CopyBufferToImageInfo2<'a>`



## ash::vk::aliases::CopyImageInfo2KHR

*Type Alias*: `CopyImageInfo2<'a>`



## ash::vk::aliases::CopyImageToBufferInfo2KHR

*Type Alias*: `CopyImageToBufferInfo2<'a>`



## ash::vk::aliases::DependencyInfoKHR

*Type Alias*: `DependencyInfo<'a>`



## ash::vk::aliases::DescriptorBindingFlagsEXT

*Type Alias*: `DescriptorBindingFlags`



## ash::vk::aliases::DescriptorPoolInlineUniformBlockCreateInfoEXT

*Type Alias*: `DescriptorPoolInlineUniformBlockCreateInfo<'a>`



## ash::vk::aliases::DescriptorSetLayoutBindingFlagsCreateInfoEXT

*Type Alias*: `DescriptorSetLayoutBindingFlagsCreateInfo<'a>`



## ash::vk::aliases::DescriptorSetLayoutSupportKHR

*Type Alias*: `DescriptorSetLayoutSupport<'a>`



## ash::vk::aliases::DescriptorSetVariableDescriptorCountAllocateInfoEXT

*Type Alias*: `DescriptorSetVariableDescriptorCountAllocateInfo<'a>`



## ash::vk::aliases::DescriptorSetVariableDescriptorCountLayoutSupportEXT

*Type Alias*: `DescriptorSetVariableDescriptorCountLayoutSupport<'a>`



## ash::vk::aliases::DescriptorUpdateTemplateCreateFlagsKHR

*Type Alias*: `DescriptorUpdateTemplateCreateFlags`



## ash::vk::aliases::DescriptorUpdateTemplateCreateInfoKHR

*Type Alias*: `DescriptorUpdateTemplateCreateInfo<'a>`



## ash::vk::aliases::DescriptorUpdateTemplateEntryKHR

*Type Alias*: `DescriptorUpdateTemplateEntry`



## ash::vk::aliases::DescriptorUpdateTemplateKHR

*Type Alias*: `DescriptorUpdateTemplate`



## ash::vk::aliases::DescriptorUpdateTemplateTypeKHR

*Type Alias*: `DescriptorUpdateTemplateType`



## ash::vk::aliases::DeviceBufferMemoryRequirementsKHR

*Type Alias*: `DeviceBufferMemoryRequirements<'a>`



## ash::vk::aliases::DeviceGroupBindSparseInfoKHR

*Type Alias*: `DeviceGroupBindSparseInfo<'a>`



## ash::vk::aliases::DeviceGroupCommandBufferBeginInfoKHR

*Type Alias*: `DeviceGroupCommandBufferBeginInfo<'a>`



## ash::vk::aliases::DeviceGroupDeviceCreateInfoKHR

*Type Alias*: `DeviceGroupDeviceCreateInfo<'a>`



## ash::vk::aliases::DeviceGroupRenderPassBeginInfoKHR

*Type Alias*: `DeviceGroupRenderPassBeginInfo<'a>`



## ash::vk::aliases::DeviceGroupSubmitInfoKHR

*Type Alias*: `DeviceGroupSubmitInfo<'a>`



## ash::vk::aliases::DeviceImageMemoryRequirementsKHR

*Type Alias*: `DeviceImageMemoryRequirements<'a>`



## ash::vk::aliases::DeviceMemoryOpaqueCaptureAddressInfoKHR

*Type Alias*: `DeviceMemoryOpaqueCaptureAddressInfo<'a>`



## ash::vk::aliases::DevicePrivateDataCreateInfoEXT

*Type Alias*: `DevicePrivateDataCreateInfo<'a>`



## ash::vk::aliases::DeviceQueueGlobalPriorityCreateInfoEXT

*Type Alias*: `DeviceQueueGlobalPriorityCreateInfoKHR<'a>`



## ash::vk::aliases::DriverIdKHR

*Type Alias*: `DriverId`



## ash::vk::aliases::ExportFenceCreateInfoKHR

*Type Alias*: `ExportFenceCreateInfo<'a>`



## ash::vk::aliases::ExportMemoryAllocateInfoKHR

*Type Alias*: `ExportMemoryAllocateInfo<'a>`



## ash::vk::aliases::ExportSemaphoreCreateInfoKHR

*Type Alias*: `ExportSemaphoreCreateInfo<'a>`



## ash::vk::aliases::ExternalBufferPropertiesKHR

*Type Alias*: `ExternalBufferProperties<'a>`



## ash::vk::aliases::ExternalFenceFeatureFlagsKHR

*Type Alias*: `ExternalFenceFeatureFlags`



## ash::vk::aliases::ExternalFenceHandleTypeFlagsKHR

*Type Alias*: `ExternalFenceHandleTypeFlags`



## ash::vk::aliases::ExternalFencePropertiesKHR

*Type Alias*: `ExternalFenceProperties<'a>`



## ash::vk::aliases::ExternalImageFormatPropertiesKHR

*Type Alias*: `ExternalImageFormatProperties<'a>`



## ash::vk::aliases::ExternalMemoryBufferCreateInfoKHR

*Type Alias*: `ExternalMemoryBufferCreateInfo<'a>`



## ash::vk::aliases::ExternalMemoryFeatureFlagsKHR

*Type Alias*: `ExternalMemoryFeatureFlags`



## ash::vk::aliases::ExternalMemoryHandleTypeFlagsKHR

*Type Alias*: `ExternalMemoryHandleTypeFlags`



## ash::vk::aliases::ExternalMemoryImageCreateInfoKHR

*Type Alias*: `ExternalMemoryImageCreateInfo<'a>`



## ash::vk::aliases::ExternalMemoryPropertiesKHR

*Type Alias*: `ExternalMemoryProperties`



## ash::vk::aliases::ExternalSemaphoreFeatureFlagsKHR

*Type Alias*: `ExternalSemaphoreFeatureFlags`



## ash::vk::aliases::ExternalSemaphoreHandleTypeFlagsKHR

*Type Alias*: `ExternalSemaphoreHandleTypeFlags`



## ash::vk::aliases::ExternalSemaphorePropertiesKHR

*Type Alias*: `ExternalSemaphoreProperties<'a>`



## ash::vk::aliases::FenceImportFlagsKHR

*Type Alias*: `FenceImportFlags`



## ash::vk::aliases::FormatFeatureFlags2KHR

*Type Alias*: `FormatFeatureFlags2`



## ash::vk::aliases::FormatProperties2KHR

*Type Alias*: `FormatProperties2<'a>`



## ash::vk::aliases::FormatProperties3KHR

*Type Alias*: `FormatProperties3<'a>`



## ash::vk::aliases::FramebufferAttachmentImageInfoKHR

*Type Alias*: `FramebufferAttachmentImageInfo<'a>`



## ash::vk::aliases::FramebufferAttachmentsCreateInfoKHR

*Type Alias*: `FramebufferAttachmentsCreateInfo<'a>`



## ash::vk::aliases::GeometryFlagsNV

*Type Alias*: `GeometryFlagsKHR`



## ash::vk::aliases::GeometryInstanceFlagsNV

*Type Alias*: `GeometryInstanceFlagsKHR`



## ash::vk::aliases::GeometryTypeNV

*Type Alias*: `GeometryTypeKHR`



## ash::vk::aliases::ImageBlit2KHR

*Type Alias*: `ImageBlit2<'a>`



## ash::vk::aliases::ImageCopy2KHR

*Type Alias*: `ImageCopy2<'a>`



## ash::vk::aliases::ImageFormatListCreateInfoKHR

*Type Alias*: `ImageFormatListCreateInfo<'a>`



## ash::vk::aliases::ImageFormatProperties2KHR

*Type Alias*: `ImageFormatProperties2<'a>`



## ash::vk::aliases::ImageMemoryBarrier2KHR

*Type Alias*: `ImageMemoryBarrier2<'a>`



## ash::vk::aliases::ImageMemoryRequirementsInfo2KHR

*Type Alias*: `ImageMemoryRequirementsInfo2<'a>`



## ash::vk::aliases::ImagePlaneMemoryRequirementsInfoKHR

*Type Alias*: `ImagePlaneMemoryRequirementsInfo<'a>`



## ash::vk::aliases::ImageResolve2KHR

*Type Alias*: `ImageResolve2<'a>`



## ash::vk::aliases::ImageSparseMemoryRequirementsInfo2KHR

*Type Alias*: `ImageSparseMemoryRequirementsInfo2<'a>`



## ash::vk::aliases::ImageStencilUsageCreateInfoEXT

*Type Alias*: `ImageStencilUsageCreateInfo<'a>`



## ash::vk::aliases::ImageSubresource2EXT

*Type Alias*: `ImageSubresource2KHR<'a>`



## ash::vk::aliases::ImageViewUsageCreateInfoKHR

*Type Alias*: `ImageViewUsageCreateInfo<'a>`



## ash::vk::aliases::InputAttachmentAspectReferenceKHR

*Type Alias*: `InputAttachmentAspectReference`



## ash::vk::aliases::LineRasterizationModeEXT

*Type Alias*: `LineRasterizationModeKHR`



## ash::vk::aliases::MemoryAllocateFlagsInfoKHR

*Type Alias*: `MemoryAllocateFlagsInfo<'a>`



## ash::vk::aliases::MemoryAllocateFlagsKHR

*Type Alias*: `MemoryAllocateFlags`



## ash::vk::aliases::MemoryBarrier2KHR

*Type Alias*: `MemoryBarrier2<'a>`



## ash::vk::aliases::MemoryDedicatedAllocateInfoKHR

*Type Alias*: `MemoryDedicatedAllocateInfo<'a>`



## ash::vk::aliases::MemoryDedicatedRequirementsKHR

*Type Alias*: `MemoryDedicatedRequirements<'a>`



## ash::vk::aliases::MemoryOpaqueCaptureAddressAllocateInfoKHR

*Type Alias*: `MemoryOpaqueCaptureAddressAllocateInfo<'a>`



## ash::vk::aliases::MemoryRequirements2KHR

*Type Alias*: `MemoryRequirements2<'a>`



## ash::vk::aliases::MutableDescriptorTypeCreateInfoVALVE

*Type Alias*: `MutableDescriptorTypeCreateInfoEXT<'a>`



## ash::vk::aliases::MutableDescriptorTypeListVALVE

*Type Alias*: `MutableDescriptorTypeListEXT<'a>`



## ash::vk::aliases::PeerMemoryFeatureFlagsKHR

*Type Alias*: `PeerMemoryFeatureFlags`



## ash::vk::aliases::PhysicalDevice16BitStorageFeaturesKHR

*Type Alias*: `PhysicalDevice16BitStorageFeatures<'a>`



## ash::vk::aliases::PhysicalDevice8BitStorageFeaturesKHR

*Type Alias*: `PhysicalDevice8BitStorageFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceBufferAddressFeaturesEXT

*Type Alias*: `PhysicalDeviceBufferDeviceAddressFeaturesEXT<'a>`



## ash::vk::aliases::PhysicalDeviceBufferDeviceAddressFeaturesKHR

*Type Alias*: `PhysicalDeviceBufferDeviceAddressFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceDepthStencilResolvePropertiesKHR

*Type Alias*: `PhysicalDeviceDepthStencilResolveProperties<'a>`



## ash::vk::aliases::PhysicalDeviceDescriptorIndexingFeaturesEXT

*Type Alias*: `PhysicalDeviceDescriptorIndexingFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceDescriptorIndexingPropertiesEXT

*Type Alias*: `PhysicalDeviceDescriptorIndexingProperties<'a>`



## ash::vk::aliases::PhysicalDeviceDriverPropertiesKHR

*Type Alias*: `PhysicalDeviceDriverProperties<'a>`



## ash::vk::aliases::PhysicalDeviceDynamicRenderingFeaturesKHR

*Type Alias*: `PhysicalDeviceDynamicRenderingFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceExternalBufferInfoKHR

*Type Alias*: `PhysicalDeviceExternalBufferInfo<'a>`



## ash::vk::aliases::PhysicalDeviceExternalFenceInfoKHR

*Type Alias*: `PhysicalDeviceExternalFenceInfo<'a>`



## ash::vk::aliases::PhysicalDeviceExternalImageFormatInfoKHR

*Type Alias*: `PhysicalDeviceExternalImageFormatInfo<'a>`



## ash::vk::aliases::PhysicalDeviceExternalSemaphoreInfoKHR

*Type Alias*: `PhysicalDeviceExternalSemaphoreInfo<'a>`



## ash::vk::aliases::PhysicalDeviceFeatures2KHR

*Type Alias*: `PhysicalDeviceFeatures2<'a>`



## ash::vk::aliases::PhysicalDeviceFloat16Int8FeaturesKHR

*Type Alias*: `PhysicalDeviceShaderFloat16Int8Features<'a>`



## ash::vk::aliases::PhysicalDeviceFloatControlsPropertiesKHR

*Type Alias*: `PhysicalDeviceFloatControlsProperties<'a>`



## ash::vk::aliases::PhysicalDeviceFragmentShaderBarycentricFeaturesNV

*Type Alias*: `PhysicalDeviceFragmentShaderBarycentricFeaturesKHR<'a>`



## ash::vk::aliases::PhysicalDeviceGlobalPriorityQueryFeaturesEXT

*Type Alias*: `PhysicalDeviceGlobalPriorityQueryFeaturesKHR<'a>`



## ash::vk::aliases::PhysicalDeviceGroupPropertiesKHR

*Type Alias*: `PhysicalDeviceGroupProperties<'a>`



## ash::vk::aliases::PhysicalDeviceHostQueryResetFeaturesEXT

*Type Alias*: `PhysicalDeviceHostQueryResetFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceIDPropertiesKHR

*Type Alias*: `PhysicalDeviceIDProperties<'a>`



## ash::vk::aliases::PhysicalDeviceImageFormatInfo2KHR

*Type Alias*: `PhysicalDeviceImageFormatInfo2<'a>`



## ash::vk::aliases::PhysicalDeviceImageRobustnessFeaturesEXT

*Type Alias*: `PhysicalDeviceImageRobustnessFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceImagelessFramebufferFeaturesKHR

*Type Alias*: `PhysicalDeviceImagelessFramebufferFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceIndexTypeUint8FeaturesEXT

*Type Alias*: `PhysicalDeviceIndexTypeUint8FeaturesKHR<'a>`



## ash::vk::aliases::PhysicalDeviceInlineUniformBlockFeaturesEXT

*Type Alias*: `PhysicalDeviceInlineUniformBlockFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceInlineUniformBlockPropertiesEXT

*Type Alias*: `PhysicalDeviceInlineUniformBlockProperties<'a>`



## ash::vk::aliases::PhysicalDeviceLineRasterizationFeaturesEXT

*Type Alias*: `PhysicalDeviceLineRasterizationFeaturesKHR<'a>`



## ash::vk::aliases::PhysicalDeviceLineRasterizationPropertiesEXT

*Type Alias*: `PhysicalDeviceLineRasterizationPropertiesKHR<'a>`



## ash::vk::aliases::PhysicalDeviceMaintenance3PropertiesKHR

*Type Alias*: `PhysicalDeviceMaintenance3Properties<'a>`



## ash::vk::aliases::PhysicalDeviceMaintenance4FeaturesKHR

*Type Alias*: `PhysicalDeviceMaintenance4Features<'a>`



## ash::vk::aliases::PhysicalDeviceMaintenance4PropertiesKHR

*Type Alias*: `PhysicalDeviceMaintenance4Properties<'a>`



## ash::vk::aliases::PhysicalDeviceMemoryProperties2KHR

*Type Alias*: `PhysicalDeviceMemoryProperties2<'a>`



## ash::vk::aliases::PhysicalDeviceMultiviewFeaturesKHR

*Type Alias*: `PhysicalDeviceMultiviewFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceMultiviewPropertiesKHR

*Type Alias*: `PhysicalDeviceMultiviewProperties<'a>`



## ash::vk::aliases::PhysicalDeviceMutableDescriptorTypeFeaturesVALVE

*Type Alias*: `PhysicalDeviceMutableDescriptorTypeFeaturesEXT<'a>`



## ash::vk::aliases::PhysicalDevicePipelineCreationCacheControlFeaturesEXT

*Type Alias*: `PhysicalDevicePipelineCreationCacheControlFeatures<'a>`



## ash::vk::aliases::PhysicalDevicePointClippingPropertiesKHR

*Type Alias*: `PhysicalDevicePointClippingProperties<'a>`



## ash::vk::aliases::PhysicalDevicePrivateDataFeaturesEXT

*Type Alias*: `PhysicalDevicePrivateDataFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceProperties2KHR

*Type Alias*: `PhysicalDeviceProperties2<'a>`



## ash::vk::aliases::PhysicalDeviceRasterizationOrderAttachmentAccessFeaturesARM

*Type Alias*: `PhysicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT<'a>`



## ash::vk::aliases::PhysicalDeviceSamplerFilterMinmaxPropertiesEXT

*Type Alias*: `PhysicalDeviceSamplerFilterMinmaxProperties<'a>`



## ash::vk::aliases::PhysicalDeviceSamplerYcbcrConversionFeaturesKHR

*Type Alias*: `PhysicalDeviceSamplerYcbcrConversionFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceScalarBlockLayoutFeaturesEXT

*Type Alias*: `PhysicalDeviceScalarBlockLayoutFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceSeparateDepthStencilLayoutsFeaturesKHR

*Type Alias*: `PhysicalDeviceSeparateDepthStencilLayoutsFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceShaderAtomicInt64FeaturesKHR

*Type Alias*: `PhysicalDeviceShaderAtomicInt64Features<'a>`



## ash::vk::aliases::PhysicalDeviceShaderDemoteToHelperInvocationFeaturesEXT

*Type Alias*: `PhysicalDeviceShaderDemoteToHelperInvocationFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceShaderDrawParameterFeatures

*Type Alias*: `PhysicalDeviceShaderDrawParametersFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceShaderFloat16Int8FeaturesKHR

*Type Alias*: `PhysicalDeviceShaderFloat16Int8Features<'a>`



## ash::vk::aliases::PhysicalDeviceShaderIntegerDotProductFeaturesKHR

*Type Alias*: `PhysicalDeviceShaderIntegerDotProductFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceShaderIntegerDotProductPropertiesKHR

*Type Alias*: `PhysicalDeviceShaderIntegerDotProductProperties<'a>`



## ash::vk::aliases::PhysicalDeviceShaderSubgroupExtendedTypesFeaturesKHR

*Type Alias*: `PhysicalDeviceShaderSubgroupExtendedTypesFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceShaderTerminateInvocationFeaturesKHR

*Type Alias*: `PhysicalDeviceShaderTerminateInvocationFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceSparseImageFormatInfo2KHR

*Type Alias*: `PhysicalDeviceSparseImageFormatInfo2<'a>`



## ash::vk::aliases::PhysicalDeviceSubgroupSizeControlFeaturesEXT

*Type Alias*: `PhysicalDeviceSubgroupSizeControlFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceSubgroupSizeControlPropertiesEXT

*Type Alias*: `PhysicalDeviceSubgroupSizeControlProperties<'a>`



## ash::vk::aliases::PhysicalDeviceSynchronization2FeaturesKHR

*Type Alias*: `PhysicalDeviceSynchronization2Features<'a>`



## ash::vk::aliases::PhysicalDeviceTexelBufferAlignmentPropertiesEXT

*Type Alias*: `PhysicalDeviceTexelBufferAlignmentProperties<'a>`



## ash::vk::aliases::PhysicalDeviceTextureCompressionASTCHDRFeaturesEXT

*Type Alias*: `PhysicalDeviceTextureCompressionASTCHDRFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceTimelineSemaphoreFeaturesKHR

*Type Alias*: `PhysicalDeviceTimelineSemaphoreFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceTimelineSemaphorePropertiesKHR

*Type Alias*: `PhysicalDeviceTimelineSemaphoreProperties<'a>`



## ash::vk::aliases::PhysicalDeviceToolPropertiesEXT

*Type Alias*: `PhysicalDeviceToolProperties<'a>`



## ash::vk::aliases::PhysicalDeviceUniformBufferStandardLayoutFeaturesKHR

*Type Alias*: `PhysicalDeviceUniformBufferStandardLayoutFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceVariablePointerFeatures

*Type Alias*: `PhysicalDeviceVariablePointersFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceVariablePointerFeaturesKHR

*Type Alias*: `PhysicalDeviceVariablePointersFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceVariablePointersFeaturesKHR

*Type Alias*: `PhysicalDeviceVariablePointersFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceVertexAttributeDivisorFeaturesEXT

*Type Alias*: `PhysicalDeviceVertexAttributeDivisorFeaturesKHR<'a>`



## ash::vk::aliases::PhysicalDeviceVulkanMemoryModelFeaturesKHR

*Type Alias*: `PhysicalDeviceVulkanMemoryModelFeatures<'a>`



## ash::vk::aliases::PhysicalDeviceZeroInitializeWorkgroupMemoryFeaturesKHR

*Type Alias*: `PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures<'a>`



## ash::vk::aliases::PipelineCreationFeedbackCreateInfoEXT

*Type Alias*: `PipelineCreationFeedbackCreateInfo<'a>`



## ash::vk::aliases::PipelineCreationFeedbackEXT

*Type Alias*: `PipelineCreationFeedback`



## ash::vk::aliases::PipelineCreationFeedbackFlagsEXT

*Type Alias*: `PipelineCreationFeedbackFlags`



## ash::vk::aliases::PipelineInfoEXT

*Type Alias*: `PipelineInfoKHR<'a>`



## ash::vk::aliases::PipelineRasterizationLineStateCreateInfoEXT

*Type Alias*: `PipelineRasterizationLineStateCreateInfoKHR<'a>`



## ash::vk::aliases::PipelineRenderingCreateInfoKHR

*Type Alias*: `PipelineRenderingCreateInfo<'a>`



## ash::vk::aliases::PipelineShaderStageRequiredSubgroupSizeCreateInfoEXT

*Type Alias*: `PipelineShaderStageRequiredSubgroupSizeCreateInfo<'a>`



## ash::vk::aliases::PipelineStageFlags2KHR

*Type Alias*: `PipelineStageFlags2`



## ash::vk::aliases::PipelineTessellationDomainOriginStateCreateInfoKHR

*Type Alias*: `PipelineTessellationDomainOriginStateCreateInfo<'a>`



## ash::vk::aliases::PipelineVertexInputDivisorStateCreateInfoEXT

*Type Alias*: `PipelineVertexInputDivisorStateCreateInfoKHR<'a>`



## ash::vk::aliases::PointClippingBehaviorKHR

*Type Alias*: `PointClippingBehavior`



## ash::vk::aliases::PrivateDataSlotCreateFlagsEXT

*Type Alias*: `PrivateDataSlotCreateFlags`



## ash::vk::aliases::PrivateDataSlotCreateInfoEXT

*Type Alias*: `PrivateDataSlotCreateInfo<'a>`



## ash::vk::aliases::PrivateDataSlotEXT

*Type Alias*: `PrivateDataSlot`



## ash::vk::aliases::QueryPoolCreateInfoINTEL

*Type Alias*: `QueryPoolPerformanceQueryCreateInfoINTEL<'a>`



## ash::vk::aliases::QueueFamilyGlobalPriorityPropertiesEXT

*Type Alias*: `QueueFamilyGlobalPriorityPropertiesKHR<'a>`



## ash::vk::aliases::QueueFamilyProperties2KHR

*Type Alias*: `QueueFamilyProperties2<'a>`



## ash::vk::aliases::QueueGlobalPriorityEXT

*Type Alias*: `QueueGlobalPriorityKHR`



## ash::vk::aliases::RayTracingShaderGroupTypeNV

*Type Alias*: `RayTracingShaderGroupTypeKHR`



## ash::vk::aliases::RenderPassAttachmentBeginInfoKHR

*Type Alias*: `RenderPassAttachmentBeginInfo<'a>`



## ash::vk::aliases::RenderPassCreateInfo2KHR

*Type Alias*: `RenderPassCreateInfo2<'a>`



## ash::vk::aliases::RenderPassInputAttachmentAspectCreateInfoKHR

*Type Alias*: `RenderPassInputAttachmentAspectCreateInfo<'a>`



## ash::vk::aliases::RenderPassMultiviewCreateInfoKHR

*Type Alias*: `RenderPassMultiviewCreateInfo<'a>`



## ash::vk::aliases::RenderingAttachmentInfoKHR

*Type Alias*: `RenderingAttachmentInfo<'a>`



## ash::vk::aliases::RenderingFlagsKHR

*Type Alias*: `RenderingFlags`



## ash::vk::aliases::RenderingInfoKHR

*Type Alias*: `RenderingInfo<'a>`



## ash::vk::aliases::ResolveImageInfo2KHR

*Type Alias*: `ResolveImageInfo2<'a>`



## ash::vk::aliases::ResolveModeFlagsKHR

*Type Alias*: `ResolveModeFlags`



## ash::vk::aliases::SamplerReductionModeCreateInfoEXT

*Type Alias*: `SamplerReductionModeCreateInfo<'a>`



## ash::vk::aliases::SamplerReductionModeEXT

*Type Alias*: `SamplerReductionMode`



## ash::vk::aliases::SamplerYcbcrConversionCreateInfoKHR

*Type Alias*: `SamplerYcbcrConversionCreateInfo<'a>`



## ash::vk::aliases::SamplerYcbcrConversionImageFormatPropertiesKHR

*Type Alias*: `SamplerYcbcrConversionImageFormatProperties<'a>`



## ash::vk::aliases::SamplerYcbcrConversionInfoKHR

*Type Alias*: `SamplerYcbcrConversionInfo<'a>`



## ash::vk::aliases::SamplerYcbcrConversionKHR

*Type Alias*: `SamplerYcbcrConversion`



## ash::vk::aliases::SamplerYcbcrModelConversionKHR

*Type Alias*: `SamplerYcbcrModelConversion`



## ash::vk::aliases::SamplerYcbcrRangeKHR

*Type Alias*: `SamplerYcbcrRange`



## ash::vk::aliases::ScopeNV

*Type Alias*: `ScopeKHR`



## ash::vk::aliases::SemaphoreImportFlagsKHR

*Type Alias*: `SemaphoreImportFlags`



## ash::vk::aliases::SemaphoreSignalInfoKHR

*Type Alias*: `SemaphoreSignalInfo<'a>`



## ash::vk::aliases::SemaphoreSubmitInfoKHR

*Type Alias*: `SemaphoreSubmitInfo<'a>`



## ash::vk::aliases::SemaphoreTypeCreateInfoKHR

*Type Alias*: `SemaphoreTypeCreateInfo<'a>`



## ash::vk::aliases::SemaphoreTypeKHR

*Type Alias*: `SemaphoreType`



## ash::vk::aliases::SemaphoreWaitFlagsKHR

*Type Alias*: `SemaphoreWaitFlags`



## ash::vk::aliases::SemaphoreWaitInfoKHR

*Type Alias*: `SemaphoreWaitInfo<'a>`



## ash::vk::aliases::ShaderFloatControlsIndependenceKHR

*Type Alias*: `ShaderFloatControlsIndependence`



## ash::vk::aliases::ShaderRequiredSubgroupSizeCreateInfoEXT

*Type Alias*: `PipelineShaderStageRequiredSubgroupSizeCreateInfo<'a>`



## ash::vk::aliases::SparseImageFormatProperties2KHR

*Type Alias*: `SparseImageFormatProperties2<'a>`



## ash::vk::aliases::SparseImageMemoryRequirements2KHR

*Type Alias*: `SparseImageMemoryRequirements2<'a>`



## ash::vk::aliases::SubmitFlagsKHR

*Type Alias*: `SubmitFlags`



## ash::vk::aliases::SubmitInfo2KHR

*Type Alias*: `SubmitInfo2<'a>`



## ash::vk::aliases::SubpassBeginInfoKHR

*Type Alias*: `SubpassBeginInfo<'a>`



## ash::vk::aliases::SubpassDependency2KHR

*Type Alias*: `SubpassDependency2<'a>`



## ash::vk::aliases::SubpassDescription2KHR

*Type Alias*: `SubpassDescription2<'a>`



## ash::vk::aliases::SubpassDescriptionDepthStencilResolveKHR

*Type Alias*: `SubpassDescriptionDepthStencilResolve<'a>`



## ash::vk::aliases::SubpassEndInfoKHR

*Type Alias*: `SubpassEndInfo<'a>`



## ash::vk::aliases::SubresourceLayout2EXT

*Type Alias*: `SubresourceLayout2KHR<'a>`



## ash::vk::aliases::TessellationDomainOriginKHR

*Type Alias*: `TessellationDomainOrigin`



## ash::vk::aliases::TimeDomainEXT

*Type Alias*: `TimeDomainKHR`



## ash::vk::aliases::TimelineSemaphoreSubmitInfoKHR

*Type Alias*: `TimelineSemaphoreSubmitInfo<'a>`



## ash::vk::aliases::ToolPurposeFlagsEXT

*Type Alias*: `ToolPurposeFlags`



## ash::vk::aliases::TransformMatrixNV

*Type Alias*: `TransformMatrixKHR`



## ash::vk::aliases::VertexInputBindingDivisorDescriptionEXT

*Type Alias*: `VertexInputBindingDivisorDescriptionKHR`



## ash::vk::aliases::WriteDescriptorSetInlineUniformBlockEXT

*Type Alias*: `WriteDescriptorSetInlineUniformBlock<'a>`



