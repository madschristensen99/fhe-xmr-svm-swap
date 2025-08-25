# FHE Swap

A timelock-free Solana ⇄ Monero atomic swap using FHE (Fully Homomorphic Encryption) coprocessors.

## 🎯 Overview

FHE Swap enables atomic swaps between SOL and XMR without timelocks by leveraging FHE coprocessors to verify swap conditions in encrypted state. This eliminates the need for any timelock-based mechanisms while maintaining atomicity.

## 📁 Repository Structure

```
fhe-swap-wrapper/
├── solana-program/          # On-chain Solana program
├── guardian/                # Off-chain monitoring bot
├── sdk/                     # TypeScript client SDK
├── scripts/                 # Build and deployment scripts
├── Makefile                 # Build automation
├── Cargo.toml              # Rust workspace configuration
└── README.md               # This file
```

## 🚀 Quick Start

### Prerequisites

- Rust 1.72+
- Solana CLI
- Anchor Framework
- Node.js 18+
- Docker (for devnet)

### Installation

1. **Clone and setup environment:**
   ```bash
   git clone <repository>
   cd fhe-swap-wrapper
   make dev-setup
   ```

2. **Build all components:**
   ```bash
   # Build Rust components
   cd guardian && cargo build --release
   
   # Build TypeScript SDK
   cd sdk && npm install && npm run build
   
   # For Solana program, use Anchor
   cd solana-program && anchor build
   ```

3. **Start devnet environment:**
   ```bash
   ./scripts/devnet_validator.sh
   ```

## 📊 Architecture

### On-Chain Program (`solana-program/`)

The Solana program provides two main instructions:

- **lock_sol**: Creates a swap escrow account with encrypted swap state
- **release**: Releases funds when swap conditions are met

#### Data Structures

```rust
pub struct SwapEscrow {
    pub direction: u8,      // 0 = SOL→XMR, 1 = XMR→SOL
    pub user: Pubkey,
    pub amount: u64,
    pub ct_swap_ok: [u8; 8192],  // Encrypted swap state
    pub xmr_addr: [u8; 95],      // Monero address
    pub status: u8,          // 0 = Locked, 1 = Released
}
```

#### Coprocessor Integration

The program uses FHE coprocessor syscalls:

- `verify_ciphertext(ct_ptr, ct_len) -> bool`
- `decrypt_share(ct_ptr, ct_len, out_key) -> bool`

### Off-Chain Guardian (`guardian/`)

Monitors active swaps on Solana and interacts with Monero blockchain:

- **Solana Watcher**: Polls for locked swaps
- **Co-processor Client**: Decrypts swap conditions
- **Monero Client**: Monitors Monero transactions

### Client SDK (`sdk/`)

#### Installation
```bash
npm install @fhe-swap/sdk
```

#### Browser Usage

```typescript
import { FheSwapSDK } from '@fhe-swap/sdk';

// Initialize
await window.FheSwap.initialize();

// Create swap
const sdk = new FheSwapSDK(rpcUrl, privateKey, config);
const keys = await sdk.generateFHEKeys();
const swapId = await sdk.createSwap({
  direction: 0, // SOL→XMR
  amount: 0.1,
  xmrAddress: 'your-monero-address',
  ciphertext: encryptedState
});
```

## 🛠️ Development

### Build Commands

```bash
# Individual component builds
# Rust components
make build-rust        # All Rust
make build-guardian    # Only guardian

# TypeScript SDK
make build-ts          # SDK only

# Use for complete Solana program build
cd solana-program && anchor build
cd solana-program && anchor test

# Development environment
make devnet-up         # Start local devnet
make devnet-down       # Stop devnet
```

### Testing

```bash
# Run all tests
./scripts/build.sh
make test

# Test specific components
# Solana program tests are in solana-program/tests/
# Guardian tests: cd guardian && cargo test
# SDK tests: cd sdk && npm test
```

## 🚢 Deployment

### Local Development

1. **Start devnet:**
   ```bash
   make devnet-up
   ```

2. **Deploy program:**
   ```bash
   cd solana-program
   anchor deploy
   ```

3. **Start guardian:**
   ```bash
   ./scripts/guardian_run.sh
   ```

### Mainnet

```bash
make deploy-mainnet
```

## 📋 Scripts

Located in `scripts/` directory:

- `build.sh`: Build all components
- `devnet_validator.sh`: Start local validator + guardian
- `guardian_run.sh`: Run the guardian service
- `devnet_demo.sh`: Quick demo setup
- `publish_sdk.sh`: Publish TypeScript SDK

## 🔮 Roadmap

- **v1**: Single guardian → zkFHE threshold network
- **v2**: UI for rate-AMM integration 
- **v3**: Native app integration

## 🤝 Contributing

We welcome contributions!

1. Read the [specification](specification.txt)
2. Follow the existing code style
3. Add tests for new features
4. Submit pull requests

## 📄 License

MIT License - see LICENSE file for details.

## 🔧 Troubleshooting

### Common Issues

1. **Build errors**: 
   ```bash
   rustup update
   cargo update
   ```

2. **Anchor issues**:
   ```bash
   avm install latest
   avm use latest
   ```

3. **SDK build issues**:
   ```bash
   cd sdk
   npm ci --force
   ```

## 🙋 Support

- GitHub Issues: Report bugs and feature requests
- Discord: Join our community discussions
- Documentation: See [docs](./docs/) directory

---

**Built with ❤️ by the FHE Swap team**