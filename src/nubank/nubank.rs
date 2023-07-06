use std::error::Error;

use crate::{
    cert::certificate_dao,
    payload,
    payment::{payment::NubankPaymentRequest, payment_dao},
    queries::{self, get_create_pix_qr_code},
    DISC, REQUEST_HEADERS,
};
use rand::{distributions::Alphanumeric, thread_rng, Rng};
use reqwest::{header::AUTHORIZATION, ClientBuilder};
use serde::{Deserialize, Serialize};
use serde_json::Value;

//client: ClientBuilder::new().identity(identiti).build().unwrap(),
#[derive(Debug, Serialize, Deserialize)]
pub struct Nubank {
    pub login: String,
    pub password: String,
    pub device_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub pix: NubankPix,
    pub account_id: String,
}

impl Nubank {
    pub fn new(login: String, password: String, device_id: String) -> Self {
        Nubank {
            login,
            password,
            device_id,
            access_token: "".to_string(),
            refresh_token: "".to_string(),
            pix: NubankPix {
                formatted_value: "".to_string(),
                kind: "".to_string(),
                value: "".to_string(),
            },
            account_id: "".to_string(),
        }
    }
    pub async fn authenticate_with_certificate(
        &mut self,
        url: String,
    ) -> Result<String, Box<dyn Error>> {
        let certificate = certificate_dao::get_by_login(self.login.clone()).await;

        let identity = reqwest::Identity::from_pkcs12_der(
            &certificate
                .cert1
                .clone()
                .ok_or("Error: Certificate not found")?,
            "oGarcomCertificate",
        )
        .map_err(|err| format!("Fail to create identity: {}", err))?;

        let client = ClientBuilder::new().identity(identity).build()?;

        let response = client
            .post(url)
            .headers(REQUEST_HEADERS.clone())
            .json(&payload::get_auth_cert(
                self.login.clone(),
                self.password.clone(),
            ))
            .send()
            .await?;

        let json: Value = serde_json::from_str(&response.text().await?)?;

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

        Ok(json["_links"]["ghostflame"]["href"]
            .as_str()
            .unwrap_or_default()
            .to_owned())
    }

    pub async fn get_pix_keys(&mut self, url: String) -> bool {
        let certificate = certificate_dao::get_by_login(self.login.clone()).await;
        let ident = reqwest::Identity::from_pkcs12_der(
            &certificate.cert1.clone().unwrap(),
            "oGarcomCertificate",
        )
        .unwrap();
        let client = ClientBuilder::new().identity(ident).build().unwrap();
        let token = format!("Bearer {}", self.access_token.clone());

        /*let mut url = DISC
            .get()
            .and_then(|disc_mutex| {
                let disc = disc_mutex.lock().unwrap();
                Some(disc.ghost_flame_url.clone())
            })
            .unwrap_or_default();
        if url.is_empty() {
            self.authenticate_with_certificate().await;
            url = DISC
                .get()
                .and_then(|disc_mutex| {
                    let disc = disc_mutex.lock().unwrap();
                    Some(disc.ghost_flame_url.clone())
                })
                .unwrap_or_default();
        }*/
        let response = client
            .post(url)
            .headers(REQUEST_HEADERS.clone())
            .header(AUTHORIZATION, token)
            .json(&queries::get_pix_keys())
            .send()
            .await
            .unwrap();

        let response: Value =
            serde_json::from_str(&response.text().await.unwrap_or("".to_string())).unwrap();
        let savings_account = &response["data"]["viewer"]["savingsAccount"];
        let first_key = &savings_account["dict"]["keys"][0];

        self.pix.formatted_value = first_key["formattedValue"]
            .as_str()
            .unwrap_or("")
            .to_string();
        self.pix.kind = first_key["kind"].as_str().unwrap_or("").to_string();
        self.pix.value = first_key["value"].as_str().unwrap_or("").to_string();
        self.account_id = savings_account["id"].as_str().unwrap_or("").to_string();

        true
    }

    pub async fn create_pix_qr_code(
        &mut self,
        amount: f32,
        url: String,
    ) -> Result<NubankPaymentRequest, Box<dyn Error>> {
        /*if self.pix.value.is_empty() {
            self.get_pix_keys().await;
        }*/
        let certificate = certificate_dao::get_by_login(self.login.clone()).await;

        let identity = reqwest::Identity::from_pkcs12_der(
            &certificate
                .cert1
                .clone()
                .ok_or("Error: Certificate not found")?,
            "oGarcomCertificate",
        )
        .map_err(|err| format!("Fail to create identity: {}", err))?;
        let client = ClientBuilder::new().identity(identity).build()?;
        let token = format!("Bearer {}", self.access_token.clone());
        let response = client
            .post(url)
            .headers(REQUEST_HEADERS.clone())
            .header(AUTHORIZATION, token)
            .json(&get_create_pix_qr_code(
                amount,
                self.pix.value.clone(),
                self.account_id.clone(),
                generate_transaction_id(),
            ))
            .send()
            .await?;

        let respond: serde_json::Value =
            serde_json::from_str(&response.text().await.unwrap_or("".to_string()))?;

        let payment_request_json = &respond["data"]["createPaymentRequest"]["paymentRequest"];

        let payment_request: NubankPaymentRequest =
            serde_json::from_value(payment_request_json.clone()).unwrap_or(
                NubankPaymentRequest::new("Error to Request Payment".to_owned()),
            );
        let res = payment_request.clone();
        if !payment_request.id.is_empty() {
            payment_dao::nubank_create(payment_request, self.login.clone()).await;
        }
        Ok(res)
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct NubankPix {
    pub formatted_value: String,
    pub kind: String,
    pub value: String,
}
fn generate_transaction_id() -> String {
    let rng = thread_rng();
    let transaction_id: String = rng
        .sample_iter(&Alphanumeric)
        .map(char::from)
        .take(12)
        .collect();

    transaction_id
}
