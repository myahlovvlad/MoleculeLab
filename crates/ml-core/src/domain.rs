use crate::{CoreError, ErrorCode, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA_VERSION: u32 = 1;
pub const MAX_ATOMS: usize = 10_000;
// Explicit, bounded input, not a SMILES parser, valence model or molecular editor.
const ELEMENTS: &[&str] = &["H", "B", "C", "N", "O", "F", "Na", "Mg", "Al", "Si", "P", "S", "Cl", "K", "Ca", "Fe", "Zn", "Br", "I"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtomInventory {
    pub elements: Vec<String>,
}

impl AtomInventory {
    pub fn validate(&self) -> Result<()> {
        if self.elements.is_empty() || self.elements.len() > MAX_ATOMS {
            return Err(CoreError::new(ErrorCode::InvalidInput, "Expected 1..=10000 explicitly specified atoms"));
        }
        if let Some(symbol) = self.elements.iter().find(|s| !ELEMENTS.contains(&s.as_str())) {
            return Err(CoreError::new(ErrorCode::Unsupported, format!("Element {symbol:?} not in foundation allowlist")));
        }
        Ok(())
    }

    // Hill ordering: C, H, then alphabetically when carbon is present; otherwise alphabetic.
    pub fn formula(&self) -> Result<String> {
        self.validate()?;
        let mut counts = BTreeMap::<&str, usize>::new();
        for symbol in &self.elements {
            *counts.entry(symbol.as_str()).or_default() += 1;
        }
        let mut result = String::new();
        let append = |out: &mut String, symbol: &str, count: usize| {
            out.push_str(symbol);
            if count > 1 { out.push_str(&count.to_string()); }
        };
        if counts.contains_key("C") {
            for symbol in ["C", "H"] {
                if let Some(count) = counts.remove(symbol) { append(&mut result, symbol, count); }
            }
        }
        for (symbol, count) in counts { append(&mut result, symbol, count); }
        Ok(result)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    AtomFormula,
    Descriptors,
    QuantumSinglePoint,
    MolecularDynamics,
    Docking,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceBudget {
    pub cpu_threads: u16,
    pub memory_mib: u32,
    pub timeout_ms: u64,
}
impl ResourceBudget {
    pub fn validate(&self) -> Result<()> {
        if self.cpu_threads == 0 || self.memory_mib == 0 || self.timeout_ms == 0 {
            return Err(CoreError::new(ErrorCode::InvalidInput, "All resource limits must be positive"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskSpec {
    pub schema_version: u32,
    pub operation: Operation,
    pub inventory: AtomInventory,
    pub budget: ResourceBudget,
    // Foundation permits no GPU or remote execution. Future validated adapters introduce typed methods.
    pub allow_remote: bool,
}

impl TaskSpec {
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(CoreError::new(ErrorCode::Unsupported, "Unsupported task schema version"));
        }
        self.inventory.validate()?;
        self.budget.validate()?;
        Ok(())
    }

    pub fn water_example() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            operation: Operation::AtomFormula,
            inventory: AtomInventory { elements: ["O", "H", "H"].into_iter().map(str::to_owned).collect() },
            budget: ResourceBudget { cpu_threads: 1, memory_mib: 64, timeout_ms: 1_000 },
            allow_remote: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hill_order() {
        let inventory = AtomInventory { elements: ["O", "H", "C", "H", "C"].into_iter().map(str::to_owned).collect() };
        assert_eq!(inventory.formula().unwrap(), "C2H2O");
        assert_eq!(TaskSpec::water_example().inventory.formula().unwrap(), "H2O");
    }
    #[test]
    fn reject_unknown() {
        let inventory = AtomInventory { elements: vec!["Xx".into()] };
        assert_eq!(inventory.formula().unwrap_err().code, ErrorCode::Unsupported);
    }
}
