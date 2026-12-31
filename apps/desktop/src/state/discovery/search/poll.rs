//! Polling Discovery search jobs and adapting to the selected instance.

use rune::Tx;

use crate::state::LessState;

impl LessState {
/// Polls Discovery work and adapts results to the selected instance context.
/// # Arguments
/// * `x` - Input value.
/// # Returns
/// `true` when Discovery state changed visibly.
/// # Examples
/// ```rust,ignore
/// let _ = value.poll_discovery(/* value */);
/// ```
    pub(crate) fn poll_discovery(&mut self, tx: &mut Tx) -> bool {
        let mut dirty = false;
        if let Some(job) = &self.discovery_job
            && let Some(result) = crate::state::take_worker_result(&job.result)
        {
            self.discovery_job = None;
            match result {
                Ok(page) => self.apply_discovery_page(page),
                Err(error) => {
                    self.discovery_results.clear();
                    self.discovery_total_hits = 0;
                    self.discovery_error = Some(error);
                    self.discovery_loaded = true;
                }
            }
            dirty = true;
        }
        if self.poll_discovery_installs() {
            dirty = true;
        }
        if self.nav != less_core::Nav::Discover {
            return dirty;
        }
        let context = self.discovery_context_now();
        if context != self.discovery_context {
            self.discovery_context = context;
            let loader = self.selected_instance().map(|instance| instance.loader);
            self.discovery_type = Self::default_discovery_type(loader);
            self.reload_discovery(true, tx);
            return true;
        }
        let query_text = self.discovery_query.text.trim().to_string();
        if query_text != self.discovery_applied_query {
            if !self.real_discovery {
                self.reload_discovery(true, tx);
                return true;
            }
            let now = self.clock;
            let due = *self.discovery_query_pending_since.get_or_insert(now)
                + super::QUERY_DEBOUNCE_SECS;
            if now >= due {
                self.reload_discovery(true, tx);
                return true;
            }
            dirty = true;
        } else if self.discovery_query_pending_since.is_some() {
            self.discovery_query_pending_since = None;
            dirty = true;
        }
        if !self.discovery_loaded && self.discovery_job.is_none() {
            self.start_discovery_search(tx);
            self.arm_timers(tx);
            dirty = true;
        }
        dirty
    }
}
