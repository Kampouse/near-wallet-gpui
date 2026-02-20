# NEAR Wallet GUI

A native NEAR wallet desktop app built with [GPUI](https://github.com/gpui-ce/gpui-ce).

## Quick Start

```bash
# Clone
git clone https://github.com/YOURNAME/near-wallet-gui
cd near-wallet-gui

# Build (first time takes ~2 min)
cargo build

# Run
cargo run
```

## Features

- 🔑 **Key Generation** - ed25519 keypair generation
- 📊 **Balance Display** - Real-time balance from NEAR RPC
- 📜 **Transaction History** - View recent transactions
- 💸 **Send NEAR** - Transfer tokens
- 🔒 **Import/Export** - Import existing wallets

## Screens

1. **Welcome** - Create or Import wallet
2. **Create** - Generate keypair, enter account ID
3. **Import** - Enter private key and account ID
4. **Dashboard** - Balance, send, history
5. **Send** - Transfer NEAR
6. **History** - Transaction list

## Project Structure

```
near-wallet-gui/
├── Cargo.toml      # Dependencies
├── Cargo.lock      # Pinned versions (committed!)
├── README.md       # This file
└── src/
    ├── main.rs     # Wallet UI and app logic
    └── rpc.rs      # NEAR RPC client
```

## Hacking

Edit `src/main.rs` to modify the UI or add features.

### Key Components

- `TextInput` - Custom text input with cursor/editing
- `KeyPair` - ed25519 key generation and parsing
- `NearRpc` - Async RPC client for NEAR
- `WalletApp` - Main application state machine

### Run Tests

```bash
cargo test
```

### Build Release

```bash
cargo build --release
```

The binary will be at `target/release/near-wallet`.

## Requirements

- macOS (Metal support required)
- Rust 1.75+

## Notes

- The `Cargo.lock` is committed to ensure consistent builds
- Uses `core-text 21.0.0` to avoid dependency conflicts
- Keys are stored in memory only (not persisted to disk)

## License

MIT
