#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store insurance policy details
#[contracttype]
#[derive(Clone)]
pub struct Policy {
    pub policy_id: u64,
    pub holder: Address,
    pub premium: u64,
    pub coverage: u64,
    pub is_active: bool,
    pub created_at: u64,
}

// Structure to store claim details
#[contracttype]
#[derive(Clone)]
pub struct Claim {
    pub claim_id: u64,
    pub policy_id: u64,
    pub claimer: Address,
    pub amount: u64,
    pub is_approved: bool,
    pub is_paid: bool,
    pub filed_at: u64,
}

// Enum for mapping policy IDs
#[contracttype]
pub enum PolicyBook {
    Policy(u64)
}

// Enum for mapping claim IDs
#[contracttype]
pub enum ClaimBook {
    Claim(u64)
}

// Counter for policy IDs
const POLICY_COUNT: Symbol = symbol_short!("POL_CNT");
// Counter for claim IDs
const CLAIM_COUNT: Symbol = symbol_short!("CLM_CNT");

#[contract]
pub struct InsuranceContract;

#[contractimpl]
impl InsuranceContract {
    
    /// Create a new insurance policy
    pub fn create_policy(env: Env, holder: Address, premium: u64, coverage: u64) -> u64 {
        holder.require_auth();
        
        let mut policy_count: u64 = env.storage().instance().get(&POLICY_COUNT).unwrap_or(0);
        policy_count += 1;
        
        let timestamp = env.ledger().timestamp();
        
        let policy = Policy {
            policy_id: policy_count,
            holder: holder.clone(),
            premium,
            coverage,
            is_active: true,
            created_at: timestamp,
        };
        
        env.storage().instance().set(&PolicyBook::Policy(policy_count), &policy);
        env.storage().instance().set(&POLICY_COUNT, &policy_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Policy Created - ID: {}, Coverage: {}", policy_count, coverage);
        
        policy_count
    }
    
    /// File a claim against an active policy
    pub fn file_claim(env: Env, policy_id: u64, amount: u64) -> u64 {
        let policy = Self::view_policy(env.clone(), policy_id);
        
        // Verify policy exists and is active
        if !policy.is_active || policy.policy_id == 0 {
            log!(&env, "Policy not found or inactive");
            panic!("Policy not found or inactive");
        }
        
        policy.holder.require_auth();
        
        // Check if claim amount is within coverage
        if amount > policy.coverage {
            log!(&env, "Claim amount exceeds coverage limit");
            panic!("Claim amount exceeds coverage");
        }
        
        let mut claim_count: u64 = env.storage().instance().get(&CLAIM_COUNT).unwrap_or(0);
        claim_count += 1;
        
        let timestamp = env.ledger().timestamp();
        
        let claim = Claim {
            claim_id: claim_count,
            policy_id,
            claimer: policy.holder.clone(),
            amount,
            is_approved: false,
            is_paid: false,
            filed_at: timestamp,
        };
        
        env.storage().instance().set(&ClaimBook::Claim(claim_count), &claim);
        env.storage().instance().set(&CLAIM_COUNT, &claim_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Claim Filed - ID: {}, Amount: {}", claim_count, amount);
        
        claim_count
    }
    
    /// Approve a claim (Admin function)
    pub fn approve_claim(env: Env, claim_id: u64) {
        let mut claim = Self::view_claim(env.clone(), claim_id);
        
        if claim.claim_id == 0 {
            log!(&env, "Claim not found");
            panic!("Claim not found");
        }
        
        if claim.is_approved {
            log!(&env, "Claim already approved");
            panic!("Claim already approved");
        }
        
        claim.is_approved = true;
        
        env.storage().instance().set(&ClaimBook::Claim(claim_id), &claim);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Claim Approved - ID: {}", claim_id);
    }
    
    /// Process payout for an approved claim (Admin function)
    pub fn process_payout(env: Env, claim_id: u64) {
        let mut claim = Self::view_claim(env.clone(), claim_id);
        
        if claim.claim_id == 0 {
            log!(&env, "Claim not found");
            panic!("Claim not found");
        }
        
        if !claim.is_approved {
            log!(&env, "Claim not approved yet");
            panic!("Claim not approved");
        }
        
        if claim.is_paid {
            log!(&env, "Claim already paid");
            panic!("Claim already paid");
        }
        
        claim.is_paid = true;
        
        env.storage().instance().set(&ClaimBook::Claim(claim_id), &claim);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Payout Processed - Claim ID: {}, Amount: {}", claim_id, claim.amount);
    }
    
    /// View policy details
    pub fn view_policy(env: Env, policy_id: u64) -> Policy {
        let key = PolicyBook::Policy(policy_id);
        
        env.storage().instance().get(&key).unwrap_or(Policy {
            policy_id: 0,
            holder: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            premium: 0,
            coverage: 0,
            is_active: false,
            created_at: 0,
        })
    }
    
    /// View claim details
    pub fn view_claim(env: Env, claim_id: u64) -> Claim {
        let key = ClaimBook::Claim(claim_id);
        
        env.storage().instance().get(&key).unwrap_or(Claim {
            claim_id: 0,
            policy_id: 0,
            claimer: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            is_approved: false,
            is_paid: false,
            filed_at: 0,
        })
    }
}