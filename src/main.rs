// Wave 1: fire asc + desc boundary probes simultaneously
// Both use transactionDetails:full, limit=100
// Sparse wallets: pages overlap -> done in 1 RTT, 2 calls
// Balance-continuity oracle: if asc.last.postBal == desc.last.preBal -> done in 1 RTT, 2 calls

use std::{collections::HashSet, sync::Arc, time::{Duration, Instant}};
use anyhow::{bail, Result};
use clap::Parser;
use futures::{stream::FuturesUnordered, StreamExt};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::Semaphore;

const FULL_LIMIT: u64 = 100;
const SIG_LIMIT: u64 = 1000;
const MAX_CONCURRENCY: usize = 48;

fn main() { println!("wave 1 stub"); }
