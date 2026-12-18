# CampaignDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | The campaign's unique name. | 
**status** | [**models::CampaignStatus**](CampaignStatus.md) |  | 
**recipients** | [**models::CampaignRecipients**](CampaignRecipients.md) |  | 
**excluded_recipients** | Option<[**models::CampaignRecipients**](CampaignRecipients.md)> |  | [optional]
**options** | [**models::CampaignOptions**](CampaignOptions.md) |  | 
**content** | Option<[**Vec<models::CampaignContent>**](CampaignContent.md)> | Email content variants. Multiple variants create a split campaign. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


