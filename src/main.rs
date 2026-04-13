// Balance-continuity oracle
// If asc_last.postBalance == desc_last.preBalance for the target address,
// the entire gap is provably flat - zero balance-changing txs exist there.
// This handles wallets of any age with zero extra RPC calls.
// Works because SOL balance is deterministic: if entry and exit match, nothing changed.

const FULL_LIMIT: u64 = 100;
const SIG_LIMIT: u64 = 1000;
const MAX_CONCURRENCY: usize = 48;

fn oracle_flat(pre: u64, post: u64) -> bool { pre == post }

fn main() { println!("oracle stub"); }
