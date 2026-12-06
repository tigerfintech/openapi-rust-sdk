//! Quote 请求结构体（Batch 4）。
//!
//! 所有字段使用 snake_case（与 wire 协议直接对齐），`Option<T>` + `skip_serializing_if` 跳过空值。

use crate::error::TigerError;
use serde::Serialize;

// ============================================================================
// 股票基础查询
// ============================================================================

/// 股票实时报价请求。wire: quote_real_time
#[derive(Debug, Clone, Serialize, Default)]
pub struct BriefRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_hour_trading: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_overnight: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 全量合约代码查询请求。wire: all_symbols / all_symbol_names
#[derive(Debug, Clone, Serialize, Default)]
pub struct SymbolsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_otc: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 交易元数据请求。wire: quote_stock_trade
#[derive(Debug, Clone, Serialize, Default)]
pub struct TradeMetasRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 股票详情请求。wire: stock_detail
#[derive(Debug, Clone, Serialize, Default)]
pub struct StockDetailsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 延时行情请求。wire: quote_delay
#[derive(Debug, Clone, Serialize, Default)]
pub struct DelayedQuoteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 深度报价请求。wire: quote_depth
#[derive(Debug, Clone, Serialize, Default)]
pub struct QuoteDepthRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// K 线查询请求。wire: kline
#[derive(Debug, Clone, Serialize, Default)]
pub struct KlineRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_fundamental: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// K 线分页包装请求（客户端分页）。
#[derive(Debug, Clone, Serialize, Default)]
pub struct KlineByPageRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_size: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 分时请求。wire: timeline
#[derive(Debug, Clone, Serialize, Default)]
pub struct TimelineRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
}

/// 历史分时请求。wire: history_timeline
#[derive(Debug, Clone, Serialize, Default)]
pub struct TimelineHistoryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 逐笔成交请求。wire: trade_tick
#[derive(Debug, Clone, Serialize, Default)]
pub struct TradeTickRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 成交榜单请求。wire: trade_rank
#[derive(Debug, Clone, Serialize, Default)]
pub struct TradeRankRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 做空数据请求。wire: quote_shortable_stocks
#[derive(Debug, Clone, Serialize, Default)]
pub struct ShortInterestRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 经纪商持仓请求。wire: stock_broker
#[derive(Debug, Clone, Serialize, Default)]
pub struct StockBrokerRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 股票基本面请求。wire: stock_fundamental
#[derive(Debug, Clone, Serialize, Default)]
pub struct StockFundamentalRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 股票行业归属请求。wire: stock_industry
#[derive(Debug, Clone, Serialize, Default)]
pub struct StockIndustryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sec_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 行情权限查询请求。wire: get_quote_permission
#[derive(Debug, Clone, Serialize, Default)]
pub struct QuotePermissionRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// K 线配额查询请求。wire: kline_quota
#[derive(Debug, Clone, Serialize, Default)]
pub struct KlineQuotaRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_details: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

// ============================================================================
// 期权扩展
// ============================================================================

/// 期权查询嵌套条目（option_query / option_basic 用）。
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionQueryItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strike: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

/// 期权链查询条目：symbol + expiry（毫秒时间戳）。
///
/// 构造方式：
/// - `OptionChainItem::new("AAPL", 1705622400000)` — 直接传时间戳
/// - `OptionChainItem::from_date("AAPL", "2024-01-19")?` — 日期字符串，按 symbol 推断时区
/// - `OptionChainItem::from_date_tz("AAPL", "2024-01-19", "America/New_York")?` — 指定时区
#[derive(Debug, Clone, Serialize)]
pub struct OptionChainItem {
    pub symbol: String,
    pub expiry: i64,
}

impl OptionChainItem {
    pub fn new(symbol: impl Into<String>, expiry: i64) -> Self {
        Self {
            symbol: symbol.into(),
            expiry,
        }
    }

    pub fn from_date(symbol: impl Into<String>, date: &str) -> Result<Self, TigerError> {
        let symbol = symbol.into();
        let tz = infer_option_timezone(&symbol);
        let expiry = date_to_expiry_ms(date, tz)?;
        Ok(Self { symbol, expiry })
    }

    pub fn from_date_tz(
        symbol: impl Into<String>,
        date: &str,
        timezone: &str,
    ) -> Result<Self, TigerError> {
        let symbol = symbol.into();
        let expiry = date_to_expiry_ms(date, timezone)?;
        Ok(Self { symbol, expiry })
    }
}

/// `{"min": ..., "max": ...}` 范围值（对应 Java `Range<Double>`）。
#[derive(Debug, Clone, Serialize, Default, PartialEq)]
pub struct RangeF64 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}

impl RangeF64 {
    pub fn new(min: f64, max: f64) -> Self {
        Self {
            min: Some(min),
            max: Some(max),
        }
    }
}

/// `{"min": ..., "max": ...}` 范围值（对应 Java `Range<Integer>`）。
#[derive(Debug, Clone, Serialize, Default, PartialEq)]
pub struct RangeI32 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i32>,
}

impl RangeI32 {
    pub fn new(min: i32, max: i32) -> Self {
        Self {
            min: Some(min),
            max: Some(max),
        }
    }
}

/// Greeks 筛选范围（对应 Java `OptionChainFilterModel.Greeks`）。
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionChainFilterGreeks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<RangeF64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamma: Option<RangeF64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vega: Option<RangeF64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theta: Option<RangeF64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rho: Option<RangeF64>,
}

/// 期权链筛选条件（对应 Java `OptionChainFilterModel`）。
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionChainFilter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_the_money: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implied_volatility: Option<RangeF64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_interest: Option<RangeI32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub greeks: Option<OptionChainFilterGreeks>,
}

/// 期权链请求。wire: option_chain (v3.0)
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionChainRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_basic: Option<Vec<OptionChainItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_greek_value: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_filter: Option<OptionChainFilter>,
}

impl OptionChainRequest {
    pub fn new(items: Vec<OptionChainItem>) -> Self {
        Self {
            option_basic: Some(items),
            ..Default::default()
        }
    }
}

/// 期权实时行情查询条目：OCC 已解析字段 + expiry 时间戳。
///
/// 构造方式：
/// - `OptionContractItem::from_occ("AAPL 240119C00150000")?` — OCC 格式，按 symbol 推断时区
/// - `OptionContractItem::from_occ_tz("AAPL 240119C00150000", "America/New_York")?` — 指定时区
/// - `OptionContractItem::new("AAPL", 1705622400000, "CALL", "150.0")` — 直接构造
#[derive(Debug, Clone, Serialize)]
pub struct OptionContractItem {
    pub symbol: String,
    pub expiry: i64,
    pub right: String,
    pub strike: String,
}

impl OptionContractItem {
    pub fn new(
        symbol: impl Into<String>,
        expiry: i64,
        right: impl Into<String>,
        strike: impl Into<String>,
    ) -> Self {
        Self {
            symbol: symbol.into(),
            expiry,
            right: right.into(),
            strike: strike.into(),
        }
    }

    pub fn from_occ(identifier: &str) -> Result<Self, TigerError> {
        let c = parse_occ_identifier(identifier)?;
        let tz = infer_option_timezone(&c.symbol);
        let expiry = date_to_expiry_ms(&c.expiry_date, tz)?;
        Ok(Self {
            symbol: c.symbol,
            expiry,
            right: c.right,
            strike: c.strike,
        })
    }

    pub fn from_occ_tz(identifier: &str, timezone: &str) -> Result<Self, TigerError> {
        let c = parse_occ_identifier(identifier)?;
        let expiry = date_to_expiry_ms(&c.expiry_date, timezone)?;
        Ok(Self {
            symbol: c.symbol,
            expiry,
            right: c.right,
            strike: c.strike,
        })
    }
}

/// 期权实时行情请求。wire: option_brief (v2.0)
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionQuoteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_basic: Option<Vec<OptionContractItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

impl OptionQuoteRequest {
    pub fn new(items: Vec<OptionContractItem>) -> Self {
        Self {
            option_basic: Some(items),
            market: None,
            lang: None,
        }
    }
}

/// 期权 K 线查询条目。
#[derive(Debug, Clone, Serialize)]
pub struct OptionKlineItem {
    pub symbol: String,
    pub expiry: i64,
    pub right: String,
    pub strike: String,
    pub period: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_dir: Option<String>,
    /// Include GTH/CURB minute bars; None preserves the server default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_hour_trading: Option<bool>,
}

impl OptionKlineItem {
    pub fn new(
        symbol: impl Into<String>,
        expiry: i64,
        right: impl Into<String>,
        strike: impl Into<String>,
        period: impl Into<String>,
    ) -> Self {
        Self {
            symbol: symbol.into(),
            expiry,
            right: right.into(),
            strike: strike.into(),
            period: period.into(),
            begin_time: None,
            end_time: None,
            limit: None,
            sort_dir: None,
            with_hour_trading: None,
        }
    }

    pub fn from_occ(identifier: &str, period: impl Into<String>) -> Result<Self, TigerError> {
        let c = parse_occ_identifier(identifier)?;
        let tz = infer_option_timezone(&c.symbol);
        let expiry = date_to_expiry_ms(&c.expiry_date, tz)?;
        Ok(Self {
            symbol: c.symbol,
            expiry,
            right: c.right,
            strike: c.strike,
            period: period.into(),
            begin_time: None,
            end_time: None,
            limit: None,
            sort_dir: None,
            with_hour_trading: None,
        })
    }

    pub fn from_occ_tz(
        identifier: &str,
        period: impl Into<String>,
        timezone: &str,
    ) -> Result<Self, TigerError> {
        let c = parse_occ_identifier(identifier)?;
        let expiry = date_to_expiry_ms(&c.expiry_date, timezone)?;
        Ok(Self {
            symbol: c.symbol,
            expiry,
            right: c.right,
            strike: c.strike,
            period: period.into(),
            begin_time: None,
            end_time: None,
            limit: None,
            sort_dir: None,
            with_hour_trading: None,
        })
    }
}

// ---- 时区推断 & 日期转时间戳 ------------------------------------------------

/// 按 symbol 推断期权到期日时区（与 Java SDK 对齐）。
pub(crate) fn infer_option_timezone(symbol: &str) -> &'static str {
    // HK options: numeric symbols or known HK suffixes
    if symbol.chars().all(|c| c.is_ascii_digit()) || symbol.ends_with(".HK") {
        return "Asia/Hong_Kong";
    }
    // US options: pure ASCII letters (no dot/digit suffix)
    if symbol.chars().all(|c| c.is_ascii_alphabetic()) {
        return "America/New_York";
    }
    "Asia/Shanghai"
}

/// 日期字符串 "YYYY-MM-DD" → 毫秒时间戳，使用指定时区的午夜 00:00:00。
pub(crate) fn date_to_expiry_ms(date: &str, timezone: &str) -> Result<i64, TigerError> {
    use chrono::NaiveDate;
    use chrono_tz::Tz;

    let tz: Tz = timezone
        .parse()
        .map_err(|_| TigerError::Config(format!("unknown timezone: {:?}", timezone)))?;
    let d = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|e| {
        TigerError::Config(format!(
            "invalid date {:?}: expected YYYY-MM-DD: {}",
            date, e
        ))
    })?;
    let dt = d.and_hms_opt(0, 0, 0).unwrap();
    let zdt = dt.and_local_timezone(tz).earliest().ok_or_else(|| {
        TigerError::Config(format!(
            "ambiguous or invalid local time for date {:?} in tz {:?}",
            date, timezone
        ))
    })?;
    Ok(zdt.timestamp_millis())
}

// ---- OCC identifier 解析 ----------------------------------------------------

struct OccContract {
    symbol: String,
    expiry_date: String, // "YYYY-MM-DD"
    right: String,
    strike: String,
}

fn parse_occ_identifier(identifier: &str) -> Result<OccContract, TigerError> {
    let trimmed = identifier.trim();

    // Support two formats:
    // 1. OCC with space(s): "AAPL  260918C00275000" or "AAPL 240119C00150000"
    // 2. HK compact (no space): "TCH.HK260710C00295000" — symbol ends where digits begin
    let (symbol, rest) = if trimmed.contains(' ') {
        // Space-delimited: symbol is everything before first space
        let mut parts = trimmed.splitn(2, ' ');
        let sym = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| TigerError::Config(format!("invalid OCC identifier: {:?}", identifier)))?
            .to_string();
        let rest = parts
            .next()
            .ok_or_else(|| {
                TigerError::Config(format!(
                    "invalid OCC identifier (missing suffix): {:?}",
                    identifier
                ))
            })?
            .trim_start(); // strip OCC padding spaces between symbol and date
        (sym, rest.to_string())
    } else {
        // No space: find where the suffix starts — suffix is always 15 ASCII chars: YYMMDD + C/P + 8 digits
        // Require ASCII so byte-offset slicing is safe (non-ASCII symbols are not valid OCC identifiers)
        if !trimmed.is_ascii() {
            return Err(TigerError::Config(format!(
                "invalid OCC identifier (non-ASCII characters not supported): {:?}",
                identifier
            )));
        }
        if trimmed.len() < 15 {
            return Err(TigerError::Config(format!(
                "invalid OCC identifier (too short): {:?}",
                identifier
            )));
        }
        let suffix_start = trimmed.len() - 15;
        let sym = trimmed[..suffix_start].to_string();
        let rest = trimmed[suffix_start..].to_string();
        (sym, rest)
    };

    if symbol.is_empty() {
        return Err(TigerError::Config(format!(
            "invalid OCC identifier (empty symbol): {:?}",
            identifier
        )));
    }
    if rest.len() < 15 {
        return Err(TigerError::Config(format!(
            "invalid OCC identifier (suffix too short): {:?}",
            identifier
        )));
    }
    // YYMMDD + C/P + 8-digit strike (5 integer + 3 decimal, no dot)
    let date_part = &rest[..6];
    let right_char = &rest[6..7];
    let strike_raw = &rest[7..];
    let year = 2000
        + date_part[..2]
            .parse::<i32>()
            .map_err(|_| TigerError::Config(format!("invalid OCC date: {:?}", identifier)))?;
    let month = date_part[2..4]
        .parse::<u32>()
        .map_err(|_| TigerError::Config(format!("invalid OCC date: {:?}", identifier)))?;
    let day = date_part[4..6]
        .parse::<u32>()
        .map_err(|_| TigerError::Config(format!("invalid OCC date: {:?}", identifier)))?;
    let expiry_date = format!("{:04}-{:02}-{:02}", year, month, day);
    let right = match right_char {
        "C" => "CALL".to_string(),
        "P" => "PUT".to_string(),
        _ => {
            return Err(TigerError::Config(format!(
                "invalid OCC right {:?}: {:?}",
                right_char, identifier
            )))
        }
    };
    let strike_int: u64 = strike_raw
        .parse()
        .map_err(|_| TigerError::Config(format!("invalid OCC strike: {:?}", identifier)))?;
    let strike = occ_strike_to_string(strike_int);
    Ok(OccContract {
        symbol,
        expiry_date,
        right,
        strike,
    })
}

// OCC 8位整数 strike（5整数位 + 3小数位，无小数点）→ 最短精确字符串。
// 例：00150000 → "150.0"，00022500 → "22.5"，00022250 → "22.25"，00310000 → "310.0"
fn occ_strike_to_string(strike_int: u64) -> String {
    let int_part = strike_int / 1000;
    let frac_part = strike_int % 1000;
    if frac_part == 0 {
        format!("{}.0", int_part)
    } else if frac_part % 100 == 0 {
        format!("{}.{}", int_part, frac_part / 100)
    } else if frac_part % 10 == 0 {
        format!("{}.{:02}", int_part, frac_part / 10)
    } else {
        format!("{}.{:03}", int_part, frac_part)
    }
}

/// 期权 K 线请求。wire: option_kline
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionKlineRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_query: Option<Vec<OptionKlineItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 期权逐笔请求。wire: option_trade_tick
///
/// **Wire contract**: 服务端要求的 `biz_content` 是**顶层数组**
/// (`[{symbol, expiry, ...}, ...]`),而不是 `{"contracts": [...]}` object 形式。
/// 这与 Java `BatchApiModel` (`items` 直接 JSON 序列化为顶层数组) 及 Python
/// `MultipleContractParams.to_openapi_dict` 一致。
///
/// 早期版本按 object 形式发送导致
/// `biz param error(failed to parse parameters in 'biz_content')`,
/// 现通过自定义 `Serialize` 让 `biz_content` 直接是 `contracts` 数组的 JSON。
/// `lang` 字段在此路径下被 SDK 忽略 —— 网关本方法无 lang 入参。
#[derive(Debug, Clone, Default)]
pub struct OptionTradeTicksRequest {
    pub contracts: Option<Vec<OptionQueryItem>>,
    /// 保留字段:此接口 biz_content 是顶层数组,lang 无处安放,序列化时会被忽略。
    /// 保留字段让 API 与其他 request 结构体一致,方便调用方使用。
    pub lang: Option<String>,
}

impl Serialize for OptionTradeTicksRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Emit the contracts vector as the top-level JSON value.
        // Empty / missing contracts serializes as `[]` so the server sees a
        // well-formed request even if the caller left it out.
        let empty: Vec<OptionQueryItem> = Vec::new();
        let contracts = self.contracts.as_ref().unwrap_or(&empty);
        contracts.serialize(serializer)
    }
}

/// 期权分时请求。wire: option_timeline
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionTimelineRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_query: Option<Vec<OptionQueryItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 期权盘口请求。wire: option_depth
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionDepthRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option_basic: Option<Vec<OptionQueryItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 港股期权代码列表请求。wire: all_hk_option_symbols
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionSymbolsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 单个 symbol 的期权分析参数（per-symbol period 格式）。
#[derive(Debug, Clone, Serialize, Default)]
pub struct OptionAnalysisSymbol {
    pub symbol: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_volatility_list: Option<bool>,
}

impl OptionAnalysisSymbol {
    pub fn new(symbol: impl Into<String>) -> Self {
        Self {
            symbol: symbol.into(),
            period: None,
            require_volatility_list: None,
        }
    }
    pub fn with_period(symbol: impl Into<String>, period: impl Into<String>) -> Self {
        Self {
            symbol: symbol.into(),
            period: Some(period.into()),
            require_volatility_list: None,
        }
    }
}

/// 期权分析请求。wire: option_analysis
///
/// `symbols` 传字符串数组（统一用 `period` 指定周期）；
/// `symbol_items` 传对象数组（可为每个 symbol 单独指定 period），两者选其一。
#[derive(Debug, Clone, Default)]
pub struct OptionAnalysisRequest {
    pub symbols: Option<Vec<String>>,
    pub symbol_items: Option<Vec<OptionAnalysisSymbol>>,
    pub market: Option<String>,
    pub period: Option<String>,
    pub require_volatility_list: Option<bool>,
    pub lang: Option<String>,
}

impl serde::Serialize for OptionAnalysisRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(None)?;
        // symbols: prefer symbol_items (object array) over symbols (string array)
        if let Some(ref items) = self.symbol_items {
            map.serialize_entry("symbols", items)?;
        } else if let Some(ref syms) = self.symbols {
            map.serialize_entry("symbols", syms)?;
        }
        if let Some(ref v) = self.market {
            map.serialize_entry("market", v)?;
        }
        if let Some(ref v) = self.period {
            map.serialize_entry("period", v)?;
        }
        if let Some(v) = self.require_volatility_list {
            map.serialize_entry("require_volatility_list", &v)?;
        }
        if let Some(ref v) = self.lang {
            map.serialize_entry("lang", v)?;
        }
        map.end()
    }
}

// ============================================================================
// 期货扩展
// ============================================================================

/// 期货实时行情请求。wire: future_real_time_quote
#[derive(Debug, Clone, Serialize, Default)]
pub struct FutureRealTimeQuoteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 按 contract_code 查询期货合约请求。wire: future_contract_by_contract_code / future_current_contract
#[derive(Debug, Clone, Serialize, Default)]
pub struct FutureContractSingleRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_code: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub contract_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 查询所有期货合约请求。wire: future_contracts
#[derive(Debug, Clone, Serialize, Default)]
pub struct AllFutureContractsRequest {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub contract_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 连续主力合约请求。wire: future_continuous_contracts
#[derive(Debug, Clone, Serialize, Default)]
pub struct FutureContinuousContractsRequest {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub contract_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 主力合约历史请求。wire: future_main_contract
#[derive(Debug, Clone, Serialize, Default)]
pub struct FutureHistoryMainContractRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 期货 K 线请求（含索引分页）。wire: future_kline
#[derive(Debug, Clone, Serialize, Default)]
pub struct FutureKlineRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 期货 K 线分页包装请求（客户端分页）。
#[derive(Debug, Clone, Serialize, Default)]
pub struct FutureKlineByPageRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_size: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 期货逐笔请求。wire: future_tick (API version 3.0)
#[derive(Debug, Clone, Serialize, Default)]
pub struct FutureTradeTicksRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_index: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 期货盘口请求。wire: future_depth
#[derive(Debug, Clone, Serialize, Default)]
pub struct FutureDepthRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 期货交易时段请求。wire: future_trading_date
#[derive(Debug, Clone, Serialize, Default)]
pub struct FutureTradingTimesRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trading_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

// ============================================================================
// 基金 / 窝轮 / 行业 / 财务 / 日历 / 其他
// ============================================================================

/// 基金代码列表请求。wire: fund_all_symbols
#[derive(Debug, Clone, Serialize, Default)]
pub struct FundSymbolsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 基金合约请求。wire: fund_contracts
#[derive(Debug, Clone, Serialize, Default)]
pub struct FundContractsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 基金实时净值请求。wire: fund_quote
#[derive(Debug, Clone, Serialize, Default)]
pub struct FundQuoteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 基金历史净值请求。wire: fund_history_quote
#[derive(Debug, Clone, Serialize, Default)]
pub struct FundHistoryQuoteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 权证行情请求。wire: warrant_briefs
#[derive(Debug, Clone, Serialize, Default)]
pub struct WarrantQuoteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 窝轮筛选请求。wire: warrant_filter
#[derive(Debug, Clone, Serialize, Default)]
pub struct WarrantFilterRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_field_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_ym: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 行业列表请求。wire: industry_list
#[derive(Debug, Clone, Serialize, Default)]
pub struct IndustryListRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_level: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 行业下股票列表请求。wire: industry_stock_list
#[derive(Debug, Clone, Serialize, Default)]
pub struct IndustryStocksRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 财报币种请求。wire: financial_currency
#[derive(Debug, Clone, Serialize, Default)]
pub struct FinancialCurrencyRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 汇率请求。wire: financial_exchange_rate
#[derive(Debug, Clone, Serialize, Default)]
pub struct FinancialExchangeRateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_list: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 交易日历请求。wire: trading_calendar
#[derive(Debug, Clone, Serialize, Default)]
pub struct TradingCalendarRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 扫描器标签请求。wire: market_scanner_tags
/// 注意 wire 字段名是 `multi_tag_field_list`（不是 `multi_tags_fields`）。
#[derive(Debug, Clone, Serialize, Default)]
pub struct MarketScannerTagsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market: Option<String>,
    #[serde(
        rename = "multi_tag_field_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub multi_tags_fields: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// 隔夜行情请求。wire: quote_overnight
#[derive(Debug, Clone, Serialize, Default)]
pub struct QuoteOvernightRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_json<T: Serialize>(v: &T) -> serde_json::Value {
        serde_json::to_value(v).unwrap()
    }

    // ── Default serialization: all-None fields must be skipped → "{}" ──

    #[test]
    fn test_default_requests_serialize_to_empty_object() {
        assert_eq!(to_json(&BriefRequest::default()), serde_json::json!({}));
        assert_eq!(to_json(&SymbolsRequest::default()), serde_json::json!({}));
        assert_eq!(to_json(&KlineRequest::default()), serde_json::json!({}));
        assert_eq!(
            to_json(&QuoteDepthRequest::default()),
            serde_json::json!({})
        );
        assert_eq!(
            to_json(&OptionChainRequest::default()),
            serde_json::json!({})
        );
        assert_eq!(
            to_json(&OptionQuoteRequest::default()),
            serde_json::json!({})
        );
        assert_eq!(
            to_json(&OptionKlineRequest::default()),
            serde_json::json!({})
        );
        assert_eq!(
            to_json(&FutureKlineRequest::default()),
            serde_json::json!({})
        );
        assert_eq!(
            to_json(&QuoteOvernightRequest::default()),
            serde_json::json!({})
        );
    }

    // ── Field name assertions (snake_case wire format) ──

    #[test]
    fn test_brief_request_field_names() {
        assert!(to_json(&BriefRequest::default())
            .get("include_overnight")
            .is_none());
        let req = BriefRequest {
            symbols: Some(vec!["AAPL".into()]),
            include_hour_trading: Some(true),
            include_overnight: Some(false),
            sec_type: Some("STK".into()),
            lang: Some("en_US".into()),
        };
        let j = to_json(&req);
        assert_eq!(j["symbols"][0], "AAPL");
        assert_eq!(j["include_hour_trading"], true);
        assert_eq!(j["include_overnight"], false);
        assert_eq!(
            to_json(&BriefRequest {
                include_overnight: Some(true),
                ..Default::default()
            })["include_overnight"],
            true
        );
        assert_eq!(j["sec_type"], "STK");
        assert_eq!(j["lang"], "en_US");
    }

    #[test]
    fn test_kline_request_field_names() {
        let req = KlineRequest {
            symbols: Some(vec!["AAPL".into()]),
            period: Some("day".into()),
            right: Some("br".into()),
            begin_time: Some(1000),
            end_time: Some(2000),
            limit: Some(100),
            begin_index: Some(0),
            end_index: Some(10),
            with_fundamental: Some(true),
            sec_type: Some("STK".into()),
            ..Default::default()
        };
        let j = to_json(&req);
        assert_eq!(j["period"], "day");
        assert_eq!(j["right"], "br");
        assert_eq!(j["begin_time"], 1000);
        assert_eq!(j["end_time"], 2000);
        assert_eq!(j["limit"], 100);
        assert_eq!(j["begin_index"], 0);
        assert_eq!(j["end_index"], 10);
        assert_eq!(j["with_fundamental"], true);
        assert_eq!(j["sec_type"], "STK");
    }

    #[test]
    fn test_quote_depth_request_field_names() {
        let req = QuoteDepthRequest {
            symbols: Some(vec!["AAPL".into()]),
            market: Some("US".into()),
            trade_session: Some("regular".into()),
            lang: Some("en_US".into()),
        };
        let j = to_json(&req);
        assert_eq!(j["market"], "US");
        assert_eq!(j["trade_session"], "regular");
    }

    // ── Nested constructors ──

    #[test]
    fn test_option_chain_request_new() {
        let item = OptionChainItem::new("AAPL", 1705622400000);
        let req = OptionChainRequest::new(vec![item]);
        let j = to_json(&req);
        assert_eq!(j["option_basic"][0]["symbol"], "AAPL");
        assert_eq!(j["option_basic"][0]["expiry"], 1705622400000i64);
    }

    #[test]
    fn test_option_quote_request_new() {
        let item = OptionContractItem::new("AAPL", 1705622400000, "CALL", "150.0");
        let req = OptionQuoteRequest::new(vec![item]);
        let j = to_json(&req);
        assert_eq!(j["option_basic"][0]["symbol"], "AAPL");
        assert_eq!(j["option_basic"][0]["right"], "CALL");
        assert_eq!(j["option_basic"][0]["strike"], "150.0");
    }

    #[test]
    fn test_option_kline_item_new() {
        let item = OptionKlineItem::new("AAPL", 1705622400000, "CALL", "150.0", "day");
        let j = to_json(&item);
        assert_eq!(j["symbol"], "AAPL");
        assert_eq!(j["right"], "CALL");
        assert_eq!(j["strike"], "150.0");
        assert_eq!(j["period"], "day");
        // optional fields are absent
        assert!(j.get("begin_time").is_none());
        assert!(j.get("sort_dir").is_none());
    }

    // ── Range helpers ──

    #[test]
    fn test_range_f64_new() {
        let r = RangeF64::new(0.5, 1.5);
        let j = to_json(&r);
        assert_eq!(j["min"], 0.5);
        assert_eq!(j["max"], 1.5);
    }

    #[test]
    fn test_range_i32_new() {
        let r = RangeI32::new(10, 100);
        let j = to_json(&r);
        assert_eq!(j["min"], 10);
        assert_eq!(j["max"], 100);
    }

    #[test]
    fn test_range_f64_default_empty() {
        assert_eq!(to_json(&RangeF64::default()), serde_json::json!({}));
    }

    // ── OptionAnalysisSymbol ──

    #[test]
    fn test_option_analysis_symbol_new() {
        let s = OptionAnalysisSymbol::new("AAPL");
        assert_eq!(s.symbol, "AAPL");
        assert!(s.period.is_none());
    }

    #[test]
    fn test_option_analysis_symbol_with_period() {
        let s = OptionAnalysisSymbol::with_period("AAPL", "52week");
        assert_eq!(s.symbol, "AAPL");
        assert_eq!(s.period, Some("52week".to_string()));
    }

    // ── OptionAnalysisRequest custom Serialize ──

    #[test]
    fn test_option_analysis_request_with_symbols() {
        let req = OptionAnalysisRequest {
            symbols: Some(vec!["AAPL".into()]),
            period: Some("52week".into()),
            market: Some("US".into()),
            ..Default::default()
        };
        let j = to_json(&req);
        assert_eq!(j["symbols"][0], "AAPL");
        assert_eq!(j["period"], "52week");
        assert_eq!(j["market"], "US");
    }

    #[test]
    fn test_option_analysis_request_with_symbol_items_prefers_items() {
        // When symbol_items is set, it takes precedence over symbols (object array).
        let req = OptionAnalysisRequest {
            symbols: Some(vec!["IGNORED".into()]),
            symbol_items: Some(vec![OptionAnalysisSymbol::with_period("AAPL", "52week")]),
            ..Default::default()
        };
        let j = to_json(&req);
        // symbol_items wins → "symbols" is an array of objects
        assert_eq!(j["symbols"][0]["symbol"], "AAPL");
        assert_eq!(j["symbols"][0]["period"], "52week");
    }

    #[test]
    fn test_option_analysis_request_require_volatility_list() {
        let req = OptionAnalysisRequest {
            symbols: Some(vec!["AAPL".into()]),
            require_volatility_list: Some(true),
            ..Default::default()
        };
        let j = to_json(&req);
        assert_eq!(j["require_volatility_list"], true);
    }

    #[test]
    fn test_option_analysis_request_empty_no_fields() {
        let req = OptionAnalysisRequest::default();
        let j = to_json(&req);
        // No symbols, no symbol_items → "symbols" key absent
        assert!(j.get("symbols").is_none());
        assert!(j.get("market").is_none());
    }

    // ── OCC identifier parsing ──

    #[test]
    fn test_option_chain_item_from_date_us() {
        // AAPL 240119C00150000 → AAPL, 2024-01-19 (US/Eastern inferred)
        let item = OptionChainItem::from_date("AAPL", "2024-01-19").unwrap();
        assert_eq!(item.symbol, "AAPL");
        assert!(item.expiry > 0);
    }

    #[test]
    fn test_option_chain_item_from_date_tz() {
        let item = OptionChainItem::from_date_tz("AAPL", "2024-01-19", "America/New_York").unwrap();
        assert_eq!(item.symbol, "AAPL");
        assert!(item.expiry > 0);
    }

    #[test]
    fn test_option_chain_item_from_date_invalid() {
        assert!(OptionChainItem::from_date("AAPL", "not-a-date").is_err());
    }

    #[test]
    fn test_option_chain_item_from_date_unknown_tz() {
        assert!(OptionChainItem::from_date_tz("AAPL", "2024-01-19", "Mars/Olympus").is_err());
    }

    #[test]
    fn test_option_contract_item_from_occ() {
        let item = OptionContractItem::from_occ("AAPL 240119C00150000").unwrap();
        assert_eq!(item.symbol, "AAPL");
        assert_eq!(item.right, "CALL");
        assert_eq!(item.strike, "150.0");
    }

    #[test]
    fn test_option_contract_item_from_occ_put() {
        let item = OptionContractItem::from_occ("AAPL 240119P00022500").unwrap();
        assert_eq!(item.right, "PUT");
        assert_eq!(item.strike, "22.5");
    }

    #[test]
    fn test_option_kline_item_from_occ() {
        let item = OptionKlineItem::from_occ("AAPL 240119C00150000", "day").unwrap();
        assert_eq!(item.symbol, "AAPL");
        assert_eq!(item.right, "CALL");
        assert_eq!(item.period, "day");
    }

    // ── infer_option_timezone ──

    #[test]
    fn test_infer_option_timezone_us() {
        assert_eq!(infer_option_timezone("AAPL"), "America/New_York");
    }

    #[test]
    fn test_infer_option_timezone_hk_digits() {
        assert_eq!(infer_option_timezone("700"), "Asia/Hong_Kong");
    }

    #[test]
    fn test_infer_option_timezone_hk_suffix() {
        assert_eq!(infer_option_timezone("TCH.HK"), "Asia/Hong_Kong");
    }

    #[test]
    fn test_infer_option_timezone_fallback() {
        // Symbol with mixed alpha+digits (not pure digit, not pure alpha, not .HK)
        // → default Shanghai
        assert_eq!(infer_option_timezone("ABC123"), "Asia/Shanghai");
    }

    // ── date_to_expiry_ms ──

    #[test]
    fn test_date_to_expiry_ms_valid() {
        let ms = date_to_expiry_ms("2024-01-19", "America/New_York").unwrap();
        assert!(ms > 0);
    }

    #[test]
    fn test_date_to_expiry_ms_invalid_date() {
        assert!(date_to_expiry_ms("not-a-date", "America/New_York").is_err());
    }

    #[test]
    fn test_date_to_expiry_ms_unknown_timezone() {
        assert!(date_to_expiry_ms("2024-01-19", "Mars/Olympus").is_err());
    }
}
