#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, symbol_short};
use soroban_sdk::token;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Subscription {
    pub provider: Address,
    pub token: Address,
    pub amount: i128,
    pub interval: u64,       // Interval in seconds
    pub next_payment: u64,   // Unix timestamp of the next due payment
}

#[contract]
pub struct SubscriptionContract;

#[contractimpl]
impl SubscriptionContract {
    /// Initializes a new subscription.
    /// The subscriber must authorize this call.
    pub fn subscribe(
        env: Env,
        subscriber: Address,
        provider: Address,
        token: Address,
        amount: i128,
        interval: u64,
    ) {
        subscriber.require_auth();
        
        let current_time = env.ledger().timestamp();
        
        let sub = Subscription {
            provider,
            token,
            amount,
            interval,
            next_payment: current_time, // First payment can be processed immediately
        };
        
        // Store the subscription using the subscriber's address as the key
        env.storage().persistent().set(&subscriber, &sub);
    }

    /// Processes a subscription payment.
    /// Can be called by anyone (e.g., an automated bot or the provider).
    /// Requires the subscriber to have granted a token allowance to the contract address.
    pub fn process_payment(env: Env, subscriber: Address) {
        // Retrieve the subscription details
        let mut sub: Subscription = env.storage().persistent().get(&subscriber).expect("Subscription not found");
        
        let current_time = env.ledger().timestamp();
        assert!(current_time >= sub.next_payment, "Payment is not due yet");

        // Initialize the token client
        let client = token::Client::new(&env, &sub.token);
        let contract_address = env.current_contract_address();

        // Transfer the tokens using the allowance granted to the contract
        client.transfer_from(&contract_address, &subscriber, &sub.provider, &sub.amount);

        // Update the next payment timestamp
        sub.next_payment = current_time + sub.interval;
        
        // Save the updated subscription state
        env.storage().persistent().set(&subscriber, &sub);
    }

    /// Cancels a subscription.
    /// Only the subscriber can authorize this action.
    pub fn cancel(env: Env, subscriber: Address) {
        subscriber.require_auth();
        
        // Remove the subscription from storage
        env.storage().persistent().remove(&subscriber);
    }
}