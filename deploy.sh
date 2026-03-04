#!/bin/bash

# Stellar Token Freeze Contract Deployment Script
# This script builds and deploys the contract to Stellar testnet

set -e

echo "🚀 Building Stellar Token Contract with Freeze Functionality..."

# Build the contract
echo "📦 Building optimized WASM..."
cargo build --target wasm32-unknown-unknown --release

# Optimize the WASM
echo "⚡ Optimizing WASM..."
soroban contract optimize \
    --wasm target/wasm32-unknown-unknown/release/stellar_token_freeze.wasm

echo ""
echo "✅ Build complete!"
echo ""
echo "📝 To deploy to testnet, follow these steps:"
echo ""
echo "1. Install Stellar CLI if you haven't:"
echo "   cargo install --locked stellar-cli"
echo ""
echo "2. Configure testnet network:"
echo "   stellar network add testnet \\"
echo "     --rpc-url https://soroban-testnet.stellar.org:443 \\"
echo "     --network-passphrase 'Test SDF Network ; September 2015'"
echo ""
echo "3. Generate/configure your identity:"
echo "   stellar keys generate my-wallet --network testnet"
echo "   # Or use existing wallet:"
echo "   # stellar keys add my-wallet --secret-key YOUR_SECRET_KEY"
echo ""
echo "4. Fund your account (get testnet tokens):"
echo "   stellar keys fund my-wallet --network testnet"
echo ""
echo "5. Deploy the contract:"
echo "   stellar contract deploy \\"
echo "     --wasm target/wasm32-unknown-unknown/release/stellar_token_freeze.wasm \\"
echo "     --source my-wallet \\"
echo "     --network testnet"
echo ""
echo "6. Save the contract ID returned and initialize it:"
echo "   stellar contract invoke \\"
echo "     --id <CONTRACT_ID> \\"
echo "     --source my-wallet \\"
echo "     --network testnet \\"
echo "     -- \\"
echo "     initialize \\"
echo "     --admin <YOUR_ADDRESS> \\"
echo "     --name 'Freeze Token' \\"
echo "     --symbol 'FRZ' \\"
echo "     --decimals 7"
echo ""
echo "7. Test freezing functionality:"
echo "   # Mint tokens"
echo "   stellar contract invoke --id <CONTRACT_ID> --source my-wallet --network testnet -- mint --to <ADDRESS> --amount 1000000000"
echo ""
echo "   # Freeze account"
echo "   stellar contract invoke --id <CONTRACT_ID> --source my-wallet --network testnet -- freeze_account --account <ADDRESS>"
echo ""
echo "   # Check frozen status"
echo "   stellar contract invoke --id <CONTRACT_ID> --source my-wallet --network testnet -- is_frozen --account <ADDRESS>"
echo ""
echo "   # Unfreeze account"
echo "   stellar contract invoke --id <CONTRACT_ID> --source my-wallet --network testnet -- unfreeze_account --account <ADDRESS>"
echo ""