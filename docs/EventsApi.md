# \EventsApi

All URIs are relative to *https://api.elasticemail.com/v5*

Method | HTTP request | Description
------------- | ------------- | -------------
[**events_by_transactionid_get**](EventsApi.md#events_by_transactionid_get) | **GET** /events/{transactionId} | List Transaction Events
[**events_channels_by_name_export_post**](EventsApi.md#events_channels_by_name_export_post) | **POST** /events/channels/{name}/export | Export Channel Events
[**events_channels_by_name_get**](EventsApi.md#events_channels_by_name_get) | **GET** /events/channels/{name} | List Channel Events
[**events_channels_export_by_id_status_get**](EventsApi.md#events_channels_export_by_id_status_get) | **GET** /events/channels/export/{id}/status | Get Channel Event Export Status
[**events_export_by_id_status_get**](EventsApi.md#events_export_by_id_status_get) | **GET** /events/export/{id}/status | Get Event Export Status
[**events_export_post**](EventsApi.md#events_export_post) | **POST** /events/export | Export Events
[**events_get**](EventsApi.md#events_get) | **GET** /events | List Events
[**events_messages_by_msgid_get**](EventsApi.md#events_messages_by_msgid_get) | **GET** /events/messages/{msgid} | Load Message Event History



## events_by_transactionid_get

> models::EventDetailsListApi5Envelope events_by_transactionid_get(transaction_id, from, to, order_by, limit, offset, x_elastic_email_impersonate_as)
List Transaction Events

Returns a page of delivery and engagement events for one transaction. Follow the page.next operation when page.has_more is true. Required Access Level: ViewReports

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**transaction_id** | **String** | Transaction identifier returned when the email was sent. | [required] |
**from** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to start the range. |  |
**to** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to end the range. |  |
**order_by** | Option<**String**> | Ordering for event timestamps. |  |[default to DateDescending]
**limit** | Option<**i32**> | How many events to return. |  |[default to 50]
**offset** | Option<**i32**> | How many matching events to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EventDetailsListApi5Envelope**](EventDetailsListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## events_channels_by_name_export_post

> models::EventExportApi5Envelope events_channels_by_name_export_post(name, event_types, from, to, file_format, compression_format, file_name, x_elastic_email_impersonate_as)
Export Channel Events

Starts an asynchronous export of delivery and engagement events for one channel. Poll the returned status operation until the export is Ready. Required Access Level: Export

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name of the channel whose events are exported. | [required] |
**event_types** | Option<[**Vec<models::EventType>**](Models__EventType.md)> | Event types to include. Omit to include every public event type. |  |
**from** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to start the range. |  |
**to** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to end the range. |  |
**file_format** | Option<**String**> | Format of the generated export file. |  |[default to Csv]
**compression_format** | Option<**String**> | Compression applied to the generated export file. |  |[default to None]
**file_name** | Option<**String**> | Optional name for the generated export file. |  |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EventExportApi5Envelope**](EventExportApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## events_channels_by_name_get

> models::EventDetailsListApi5Envelope events_channels_by_name_get(name, event_types, from, to, order_by, limit, offset, x_elastic_email_impersonate_as)
List Channel Events

Returns a page of delivery and engagement events for one channel. Follow the page.next operation when page.has_more is true. Required Access Level: ViewReports

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Name of the channel whose events are returned. | [required] |
**event_types** | Option<[**Vec<models::EventType>**](Models__EventType.md)> | Event types to include. Omit to include every public event type. |  |
**from** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to start the range. |  |
**to** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to end the range. |  |
**order_by** | Option<**String**> | Ordering for event timestamps. |  |[default to DateDescending]
**limit** | Option<**i32**> | How many events to return. |  |[default to 50]
**offset** | Option<**i32**> | How many matching events to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EventDetailsListApi5Envelope**](EventDetailsListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## events_channels_export_by_id_status_get

> models::EventExportStatusApi5Envelope events_channels_export_by_id_status_get(id, x_elastic_email_impersonate_as)
Get Channel Event Export Status

Returns the current status of a channel event export. Required Access Level: Export

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **uuid::Uuid** | Export identifier returned when the export was started. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EventExportStatusApi5Envelope**](EventExportStatusApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## events_export_by_id_status_get

> models::EventExportStatusApi5Envelope events_export_by_id_status_get(id, x_elastic_email_impersonate_as)
Get Event Export Status

Returns the current status of an account event export. Required Access Level: Export

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**id** | **uuid::Uuid** | Export identifier returned when the export was started. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EventExportStatusApi5Envelope**](EventExportStatusApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## events_export_post

> models::EventExportApi5Envelope events_export_post(event_types, from, to, file_format, compression_format, file_name, x_elastic_email_impersonate_as)
Export Events

Starts an asynchronous export of account delivery and engagement events. Poll the returned status operation until the export is Ready. Required Access Level: Export

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_types** | Option<[**Vec<models::EventType>**](Models__EventType.md)> | Event types to include. Omit to include every public event type. |  |
**from** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to start the range. |  |
**to** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to end the range. |  |
**file_format** | Option<**String**> | Format of the generated export file. |  |[default to Csv]
**compression_format** | Option<**String**> | Compression applied to the generated export file. |  |[default to None]
**file_name** | Option<**String**> | Optional name for the generated export file. |  |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EventExportApi5Envelope**](EventExportApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## events_get

> models::EventDetailsListApi5Envelope events_get(event_types, from, to, order_by, limit, offset, x_elastic_email_impersonate_as)
List Events

Returns a page of delivery and engagement events for the account. Follow the page.next operation when page.has_more is true. Required Access Level: ViewReports

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**event_types** | Option<[**Vec<models::EventType>**](Models__EventType.md)> | Event types to include. Omit to include every public event type. |  |
**from** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to start the range. |  |
**to** | Option<**String**> | Inclusive RFC 3339 UTC timestamp ending in Z at which to end the range. |  |
**order_by** | Option<**String**> | Ordering for event timestamps. |  |[default to DateDescending]
**limit** | Option<**i32**> | How many events to return. |  |[default to 50]
**offset** | Option<**i32**> | How many matching events to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::EventDetailsListApi5Envelope**](EventDetailsListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## events_messages_by_msgid_get

> models::MessageEventHistoryApi5Envelope events_messages_by_msgid_get(msgid, x_elastic_email_impersonate_as)
Load Message Event History

Returns the complete retained event history for one message ID. When the retained partition exists but no event has arrived yet, the response is Pending and its poll tells the caller how to wait. A false EventHorizon.HistoryComplete means delivery is still pending or the message's log partition has expired; inspect EventHorizon.Detail to distinguish them. Required Access Level: ViewReports

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**msgid** | **String** | Message identifier returned when the email was sent. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::MessageEventHistoryApi5Envelope**](MessageEventHistoryApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

