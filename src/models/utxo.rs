use crate::models;
use serde::{Deserialize, Serialize};
use crate::serde_helpers;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Utxo {
    #[serde(rename = "vout", deserialize_with = "serde_helpers::f64_permissive")]
    pub vout: f64,
    #[serde(rename = "txid")]
    pub txid: String,
    #[serde(rename = "satoshis", deserialize_with = "serde_helpers::f64_permissive")]
    pub satoshis: f64,
    #[serde(rename = "token", default, with = "::serde_with::rust::double_option", skip_serializing_if = "Option::is_none")]
    pub token: Option<Option<Box<models::Token>>>,
}

impl Utxo {
    pub fn new(vout: f64, txid: String, satoshis: f64) -> Utxo {
        Utxo { vout, txid, satoshis, token: None }
    }
}
