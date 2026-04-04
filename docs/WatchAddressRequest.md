# WatchAddressRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cashaddr** | **String** | Cash address to watch  | 
**url** | **String** | Url to be called when configured action is triggered | 
**r#type** | **Type** | Type of watch operation (enum: transaction:in, transaction:out, transaction:in,out, balance) | [default to TransactionColonInCommaOut]
**recurrence** | Option<**Recurrence**> | Action recurrence. Indicates if webhook should be triggered recurrently until expire or only once (enum: once, recurrent) | [optional][default to Once]
**duration_sec** | Option<**f64**> | Duration of the webhook lifetime in seconds before it will expire. | [optional][default to 86400]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


