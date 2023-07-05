use actix_web::{HttpResponse, web, Responder};
use serde::Deserialize;

use crate::nubank::nubank_dao;

#[derive(Debug, Deserialize)]
struct NuPaymentRequest {
    login: String,
    amount: f32,
}
#[actix_web::post("/nupaymentrequest")]
async fn nubank_payment_request(request: web::Json<NuPaymentRequest>) -> impl Responder {
    let mut nu = nubank_dao::get_by_login(request.login.clone()).await;
    nu.authenticate_with_certificate().await;
    let res = nu.create_pix_qr_code(request.amount).await;
    HttpResponse::Ok().json(res)
}
