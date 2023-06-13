use crate::{
    certificate::{Certificate, salvar_db},
    discover::Discovery,
};
use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use once_cell::sync::OnceCell;
use rand::{distributions::Alphanumeric, Rng};
use reqwest::header::{HeaderValue, ACCEPT, CONTENT_TYPE, USER_AGENT};
use serde::{Deserialize, Serialize};
use surrealdb::{engine::any::Any, Surreal};
mod certificate;
mod discover;

static DISC: OnceCell<Discovery> = OnceCell::new();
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

#[derive(Debug)]
struct APIError(String);

impl std::fmt::Display for APIError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for APIError {}

async fn get_json_response(
    url: &str,
    headers: reqwest::header::HeaderMap,
) -> Result<reqwest::Response, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let response = client.get(url).headers(headers).send().await?;
    Ok(response)
}

async fn post_json_response(
    url: &str,
    headers: reqwest::header::HeaderMap,
    body: &str,
) -> Result<reqwest::Response, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let response = client
        .post(url)
        .headers(headers)
        .body(body.to_string())
        .send()
        .await?;
    Ok(response)
}

#[actix_web::get("/login")]
async fn login() -> HttpResponse {
    // Authenticate logic goes here
    HttpResponse::Ok().body("Logged in successfully")
}

#[actix_web::get("/customer")]
async fn customer() -> HttpResponse {
    let url = "https://api.nubank.com.br/api/customer";
    let headers = {
        let mut headers = REQUEST_HEADERS.clone();
        headers.insert(
            "Authorization",
            HeaderValue::from_static("Bearer YOUR_ACCESS_TOKEN"),
        );
        headers
    };

    match get_json_response(url, headers).await {
        Ok(response) => {
            HttpResponse::Ok().json(response.json::<serde_json::Value>().await.unwrap())
        }
        Err(_) => HttpResponse::InternalServerError().body("Internal Server Error"),
    }
}

#[actix_web::get("/account")]
async fn account() -> HttpResponse {
    let url = "https://api.nubank.com.br/api/account";
    let headers = {
        let mut headers = REQUEST_HEADERS.clone();
        headers.insert(
            "Authorization",
            HeaderValue::from_static("Bearer YOUR_ACCESS_TOKEN"),
        );
        headers
    };

    match get_json_response(url, headers).await {
        Ok(response) => {
            HttpResponse::Ok().json(response.json::<serde_json::Value>().await.unwrap())
        }
        Err(_) => HttpResponse::InternalServerError().body("Internal Server Error"),
    }
}

#[actix_web::get("/events_page")]
async fn events_page() -> HttpResponse {
    let url = "https://api.nubank.com.br/api/events_page";
    let headers = {
        let mut headers = REQUEST_HEADERS.clone();
        headers.insert(
            "Authorization",
            HeaderValue::from_static("Bearer YOUR_ACCESS_TOKEN"),
        );
        headers
    };

    match get_json_response(url, headers).await {
        Ok(response) => {
            HttpResponse::Ok().json(response.json::<serde_json::Value>().await.unwrap())
        }
        Err(_) => HttpResponse::InternalServerError().body("Internal Server Error"),
    }
}

#[actix_web::get("/logout")]
async fn logout() -> HttpResponse {
    let url = "https://api.nubank.com.br/api/logout";
    let headers = {
        let mut headers = REQUEST_HEADERS.clone();
        headers.insert(
            "Authorization",
            HeaderValue::from_static("Bearer YOUR_ACCESS_TOKEN"),
        );
        headers
    };

    match post_json_response(url, headers, "").await {
        Ok(response) => {
            HttpResponse::Ok().json(response.json::<serde_json::Value>().await.unwrap())
        }
        Err(_) => HttpResponse::InternalServerError().body("Internal Server Error"),
    }
}

#[actix_web::get("/userinfo")]
async fn userinfo() -> HttpResponse {
    let url = "https://api.nubank.com.br/api/userinfo";
    let headers = {
        let mut headers = REQUEST_HEADERS.clone();
        headers.insert(
            "Authorization",
            HeaderValue::from_static("Bearer YOUR_ACCESS_TOKEN"),
        );
        headers
    };

    match get_json_response(url, headers).await {
        Ok(response) => {
            HttpResponse::Ok().json(response.json::<serde_json::Value>().await.unwrap())
        }
        Err(_) => HttpResponse::InternalServerError().body("Internal Server Error"),
    }
}

#[actix_web::get("/change_password")]
async fn change_password() -> HttpResponse {
    let url = "https://api.nubank.com.br/api/change_password";
    let headers = {
        let mut headers = REQUEST_HEADERS.clone();
        headers.insert(
            "Authorization",
            HeaderValue::from_static("Bearer YOUR_ACCESS_TOKEN"),
        );
        headers
    };

    let body = serde_json::json!({
        "password": "NEW_PASSWORD"
    });

    match post_json_response(url, headers, &body.to_string()).await {
        Ok(response) => {
            HttpResponse::Ok().json(response.json::<serde_json::Value>().await.unwrap())
        }
        Err(_) => HttpResponse::InternalServerError().body("Internal Server Error"),
    }
}

#[actix_web::get("/events")]
async fn events() -> HttpResponse {
    let url = "https://api.nubank.com.br/api/events";
    let headers = {
        let mut headers = REQUEST_HEADERS.clone();
        headers.insert(
            "Authorization",
            HeaderValue::from_static("Bearer YOUR_ACCESS_TOKEN"),
        );
        headers
    };

    match get_json_response(url, headers).await {
        Ok(response) => {
            HttpResponse::Ok().json(response.json::<serde_json::Value>().await.unwrap())
        }
        Err(_) => HttpResponse::InternalServerError().body("Internal Server Error"),
    }
}

#[actix_web::get("/bills_summary")]
async fn bills_summary() -> HttpResponse {
    let url = "https://api.nubank.com.br/api/bills_summary";
    let headers = {
        let mut headers = REQUEST_HEADERS.clone();
        headers.insert(
            "Authorization",
            HeaderValue::from_static("Bearer YOUR_ACCESS_TOKEN"),
        );
        headers
    };

    match get_json_response(url, headers).await {
        Ok(response) => {
            HttpResponse::Ok().json(response.json::<serde_json::Value>().await.unwrap())
        }
        Err(_) => HttpResponse::InternalServerError().body("Internal Server Error"),
    }
}

fn generate_random_id() -> String {
    let mut rng = rand::thread_rng();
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
    let mut cert = certificate::Certificate::new(
        request.login.clone(),
        request.password.clone(),
        generate_random_id(),
        "".to_string(),
    );
    let email = cert.request_code_cert().await;
    certificate::salvar_db(cert).await;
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

    // Lógica para salvar o certificado com o código fornecido
    // carregar cert by surrealdb
    let mut cert = certificate::get_certificate_by_login_db(request.login.clone()).await;
    let (cert1, cert2) = cert.exchange_certs(&code).await.unwrap();
    Certificate::save_cert(&cert1, "cert.p12");
    Certificate::save_cert(&cert2, "cert2.p12");
    HttpResponse::Ok().body("Certificado salvo com sucesso")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let mut disc = Discovery::new();
    disc.init().await;
    DISC.set(disc).unwrap();
    DB.connect("file://db.db").await.unwrap();
    DB.use_ns("namespace").use_db("database").await.unwrap();

    HttpServer::new(|| {
        App::new()
            .service(create_certificate)
            .service(save_certificate)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
