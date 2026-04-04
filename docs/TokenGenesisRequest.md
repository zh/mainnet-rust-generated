# TokenGenesisRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**wallet_id** | **String** | The walletId to make a request to. | 
**amount** | Option<**f64**> | amount of *fungible* tokens to create | [optional]
**nft** | Option<[**models::TokenNft**](TokenNft.md)> |  | [optional]
**cashaddr** | Option<**String**> | Cashaddress to send tokens to | [optional]
**value** | Option<**f64**> | Satoshi value to send alongside with tokens | [optional][default to 1000]
**send_requests** | Option<[**models::TokenGenesisRequestSendRequests**](TokenGenesisRequestSendRequests.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


