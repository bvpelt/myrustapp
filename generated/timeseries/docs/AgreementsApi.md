# \AgreementsApi

All URIs are relative to *http://localhost:8080/api/v1*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_agreement**](AgreementsApi.md#create_agreement) | **POST** /agreements | Create a new agreement
[**get_agreement**](AgreementsApi.md#get_agreement) | **GET** /agreements/{agreementId} | Get an agreement at a given bitemporal point in time
[**get_agreement_history**](AgreementsApi.md#get_agreement_history) | **GET** /agreements/{agreementId}/history | Get the complete bitemporal history of an agreement
[**list_agreements**](AgreementsApi.md#list_agreements) | **GET** /agreements | List agreements at a given bitemporal point in time
[**terminate_agreement**](AgreementsApi.md#terminate_agreement) | **DELETE** /agreements/{agreementId} | Terminate the valid period of an agreement
[**update_agreement**](AgreementsApi.md#update_agreement) | **PUT** /agreements/{agreementId} | Update an agreement (creates a new transaction-time version)



## create_agreement

> models::Agreement create_agreement(agreement_request)
Create a new agreement

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**agreement_request** | [**AgreementRequest**](AgreementRequest.md) |  | [required] |

### Return type

[**models::Agreement**](Agreement.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_agreement

> models::Agreement get_agreement(agreement_id, valid_at, transaction_at)
Get an agreement at a given bitemporal point in time

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**agreement_id** | **uuid::Uuid** | Agreement business UUID (stable across versions) | [required] |
**valid_at** | Option<**String**> | Point-in-time for the valid time dimension (ISO 8601 date-time). Defaults to current time — returns the currently valid state.  |  |
**transaction_at** | Option<**String**> | Point-in-time for the transaction time dimension (ISO 8601 date-time). Defaults to current time — returns the state as currently recorded.  |  |

### Return type

[**models::Agreement**](Agreement.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_agreement_history

> Vec<models::Agreement> get_agreement_history(agreement_id)
Get the complete bitemporal history of an agreement

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**agreement_id** | **uuid::Uuid** | Agreement business UUID (stable across versions) | [required] |

### Return type

[**Vec<models::Agreement>**](Agreement.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_agreements

> models::AgreementPage list_agreements(valid_at, transaction_at, page, size)
List agreements at a given bitemporal point in time

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**valid_at** | Option<**String**> | Point-in-time for the valid time dimension (ISO 8601 date-time). Defaults to current time — returns the currently valid state.  |  |
**transaction_at** | Option<**String**> | Point-in-time for the transaction time dimension (ISO 8601 date-time). Defaults to current time — returns the state as currently recorded.  |  |
**page** | Option<**i32**> |  |  |[default to 0]
**size** | Option<**i32**> |  |  |[default to 20]

### Return type

[**models::AgreementPage**](AgreementPage.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## terminate_agreement

> terminate_agreement(agreement_id, valid_to)
Terminate the valid period of an agreement

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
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


## update_agreement

> models::Agreement update_agreement(agreement_id, agreement_request)
Update an agreement (creates a new transaction-time version)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**agreement_id** | **uuid::Uuid** | Agreement business UUID (stable across versions) | [required] |
**agreement_request** | [**AgreementRequest**](AgreementRequest.md) |  | [required] |

### Return type

[**models::Agreement**](Agreement.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

