#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env,String, Address, Symbol, symbol_short};

// Structure to store loan details
#[contracttype]
#[derive(Clone)]
pub struct Loan {
    pub loan_id: u64,
    pub borrower: Address,
    pub lender: Address,
    pub principal_amount: u64,
    pub interest_rate: u64, // Annual interest rate in basis points (e.g., 500 = 5%)
    pub collateral_amount: u64,
    pub loan_duration: u64, // Duration in seconds
    pub start_time: u64,
    pub is_active: bool,
    pub is_repaid: bool,
}

// Structure to store platform statistics
#[contracttype]
#[derive(Clone)]
pub struct PlatformStats {
    pub total_loans: u64,
    pub active_loans: u64,
    pub total_volume: u64,
    pub repaid_loans: u64,
}

// Mapping loan ID to loan details
#[contracttype]
pub enum LoanBook {
    Loan(u64)
}

// Constants for storage keys
const LOAN_COUNTER: Symbol = symbol_short!("L_COUNT");
const PLATFORM_STATS: Symbol = symbol_short!("P_STATS");

#[contract]
pub struct LendingPlatform;

#[contractimpl]
impl LendingPlatform {
    
    // Function 1: Create a new loan request
    pub fn create_loan(
        env: Env,
        borrower: Address,
        lender: Address,
        principal_amount: u64,
        interest_rate: u64,
        collateral_amount: u64,
        loan_duration: u64,
    ) -> u64 {
        // Ensure borrower has authorized this transaction
        borrower.require_auth();
        
        // Get current loan counter
        let mut loan_counter: u64 = env.storage().instance().get(&LOAN_COUNTER).unwrap_or(0);
        loan_counter += 1;
        
        // Validate input parameters
        if principal_amount == 0 || collateral_amount == 0 || loan_duration == 0 {
            log!(&env, "Invalid loan parameters");
            panic!("Invalid loan parameters");
        }
        
        // Ensure collateral is at least 120% of principal (basic collateralization ratio)
        if collateral_amount < (principal_amount * 120) / 100 {
            log!(&env, "Insufficient collateral");
            panic!("Insufficient collateral - minimum 120% required");
        }
        
        let current_time = env.ledger().timestamp();
        
        // Create new loan
        let new_loan = Loan {
            loan_id: loan_counter,
            borrower: borrower.clone(),
            lender: lender.clone(),
            principal_amount,
            interest_rate,
            collateral_amount,
            loan_duration,
            start_time: current_time,
            is_active: true,
            is_repaid: false,
        };
        
        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_loans += 1;
        stats.active_loans += 1;
        stats.total_volume += principal_amount;
        
        // Store loan and update counters
        env.storage().instance().set(&LoanBook::Loan(loan_counter), &new_loan);
        env.storage().instance().set(&LOAN_COUNTER, &loan_counter);
        env.storage().instance().set(&PLATFORM_STATS, &stats);
        
        env.storage().instance().extend_ttl(100000, 100000);
        
        log!(&env, "Loan created with ID: {}", loan_counter);
        loan_counter
    }
    
    // Function 2: Repay loan with interest calculation
    pub fn repay_loan(env: Env, loan_id: u64, repayment_amount: u64) {
        let mut loan = Self::get_loan_details(env.clone(), loan_id);
        
        // Validate loan exists and is active
        if loan.loan_id == 0 || !loan.is_active || loan.is_repaid {
            log!(&env, "Invalid or inactive loan");
            panic!("Loan not found or already repaid");
        }
        
        // Ensure borrower is making the repayment
        loan.borrower.require_auth();
        
        let current_time = env.ledger().timestamp();
        let time_elapsed = current_time - loan.start_time;
        
        // Calculate required repayment amount (simple interest)
        let interest_amount = (loan.principal_amount * loan.interest_rate * time_elapsed) / (365 * 24 * 3600 * 10000);
        let total_due = loan.principal_amount + interest_amount;
        
        if repayment_amount < total_due {
            log!(&env, "Insufficient repayment amount. Required: {}", total_due);
            panic!("Insufficient repayment amount");
        }
        
        // Mark loan as repaid
        loan.is_repaid = true;
        loan.is_active = false;
        
        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.active_loans -= 1;
        stats.repaid_loans += 1;
        
        // Store updated loan and statistics
        env.storage().instance().set(&LoanBook::Loan(loan_id), &loan);
        env.storage().instance().set(&PLATFORM_STATS, &stats);
        
        env.storage().instance().extend_ttl(100000, 100000);
        
        log!(&env, "Loan {} repaid successfully", loan_id);
    }
    
    // Function 3: Get loan details by loan ID
    pub fn get_loan_details(env: Env, loan_id: u64) -> Loan {
        let key = LoanBook::Loan(loan_id);
        
        env.storage().instance().get(&key).unwrap_or(Loan {
            loan_id: 0,
            borrower: Address::from_string(&String::from_str(&env, "not_found")),
            lender: Address::from_string(&String::from_str(&env, "not_found")),
            principal_amount: 0,
            interest_rate: 0,
            collateral_amount: 0,
            loan_duration: 0,
            start_time: 0,
            is_active: false,
            is_repaid: false,
        })
    }
    
    // Function 4: Get platform statistics
    pub fn get_platform_stats(env: Env) -> PlatformStats {
        env.storage().instance().get(&PLATFORM_STATS).unwrap_or(PlatformStats {
            total_loans: 0,
            active_loans: 0,
            total_volume: 0,
            repaid_loans: 0,
        })
    }
}