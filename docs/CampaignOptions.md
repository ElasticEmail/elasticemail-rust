# CampaignOptions

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**delivery_optimization** | Option<[**models::CampaignDeliveryOptimization**](CampaignDeliveryOptimization.md)> |  | [optional]
**track_opens** | Option<**bool**> | Whether open tracking is enabled. Null uses the account default. | [optional]
**track_clicks** | Option<**bool**> | Whether click tracking is enabled. Null uses the account default. | [optional]
**schedule_for** | Option<**String**> | UTC date and time to send this campaign, when scheduled. | [optional]
**trigger_frequency** | Option<**f64**> | Minutes between recurring sends. Defaults to 0 when omitted. | [optional]
**trigger_count** | Option<**i32**> | Number of recurring sends. Defaults to 1 when omitted. | [optional]
**split_options** | Option<[**models::CampaignSplitOptions**](CampaignSplitOptions.md)> |  | [optional]
**send_at_local_time** | Option<**bool**> | Whether each recipient receives the email at its local time. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


