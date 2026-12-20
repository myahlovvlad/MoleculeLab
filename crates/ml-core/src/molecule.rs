//! Versioned SMILES snapshots and the pinned local descriptor provider.

use crate::provenance::{bytes_sha256, typed_sha256};
use crate::{CoreError, ErrorCode, Result};
use chem_descriptors::typed::{Builtin, DescriptorContext, DescriptorOptions, TypedDescriptor};
use chem_descriptors::{
    try_calc_logp, Descriptor, HeavyAtomCount, MolWt, NumHAcceptors, NumHDonors, NumRings, Tpsa,
};
use core_chem::{parse_smiles, BondOrder, MolGraph, Stereo};
use serde::{Deserialize, Serialize};
use serde_json::{json, Number, Value};

pub const ENGINE_REV: &str = "a3ce63b49751cb7c2d599dd9ff6f6370b83c1029";
pub const METHOD_ID: &str = "comp-chem.classic-lipinski-ertl-no-wildman-crippen.v1";
pub const METHOD_LIMITATIONS: &str = concat!(
    "Only the curated Phase I and Phase II SMILES are qualified. Average MW uses the pinned comp-chem ",
    "elemental weights and the parser's graph-external hydrogen counts. Classic Lipinski HBD counts ",
    "H attached to N/O and HBA counts N/O atoms. TPSA uses Ertl N/O fragments. Crippen logP describes ",
    "the supplied graph. Isotope masses, general valence and pH-dependent distribution are outside ",
    "this qualification."
);

const SCHEMA_VERSION: u32 = 1;
const MAX_SMILES_BYTES: usize = 4 * 1024;
const MAX_ATOMS: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Atom {
    pub id: String,
    pub atomic_number: u8,
    pub symbol: String,
    pub isotope: Option<u16>,
    pub formal_charge: i16,
    pub radical_electrons: Option<u8>,
    pub attached_hydrogens: u8,
    pub bracket_hydrogens: Option<u8>,
    pub aromatic: bool,
    pub tetrahedral: Option<Tetrahedral>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tetrahedral {
    /// Graph neighbors in ascending ID order, followed by `None` for attached H.
    pub ligands: [Option<String>; 4],
    /// -1 for anticlockwise or +1 for clockwise around the ordered ligands.
    pub parity: i8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BondKind {
    Single,
    Double,
    Triple,
    Aromatic,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bond {
    pub id: String,
    pub a: String,
    pub b: String,
    pub order: BondKind,
    pub double_bond: Option<DoubleBondStereo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoubleBondStereo {
    /// Graph neighbors of `a` and `b`, without assigning CIP priorities.
    pub left: String,
    pub right: String,
    pub opposite: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryOrigin {
    Imported,
    Generated,
    Optimized,
    UserEdited,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    pub topology_sha256: String,
    pub units: String,
    pub origin: GeometryOrigin,
    pub atom_order: Vec<String>,
    pub xyz_angstrom: Vec<[f64; 3]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoleculeRevision {
    pub schema_version: u32,
    pub revision_id: String,
    pub content_sha256: String,
    pub source_smiles: String,
    pub source_sha256: String,
    pub parser_revision: String,
    pub atoms: Vec<Atom>,
    pub bonds: Vec<Bond>,
    pub geometry: Option<Geometry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DescriptorValue {
    pub id: String,
    pub value: Option<Value>,
    pub unit: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DescriptorOffer {
    pub id: String,
    pub unit: String,
    pub available: bool,
    pub reason: Option<String>,
}

fn invalid(message: impl Into<String>) -> CoreError {
    CoreError::new(ErrorCode::InvalidInput, message)
}

fn unsupported(message: impl Into<String>) -> CoreError {
    CoreError::new(ErrorCode::Unsupported, message)
}

/// Guard syntax the pinned parser accepts with information loss or unchecked arithmetic.
fn check_source(smiles: &str) -> Result<()> {
    if smiles.len() > MAX_SMILES_BYTES {
        return Err(CoreError::new(
            ErrorCode::BudgetExceeded,
            "SMILES exceeds the 4 KiB import limit",
        ));
    }
    let input = smiles.trim();
    if input.is_empty() {
        return Err(invalid("SMILES is empty"));
    }
    if !input.is_ascii() {
        return Err(invalid("SMILES structure tokens must be ASCII"));
    }
    if input.contains(['*', '~', '|', '$', '>']) {
        return Err(unsupported(
            "SMILES query, reaction, or extended notation is unsupported",
        ));
    }
    let bytes = input.as_bytes();
    let bond = |byte| matches!(byte, b'-' | b'=' | b'#' | b':' | b'/' | b'\\');
    let mut cursor = 0;
    let mut previous = None;
    while let Some(&byte) = bytes.get(cursor) {
        cursor += 1;
        if byte == b'[' {
            let end = bytes[cursor..]
                .iter()
                .position(|&byte| byte == b']')
                .ok_or_else(|| invalid("unclosed SMILES bracket atom"))?;
            let atom = &bytes[cursor..cursor + end];
            if atom.contains(&b':') {
                return Err(unsupported("SMILES atom maps and classes are unsupported"));
            }
            if [b"@TH", b"@AL", b"@SP", b"@TB", b"@OH"]
                .iter()
                .any(|class| atom.windows(class.len()).any(|window| window == *class))
            {
                return Err(unsupported("extended atom stereochemistry is unsupported"));
            }
            if atom
                .split(|byte| !matches!(byte, b'+' | b'-'))
                .any(|run| run.len() >= 128)
            {
                return Err(invalid("SMILES formal charge exceeds parser range"));
            }
            cursor += end + 1;
            previous = Some(b']');
            continue;
        }
        if (previous.is_none() && (matches!(byte, b'.' | b'(') || bond(byte)))
            || (previous == Some(b'(')
                && (matches!(byte, b'(' | b')' | b'.' | b'%') || byte.is_ascii_digit()))
            || (previous == Some(b'.') && (matches!(byte, b'.' | b')' | b'(') || bond(byte)))
            || (previous.is_some_and(bond) && (matches!(byte, b'(' | b')') || bond(byte)))
        {
            return Err(invalid(
                "misplaced SMILES bond, branch, or component separator",
            ));
        }
        previous = Some(byte);
    }
    if previous == Some(b'.') {
        return Err(invalid("SMILES ends with an empty component"));
    }
    Ok(())
}

fn parse_graph(smiles: &str) -> Result<MolGraph> {
    check_source(smiles)?;
    let graph = parse_smiles(smiles).map_err(|error| invalid(error.to_string()))?;
    if graph.n_atoms() > MAX_ATOMS {
        return Err(CoreError::new(
            ErrorCode::BudgetExceeded,
            "The local SMILES inspector supports up to 256 atoms",
        ));
    }
    if graph.n_atoms() == 0 || graph.atoms().any(|(_, atom)| atom.isotope == Some(0)) {
        return Err(invalid(
            "SMILES requires a nonempty graph with positive isotope mass numbers",
        ));
    }
    graph
        .validate()
        .map_err(|error| invalid(error.to_string()))?;
    if graph.atoms().any(|(_, atom)| atom.aromatic) {
        let in_ring = core_chem::rings::atom_in_ring(&graph);
        if graph.atoms().any(|(id, atom)| {
            atom.aromatic
                && (!in_ring[id.0 as usize]
                    || !matches!(
                        atom.element.atomic_number(),
                        5 | 6 | 7 | 8 | 15 | 16 | 33 | 34
                    ))
        }) {
            return Err(invalid(
                "Aromatic notation requires a supported atom in a ring",
            ));
        }
    }
    Ok(graph)
}

fn stable_id(index: u32) -> String {
    (index + 1).to_string()
}

fn project_graph(graph: &MolGraph) -> Result<(Vec<Atom>, Vec<Bond>)> {
    let mut atoms = Vec::with_capacity(graph.n_atoms());
    let mut bonds = Vec::with_capacity(graph.n_bonds());
    for (id, atom) in graph.atoms() {
        let attached_hydrogens = graph.hydrogen_count(id);
        let tetrahedral = match atom.stereo {
            Stereo::None => None,
            Stereo::TetrahedralAnticlockwise | Stereo::TetrahedralClockwise => {
                let mut neighbors: Vec<_> = graph.neighbors(id).map(|id| id.0).collect();
                neighbors.sort_unstable();
                if neighbors.len() != 4 && !(neighbors.len() == 3 && attached_hydrogens == 1) {
                    return Err(invalid("invalid tetrahedral ligand count"));
                }
                Some(Tetrahedral {
                    ligands: std::array::from_fn(|i| neighbors.get(i).copied().map(stable_id)),
                    parity: if atom.stereo == Stereo::TetrahedralAnticlockwise {
                        -1
                    } else {
                        1
                    },
                })
            }
            _ => return Err(unsupported("unsupported atom stereochemistry")),
        };
        atoms.push(Atom {
            id: stable_id(id.0),
            atomic_number: atom.element.atomic_number(),
            symbol: atom.element.symbol().into(),
            isotope: atom.isotope,
            formal_charge: i16::from(atom.formal_charge),
            radical_electrons: None,
            attached_hydrogens,
            bracket_hydrogens: atom.explicit_h,
            aromatic: atom.aromatic,
            tetrahedral,
        });
    }
    for (id, bond) in graph.bonds() {
        let order = match bond.order {
            BondOrder::Single => BondKind::Single,
            BondOrder::Double => BondKind::Double,
            BondOrder::Triple => BondKind::Triple,
            BondOrder::Aromatic => BondKind::Aromatic,
            BondOrder::Other(_) => return Err(unsupported("unsupported bond order")),
        };
        let (a, b) = (bond.source.0, bond.target.0);
        let double_bond = graph.double_bond_stereo(id).map(|stereo| {
            let (left, right) = if a < b {
                (stereo.left, stereo.right)
            } else {
                (stereo.right, stereo.left)
            };
            DoubleBondStereo {
                left: stable_id(left.0),
                right: stable_id(right.0),
                opposite: stereo.opposite,
            }
        });
        bonds.push(Bond {
            id: stable_id(id.0),
            a: stable_id(a.min(b)),
            b: stable_id(a.max(b)),
            order,
            double_bond,
        });
    }
    Ok((atoms, bonds))
}

fn topology_sha256(atoms: &[Atom], bonds: &[Bond]) -> Result<String> {
    typed_sha256(&("moleculelab.topology", SCHEMA_VERSION, atoms, bonds))
}

fn revision_id(
    parser_revision: &str,
    source_sha256: &str,
    content_sha256: &str,
    geometry_sha256: Option<&str>,
) -> Result<String> {
    typed_sha256(&(
        "moleculelab.molecule-revision",
        SCHEMA_VERSION,
        parser_revision,
        source_sha256,
        content_sha256,
        geometry_sha256,
    ))
}

pub fn import_smiles(smiles: &str) -> Result<MoleculeRevision> {
    let graph = parse_graph(smiles)?;
    let (atoms, bonds) = project_graph(&graph)?;
    let source_sha256 = bytes_sha256(smiles.as_bytes());
    let content_sha256 = topology_sha256(&atoms, &bonds)?;
    Ok(MoleculeRevision {
        schema_version: SCHEMA_VERSION,
        revision_id: revision_id(ENGINE_REV, &source_sha256, &content_sha256, None)?,
        content_sha256,
        source_smiles: smiles.into(),
        source_sha256,
        parser_revision: ENGINE_REV.into(),
        atoms,
        bonds,
        geometry: None,
    })
}

impl Geometry {
    fn validate(&self, atoms: &[Atom], topology_sha256: &str) -> Result<String> {
        if self.units != "angstrom" {
            return Err(invalid("geometry units must be angstrom"));
        }
        if self.topology_sha256 != topology_sha256
            || self.atom_order.len() != atoms.len()
            || self.xyz_angstrom.len() != atoms.len()
        {
            return Err(invalid(
                "geometry must reference the exact topology and cover every atom",
            ));
        }
        let mut rows: Vec<_> = self.atom_order.iter().zip(&self.xyz_angstrom).collect();
        rows.sort_unstable_by_key(|(id, _)| *id);
        let mut ids: Vec<_> = atoms.iter().map(|atom| &atom.id).collect();
        ids.sort_unstable();
        if rows.iter().map(|(id, _)| *id).ne(ids)
            || rows
                .iter()
                .any(|(_, xyz)| xyz.iter().any(|coord| !coord.is_finite()))
        {
            return Err(invalid(
                "geometry requires unique atom IDs and finite positions",
            ));
        }
        let normalized: Vec<_> = rows
            .into_iter()
            .map(|(id, xyz)| {
                (
                    id,
                    xyz.map(|coordinate| if coordinate == 0.0 { 0.0 } else { coordinate }),
                )
            })
            .collect();
        typed_sha256(&(
            "moleculelab.geometry",
            SCHEMA_VERSION,
            topology_sha256,
            self.origin,
            &self.units,
            normalized,
        ))
    }
}

impl MoleculeRevision {
    pub fn validate(&self) -> Result<()> {
        self.validated_graph().map(|_| ())
    }

    /// Verify stored schema and hashes without requiring the historical parser binary.
    pub fn validate_snapshot(&self) -> Result<()> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(unsupported("unsupported molecule schema"));
        }
        if self.source_sha256 != bytes_sha256(self.source_smiles.as_bytes()) {
            return Err(invalid(
                "SMILES source hash does not match the stored revision",
            ));
        }
        let mut atoms: Vec<_> = self.atoms.iter().collect();
        let mut bonds: Vec<_> = self.bonds.iter().collect();
        atoms.sort_unstable_by_key(|atom| atom.id.parse::<u64>().unwrap_or(u64::MAX));
        bonds.sort_unstable_by_key(|bond| bond.id.parse::<u64>().unwrap_or(u64::MAX));
        let content_sha256 = typed_sha256(&("moleculelab.topology", SCHEMA_VERSION, atoms, bonds))?;
        if content_sha256 != self.content_sha256 {
            return Err(invalid("stored molecular topology hash does not match"));
        }
        let geometry_sha256 = self
            .geometry
            .as_ref()
            .map(|geometry| geometry.validate(&self.atoms, &content_sha256))
            .transpose()?;
        if self.revision_id
            != revision_id(
                &self.parser_revision,
                &self.source_sha256,
                &content_sha256,
                geometry_sha256.as_deref(),
            )?
        {
            return Err(invalid(
                "molecule revision ID does not match the stored snapshot",
            ));
        }
        Ok(())
    }

    fn validated_graph(&self) -> Result<MolGraph> {
        self.validate_snapshot()?;
        if self.parser_revision != ENGINE_REV {
            return Err(unsupported(
                "this operation requires the original molecular parser revision",
            ));
        }
        let graph = parse_graph(&self.source_smiles)?;
        let (atoms, bonds) = project_graph(&graph)?;
        if !same_ids(&atoms, &self.atoms, |atom| &atom.id)
            || !same_ids(&bonds, &self.bonds, |bond| &bond.id)
        {
            return Err(invalid(
                "stored molecular topology does not match its source",
            ));
        }
        Ok(graph)
    }
}

fn same_ids<T: PartialEq>(canonical: &[T], stored: &[T], id: impl Fn(&T) -> &String) -> bool {
    if canonical.len() != stored.len() {
        return false;
    }
    if canonical == stored {
        return true;
    }
    let mut canonical: Vec<_> = canonical.iter().collect();
    let mut stored: Vec<_> = stored.iter().collect();
    canonical.sort_unstable_by(|a, b| id(a).cmp(id(b)));
    stored.sort_unstable_by(|a, b| id(a).cmp(id(b)));
    canonical == stored
}

// Exact as-written applicability from DESC-001..005 and DESC-008..018. Alternate
// SMILES have no qualification here because chemical-equivalence testing is separate.
const PHASE_I: [&str; 5] = ["CCO", "c1ccncc1", "[NH4+]", "CCO[H]", "CC(=O)N"];
const PHASE_II: [&str; 11] = [
    "CCCC",
    "c1ccccc1",
    "C1CCCCC1",
    "CCN",
    "CC(=O)O",
    "CC(=O)[O-]",
    "[NH3+]CC(=O)[O-]",
    "C[C@H](O)C(=O)O",
    "C[C@@H](O)C(=O)O",
    "c1cc[nH]c1",
    "CCCO",
];

type NativeValue = std::result::Result<Value, String>;
type DescriptorMethod = (&'static str, &'static str, fn(&MolGraph) -> NativeValue);

const BASE_METHODS: [DescriptorMethod; 4] = [
    ("Formula", "", |graph| typed_value(Builtin::Formula, graph)),
    ("MW", "Da", |graph| number(MolWt.compute(graph))),
    ("HBD", "count", |graph| count(NumHDonors.compute(graph))),
    ("HBA", "count", |graph| count(NumHAcceptors.compute(graph))),
];

const EXTENDED_METHODS: [DescriptorMethod; 5] = [
    ("TPSA", "angstrom^2", |graph| {
        Tpsa.try_compute(graph)
            .map_err(|error| error.to_string())
            .and_then(number)
    }),
    ("CrippenLogP", "dimensionless", |graph| {
        try_calc_logp(graph)
            .map_err(|error| error.to_string())
            .and_then(number)
    }),
    ("FormalCharge", "e", |graph| {
        typed_value(Builtin::FormalCharge, graph)
    }),
    ("HeavyAtoms", "count", |graph| {
        count(HeavyAtomCount.compute(graph))
    }),
    ("CycleRank", "count", |graph| count(NumRings.compute(graph))),
];

fn number(number: f64) -> NativeValue {
    Number::from_f64(number)
        .map(Value::Number)
        .ok_or_else(|| "Native provider returned a nonfinite value".into())
}

fn count(count: f64) -> NativeValue {
    if (0.0..=f64::from(u32::MAX)).contains(&count) && count.fract() == 0.0 {
        Ok(json!(count as u32))
    } else {
        Err("Native provider returned an invalid count".into())
    }
}

fn typed_value(method: Builtin, graph: &MolGraph) -> NativeValue {
    let options = DescriptorOptions::default();
    serde_json::to_value(method.compute(&DescriptorContext::new(graph, &options))?)
        .map_err(|error| error.to_string())
}

fn qualified_methods(
    molecule: &MoleculeRevision,
) -> impl Iterator<Item = (&'static DescriptorMethod, Option<&'static str>)> {
    let smiles = molecule.source_smiles.trim();
    let phase_ii = PHASE_II.contains(&smiles);
    let base = phase_ii || PHASE_I.contains(&smiles);
    let base_reason =
        (!base).then_some("SMILES is outside the Phase I and Phase II descriptor qualification");
    let extended_reason = base_reason
        .or((!phase_ii).then_some("This method requires a qualified Phase II SMILES fixture"));
    BASE_METHODS
        .iter()
        .map(move |method| (method, base_reason))
        .chain(
            EXTENDED_METHODS
                .iter()
                .map(move |method| (method, extended_reason)),
        )
}

/// List applicability for a validated snapshot before computing descriptors.
pub fn descriptor_offers(molecule: &MoleculeRevision) -> Vec<DescriptorOffer> {
    qualified_methods(molecule)
        .map(|(&(id, unit, _), reason)| DescriptorOffer {
            id: id.into(),
            unit: unit.into(),
            available: reason.is_none(),
            reason: reason.map(str::to_owned),
        })
        .collect()
}

pub fn descriptors(molecule: &MoleculeRevision) -> Result<Vec<DescriptorValue>> {
    let graph = molecule.validated_graph()?;
    Ok(qualified_methods(molecule)
        .map(|(&(id, unit, compute), unavailable)| {
            let result = match unavailable {
                Some(reason) => Err(reason.into()),
                None => compute(&graph),
            };
            let (value, reason) = match result {
                Ok(value) => (Some(value), None),
                Err(reason) => (None, Some(reason)),
            };
            DescriptorValue {
                id: id.into(),
                value,
                unit: unit.into(),
                reason,
            }
        })
        .collect())
}
