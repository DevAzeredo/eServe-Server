use crate::{payload, DISC, REQUEST_HEADERS};
use openssl::error::ErrorStack as OpenSSLStackError;
use openssl::pkcs12::Pkcs12;
use openssl::pkey::{PKey, Private};
use openssl::rsa::Rsa;
use openssl::x509::X509;
use regex::Regex;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, USER_AGENT};
use reqwest::{Client, Method};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Certificate {
    pub encrypted_code: String,
    #[serde(
        serialize_with = "serialize_private_key",
        deserialize_with = "deserialize_private_key"
    )]
    pub key1: PKey<Private>,
    #[serde(
        serialize_with = "serialize_private_key",
        deserialize_with = "deserialize_private_key"
    )]
    pub key2: PKey<Private>,
    pub cert1: Option<Vec<u8>>,
    pub cert2: Option<Vec<u8>>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct CertificateDB {
    pub login: String,
    pub password: String,
    pub device_id: String,
    pub encrypted_code: String,
    #[serde(
        serialize_with = "serialize_private_key",
        deserialize_with = "deserialize_private_key"
    )]
    pub key1: PKey<Private>,
    #[serde(
        serialize_with = "serialize_private_key",
        deserialize_with = "deserialize_private_key"
    )]
    pub key2: PKey<Private>,
    pub cert1: Option<Vec<u8>>,
    pub cert2: Option<Vec<u8>>,
}
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ResCertificate {
    certificate: String,
    certificate_crypto: String,
}

impl Certificate {
    pub fn new() -> Self {
        let key1: PKey<Private> = Self::generate_key().unwrap();
        let key2 = Self::generate_key().unwrap();
        let encrypted_code = "".to_string();

        Certificate {
            encrypted_code,
            key1,
            key2,
            cert1: None,
            cert2: None,
        }
    }

    pub async fn request_code_email(
        &mut self,
        login: String,
        password: String,
        device_id: String,
    ) -> String {
        let payload = payload::get_create_cert(login, password, device_id, self);
        let url = DISC
            .get()
            .and_then(|disc_mutex| {
                let disc = disc_mutex.lock().unwrap();
                Some(disc.proxy_list_app_url.gen_certificate.clone())
            })
            .unwrap_or_default();
        let respons = Client::new()
            .request(Method::POST, url)
            .headers(REQUEST_HEADERS.clone())
            .json(&payload)
            .send()
            .await
            .unwrap();

        self.encrypted_code = Self::extract_device_authorization_code(
            respons
                .headers()
                .get("www-authenticate")
                .unwrap()
                .to_str()
                .unwrap(),
        )
        .unwrap();

        let email = Self::extract_sent_to(
            respons
                .headers()
                .get("www-authenticate")
                .unwrap()
                .to_str()
                .unwrap(),
        )
        .unwrap();
        email
    }

    pub async fn exchange_certs(
        &mut self,
        code: &str,
        login: String,
        password: String,
        device_id: String,
    ) -> String {
        if self.encrypted_code.is_empty() {
            return "No encrypted code found. Did you call `request_code` before exchanging certs?"
                .to_string();
        }
        let mut payload = payload::get_create_cert(login, password, device_id, self);
        payload.insert("code".to_owned(), code.to_string());
        payload.insert("encrypted-code".to_owned(), self.encrypted_code.clone());
        let mut header = HeaderMap::new();
        header.insert(USER_AGENT, HeaderValue::from_static("oGarcom"));
        header.insert(ACCEPT, HeaderValue::from_static("application/json"));
        header.insert("X-Correlation-Id", HeaderValue::from_static("and-7-0-0"));

        let url = DISC
            .get()
            .and_then(|disc_mutex| {
                let disc = disc_mutex.lock().unwrap();
                Some(disc.proxy_list_app_url.gen_certificate.clone())
            })
            .unwrap_or_default();

        let response = Client::new()
            .post(url)
            .headers(header)
            .json(&payload)
            .send()
            .await
            .unwrap();
        let data: ResCertificate = response.json().await.unwrap();
        let cert1 = self.parse_cert(&data.certificate).unwrap();
        let cert2 = self.parse_cert(&data.certificate_crypto).unwrap();
        let pkcs12_1 = self.gen_cert(&self.key1, &cert1).unwrap();
        let pkcs12_2 = self.gen_cert(&self.key2, &cert2).unwrap();
        self.cert1 = Some(pkcs12_1.to_der().unwrap());
        self.cert2 = Some(pkcs12_2.to_der().unwrap());
        let res = String::from("Certificates successfully exchanged!");
        res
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
        let p12 = builder.build2("oGarcomCertificate")?;

        Ok(p12)
    }

    fn generate_key() -> Result<PKey<Private>, Box<dyn std::error::Error>> {
        let rsa = Rsa::generate(2048)?;
        let private_key = PKey::from_rsa(rsa)?;

        Ok(private_key)
    }
    pub fn get_public_key(
        private_key: &PKey<Private>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let rsa = private_key.rsa()?;
        let public_key = PKey::from_rsa(rsa)?;
        let public_key_pem = public_key.public_key_to_pem()?;
        let public_key_str = String::from_utf8(public_key_pem)?;

        Ok(public_key_str)
    }

    fn extract_device_authorization_code(header: &str) -> Option<String> {
        let re = Regex::new(r#"device-authorization encrypted-code="([^"]+)""#).unwrap();
        if let Some(capture) = re.captures(header) {
            return Some(capture[1].to_string());
        }
        None
    }

    fn extract_sent_to(header: &str) -> Option<String> {
        let re = Regex::new(r#"sent-to=\"([^\"\\]*)\""#).unwrap();
        if let Some(capture) = re.captures(header) {
            return Some(capture[1].to_string());
        }
        None
    }
}
impl Default for Certificate {
    fn default() -> Self {
        Certificate::new()
    }
}

fn serialize_private_key<S>(key: &PKey<Private>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let pem = key.private_key_to_pem_pkcs8().unwrap();
    let pem_str = String::from_utf8_lossy(&pem);
    serializer.serialize_str(&pem_str)
}

fn deserialize_private_key<'de, D>(deserializer: D) -> Result<PKey<Private>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let pem_str: String = serde::Deserialize::deserialize(deserializer)?;
    let pem = pem_str.as_bytes();
    let key = PKey::private_key_from_pem(pem).unwrap();
    Ok(key)
}
