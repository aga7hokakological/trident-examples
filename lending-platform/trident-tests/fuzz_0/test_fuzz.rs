use fuzz_accounts::*;
use trident_fuzz::fuzzing::*;
mod fuzz_accounts;
mod types;
use types::*;

use std::mem::size_of;
use crate::solana_sdk::sysvar::rent::Rent;

use crate::lending_platform::{ 
    BorrowInstructionAccounts, BorrowInstruction, BorrowInstructionData,
    InitializeInstruction, InitializeInstructionAccounts, InitializeInstructionData,
    DepositInstruction, DepositInstructionAccounts, DepositInstructionData
};

#[derive(FuzzTestMethods)]
struct FuzzTest {
    /// Trident client for interacting with the Solana program
    trident: Trident,
    /// Storage for all account addresses used in fuzz testing
    fuzz_accounts: AccountAddresses,
}

#[flow_executor]
impl FuzzTest {
    fn new() -> Self {
        Self {
            trident: Trident::default(),
            fuzz_accounts: AccountAddresses::default(),
        }
    }

    #[init]
    fn start(&mut self) {
        // Perform any initialization here, this method will be executed
        // at the start of each iteration
        let admin = self.fuzz_accounts.authority.insert(&mut self.trident, None);
        self.trident.airdrop(&admin, 1500 * LAMPORTS_PER_SOL);

        let user = self.fuzz_accounts.user.insert(&mut self.trident, None);
        self.trident.airdrop(&user, 150 * LAMPORTS_PER_SOL);

        // Intialize the pool
        let pool = self.fuzz_accounts.pool.insert(
            &mut self.trident,
            Some(PdaSeeds::new(
                &[
                    b"lending_pool",
                ],
                pubkey!("3j86D4zo8yc63aBx9DpkeacpSpNezHWvkF5NT3LTfANa")
            ))
        );

        let acc = self.trident.get_account(&pool);
        let pool_acc_size = acc.data().len();
        let rent_exempt_min = Rent::default().minimum_balance(pool_acc_size);
        let interest_rate_bps = 500;
        let amount = self.trident.random_from_range(rent_exempt_min + 1..100*LAMPORTS_PER_SOL);

        let position = self.fuzz_accounts.position.insert(
            &mut self.trident,
            Some(PdaSeeds::new(
                &[
                    b"user_position",
                    admin.as_ref(),
                ],
                pubkey!("3j86D4zo8yc63aBx9DpkeacpSpNezHWvkF5NT3LTfANa")
            ))
        );

        let user_position = self.fuzz_accounts.position.insert(
            &mut self.trident,
            Some(PdaSeeds::new(
                &[
                    b"user_position",
                    user.as_ref(),
                ],
                pubkey!("3j86D4zo8yc63aBx9DpkeacpSpNezHWvkF5NT3LTfANa")
            ))
        );

        let ix = InitializeInstruction::data(InitializeInstructionData::new(interest_rate_bps))
            .accounts(InitializeInstructionAccounts::new(pool, admin))
            .instruction();

        let res = self.trident.process_transaction(&[ix], Some("Initialize"));

        let ix1 = DepositInstruction::data(DepositInstructionData::new(amount))
            .accounts(DepositInstructionAccounts::new(pool, position, admin))
            .instruction();

        // Initialize user's position so borrow (flow2) can read position.bump
        let user_deposit = self.trident.random_from_range(1_000_000..10 * LAMPORTS_PER_SOL);
        let ix2 = DepositInstruction::data(DepositInstructionData::new(user_deposit))
            .accounts(DepositInstructionAccounts::new(pool, user_position, user))
            .instruction();

        let res1 = self.trident.process_transaction(&[ix1, ix2], Some("DepositTransactions"));
    }

    #[flow]
    fn flow1(&mut self) {
        // Perform logic which is meant to be fuzzed
        // This flow is selected randomly from other flows
        let amount = self.trident.random_from_range(1..100*LAMPORTS_PER_SOL);
        let user = self.fuzz_accounts.user.get(&mut self.trident).unwrap();

        let position = self.fuzz_accounts.position.insert(
            &mut self.trident,
            Some(PdaSeeds::new(
                &[
                    b"user_position",
                    user.as_ref(),
                ],
                pubkey!("3j86D4zo8yc63aBx9DpkeacpSpNezHWvkF5NT3LTfANa")
            ))
        );

        let pool = match self.fuzz_accounts.pool.get(&mut self.trident) {
            Some(v) => v,
            None => return,
        };

        let ix = DepositInstruction::data(DepositInstructionData::new(amount))
            .accounts(DepositInstructionAccounts::new(pool, position, user))
            .instruction();

        let res1 = self.trident.process_transaction(&[ix], Some("Deposit"));
    }

    #[flow]
    fn flow2(&mut self) {
        // Perform logic which is meant to be fuzzed
        // This flow is selected randomly from other flows
        let amount = self.trident.random_from_range(1..25*LAMPORTS_PER_SOL);
        let user = self.fuzz_accounts.user.get(&mut self.trident).unwrap();

        let position = self.fuzz_accounts.position.get(&mut self.trident).unwrap();

        let pool = match self.fuzz_accounts.pool.get(&mut self.trident) {
            Some(v) => v,
            None => return,
        };

        let ix = BorrowInstruction::data(BorrowInstructionData::new(amount))
            .accounts(BorrowInstructionAccounts::new(pool, position, user))
            .instruction();

        let res = self.trident.process_transaction(&[ix], Some("Borrow"));
    }

    #[flow]
    fn flow3(&mut self) {
        let amount = self.trident.random_from_range(1..25*LAMPORTS_PER_SOL);
        let borrow_amt = self.trident.random_from_range(1..25*LAMPORTS_PER_SOL);
        let user = self.fuzz_accounts.user.get(&mut self.trident).unwrap();

        let position = self.fuzz_accounts.position.get(&mut self.trident).unwrap();

        let pool = match self.fuzz_accounts.pool.get(&mut self.trident) {
            Some(v) => v,
            None => return,
        };

        let depositTrxs = DepositInstruction::data(DepositInstructionData::new(amount))
            .accounts(DepositInstructionAccounts::new(pool, position, user))
            .instruction();

        let borrowTrxs = BorrowInstruction::data(BorrowInstructionData::new(borrow_amt))
            .accounts(BorrowInstructionAccounts::new(pool, position, user))
            .instruction();

        let res = self.trident.process_transaction(&[depositTrxs, borrowTrxs], Some("Deposit->Borrow"));
    }

    #[end]
    fn end(&mut self) {
        // Perform any cleanup here, this method will be executed
        // at the end of each iteration
        const EXPECTED_COLLATERAL_FACTOR_BPS: u64 = 8_000;
        const BPS_DIVISOR: u64 = 10_000;

        let Some(position_pubkey) = self.fuzz_accounts.position.get(&mut self.trident) else {
            return;
        };

        let Some(position) = self.trident.get_account_with_type::<UserPosition>(&position_pubkey, 8) else {
            return;
        };

        let max_borrow = position
            .deposited
            .saturating_mul(EXPECTED_COLLATERAL_FACTOR_BPS)
            / BPS_DIVISOR;

        assert!(
            position.borrowed <= max_borrow,
            "INVARIANT VIOLATED: borrowed {} > max_borrow {} (deposited={}, collateral={}%)",
            position.borrowed,
            max_borrow,
            position.deposited,
            EXPECTED_COLLATERAL_FACTOR_BPS / 100,
        );
    }
}

fn main() {
    FuzzTest::fuzz(1000, 100);
}
