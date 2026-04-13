# sol-pnl

<p align="center">
  <img src="logo.svg" width="120" alt="sol-pnl logo"/>
</p>

Lowest-latency SOL balance-over-time using only Helius getTransactionsForAddress. No indexing, no database, no caching. Pure RPC, pure speed.

Submission for Mert's mini Solana dev weekend competition.

---

## The problem

Computing a wallet's full SOL balance history requires fetching every transaction that ever touched it. The naive approach walks the transaction list sequentially, one page at a time. Even with parallelism, most submissions make a fundamental mistake: they separate discovery from retrieval. They first fetch signatures to map the history, then make a second round of full-transaction fetches. That is at minimum one full RTT fetching data you immediately throw away.

---

## The algorithm

<p align="center">
  <img src="architecture.svg" width="100%" alt="algorithm architecture"/>
</p>

### Wave 1

Two calls fire simultaneously: one ascending from the beginning of time, one descending from the present. Both use transactionDetails full with limit 100. In a single round trip you get the first and last 100 transactions of the wallet's entire history, complete with balance data. No second fetch needed.

For sparse wallets, the ascending and descending pages overlap. You have everything. Done in 1 RTT, 2 calls.

The balance-continuity oracle runs immediately after Wave 1. If the last transaction in the ascending page left the wallet at the same balance as the first transaction in the descending page, the entire gap between them contains zero balance-changing transactions for this address. Done in 1 RTT, 2 calls, regardless of how old the wallet is or how many unrelated transactions exist in that slot range.

### Wave 2

For wallets with a real gap that is not flat, the gap is divided into 16 parallel slot-range windows. All 16 fire simultaneously as signatures-mode calls with limit 1000. This maps the entire gap in one round trip.

From the signature results, real pagination tokens are constructed using the actual slot and transactionIndex values returned by the API. These are not guessed values. The paginationToken format is slot:transactionIndex and the API validates tokens against real transaction positions. Using fabricated slot:0 tokens, as some submissions do, risks incorrect results when a slot had no transactions for the address.

With real tokens in hand, all full-transaction pages fire simultaneously. Every page of the wallet's history is fetched in a single parallel burst.

### RTT count

| Wallet type | RTTs | Calls |
|---|---|---|
| Empty | 1 | 2 |
| Sparse, pages overlap | 1 | 2 |
| Any wallet, flat gap | 1 | 2 |
| Medium, 200 to 2000 txs | 2 | around 20 |
| Busy, 2000 plus txs | 3 | around 50 |

---

## Infrastructure choices

Every millisecond matters. These are not defaults.

**Gatekeeper endpoint.** beta.helius-rpc.com bypasses Cloudflare. Helius documents 7.8x faster warm connections compared to the standard endpoint. One line change, free with any API key.

**HTTP/1.1 with pool max idle 48.** HTTP/2 multiplexes all requests onto a single TCP connection. For 48 large parallel responses, that single connection becomes the bottleneck. HTTP/1.1 opens parallel connections and lets them race. Production benchmarks from OpenDAL confirm HTTP/1.1 wins for large-scale parallel downloads.

**hickory-dns.** Async DNS resolution. Eliminates the blocking getaddrinfo syscall that can add tens of milliseconds on cold starts.

**Awaited pre-warm.** The connection pre-warm call is awaited before timing starts. TCP handshake, TLS negotiation, and HTTP connection establishment all happen before the clock starts. Some submissions fire this as fire-and-forget, which means the first real call may still pay the connection cost.

**FuturesUnordered.** Results are processed as they arrive. The algorithm does not wait for the slowest probe before acting on the fastest ones.

**maxSupportedTransactionVersion 0.** Required to catch versioned transactions that use Address Lookup Tables. Without this, v0 transactions are silently excluded.

**ALT address resolution.** For versioned transactions, the target address may appear in loadedAddresses.writable or loadedAddresses.readonly rather than the static account keys. Both are checked.

**Failed transactions included.** A failed transaction still deducts the transaction fee from the payer's balance. Excluding failed transactions produces an incorrect balance curve.

**Zero-delta filtering.** The output only includes transactions where the target address's balance actually changed. Transactions where the address appears but its balance is unchanged are excluded from the curve.

---

## Usage

```bash
export HELIUS_API_KEY=your_key_here

cargo run --release -- --address WALLET_ADDRESS

cargo run --release -- --address WALLET_ADDRESS --json

cargo run --release -- --address WALLET_ADDRESS --gatekeeper false
```

Requires a Helius Developer plan or higher.

---

## Output

```json
{
  "address": "...",
  "wall_ms": 380,
  "rpc_calls": 34,
  "txs_discovered": 3957,
  "balance_curve": [
    {
      "slot": 28429130,
      "tx_index": 0,
      "block_time": 1700000000,
      "signature": "5abc...",
      "pre_lamports": 0,
      "post_lamports": 1000000000,
      "delta_lamports": 1000000000,
      "succeeded": true
    }
  ],
  "initial_lamports": 0,
  "final_lamports": 899990000,
  "pnl_lamports": 899990000,
  "pnl_sol": 0.89999
}
```

---

## Project structure

```
src/main.rs      full algorithm, 559 lines
Cargo.toml
Cargo.lock
logo.svg
architecture.svg
README.md
```

---

## Stack

Rust, tokio, reqwest with rustls and hickory-dns, serde-json, futures, clap.
