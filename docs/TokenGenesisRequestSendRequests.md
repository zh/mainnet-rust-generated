# TokenGenesisRequestSendRequests

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cashaddr** | **String** | Cashaddress to send tokens to | 
**value** | **f64** | Satoshi value to send alongside with tokens | [default to 1000]
**amount** | Option<**f64**> | Fungible token amount to send | [optional]
**category** | **String** | Token unique hexadecimal identifier, also the id of the token creation transaction | 
**nft** | Option<[**models::TokenNft**](TokenNft.md)> |  | [optional]
**data_string** | **String** |  | 
**data_buffer** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


