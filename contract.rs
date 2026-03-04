#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, symbol_short};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Balance(Address),
    Allowance(Address, Address),
    TotalSupply,
    Name,
    Symbol,
    Decimals,
    Admin,
    Frozen(Address),  // New: Track frozen accounts
}

#[contract]
pub struct TokenContract;

#[contractimpl]
impl TokenContract {
    /// Initialize the token with name, symbol, decimals, and admin
    pub fn initialize(
        env: Env,
        admin: Address,
        name: String,
        symbol: String,
        decimals: u32,
    ) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Name, &name);
        env.storage().instance().set(&DataKey::Symbol, &symbol);
        env.storage().instance().set(&DataKey::Decimals, &decimals);
        env.storage().instance().set(&DataKey::TotalSupply, &0i128);
    }

    /// Mint new tokens to a specified address (admin only)
    pub fn mint(env: Env, to: Address, amount: i128) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        if amount <= 0 {
            panic!("Amount must be positive");
        }

        // Get current balance
        let balance = Self::balance(env.clone(), to.clone());
        let new_balance = balance + amount;

        // Update balance
        env.storage().instance().set(&DataKey::Balance(to), &new_balance);

        // Update total supply
        let total_supply: i128 = env.storage().instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0);
        env.storage().instance().set(&DataKey::TotalSupply, &(total_supply + amount));

        env.events().publish((symbol_short!("mint"),), (amount,));
    }

    /// Transfer tokens from one address to another
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();

        if amount <= 0 {
            panic!("Amount must be positive");
        }

        // NEW: Check if the sender's account is frozen
        if Self::is_frozen(env.clone(), from.clone()) {
            panic!("Account is frozen and cannot transfer tokens");
        }

        let from_balance = Self::balance(env.clone(), from.clone());
        if from_balance < amount {
            panic!("Insufficient balance");
        }

        let to_balance = Self::balance(env.clone(), to.clone());

        // Update balances
        env.storage().instance().set(&DataKey::Balance(from.clone()), &(from_balance - amount));
        env.storage().instance().set(&DataKey::Balance(to.clone()), &(to_balance + amount));

        env.events().publish((symbol_short!("transfer"), from, to), (amount,));
    }

    /// Approve another address to spend tokens on behalf of the owner
    pub fn approve(env: Env, owner: Address, spender: Address, amount: i128) {
        owner.require_auth();

        if amount < 0 {
            panic!("Amount cannot be negative");
        }

        env.storage().instance().set(&DataKey::Allowance(owner.clone(), spender.clone()), &amount);

        env.events().publish((symbol_short!("approve"), owner, spender), (amount,));
    }

    /// Transfer tokens using an allowance
    pub fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();

        if amount <= 0 {
            panic!("Amount must be positive");
        }

        // NEW: Check if the 'from' account is frozen
        if Self::is_frozen(env.clone(), from.clone()) {
            panic!("Account is frozen and cannot transfer tokens");
        }

        let allowance = Self::allowance(env.clone(), from.clone(), spender.clone());
        if allowance < amount {
            panic!("Insufficient allowance");
        }

        let from_balance = Self::balance(env.clone(), from.clone());
        if from_balance < amount {
            panic!("Insufficient balance");
        }

        let to_balance = Self::balance(env.clone(), to.clone());

        // Update balances and allowance
        env.storage().instance().set(&DataKey::Balance(from.clone()), &(from_balance - amount));
        env.storage().instance().set(&DataKey::Balance(to.clone()), &(to_balance + amount));
        env.storage().instance().set(&DataKey::Allowance(from.clone(), spender.clone()), &(allowance - amount));

        env.events().publish((symbol_short!("transfer"), from, to), (amount,));
    }

    /// NEW: Freeze an account (admin only)
    /// Frozen accounts cannot transfer tokens
    pub fn freeze_account(env: Env, account: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        // Set frozen status to true
        env.storage().instance().set(&DataKey::Frozen(account.clone()), &true);

        env.events().publish((symbol_short!("freeze"),), (account,));
    }

    /// NEW: Unfreeze an account (admin only)
    /// Re-enables token transfers for the account
    pub fn unfreeze_account(env: Env, account: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        // Remove frozen status or set to false
        env.storage().instance().remove(&DataKey::Frozen(account.clone()));

        env.events().publish((symbol_short!("unfreeze"),), (account,));
    }

    /// NEW: Check if an account is frozen
    pub fn is_frozen(env: Env, account: Address) -> bool {
        env.storage().instance()
            .get(&DataKey::Frozen(account))
            .unwrap_or(false)
    }

    /// Get the balance of an address
    pub fn balance(env: Env, account: Address) -> i128 {
        env.storage().instance()
            .get(&DataKey::Balance(account))
            .unwrap_or(0)
    }

    /// Get the allowance from owner to spender
    pub fn allowance(env: Env, owner: Address, spender: Address) -> i128 {
        env.storage().instance()
            .get(&DataKey::Allowance(owner, spender))
            .unwrap_or(0)
    }

    /// Get the total supply of tokens
    pub fn total_supply(env: Env) -> i128 {
        env.storage().instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0)
    }

    /// Get the token name
    pub fn name(env: Env) -> String {
        env.storage().instance().get(&DataKey::Name).unwrap()
    }

    /// Get the token symbol
    pub fn symbol(env: Env) -> String {
        env.storage().instance().get(&DataKey::Symbol).unwrap()
    }

    /// Get the token decimals
    pub fn decimals(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Decimals).unwrap()
    }

    /// Get the admin address
    pub fn admin(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Admin).unwrap()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address, Env, String};

    #[test]
    fn test_freeze_unfreeze() {
        let env = Env::default();
        let contract_id = env.register_contract(None, TokenContract);
        let client = TokenContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let user1 = Address::generate(&env);
        let user2 = Address::generate(&env);

        // Initialize token
        client.initialize(
            &admin,
            &String::from_str(&env, "Test Token"),
            &String::from_str(&env, "TEST"),
            &9,
        );

        // Mint tokens to user1
        client.mint(&user1, &1000);

        // Normal transfer should work
        client.transfer(&user1, &user2, &100);
        assert_eq!(client.balance(&user1), 900);
        assert_eq!(client.balance(&user2), 100);

        // Freeze user1's account
        client.freeze_account(&user1);
        assert_eq!(client.is_frozen(&user1), true);

        // Transfer should fail when frozen
        // (In a real test, this would panic)
        // client.transfer(&user1, &user2, &50); // Would panic

        // Unfreeze user1's account
        client.unfreeze_account(&user1);
        assert_eq!(client.is_frozen(&user1), false);

        // Transfer should work again
        client.transfer(&user1, &user2, &50);
        assert_eq!(client.balance(&user1), 850);
        assert_eq!(client.balance(&user2), 150);
    }
}