use crate::{discover::Discovery, nubank::nubank_dao};
use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct NuPaymentRequest {
    login: String,
    amount: f32,
}
#[actix_web::post("/payment/request")]
async fn nubank_payment_request(
    request: web::Json<NuPaymentRequest>,
    disc: web::Data<Discovery>,
) -> impl Responder {
    let mut nu = nubank_dao::get_by_login(request.login.clone()).await;
    match nu
        .authenticate_with_certificate(disc.proxy_list_app_url.token.clone())
        .await
    {
        Ok(res) => res,
        Err(_error) => return HttpResponse::InternalServerError().finish(),
    };
    let res = match nu
        .create_pix_qr_code(request.amount, disc.ghost_flame_url.clone())
        .await
    {
        Ok(payment) => payment,
        Err(_error) => return HttpResponse::InternalServerError().finish(),
    };
    HttpResponse::Ok().json(res)
}
