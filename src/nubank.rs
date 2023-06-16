use crate::{
    cert::certificate::Certificate,
    payload::{self, get_auth_cert},
    DISC, REQUEST_HEADERS,
};
use reqwest::{Client, ClientBuilder};
use serde::{Deserialize, Serialize};
use serde_json::Value;

//client: ClientBuilder::new().identity(identiti).build().unwrap(),
#[derive(Debug, Serialize, Deserialize)]
pub struct Nubank {
    pub login: String,
    pub password: String,
    pub device_id: String,
    pub certificate: Certificate,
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
        }
    }
    pub async fn authenticate_with_certificate(&mut self) -> String {
        // carregar certificado no client reqwest
        let identiti = reqwest::Identity::from_pkcs12_der(
            &self.certificate.cert1.clone().unwrap(),
            "oGarcomCertificate",
        )
        .unwrap();
        let client = ClientBuilder::new().identity(identiti).build().unwrap();
        let response = client
            .post(DISC.get().unwrap().proxy_list_app_url.token.clone())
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
        let access_token = json["access_token"].as_str().to_owned();
        let refresh_token = json["refresh_token"].as_str().to_owned();
        println!("{:?}", access_token);
        println!("{:?}", refresh_token);
        let a = String::from("asdas");
        a
    }
}
