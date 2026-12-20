use serde::{Deserialize, Serialize};
use chematic::core::{Atom, AtomIdx, BondOrder, Element, MoleculeBuilder};
use chematic::smiles::{parse, canonical_smiles};
use chematic::chem::{molecular_weight, tpsa, logp_crippen, add_hydrogens};

use chematic_3d::{generate_coords, minimize_mmff94, Coords3D};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Atom3D {
    pub index: usize,
    pub symbol: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    #[serde(default)]
    pub formal_charge: i32,
    #[serde(default)]
    pub x2d: f64,
    #[serde(default)]
    pub y2d: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BondInfo {
    pub begin: usize,
    pub end: usize,
    pub order: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MolBuildResult {
    pub ok: bool,
    pub error: Option<String>,
    pub smiles: Option<String>,
    pub formula: Option<String>,
    pub num_atoms: Option<usize>,
    pub num_bonds: Option<usize>,
    pub atoms: Option<Vec<Atom3D>>,
    pub bonds: Option<Vec<BondInfo>>,
    pub molecular_weight: Option<f64>,
    pub tpsa: Option<f64>,
    pub logp: Option<f64>,
}

fn layout_2d(atom_count: usize, bonds: &[BondInfo], init: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut pos = init.to_vec();
    if pos.len() != atom_count {
        pos.resize(atom_count, (0.0, 0.0));
    }
    let has_spread = pos.iter().any(|p| p.0.abs() > 1e-4 || p.1.abs() > 1e-4);
    if !has_spread {
        let n = atom_count.max(1) as f64;
        for i in 0..atom_count {
            let ang = 2.0 * std::f64::consts::PI * (i as f64) / n;
            pos[i] = (ang.cos() * 1.5, ang.sin() * 1.5);
        }
    }
    let ideal = 1.45_f64;
    for _ in 0..150 {
        let mut fx = vec![0.0_f64; atom_count];
        let mut fy = vec![0.0_f64; atom_count];
        for b in bonds {
            let (i, j) = (b.begin, b.end);
            if i >= atom_count || j >= atom_count {
                continue;
            }
            let dx = pos[j].0 - pos[i].0;
            let dy = pos[j].1 - pos[i].1;
            let d = (dx * dx + dy * dy).sqrt().max(0.1);
            let f = (d - ideal) * 0.5;
            let ux = f * dx / d;
            let uy = f * dy / d;
            fx[i] += ux;
            fy[i] += uy;
            fx[j] -= ux;
            fy[j] -= uy;
        }
        for i in 0..atom_count {
            for j in (i + 1)..atom_count {
                let dx = pos[j].0 - pos[i].0;
                let dy = pos[j].1 - pos[i].1;
                let d2 = (dx * dx + dy * dy).max(0.04);
                let d = d2.sqrt();
                let f = 0.08 / d2;
                let ux = f * dx / d;
                let uy = f * dy / d;
                fx[i] -= ux;
                fy[i] -= uy;
                fx[j] += ux;
                fy[j] += uy;
            }
        }
        let mut cx = 0.0;
        let mut cy = 0.0;
        for i in 0..atom_count {
            pos[i].0 += fx[i].clamp(-0.25, 0.25);
            pos[i].1 += fy[i].clamp(-0.25, 0.25);
            cx += pos[i].0;
            cy += pos[i].1;
        }
        cx /= atom_count.max(1) as f64;
        cy /= atom_count.max(1) as f64;
        for i in 0..atom_count {
            pos[i].0 -= cx;
            pos[i].1 -= cy;
        }
    }
    pos
}

pub fn build_from_smiles(smiles: &str, add_3d: bool) -> MolBuildResult {
    let parsed = match parse(smiles) {
        Ok(m) => m,
        Err(e) => {
            return MolBuildResult {
                ok: false,
                error: Some(format!("Invalid SMILES: {e}")),
                ..Default::default()
            }
        }
    };

    let formula = parsed.total_formula();
    let mol = add_hydrogens(&parsed);

    let coords_3d: Option<Coords3D> = if add_3d && mol.atom_count() > 1 {
        let initial = generate_coords(&mol);
        Some(minimize_mmff94(&mol, initial))
    } else {
        None
    };

    let bonds: Vec<BondInfo> = mol
        .bonds()
        .map(|(_, bond)| BondInfo {
            begin: bond.atom1.0 as usize,
            end: bond.atom2.0 as usize,
            order: match bond.order {
                BondOrder::Single => 1.0,
                BondOrder::Double => 2.0,
                BondOrder::Triple => 3.0,
                BondOrder::Aromatic => 1.5,
                _ => 1.0,
            },
        })
        .collect();

    let init_2d: Vec<(f64, f64)> = mol
        .atoms()
        .map(|(idx, _)| match &coords_3d {
            Some(c) => {
                let p = c.get(idx);
                (p.x, p.y)
            }
            None => (0.0, 0.0),
        })
        .collect();
    let coords_2d = layout_2d(mol.atom_count(), &bonds, &init_2d);

    let atoms: Vec<Atom3D> = mol
        .atoms()
        .map(|(idx, atom)| {
            let (x, y, z) = match &coords_3d {
                Some(c) => {
                    let p = c.get(idx);
                    (p.x, p.y, p.z)
                }
                None => (0.0, 0.0, 0.0),
            };
            let i = idx.0 as usize;
            let (x2d, y2d) = coords_2d.get(i).copied().unwrap_or((0.0, 0.0));
            Atom3D {
                index: i,
                symbol: atom.element.symbol().to_string(),
                x,
                y,
                z,
                formal_charge: atom.charge as i32,
                x2d,
                y2d,
            }
        })
        .collect();

    MolBuildResult {
        ok: true,
        smiles: Some(smiles.to_string()),
        formula: Some(formula),
        num_atoms: Some(atoms.len()),
        num_bonds: Some(bonds.len()),
        atoms: Some(atoms),
        bonds: Some(bonds),
        molecular_weight: Some(molecular_weight(&parsed)),
        tpsa: Some(tpsa(&parsed)),
        logp: Some(logp_crippen(&parsed)),
        ..Default::default()
    }
}

pub fn smiles_from_graph(atoms: Vec<Atom3D>, bonds: Vec<BondInfo>) -> MolBuildResult {
    let mut builder = MoleculeBuilder::new();
    for atom in &atoms {
        if atom.symbol == "H" {
            continue;
        }
        let element = match Element::from_symbol(&atom.symbol) {
            Some(e) => e,
            None => {
                return MolBuildResult {
                    ok: false,
                    error: Some(format!("Unknown element: {}", atom.symbol)),
                    ..Default::default()
                }
            }
        };
        builder.add_atom(Atom::new(element));
    }
    for bond in &bonds {
        let order = match bond.order {
            1.0 => BondOrder::Single,
            2.0 => BondOrder::Double,
            3.0 => BondOrder::Triple,
            1.5 => BondOrder::Aromatic,
            _ => BondOrder::Single,
        };
        if let Err(e) = builder.add_bond(
            AtomIdx(bond.begin as u32),
            AtomIdx(bond.end as u32),
            order,
        ) {
            return MolBuildResult {
                ok: false,
                error: Some(format!("Bond error: {e}")),
                ..Default::default()
            };
        }
    }
    let mol = builder.build();
    let smiles = canonical_smiles(&mol);
    MolBuildResult {
        ok: true,
        smiles: Some(smiles),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cco_has_hydrogens_and_coords() {
        let r = build_from_smiles("CCO", true);
        assert!(r.ok, "build failed: {:?}", r.error);
        let atoms = r.atoms.expect("no atoms");
        let bonds = r.bonds.expect("no bonds");
        assert_eq!(atoms.len(), 9, "CCO with explicit H should have 9 atoms");
        assert_eq!(bonds.len(), 8, "CCO with explicit H should have 8 bonds");
        assert_eq!(r.formula.as_deref(), Some("C2H6O"));
        assert!(atoms.iter().any(|a| a.x != 0.0 || a.y != 0.0 || a.z != 0.0));
        assert!(atoms.iter().any(|a| a.symbol == "H"));
    }
}

