//! Local T01 application service shared by Tauri and the CLI.
use crate::{
    molecule::{self, DescriptorOffer, DescriptorValue, MoleculeRevision},
    provenance::{bytes_sha256, typed_sha256},
    CoreError, ErrorCode, Result,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

const TEMPLATE: &str = "T01.v1";
const MAX_ARTIFACT_BYTES: usize = 1024 * 1024;

#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum DesktopRequest {
    ListProjects,
    CreateProject {
        title: String,
    },
    OpenProject {
        project_id: i64,
    },
    PreviewImport {
        project_id: i64,
        expected_revision: Option<String>,
        smiles: String,
    },
    ImportSmiles {
        project_id: i64,
        expected_revision: Option<String>,
        smiles: String,
    },
    ReadRevision {
        project_id: i64,
        revision_id: String,
    },
    Preview {
        project_id: i64,
        revision_id: String,
    },
    Execute {
        project_id: i64,
        revision_id: String,
        plan_hash: String,
    },
    ReadResult {
        project_id: i64,
        result_id: String,
    },
    Reproduce {
        project_id: i64,
        result_id: String,
    },
    Export {
        project_id: i64,
        result_id: String,
        format: ExportFormat,
    },
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Csv,
    Json,
    Html,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum DesktopReply {
    Projects(Vec<ProjectSummary>),
    Project(ProjectView),
    Molecule(MoleculeRevision),
    Plan(DescriptorPlan),
    Run(DescriptorRun),
    Export(ExportReceipt),
}

#[derive(Debug, Serialize)]
pub struct ProjectSummary {
    pub id: i64,
    pub title: String,
}

#[derive(Debug, Serialize)]
pub struct ProjectView {
    pub project: ProjectSummary,
    pub revision: Option<MoleculeRevision>,
    pub results: Vec<ResultSummary>,
}

#[derive(Debug, Serialize)]
pub struct ResultSummary {
    pub id: String,
    pub revision_id: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DescriptorPlan {
    pub schema_version: u32,
    pub project_id: i64,
    pub revision_id: String,
    pub content_sha256: String,
    pub source_sha256: String,
    pub template: String,
    pub provider: String,
    pub provider_revision: String,
    pub provider_build: String,
    pub method: String,
    pub limitations: String,
    pub offers: Vec<DescriptorOffer>,
    pub atom_count: usize,
    pub cpu_threads: u32,
    pub cache_key: String,
    pub plan_hash: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DescriptorReceipt {
    pub schema_version: u32,
    pub plan: DescriptorPlan,
    pub values: Vec<DescriptorValue>,
}

#[derive(Debug, Serialize)]
pub struct DescriptorRun {
    pub result_id: String,
    pub result: DescriptorReceipt,
    pub cache_hit: bool,
}

#[derive(Debug, Serialize)]
pub struct ExportReceipt {
    pub path: PathBuf,
    pub sha256: String,
}

pub struct Workspace {
    database: Connection,
    directory: PathBuf,
}

impl Workspace {
    pub fn open(directory: &Path) -> Result<Self> {
        fs::create_dir_all(directory).map_err(storage)?;
        let directory = directory.canonicalize().map_err(storage)?;
        let mut database =
            Connection::open(directory.join("workspace.sqlite3")).map_err(storage)?;
        database
            .busy_timeout(Duration::from_secs(3))
            .map_err(storage)?;
        database
            .pragma_update(None, "foreign_keys", true)
            .map_err(storage)?;
        let transaction = database
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        let version: i64 = transaction
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(storage)?;
        match version {
            0 => transaction.execute_batch(
                "CREATE TABLE artifacts (digest TEXT PRIMARY KEY, payload BLOB NOT NULL);
                 CREATE TABLE projects (id INTEGER PRIMARY KEY, title TEXT NOT NULL, current_revision TEXT,
                     FOREIGN KEY (id, current_revision) REFERENCES revisions(project_id, revision_id));
                 CREATE TABLE revisions (
                     project_id INTEGER NOT NULL REFERENCES projects(id), revision_id TEXT NOT NULL,
                     artifact TEXT NOT NULL REFERENCES artifacts(digest),
                     PRIMARY KEY (project_id, revision_id));
                 CREATE TABLE results (
                     project_id INTEGER NOT NULL REFERENCES projects(id), revision_id TEXT NOT NULL,
                     cache_key TEXT NOT NULL, artifact TEXT NOT NULL REFERENCES artifacts(digest),
                     FOREIGN KEY (project_id, revision_id) REFERENCES revisions(project_id, revision_id),
                     UNIQUE (project_id, cache_key), UNIQUE (project_id, artifact));
                 PRAGMA user_version = 1;",
            ).map_err(storage)?,
            1 => {}
            _ => return Err(CoreError::new(ErrorCode::Unsupported, "Workspace schema version is unsupported")),
        }
        transaction.commit().map_err(storage)?;
        Ok(Self {
            database,
            directory,
        })
    }

    pub fn handle(&mut self, request: DesktopRequest) -> Result<DesktopReply> {
        match request {
            DesktopRequest::ListProjects => {
                let mut query = self
                    .database
                    .prepare("SELECT id,title FROM projects ORDER BY id DESC")
                    .map_err(storage)?;
                let projects = query
                    .query_map([], |row| {
                        Ok(ProjectSummary {
                            id: row.get(0)?,
                            title: row.get(1)?,
                        })
                    })
                    .map_err(storage)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(storage)?;
                Ok(DesktopReply::Projects(projects))
            }
            DesktopRequest::CreateProject { title } => {
                let title = title.trim();
                if title.is_empty() || title.len() > 120 || title.chars().any(char::is_control) {
                    return Err(CoreError::new(
                        ErrorCode::InvalidInput,
                        "Project title must contain 1 to 120 UTF-8 bytes and no control characters",
                    ));
                }
                self.database
                    .execute("INSERT INTO projects(title) VALUES (?)", [title])
                    .map_err(storage)?;
                Ok(DesktopReply::Project(project_view(
                    &self.database,
                    self.database.last_insert_rowid(),
                )?))
            }
            DesktopRequest::OpenProject { project_id } => {
                let transaction = self.database.transaction().map_err(storage)?;
                Ok(DesktopReply::Project(project_view(
                    &transaction,
                    project_id,
                )?))
            }
            DesktopRequest::PreviewImport {
                project_id,
                expected_revision,
                smiles,
            } => {
                check_revision(&self.database, project_id, expected_revision.as_deref())?;
                let molecule = molecule::import_smiles(&smiles)?;
                artifact_bytes(&molecule)?;
                Ok(DesktopReply::Molecule(molecule))
            }
            DesktopRequest::ReadRevision {
                project_id,
                revision_id,
            } => Ok(DesktopReply::Molecule(load_revision(
                &self.database,
                project_id,
                &revision_id,
            )?)),
            DesktopRequest::ImportSmiles {
                project_id,
                expected_revision,
                smiles,
            } => {
                let molecule = molecule::import_smiles(&smiles)?;
                let transaction = self
                    .database
                    .transaction_with_behavior(TransactionBehavior::Immediate)
                    .map_err(storage)?;
                check_revision(&transaction, project_id, expected_revision.as_deref())?;
                let artifact = put_artifact(&transaction, &molecule)?;
                transaction.execute(
                    "INSERT OR IGNORE INTO revisions(project_id,revision_id,artifact) VALUES (?,?,?)",
                    params![project_id, molecule.revision_id, artifact],
                ).map_err(storage)?;
                let persisted = load_revision(&transaction, project_id, &molecule.revision_id)?;
                if persisted.content_sha256 != molecule.content_sha256
                    || persisted.source_sha256 != molecule.source_sha256
                {
                    return Err(integrity("Revision identity is inconsistent"));
                }
                transaction
                    .execute(
                        "UPDATE projects SET current_revision=? WHERE id=?",
                        params![molecule.revision_id, project_id],
                    )
                    .map_err(storage)?;
                let view = project_view(&transaction, project_id)?;
                transaction.commit().map_err(storage)?;
                Ok(DesktopReply::Project(view))
            }
            DesktopRequest::Preview {
                project_id,
                revision_id,
            } => {
                let transaction = self.database.transaction().map_err(storage)?;
                let molecule = active_revision(&transaction, project_id, &revision_id)?;
                Ok(DesktopReply::Plan(build_plan(project_id, &molecule)?))
            }
            DesktopRequest::Execute {
                project_id,
                revision_id,
                plan_hash,
            } => {
                let transaction = self
                    .database
                    .transaction_with_behavior(TransactionBehavior::Immediate)
                    .map_err(storage)?;
                let molecule = active_revision(&transaction, project_id, &revision_id)?;
                let plan = build_plan(project_id, &molecule)?;
                if plan.plan_hash != plan_hash {
                    return Err(CoreError::new(
                        ErrorCode::ApprovalRequired,
                        "Preview and approve the current calculation plan",
                    ));
                }
                if !plan.offers.iter().any(|offer| offer.available) {
                    return Err(CoreError::new(
                        ErrorCode::Unsupported,
                        "This structure is outside the qualified T01 methods",
                    ));
                }
                let cached: Option<String> = transaction
                    .query_row(
                        "SELECT artifact FROM results WHERE project_id=? AND cache_key=?",
                        params![project_id, plan.cache_key],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(storage)?;
                if let Some(result_id) = cached {
                    let result = read_result(&transaction, project_id, &result_id)?;
                    if result.plan != plan {
                        return Err(integrity("Cache result does not match the approved plan"));
                    }
                    return Ok(DesktopReply::Run(DescriptorRun {
                        result_id,
                        result,
                        cache_hit: true,
                    }));
                }
                let result = calculate(plan, &molecule)?;
                let result_id = put_artifact(&transaction, &result)?;
                transaction.execute(
                    "INSERT INTO results(project_id,revision_id,cache_key,artifact) VALUES (?,?,?,?)",
                    params![project_id, revision_id, result.plan.cache_key, result_id],
                ).map_err(storage)?;
                transaction.commit().map_err(storage)?;
                Ok(DesktopReply::Run(DescriptorRun {
                    result_id,
                    result,
                    cache_hit: false,
                }))
            }
            DesktopRequest::ReadResult {
                project_id,
                result_id,
            } => {
                let transaction = self.database.transaction().map_err(storage)?;
                let result = read_result(&transaction, project_id, &result_id)?;
                Ok(DesktopReply::Run(DescriptorRun {
                    result_id,
                    result,
                    cache_hit: false,
                }))
            }
            DesktopRequest::Reproduce {
                project_id,
                result_id,
            } => {
                let transaction = self.database.transaction().map_err(storage)?;
                let stored = read_result(&transaction, project_id, &result_id)?;
                let revision = load_revision(&transaction, project_id, &stored.plan.revision_id)?;
                transaction.commit().map_err(storage)?;
                let plan = build_plan(project_id, &revision)?;
                if stored.plan != plan {
                    return Err(CoreError::new(
                        ErrorCode::Unsupported,
                        "Exact reproduction requires the original provider build and method",
                    ));
                }
                let result = calculate(plan, &revision)?;
                if typed_sha256(&result)? != result_id {
                    return Err(integrity(
                        "Fresh calculation differs from the stored scientific result",
                    ));
                }
                Ok(DesktopReply::Run(DescriptorRun {
                    result_id,
                    result,
                    cache_hit: false,
                }))
            }
            DesktopRequest::Export {
                project_id,
                result_id,
                format,
            } => {
                let transaction = self.database.transaction().map_err(storage)?;
                let result = read_result(&transaction, project_id, &result_id)?;
                transaction.commit().map_err(storage)?;
                let (extension, bytes) = render_export(&result, &result_id, format)?;
                let sha256 = bytes_sha256(&bytes);
                let directory = self.directory.join("exports");
                fs::create_dir_all(&directory).map_err(storage)?;
                let directory = directory.canonicalize().map_err(storage)?;
                if !directory.starts_with(&self.directory) {
                    return Err(integrity("Export directory is outside the workspace"));
                }
                let path = directory.join(format!("{sha256}.{extension}"));
                publish_export(&directory, &path, &bytes)?;
                Ok(DesktopReply::Export(ExportReceipt { path, sha256 }))
            }
        }
    }
}

fn publish_export(directory: &Path, path: &Path, bytes: &[u8]) -> Result<()> {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let temp = directory.join(format!(
        ".export-{}-{}.partial",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed),
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(storage)?;
    let prepared = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    // Linking publishes the complete file without replacing an existing digest.
    let published = prepared.and_then(|()| fs::hard_link(&temp, path));
    let _ = fs::remove_file(&temp);
    match published {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let target = path.canonicalize().map_err(storage)?;
            if !target.starts_with(directory)
                || fs::metadata(&target).map_err(storage)?.len() != bytes.len() as u64
                || fs::read(&target).map_err(storage)? != bytes
            {
                return Err(integrity(
                    "An existing export does not match its content identity",
                ));
            }
            Ok(())
        }
        Err(error) => Err(storage(error)),
    }
}

fn storage(error: impl std::fmt::Display) -> CoreError {
    CoreError::new(ErrorCode::StorageError, error.to_string())
}

fn integrity(message: &str) -> CoreError {
    CoreError::new(ErrorCode::IntegrityError, message)
}

fn missing() -> CoreError {
    CoreError::new(
        ErrorCode::InvalidInput,
        "The requested project or result does not exist",
    )
}

fn artifact_bytes(value: &impl Serialize) -> Result<Vec<u8>> {
    let bytes = serde_json::to_vec(value).map_err(storage)?;
    if bytes.len() > MAX_ARTIFACT_BYTES {
        return Err(CoreError::new(
            ErrorCode::BudgetExceeded,
            "Artifact exceeds the local size limit",
        ));
    }
    Ok(bytes)
}

fn put_artifact(database: &Connection, value: &impl Serialize) -> Result<String> {
    let bytes = artifact_bytes(value)?;
    let digest = bytes_sha256(&bytes);
    database
        .execute(
            "INSERT OR IGNORE INTO artifacts(digest,payload) VALUES (?,?)",
            params![digest, bytes],
        )
        .map_err(storage)?;
    if get_artifact(database, &digest)? != bytes {
        return Err(integrity("Existing artifact bytes differ"));
    }
    Ok(digest)
}

fn get_artifact(database: &Connection, digest: &str) -> Result<Vec<u8>> {
    let bytes: Vec<u8> = database
        .query_row(
            "SELECT payload FROM artifacts WHERE digest=? AND length(payload)<=?",
            params![digest, MAX_ARTIFACT_BYTES as i64],
            |row| row.get(0),
        )
        .optional()
        .map_err(storage)?
        .ok_or_else(|| integrity("Artifact is missing or exceeds the local size limit"))?;
    if bytes_sha256(&bytes) != digest {
        return Err(integrity(
            "Artifact checksum does not match the stored reference",
        ));
    }
    Ok(bytes)
}

fn decode<T: DeserializeOwned>(database: &Connection, digest: &str) -> Result<T> {
    serde_json::from_slice(&get_artifact(database, digest)?)
        .map_err(|_| integrity("Stored artifact has an invalid schema"))
}

fn load_revision(
    database: &Connection,
    project_id: i64,
    revision_id: &str,
) -> Result<MoleculeRevision> {
    let artifact: String = database
        .query_row(
            "SELECT artifact FROM revisions WHERE project_id=? AND revision_id=?",
            params![project_id, revision_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(storage)?
        .ok_or_else(|| integrity("Project references a missing revision"))?;
    let molecule: MoleculeRevision = decode(database, &artifact)?;
    if molecule.revision_id != revision_id {
        return Err(integrity(
            "Stored revision ID does not match the project reference",
        ));
    }
    molecule
        .validate_snapshot()
        .map_err(|error| integrity(&format!("Stored molecular revision is invalid: {error}")))?;
    Ok(molecule)
}

fn project_record(
    database: &Connection,
    project_id: i64,
) -> Result<(ProjectSummary, Option<String>)> {
    database
        .query_row(
            "SELECT title,current_revision FROM projects WHERE id=?",
            [project_id],
            |row| {
                Ok((
                    ProjectSummary {
                        id: project_id,
                        title: row.get(0)?,
                    },
                    row.get(1)?,
                ))
            },
        )
        .optional()
        .map_err(storage)?
        .ok_or_else(missing)
}

fn project_view(database: &Connection, project_id: i64) -> Result<ProjectView> {
    let (project, current) = project_record(database, project_id)?;
    let revision = current
        .map(|key| load_revision(database, project_id, &key))
        .transpose()?;
    let mut query = database.prepare(
        "SELECT artifact,revision_id FROM results WHERE project_id=? ORDER BY rowid DESC LIMIT 100",
    ).map_err(storage)?;
    let results = query
        .query_map([project_id], |row| {
            Ok(ResultSummary {
                id: row.get(0)?,
                revision_id: row.get(1)?,
            })
        })
        .map_err(storage)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(storage)?;
    Ok(ProjectView {
        project,
        revision,
        results,
    })
}

fn check_revision(database: &Connection, project_id: i64, expected: Option<&str>) -> Result<()> {
    if project_record(database, project_id)?.1.as_deref() != expected {
        return Err(CoreError::new(
            ErrorCode::StaleRevision,
            "The active molecular revision changed. Reopen the project before continuing.",
        ));
    }
    Ok(())
}

fn active_revision(
    database: &Connection,
    project_id: i64,
    revision_id: &str,
) -> Result<MoleculeRevision> {
    check_revision(database, project_id, Some(revision_id))?;
    load_revision(database, project_id, revision_id)
}

fn build_plan(project_id: i64, molecule: &MoleculeRevision) -> Result<DescriptorPlan> {
    let provider_build = typed_sha256(&(
        molecule::ENGINE_REV,
        bytes_sha256(include_bytes!("molecule.rs")),
        bytes_sha256(include_bytes!("../../../Cargo.lock")),
        env!("ML_RUSTC"),
        env!("ML_TARGET"),
        env!("ML_PROFILE"),
        env!("ML_TARGET_FEATURES"),
    ))?;
    let mut offers = molecule::descriptor_offers(molecule);
    if molecule.parser_revision != molecule::ENGINE_REV {
        for offer in &mut offers {
            offer.available = false;
            offer.reason = Some("The original molecular parser is required".into());
        }
    }
    let mut plan = DescriptorPlan {
        schema_version: 1,
        project_id,
        revision_id: molecule.revision_id.clone(),
        content_sha256: molecule.content_sha256.clone(),
        source_sha256: molecule.source_sha256.clone(),
        template: TEMPLATE.into(),
        provider: "comp-chem".into(),
        provider_revision: molecule::ENGINE_REV.into(),
        provider_build,
        method: molecule::METHOD_ID.into(),
        atom_count: molecule.atoms.len(),
        cpu_threads: 1,
        limitations: molecule::METHOD_LIMITATIONS.into(),
        offers,
        cache_key: String::new(),
        plan_hash: String::new(),
    };
    plan.cache_key = cache_identity(&plan)?;
    plan.plan_hash = approval_identity(&plan)?;
    Ok(plan)
}

fn cache_identity(plan: &DescriptorPlan) -> Result<String> {
    let mut payload = serde_json::to_value(plan).map_err(storage)?;
    let fields = payload
        .as_object_mut()
        .ok_or_else(|| integrity("Plan is not an object"))?;
    for identity in ["project_id", "cache_key", "plan_hash"] {
        fields.remove(identity);
    }
    typed_sha256(&("moleculelab.desktop.scientific-plan.v1", payload))
}

fn approval_identity(plan: &DescriptorPlan) -> Result<String> {
    typed_sha256(&(
        "moleculelab.desktop.approval.v1",
        plan.project_id,
        &plan.cache_key,
    ))
}

fn calculate(plan: DescriptorPlan, molecule: &MoleculeRevision) -> Result<DescriptorReceipt> {
    let values = molecule::descriptors(molecule)?;
    if values.len() != plan.offers.len()
        || values.iter().zip(&plan.offers).any(|(value, offer)| {
            value.id != offer.id
                || value.unit != offer.unit
                || value.value.is_some() != offer.available
        })
    {
        return Err(CoreError::new(
            ErrorCode::ProviderError,
            "The provider response does not match the qualified plan",
        ));
    }
    Ok(DescriptorReceipt {
        schema_version: 1,
        plan,
        values,
    })
}

fn read_result(
    database: &Connection,
    project_id: i64,
    result_id: &str,
) -> Result<DescriptorReceipt> {
    let (revision_id, cache_key): (String, String) = database
        .query_row(
            "SELECT revision_id,cache_key FROM results WHERE project_id=? AND artifact=?",
            params![project_id, result_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(storage)?
        .ok_or_else(missing)?;
    let result: DescriptorReceipt = decode(database, result_id)?;
    if result.schema_version != 1
        || result.plan.project_id != project_id
        || result.plan.revision_id != revision_id
        || result.plan.cache_key != cache_key
        || cache_identity(&result.plan)? != result.plan.cache_key
        || approval_identity(&result.plan)? != result.plan.plan_hash
    {
        return Err(integrity("Stored result provenance is inconsistent"));
    }
    let molecule = load_revision(database, project_id, &revision_id)?;
    if result.plan.content_sha256 != molecule.content_sha256
        || result.plan.source_sha256 != molecule.source_sha256
    {
        return Err(integrity(
            "Result references a different molecular content identity",
        ));
    }
    Ok(result)
}

fn csv_text(text: &str) -> String {
    let dangerous = text
        .trim_start_matches(|c: char| c <= ' ')
        .starts_with(['=', '+', '-', '@'])
        || text.starts_with(['\t', '\r', '\n']);
    format!(
        "\"{}{}\"",
        if dangerous { "'" } else { "" },
        text.replace('"', "\"\"")
    )
}

fn html_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn render_export(
    result: &DescriptorReceipt,
    result_id: &str,
    format: ExportFormat,
) -> Result<(&'static str, Vec<u8>)> {
    match format {
        ExportFormat::Json => {
            let mut report = serde_json::to_value(result).map_err(storage)?;
            report["result_id"] = result_id.into();
            Ok(("json", serde_json::to_vec_pretty(&report).map_err(storage)?))
        }
        ExportFormat::Csv | ExportFormat::Html => {
            let html = matches!(format, ExportFormat::Html);
            let fields = [
                "descriptor",
                "value",
                "unit",
                "diagnostic",
                "revision_id",
                "source_sha256",
                "content_sha256",
                "result_id",
                "plan_hash",
                "cache_key",
                "method",
                "provider_revision",
                "provider_build",
            ];
            let mut body = if html {
                format!("<!doctype html><meta charset=\"utf-8\"><title>MoleculeLab results</title><h1>Molecular properties</h1><table><thead><tr>{}</tr></thead><tbody>",
                        fields.iter().map(|name| format!("<th>{name}</th>")).collect::<String>())
            } else {
                format!("{}\r\n", fields.join(","))
            };
            for entry in &result.values {
                let value = entry
                    .value
                    .as_ref()
                    .map(|v| {
                        v.as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| v.to_string())
                    })
                    .unwrap_or_default();
                let fields = [
                    entry.id.as_str(),
                    &value,
                    &entry.unit,
                    entry.reason.as_deref().unwrap_or(""),
                    &result.plan.revision_id,
                    &result.plan.source_sha256,
                    &result.plan.content_sha256,
                    result_id,
                    &result.plan.plan_hash,
                    &result.plan.cache_key,
                    &result.plan.method,
                    &result.plan.provider_revision,
                    &result.plan.provider_build,
                ];
                if html {
                    body.push_str("<tr>");
                    for field in fields {
                        body.push_str(&format!("<td>{}</td>", html_text(field)));
                    }
                    body.push_str("</tr>");
                } else {
                    let mut cells: Vec<_> = fields.into_iter().map(csv_text).collect();
                    if let Some(serde_json::Value::Number(number)) = &entry.value {
                        cells[1] = number.to_string();
                    }
                    body.push_str(&cells.join(","));
                    body.push_str("\r\n");
                }
            }
            if html {
                body.push_str("</tbody></table>");
            }
            Ok((if html { "html" } else { "csv" }, body.into_bytes()))
        }
    }
}
