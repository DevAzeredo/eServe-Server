mod cert {
    pub mod certificate;
}
use std::sync::Mutex;

use crate::cert::certificate::Certificate;
use crate::discover::Discovery;
use crate::nubank::Nubank;
use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use once_cell::sync::OnceCell;
use rand::{distributions::Alphanumeric, Rng};
use reqwest::header::{HeaderValue, ACCEPT, CONTENT_TYPE, USER_AGENT};
use serde::{Deserialize, Serialize};
use surrealdb::{engine::any::Any, Surreal};
mod discover;
mod nubank;
mod nubank_dao;
mod payload;
mod queries;

static DISC: OnceCell<Mutex<Discovery>> = OnceCell::new();

lazy_static::lazy_static! {
    static ref REQUEST_HEADERS:reqwest::header::HeaderMap = create_headers();
}
static DB: Surreal<Any> = Surreal::init();

fn create_headers() -> reqwest::header::HeaderMap {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
    headers.insert(USER_AGENT, HeaderValue::from_static("oGarcom"));
    headers.insert("X-Correlation-Id", HeaderValue::from_static("and-7-0-0"));
    headers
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

#[derive(Debug, Deserialize)]
struct CertificateRequest {
    login: String,
    password: String,
}
#[derive(Debug, Serialize)]
struct CertificateResponse {
    email: String,
}
#[actix_web::post("/create_certificate")]
async fn create_certificate(request: web::Json<CertificateRequest>) -> impl Responder {
    let mut nu = Nubank::new(
        request.login.clone(),
        request.password.clone(),
        generate_random_id(),
        Certificate::new(),
    );
    let email = nu
        .certificate
        .request_code_email(nu.login.clone(), nu.password.clone(), nu.device_id.clone())
        .await;
    nubank_dao::create(nu).await;
    let response = CertificateResponse { email };
    HttpResponse::Ok().json(response)
}

#[derive(Debug, Deserialize)]
struct CodeCertificateRequest {
    login: String,
    code: String,
}
#[actix_web::post("/save_certificate")]
async fn save_certificate(request: web::Json<CodeCertificateRequest>) -> impl Responder {
    let code = request.code.clone();
    let mut nu = nubank_dao::get_by_login(request.login.clone()).await;
    nu.certificate
        .exchange_certs(
            &code,
            nu.login.clone(),
            nu.password.clone(),
            nu.device_id.clone(),
        )
        .await;
    nubank_dao::update(nu).await;
    HttpResponse::Ok().body(r#"{"status":"OK"}"#)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let mut disc = Discovery::new();
    disc.init().await;
    DISC.set(disc.into()).unwrap();
    DB.connect("file://db.db").await.unwrap();
    DB.use_ns("namespace").use_db("database").await.unwrap();
    let mut nu = nubank_dao::get_by_login("02072288681".to_string()).await;
    nu.authenticate_with_certificate().await;
    nu.get_pix_keys().await;

    HttpServer::new(|| {
        App::new()
            .service(create_certificate)
            .service(save_certificate)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
