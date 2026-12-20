use ml_core::{
    workspace::{DesktopReply, Workspace},
    ErrorCode,
};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let name = format!(
            "moleculelab-desktop-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        Self(std::env::temp_dir().join(name))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if self.0.is_dir() {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

fn call(store: &mut Workspace, request: Value) -> ml_core::Result<DesktopReply> {
    store.handle(serde_json::from_value(request).unwrap())
}

#[test]
fn create_import_plan_run_reopen_and_export_keep_exact_provenance() {
    let directory = Scratch::new();
    let mut store = Workspace::open(&directory.0).unwrap();
    let DesktopReply::Project(project) = call(
        &mut store,
        json!({"action":"create_project","title":"Ethanol"}),
    )
    .unwrap() else {
        panic!("project reply")
    };
    let id = project.project.id;
    let DesktopReply::Project(imported) = call(
        &mut store,
        json!({"action":"import_smiles","project_id":id,
        "expected_revision":null,"smiles":"CCO"}),
    )
    .unwrap() else {
        panic!("import reply")
    };
    let revision = imported.revision.unwrap();
    assert_eq!(revision.atoms.len(), 3);
    assert!(revision.geometry.is_none());
    let rev = revision.revision_id;
    let DesktopReply::Plan(plan) = call(
        &mut store,
        json!({"action":"preview","project_id":id,
        "revision_id":rev}),
    )
    .unwrap() else {
        panic!("plan reply")
    };
    let command =
        json!({"action":"execute","project_id":id,"revision_id":rev,"plan_hash":plan.plan_hash});
    let DesktopReply::Run(first) = call(&mut store, command.clone()).unwrap() else {
        panic!("run reply")
    };
    assert!(!first.cache_hit);
    assert_eq!(first.result.plan.revision_id, rev);
    assert!(!first.result.values.is_empty());
    let DesktopReply::Run(repeat) = call(&mut store, command.clone()).unwrap() else {
        panic!("cache reply")
    };
    assert!(repeat.cache_hit);
    assert_eq!(first.result_id, repeat.result_id);
    drop(store);

    let mut reopened = Workspace::open(&directory.0).unwrap();
    let DesktopReply::Project(view) = call(
        &mut reopened,
        json!({"action":"open_project","project_id":id}),
    )
    .unwrap() else {
        panic!("open reply")
    };
    assert_eq!(view.revision.unwrap().revision_id, rev);
    assert_eq!(view.results[0].id, first.result_id);
    let DesktopReply::Export(export) = call(
        &mut reopened,
        json!({"action":"export","project_id":id,
        "result_id":first.result_id,"format":"json"}),
    )
    .unwrap() else {
        panic!("export reply")
    };
    let bytes = fs::read(&export.path).unwrap();
    assert_eq!(ml_core::provenance::bytes_sha256(&bytes), export.sha256);
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["plan"]["revision_id"],
        rev
    );

    let DesktopReply::Project(replaced) = call(
        &mut reopened,
        json!({"action":"import_smiles","project_id":id,
        "expected_revision":rev,"smiles":"c1ccncc1"}),
    )
    .unwrap() else {
        panic!("replacement reply")
    };
    assert_eq!(replaced.results[0].id, first.result_id);
    assert_ne!(replaced.revision.unwrap().revision_id, rev);
    let DesktopReply::Run(reproduced) = call(
        &mut reopened,
        json!({
            "action":"reproduce","project_id":id,"result_id":first.result_id,
        }),
    )
    .unwrap() else {
        panic!("reproduction reply")
    };
    assert_eq!(reproduced.result_id, first.result_id);
    assert!(!reproduced.cache_hit);
    assert_eq!(
        call(&mut reopened, command).unwrap_err().code,
        ErrorCode::StaleRevision
    );
}

#[test]
fn invalid_approval_and_corrupted_artifacts_are_rejected() {
    let directory = Scratch::new();
    let mut store = Workspace::open(&directory.0).unwrap();
    let DesktopReply::Project(created) = call(
        &mut store,
        json!({"action":"create_project","title":"Test"}),
    )
    .unwrap() else {
        panic!("project reply")
    };
    let id = created.project.id;
    let DesktopReply::Project(imported) = call(
        &mut store,
        json!({"action":"import_smiles","project_id":id,
        "expected_revision":null,"smiles":"CCO"}),
    )
    .unwrap() else {
        panic!("import reply")
    };
    let revision = imported.revision.unwrap();
    assert_eq!(
        call(
            &mut store,
            json!({"action":"execute","project_id":id,
        "revision_id":revision.revision_id,"plan_hash":"wrong"})
        )
        .unwrap_err()
        .code,
        ErrorCode::ApprovalRequired
    );
    drop(store);
    let database = rusqlite::Connection::open(directory.0.join("workspace.sqlite3")).unwrap();
    database
        .execute("UPDATE artifacts SET payload = X'00'", [])
        .unwrap();
    drop(database);
    let mut damaged = Workspace::open(&directory.0).unwrap();
    assert_eq!(
        call(
            &mut damaged,
            json!({"action":"open_project","project_id":id})
        )
        .unwrap_err()
        .code,
        ErrorCode::IntegrityError
    );
}
