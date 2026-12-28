<div align="center">

```
██████╗ ███████╗██╗     ██╗███████╗███████╗     ██████╗██╗  ██╗ █████╗ ██╗███╗   ██╗
██╔══██╗██╔════╝██║     ██║╚══███╔╝██╔════╝    ██╔════╝██║  ██║██╔══██╗██║████╗  ██║
██████╔╝█████╗  ██║     ██║  ███╔╝ █████╗      ██║     ███████║███████║██║██╔██╗ ██║
██╔══██╗██╔══╝  ██║     ██║ ███╔╝  ██╔══╝      ██║     ██╔══██║██╔══██║██║██║╚██╗██║
██████╔╝███████╗███████╗██║███████╗███████╗    ╚██████╗██║  ██║██║  ██║██║██║ ╚████║
╚═════╝ ╚══════╝╚══════╝╚═╝╚══════╝╚══════╝     ╚═════╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝╚═╝  ╚═══╝
```

### 🇧🇿 Sovereign Blockchain Infrastructure for the Nation of Belize 🇧🇿

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable2609-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![Polkadot SDK](https://img.shields.io/badge/polkadot_sdk-stable2609-E6007A.svg)](https://github.com/paritytech/polkadot-sdk)
[![CI](https://img.shields.io/badge/CI-deploy.yml-informational.svg)](.github/workflows/deploy.yml)
[![Coverage](https://img.shields.io/badge/coverage-gated-informational.svg)](.tarpaulin.toml)
[![Testnet](https://img.shields.io/badge/testnet-ready-blue.svg)](https://testnet.belizechain.org)

**Enterprise-grade blockchain runtime** powering Belize's sovereign digital infrastructure with 21 Belize-specific pallets, a dual-currency system (DALLA + bBZD), built-in compliance, and WebAssembly smart contracts.

[**Quick Start**](#-quick-start) • [**Documentation**](docs/) • [**Testnet**](#-testnet-access) • [**Contributing**](#-contributing)

---

</div>

## 🎯 Overview

BelizeChain is a **Substrate blockchain in active development** for Belize's national digital transformation:

<table>
<tr>
<td width="50%">

### Core Features
- 🏛️ **20 Belize-Specific Pallets**: Complete governance, finance, compliance, justice, moderation, and mesh networking stack
- 💰 **Dual Currency System**: DALLA (native) + bBZD (BZD-pegged stablecoin)
- ⚖️ **Regulatory Compliance**: Built-in KYC/AML, FSC oversight, sanctions enforcement
- 🗳️ **Democratic Governance**: District councils, on-chain voting, emergency powers
- 📜 **Smart Contracts**: WebAssembly (ink! 5.1.1) with PSP22/PSP34 standards
- 🔐 **Enterprise Security**: Continuous audits, coverage-gated CI

</td>
<td width="50%">

### Technical Stack
- 🦀 **Rust**: Substrate framework (Polkadot SDK stable2609)
- 🌐 **Consensus**: BABE block production + GRANDPA finality; PoUW quality scores drive rewards, not slot selection
- 🔗 **Interoperability**: Signed cross-chain messaging, ML-DSA-87 (no XCM; no delivery worker yet)
- 📊 **Performance**: 6-second block time; throughput unmeasured (the ~2,000 TPS figure was never benchmarked)
- 🛡️ **Security**: Council-majority treasury approval, time-locked governance
- 📈 **Scalability**: Horizontal validator scaling

</td>
</tr>
</table>

### Architecture Components

| Component | Purpose | Repository |
|-----------|---------|------------|
| **BelizeChain** (this repo) | Core blockchain runtime | [belizechain](https://github.com/BelizeChain/belizechain) |
| **Nawal AI** | Federated learning, privacy-preserving ML | [nawal-ai](https://github.com/BelizeChain/nawal-ai) |
| **Kinich Quantum** | Quantum computing orchestration | [kinich-quantum](https://github.com/BelizeChain/kinich-quantum) |
| **Pakit Storage** | Sovereign DAG-based storage | [pakit-storage](https://github.com/BelizeChain/pakit-storage) |
| **GEM Platform** | Smart contract SDK (ink!) | [gem](https://github.com/BelizeChain/gem) |
| **UI Suite** | Maya Wallet + Blue Hole Portal | [ui](https://github.com/BelizeChain/ui) |
| **Infrastructure** | Ceiba Docker Compose and host automation manifests | [infra](https://github.com/BelizeChain/infra) |

## 💎 The 20 Belize-Specific Pallets

BelizeChain implements **21 Belize-specific pallets** covering the complete national infrastructure stack. The current source of truth is `Cargo.toml` plus `runtime/src/lib.rs`.

<details>
<summary><b>💰 Financial & Economic (3 pallets)</b></summary>

- **Economy** (`pallets/economy/`) - DALLA/bBZD dual-currency system, council-majority treasury approval (more than half the seated council (7 of 12 at full council))
- **BelizeX** (`pallets/belizex/`) - On-chain DEX, liquidity pools, Oracle-guarded swaps
- **Payroll** (`pallets/payroll/`) - Enterprise payroll automation: departments, deductions, bonuses, 6 employer types

</details>

<details>
<summary><b>🏛️ Governance & Democracy (2 pallets)</b></summary>

- **Governance** (`pallets/governance/`) - Proposals, conviction voting, district councils (6 districts, 12 seats)
- **Community** (`pallets/community/`) - Community-level governance, local initiatives

</details>

<details>
<summary><b>🆔 Identity & Compliance (4 pallets)</b></summary>

- **Identity** (`pallets/identity/`) - BelizeID, KYC verification (3 levels), SSN/Passport integration
- **Compliance** (`pallets/compliance/`) - KYC/AML enforcement, sanctions screening, SAR reporting
- **Oracle** (`pallets/oracle/`) - Merchant verification, exchange rate guards (NO price feeds for bBZD - always 1:1 BZD)
- **ZkAttestation** (`pallets/zk-attestation/`) - Private registry attestations: a Groth16 proof shows a record is committed in a governance-published root and clears a threshold, without revealing the record. Verify-only in wasm; see `docs/plans/ZK_ATTESTATION_CEREMONY_PLAN.md` for the outstanding trusted setup

</details>

<details>
<summary><b>🔗 Infrastructure & Interoperability (6 pallets)</b></summary>

- **Staking** (`pallets/staking/`) - PoUW validator staking, rewards distribution, federated learning integration
- **Consensus** (`pallets/consensus/`) - PoUW work scoring and AI metrics; BABE/GRANDPA produce blocks
- **Interoperability** (`pallets/interoperability/`) - Signed cross-chain messaging (ML-DSA-87); records intent only — no XCM, no delivery worker
- **Quantum** (`pallets/quantum/`) - Quantum workload orchestration, PQW rewards
- **Mesh** (`pallets/mesh/`) - Meshtastic LoRa mesh networking, off-grid P2P payments, emergency broadcast
- **StorageProof** (`pallets/storage-proof/`) - On-chain verification of Pakit storage proofs (Merkle proofs fully verified)

</details>

<details>
<summary><b>📜 Registries & Services (2 pallets + contracts)</b></summary>

- **LandLedger** (`pallets/landledger/`) - Property registry, land titles, document storage proofs
- **BNS** (`pallets/bns/`) - .bz domain registry, IPFS hosting, domain marketplace
- **Contracts** (via `pallet-contracts`) - WebAssembly smart contracts, ink! 5.1.1, PSP22/PSP34 tokens

</details>

<details>
<summary><b>⚖️ Justice, Safety & Moderation (3 pallets)</b></summary>

- **Justice** (`pallets/justice/`) - Dispute resolution, mediation, escrowed slashing review, rehabilitation tracking
- **Whistleblower** (`pallets/whistleblower/`) - Pseudonymous abuse and exploit reporting with escrowed rewards
- **Moderation** (`pallets/moderation/`) - Community moderation, flagging thresholds, and Nawal AI auto-queue integration

</details>

## 💰 Dual-Currency Economic Model

BelizeChain operates a **dual-currency system** designed for economic stability and sovereignty:

| Currency | Purpose | Type | Backing | Decimals | Inflation |
|----------|---------|------|---------|----------|-----------|
| **DALLA** | Transaction fees, staking, governance | Native token | Algorithmic | 12 | 3-6% annual |
| **bBZD** | Payments, commerce, savings | Stablecoin | 1:1 BZD (Central Bank) | 12 | 0% (pegged) |

### How It Works

```mermaid
graph LR
    A[Central Bank] -->|Deposits BZD| B[Minting Contract]
    B -->|Mints bBZD 1:1| C[User Wallet]
    C -->|Spends bBZD| D[Merchant]
    D -->|5-8% Tourism Cashback| E[Rewards in DALLA]
    C -->|Redeems bBZD| F[Burn Contract]
    F -->|Returns BZD| A
```

**Key Features**:
- ✅ **bBZD Peg**: Always 1:1 with Belize Dollar (Central Bank guaranteed)
- ✅ **Tourism Incentives**: 5-8% cashback in DALLA for verified merchant spending
- ✅ **Council-Majority Treasury**: more than half the seated council (7 of 12 at full council) for large transactions

## 🚀 Quick Start

### Prerequisites

Ensure you have the following installed:

- **Rust** (toolchain compatible with Polkadot SDK stable2609) - [Install via rustup](https://rustup.rs/)
- **Substrate dependencies** - [Installation Guide](https://docs.substrate.io/install/)
- **Python 3.13+** (for integration tests) - [Download](https://www.python.org/)
- **Git** - [Download](https://git-scm.com/)

### Installation

```bash
# Clone the repository
git clone https://github.com/BelizeChain/belizechain.git
cd belizechain

# Build production binary (includes WASM runtime) - takes ~8 minutes
./scripts/build_release.sh

# Start local testnet node
./scripts/start_testnet.sh dev
```

**Your node is now running!** 🎉

- **RPC Endpoint**: `http://localhost:9933`
- **WebSocket**: `ws://localhost:9944`
- **Prometheus Metrics**: `http://localhost:9615/metrics`

### Running Tests

BelizeChain enforces **coverage-gated CI** via cargo-tarpaulin across all pallets:

```bash
# Complete test suite (Rust + Python) - automated
./scripts/run_all_tests.sh

# Rust unit tests only (all BelizeChain pallets)
cargo test --workspace --release

# Python integration tests by category
./scripts/testing/run_integration_tests.sh all          # All tests
./scripts/testing/run_integration_tests.sh blockchain   # Core pallet coverage
./scripts/testing/run_integration_tests.sh cross-pallet # Cross-pallet integration
./scripts/testing/run_integration_tests.sh governance   # Governance system
./scripts/testing/run_integration_tests.sh economic     # DALLA/bBZD
./scripts/testing/run_integration_tests.sh e2e          # End-to-end scenarios

# Security audit
./scripts/audit_runner.sh

# Quick checks
cargo check -p pallet-economy              # Check single pallet
cargo clippy --fix --allow-dirty --workspace  # Auto-fix warnings
```

**Test Results**: All pallet unit tests pass; coverage enforced by tarpaulin gate.

## 📚 Documentation

Project documentation is available in [`docs/`](docs/). For live topology and operations, prefer `Cargo.toml`, `runtime/src/lib.rs`, and `docs/operations/CEIBA_OPERATIONS_RUNBOOK.md` over older prose summaries.

<table>
<tr>
<td width="50%">

### 🚀 Getting Started
- [Getting Started Overview](docs/getting-started/README.md)
- [Installation Guide](docs/deployment/installation.md)
- [Multi-Repo Overview](docs/architecture/multi-repo-overview.md)
- [Tutorials](docs/tutorials/README.md)

### 💡 Core Concepts
- [Technical Reference](docs/technical-reference/README.md)
- [Tokenomics (DALLA/bBZD)](docs/economics/tokenomics.md)
- [Governance System](docs/governance/OVERVIEW.md)
- [Smart Contract Overview](docs/smart-contracts/SMART_CONTRACT_OVERVIEW.md)

</td>
<td width="50%">

### 🛠️ Operations
- [Validator Setup](docs/validators/validator-setup.md)
- [Ceiba Operations Runbook](docs/operations/CEIBA_OPERATIONS_RUNBOOK.md)
- [Troubleshooting](docs/operations/troubleshooting.md)
- [Security Best Practices](docs/security/SECURITY_OVERVIEW.md)

### 👨‍💻 Development
- [Developer Workflow](docs/developer-guides/DEVELOPMENT_GUIDE.md)
- [Testing Guide](tests/README.md)
- [Scripts Reference](scripts/README.md)
- [API Reference](docs/technical-reference/api-reference.md)

</td>
</tr>
</table>

**Additional**: [FAQ](docs/FAQ.md) • [Glossary](docs/GLOSSARY.md) • [Roadmap](docs/ROADMAP.md) • [Legal](docs/legal/LEGAL.md)

## 🔒 Security & Audits

Audit artifacts are stored in [`audit_results/`](audit_results/).

> **These are dated snapshots, not live status.** Every file in `audit_results/` was
> captured in April 2026 and describes the tree as it stood then. The codebase has
> moved on substantially since, so a finding listed here may already be fixed and a
> clean entry does not mean the current tree is clean. Re-run the tools below to get
> a statement about the present tree; treat anything in `audit_results/` as history.

### Dated Audit Artifacts

| Tool | Target | Captured | Reports |
|------|--------|--------|---------|
| **cargo-audit** | Rust dependencies | 2026-04 | [audit_results/cargo_audit_20260213.txt](audit_results/cargo_audit_20260213.txt) |
| **bandit** | Python and sibling-service audit surfaces | 2026-04 | [audit_results/bandit_readable.txt](audit_results/bandit_readable.txt) |
| **safety** | Python dependencies | 2026-04 | [audit_results/safety_readable.txt](audit_results/safety_readable.txt) |

The prior consolidated audit report was **removed** rather than left in place: it
asserted "39 CRITICAL findings remain" and "NOT MAINNET-READY" against a March 2026
tree, was never marked superseded, and had no remediation tracker mapping its finding
IDs to a fix status. Presenting that as a current summary would have been a false
statement about the tree. A copy remains under `audit_results/old_audits/` as history.

> The advisories currently blocking CI are the known upstream-capped ones, not the
> April snapshot: `hickory-resolver` (transitive via `libp2p-dns`, no in-range fix)
> and, in `nawal-ai`, `cryptography` (capped by `flwr`).
>
> These are tracked individually, with the exact dependency path, the reason each
> cannot move, its real exposure, and the condition that clears it, in
> [docs/security/DEPENDENCY_ADVISORY_RESIDUALS.md](docs/security/DEPENDENCY_ADVISORY_RESIDUALS.md).

### Run Security Audit

```bash
# Complete security scan
./scripts/audit_runner.sh

# Quick security check (<1 minute)
./scripts/quick_audit.sh
```

### Reporting Security Issues

🔐 **Found a security vulnerability?** Report it responsibly:

- **Private report**: https://github.com/BelizeChain/belizechain/security/advisories/new
- **Bug Bounty**: Up to $10,000 for critical vulnerabilities
- **Response Time**: Within 24 hours for critical issues

**DO NOT** open public GitHub issues for security vulnerabilities.

## 🚀 Deployment

### System Requirements

| Component | Minimum | Recommended |
|-----------|---------|-------------|
| **CPU** | 4 cores | 8+ cores |
| **RAM** | 8 GB | 16 GB |
| **Storage** | 100 GB SSD | 500 GB NVMe SSD |
| **Network** | 100 Mbps | 1 Gbps |
| **OS** | Ubuntu 20.04+ | Ubuntu 22.04 LTS |

### Production Deployment

```bash
# 1. Build optimized release (8-10 minutes)
./scripts/build_release.sh

# 2. Run complete test suite
./scripts/run_all_tests.sh

# 3. Create deployment package
./scripts/deploy/deploy_testnet.sh

# 4. Start validator node
./target/release/belizechain-node \
  --validator \
  --chain=testnet \
  --name="MyValidator" \
  --port 30333 \
  --rpc-port 9944 \
  --prometheus-port 9615

# 5. Verify node health
curl -H "Content-Type: application/json" \
  -d '{"id":1, "jsonrpc":"2.0", "method": "system_health"}' \
  http://localhost:9944
```

### Deployment Checklist

- [ ] System meets minimum requirements
- [ ] Firewall configured (ports 30333, 9944, 9615)
- [ ] Keys generated and backed up securely
- [ ] Node synced with network
- [ ] Prometheus monitoring configured
- [ ] Backup/restore procedures tested

📚 **Full Guide**: [docs/deployment/TESTNET_DEPLOYMENT.md](docs/deployment/TESTNET_DEPLOYMENT.md)

🛠️ **Ceiba Runbook**: [docs/operations/CEIBA_OPERATIONS_RUNBOOK.md](docs/operations/CEIBA_OPERATIONS_RUNBOOK.md)

## 🤝 Contributing

BelizeChain is developed as **sovereign infrastructure for Belize**. Contributions are welcome from developers worldwide:

### How to Contribute

1. **Read the Guidelines** - [CONTRIBUTING.md](CONTRIBUTING.md)
2. **Fork & Branch** - Create feature branch from `main`
3. **Write Tests** - Ensure 100% coverage for new functionality
4. **Submit PR** - Clear description with linked issue

### Developer Resources

- 📖 **Developer Guide**: [docs/developer-guides/DEVELOPMENT_GUIDE.md](docs/developer-guides/DEVELOPMENT_GUIDE.md)
- 🏗️ **Architecture**: [docs/architecture/](docs/architecture/)
- 📝 **API Reference**: [docs/defi/API_REFERENCE.md](docs/defi/API_REFERENCE.md)
- ❓ **FAQ**: [docs/FAQ.md](docs/FAQ.md)

**All contributions must**:
- ✅ Pass all tests (`./scripts/run_all_tests.sh`)
- ✅ Pass security audit (`./scripts/quick_audit.sh`)
- ✅ Follow Rust/Python style guidelines
- ✅ Include comprehensive documentation

## 📄 License

**MIT License with Sovereign Blockchain Addendum**

```
Copyright (c) 2025 BelizeChain - Government of Belize

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction...
```

- **Blockchain Code**: [MIT License](LICENSE) - Maximum flexibility for innovation
- **Documentation**: [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) - Open knowledge sharing

This license ensures **BelizeChain remains open-source** while respecting Belize's sovereign rights to govern the network.

📜 **Full License**: See [LICENSE](LICENSE) file for complete text

## � Testnet Access

### Public Testnet (Coming Soon)

| Service | Endpoint | Status |
|---------|----------|--------|
| **RPC** | `https://testnet.belizechain.org` | 🔜 Coming Soon |
| **WebSocket** | `wss://testnet.belizechain.org` | 🔜 Coming Soon |
| **Explorer** | `https://explorer.belizechain.org` | 🔜 Coming Soon |
| **Faucet** | `https://faucet.belizechain.org` | 🔜 Coming Soon |

**Faucet**: Request 1,000 DALLA per claim for testing (rate-limited to prevent abuse)

### Local Testnet

Launch your own testnet node in seconds:

```bash
# Start local development testnet
./scripts/start_testnet.sh dev

# Connect via Polkadot.js Apps
# Navigate to: https://polkadot.js.org/apps/?rpc=ws://127.0.0.1:9944
```

**Testnet Features**:
- ✅ Full 15-pallet functionality
- ✅ Pre-funded test accounts
- ✅ Fast 6-second block times
- ✅ Prometheus metrics on port 9615

## 📞 Contact & Support

<div align="center">

| **Resource** | **Link** |
|--------------|----------|
| 🌐 **Website** | [https://belizechain.org](https://belizechain.org) |
| 📚 **Documentation** | [https://belizechain.org/docs](https://belizechain.org/docs) |
| 💬 **GitHub Discussions** | [Discussions](https://github.com/belizechain/belizechain/discussions) |
| 🐛 **Issues** | [GitHub Issues](https://github.com/belizechain/belizechain/issues) |
| 📧 **General Inquiries** | info@belizechain.org |
| 🔒 **Security** | [GitHub private vulnerability report](https://github.com/BelizeChain/belizechain/security/advisories/new) |

</div>

---

<div align="center">

### 🇧🇿 Built with ❤️ for Belize 🇧🇿

**BelizeChain**: Sovereign digital infrastructure for a digital nation

🚀 **Status**: **Testnet Ready - January 2026**  
🌟 **Mission**: Financial inclusion, transparency, and digital sovereignty

[![Rust](https://img.shields.io/badge/Built_with-Rust-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Substrate](https://img.shields.io/badge/Powered_by-Substrate-blueviolet)](https://substrate.io/)
[![Polkadot](https://img.shields.io/badge/Polkadot-SDK-E6007A?logo=polkadot&logoColor=white)](https://polkadot.network/)

**"From the mangroves to the blockchain, Belize leads the digital frontier." 🌴⛵**

</div>