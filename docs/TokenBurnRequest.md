# TokenBurnRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**wallet_id** | **String** | The walletId to make a request to. | 
**category** | **String** | Token unique hexadecimal identifier, also the id of the token creation transaction | 
**nft** | Option<[**models::TokenNft**](TokenNft.md)> |  | [optional]
**amount** | Option<**f64**> | amount of fungible tokens to burn | [optional]
**cashaddr** | Option<**String**> | address to return token and satoshi change to, default to the sender's cashaddr | [optional]
**message** | Option<**String**> | optional message to include in OP_RETURN | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


