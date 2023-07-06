mod cert {
    pub mod certificate;
    pub mod certificate_dao;
}
mod endpoints {
    pub mod nucreatecertificate;
    pub mod nupayment;
    pub mod nusavecertificate;
}
mod nubank {
    pub mod nubank;
    pub mod nubank_dao;
}
mod payment {
    pub mod payment;
    pub mod payment_dao;
}

use env_logger;
use crate::discover::Discovery;
use actix_web::{App, HttpServer, web};
use endpoints::{
    nucreatecertificate::create_certificate, nupayment::nubank_payment_request,
    nusavecertificate::save_certificate,
};
use once_cell::sync::OnceCell;
use reqwest::header::{HeaderValue, ACCEPT, CONTENT_TYPE, USER_AGENT};
use std::sync::Mutex;
use surrealdb::{engine::any::Any, Surreal};
mod discover;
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

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let disc = web::Data::new(Discovery::new().init().await);
    DB.connect("file://db.db").await.unwrap();
    DB.use_ns("namespace").use_db("database").await.unwrap();
    env_logger::init();
    HttpServer::new(move || {
        App::new()
        .app_data(disc.clone())
            .service(create_certificate)
            .service(save_certificate)
            .service(nubank_payment_request)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
