# ContactActivity

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**total_sent** | **i32** | How many emails were sent to the contact. | 
**total_failed** | **i32** | How many emails to the contact failed. | 
**total_opened** | **i32** | How many times the contact opened an email. | 
**total_clicked** | **i32** | How many times the contact clicked a link in an email. | 
**last_sent** | Option<**String**> | When an email was last sent to the contact. | [optional]
**last_opened** | Option<**String**> | When the contact last opened an email. | [optional]
**last_clicked** | Option<**String**> | When the contact last clicked a link in an email. | [optional]
**last_failed** | Option<**String**> | When an email to the contact last failed. | [optional]
**last_ip** | Option<**String**> | The IP address of the contact's last open or click. | [optional]
**error_code** | Option<**i32**> | The error code of the last failed email, when recorded. | [optional]
**friendly_error_message** | Option<**String**> | A readable description of the last failure, when recorded. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


