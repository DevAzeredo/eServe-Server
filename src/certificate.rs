use data_encoding::BASE64URL;
use openssl::error::ErrorStack as OpenSSLStackError;
use openssl::pkcs12::Pkcs12;
use openssl::pkey::{PKey, Private};
use openssl::rsa::Rsa;
use openssl::x509::X509;
use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, ACCEPT_ENCODING, ACCEPT_LANGUAGE,
    ACCESS_CONTROL_REQUEST_HEADERS, ACCESS_CONTROL_REQUEST_METHOD, CONNECTION, CONTENT_LENGTH,
    CONTENT_TYPE, HOST, ORIGIN, REFERER, USER_AGENT,
};
use reqwest::{Client, Method, StatusCode};
use std::collections::HashMap;

use crate::discover::Discovery;
use crate::{DISC, REQUEST_HEADERS};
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
    pub fn new(
        login: String,
        password: String,
        device_id: String,
        encrypted_code: Option<String>,
    ) -> Self {
        let key1 = Self::generate_key();
        let key2 = Self::generate_key();
        let url = &DISC.lock().unwrap().proxy_list_url.login;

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
        println!("paloaad{:?}", payload);
        /* headerz.insert(
            "Origin",
            HeaderValue::from_static("https://conta.nubank.com.br"),
        );
        headerz.insert(
            "Referer",
            HeaderValue::from_static("https://conta.nubank.com.br"),
        );*/

        /*ESSE AQUI É O PRIMEIRO, OPTIONS */
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
        headers.insert(
            ACCEPT_ENCODING,
            HeaderValue::from_static("gzip, deflate, br"),
        );
        headers.insert(
            ACCEPT_LANGUAGE,
            HeaderValue::from_static("pt-BR,pt;q=0.9,en-US;q=0.8,en;q=0.7"),
        );
        headers.insert(
            ACCESS_CONTROL_REQUEST_HEADERS,
            HeaderValue::from_static("content-type"),
        );
        headers.insert(
            ACCESS_CONTROL_REQUEST_METHOD,
            HeaderValue::from_static("POST"),
        );
        headers.insert(CONNECTION, HeaderValue::from_static("keep-alive"));
        headers.insert(
            HOST,
            HeaderValue::from_static("prod-global-webapp-proxy.nubank.com.br"),
        );
        headers.insert(
            ORIGIN,
            HeaderValue::from_static("https://app.nubank.com.br"),
        );
        headers.insert(
            REFERER,
            HeaderValue::from_static("https://app.nubank.com.br/"),
        );
        headers.insert("Sec-Fetch-Dest", HeaderValue::from_static("empty"));
        headers.insert("Sec-Fetch-Mode", HeaderValue::from_static("cors"));
        headers.insert("Sec-Fetch-Site", HeaderValue::from_static("same-site"));
        headers.insert(USER_AGENT, HeaderValue::from_static("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/114.0.0.0 Safari/537.36"));

        let response = client
            .request(Method::OPTIONS, &self.url)
            .headers(headers)
            .send()
            .await
            .unwrap();
        println!(" OPTINUNUJN: {:?}", response);
        /*FIM DO PRIMEIOR INICIO DO POST */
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

        let respons = client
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

    async fn exchange_certs(&self, code: &str) -> Result<(Pkcs12, Pkcs12), String> {
        if self.encrypted_code.is_none() {
            return Err(
                "No encrypted code found. Did you call `request_code` before exchanging certs?"
                    .to_string(),
            );
        }

        let mut payload = self.get_payload();
        payload.insert("code".to_owned(), code.to_string());
        payload.insert(
            "encrypted-code".to_owned(),
            self.encrypted_code.clone().unwrap(),
        );

        let client = Client::new();
        let response = client.post(&self.url).json(&payload).send().await.unwrap();

        if response.status() != StatusCode::OK {
            return Err("deu erro".to_string());
        }

        let data: serde_json::Value = response.json().await.unwrap();
        let cert1 = self
            .parse_cert(data["certificate"].as_str().unwrap())
            .unwrap();
        let cert2 = self
            .parse_cert(data["certificate_crypto"].as_str().unwrap())
            .unwrap();

        let pkcs12_1 = self.gen_cert(&self.key1, &cert1).unwrap();
        let pkcs12_2 = self.gen_cert(&self.key2, &cert2).unwrap();

        Ok((pkcs12_1, pkcs12_2))
    }

    fn get_payload(&self) -> HashMap<String, String> {
        let mut payload = HashMap::new();
        // metodo tem que ser POST
        payload.insert("client_id".to_string(), "other.conta".to_string());
        payload.insert(
            "client_secret".to_string(),
            "yQPeLzoHuJzlMMSAjC-LgNUJdUecx8XO".to_string(),
        );
        payload.insert("grant_type".to_string(), "password".to_string());
        payload.insert("login".to_string(), self.login.clone());
        payload.insert("password".to_string(), self.password.clone());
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
