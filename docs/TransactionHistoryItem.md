# TransactionHistoryItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**inputs** | Option<[**Vec<models::InOutput>**](InOutput.md)> |  | [optional]
**outputs** | Option<[**Vec<models::InOutput>**](InOutput.md)> |  | [optional]
**blockheight** | Option<**f64**> | The blockheight of transaction | [optional]
**timestamp** | Option<**String**> | The timestamp of transaction, undefined if unconfirmed | [optional]
**hash** | Option<**String**> | The hash of the transaction | [optional]
**size** | Option<**f64**> | The size of the transaction | [optional]
**fee** | Option<**f64**> | Transaction fee | [optional]
**balance** | Option<**f64**> | A running balance, in units | [optional]
**value_change** | Option<**f64**> | Change of value in the transaction, in units | [optional]
**token_amount_changes** | Option<[**Vec<models::TokenAmountChange>**](TokenAmountChange.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


