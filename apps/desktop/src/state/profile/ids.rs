//! Unique account sequence allocation across profile operations.

use less_core::Account;

use crate::state::LessState;

/// Highest numeric suffix used by saved account ids (`acc-offline-3`, `acc-custom-4`, `acc-2`).
pub(super) fn max_account_seq(accounts: &[Account]) -> u32 {
    accounts
        .iter()
        .filter_map(|account| account.id.rsplit('-').next())
        .filter_map(|suffix| suffix.parse::<u32>().ok())
        .max()
        .unwrap_or(0)
}

impl LessState {
    /// Returns the next numeric account sequence not used by any existing account id.
    pub(super) fn allocate_account_seq(&mut self) -> u32 {
        let mut seq = self.next_account_seq.max(1);
        loop {
            let offline = format!("acc-offline-{seq}");
            let custom = format!("acc-custom-{seq}");
            let taken = self
                .accounts
                .iter()
                .any(|account| account.id == offline || account.id == custom);
            if !taken {
                self.next_account_seq = seq + 1;
                return seq;
            }
            seq += 1;
        }
    }
}
