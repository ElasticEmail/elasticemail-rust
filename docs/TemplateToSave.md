# TemplateToSave

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | Unique name for the template. It is required for create and update; an update may rename the template by supplying a different name. Renames preserve letter case exactly. | 
**subject** | Option<**String**> | The email subject, or null to clear it on an update. | [optional]
**body** | Option<[**Vec<models::TemplateBodyPart>**](TemplateBodyPart.md)> | The HTML, CSS, plain-text and AMP body parts, or null to clear the body on an update. Each ContentType may appear at most once. | [optional]
**template_scope** | [**models::TemplateScope**](TemplateScope.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


