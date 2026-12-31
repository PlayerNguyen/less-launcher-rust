use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use less_core::LogLevel;
use less_error::Result;
use less_http_client::HttpClient;
use less_minecraft::{AssetIndex, DownloadTask, ResolvedVersion};
use less_paths::{AppPaths, safe_join};

use crate::download::download_task;
use crate::error::check_cancelled;
use crate::model::{LaunchRequest, LaunchStage, format_bytes};
use crate::plan::{
    asset_object_tasks, base_tasks, known_total_bytes, read_asset_index_file,
};
use crate::reporter::Reporter;

/// Downloads base game files, parses the asset index and queues asset objects.
///
/// # Arguments
///
/// * `client` - HTTP client used for all resource downloads.
/// * `paths` - Resolved application paths for cache and game directories.
/// * `resolved` - Resolved Minecraft version with library and asset metadata.
/// * `request` - Launch request providing verification flags and endpoint URLs.
/// * `cancel` - Shared cancellation flag checked between download tasks.
/// * `reporter` - Reporter receiving total byte counts, stages and logs.
///
/// # Returns
///
/// `Ok(())` when every queued resource is downloaded, or an error when cancelled or a download fails.
///
/// # Examples
///
/// ```rust,ignore
/// download_resources(&client, &paths, &resolved, &request, &cancel, &mut reporter)?;
/// ```
pub(super) fn download_resources(
    client: &HttpClient,
    paths: &AppPaths,
    resolved: &ResolvedVersion,
    request: &LaunchRequest,
    cancel: &Arc<AtomicBool>,
    reporter: &mut Reporter,
) -> Result<()> {
    let mut queue: VecDeque<DownloadTask> = base_tasks(resolved).into();
    let index_path = resolved
        .asset_index
        .as_ref()
        .map(|index| format!("assets/indexes/{}.json", index.id));
    if let Some(index_path) = &index_path
        && let Some(position) = queue.iter().position(|task| &task.path == index_path)
        && let Some(task) = queue.remove(position)
    {
        // The asset index must be parsed before asset object tasks can be queued.
        queue.push_front(task);
    }
    let initial_tasks: Vec<DownloadTask> = queue.iter().cloned().collect();
    reporter.set_total(known_total_bytes(&initial_tasks));
    reporter.set_stage(LaunchStage::Downloading, true);
    reporter.emit(true);

    let mut loaded_index: Option<AssetIndex> = None;
    while let Some(task) = queue.pop_front() {
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let is_index = index_path.as_deref() == Some(task.path.as_str());
        download_task(
            client,
            paths,
            &task,
            cancel,
            request.verify_every_launch,
            reporter,
        )?;
        if is_index {
            let target = safe_join(paths.root(), &task.path)?;
            let index = read_asset_index_file(&target)?;
            let objects = asset_object_tasks(&index, &request.endpoints.resources_base_url);
            let bytes = known_total_bytes(&objects);
            reporter.add_total(bytes);
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Assets] Queued {} asset objects ({})",
                    objects.len(),
                    format_bytes(bytes)
                ),
            );
            queue.extend(objects);
            loaded_index = Some(index);
        }
    }
    let _ = loaded_index;
    Ok(())
}
