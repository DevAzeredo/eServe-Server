use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct NubankPaymentRequest {
    pub id: String,
    pub amount: f32,
    pub message: Option<String>,
    pub url: String,
    #[serde(rename = "transactionId")]
    pub transaction_id: String,
    #[serde(rename = "pixAlias")]
    pub pix_alias: String,
    pub brcode: String,
}
