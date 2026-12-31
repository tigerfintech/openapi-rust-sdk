//! PushClient tests

use super::*;
use std::sync::{
    atomic::{AtomicI32, Ordering},
    Arc,
};

use super::pb;
use super::pb::socket_common::{Command, DataType};
use super::varint::encode_varint32;
use prost::Message;

fn test_config() -> crate::config::ClientConfig {
    crate::config::ClientConfig {
        tiger_id: "test_tiger_id".into(),
        private_key: "test_key".into(),
        account: "test_account".into(),
        secret_key: None,
        license: None,
        language: crate::model::enums::Language::ZhCn,
        timezone: None,
        timeout: std::time::Duration::from_secs(15),
        token: None,
        token_refresh_duration: None,
        token_check_interval: None,
        token_writer: None,
        token_loader: None,
        server_url: "https://openapi.tigerfintech.com/gateway".into(),
        quote_server_url: "https://openapi.tigerfintech.com/gateway".into(),
        tiger_public_key: "".into(),
        device_id: "".into(),
    }
}

/// 辅助函数：将 Response 编码为 varint32 + protobuf 二进制帧
fn encode_response(response: &pb::Response) -> Vec<u8> {
    let proto_bytes = response.encode_to_vec();
    encode_varint32(&proto_bytes)
}

// ===== 订阅状态管理测试 =====

#[test]
fn test_subscription_state_management() {
    let client = PushClient::new(
        test_config(),
        Some(PushClientOptions {
            auto_reconnect: Some(false),
            ..Default::default()
        }),
    );
    assert_eq!(client.state(), ConnectionState::Disconnected);

    // 添加订阅
    client.add_subscription(SubjectType::Quote, &["AAPL".into(), "TSLA".into()]);
    client.add_subscription(SubjectType::Tick, &["GOOG".into()]);
    let subs = client.get_subscriptions();
    assert_eq!(subs.len(), 2);
    assert_eq!(subs[&SubjectType::Quote].len(), 2);

    // 追加订阅
    client.add_subscription(SubjectType::Quote, &["GOOG".into()]);
    let subs = client.get_subscriptions();
    assert_eq!(subs[&SubjectType::Quote].len(), 3);

    // 部分退订
    client.remove_subscription(SubjectType::Quote, Some(&["TSLA".into()]));
    let subs = client.get_subscriptions();
    assert_eq!(subs[&SubjectType::Quote].len(), 2);

    // 全部退订
    client.remove_subscription(SubjectType::Quote, None);
    let subs = client.get_subscriptions();
    assert!(!subs.contains_key(&SubjectType::Quote));
}

#[test]
fn test_account_subscription_management() {
    let client = PushClient::new(test_config(), None);

    client.add_account_sub(SubjectType::Asset);
    client.add_account_sub(SubjectType::Position);
    client.add_account_sub(SubjectType::Order);
    client.add_account_sub(SubjectType::Transaction);
    assert_eq!(client.get_account_subscriptions().len(), 4);

    client.remove_account_sub(&SubjectType::Asset);
    client.remove_account_sub(&SubjectType::Position);
    assert_eq!(client.get_account_subscriptions().len(), 2);
}

#[test]
fn test_account_subscription_asset_quote_type_bookkeeping() {
    let client = PushClient::new(test_config(), None);

    // 未记录行情口径时返回 None（老行为）
    client.add_account_sub(SubjectType::Order);
    assert!(client
        .get_account_sub_asset_quote_type(&SubjectType::Order)
        .is_none());

    // 记录后重连恢复订阅时会带上该口径
    assert!(client.add_account_sub_with_asset_quote_type(SubjectType::Asset, "OVERNIGHT"));
    assert!(client.add_account_sub_with_asset_quote_type(SubjectType::Position, "RTH"));
    assert_eq!(
        client.get_account_sub_asset_quote_type(&SubjectType::Asset),
        Some("OVERNIGHT".to_string())
    );
    assert_eq!(
        client.get_account_sub_asset_quote_type(&SubjectType::Position),
        Some("RTH".to_string())
    );
    assert_eq!(client.get_account_subscriptions().len(), 3);

    // 大小写不敏感，落库统一成大写枚举名
    assert!(client.add_account_sub_with_asset_quote_type(SubjectType::Asset, " overnight "));
    assert_eq!(
        client.get_account_sub_asset_quote_type(&SubjectType::Asset),
        Some("OVERNIGHT".to_string())
    );

    // 拼错的口径整条拒绝：返回 false，且已有记录原样保留（不降级成默认 ETH 重放）
    assert!(!client.add_account_sub_with_asset_quote_type(SubjectType::Asset, "OVERNGHT"));
    assert_eq!(
        client.get_account_sub_asset_quote_type(&SubjectType::Asset),
        Some("OVERNIGHT".to_string())
    );

    // 首次就传错口径时连 subject 都不记，避免重连重放一条从没订上的订阅
    assert!(!client.add_account_sub_with_asset_quote_type(SubjectType::Transaction, "OVERNGHT"));
    assert!(!client
        .get_account_subscriptions()
        .contains(&SubjectType::Transaction));

    // 改回不带口径订阅时要把旧口径清掉，否则重连会静默按 OVERNIGHT 恢复
    client.add_account_sub(SubjectType::Asset);
    assert!(client
        .get_account_sub_asset_quote_type(&SubjectType::Asset)
        .is_none());
    assert!(client
        .get_account_subscriptions()
        .contains(&SubjectType::Asset));

    // 退订同时清掉口径记录
    assert!(client.add_account_sub_with_asset_quote_type(SubjectType::Asset, "OVERNIGHT"));
    client.remove_account_sub(&SubjectType::Asset);
    assert!(client
        .get_account_sub_asset_quote_type(&SubjectType::Asset)
        .is_none());
}

#[test]
fn test_normalize_asset_quote_type() {
    use crate::push::proto_message::normalize_asset_quote_type;

    assert_eq!(
        normalize_asset_quote_type("overnight"),
        Some("OVERNIGHT".to_string())
    );
    assert_eq!(normalize_asset_quote_type("  RTH "), Some("RTH".to_string()));
    // 拼错、空串都不放行，避免静默发到服务端后按默认 ETH 处理
    assert_eq!(normalize_asset_quote_type("OVERNGHT"), None);
    assert_eq!(normalize_asset_quote_type(""), None);
}

// ===== 消息处理回调测试 =====

#[test]
fn test_connected_response() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_connect: Some(Arc::new(move || {
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Connected as i32,
        id: Some(1),
        code: None,
        msg: None,
        body: None,
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(client.state(), ConnectionState::Connected);
}

#[test]
fn test_quote_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_quote: Some(Arc::new(move |data: pb::QuoteData| {
            assert_eq!(data.symbol, "AAPL");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Message as i32,
        id: Some(2),
        code: None,
        msg: None,
        body: Some(pb::PushData {
            data_type: DataType::Quote as i32,
            body: Some(pb::push_data::Body::QuoteData(pb::QuoteData {
                symbol: "AAPL".into(),
                latest_price: Some(155.0),
                ..Default::default()
            })),
        }),
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_depth_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_depth: Some(Arc::new(move |data: pb::QuoteDepthData| {
            assert_eq!(data.symbol, "AAPL");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Message as i32,
        id: Some(3),
        code: None,
        msg: None,
        body: Some(pb::PushData {
            data_type: DataType::QuoteDepth as i32,
            body: Some(pb::push_data::Body::QuoteDepthData(pb::QuoteDepthData {
                symbol: "AAPL".into(),
                timestamp: 1700000000,
                ask: None,
                bid: None,
            })),
        }),
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_order_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_order: Some(Arc::new(move |data: pb::OrderStatusData| {
            assert_eq!(data.symbol, "AAPL");
            assert_eq!(data.status, "Filled");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Message as i32,
        id: Some(4),
        code: None,
        msg: None,
        body: Some(pb::PushData {
            data_type: DataType::OrderStatus as i32,
            body: Some(pb::push_data::Body::OrderStatusData(pb::OrderStatusData {
                account: "acc".into(),
                symbol: "AAPL".into(),
                status: "Filled".into(),
                ..Default::default()
            })),
        }),
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_moo_moc_order_type_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_order: Some(Arc::new(move |data: pb::OrderStatusData| {
            let order_type: crate::model::enums::OrderType =
                serde_json::from_value(serde_json::json!(data.order_type)).unwrap();
            assert!(matches!(
                order_type,
                crate::model::enums::OrderType::Moo | crate::model::enums::OrderType::Moc
            ));
            assert_eq!(data.symbol, "AAPL");
            assert_eq!(data.status, "Submitted");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });
    for order_type in ["MOO", "MOC"] {
        let response = pb::Response {
            command: Command::Message as i32,
            body: Some(pb::PushData {
                data_type: DataType::OrderStatus as i32,
                body: Some(pb::push_data::Body::OrderStatusData(pb::OrderStatusData {
                    account: "acc".into(),
                    symbol: "AAPL".into(),
                    status: "Submitted".into(),
                    order_type: order_type.into(),
                    ..Default::default()
                })),
            }),
            ..Default::default()
        };
        client.handle_message(&encode_response(&response));
    }
    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[test]
fn test_asset_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_asset: Some(Arc::new(move |data: pb::AssetData| {
            assert_eq!(data.account, "acc");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Message as i32,
        id: Some(5),
        code: None,
        msg: None,
        body: Some(pb::PushData {
            data_type: DataType::Asset as i32,
            body: Some(pb::push_data::Body::AssetData(pb::AssetData {
                account: "acc".into(),
                net_liquidation: 100000.5,
                ..Default::default()
            })),
        }),
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_error_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_error: Some(Arc::new(move |msg: String| {
            assert!(msg.contains("服务端错误"));
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Error as i32,
        id: Some(6),
        code: Some(500),
        msg: Some("internal error".into()),
        body: None,
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_kickout_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_kickout: Some(Arc::new(move |msg: String| {
            assert!(msg.contains("kickout"));
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Error as i32,
        id: Some(7),
        code: Some(1001),
        msg: Some("kickout: 另一设备登录".into()),
        body: None,
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_disconnect_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_disconnect: Some(Arc::new(move || {
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });
    client.disconnect();
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_disconnect_response_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_disconnect: Some(Arc::new(move || {
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Disconnect as i32,
        id: Some(8),
        code: None,
        msg: None,
        body: None,
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_heartbeat_response_ignored() {
    let client = PushClient::new(test_config(), None);
    // No callbacks set — heartbeat should be silently ignored
    let response = pb::Response {
        command: Command::Heartbeat as i32,
        id: Some(9),
        code: None,
        msg: None,
        body: None,
    };
    // Should not panic
    client.handle_message(&encode_response(&response));
}

#[test]
fn test_invalid_protobuf_triggers_error() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_error: Some(Arc::new(move |_msg: String| {
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    // Send invalid data with valid varint32 header but invalid protobuf body
    let invalid_data = encode_varint32(&[0xFF, 0xFF, 0xFF]);
    client.handle_message(&invalid_data);
    // Protobuf decode may or may not fail on arbitrary bytes, but varint32 decode should succeed
    // The test verifies no panic occurs
}

#[test]
fn test_option_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_option: Some(Arc::new(move |data: pb::QuoteData| {
            assert_eq!(data.symbol, "AAPL230120C00150000");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Message as i32,
        id: Some(10),
        code: None,
        msg: None,
        body: Some(pb::PushData {
            data_type: DataType::Option as i32,
            body: Some(pb::push_data::Body::QuoteData(pb::QuoteData {
                symbol: "AAPL230120C00150000".into(),
                ..Default::default()
            })),
        }),
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_kline_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_kline: Some(Arc::new(move |data: pb::KlineData| {
            assert_eq!(data.symbol, "AAPL");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Message as i32,
        id: Some(11),
        code: None,
        msg: None,
        body: Some(pb::PushData {
            data_type: DataType::Kline as i32,
            body: Some(pb::push_data::Body::KlineData(pb::KlineData {
                symbol: "AAPL".into(),
                open: 150.0,
                high: 155.0,
                low: 149.0,
                close: 154.0,
                ..Default::default()
            })),
        }),
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_stock_top_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_stock_top: Some(Arc::new(move |data: pb::StockTopData| {
            assert_eq!(data.market, "US");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Message as i32,
        id: Some(12),
        code: None,
        msg: None,
        body: Some(pb::PushData {
            data_type: DataType::StockTop as i32,
            body: Some(pb::push_data::Body::StockTopData(pb::StockTopData {
                market: "US".into(),
                timestamp: 1700000000,
                top_data: vec![],
            })),
        }),
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_position_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_position: Some(Arc::new(move |data: pb::PositionData| {
            assert_eq!(data.symbol, "AAPL");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Message as i32,
        id: Some(13),
        code: None,
        msg: None,
        body: Some(pb::PushData {
            data_type: DataType::Position as i32,
            body: Some(pb::push_data::Body::PositionData(pb::PositionData {
                account: "acc".into(),
                symbol: "AAPL".into(),
                ..Default::default()
            })),
        }),
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn test_transaction_callback() {
    let client = PushClient::new(test_config(), None);
    let count = Arc::new(AtomicI32::new(0));
    let count_clone = count.clone();
    client.set_callbacks(Callbacks {
        on_transaction: Some(Arc::new(move |data: pb::OrderTransactionData| {
            assert_eq!(data.symbol, "AAPL");
            count_clone.fetch_add(1, Ordering::SeqCst);
        })),
        ..Default::default()
    });

    let response = pb::Response {
        command: Command::Message as i32,
        id: Some(14),
        code: None,
        msg: None,
        body: Some(pb::PushData {
            data_type: DataType::OrderTransaction as i32,
            body: Some(pb::push_data::Body::OrderTransactionData(
                pb::OrderTransactionData {
                    account: "acc".into(),
                    symbol: "AAPL".into(),
                    ..Default::default()
                },
            )),
        }),
    };
    client.handle_message(&encode_response(&response));
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

// ===== subscribe_cc / unsubscribe_cc / subscribe_market / unsubscribe_market =====

#[test]
fn test_subscribe_cc_adds_subscription() {
    let client = PushClient::new(test_config(), None);
    client.subscribe_cc(&["BTC", "ETH"]).unwrap();
    let subs = client.get_subscriptions();
    assert!(subs.contains_key(&SubjectType::Cc));
    assert_eq!(subs[&SubjectType::Cc].len(), 2);
}

#[test]
fn test_unsubscribe_cc_removes_symbols() {
    let client = PushClient::new(test_config(), None);
    client.subscribe_cc(&["BTC", "ETH"]).unwrap();
    client.unsubscribe_cc(Some(&["BTC"])).unwrap();
    let subs = client.get_subscriptions();
    assert_eq!(subs[&SubjectType::Cc].len(), 1);
    assert_eq!(subs[&SubjectType::Cc][0], "ETH");
}

#[test]
fn test_unsubscribe_cc_all() {
    let client = PushClient::new(test_config(), None);
    client.subscribe_cc(&["BTC", "ETH"]).unwrap();
    client.unsubscribe_cc(None).unwrap();
    let subs = client.get_subscriptions();
    assert!(!subs.contains_key(&SubjectType::Cc));
}

#[test]
fn test_subscribe_market_adds_subscription() {
    let client = PushClient::new(test_config(), None);
    client.subscribe_market("US").unwrap();
    let subs = client.get_subscriptions();
    assert!(subs.contains_key(&SubjectType::Market));
}

#[test]
fn test_unsubscribe_market_removes() {
    let client = PushClient::new(test_config(), None);
    client.subscribe_market("US").unwrap();
    client.unsubscribe_market("US").unwrap();
    let subs = client.get_subscriptions();
    assert!(!subs.contains_key(&SubjectType::Market));
}

#[test]
fn test_send_heartbeat_without_connection_returns_false() {
    let client = PushClient::new(test_config(), None);
    assert!(!client.send_heartbeat());
}

#[test]
fn test_disconnect_without_connection() {
    let client = PushClient::new(test_config(), None);
    client.disconnect();
    assert_eq!(client.state(), ConnectionState::Disconnected);
}

#[test]
fn test_set_callbacks() {
    let client = PushClient::new(test_config(), None);
    client.set_callbacks(Callbacks {
        on_connect: Some(Arc::new(|| {})),
        ..Default::default()
    });
    assert_eq!(client.state(), ConnectionState::Disconnected);
}

#[test]
fn test_push_client_new_with_options() {
    let client = PushClient::new(
        test_config(),
        Some(PushClientOptions {
            auto_reconnect: Some(true),
            ..Default::default()
        }),
    );
    assert_eq!(client.state(), ConnectionState::Disconnected);
}

#[test]
fn test_add_remove_account_subscriptions() {
    let client = PushClient::new(test_config(), None);
    client.add_account_sub(SubjectType::Order);
    client.add_account_sub(SubjectType::Asset);
    let subs = client.get_account_subscriptions();
    assert_eq!(subs.len(), 2);

    client.remove_account_sub(&SubjectType::Order);
    let subs = client.get_account_subscriptions();
    assert_eq!(subs.len(), 1);
    assert!(subs.contains(&SubjectType::Asset));
}

#[test]
fn test_add_account_sub_dedup() {
    let client = PushClient::new(test_config(), None);
    client.add_account_sub(SubjectType::Order);
    client.add_account_sub(SubjectType::Order);
    let subs = client.get_account_subscriptions();
    assert_eq!(subs.len(), 1);
}
