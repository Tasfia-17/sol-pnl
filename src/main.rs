// Wave 2 - sig sweep
// Divide gap into 16 parallel slot-range windows
// Fire all as signatures mode, limit=1000
// Maps the entire gap in 1 RTT with 16 parallel calls
// 16 windows chosen as empirical sweet spot: enough parallelism,
// not so many that empty windows waste credits on sparse wallets

const N_PROBES: u64 = 16;
const SIG_LIMIT: u64 = 1000;

fn divide_gap(start: u64, end: u64) -> Vec<(u64, u64)> {
    let size = end.saturating_sub(start);
    let chunk = (size / N_PROBES).max(1);
    (0..N_PROBES).map(|i| {
        let s = start + i * chunk;
        let e = if i == N_PROBES - 1 { end } else { s + chunk - 1 };
        (s, e)
    }).collect()
}

fn main() { println!("sig sweep stub"); }
