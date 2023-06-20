use crate::{payment::NubankPaymentRequest, DB};

pub async fn nubank_create(payment: NubankPaymentRequest, login:String) {
    let _created: NubankPaymentRequest = DB
        .create(("nubankpaymentrequest", login.clone()))
        .content(payment)
        .await
        .unwrap();
}