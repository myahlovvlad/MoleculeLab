#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use ml_core::{
    compute::{self, Capability, ExecutionPlan, RunResult}, domain::TaskSpec,
    workspace::{DesktopReply, DesktopRequest, Workspace}, CoreError, ErrorCode,
};
use std::sync::{Arc, Mutex};
use tauri::Manager;

mod chem_bridge;
mod commands;

type WorkspaceState = Arc<Mutex<Workspace>>;

#[tauri::command]
async fn workspace(
    request: DesktopRequest,
    state: tauri::State<'_, WorkspaceState>,
) -> Result<DesktopReply, CoreError> {
    let store = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || {
        store.try_lock().map_err(|error| match error {
            std::sync::TryLockError::WouldBlock => CoreError::new(ErrorCode::Busy, "Another workspace operation is running"),
            std::sync::TryLockError::Poisoned(_) => CoreError::new(ErrorCode::StorageError, "Restart to reopen the local workspace"),
        })?.handle(request)
    }).await.map_err(|error| CoreError::new(ErrorCode::ProviderError, error.to_string()))?
}

#[tauri::command]
fn get_capabilities() -> Vec<Capability> { compute::capabilities() }

#[tauri::command]
fn plan_task(spec: TaskSpec) -> Result<ExecutionPlan, CoreError> { compute::plan(&spec) }

#[tauri::command]
fn execute_confirmed_task(spec: TaskSpec, confirmed_plan_hash: String) -> Result<RunResult, CoreError> {
    compute::execute_confirmed(&spec, &confirmed_plan_hash)
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let directory = app.path().app_local_data_dir()?;
            #[cfg(debug_assertions)]
            let directory = std::env::var_os("MOLECULELAB_WORKSPACE_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or(directory);
            app.manage(Arc::new(Mutex::new(Workspace::open(&directory)?)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_capabilities,
            plan_task,
            execute_confirmed_task,
            workspace,
            commands::parse_editor_molecule,
            commands::graph_to_smiles,
        ])
        .run(tauri::generate_context!())
        .expect("MoleculeLab desktop runtime failed");
}