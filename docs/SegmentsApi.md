# \SegmentsApi

All URIs are relative to *https://api.elasticemail.com/v5*

Method | HTTP request | Description
------------- | ------------- | -------------
[**segments_by_segmentname_delete**](SegmentsApi.md#segments_by_segmentname_delete) | **DELETE** /segments/{segmentName} | Delete Segment
[**segments_by_segmentname_get**](SegmentsApi.md#segments_by_segmentname_get) | **GET** /segments/{segmentName} | Get Segment
[**segments_by_segmentname_patch**](SegmentsApi.md#segments_by_segmentname_patch) | **PATCH** /segments/{segmentName} | Update Segment
[**segments_get**](SegmentsApi.md#segments_get) | **GET** /segments | List Segments
[**segments_post**](SegmentsApi.md#segments_post) | **POST** /segments | Add Segment



## segments_by_segmentname_delete

> models::Api5Envelope segments_by_segmentname_delete(segment_name, x_elastic_email_impersonate_as)
Delete Segment

Permanently deletes a segment. Its contacts are not changed. The built-in segment 'All Contacts' cannot be deleted. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**segment_name** | **String** | Exact segment name. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::Api5Envelope**](Api5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## segments_by_segmentname_get

> models::SegmentDetailsApi5Envelope segments_by_segmentname_get(segment_name, x_elastic_email_impersonate_as)
Get Segment

Returns one segment. The name 'All Contacts' returns the built-in segment of every contact, which every account has. An account without marketing features has no other segments. Required Access Level: ViewContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**segment_name** | **String** | Exact segment name. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::SegmentDetailsApi5Envelope**](SegmentDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## segments_by_segmentname_patch

> models::SegmentDetailsApi5Envelope segments_by_segmentname_patch(segment_name, segment_changes, x_elastic_email_impersonate_as)
Update Segment

Renames a segment or changes its rule. Only the fields in the body change: a field left out, or sent as null, keeps its current value. A new rule needs at least one complete condition, as when the segment is created. Campaigns that use the segment follow a rename. The built-in segment 'All Contacts' cannot be changed. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**segment_name** | **String** | Exact current segment name. | [required] |
**segment_changes** | [**SegmentChanges**](SegmentChanges.md) | Values to change. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::SegmentDetailsApi5Envelope**](SegmentDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## segments_get

> models::SegmentDetailsListApi5Envelope segments_get(limit, offset, x_elastic_email_impersonate_as)
List Segments

Returns the account's segments, oldest first. The built-in segment 'All Contacts' is not listed; read it by name. An account without marketing features has no segments. Required Access Level: ViewContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**limit** | Option<**i32**> | How many segments to return. |  |[default to 50]
**offset** | Option<**i32**> | How many segments to skip. |  |[default to 0]
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::SegmentDetailsListApi5Envelope**](SegmentDetailsListApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## segments_post

> models::SegmentDetailsApi5Envelope segments_post(segment_to_add, x_elastic_email_impersonate_as)
Add Segment

Creates a segment from a rule with at least one complete condition. A rule with none, such as All, would select every contact and is refused: campaigns reach every contact through the built-in segment 'All Contacts'. Required Access Level: ModifyContacts

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**segment_to_add** | [**SegmentToAdd**](SegmentToAdd.md) | The segment to create. | [required] |
**x_elastic_email_impersonate_as** | Option<**String**> | Email of a sub-account of the API key's account. The call then acts on that sub-account, as if made with its own key: for example, an email is sent from the sub-account. Leave it out to act on the key's own account. |  |

### Return type

[**models::SegmentDetailsApi5Envelope**](SegmentDetailsApi5Envelope.md)

### Authorization

[apikey](../README.md#apikey)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

