use super::*;
use serde_json::{json, Value};

fn assert_fields(
    contract: &Contract,
    expected_supported: Option<bool>,
    expected_types: &Option<Vec<String>>,
) {
    // Assignment also verifies the existing public ID type remains Option<i64>.
    let contract_id: Option<i64> = contract.contract_id;
    assert_eq!(contract_id, Some(9_007_199_254_740_993));
    assert_eq!(contract.conid, Some(17));
    assert_eq!(contract.conditional_order_supported, expected_supported);
    assert_eq!(&contract.available_conditional_order_types, expected_types);

    let wire = serde_json::to_value(contract).unwrap();
    assert_eq!(wire["contractId"].as_i64(), contract_id);
    match expected_supported {
        Some(supported) => assert_eq!(wire.get("conditionalOrderSupported"), Some(&json!(supported))),
        None => assert!(wire.get("conditionalOrderSupported").is_none()),
    }
    match expected_types {
        Some(types) => assert_eq!(wire.get("availableConditionalOrderTypes"), Some(&json!(types))),
        None => assert!(wire.get("availableConditionalOrderTypes").is_none()),
    }
    assert!(wire.get("conditional_order_supported").is_none());
    assert!(wire.get("available_conditional_order_types").is_none());
}

#[test]
fn conditional_fields_single_and_list() {
    let cases = [
        (
            "supported_and_unknown_type",
            json!({"conditionalOrderSupported": true, "availableConditionalOrderTypes": ["LMT", "FUTURE_ORDER_TYPE"]}),
            Some(true),
            Some(vec!["LMT".to_string(), "FUTURE_ORDER_TYPE".to_string()]),
        ),
        (
            "false_and_empty_array",
            json!({"conditionalOrderSupported": false, "availableConditionalOrderTypes": []}),
            Some(false),
            Some(vec![]),
        ),
        (
            "explicit_nulls",
            json!({"conditionalOrderSupported": null, "availableConditionalOrderTypes": null}),
            None,
            None,
        ),
        ("missing_fields", json!({}), None, None),
        (
            "false_and_missing_types",
            json!({"conditionalOrderSupported": false}),
            Some(false),
            None,
        ),
        (
            "null_supported_and_empty_types",
            json!({"conditionalOrderSupported": null, "availableConditionalOrderTypes": []}),
            None,
            Some(vec![]),
        ),
        (
            "missing_supported_and_unknown_type",
            json!({"availableConditionalOrderTypes": ["FUTURE_ORDER_TYPE"]}),
            None,
            Some(vec!["FUTURE_ORDER_TYPE".to_string()]),
        ),
    ];

    for (name, fields, supported, types) in cases {
        let mut payload = json!({
            "contractId": 9_007_199_254_740_993_i64,
            "conid": 17,
            "symbol": "AAPL",
            "secType": "STK"
        });
        payload
            .as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());

        let single: Contract = serde_json::from_str(&payload.to_string())
            .unwrap_or_else(|error| panic!("{name}: single response failed: {error}"));
        assert_fields(&single, supported, &types);

        let list_payload = json!([payload.clone(), payload.clone()]);
        let contracts: Vec<Contract> = serde_json::from_str(&list_payload.to_string())
            .unwrap_or_else(|error| panic!("{name}: list response failed: {error}"));
        assert_eq!(contracts.len(), 2, "{name}");
        for contract in &contracts {
            assert_fields(contract, supported, &types);
        }

        #[derive(serde::Deserialize)]
        struct ItemsResponse {
            items: Vec<Contract>,
        }
        let response: ItemsResponse = serde_json::from_str(
            &json!({"items": [payload.clone(), payload], "nextPage": Value::Null}).to_string(),
        )
        .unwrap_or_else(|error| panic!("{name}: items response failed: {error}"));
        assert_eq!(response.items.len(), 2, "{name}");
        for contract in &response.items {
            assert_fields(contract, supported, &types);
        }
    }
}

#[test]
fn conditional_fields_constructors_leave_optional_values_absent() {
    let contracts = [
        stock_contract("AAPL", "USD"),
        option_contract("AAPL 20251219 150.0 CALL"),
        option_contract_by_symbol("AAPL", "20251219", 150.0, "CALL", "USD"),
        future_contract("ES", "USD", "20251219"),
        cash_contract("USD.HKD"),
        fund_contract("SPY", "USD"),
        warrant_contract("00700", "HKD", "20251219", 350.0, "CALL"),
    ];
    for contract in contracts {
        assert_eq!(contract.conditional_order_supported, None);
        assert_eq!(contract.available_conditional_order_types, None);
        let wire = serde_json::to_value(&contract).unwrap();
        assert!(wire.get("conditionalOrderSupported").is_none());
        assert!(wire.get("availableConditionalOrderTypes").is_none());
    }
}
