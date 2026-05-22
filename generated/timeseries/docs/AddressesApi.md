# \AddressesApi

All URIs are relative to *http://localhost:8080/api/v1*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_address**](AddressesApi.md#create_address) | **POST** /addresses | Create a new address
[**get_address**](AddressesApi.md#get_address) | **GET** /addresses/{addressId} | Get an address at a given bitemporal point in time
[**get_address_history**](AddressesApi.md#get_address_history) | **GET** /addresses/{addressId}/history | Get the complete bitemporal history of an address
[**list_addresses**](AddressesApi.md#list_addresses) | **GET** /addresses | List addresses at a given bitemporal point in time
[**terminate_address**](AddressesApi.md#terminate_address) | **DELETE** /addresses/{addressId} | Terminate the valid period of an address
[**update_address**](AddressesApi.md#update_address) | **PUT** /addresses/{addressId} | Update an address (creates a new transaction-time version)



## create_address

> models::Address create_address(address_request)
Create a new address

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**address_request** | [**AddressRequest**](AddressRequest.md) |  | [required] |

### Return type

[**models::Address**](Address.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_address

> models::Address get_address(address_id, valid_at, transaction_at)
Get an address at a given bitemporal point in time

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**address_id** | **uuid::Uuid** | Address business UUID (stable across versions) | [required] |
**valid_at** | Option<**String**> | Point-in-time for the valid time dimension (ISO 8601 date-time). Defaults to current time — returns the currently valid state.  |  |
**transaction_at** | Option<**String**> | Point-in-time for the transaction time dimension (ISO 8601 date-time). Defaults to current time — returns the state as currently recorded.  |  |

### Return type

[**models::Address**](Address.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_address_history

> Vec<models::Address> get_address_history(address_id)
Get the complete bitemporal history of an address

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**address_id** | **uuid::Uuid** | Address business UUID (stable across versions) | [required] |

### Return type

[**Vec<models::Address>**](Address.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_addresses

> models::AddressPage list_addresses(valid_at, transaction_at, page, size)
List addresses at a given bitemporal point in time

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**valid_at** | Option<**String**> | Point-in-time for the valid time dimension (ISO 8601 date-time). Defaults to current time — returns the currently valid state.  |  |
**transaction_at** | Option<**String**> | Point-in-time for the transaction time dimension (ISO 8601 date-time). Defaults to current time — returns the state as currently recorded.  |  |
**page** | Option<**i32**> |  |  |[default to 0]
**size** | Option<**i32**> |  |  |[default to 20]

### Return type

[**models::AddressPage**](AddressPage.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## terminate_address

> terminate_address(address_id, valid_to)
Terminate the valid period of an address

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**address_id** | **uuid::Uuid** | Address business UUID (stable across versions) | [required] |
**valid_to** | Option<**String**> |  |  |

### Return type

 (empty response body)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_address

> models::Address update_address(address_id, address_request)
Update an address (creates a new transaction-time version)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**address_id** | **uuid::Uuid** | Address business UUID (stable across versions) | [required] |
**address_request** | [**AddressRequest**](AddressRequest.md) |  | [required] |

### Return type

[**models::Address**](Address.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

