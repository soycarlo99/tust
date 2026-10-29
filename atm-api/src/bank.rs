use std::collections::HashMap;

use serde::Serialize;
use thiserror::Error;

const MAX_AMOUNT: u64 = 1_000_000;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Account {
    pub id: u64,
    pub owner: String,
    pub balance: u64,
}

#[derive(Debug, PartialEq, Error)]
pub enum BankError {
    #[error("account {0} was not found")]
    AccountNotFound(u64),
    #[error("amount must be between 1 and {MAX_AMOUNT} cents")]
    InvalidAmount,
    #[error("insufficient funds")]
    InsufficientFunds,
}

#[derive(Debug, Default)]
pub struct Bank {
    accounts: HashMap<u64, Account>,
    last_id: u64,
}

impl Bank {
    pub fn open_account(&mut self, owner: String) -> Account {
        self.last_id += 1;

        let account = Account {
            id: self.last_id,
            owner,
            balance: 0,
        };
        self.accounts.insert(account.id, account.clone());
        account
    }

    pub fn account(&self, id: u64) -> Result<Account, BankError> {
        self.accounts
            .get(&id)
            .cloned()
            .ok_or(BankError::AccountNotFound(id))
    }

    pub fn deposit(&mut self, id: u64, amount: u64) -> Result<Account, BankError> {
        check_amount(amount)?;

        let account = self.account_mut(id)?;
        account.balance += amount;
        Ok(account.clone())
    }

    pub fn withdraw(&mut self, id: u64, amount: u64) -> Result<Account, BankError> {
        check_amount(amount)?;

        let account = self.account_mut(id)?;
        account.balance = account
            .balance
            .checked_sub(amount)
            .ok_or(BankError::InsufficientFunds)?;
        Ok(account.clone())
    }

    fn account_mut(&mut self, id: u64) -> Result<&mut Account, BankError> {
        self.accounts
            .get_mut(&id)
            .ok_or(BankError::AccountNotFound(id))
    }
}

fn check_amount(amount: u64) -> Result<(), BankError> {
    if (1..=MAX_AMOUNT).contains(&amount) {
        Ok(())
    } else {
        Err(BankError::InvalidAmount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bank_with_account() -> (Bank, u64) {
        let mut bank = Bank::default();
        let id = bank.open_account("Alice".to_string()).id;
        bank.deposit(id, 100).unwrap();
        (bank, id)
    }

    #[test]
    fn new_accounts_are_empty_and_have_unique_ids() {
        let mut bank = Bank::default();
        let alice = bank.open_account("Alice".to_string());
        let bob = bank.open_account("Bob".to_string());

        assert_eq!(alice.balance, 0);
        assert_ne!(alice.id, bob.id);
    }

    #[test]
    fn deposit_and_withdraw_change_the_balance() {
        let (mut bank, id) = bank_with_account();

        assert_eq!(bank.deposit(id, 50).unwrap().balance, 150);
        assert_eq!(bank.withdraw(id, 30).unwrap().balance, 120);
        assert_eq!(bank.account(id).unwrap().balance, 120);
    }

    #[test]
    fn withdrawing_too_much_leaves_the_balance_alone() {
        let (mut bank, id) = bank_with_account();

        assert_eq!(bank.withdraw(id, 101), Err(BankError::InsufficientFunds));
        assert_eq!(bank.account(id).unwrap().balance, 100);
    }

    #[test]
    fn invalid_amounts_are_rejected() {
        let (mut bank, id) = bank_with_account();

        assert_eq!(bank.deposit(id, 0), Err(BankError::InvalidAmount));
        assert_eq!(
            bank.deposit(id, MAX_AMOUNT + 1),
            Err(BankError::InvalidAmount)
        );
    }

    #[test]
    fn unknown_accounts_are_not_found() {
        let bank = Bank::default();

        assert_eq!(bank.account(42), Err(BankError::AccountNotFound(42)));
    }
}
