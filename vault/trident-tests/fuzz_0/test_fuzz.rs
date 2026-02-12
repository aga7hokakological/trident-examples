use fuzz_accounts::*;
use trident_fuzz::fuzzing::*;
mod fuzz_accounts;
mod types;
use types::*;

use std::mem::size_of;
use crate::solana_sdk::sysvar::rent::Rent;

use crate::vault::{
    DepositInstruction, DepositInstructionData, DepositInstructionAccounts,
    WithdrawInstruction, WithdrawInstructionData, WithdrawInstructionAccounts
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
        let signer = self.fuzz_accounts.signer.insert(&mut self.trident, None);
        self.trident.airdrop(&signer, 150 * LAMPORTS_PER_SOL);
    }

    #[flow]
    fn flow1(&mut self) {
        // Perform logic which is meant to be fuzzed
        // This flow is selected randomly from other flows
        let signer = self.fuzz_accounts.signer.get(&mut self.trident).unwrap();

        let vault = self.fuzz_accounts.vault.insert(
            &mut self.trident,
            Some(PdaSeeds::new(
                &[
                    b"vault",
                    signer.as_ref(),
                ],
                pubkey!("7hpQ5PGwMzKqGTrbPJYP1B2QMSHoxUgF68aZwWVDTJXH"),
            ))
        );
        let account = self.trident.get_account(&vault);
        // Skip if vault already funded
        if account.lamports() > 0 {
            return;
        }
        let vault_account_size = account.data().len();

        let rent_exempt_min = Rent::default().minimum_balance(vault_account_size);

        let amount = self.trident.random_from_range(rent_exempt_min + 1..100*LAMPORTS_PER_SOL);

        let ix = DepositInstruction::data(DepositInstructionData::new(amount))
            .accounts(DepositInstructionAccounts::new(signer, vault))
            .instruction();

        let res = self.trident.process_transaction(&[ix], Some("Deposit"));
    }

    #[flow]
    fn flow2(&mut self) {
        // Perform logic which is meant to be fuzzed
        // This flow is selected randomly from other flows
        let signer = self.fuzz_accounts.signer.get(&mut self.trident).unwrap();

        let vault = self.fuzz_accounts.vault.get(&mut self.trident).unwrap();

        // Skip if vault is empty
        let account = self.trident.get_account(&vault);
        if account.lamports() == 0 {
            return;
        }

        let ix = WithdrawInstruction::data(WithdrawInstructionData::new())
            .accounts(WithdrawInstructionAccounts::new(signer, vault))
            .instruction();

        let res = self.trident.process_transaction(&[ix], Some("Withdraw"));
    }

    #[end]
    fn end(&mut self) {
        // Perform any cleanup here, this method will be executed
        // at the end of each iteration
    }
}

fn main() {
    FuzzTest::fuzz(1000, 100);
}
