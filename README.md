# Stellar Token Contract with Freeze Functionality

A Soroban smart contract implementing a token with account freeze/unfreeze capabilities on the Stellar blockchain.

## 🎯 Project Overview

This token contract extends the standard token functionality with the ability to freeze and unfreeze accounts. When an account is frozen, it cannot transfer tokens until it is unfrozen by the admin.

## 📋 Contract Address

**Testnet Contract ID:** `[DEPLOY THE CONTRACT AND ADD THE CONTRACT ID HERE]`

## ✨ Features

### Core Token Features
- ✅ **Initialize**: Set up token with name, symbol, decimals, and admin
- ✅ **Mint**: Create new tokens (admin only)
- ✅ **Transfer**: Send tokens between accounts
- ✅ **Approve**: Allow another address to spend tokens
- ✅ **Transfer From**: Transfer tokens using allowance
- ✅ **Balance Query**: Check account balances
- ✅ **Total Supply**: View total token supply

### NEW: Freeze Features
- 🔒 **Freeze Account**: Lock an account from transferring tokens (admin only)
- 🔓 **Unfreeze Account**: Unlock a frozen account (admin only)
- 🔍 **Check Frozen Status**: Query if an account is frozen

## 🔧 How It Works

### Freeze Mechanism

1. **Storage**: Each account has an optional frozen status stored in the contract
2. **Freeze Check**: Before any transfer (direct or via allowance), the contract checks if the sender is frozen
3. **Admin Control**: Only the contract admin can freeze/unfreeze accounts
4. **Event Emission**: Freeze and unfreeze actions emit events for tracking

### Transfer Flow with Freeze Check

```
User initiates transfer
    ↓
Check if sender is frozen
    ↓
If frozen → Transaction fails with error
    ↓
If not frozen → Continue with normal transfer logic
    ↓
Update balances and complete transfer
```

## 📁 File Structure

```
stellar-token-freeze/
├── contract.rs           # Main contract implementation
├── Cargo.toml           # Rust dependencies and build config
├── deploy.sh            # Deployment instructions
├── test_contract.sh     # Automated testing script
└── README.md            # This file
```

## 🚀 Getting Started

### Prerequisites

1. **Install Rust**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   rustup target add wasm32-unknown-unknown
   ```

2. **Install Stellar CLI**
   ```bash
   cargo install --locked stellar-cli
   ```

3. **Configure Testnet**
   ```bash
   stellar network add testnet \
     --rpc-url https://soroban-testnet.stellar.org:443 \
     --network-passphrase 'Test SDF Network ; September 2015'
   ```

### Building the Contract

```bash
# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Optimize the WASM
soroban contract optimize \
    --wasm target/wasm32-unknown-unknown/release/stellar_token_freeze.wasm
```

Or simply run:
```bash
./deploy.sh
```

### Deploying to Testnet

1. **Generate a wallet**
   ```bash
   stellar keys generate my-wallet --network testnet
   ```

2. **Fund your wallet**
   ```bash
   stellar keys fund my-wallet --network testnet
   ```

3. **Deploy the contract**
   ```bash
   stellar contract deploy \
     --wasm target/wasm32-unknown-unknown/release/stellar_token_freeze.wasm \
     --source my-wallet \
     --network testnet
   ```

   Save the contract ID returned!

4. **Initialize the contract**
   ```bash
   stellar contract invoke \
     --id <CONTRACT_ID> \
     --source my-wallet \
     --network testnet \
     -- \
     initialize \
     --admin <YOUR_ADDRESS> \
     --name 'Freeze Token' \
     --symbol 'FRZ' \
     --decimals 7
   ```

## 📖 Usage Examples

### Minting Tokens

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source my-wallet \
  --network testnet \
  -- \
  mint \
  --to <RECIPIENT_ADDRESS> \
  --amount 1000000000
```

### Transferring Tokens

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source sender-wallet \
  --network testnet \
  -- \
  transfer \
  --from <SENDER_ADDRESS> \
  --to <RECIPIENT_ADDRESS> \
  --amount 100000000
```

### Freezing an Account

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source my-wallet \
  --network testnet \
  -- \
  freeze_account \
  --account <ACCOUNT_TO_FREEZE>
```

### Checking Frozen Status

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source my-wallet \
  --network testnet \
  -- \
  is_frozen \
  --account <ACCOUNT_ADDRESS>
```

### Unfreezing an Account

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source my-wallet \
  --network testnet \
  -- \
  unfreeze_account \
  --account <ACCOUNT_TO_UNFREEZE>
```

### Querying Balance

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source my-wallet \
  --network testnet \
  -- \
  balance \
  --account <ACCOUNT_ADDRESS>
```

## 🧪 Running Tests

### Automated Test Suite

```bash
./test_contract.sh <CONTRACT_ID> <WALLET_NAME>
```

This will run through all contract functions including:
1. Token information queries
2. Minting tokens
3. Transferring tokens (before freeze)
4. Freezing an account
5. Attempting transfer from frozen account (fails)
6. Unfreezing the account
7. Transferring tokens (after unfreeze, succeeds)

### Manual Testing

You can also test individual functions using the commands shown in the Usage Examples section.

## 🔑 Key Contract Functions

### Administrative Functions

| Function | Parameters | Description | Auth Required |
|----------|-----------|-------------|---------------|
| `initialize` | admin, name, symbol, decimals | Initialize the token | None (one-time) |
| `mint` | to, amount | Create new tokens | Admin |
| `freeze_account` | account | Freeze an account | Admin |
| `unfreeze_account` | account | Unfreeze an account | Admin |

### User Functions

| Function | Parameters | Description | Auth Required |
|----------|-----------|-------------|---------------|
| `transfer` | from, to, amount | Transfer tokens | From address |
| `approve` | owner, spender, amount | Approve spending | Owner address |
| `transfer_from` | spender, from, to, amount | Transfer via allowance | Spender address |

### Query Functions

| Function | Parameters | Returns | Auth Required |
|----------|-----------|---------|---------------|
| `balance` | account | i128 | None |
| `allowance` | owner, spender | i128 | None |
| `is_frozen` | account | bool | None |
| `total_supply` | - | i128 | None |
| `name` | - | String | None |
| `symbol` | - | String | None |
| `decimals` | - | u32 | None |
| `admin` | - | Address | None |

## 🛡️ Security Features

1. **Admin-Only Freeze Control**: Only the admin can freeze/unfreeze accounts
2. **Transfer Protection**: Both `transfer` and `transfer_from` check frozen status
3. **Authorization Required**: All state-changing functions require proper authentication
4. **Panic on Violations**: Clear error messages when operations fail
5. **Event Emission**: All important actions emit events for tracking

## 📊 Architecture

### Data Storage

```rust
pub enum DataKey {
    Balance(Address),           // Account balances
    Allowance(Address, Address), // Spending allowances
    TotalSupply,                // Total token supply
    Name,                       // Token name
    Symbol,                     // Token symbol
    Decimals,                   // Token decimals
    Admin,                      // Admin address
    Frozen(Address),            // NEW: Frozen account status
}
```

### Freeze Logic

When an account is frozen:
- `Frozen(account)` key is set to `true` in storage
- `transfer` function checks frozen status before executing
- `transfer_from` function also checks frozen status
- Only admin can modify frozen status

When an account is unfrozen:
- `Frozen(account)` key is removed from storage
- Account can transfer tokens normally

## 🔍 Code Changes Summary

### New Functions Added

1. **freeze_account(env, account)**
   - Admin only
   - Sets `Frozen(account)` to true
   - Emits freeze event

2. **unfreeze_account(env, account)**
   - Admin only
   - Removes `Frozen(account)` from storage
   - Emits unfreeze event

3. **is_frozen(env, account) -> bool**
   - Public query function
   - Returns frozen status

### Modified Functions

1. **transfer**
   - Added freeze check at the beginning
   - Panics if sender is frozen

2. **transfer_from**
   - Added freeze check for the 'from' account
   - Panics if sender is frozen

## 💡 Use Cases

This freeze functionality is useful for:

1. **Regulatory Compliance**: Freeze accounts under investigation
2. **Security**: Lock accounts suspected of malicious activity
3. **Emergency Response**: Prevent transfers during security incidents
4. **Governance**: Enforce token holder restrictions
5. **Dispute Resolution**: Freeze accounts during dispute investigation

## 🐛 Troubleshooting

### Common Issues

1. **"Already initialized" error**
   - Contract can only be initialized once
   - Deploy a new contract if needed

2. **"Account is frozen" error**
   - The account has been frozen by the admin
   - Contact admin to unfreeze

3. **"Insufficient balance" error**
   - Account doesn't have enough tokens
   - Check balance before transferring

4. **Authorization errors**
   - Ensure you're using the correct wallet/signature
   - Verify the wallet has the necessary permissions

## 📝 License

This project is provided as educational material for learning Soroban smart contract development.

## 🤝 Contributing

This is a course final project, but suggestions and improvements are welcome!

## 📚 Resources

- [Soroban Documentation](https://soroban.stellar.org/docs)
- [Stellar CLI Documentation](https://developers.stellar.org/docs/tools/developer-tools)
- [Soroban Examples](https://github.com/stellar/soroban-examples)

---

## 🎓 Final Project Requirements Checklist

- ✅ Added `freeze_account` function
- ✅ Added `unfreeze_account` function
- ✅ Updated `transfer` function to check frozen status
- ✅ Updated `transfer_from` function to check frozen status
- ✅ Added `is_frozen` query function
- ✅ Proper authorization (admin only for freeze/unfreeze)
- ✅ Event emission for freeze/unfreeze actions
- ✅ Comprehensive documentation
- ✅ Testing scripts provided
- ✅ Deployment instructions included

**Note:** After deploying to testnet, update the "Contract Address" section at the top of this README with your contract ID.