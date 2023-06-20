use std::collections::HashMap;

use serde_json::{json, Value};

pub fn get_pix_keys() -> Value {
    let ret = json!({
        "query": r#"query customerKeys {
            viewer {
                name
                maskedTaxId
                savingsAccount {
                    id
                    dict {
                        keys(onlyActive: true) {
                            id
                            kind
                            value
                            formattedValue
                            itemDeepLink
                            badge
                        }
                    }
                }
            }
        }"#
    });
    ret
}

pub fn create_pix_qr_code_request(
    amount: String,
    pix_alias: String,
    savings_account_id: String,
    transaction_id: String,
) -> Value {
    let query = format!(
        "mutation createPaymentRequest($createPaymentRequestInput: CreatePaymentRequestInput) {{
            createPaymentRequest(input: $createPaymentRequestInput) {{
              paymentRequest {{
                id
                amount
                message
                url
                transactionId
                pixAlias
                brcode
              }}
            }}
          }}",
    );

    let variables = json!({
        "createPaymentRequestInput": {
            "amount": amount,
            "pixAlias": pix_alias,
            "savingsAccountId": savings_account_id,
            "transactionId": transaction_id,
        }
    });

    let payload = json!({
        "query": query,
        "variables": variables,
    });

    println!("{:?}", payload);
    payload
}
pub fn get_create_pix_qr_c(
    valor: String,
    pix: String,
    account_id: String,
    transaction_id: String,
) -> HashMap<String, Value> {
    let query = format!(
        "mutation createPaymentRequest($createPaymentRequestInput: CreatePaymentRequestInput) {{
            createPaymentRequest(input: $createPaymentRequestInput) {{
              paymentRequest {{
                id
                amount
                message
                url
                transactionId
                pixAlias
                brcode
              }}
            }}
          }}",
    );

    let variables = json!({
        "createPaymentRequestInput": {
            "amount": valor,
            "pixAlias":remove_quotes( &pix),
            "savingsAccountId":remove_quotes(&account_id) ,
            "transactionId": transaction_id
        }
    });

    let mut payload = HashMap::new();
    payload.insert("query".to_string(), Value::String(query));
    payload.insert(
        "variables".to_string(),
        serde_json::to_value(variables).unwrap(),
    );
    payload
}
fn remove_quotes(s: &str) -> String {
    s.trim_matches('"').to_string()
}
