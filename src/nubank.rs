use crate::{
    cert::certificate_dao,
    payload,
    payment::NubankPaymentRequest,
    payment_dao,
    queries::{self, get_create_pix_qr_c},
    DISC, REQUEST_HEADERS,
};
use image::Luma;
use qrcode::QrCode;
use rand::{distributions::Alphanumeric, thread_rng, Rng};
use reqwest::{header::AUTHORIZATION, ClientBuilder};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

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
    pub async fn authenticate_with_certificate(&mut self) -> bool {
        let certificate = certificate_dao::get_by_login(self.login.clone()).await;
        // carregar certificado no client reqwest
        let ident = reqwest::Identity::from_pkcs12_der(
            &certificate.cert1.clone().unwrap(),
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
        let certificate = certificate_dao::get_by_login(self.login.clone()).await;
        // carregar certificado no client reqwest
        let ident = reqwest::Identity::from_pkcs12_der(
            &certificate.cert1.clone().unwrap(),
            "oGarcomCertificate",
        )
        .unwrap();
        let client = ClientBuilder::new().identity(ident).build().unwrap();
        let token = format!("Bearer {}", self.access_token.clone());

        let mut url = DISC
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
        }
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

        self.pix.formatted_value = (&first_key["formattedValue"]).to_string();
        self.pix.kind = (&first_key["kind"]).to_string();
        self.pix.value = (&first_key["value"]).to_string();
        self.account_id = (&savings_account["id"]).to_string();

        true
    }

    pub async fn create_pix_qr_code(&mut self) -> bool {
        let certificate = certificate_dao::get_by_login(self.login.clone()).await;
        // carregar certificado no client reqwest
        let ident = reqwest::Identity::from_pkcs12_der(
            &certificate.cert1.clone().unwrap(),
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
            .json(&get_create_pix_qr_c(
                50.to_string(),
                self.pix.value.clone(),
                self.account_id.clone(),
                generate_transaction_id(),
            ))
            .send()
            .await
            .unwrap();
        let respond: serde_json::Value =
            serde_json::from_str(&response.text().await.unwrap_or("".to_string())).unwrap();

        let payment_request_json = &respond["data"]["createPaymentRequest"]["paymentRequest"];

        let payment_request: NubankPaymentRequest =
            serde_json::from_value(payment_request_json.clone()).unwrap();
        println!("Payment Request ID: {}", payment_request.id);
        println!("Amount: {}", payment_request.amount);
        println!("Message: {:?}", payment_request.message);
        println!("URL: {}", payment_request.url);
        println!("Transaction ID: {}", payment_request.transaction_id);
        println!("Pix Alias: {}", payment_request.pix_alias);
        println!("Brcode: {}", payment_request.brcode);
        // Encode some data into bits.
        let code = QrCode::new(payment_request.brcode.as_bytes()).unwrap();

        // Render the bits into an image.
        let image = code.render::<Luma<u8>>().build();

        // Save the image.
        image.save(r"C:\pj\pj\server\o_Garcom_Server\src\qrcode.png").unwrap();
        payment_dao::nubank_create(payment_request, self.login.clone()).await;

        true
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct NubankPix {
    formatted_value: String,
    kind: String,
    value: String,
}
fn generate_transaction_id() -> String {
    let rng = thread_rng();
    let transaction_id: String = rng
        .sample_iter(&Alphanumeric)
        .map(char::from)
        .take(8)
        .collect();

    transaction_id
}
