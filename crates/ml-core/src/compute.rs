//! Foundation planner and real bounded native operation. No scheduler/worker claims beyond this module.
use crate::{domain::{Operation, TaskSpec}, provenance::typed_sha256, scheduling::{choose, Candidate}, CoreError, ErrorCode, Result};
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub provider: String,
    pub version: String,
    pub operations: Vec<Operation>,
    pub available: bool,
    pub reason: String,
}
pub fn capabilities() -> Vec<Capability> {
    vec![
        Capability { provider: "native.atom_formula".into(), version: env!("CARGO_PKG_VERSION").into(), operations: vec![Operation::AtomFormula], available: true, reason: "Bounded element count; does not validate bonding or valence".into() },
        unavailable("comp-chem", Operation::Descriptors),
        unavailable("rdkit", Operation::Descriptors),
        unavailable("pyscf", Operation::QuantumSinglePoint),
        unavailable("xtb", Operation::QuantumSinglePoint),
        unavailable("openmm", Operation::MolecularDynamics),
        unavailable("vina", Operation::Docking),
    ]
}
fn unavailable(provider: &str, operation: Operation) -> Capability {
    Capability { provider: provider.into(), version: "not_probed".into(), operations: vec![operation], available: false, reason: "Adapter not implemented or qualified in foundation".into() }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceEstimate {
    pub cpu_threads: u16,
    pub memory_mib: u32,
    pub time_ms: u64,
    pub basis: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionPlan {
    pub provider: String,
    pub provider_version: String,
    pub request_hash: String,
    pub plan_hash: String,
    pub estimate: ResourceEstimate,
    pub requires_user_confirmation: bool,
}

fn estimate_native(spec: &TaskSpec) -> ResourceEstimate {
    // Explicit heuristic, not measured peak RSS or latency. Only for elementary in-memory count.
    ResourceEstimate { cpu_threads: 1, memory_mib: 8,
        time_ms: 10 + (spec.inventory.elements.len() as u64 / 100),
        basis: "conservative foundation heuristic; process RSS and time are not hard-limited".into() }
}

pub fn plan(spec: &TaskSpec) -> Result<ExecutionPlan> {
    spec.validate()?;
    let candidates: Vec<_> = capabilities().into_iter().map(|capability| Candidate {
        capability,
        estimate: estimate_native(spec),
    }).collect();
    let choice = choose(&spec.operation, &spec.budget, &candidates)?;
    let candidate = &choice.capability;
    let estimate = choice.estimate.clone();
    let request_hash = typed_sha256(spec)?;
    let plan_hash = typed_sha256(&(&candidate.provider, &candidate.version, &request_hash, &estimate))?;
    Ok(ExecutionPlan { provider: candidate.provider.clone(), provider_version: candidate.version.clone(), request_hash, plan_hash, estimate, requires_user_confirmation: true })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunResult {
    pub operation: Operation,
    pub provider: String,
    pub provider_version: String,
    pub request_hash: String,
    pub plan_hash: String,
    pub formula: String,
    pub atom_count: usize,
    pub result_sha256: String,
    pub elapsed_micros: u64,
    pub scientific_scope: String,
}

// Call only from a trusted local explicit confirmation path. A plan hash is NOT an authorization token.
// Production side-effecting execution needs server-side scoped approval and worker isolation.
pub fn execute_confirmed(spec: &TaskSpec, confirmed_plan_hash: &str) -> Result<RunResult> {
    let resolved = plan(spec)?;
    if resolved.plan_hash != confirmed_plan_hash {
        return Err(CoreError::new(ErrorCode::ApprovalRequired, "Plan changed or was not confirmed"));
    }
    let start = Instant::now();
    let formula = spec.inventory.formula()?;
    let atom_count = spec.inventory.elements.len();
    let result_sha256 = typed_sha256(&(&resolved.request_hash, &formula, atom_count))?;
    Ok(RunResult {
        operation: spec.operation.clone(), provider: resolved.provider, provider_version: resolved.provider_version,
        request_hash: resolved.request_hash, plan_hash: resolved.plan_hash, formula, atom_count, result_sha256,
        elapsed_micros: start.elapsed().as_micros().min(u64::MAX as u128) as u64,
        scientific_scope: "Element inventory and Hill formula only; not structure, isotope, charge, valence, energy or biological activity validation".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plan_execute_stable_hashes() {
        let spec = TaskSpec::water_example();
        let p = plan(&spec).unwrap();
        let r = execute_confirmed(&spec, &p.plan_hash).unwrap();
        assert_eq!(r.formula, "H2O");
        assert_eq!(r.atom_count, 3);
        assert_eq!(r.result_sha256, execute_confirmed(&spec, &p.plan_hash).unwrap().result_sha256);
    }
    #[test]
    fn rejects_stale_and_unsupported() {
        let mut spec = TaskSpec::water_example();
        let p = plan(&spec).unwrap();
        spec.inventory.elements.push("H".into());
        assert_eq!(execute_confirmed(&spec, &p.plan_hash).unwrap_err().code, ErrorCode::ApprovalRequired);
        spec.operation = Operation::QuantumSinglePoint;
        assert_eq!(plan(&spec).unwrap_err().code, ErrorCode::Unsupported);
    }
    #[test]
    fn rejects_budget_excess() {
        let mut spec = TaskSpec::water_example();
        spec.budget.memory_mib = 1;
        assert_eq!(plan(&spec).unwrap_err().code, ErrorCode::BudgetExceeded);
    }
}
