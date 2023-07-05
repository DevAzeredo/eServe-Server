use serde::{Serialize, Deserialize};

use crate::{ DB};

use super::payment::NubankPaymentRequest;
#[derive(Debug, Serialize, Deserialize)]
struct NubankPaymentRequestDB {
    login: String,
    payment: NubankPaymentRequest,
}

pub async fn nubank_create(payment: NubankPaymentRequest, login: String) {
    let paymentdb = NubankPaymentRequestDB { login, payment };
    let _created: NubankPaymentRequestDB = DB
        .create("nubankpaymentrequest")
        .content(paymentdb)
        .await
        .unwrap();

}
