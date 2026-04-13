use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize, Clone)]
pub struct Tx {
    pub slot: u64,
    #[serde(rename = "transactionIndex", default)]
    pub tx_index: u64,
    #[serde(rename = "blockTime")]
    pub block_time: Option<i64>,
    pub transaction: Option<TxBody>,
    pub meta: Option<Meta>,
    pub signature: Option<String>,
    pub err: Option<Value>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct TxBody {
    pub signatures: Option<Vec<String>>,
    pub message: Option<Msg>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Msg {
    #[serde(rename = "accountKeys", default)]
    pub account_keys: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Meta {
    pub err: Option<Value>,
    #[serde(rename = "preBalances", default)]
    pub pre: Vec<u64>,
    #[serde(rename = "postBalances", default)]
    pub post: Vec<u64>,
    #[serde(rename = "loadedAddresses")]
    pub loaded: Option<Loaded>,
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct Loaded {
    #[serde(default)]
    pub writable: Vec<String>,
    #[serde(default)]
    pub readonly: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Resp {
    pub result: Option<Page>,
    pub error: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct Page {
    pub data: Vec<Tx>,
    #[serde(rename = "paginationToken")]
    pub next: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Point {
    pub slot: u64,
    pub tx_index: u64,
    pub block_time: Option<i64>,
    pub signature: String,
    pub pre_lamports: u64,
    pub post_lamports: u64,
    pub delta_lamports: i64,
    pub succeeded: bool,
}

#[derive(Debug, Serialize)]
pub struct Output {
    pub address: String,
    pub wall_ms: u64,
    pub rpc_calls: u64,
    pub txs_discovered: u64,
    pub balance_curve: Vec<Point>,
    pub initial_lamports: u64,
    pub final_lamports: u64,
    pub pnl_lamports: i64,
    pub pnl_sol: f64,
}
