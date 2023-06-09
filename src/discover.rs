use reqwest::{Client, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const DISCOVERY_URL: &str = "https://prod-s0-webapp-proxy.nubank.com.br/api/discovery";
const DISCOVERY_APP_URL: &str = "https://prod-s0-webapp-proxy.nubank.com.br/api/app/discovery";

#[derive(Debug, Serialize, Deserialize)]
pub struct DiscoveryResponse {
    pub proxy_list_url: Links,
    pub proxy_list_app_url: LinkAPP,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Links {
    pub company_social_invite_by_slug: String,
    pub register_prospect_savings_web: String,
    pub register_prospect_savings_mgm: String,
    pub pusher_auth_channel: String,
    pub application_status_by_tax_id: String,
    pub register_prospect_debit: String,
    pub reset_password: String,
    pub register_prospect_ultraviolet_web: String,
    pub business_card_waitlist: String,
    pub lobby_offers: String,
    pub register_prospect: String,
    pub register_prospect_savings_request_money: String,
    pub register_prospect_global_web: String,
    pub register_prospect_c: String,
    pub request_password_reset: String,
    pub auth_gen_certificates: String,
    pub login: String,
    pub application_status_by_prospect_id: String,
    pub email_verify: String,
    pub register_prospect_company: String,
    pub get_customer_sessions: String,
    pub auth_device_resend_code: String,
    pub msat: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LinkAPP {
    pub unlogged_challenge_platform: String,
    pub scopes: String,
    pub creation: String,
    pub rosetta_images: String,
    pub change_password: String,
    pub smokejumper: String,
    pub block: String,
    pub lift: String,
    pub shard_mapping_id: String,
    pub foundation_tokens: String,
    pub application_status_by_tax_id: String,
    pub force_reset_password: String,
    pub rosetta_localization: String,
    pub revoke_token: String,
    pub userinfo: String,
    pub reset_password: String,
    pub lobby_offers: String,
    pub unblock: String,
    pub shard_mapping_cnpj: String,
    pub shard_mapping_cpf: String,
    pub register_prospect: String,
    pub engage: String,
    pub account_recovery_v2: String,
    pub send_data_to_etl: String,
    pub creation_with_credentials: String,
    pub magnitude: String,
    pub revoke_all: String,
    pub register_prospect_mobile_mgm_social: String,
    pub user_update_credential: String,
    pub user_hypermedia: String,
    pub gen_certificate: String,
    pub deferred_deeplink_application: String,
    pub application_status_by_prospect_id: String,
    pub email_verify: String,
    pub token: String,
    pub account_recovery: String,
    pub start_screen_v2: String,
    pub scopes_remove: String,
    pub approved_products: String,
    pub admin_revoke_all: String,
}

pub struct Discovery {
    client: Client,
    pub proxy_list_url: Links,
    pub proxy_list_app_url: LinkAPP,
}

impl Discovery {
    pub fn new() -> Result<Self> {
        let client = reqwest::Client::new();
        let proxy_list_url: Links = Links {
            application_status_by_prospect_id: "".to_string(),
            application_status_by_tax_id: "".to_string(),
            auth_device_resend_code: "".to_string(),
            auth_gen_certificates: "".to_string(),
            business_card_waitlist: "".to_string(),
            company_social_invite_by_slug: "".to_string(),
            email_verify: "".to_string(),
            get_customer_sessions: "".to_string(),
            lobby_offers: "".to_string(),
            login: "".to_string(),
            msat: "".to_string(),
            pusher_auth_channel: "".to_string(),
            register_prospect: "".to_string(),
            register_prospect_c: "".to_string(),
            register_prospect_company: "".to_string(),
            register_prospect_debit: "".to_string(),
            register_prospect_global_web: "".to_string(),
            register_prospect_savings_mgm: "".to_string(),
            register_prospect_savings_request_money: "".to_string(),
            register_prospect_savings_web: "".to_string(),
            register_prospect_ultraviolet_web: "".to_string(),
            request_password_reset: "".to_string(),
            reset_password: "".to_string(),
        };
        let proxy_list_app_url = LinkAPP {
            account_recovery: "".to_string(),
            account_recovery_v2: "".to_string(),
            admin_revoke_all: "".to_string(),
            application_status_by_prospect_id: "".to_string(),
            application_status_by_tax_id: "".to_string(),
            approved_products: "".to_string(),
            block: "".to_string(),
            change_password: "".to_string(),
            creation: "".to_string(),
            creation_with_credentials: "".to_string(),
            deferred_deeplink_application: "".to_string(),
            email_verify: "".to_string(),
            engage: "".to_string(),
            force_reset_password: "".to_string(),
            foundation_tokens: "".to_string(),
            gen_certificate: "".to_string(),
            lift: "".to_string(),
            lobby_offers: "".to_string(),
            magnitude: "".to_string(),
            register_prospect: "".to_string(),
            register_prospect_mobile_mgm_social: "".to_string(),
            reset_password: "".to_string(),
            revoke_all: "".to_string(),
            revoke_token: "".to_string(),
            rosetta_images: "".to_string(),
            rosetta_localization: "".to_string(),
            scopes: "".to_string(),
            scopes_remove: "".to_string(),
            send_data_to_etl: "".to_string(),
            shard_mapping_cnpj: "".to_string(),
            shard_mapping_cpf: "".to_string(),
            shard_mapping_id: "".to_string(),
            smokejumper: "".to_string(),
            start_screen_v2: "".to_string(),
            token: "".to_string(),
            unblock: "".to_string(),
            unlogged_challenge_platform: "".to_string(),
            user_hypermedia: "".to_string(),
            user_update_credential: "".to_string(),
            userinfo: "".to_string(),
        };
        Ok(Self {
            client,
            proxy_list_url,
            proxy_list_app_url,
        })
    }
    pub async fn init(&mut self) {
        self.proxy_list_url = Self::get_proxy_urls(&self.client).await.unwrap();
        self.proxy_list_app_url = Self::get_app_proxy_urls(&self.client).await.unwrap();
    }

    fn get_url_from_list<'a>(&self, name: &str, target: &'a HashMap<String, String>) -> String {
        target.get(name).unwrap().to_owned()
    }

    pub async fn get_proxy_urls(client: &reqwest::Client) -> Result<Links> {
        let response = client.get(DISCOVERY_URL).send().await?;
        let body = response.text().await?;
        let res: Links = serde_json::from_str(&body).unwrap();
        Ok(res)
    }
    pub async fn get_app_proxy_urls(client: &reqwest::Client) -> Result<LinkAPP> {
        let response = client.get(DISCOVERY_APP_URL).send().await?;
        let body = response.text().await?;
        let res: LinkAPP = serde_json::from_str(&body).unwrap();
        Ok(res)
    }
}
