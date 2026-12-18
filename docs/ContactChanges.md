# ContactChanges

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**first_name** | Option<**String**> | The contact's new first name; an empty value clears it. Leave out to keep it. | [optional]
**last_name** | Option<**String**> | The contact's new last name; an empty value clears it. Leave out to keep it. | [optional]
**custom_fields** | Option<[**Vec<models::ContactCustomField>**](ContactCustomField.md)> | New values for some of the account's custom contact fields; an empty value clears one. Fields left out keep their values, and fields the account does not have are ignored. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


