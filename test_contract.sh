#!/bin/bash

# Test script for token freeze functionality
# This demonstrates all the contract functions

set -e

CONTRACT_ID="$1"
WALLET="$2"

if [ -z "$CONTRACT_ID" ] || [ -z "$WALLET" ]; then
    echo "Usage: ./test_contract.sh <CONTRACT_ID> <WALLET_NAME>"
    echo "Example: ./test_contract.sh CCXYZ... my-wallet"
    exit 1
fi

echo "🧪 Testing Stellar Token Contract with Freeze Functionality"
echo "Contract ID: $CONTRACT_ID"
echo "Wallet: $WALLET"
echo ""

# Get wallet address
ADMIN_ADDRESS=$(stellar keys address $WALLET)
echo "Admin Address: $ADMIN_ADDRESS"
echo ""

# Create a test user
echo "📝 Creating test user account..."
stellar keys generate test-user --network testnet 2>/dev/null || true
stellar keys fund test-user --network testnet
TEST_USER=$(stellar keys address test-user)
echo "Test User Address: $TEST_USER"
echo ""

# Test 1: Check token info
echo "1️⃣ Getting token information..."
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- name
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- symbol
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- decimals
echo ""

# Test 2: Mint tokens
echo "2️⃣ Minting 1000 tokens to test user..."
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- mint --to $TEST_USER --amount 1000
echo ""

# Test 3: Check balance
echo "3️⃣ Checking test user balance..."
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- balance --account $TEST_USER
echo ""

# Test 4: Transfer (should work)
echo "4️⃣ Transferring 100 tokens from test user to admin (should succeed)..."
stellar contract invoke --id $CONTRACT_ID --source test-user --network testnet -- transfer --from $TEST_USER --to $ADMIN_ADDRESS --amount 100
echo ""

# Test 5: Check balances after transfer
echo "5️⃣ Checking balances after transfer..."
echo "Test user balance:"
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- balance --account $TEST_USER
echo "Admin balance:"
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- balance --account $ADMIN_ADDRESS
echo ""

# Test 6: Freeze account
echo "6️⃣ Freezing test user account..."
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- freeze_account --account $TEST_USER
echo ""

# Test 7: Check frozen status
echo "7️⃣ Checking if test user is frozen..."
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- is_frozen --account $TEST_USER
echo ""

# Test 8: Try to transfer (should fail)
echo "8️⃣ Attempting to transfer from frozen account (should fail)..."
stellar contract invoke --id $CONTRACT_ID --source test-user --network testnet -- transfer --from $TEST_USER --to $ADMIN_ADDRESS --amount 50 || echo "❌ Transfer failed as expected - account is frozen!"
echo ""

# Test 9: Unfreeze account
echo "9️⃣ Unfreezing test user account..."
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- unfreeze_account --account $TEST_USER
echo ""

# Test 10: Check frozen status again
echo "🔟 Checking if test user is still frozen..."
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- is_frozen --account $TEST_USER
echo ""

# Test 11: Transfer again (should work)
echo "1️⃣1️⃣ Transferring from unfrozen account (should succeed)..."
stellar contract invoke --id $CONTRACT_ID --source test-user --network testnet -- transfer --from $TEST_USER --to $ADMIN_ADDRESS --amount 50
echo ""

# Test 12: Final balances
echo "1️⃣2️⃣ Final balances:"
echo "Test user balance:"
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- balance --account $TEST_USER
echo "Admin balance:"
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- balance --account $ADMIN_ADDRESS
echo ""

echo "✅ All tests completed!"