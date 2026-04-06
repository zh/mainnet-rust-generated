use crate::models;
use serde::{Deserialize, Serialize};
use crate::serde_helpers;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Token {
    #[serde(rename = "amount", skip_serializing_if = "Option::is_none", default, deserialize_with = "serde_helpers::option_f64_permissive")]
    pub amount: Option<f64>,
    #[serde(rename = "category", skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(rename = "nft", default, with = "::serde_with::rust::double_option", skip_serializing_if = "Option::is_none")]
    pub nft: Option<Option<Box<models::TokenNft>>>,
}

impl Token {
    pub fn new() -> Token {
        Token { amount: None, category: None, nft: None }
    }
}
