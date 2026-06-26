# Campus Creator Pay

Automated instant digital art delivery engine powered by Stellar USDC.

## Problem & Solution
Student digital creators at universities in Manila spend hours manually checking GCash payment screenshots sent by buyers before manually sending over art assets. Campus Creator Pay automates this cycle entirely: buyers pay via Stellar USDC, the contract verifies real financial settlement on-chain, and instantly unlocks the secure asset download path to the buyer in a single transaction.

## Project Specifications
- **Timeline**: Hackathon Build (MVP Ready)
- **Stellar Features Used**: Native Soroban `token::Client` implementation for asset orchestration & settlement.
- **Vision and Purpose**: Empower student creators by eliminating payment friction and manual verification loops using programmable digital dollars.

## Prerequisites
- Rust `v1.75+`
- Stellar CLI installed locally

## Local Operations

### 1. Run Unit Tests
To execute the 5 core test paths (including happy path, edge cases, and state verification):
```bash
stellar contract test

**Stellar Notes DApp** - Securing Your Thoughts on the Blockchain

## Deployed Contract

| Field | Value |
|-------|-------|
| Contract ID | `CDXGJ5BQJGIU5Y3G2OZFDSBSMWFRQGXOFN2T3PP6EI2GSBJ4X2A23SLK` |
| Network | testnet |
| Explorer | [View on stellar.expert](https://stellar.expert/explorer/testnet/contract/CDXGJ5BQJGIU5Y3G2OZFDSBSMWFRQGXOFN2T3PP6EI2GSBJ4X2A23SLK) |
| Deploy Tx | [View transaction](https://stellar.expert/explorer/testnet/tx/697b775f342a8a1a652a5c392764ac76667bb1a1d22881ae36b04549073292d1) |
| Deployed | 2026-06-26 08:04:25 UTC |
| Wallet | freighter (`GBUP…BHAZ`) |
![Screenshot 2026-06-26 090732.png](./assets/Screenshot%202026-06-26%20090732.png)