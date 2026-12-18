# EmailOptions

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**delay_minutes** | Option<**i32**> | How many minutes to hold the email before sending it, at most 50400 (35 days). Leave it out to send now. | [optional]
**pool_name** | Option<**String**> | Name of the account's IP pool to send through. | [optional]
**channel_name** | Option<**String**> | Name of the channel the send is reported under. | [optional]
**encoding** | Option<[**models::EmailEncoding**](EmailEncoding.md)> |  | [optional]
**track_opens** | Option<**bool**> | Whether opens are tracked. Leave it out for the account's setting; only some accounts may turn it off. | [optional]
**track_clicks** | Option<**bool**> | Whether clicks are tracked. Leave it out for the account's setting; only some accounts may turn it off. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


