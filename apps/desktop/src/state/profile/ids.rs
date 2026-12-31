//! Unique account sequence allocation across profile operations.

use less_core::Account;

use crate::state::LessState;

/// Highest numeric suffix used by saved account ids (`acc-offline-3`, `acc-custom-4`, `acc-2`).
///
/// # Arguments
///
/// * `accounts` - Accounts whose trailing numeric id suffixes are inspected.
///
/// # Returns
///
/// The highest parsed suffix, or `0` when no account id ends with a number.
///
/// # Examples
///
/// ```rust,ignore
/// let next = max_account_seq(&state.accounts) + 1;
/// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A positive sequence number not yet used by `acc-offline-<seq>` or `acc-custom-<seq>` ids.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let seq = state.allocate_account_seq();
    /// let account = Account::offline(format!("acc-offline-{seq}"), "Steve");
    /// ```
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
