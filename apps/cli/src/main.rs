use ml_core::{compute, domain::TaskSpec, data, CoreError, ErrorCode, Result};
use ml_core::workspace::{DesktopRequest, Workspace};
use std::{env, io::{self, Read}};

fn stdin_text() -> Result<String> {
    let mut text = String::new();
    io::stdin().take(1024 * 1024 + 1).read_to_string(&mut text)
        .map_err(|e| CoreError::new(ErrorCode::InvalidInput, e.to_string()))?;
    if text.len() > 1024 * 1024 { return Err(CoreError::new(ErrorCode::InvalidInput, "Input exceeds 1 MiB")); }
    Ok(text)
}
fn render<T: serde::Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value).map_err(|e| CoreError::new(ErrorCode::ProviderError, e.to_string()))?);
    Ok(())
}
fn task() -> Result<TaskSpec> {
    serde_json::from_str(&stdin_text()?).map_err(|e| CoreError::new(ErrorCode::InvalidInput, e.to_string()))
}
fn run() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("capabilities") => render(&compute::capabilities()),
        Some("example") => render(&TaskSpec::water_example()),
        Some("plan") => render(&compute::plan(&task()?)?),
        Some("run") if args.len() == 2 => render(&compute::execute_confirmed(&task()?, &args[1])?),
        Some("pubchem-parse") if args.len() == 3 => {
            let cid = args[1].parse().map_err(|_| CoreError::new(ErrorCode::InvalidInput, "Invalid CID"))?;
            render(&data::parse_pubchem_properties(cid, &args[2], stdin_text()?.as_bytes())?)
        }
        Some("workspace") if args.len() == 2 => {
            let request: DesktopRequest = serde_json::from_str(&stdin_text()?)
                .map_err(|error| CoreError::new(ErrorCode::InvalidInput, error.to_string()))?;
            let mut workspace = Workspace::open(std::path::Path::new(&args[1]))?;
            render(&workspace.handle(request)?)
        }
        _ => Err(CoreError::new(ErrorCode::InvalidInput, "Usage: ml-cli capabilities|example|plan < task.json|run PLAN_HASH < task.json|pubchem-parse CID RETRIEVED_AT < raw.json|workspace DIRECTORY < request.json")),
    }
}
fn main() {
    if let Err(err) = run() {
        eprintln!("{}", serde_json::to_string(&err).unwrap_or_else(|_| err.to_string()));
        std::process::exit(1);
    }
}
