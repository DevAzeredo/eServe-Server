use crate::DISC;
use regex::Regex;
use openssl::error::ErrorStack as OpenSSLStackError;
use openssl::pkcs12::Pkcs12;
use openssl::pkey::{PKey, Private};
use openssl::rsa::Rsa;
use openssl::x509::X509;
use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, ACCEPT_ENCODING, ACCEPT_LANGUAGE, CONNECTION, CONTENT_LENGTH,
    CONTENT_TYPE, HOST, ORIGIN, REFERER, USER_AGENT,
};
use reqwest::{Client, Method};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::Path;
#[derive(Debug)]
pub(crate) struct CertificateGenerator {
    pub login: String,
    pub password: String,
    pub device_id: String,
    pub encrypted_code: String,
    pub key1: PKey<Private>,
    pub key2: PKey<Private>,
    pub url: String,
    pub client: Client,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct ResCertificate {
    certificate: String,
    certificate_crypto: String,
}

impl CertificateGenerator {
    pub fn new(login: String, password: String, device_id: String, encrypted_code: String) -> Self {
        let key1: PKey<Private> = Self::generate_key().unwrap();
        let key2 = Self::generate_key().unwrap();
        let url = &DISC.lock().unwrap().proxy_list_app_url.gen_certificate;
        let encrypted_code = encrypted_code;
        let client = Client::new();

        CertificateGenerator {
            login,
            password,
            device_id,
            encrypted_code,
            key1,
            key2,
            url: url.to_string(),
            client,
        }
    }

    fn extract_device_authorization_code(header: &str) -> Option<String> {
        let re = Regex::new(r#"device-authorization encrypted-code="([^"]+)""#).unwrap();
        if let Some(capture) = re.captures(header) {
            return Some(capture[1].to_string());
        }
        None
    }
    pub async fn request_code_cert(&mut self) -> String {
        let payload = self.get_payload();
        println!("paloaad{:?}", payload);
        let mut header = HeaderMap::new();
        header.insert(USER_AGENT, HeaderValue::from_static("oGarcom"));
        header.insert(ACCEPT, HeaderValue::from_static("application/json"));
        header.insert("X-Correlation-Id", HeaderValue::from_static("and-7-0-0"));

        let respons = self
            .client
            .request(Method::POST, &self.url)
            .headers(header)
            .json(&payload)
            .send()
            .await
            .unwrap();
        /*TERMINO DO POST */
        self.encrypted_code = Self::extract_device_authorization_code(
            respons
                .headers()
                .get("www-authenticate")
                .unwrap()
                .to_str()
                .unwrap(),
        )
        .unwrap();

        let email = respons
            .headers()
            .get("sent-to")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_owned();
        email
    }

    pub async fn request_code(&mut self) -> String {
        let payload = self.get_payload();
        println!("paloaad{:?}", payload);
        let mut header = HeaderMap::new();

        header.insert(
            ACCEPT,
            HeaderValue::from_static("application/json, text/plain, */*"),
        );
        header.insert(
            ACCEPT_ENCODING,
            HeaderValue::from_static("gzip, deflate, br"),
        );
        header.insert(
            ACCEPT_LANGUAGE,
            HeaderValue::from_static("pt-BR,pt;q=0.9,en-US;q=0.8,en;q=0.7"),
        );
        header.insert(CONNECTION, HeaderValue::from_static("keep-alive"));
        header.insert(CONTENT_LENGTH, HeaderValue::from_static("150"));
        header.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/json;charset=UTF-8"),
        );
        header.insert(
            HOST,
            HeaderValue::from_static("prod-global-webapp-proxy.nubank.com.br"),
        );
        header.insert(
            ORIGIN,
            HeaderValue::from_static("https://app.nubank.com.br"),
        );
        header.insert(
            REFERER,
            HeaderValue::from_static("https://app.nubank.com.br/"),
        );
        header.insert("Sec-Fetch-Dest", HeaderValue::from_static("empty"));
        header.insert("Sec-Fetch-Mode", HeaderValue::from_static("cors"));
        header.insert("Sec-Fetch-Site", HeaderValue::from_static("same-site"));
        header.insert(USER_AGENT, HeaderValue::from_static("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/114.0.0.0 Safari/537.36"));
        header.insert(
            "sec-ch-ua",
            HeaderValue::from_static(
                "\"Not.A/Brand\";v=\"8\", \"Chromium\";v=\"114\", \"Google Chrome\";v=\"114\"",
            ),
        );
        header.insert("sec-ch-ua-mobile", HeaderValue::from_static("?0"));
        header.insert(
            "sec-ch-ua-platform",
            HeaderValue::from_static("\"Windows\""),
        );

        let respons = self
            .client
            .request(Method::POST, &self.url)
            .headers(header)
            .json(&payload)
            .send()
            .await
            .unwrap();
        /*TERMINO DO POST */

        println!(" FOIIII");
        // let headers = respons.headers();
        // println!(" headeeeee: {:?}", headers);

        let asd = respons.text().await.unwrap();

        println!(" AGORA É O RETORNOOO: {:?}", asd);

        /* let parsed = self
            .parse_authenticate_headers(headers.get("WWW-Authenticate").unwrap().to_str().unwrap());

        self.encrypted_code = Some(
            parsed
                .get("device-authorization_encrypted-code")
                .unwrap()
                .to_string(),
        );
        println!(" cript: {:?}", self.encrypted_code);
        println!(
            " sendsssto: {:?}",
            parsed.get("sent-to").unwrap().to_string()
        ); */
        //parsed.get("sent-to").unwrap().to_string()
        "sent-to".to_string()
    }

    pub async fn exchange_certs(&self, code: &str) -> Result<(Pkcs12, Pkcs12), String> {
        if self.encrypted_code.is_empty() {
            return Err(
                "No encrypted code found. Did you call `request_code` before exchanging certs?"
                    .to_string(),
            );
        }

        let mut payload = self.get_payload();
        payload.insert("code".to_owned(), code.to_string());
        payload.insert("encrypted-code".to_owned(), self.encrypted_code.clone());
        let mut header = HeaderMap::new();
        header.insert(USER_AGENT, HeaderValue::from_static("oGarcom"));
        header.insert(ACCEPT, HeaderValue::from_static("application/json"));
        header.insert("X-Correlation-Id", HeaderValue::from_static("and-7-0-0"));
        let response = self
            .client
            .post(&self.url)
            .headers(header)
            .json(&payload)
            .send()
            .await
            .unwrap();

        let data: ResCertificate = response.json().await.unwrap();
        println!("dataaa {:?}", data);
        let cert1 = self.parse_cert(&data.certificate).unwrap();
        let cert2 = self.parse_cert(&data.certificate_crypto).unwrap();

        let pkcs12_1 = self.gen_cert(&self.key1, &cert1).unwrap();
        let pkcs12_2 = self.gen_cert(&self.key2, &cert2).unwrap();
        Ok((pkcs12_1, pkcs12_2))
    }

    pub fn save_cert(
        cert: &openssl::pkcs12::Pkcs12Ref,
        name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let path = Path::new(name);
        println!("caminho: {:?}", path);
        let mut cert_file = File::create(&path)?;
        let der = cert.to_der()?;
        cert_file.write_all(&der)?;

        Ok(())
    }

    fn get_payload(&self) -> HashMap<String, String> {
        let mut payload = HashMap::new();
        payload.insert("login".to_string(), self.login.clone());
        payload.insert("password".to_string(), self.password.clone());
        payload.insert(
            "public_key".to_string(),
            Self::get_public_key(&self.key1).unwrap(),
        );
        payload.insert(
            "public_key_crypto".to_string(),
            Self::get_public_key(&self.key2).unwrap(),
        );
        payload.insert(
            "model".to_string(),
            format!("oGarcom ({})", self.device_id.to_string()),
        );
        payload.insert("device_id".to_string(), self.device_id.to_string());
        payload
    }

    fn parse_cert(&self, content: &str) -> Result<X509, OpenSSLStackError> {
        println!("chegou aqui");
        let cert = X509::from_pem(content.as_bytes())?;
        println!("aqui tbm");
        Ok(cert)
    }

    fn gen_cert(&self, key: &PKey<Private>, cert: &X509) -> Result<Pkcs12, OpenSSLStackError> {
        let mut builder = Pkcs12::builder();
        builder.name("password");

        builder.pkey(key);

        builder.cert(cert);

        let p12 = builder.build2("oGarcomCertificate")?;

        Ok(p12)
    }

    fn generate_key() -> Result<PKey<Private>, Box<dyn std::error::Error>> {
        let rsa = Rsa::generate(2048)?;
        let private_key = PKey::from_rsa(rsa)?;

        Ok(private_key)
    }
    fn get_public_key(private_key: &PKey<Private>) -> Result<String, Box<dyn std::error::Error>> {
        let rsa = private_key.rsa()?;
        let public_key = PKey::from_rsa(rsa)?;
        let public_key_pem = public_key.public_key_to_pem()?;
        let public_key_str = String::from_utf8(public_key_pem)?;

        Ok(public_key_str)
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
