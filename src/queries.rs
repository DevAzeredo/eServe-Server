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
