use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;

use crate::{cert::certificate_dao, nubank::nubank_dao};

#[derive(Debug, Deserialize)]
struct CodeCertificateRequest {
    login: String,
    code: String,
}
#[actix_web::post("/nusavecertificate")]
async fn save_certificate(request: web::Json<CodeCertificateRequest>) -> impl Responder {
    let mut certificate = certificate_dao::get_by_login(request.login.clone()).await;
    let nu = nubank_dao::get_by_login(request.login.clone()).await;
    let code = request.code.clone();

    certificate
        .exchange_certs(
            &code,
            nu.login.clone(),
            nu.password.clone(),
            nu.device_id.clone(),
        )
        .await;
    certificate_dao::update(certificate, nu.login.clone()).await;
    nubank_dao::update(nu).await;
    HttpResponse::Ok()
}