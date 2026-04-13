// ALT address resolution + failed transaction handling
//
// Versioned (v0) transactions use Address Lookup Tables.
// The target address may appear in loadedAddresses.writable or .readonly
// rather than the static accountKeys array.
// Without this, v0 transactions are silently excluded from the balance curve.
//
// Failed transactions: a failed tx still deducts the fee from the payer.
// Excluding failed txs produces an incorrect balance curve.
// We include all transactions and read pre/postBalances regardless of err field.

fn find_addr_index(
    account_keys: &[String],
    writable: &[String],
    readonly: &[String],
    address: &str,
) -> Option<usize> {
    if let Some(i) = account_keys.iter().position(|k| k == address) {
        return Some(i);
    }
    let base = account_keys.len();
    if let Some(i) = writable.iter().position(|k| k == address) {
        return Some(base + i);
    }
    let base2 = base + writable.len();
    readonly.iter().position(|k| k == address).map(|i| base2 + i)
}

fn main() { println!("ALT resolution stub"); }
