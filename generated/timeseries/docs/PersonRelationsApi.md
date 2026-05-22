# \PersonRelationsApi

All URIs are relative to *http://localhost:8080/api/v1*

Method | HTTP request | Description
------------- | ------------- | -------------
[**add_person_address**](PersonRelationsApi.md#add_person_address) | **POST** /persons/{personId}/addresses | Link an address to a person
[**add_person_agreement**](PersonRelationsApi.md#add_person_agreement) | **POST** /persons/{personId}/agreements | Link an agreement to a person
[**get_person_addresses**](PersonRelationsApi.md#get_person_addresses) | **GET** /persons/{personId}/addresses | Get addresses linked to a person at a given bitemporal point
[**get_person_agreements**](PersonRelationsApi.md#get_person_agreements) | **GET** /persons/{personId}/agreements | Get agreements linked to a person at a given bitemporal point
[**remove_person_address**](PersonRelationsApi.md#remove_person_address) | **DELETE** /persons/{personId}/addresses/{addressId} | Terminate a person-address relation
[**remove_person_agreement**](PersonRelationsApi.md#remove_person_agreement) | **DELETE** /persons/{personId}/agreements/{agreementId} | Terminate a person-agreement relation



## add_person_address

> models::PersonAddress add_person_address(person_id, person_address_request)
Link an address to a person

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |
**person_address_request** | [**PersonAddressRequest**](PersonAddressRequest.md) |  | [required] |

### Return type

[**models::PersonAddress**](PersonAddress.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## add_person_agreement

> models::PersonAgreement add_person_agreement(person_id, person_agreement_request)
Link an agreement to a person

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |
**person_agreement_request** | [**PersonAgreementRequest**](PersonAgreementRequest.md) |  | [required] |

### Return type

[**models::PersonAgreement**](PersonAgreement.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_person_addresses

> Vec<models::PersonAddress> get_person_addresses(person_id, valid_at, transaction_at)
Get addresses linked to a person at a given bitemporal point

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |
**valid_at** | Option<**String**> | Point-in-time for the valid time dimension (ISO 8601 date-time). Defaults to current time — returns the currently valid state.  |  |
**transaction_at** | Option<**String**> | Point-in-time for the transaction time dimension (ISO 8601 date-time). Defaults to current time — returns the state as currently recorded.  |  |

### Return type

[**Vec<models::PersonAddress>**](PersonAddress.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_person_agreements

> Vec<models::PersonAgreement> get_person_agreements(person_id, valid_at, transaction_at)
Get agreements linked to a person at a given bitemporal point

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |
**valid_at** | Option<**String**> | Point-in-time for the valid time dimension (ISO 8601 date-time). Defaults to current time — returns the currently valid state.  |  |
**transaction_at** | Option<**String**> | Point-in-time for the transaction time dimension (ISO 8601 date-time). Defaults to current time — returns the state as currently recorded.  |  |

### Return type

[**Vec<models::PersonAgreement>**](PersonAgreement.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_person_address

> remove_person_address(person_id, address_id, valid_to)
Terminate a person-address relation

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |
**address_id** | **uuid::Uuid** | Address business UUID (stable across versions) | [required] |
**valid_to** | Option<**String**> | End of valid period (defaults to now) |  |

### Return type

 (empty response body)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_person_agreement

> remove_person_agreement(person_id, agreement_id, valid_to)
Terminate a person-agreement relation

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**person_id** | **uuid::Uuid** | Person business UUID (stable across versions) | [required] |
**agreement_id** | **uuid::Uuid** | Agreement business UUID (stable across versions) | [required] |
**valid_to** | Option<**String**> |  |  |

### Return type

 (empty response body)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

