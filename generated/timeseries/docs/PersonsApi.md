# \PersonsApi

All URIs are relative to *http://localhost:8080/api/v1*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_person**](PersonsApi.md#create_person) | **POST** /persons | Create a new person
[**get_person**](PersonsApi.md#get_person) | **GET** /persons/{personId} | Get a person at a given bitemporal point in time
[**get_person_history**](PersonsApi.md#get_person_history) | **GET** /persons/{personId}/history | Get the complete bitemporal history of a person
[**list_persons**](PersonsApi.md#list_persons) | **GET** /persons | List persons at a given bitemporal point in time
[**terminate_person**](PersonsApi.md#terminate_person) | **DELETE** /persons/{personId} | Terminate the valid period of a person
[**update_person**](PersonsApi.md#update_person) | **PUT** /persons/{personId} | Update a person (creates a new transaction-time version)



## create_person

> models::Person create_person(person_request)
Create a new person

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_request** | [**PersonRequest**](PersonRequest.md) |  | [required] |

### Return type

[**models::Person**](Person.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_person

> models::Person get_person(person_id, valid_at, transaction_at)
Get a person at a given bitemporal point in time

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |
**valid_at** | Option<**String**> | Point-in-time for the valid time dimension (ISO 8601 date-time). Defaults to current time — returns the currently valid state.  |  |
**transaction_at** | Option<**String**> | Point-in-time for the transaction time dimension (ISO 8601 date-time). Defaults to current time — returns the state as currently recorded.  |  |

### Return type

[**models::Person**](Person.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_person_history

> Vec<models::Person> get_person_history(person_id)
Get the complete bitemporal history of a person

Returns all versions across both valid time and transaction time.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |

### Return type

[**Vec<models::Person>**](Person.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_persons

> models::PersonPage list_persons(valid_at, transaction_at, page, size)
List persons at a given bitemporal point in time

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**valid_at** | Option<**String**> | Point-in-time for the valid time dimension (ISO 8601 date-time). Defaults to current time — returns the currently valid state.  |  |
**transaction_at** | Option<**String**> | Point-in-time for the transaction time dimension (ISO 8601 date-time). Defaults to current time — returns the state as currently recorded.  |  |
**page** | Option<**i32**> |  |  |[default to 0]
**size** | Option<**i32**> |  |  |[default to 20]

### Return type

[**models::PersonPage**](PersonPage.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## terminate_person

> terminate_person(person_id, valid_to)
Terminate the valid period of a person

Ends the person's valid period. The record is preserved in transaction time for auditing.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |
**valid_to** | Option<**String**> | End of valid period (defaults to now) |  |

### Return type

 (empty response body)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_person

> models::Person update_person(person_id, person_request)
Update a person (creates a new transaction-time version)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |
**person_request** | [**PersonRequest**](PersonRequest.md) |  | [required] |

### Return type

[**models::Person**](Person.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

