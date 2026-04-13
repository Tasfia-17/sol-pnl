// Real pagination token construction
// paginationToken format: "slot:transactionIndex"
// We construct tokens from ACTUAL fetched transaction data, not guessed slot:0 values.
// The API validates tokens against real transaction positions.
// Using fabricated slot:0 tokens risks incorrect results when a slot had
// no transactions for the address - the cursor may land in the wrong position.
// transactionIndex is exclusive to getTransactionsForAddress (not in standard RPC).

fn real_token(slot: u64, tx_index: u64) -> String {
    format!("{slot}:{tx_index}")
}

fn main() {
    // example: last sig in page has slot=280_000_000, tx_index=42
    let tok = real_token(280_000_000, 42);
    println!("token: {tok}"); // "280000000:42"
}
