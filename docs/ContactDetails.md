# ContactDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**email** | **String** | The contact's email address. | 
**status** | [**models::ContactStatus**](ContactStatus.md) |  | 
**marketing_blocked_reason** | Option<**String**> | Why the contact's status stops marketing email, such as campaigns and automations; null when it does not. Only the status is considered here. When an email is sent, it can also be stopped by the account's block list, its plan, a remediation or the contact's score. | [optional]
**transactional_blocked_reason** | Option<**String**> | Why the contact's status stops transactional email; null when it does not. Only the status is considered here, as for marketing email. | [optional]
**first_name** | Option<**String**> | The contact's first name. | [optional]
**last_name** | Option<**String**> | The contact's last name. | [optional]
**custom_fields** | Option<[**Vec<models::ContactCustomField>**](ContactCustomField.md)> | The contact's values for the account's custom contact fields. | [optional]
**consent** | Option<[**models::ContactConsent**](ContactConsent.md)> |  | [optional]
**source** | [**models::ContactSource**](ContactSource.md) |  | 
**source_info** | Option<**String**> | More about where the contact was added from, when recorded. | [optional]
**date_added** | Option<**String**> | When the contact was added. | [optional]
**date_updated** | Option<**String**> | When the contact was last changed. | [optional]
**status_change_date** | Option<**String**> | When the contact's status last changed. | [optional]
**activity** | Option<[**models::ContactActivity**](ContactActivity.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


