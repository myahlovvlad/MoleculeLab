#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use ml_core::{compute::{self, Capability, ExecutionPlan, RunResult}, domain::TaskSpec, CoreError};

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
        .invoke_handler(tauri::generate_handler![get_capabilities, plan_task, execute_confirmed_task])
        .run(tauri::generate_context!())
        .expect("MoleculeLab desktop runtime failed");
}
