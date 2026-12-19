//! RWIR foundation: typed links, single producers and acyclic graph validation.
//! This module does not execute arbitrary workflows.
use crate::{CoreError, ErrorCode, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortType { AtomInventory, Formula, PropertyTable, Spectrum, Trajectory, Scene, Report }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Port { pub name: String, pub kind: PortType }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node { pub id: String, pub inputs: Vec<Port>, pub outputs: Vec<Port> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge { pub from: String, pub output: String, pub to: String, pub input: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow { pub schema_version: u32, pub nodes: Vec<Node>, pub edges: Vec<Edge> }
fn invalid(message: impl Into<String>) -> CoreError { CoreError::new(ErrorCode::InvalidWorkflow, message) }

pub fn validate(workflow: &Workflow) -> Result<Vec<String>> {
    if workflow.schema_version != 1 || workflow.nodes.is_empty() || workflow.nodes.len() > 1000 || workflow.edges.len() > 10000 {
        return Err(invalid("Unsupported schema or workflow bounds exceeded"));
    }
    let mut nodes = BTreeMap::new();
    for node in &workflow.nodes {
        if node.id.is_empty() || nodes.insert(node.id.as_str(), node).is_some() { return Err(invalid("Empty or duplicate node ID")); }
        for ports in [&node.inputs, &node.outputs] {
            let mut names = BTreeSet::new();
            if ports.iter().any(|p| p.name.is_empty() || !names.insert(p.name.as_str())) { return Err(invalid("Empty or duplicate port")); }
        }
    }
    let mut incoming: BTreeMap<&str, usize> = nodes.keys().map(|id| (*id, 0)).collect();
    let mut successors: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut satisfied = BTreeSet::new();
    for edge in &workflow.edges {
        let from = nodes.get(edge.from.as_str()).ok_or_else(|| invalid("Unknown source node"))?;
        let to = nodes.get(edge.to.as_str()).ok_or_else(|| invalid("Unknown destination node"))?;
        let output = from.outputs.iter().find(|p| p.name == edge.output).ok_or_else(|| invalid("Unknown output port"))?;
        let input = to.inputs.iter().find(|p| p.name == edge.input).ok_or_else(|| invalid("Unknown input port"))?;
        if output.kind != input.kind || !satisfied.insert((edge.to.as_str(), edge.input.as_str())) {
            return Err(invalid("Port type mismatch or multiple producers"));
        }
        *incoming.get_mut(edge.to.as_str()).unwrap() += 1;
        successors.entry(edge.from.as_str()).or_default().push(edge.to.as_str());
    }
    for node in &workflow.nodes {
        if node.inputs.iter().any(|p| !satisfied.contains(&(node.id.as_str(), p.name.as_str()))) {
            return Err(invalid("Required input is not connected"));
        }
    }
    let mut ready: VecDeque<&str> = incoming.iter().filter(|(_, n)| **n == 0).map(|(id, _)| *id).collect();
    let mut ordered = Vec::new();
    while let Some(id) = ready.pop_front() {
        ordered.push(id.to_owned());
        if let Some(next) = successors.get(id) {
            for &target in next {
                let n = incoming.get_mut(target).unwrap();
                *n -= 1;
                if *n == 0 { ready.push_back(target); }
            }
        }
    }
    if ordered.len() != nodes.len() { return Err(invalid("Cycle detected")); }
    Ok(ordered)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn port() -> Port { Port { name: "atoms".into(), kind: PortType::AtomInventory } }
    #[test]
    fn typed_link() {
        let w = Workflow { schema_version: 1, nodes: vec![
            Node { id: "import".into(), inputs: vec![], outputs: vec![port()] },
            Node { id: "formula".into(), inputs: vec![port()], outputs: vec![] },
        ], edges: vec![Edge { from: "import".into(), output: "atoms".into(), to: "formula".into(), input: "atoms".into() }] };
        assert_eq!(validate(&w).unwrap(), vec!["import".to_string(), "formula".to_string()]);
        let mut broken = w;
        broken.nodes[1].inputs[0].kind = PortType::Spectrum;
        assert!(validate(&broken).is_err());
    }
    #[test]
    fn cycle_rejected() {
        let w = Workflow { schema_version: 1,
            nodes: ["a", "b"].into_iter().map(|id| Node { id: id.into(), inputs: vec![port()], outputs: vec![port()] }).collect(),
            edges: [("a","b"),("b","a")].into_iter().map(|(a,b)| Edge { from:a.into(), to:b.into(), input:"atoms".into(), output:"atoms".into() }).collect() };
        assert!(validate(&w).is_err());
    }
}
