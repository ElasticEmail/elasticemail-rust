# CampaignToSave

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> | Campaign name. It is required when creating; on an update it must be omitted or equal the path name, because v5 does not rename campaigns. | [optional]
**status** | [**models::CampaignStatus**](CampaignStatus.md) |  | 
**recipients** | [**models::CampaignRecipients**](CampaignRecipients.md) |  | 
**excluded_recipients** | Option<[**models::CampaignRecipients**](CampaignRecipients.md)> |  | [optional]
**options** | Option<[**models::CampaignOptions**](CampaignOptions.md)> |  | [optional]
**content** | [**Vec<models::CampaignContent>**](CampaignContent.md) | Email content variants. At least one item is required. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


