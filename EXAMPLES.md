# Example Usage Scenarios

This document provides step-by-step examples of common scenarios using the Freeze Token contract.

## Scenario 1: Basic Token Operations

### Setup
```bash
# Deploy and initialize
CONTRACT_ID="<your-contract-id>"
ADMIN="<your-address>"

# Initialize the contract
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  initialize \
  --admin $ADMIN \
  --name 'Freeze Token' \
  --symbol 'FRZ' \
  --decimals 7
```

### Mint and Transfer
```bash
# Mint 10000 tokens to User A
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  mint \
  --to $USER_A \
  --amount 10000000000

# User A transfers 1000 tokens to User B
stellar contract invoke \
  --id $CONTRACT_ID \
  --source user-a-wallet \
  --network testnet \
  -- \
  transfer \
  --from $USER_A \
  --to $USER_B \
  --amount 1000000000
```

## Scenario 2: Freezing a Suspicious Account

### Detection and Freeze
```bash
# Admin notices suspicious activity from User C
# Check current balance
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  balance \
  --account $USER_C

# Freeze the account
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  freeze_account \
  --account $USER_C

# Verify freeze status
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  is_frozen \
  --account $USER_C
# Output: true
```

### Attempt to Transfer (Will Fail)
```bash
# User C tries to transfer tokens
stellar contract invoke \
  --id $CONTRACT_ID \
  --source user-c-wallet \
  --network testnet \
  -- \
  transfer \
  --from $USER_C \
  --to $USER_D \
  --amount 500000000

# Error: "Account is frozen and cannot transfer tokens"
```

## Scenario 3: Resolving a Dispute

### After Investigation
```bash
# Investigation complete, no issues found
# Unfreeze the account
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  unfreeze_account \
  --account $USER_C

# Verify unfrozen
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  is_frozen \
  --account $USER_C
# Output: false

# User C can now transfer again
stellar contract invoke \
  --id $CONTRACT_ID \
  --source user-c-wallet \
  --network testnet \
  -- \
  transfer \
  --from $USER_C \
  --to $USER_D \
  --amount 500000000
# Success!
```

## Scenario 4: Using Allowances with Frozen Accounts

### Setup Allowance
```bash
# User A approves User B to spend 5000 tokens
stellar contract invoke \
  --id $CONTRACT_ID \
  --source user-a-wallet \
  --network testnet \
  -- \
  approve \
  --owner $USER_A \
  --spender $USER_B \
  --amount 5000000000

# Check allowance
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  allowance \
  --owner $USER_A \
  --spender $USER_B
# Output: 5000000000
```

### Freeze and Test Transfer From
```bash
# Admin freezes User A
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  freeze_account \
  --account $USER_A

# User B tries to transfer from User A (will fail)
stellar contract invoke \
  --id $CONTRACT_ID \
  --source user-b-wallet \
  --network testnet \
  -- \
  transfer_from \
  --spender $USER_B \
  --from $USER_A \
  --to $USER_B \
  --amount 1000000000

# Error: "Account is frozen and cannot transfer tokens"
```

## Scenario 5: Emergency Token Lock

### Lock All Transfers
```bash
# In case of smart contract vulnerability or exploit
# Admin can freeze all large holders quickly

HOLDERS=("$USER_A" "$USER_B" "$USER_C" "$USER_D")

for holder in "${HOLDERS[@]}"; do
  stellar contract invoke \
    --id $CONTRACT_ID \
    --source my-wallet \
    --network testnet \
    -- \
    freeze_account \
    --account $holder
  echo "Frozen: $holder"
done
```

### Selective Unfreeze
```bash
# After fixing the issue, unfreeze verified accounts
stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  unfreeze_account \
  --account $USER_A

stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  unfreeze_account \
  --account $USER_B
```

## Scenario 6: Compliance Check Before Transaction

### Query Before Transfer
```bash
# User script checks freeze status before attempting transfer
IS_FROZEN=$(stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  is_frozen \
  --account $USER_A)

if [ "$IS_FROZEN" = "false" ]; then
  # Proceed with transfer
  stellar contract invoke \
    --id $CONTRACT_ID \
    --source user-a-wallet \
    --network testnet \
    -- \
    transfer \
    --from $USER_A \
    --to $USER_B \
    --amount 1000000000
  echo "Transfer successful"
else
  echo "Account is frozen - transfer not attempted"
fi
```

## Scenario 7: Token Distribution with Vesting

### Distribute and Freeze
```bash
# Distribute tokens to team members but freeze them for vesting period
TEAM_MEMBERS=("$MEMBER_1" "$MEMBER_2" "$MEMBER_3")

for member in "${TEAM_MEMBERS[@]}"; do
  # Mint tokens
  stellar contract invoke \
    --id $CONTRACT_ID \
    --source my-wallet \
    --network testnet \
    -- \
    mint \
    --to $member \
    --amount 10000000000
  
  # Immediately freeze
  stellar contract invoke \
    --id $CONTRACT_ID \
    --source my-wallet \
    --network testnet \
    -- \
    freeze_account \
    --account $member
  
  echo "Distributed and locked: $member"
done
```

### Gradual Unlock
```bash
# After vesting period, unfreeze accounts
# This could be automated with a time-based script

stellar contract invoke \
  --id $CONTRACT_ID \
  --source my-wallet \
  --network testnet \
  -- \
  unfreeze_account \
  --account $MEMBER_1

echo "Member 1 tokens unlocked after vesting period"
```

## Helper Script: Batch Operations

### batch_freeze.sh
```bash
#!/bin/bash
# Batch freeze multiple accounts

CONTRACT_ID="$1"
WALLET="$2"
shift 2
ACCOUNTS=("$@")

echo "Freezing ${#ACCOUNTS[@]} accounts..."

for account in "${ACCOUNTS[@]}"; do
  stellar contract invoke \
    --id $CONTRACT_ID \
    --source $WALLET \
    --network testnet \
    -- \
    freeze_account \
    --account $account
  
  echo "✓ Frozen: $account"
done

echo "All accounts frozen!"
```

Usage:
```bash
./batch_freeze.sh $CONTRACT_ID my-wallet $ADDR1 $ADDR2 $ADDR3
```

## Monitoring Script: Check All Frozen Accounts

### check_frozen.sh
```bash
#!/bin/bash
# Check frozen status of multiple accounts

CONTRACT_ID="$1"
WALLET="$2"
shift 2
ACCOUNTS=("$@")

echo "Account Frozen Status:"
echo "====================="

for account in "${ACCOUNTS[@]}"; do
  status=$(stellar contract invoke \
    --id $CONTRACT_ID \
    --source $WALLET \
    --network testnet \
    -- \
    is_frozen \
    --account $account)
  
  if [ "$status" = "true" ]; then
    echo "🔒 FROZEN: $account"
  else
    echo "🔓 ACTIVE: $account"
  fi
done
```

Usage:
```bash
./check_frozen.sh $CONTRACT_ID my-wallet $ADDR1 $ADDR2 $ADDR3
```

## Integration Examples

### JavaScript/TypeScript
```typescript
import { Contract, Networks } from 'stellar-sdk';

const contract = new Contract(CONTRACT_ID);

// Check if account is frozen before transfer
async function safeTransfer(from: string, to: string, amount: number) {
  const isFrozen = await contract.call('is_frozen', from);
  
  if (isFrozen) {
    throw new Error('Account is frozen');
  }
  
  await contract.call('transfer', from, to, amount);
}

// Admin freeze account
async function freezeAccount(account: string) {
  await contract.call('freeze_account', account);
  console.log(`Account ${account} has been frozen`);
}
```

### Python
```python
from stellar_sdk import Soroban, Network

def check_and_transfer(contract_id, from_addr, to_addr, amount):
    # Check frozen status
    is_frozen = invoke_contract(
        contract_id, 
        'is_frozen', 
        [from_addr]
    )
    
    if is_frozen:
        raise Exception("Account is frozen")
    
    # Proceed with transfer
    invoke_contract(
        contract_id,
        'transfer',
        [from_addr, to_addr, amount]
    )
```

---

These scenarios demonstrate the flexibility and power of the freeze functionality in managing token security and compliance.