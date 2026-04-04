# BcmrAddMetadataRegistryAuthChainRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**network** | Option<**Network**> | network type (enum: mainnet, testnet, regtest) | [optional]
**transaction_hash** | **String** | Hex encoded transaction hash to lookup | 
**follow_to_head** | Option<**bool**> | Boolean flag to indicate that autchain building should progress to head (most recent registry version) or be stopped at this exact chain element  | [optional][default to true]
**raw_tx** | Option<[**models::ElectrumRawTransaction**](ElectrumRawTransaction.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


