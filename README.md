# Solana Payment Infrastructure V2

A high-performance Rust smart contract built on Anchor for secure payment orchestration.

## Prerequisites
- Rust 1.75+
- Solana CLI 1.18+
- Anchor CLI 0.29.0

## Installation
```bash
# Install Anchor CLI if not present
avm install 0.29.0 && avm use 0.29.0

# Build the program
anchor build
```

## Usage
```bash
# Run local validator and tests
anchor test

# Deploy to devnet
anchor deploy --provider.cluster devnet
```

## Project Structure
- `programs/`: Contains the Rust Anchor program source code
- `Cargo.toml`: Root workspace configuration
- `Anchor.toml`: Framework manifest and deployment settings