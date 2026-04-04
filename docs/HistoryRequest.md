# HistoryRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**wallet_id** | **String** | The walletId to get a history for.  | 
**unit** | Option<**Unit**> | Unit of account for running balance. (enum: bch, usd, sat) | [optional][default to Sat]
**from_height** | Option<**f64**> | optional, if set, history will be limited. Default 0 | [optional][default to 0]
**to_height** | Option<**f64**> | optional, if set, history will be limited. Default -1, meaning that all history items will be returned, including mempool | [optional][default to -1]
**start** | Option<**f64**> | optional, if set, the result set will be paginated with offset `start`. Default 0 | [optional][default to 0]
**count** | Option<**f64**> | optional, if set, the result set will be paginated with `count`. Default -1, meaning that all history items will be returned | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


