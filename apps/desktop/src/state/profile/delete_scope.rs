//! Collects profile and instance scope for permanent profile deletion.

use std::collections::HashSet;
use std::path::PathBuf;

use crate::state::LessState;

/// Instance ids owned by the profile being deleted, from state and saved data.
///
/// # Arguments
///
/// * `state` - Current launcher state with accounts and per-profile instance mappings.
/// * `id` - Identifier of the profile being deleted.
/// * `saved` - Optional persisted profile snapshot for the same profile.
///
/// # Returns
///
/// A deduplicated list of instance ids owned by the profile.
///
/// # Examples
///
/// ```rust,ignore
/// let ids = owned_instance_ids(&state, &profile_id, saved.as_ref());
/// ```
pub(super) fn owned_instance_ids(
    state: &LessState,
    id: &str,
    saved: Option<&less_profile::Profile>,
) -> Vec<String> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    let active = state
        .accounts
        .get(state.active_account)
        .filter(|account| account.id == id)
        .map(|_| state.instances.as_slice())
        .unwrap_or(&[]);
    let mapped = state
        .profile_instances
        .get(id)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let stored = saved
        .map(|profile| profile.instances.as_slice())
        .unwrap_or(&[]);
    for instance in active.iter().chain(mapped.iter()).chain(stored.iter()) {
        if seen.insert(instance.id.clone()) {
            ids.push(instance.id.clone());
        }
    }
    ids
}

/// Instance ids, profile ids and custom dirs owned by all remaining profiles.
///
/// # Arguments
///
/// * `state` - Current launcher state with accounts and per-profile instance mappings.
/// * `saved_data` - Optional persisted profile data for all profiles.
/// * `deleted_index` - Index of the account being deleted, excluded from the result.
///
/// # Returns
///
/// A tuple of remaining instance ids, remaining profile ids and custom instance directories.
///
/// # Examples
///
/// ```rust,ignore
/// let (instances, profiles, dirs) = other_owned_data(&state, &saved_data, deleted_index);
/// ```
pub(super) fn other_owned_data(
    state: &LessState,
    saved_data: &Option<less_profile::ProfileData>,
    deleted_index: usize,
) -> (HashSet<String>, Vec<String>, Vec<PathBuf>) {
    let mut instances = HashSet::new();
    let mut profiles = Vec::new();
    let mut dirs = Vec::new();
    for (index, account) in state.accounts.iter().enumerate() {
        if index == deleted_index {
            continue;
        }
        profiles.push(account.id.clone());
        if let Some(list) = state.profile_instances.get(&account.id) {
            instances.extend(list.iter().map(|instance| instance.id.clone()));
        }
        if let Some(saved) = saved_data.as_ref().and_then(|data| data.find(&account.id)) {
            instances.extend(saved.instances.iter().map(|instance| instance.id.clone()));
            if let Some(dir) = &saved.instances_dir {
                dirs.push(dir.clone());
            }
        }
    }
    (instances, profiles, dirs)
}
