# Agreement

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**valid_from** | Option<**String**> | Start of valid period (when fact became true in reality) | [optional]
**valid_to** | Option<**String**> | End of valid period (null = currently valid) | [optional]
**transaction_from** | Option<**String**> | When this version was recorded in the database | [optional]
**transaction_to** | Option<**String**> | When this version was superseded (null = current version) | [optional]
**uid** | [**uuid::Uuid**](uuid::Uuid.md) |  | 
**title** | **String** |  | 
**description** | Option<**String**> |  | [optional]
**state** | [**models::AgreementState**](AgreementState.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


