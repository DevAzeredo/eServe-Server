use crate::{certificate::CertificateGenerator, discover::Discovery};
use actix_web::{App, HttpResponse, HttpServer};
use rand::{distributions::Alphanumeric, Rng};
use reqwest::header::{HeaderValue, CONTENT_TYPE, REFERER, USER_AGENT};
use std::{
    io::{self, BufRead},
    sync::{Arc, Mutex},
};

mod certificate;
mod discover;

const DISCOVERY_URI: &str = "https://prod-s0-webapp-proxy.nubank.com.br/api/discovery";

lazy_static::lazy_static! {
    static ref REQUEST_HEADERS: reqwest::header::HeaderMap = {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(USER_AGENT, HeaderValue::from_static("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/58.0.3029.110 Safari/537.36"));
        headers.insert(REFERER, HeaderValue::from_static("https://conta.nubank.com.br"));
        headers
    };
    static ref DISC: Arc<Mutex<Discovery>> = Arc::new(Mutex::new(Discovery::new().unwrap()));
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

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    DISC.lock().unwrap().init().await;

    let mut cert = certificate::CertificateGenerator::new(
        "02072288681".to_string(),
        "@154233Andre".to_string(),
        generate_random_id(),
        "".to_string(),
    );
    println!("chave 1: {:?}", cert.key1.raw_private_key());
    println!("chave 2: {:?}", cert.key2.raw_private_key());
    println!("REQUEST CERT");
    println!("Enviado para o email:{:?}", cert.request_code_cert().await);
    println!("PÓS Codigo do encripted code: {:?}", cert.encrypted_code);
    let mut input = String::new();

    // Lê a entrada do usuário
    println!("Digite o codigo:");
    io::stdin()
        .read_line(&mut input)
        .expect("Erro ao ler a entrada");

    // Remove a quebra de linha final da entrada
    input = input.trim().to_string();
    let (cert1, cert2) = cert.exchange_certs(&input).await.unwrap();
    println!("agora é hora de salvar o ceritifcado");
    CertificateGenerator::save_cert(&cert1, "cert.p12");
    CertificateGenerator::save_cert(&cert2, "cert2.p12");

    HttpServer::new(|| {
        App::new()
            .service(login)
            .service(customer)
            .service(account)
            .service(events_page)
            .service(logout)
            .service(userinfo)
            .service(change_password)
            .service(events)
            .service(bills_summary)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
