# GetXpubKeyInfoResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | Option<**String**> |  | [optional]
**depth** | Option<**f64**> |  | [optional]
**parent_fingerprint** | Option<**String**> | the first four bytes of the public key as hex | [optional]
**data** | Option<**String**> | the public key as hex | [optional]
**chain** | Option<**serde_json::Value**> | The chain code, 32 bytes of entrophy extended for the public key | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


