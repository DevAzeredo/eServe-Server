use std::collections::HashMap;
use data_encoding::BASE64URL;
use openssl::error::ErrorStack as OpenSSLStackError;
use openssl::pkcs12::Pkcs12;
use openssl::pkey::{PKey, Private};
use openssl::rsa::Rsa;
use openssl::x509::X509;
use reqwest::{Client, StatusCode};

use crate::DISC;
use crate::discover::Discovery;
#[derive(Debug)]
pub(crate) struct CertificateGenerator {
    login: String,
    password: String,
    device_id: String,
    encrypted_code: Option<String>,
    key1: PKey<Private>,
    key2: PKey<Private>,
    url: String,
}

impl CertificateGenerator {
   pub fn new(login: String, password: String, device_id: String, encrypted_code: Option<String>) -> Self {
        let key1 = Self::generate_key();
        let key2 = Self::generate_key();
        let url =&DISC.lock().unwrap().proxy_list_app_url.gen_certificate;

        CertificateGenerator {
            login,
            password,
            device_id,
            encrypted_code,
            key1,
            key2,
            url: url.to_string(),
        }
    }

    pub async fn request_code(&mut self) -> String {
        let client = Client::new();
        let payload = self.get_payload();
        let response = client.post(&self.url).json(&payload).send().await.unwrap();
        println!(" headeeeee: {:?}", response);

        if response.status() != StatusCode::UNAUTHORIZED || !response.headers().contains_key("WWW-Authenticate") {
            println!(" entro erro:");
            return "Authentication code request failed.".to_string();
        }
        println!(" entro 34:");

        let headers = response.headers();
        println!(" headeeeee: {:?}", headers);

        let parsed = self.parse_authenticate_headers(headers.get("WWW-Authenticate").unwrap().to_str().unwrap());

        self.encrypted_code = Some(parsed.get("device-authorization_encrypted-code").unwrap().to_string());
        println!(" cript: {:?}", self.encrypted_code );
        println!(" sendsssto: {:?}", parsed.get("sent-to").unwrap().to_string());
        parsed.get("sent-to").unwrap().to_string()
    }

    async fn exchange_certs(&self, code: &str) -> Result<(Pkcs12, Pkcs12), String> {
        if self.encrypted_code.is_none() {
           return Err("No encrypted code found. Did you call `request_code` before exchanging certs?".to_string());
        }

        let mut payload = self.get_payload();
        payload.insert("code".to_owned(), code.to_string());
        payload.insert("encrypted-code".to_owned(), self.encrypted_code.clone().unwrap());

        let client = Client::new();
        let response = client.post(&self.url).json(&payload).send().await.unwrap();

        if response.status() != StatusCode::OK {
            return Err("deu erro".to_string());
        }

        let data: serde_json::Value = response.json().await.unwrap();
        let cert1 = self.parse_cert(data["certificate"].as_str().unwrap()).unwrap();
        let cert2 = self.parse_cert(data["certificate_crypto"].as_str().unwrap()).unwrap();

        let pkcs12_1 = self.gen_cert(&self.key1, &cert1).unwrap();
        let pkcs12_2 = self.gen_cert(&self.key2, &cert2).unwrap();

        Ok((pkcs12_1, pkcs12_2))
    }

    fn get_payload(&self) -> HashMap<String, String> {
        let mut payload = HashMap::new();
        payload.insert("login".to_string(), self.login.clone());
        payload.insert("password".to_string(), self.password.clone());
        payload.insert("public_key".to_string(), CertificateGenerator::get_public_key(&self.key1));
        payload.insert("public_key_crypto".to_string(), CertificateGenerator::get_public_key(&self.key2));
        payload.insert("model".to_string(), format!("eServe Client ({})", self.device_id));
        payload.insert("device_id".to_string(), self.device_id.clone());
        payload
    }

    fn parse_cert(&self, content: &str) -> Result<X509, OpenSSLStackError> {
        let cert = X509::from_pem(content.as_bytes())?;
        Ok(cert)
    }

    fn gen_cert(&self, key: &PKey<Private>, cert: &X509) -> Result<Pkcs12, OpenSSLStackError> {
        let mut builder = Pkcs12::builder();
        builder.name("password");
        builder.pkey(key);
        builder.cert(cert);
        let p12 = builder.build2("NubankCertified")?;
        Ok(p12)
    }

    fn generate_key() -> PKey<Private> {
        let rsa = Rsa::generate(2048).unwrap();
        let pkey = PKey::from_rsa(rsa).unwrap();
        pkey
    }

    fn get_public_key(key: &PKey<openssl::pkey::Private>) -> String {
        let pem_bytes = key.public_key_to_pem().unwrap();
        let base64_str = BASE64URL.encode(&pem_bytes);
    
        base64_str
    }
    fn parse_authenticate_headers(&self, header_content: &str) -> HashMap<String, String> {
        let chunks = header_content.split(',');
        let mut parsed = HashMap::new();

        for chunk in chunks {
            let mut iter = chunk.split('=');
            let key = iter.next().unwrap().trim().replace(' ', "_");
            let value = iter.next().unwrap().trim_matches('"');

            parsed.insert(key, value.to_string());
        }

        parsed
    }
}
