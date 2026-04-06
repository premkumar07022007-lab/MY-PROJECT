.

📝 Project Description
The Subscription Payment System is a smart contract designed to handle automated, periodic token transfers on the Stellar network. It solves the "pull-payment" challenge in Web3 by allowing providers to collect fees from subscribers based on a pre-defined schedule, provided the subscriber has granted the contract a token allowance.

⚙️ What it does
This contract acts as a trustless intermediary between a Subscriber and a Provider:

Authorization: The subscriber gives the contract permission to move a specific amount of tokens.

Scheduling: The subscriber registers their intent (amount, frequency, and provider) on-chain.

Execution: On or after the billing date, the provider (or an automated bot) triggers the payment. The contract verifies the time elapsed and executes the transfer.

Control: The subscriber can cancel the agreement at any time, immediately revoking the contract's ability to process further payments.

✨ Features
Non-Custodial: The contract never "holds" the subscriber's money. Funds move directly from the user to the provider.

Time-Locked Execution: Payments cannot be pulled earlier than the defined interval (e.g., 30 days).

Flexible Assets: Works with any SAC (Stellar Asset Contract) compatible token, including USDC and XLM.

Permissionless Triggering: Anyone can pay the gas to trigger the process_payment function once it is due, enabling easy automation via cron jobs.

Native Security: Built using the Soroban Rust SDK with strict require_auth() checks to prevent unauthorized subscription changes.

🚀 Getting Started
Prerequisites
Rust

Stellar CLI

Target wasm32-unknown-unknown

Installation
Clone the repository:

Bash
git clone https://github.com/your-username/soroban-subscription-system.git
cd soroban-subscription-system
Build the contract:

Bash
stellar contract build
Run tests:

Bash
cargo test
🛠 Usage
1. Initialize Subscription
The user calls subscribe to set up the terms:

Interval: Time in seconds (e.g., 2592000 for 30 days).

Amount: The cost per period.

2. Process Payment
Once the next_payment timestamp is reached, call:

Bash
stellar contract invoke --id <CA6ZJYM2V2XYIBFEQ3IIREFCBO2REWMSB3QALL3MOJA7KKFJB72YHKEW> --source <PROVIDER_KEY> -- \
  process_payment --subscriber <SUBSCRIBER_ADDRESS>
🔗 Deployed Smart Contract Link
Subscription Payment System: [XXXXXX] (Replace with your Lab or Mainnet contract ID)

📜 License
This project is licensed under the MIT License.

1. Contract address:CA6ZJYM2V2XYIBFEQ3IIREFCBO2REWMSB3QALL3MOJA7KKFJB72YHKEW
	2. Wallet address:GB4N6U3TOMU5RHSWQV5BSRFJC7VGNFGKXESBIGWWEPXONQFMB5KARQLY
	3. Image:<img width="1920" height="1020" alt="image" src="https://github.com/user-attachments/assets/1fe0dbdc-4338-4105-8e52-3c5ec454382a" />

	4. Link:https://stellar.expert/explorer/testnet/contract/CA6ZJYM2V2XYIBFEQ3IIREFCBO2REWMSB3QALL3MOJA7KKFJB72YHKEW
