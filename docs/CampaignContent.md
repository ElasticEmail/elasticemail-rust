# CampaignContent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**pool_name** | Option<**String**> | Account pool used to send this content, when one is selected. | [optional]
**from** | **String** | Verified sender address, optionally with a display name. | 
**reply_to** | Option<**String**> | Reply-to address, optionally with a display name. | [optional]
**subject** | Option<**String**> | Email subject line. | [optional]
**template_name** | Option<**String**> | Existing template name to apply, when one is selected. | [optional]
**attach_files** | Option<**Vec<String>**> | Previously uploaded files to include as attachments. | [optional]
**utm** | Option<[**models::CampaignUtm**](CampaignUtm.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


