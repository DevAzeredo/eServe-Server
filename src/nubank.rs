use crate::{
    cert::certificate::Certificate,
    discover::Discovery,
    payload::{self, get_auth_cert},
    queries, DISC, REQUEST_HEADERS,
};
use reqwest::{
    header::{HeaderValue, AUTHORIZATION},
    Client, ClientBuilder,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

//client: ClientBuilder::new().identity(identiti).build().unwrap(),
#[derive(Debug, Serialize, Deserialize)]
pub struct Nubank {
    pub login: String,
    pub password: String,
    pub device_id: String,
    pub certificate: Certificate,
    pub access_token: String,
    pub refresh_token: String,
}

impl Nubank {
    pub fn new(
        login: String,
        password: String,
        device_id: String,
        certificate: Certificate,
    ) -> Self {
        Nubank {
            login,
            password,
            device_id,
            certificate,
            access_token: "".to_string(),
            refresh_token: "".to_string(),
        }
    }
    pub async fn authenticate_with_certificate(&mut self) -> bool {
        // carregar certificado no client reqwest
        let ident = reqwest::Identity::from_pkcs12_der(
            &self.certificate.cert1.clone().unwrap(),
            "oGarcomCertificate",
        )
        .unwrap();

        let url = DISC
            .get()
            .and_then(|disc_mutex| {
                let disc = disc_mutex.lock().unwrap();
                Some(disc.proxy_list_app_url.token.clone())
            })
            .unwrap_or_default();

        let client = ClientBuilder::new().identity(ident).build().unwrap();
        let response = client
            .post(url)
            .headers(REQUEST_HEADERS.clone())
            .json(&payload::get_auth_cert(
                self.login.clone(),
                self.password.clone(),
            ))
            .send()
            .await
            .unwrap();

        let json: Value = serde_json::from_str(&response.text().await.unwrap_or_default())
            .ok()
            .unwrap();
        self.access_token = json["access_token"]
            .as_str()
            .to_owned()
            .unwrap_or("")
            .to_string();
        self.refresh_token = json["refresh_token"]
            .as_str()
            .to_owned()
            .unwrap_or("")
            .to_string();
        // setar ghost_flame url
        if let Some(disc_mutex) = DISC.get() {
            let mut disc = disc_mutex.lock().unwrap();
            disc.ghost_flame_url = json["_links"]["ghostflame"]["href"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
        }

        true
    }

    pub async fn get_pix_keys(&mut self) -> bool {
        // carregar certificado no client reqwest
        let ident = reqwest::Identity::from_pkcs12_der(
            &self.certificate.cert1.clone().unwrap(),
            "oGarcomCertificate",
        )
        .unwrap();
        let client = ClientBuilder::new().identity(ident).build().unwrap();

        let token = format!("Bearer {}", self.access_token.clone());

        let url = DISC
            .get()
            .and_then(|disc_mutex| {
                let disc = disc_mutex.lock().unwrap();
                Some(disc.ghost_flame_url.clone())
            })
            .unwrap_or_default();

        let response = client
            .post(url)
            .headers(REQUEST_HEADERS.clone())
            .header(AUTHORIZATION, token)
            .json(&queries::get_pix_keys())
            .send()
            .await
            .unwrap();
        let response: Response =
            serde_json::from_str(&response.text().await.unwrap_or_default()).unwrap();

        // Acessando os dados individualmente
        let masked_tax_id = response.data.viewer.maskedTaxId;
        let name = response.data.viewer.name;
        let keys = response.data.viewer.savingsAccount.dict.keys;
        println!("masked_tax_id {:?}", masked_tax_id);
        println!("name {:?}", name);
        println!(" keys {:?}", keys);

        true
    }
}
#[derive(Debug, serde::Deserialize)]
struct Response {
    data: Data,
}

#[derive(Debug, serde::Deserialize)]
struct Data {
    viewer: Viewer,
}

#[derive(Debug, serde::Deserialize)]
struct Viewer {
    maskedTaxId: String,
    name: String,
    savingsAccount: SavingsAccount,
}

#[derive(Debug, serde::Deserialize)]
struct SavingsAccount {
    dict: Dictionary,
    id: String,
}

#[derive(Debug, serde::Deserialize)]
struct Dictionary {
    keys: Vec<Key>,
}

#[derive(Debug, serde::Deserialize)] 
struct Key {
    formattedValue: String,
    kind: String,
    value: String,
}
