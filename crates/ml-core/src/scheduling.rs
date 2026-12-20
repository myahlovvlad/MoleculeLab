//! Pure scheduling primitives. Resource reservations are logical estimates,
//! not OS-level enforcement. No background worker is started here.
use crate::{compute::{Capability, ResourceEstimate}, domain::{Operation, ResourceBudget}, CoreError, ErrorCode, Result};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Candidate {
    pub capability: Capability,
    pub estimate: ResourceEstimate,
}

// All candidates must have already passed exact-method scientific qualification.
// In the foundation only AtomFormula has a real candidate.
// Stable deterministic order: estimated latency, memory, threads, provider ID.
pub fn choose<'a>(
    operation: &Operation,
    budget: &ResourceBudget,
    candidates: &'a [Candidate],
) -> Result<&'a Candidate> {
    budget.validate()?;
    let eligible: Vec<_> = candidates.iter().filter(|c| {
        c.capability.available && c.capability.operations.contains(operation)
    }).collect();
    if eligible.is_empty() {
        return Err(CoreError::new(ErrorCode::Unsupported, "No qualified provider for exact requested operation; no fallback"));
    }
    eligible.into_iter()
        .filter(|c| fits(&c.estimate, budget))
        .min_by(|a, b| {
            (a.estimate.time_ms, a.estimate.memory_mib, a.estimate.cpu_threads, &a.capability.provider)
                .cmp(&(b.estimate.time_ms, b.estimate.memory_mib, b.estimate.cpu_threads, &b.capability.provider))
        })
        .ok_or_else(|| CoreError::new(ErrorCode::BudgetExceeded, "Estimated resources exceed declared budget"))
}

fn fits(estimate: &ResourceEstimate, budget: &ResourceBudget) -> bool {
    estimate.cpu_threads > 0 && estimate.memory_mib > 0 &&
    estimate.cpu_threads <= budget.cpu_threads && estimate.memory_mib <= budget.memory_mib &&
    estimate.time_ms <= budget.timeout_ms
}

// Future serialized scheduler can use this to reserve capacity for ready tasks.
// Unknown/missing estimates must be rejected before entering this pool.
#[derive(Debug)]
pub struct ResourcePool {
    cpu_threads: u16,
    memory_mib: u32,
    reservations: BTreeMap<String, (u16, u32)>,
}
impl ResourcePool {
    pub fn new(cpu_threads: u16, memory_mib: u32) -> Result<Self> {
        if cpu_threads == 0 || memory_mib == 0 {
            return Err(CoreError::new(ErrorCode::InvalidInput, "Capacity must be positive"));
        }
        Ok(Self { cpu_threads, memory_mib, reservations: BTreeMap::new() })
    }
    pub fn reserve(&mut self, id: &str, estimate: &ResourceEstimate) -> Result<()> {
        if id.is_empty() || self.reservations.contains_key(id) || estimate.cpu_threads == 0 || estimate.memory_mib == 0 {
            return Err(CoreError::new(ErrorCode::InvalidInput, "Duplicate/empty reservation or missing resource estimate"));
        }
        if estimate.cpu_threads > self.cpu_threads || estimate.memory_mib > self.memory_mib {
            return Err(CoreError::new(ErrorCode::BudgetExceeded, "Insufficient unreserved capacity"));
        }
        self.cpu_threads -= estimate.cpu_threads;
        self.memory_mib -= estimate.memory_mib;
        self.reservations.insert(id.into(), (estimate.cpu_threads, estimate.memory_mib));
        Ok(())
    }
    pub fn release(&mut self, id: &str) -> Result<()> {
        let (threads, memory) = self.reservations.remove(id)
            .ok_or_else(|| CoreError::new(ErrorCode::InvalidInput, "Unknown reservation"))?;
        self.cpu_threads += threads;
        self.memory_mib += memory;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn estimate(time: u64, mem: u32) -> ResourceEstimate {
        ResourceEstimate { cpu_threads: 1, memory_mib: mem, time_ms: time, basis: "synthetic test".into() }
    }
    #[test]
    fn rank_with_budget_never_fallback() {
        let candidate = |id: &str, op: Operation, available: bool, e: ResourceEstimate| Candidate {
            capability: Capability { provider: id.into(), version: "fixture".into(), operations: vec![op], available, reason: "fixture".into() }, estimate: e
        };
        let candidates = vec![
            candidate("correct-but-large", Operation::AtomFormula, true, estimate(1, 128)),
            candidate("correct-fit", Operation::AtomFormula, true, estimate(20, 16)),
            candidate("wrong-operation", Operation::Descriptors, true, estimate(1, 4)),
            candidate("not-available", Operation::AtomFormula, false, estimate(1, 4)),
        ];
        let budget = ResourceBudget { cpu_threads: 1, memory_mib: 64, timeout_ms: 100 };
        assert_eq!(choose(&Operation::AtomFormula, &budget, &candidates).unwrap().capability.provider, "correct-fit");
    }
    #[test]
    fn bounded_reservations() {
        let mut pool = ResourcePool::new(2, 32).unwrap();
        let one = estimate(20, 20);
        pool.reserve("a", &one).unwrap();
        assert!(pool.reserve("a", &one).is_err());
        assert_eq!(pool.reserve("b", &one).unwrap_err().code, ErrorCode::BudgetExceeded);
        pool.release("a").unwrap();
        assert!(pool.release("a").is_err());
        pool.reserve("b", &one).unwrap();
    }
}
