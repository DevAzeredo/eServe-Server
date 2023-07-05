use actix_web::{web, Responder, HttpResponse};
use rand::{distributions::Alphanumeric, Rng};
use serde::{Deserialize, Serialize};

use crate::{cert::{certificate::Certificate, certificate_dao}, nubank::{nubank::Nubank, nubank_dao}};
#[derive(Debug, Deserialize)]
struct CertificateRequest {
    login: String,
    password: String,
}
#[derive(Debug, Serialize)]
struct CertificateResponse {
    email: String,
}
#[actix_web::post("/nucreatecertificate")]
 async fn create_certificate(request: web::Json<CertificateRequest>) -> impl Responder {
    let mut certificate = Certificate::new();
    let nu = Nubank::new(
        request.login.clone(),
        request.password.clone(),
        generate_random_id(),
    );
    let email = certificate
        .request_code_email(
            request.login.clone(),
            request.password.clone(),
            nu.device_id.clone(),
        )
        .await;
    certificate_dao::create(certificate, request.login.clone()).await;
    nubank_dao::create(nu).await;
    let response = CertificateResponse { email };
    HttpResponse::Ok().json(response)
}

fn generate_random_id() -> String {
    let rng = rand::thread_rng();
    let id: String = rng
        .sample_iter(&Alphanumeric)
        .take(12)
        .map(char::from)
        .collect();

    id
}
