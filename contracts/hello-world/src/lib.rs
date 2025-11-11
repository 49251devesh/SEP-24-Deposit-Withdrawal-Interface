#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, String, symbol_short};

// Transaction structure to track deposit/withdrawal operations
#[contracttype]
#[derive(Clone)]
pub struct Transaction {
    pub tx_id: u64,
    pub user: Address,
    pub amount: i128,
    pub asset_code: String,
    pub tx_type: String,      // "deposit" or "withdrawal"
    pub status: String,        // "pending", "completed", "failed"
    pub timestamp: u64,
}

// Overall statistics for the anchor service
#[contracttype]
#[derive(Clone)]
pub struct AnchorStats {
    pub total_deposits: u64,
    pub total_withdrawals: u64,
    pub pending_transactions: u64,
    pub total_volume: i128,
}

// Storage keys
const STATS: Symbol = symbol_short!("STATS");
const TX_COUNT: Symbol = symbol_short!("TX_COUNT");

#[contracttype]
pub enum TransactionBook {
    Transaction(u64)
}

#[contract]
pub struct Sep24Contract;

#[contractimpl]
impl Sep24Contract {
    
    // Initialize a deposit transaction
    pub fn initiate_deposit(
        env: Env,
        user: Address,
        amount: i128,
        asset_code: String
    ) -> u64 {
        user.require_auth();
        
        // Validate amount
        if amount <= 0 {
            log!(&env, "Invalid deposit amount");
            panic!("Amount must be greater than zero");
        }
        
        let mut tx_count: u64 = env.storage().instance().get(&TX_COUNT).unwrap_or(0);
        tx_count += 1;
        
        let timestamp = env.ledger().timestamp();
        
        // Create new transaction record
        let transaction = Transaction {
            tx_id: tx_count,
            user: user.clone(),
            amount,
            asset_code: asset_code.clone(),
            tx_type: String::from_str(&env, "deposit"),
            status: String::from_str(&env, "pending"),
            timestamp,
        };
        
        // Update statistics
        let mut stats = Self::get_anchor_stats(env.clone());
        stats.pending_transactions += 1;
        stats.total_deposits += 1;
        
        // Store transaction and stats
        env.storage().instance().set(&TransactionBook::Transaction(tx_count), &transaction);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().set(&TX_COUNT, &tx_count);
        
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Deposit initiated - TX ID: {}", tx_count);
        tx_count
    }
    
    // Initialize a withdrawal transaction
    pub fn initiate_withdrawal(
        env: Env,
        user: Address,
        amount: i128,
        asset_code: String
    ) -> u64 {
        user.require_auth();
        
        // Validate amount
        if amount <= 0 {
            log!(&env, "Invalid withdrawal amount");
            panic!("Amount must be greater than zero");
        }
        
        let mut tx_count: u64 = env.storage().instance().get(&TX_COUNT).unwrap_or(0);
        tx_count += 1;
        
        let timestamp = env.ledger().timestamp();
        
        // Create new transaction record
        let transaction = Transaction {
            tx_id: tx_count,
            user: user.clone(),
            amount,
            asset_code: asset_code.clone(),
            tx_type: String::from_str(&env, "withdrawal"),
            status: String::from_str(&env, "pending"),
            timestamp,
        };
        
        // Update statistics
        let mut stats = Self::get_anchor_stats(env.clone());
        stats.pending_transactions += 1;
        stats.total_withdrawals += 1;
        
        // Store transaction and stats
        env.storage().instance().set(&TransactionBook::Transaction(tx_count), &transaction);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().set(&TX_COUNT, &tx_count);
        
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Withdrawal initiated - TX ID: {}", tx_count);
        tx_count
    }
    
    // Complete a transaction (admin/anchor function)
    pub fn complete_transaction(env: Env, tx_id: u64) {
        let mut transaction = Self::get_transaction(env.clone(), tx_id);
        
        if transaction.tx_id == 0 {
            log!(&env, "Transaction not found");
            panic!("Transaction does not exist");
        }
        
        if transaction.status != String::from_str(&env, "pending") {
            log!(&env, "Transaction already processed");
            panic!("Transaction is not in pending status");
        }
        
        // Update transaction status
        transaction.status = String::from_str(&env, "completed");
        
        // Update statistics
        let mut stats = Self::get_anchor_stats(env.clone());
        stats.pending_transactions -= 1;
        stats.total_volume += transaction.amount;
        
        // Store updated data
        env.storage().instance().set(&TransactionBook::Transaction(tx_id), &transaction);
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Transaction completed - TX ID: {}", tx_id);
    }
    
    // View transaction details
    pub fn get_transaction(env: Env, tx_id: u64) -> Transaction {
        let key = TransactionBook::Transaction(tx_id);
        
        env.storage().instance().get(&key).unwrap_or(Transaction {
            tx_id: 0,
            user: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            asset_code: String::from_str(&env, "N/A"),
            tx_type: String::from_str(&env, "N/A"),
            status: String::from_str(&env, "not_found"),
            timestamp: 0,
        })
    }
    
    // Get anchor statistics
    pub fn get_anchor_stats(env: Env) -> AnchorStats {
        env.storage().instance().get(&STATS).unwrap_or(AnchorStats {
            total_deposits: 0,
            total_withdrawals: 0,
            pending_transactions: 0,
            total_volume: 0,
        })
    }
}

#[cfg(test)]
mod test;