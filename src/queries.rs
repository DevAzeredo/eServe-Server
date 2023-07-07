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

pub fn get_create_pix_qr_code(
    amount: f32,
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
            "amount": amount,
            "pixAlias": pix,
            "savingsAccountId":account_id,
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

pub fn get_generic_receipt_screen_query(typ: &str, id: &str) -> Value {
    let ret = json!({
        "query": r#"query get_generic_receipt_screen($type: String!, $id: ID!) {
            viewer {
                savingsAccount {
                    getGenericReceiptScreen(type: $type, id: $id) {
                        screenShowShareAction
                        screenType
                        screenPieces {
                            __typename
                            fallbackMessage
                            ... on ReceiptHeaderPiece {
                                headerTitle
                                headerSubtitle
                            }
                            ... on ReceiptMessagePiece {
                                messageTitle
                                messageContent
                            }
                            ... on ReceiptFooterPiece {
                                footerTitle
                                footerContent
                            }
                            ... on ReceiptTablePiece {
                                tableHeader {
                                    icon
                                    title
                                    subtitle
                                    deeplinkWithMeta {
                                        href
                                        analytics {
                                            key
                                            value
                                        }
                                    }
                                }
                                tableItems {
                                    label
                                    value
                                }
                            }
                        }
                    }
                }
            }
        }"#,
        "variables": {
            "type": typ,
            "id": id
        }
    });
    ret
}
