# Architecture Diagram

## Freeze Mechanism Flow

```
┌─────────────────────────────────────────────────────────────┐
│                    TOKEN CONTRACT                            │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌────────────────────────────────────────────────────┐     │
│  │              STORAGE LAYER                         │     │
│  │                                                      │     │
│  │  • Balance(Address) → i128                         │     │
│  │  • Allowance(Address, Address) → i128              │     │
│  │  • TotalSupply → i128                              │     │
│  │  • Admin → Address                                  │     │
│  │  • Frozen(Address) → bool  ← NEW!                 │     │
│  │                                                      │     │
│  └────────────────────────────────────────────────────┘     │
│                                                               │
│  ┌────────────────────────────────────────────────────┐     │
│  │          ADMIN FUNCTIONS (Auth Required)           │     │
│  │                                                      │     │
│  │  freeze_account(account)                           │     │
│  │    ↓                                                │     │
│  │    Set Frozen(account) = true                      │     │
│  │    Emit freeze event                               │     │
│  │                                                      │     │
│  │  unfreeze_account(account)                         │     │
│  │    ↓                                                │     │
│  │    Remove Frozen(account)                          │     │
│  │    Emit unfreeze event                             │     │
│  │                                                      │     │
│  └────────────────────────────────────────────────────┘     │
│                                                               │
│  ┌────────────────────────────────────────────────────┐     │
│  │            TRANSFER FUNCTIONS                       │     │
│  │                                                      │     │
│  │  transfer(from, to, amount)                        │     │
│  │    ↓                                                │     │
│  │    ❶ Check if Frozen(from) == true                │     │
│  │    ❷ If frozen → PANIC "Account frozen"           │     │
│  │    ❸ If not frozen → Continue transfer            │     │
│  │    ❹ Update balances                              │     │
│  │                                                      │     │
│  │  transfer_from(spender, from, to, amount)          │     │
│  │    ↓                                                │     │
│  │    ❶ Check if Frozen(from) == true                │     │
│  │    ❷ If frozen → PANIC "Account frozen"           │     │
│  │    ❸ If not frozen → Continue transfer            │     │
│  │    ❹ Check allowance                              │     │
│  │    ❺ Update balances & allowance                  │     │
│  │                                                      │     │
│  └────────────────────────────────────────────────────┘     │
│                                                               │
│  ┌────────────────────────────────────────────────────┐     │
│  │              QUERY FUNCTIONS                        │     │
│  │                                                      │     │
│  │  is_frozen(account) → bool                         │     │
│  │    ↓                                                │     │
│  │    Return Frozen(account) || false                 │     │
│  │                                                      │     │
│  └────────────────────────────────────────────────────┘     │
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

## Transfer Flow with Freeze Check

```
┌─────────────┐
│   User A    │
│  (Sender)   │
└──────┬──────┘
       │
       │ Initiates transfer(from: A, to: B, amount: 100)
       ↓
┌─────────────────────────────────────────┐
│   Transfer Function                     │
├─────────────────────────────────────────┤
│                                         │
│  Step 1: Require authentication         │
│  ✓ from.require_auth()                  │
│                                         │
│  Step 2: NEW - Check freeze status      │
│  ┌────────────────────────────────┐    │
│  │ is_frozen(from)?               │    │
│  │                                │    │
│  │  YES → PANIC! ❌               │    │
│  │  "Account is frozen"           │    │
│  │                                │    │
│  │  NO → Continue ✓              │    │
│  └────────────────────────────────┘    │
│                                         │
│  Step 3: Check balance                  │
│  ✓ from_balance >= amount               │
│                                         │
│  Step 4: Update balances                │
│  • from_balance -= amount               │
│  • to_balance += amount                 │
│                                         │
│  Step 5: Emit transfer event            │
│  ✓ Event published                      │
│                                         │
└────────────┬────────────────────────────┘
             │
             ↓
     ┌───────────────┐
     │   User B      │
     │ (Recipient)   │
     └───────────────┘
```

## Freeze/Unfreeze Lifecycle

```
┌──────────────┐
│ Normal State │  ← Account can transfer freely
└──────┬───────┘
       │
       │ Admin calls freeze_account(account)
       ↓
┌──────────────┐
│ Frozen State │  ← Transfer blocked, balance locked
└──────┬───────┘
       │
       │ Transfer attempts → PANIC ❌
       │
       │ Admin calls unfreeze_account(account)
       ↓
┌──────────────┐
│ Normal State │  ← Account can transfer again
└──────────────┘
```

## Admin Control Flow

```
                    ┌─────────────┐
                    │    Admin    │
                    └──────┬──────┘
                           │
           ┌───────────────┼───────────────┐
           │                               │
           │                               │
    freeze_account()              unfreeze_account()
           │                               │
           ↓                               ↓
    ┌─────────────┐                ┌─────────────┐
    │ Set storage │                │Remove from  │
    │ Frozen(addr)│                │  storage    │
    │    = true   │                │Frozen(addr) │
    └─────┬───────┘                └──────┬──────┘
          │                               │
          ↓                               ↓
    ┌─────────────┐                ┌─────────────┐
    │Emit "freeze"│                │Emit "unfreez"│
    │    event    │                │    event    │
    └─────────────┘                └─────────────┘
```

## Data Structure Overview

```
Contract Instance Storage
├── Name: String
├── Symbol: String
├── Decimals: u32
├── Admin: Address
├── TotalSupply: i128
│
├── Balances (Map)
│   ├── Address_1 → Balance_1
│   ├── Address_2 → Balance_2
│   └── Address_N → Balance_N
│
├── Allowances (Map)
│   ├── (Owner_1, Spender_1) → Amount_1
│   ├── (Owner_2, Spender_2) → Amount_2
│   └── (Owner_N, Spender_N) → Amount_N
│
└── Frozen Accounts (Map) ← NEW!
    ├── Address_A → true (frozen)
    ├── Address_B → true (frozen)
    └── ... (unfrozen addresses not stored)
```

## Use Case: Security Response

```
1. Threat Detected
   └─→ Admin monitors suspicious activity
        └─→ Unusual transfer patterns identified

2. Immediate Response
   └─→ Admin calls freeze_account(suspicious_address)
        └─→ Account frozen instantly
             └─→ Further transfers blocked

3. Investigation Period
   └─→ Account balance locked
        └─→ Funds secure during review
             └─→ No tokens can move

4. Resolution
   ├─→ If legitimate:
   │    └─→ Admin calls unfreeze_account(address)
   │         └─→ Normal operations resume
   │
   └─→ If malicious:
        └─→ Account remains frozen
             └─→ Legal/compliance process initiated
```

## Event Timeline Example

```
Time  Event                           Frozen Status    Can Transfer?
────  ─────────────────────────────  ─────────────    ─────────────
T0    Account created                 false            ✓ Yes
T1    Tokens minted                   false            ✓ Yes
T2    Normal transfers                false            ✓ Yes
T3    freeze_account() called         true             ✗ No
T4    Transfer attempt → PANIC        true             ✗ No
T5    Still frozen                    true             ✗ No
T6    unfreeze_account() called       false            ✓ Yes
T7    Normal transfers resume         false            ✓ Yes
```

## Security Considerations

```
┌─────────────────────────────────────────────────┐
│           Authorization Checks                   │
├─────────────────────────────────────────────────┤
│                                                  │
│  freeze_account:                                │
│    ✓ Only admin can call                        │
│    ✓ Requires admin signature                   │
│                                                  │
│  unfreeze_account:                              │
│    ✓ Only admin can call                        │
│    ✓ Requires admin signature                   │
│                                                  │
│  transfer:                                       │
│    ✓ Requires sender signature                  │
│    ✓ Checks frozen status first                 │
│                                                  │
│  transfer_from:                                  │
│    ✓ Requires spender signature                 │
│    ✓ Checks frozen status of 'from' account     │
│    ✓ Checks allowance                           │
│                                                  │
└─────────────────────────────────────────────────┘
```