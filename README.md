# Solana Payment Infrastructure V2

A high-performance, secure payment gateway infrastructure built using the Anchor framework on the Solana blockchain.

## Features
- **Vault Management**: Secure initialization and management of payment configuration.
- **Payment Processing**: Streamlined handling of SOL and SPL token transfers.
- **Event-Driven**: Emits detailed events for off-chain indexing and real-time transaction tracking.
- **Error Handling**: Custom error codes for precise debugging and user feedback.

## Project Structure
- `src/instructions/`: Modular logic for program entry points (Initialize, Payment).
- `src/state.rs`: Account definitions and data structures.
- `src/events.rs`: Event definitions for transaction transparency.
- `src/errors.rs`: Domain-specific error mappings.
- `src/constants.rs`: Global constants and configuration seeds.

## Development

### Prerequisites
- Rust v1.75+
- Solana CLI v1.18+
- Anchor CLI v0.29.0

### Commands
```bash
# Build the program
anchor build

# Run local tests
anchor test

# Deploy to devnet
anchor deploy --provider.cluster devnet
```

## Instructions Overview
### Initialize
Initializes the global `Config` account that stores the authority and platform settings required for fee distribution and vault management.

### Process Payment
Facilitates a transfer between a customer and the merchant. It validates the transaction, handles potential platform fees, and emits a `PaymentProcessed` event containing the `order_id` for reconciliation.
