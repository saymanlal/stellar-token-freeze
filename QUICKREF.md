# Quick Reference Guide

## Contract Functions Quick Reference

### 📝 Setup Functions

| Function | Command |
|----------|---------|
| Deploy Contract | `stellar contract deploy --wasm target/wasm32-unknown-unknown/release/stellar_token_freeze.wasm --source WALLET --network testnet` |
| Initialize | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- initialize --admin ADMIN_ADDR --name "Token" --symbol "TKN" --decimals 7` |

### 💰 Token Operations

| Function | Command |
|----------|---------|
| Mint Tokens | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- mint --to ADDR --amount AMOUNT` |
| Transfer | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- transfer --from FROM_ADDR --to TO_ADDR --amount AMOUNT` |
| Approve Spending | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- approve --owner OWNER_ADDR --spender SPENDER_ADDR --amount AMOUNT` |
| Transfer From | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- transfer_from --spender SPENDER_ADDR --from FROM_ADDR --to TO_ADDR --amount AMOUNT` |

### 🔒 Freeze Operations

| Function | Command |
|----------|---------|
| Freeze Account | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- freeze_account --account ADDR` |
| Unfreeze Account | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- unfreeze_account --account ADDR` |
| Check Frozen Status | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- is_frozen --account ADDR` |

### 🔍 Query Functions

| Function | Command |
|----------|---------|
| Get Balance | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- balance --account ADDR` |
| Get Allowance | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- allowance --owner OWNER_ADDR --spender SPENDER_ADDR` |
| Get Total Supply | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- total_supply` |
| Get Name | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- name` |
| Get Symbol | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- symbol` |
| Get Decimals | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- decimals` |
| Get Admin | `stellar contract invoke --id CONTRACT_ID --source WALLET --network testnet -- admin` |

## Common Workflows

### Initial Setup
```bash
# 1. Install tools
cargo install --locked stellar-cli

# 2. Setup network
stellar network add testnet \
  --rpc-url https://soroban-testnet.stellar.org:443 \
  --network-passphrase 'Test SDF Network ; September 2015'

# 3. Create wallet
stellar keys generate my-wallet --network testnet

# 4. Fund wallet
stellar keys fund my-wallet --network testnet

# 5. Get your address
stellar keys address my-wallet
```

### Deploy and Initialize
```bash
# 1. Build
cargo build --target wasm32-unknown-unknown --release

# 2. Deploy
CONTRACT_ID=$(stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/stellar_token_freeze.wasm \
  --source my-wallet \
  --network testnet)

echo "Contract ID: $CONTRACT_ID"

# 3. Initialize
ADMIN=$(stellar keys address my-wallet)
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  initialize \
  --admin $ADMIN \
  --name 'My Token' \
  --symbol 'MTK' \
  --decimals 7
```

### Create and Fund Test User
```bash
# Create user
stellar keys generate test-user --network testnet
stellar keys fund test-user --network testnet

# Get address
TEST_USER=$(stellar keys address test-user)

# Mint tokens to user
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  mint \
  --to $TEST_USER \
  --amount 1000000000
```

### Freeze Workflow
```bash
# 1. Freeze account
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  freeze_account \
  --account $TEST_USER

# 2. Verify frozen
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  is_frozen \
  --account $TEST_USER

# 3. Try transfer (will fail)
stellar contract invoke \
  --id $CONTRACT_ID \
  --source test-user \
  --network testnet \
  -- \
  transfer \
  --from $TEST_USER \
  --to $ADMIN \
  --amount 100000000

# 4. Unfreeze
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  unfreeze_account \
  --account $TEST_USER

# 5. Transfer now works
stellar contract invoke \
  --id $CONTRACT_ID \
  --source test-user \
  --network testnet \
  -- \
  transfer \
  --from $TEST_USER \
  --to $ADMIN \
  --amount 100000000
```

## Error Messages

| Error | Meaning | Solution |
|-------|---------|----------|
| "Already initialized" | Contract already set up | Deploy a new contract or use existing one |
| "Account is frozen" | Account cannot transfer | Admin must unfreeze the account |
| "Insufficient balance" | Not enough tokens | Check balance, mint more if needed |
| "Insufficient allowance" | Not approved to spend | Increase allowance with approve() |
| "Amount must be positive" | Invalid amount | Use positive number > 0 |

## Tips and Best Practices

1. **Always save your contract ID** after deployment
2. **Keep your admin wallet secure** - it controls freeze functionality
3. **Test on testnet first** before mainnet deployment
4. **Check frozen status** before attempting transfers in applications
5. **Emit events** for all freeze/unfreeze actions (already implemented)
6. **Document freeze reasons** in your application logic
7. **Have a recovery plan** if admin wallet is compromised

## Environment Variables

Set these for easier command execution:

```bash
export CONTRACT_ID="your-contract-id-here"
export WALLET="my-wallet"
export ADMIN=$(stellar keys address $WALLET)
```

Then use them in commands:
```bash
stellar contract invoke --id $CONTRACT_ID --source $WALLET --network testnet -- balance --account $ADMIN
```

## Decimal Conversion

If decimals = 7, then:
- 1 token = 10000000 (seven zeros)
- 0.1 tokens = 1000000
- 100 tokens = 1000000000

Example:
```bash
# Send 50 tokens (with 7 decimals)
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  mint \
  --to $USER \
  --amount 500000000
```

## Testing Checklist

- [ ] Deploy contract to testnet
- [ ] Initialize with admin, name, symbol, decimals
- [ ] Mint tokens to test account
- [ ] Transfer tokens successfully
- [ ] Freeze test account
- [ ] Verify frozen status returns true
- [ ] Attempt transfer from frozen account (should fail)
- [ ] Unfreeze test account
- [ ] Verify frozen status returns false
- [ ] Transfer tokens successfully after unfreeze
- [ ] Test transfer_from with frozen accounts
- [ ] Test all query functions

## Useful Resources

- Soroban Docs: https://soroban.stellar.org/docs
- Stellar CLI: https://developers.stellar.org/docs/tools/developer-tools
- Contract Explorer: https://stellar.expert/explorer/testnet
- Testnet Faucet: https://laboratory.stellar.org/#account-creator