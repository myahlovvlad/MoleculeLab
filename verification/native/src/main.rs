use chem_descriptors::{Descriptor, MolWt, NumHAcceptors, NumHDonors};
use core_chem::{parse_smiles, BondOrder, Stereo};
use serde_json::{json, Value};
use std::process::ExitCode;

const SCHEMA: &str = "moleculelab.descriptors.v1";
const REVISION: &str = "a3ce63b49751cb7c2d599dd9ff6f6370b83c1029";

fn count(value: f64) -> Option<u64> {
    (value >= 0.0 && value <= f64::from(u32::MAX) && value.fract() == 0.0).then(|| value as u64)
}

fn descriptors(smiles: &str) -> Value {
    let rejected = |status| json!({"schema": SCHEMA, "status": status});
    let Ok(molecule) = parse_smiles(smiles) else {
        return rejected("INVALID_INPUT");
    };
    if molecule.n_atoms() == 0 || molecule.validate().is_err() {
        return rejected("INVALID_INPUT");
    }
    if smiles.contains(['.', ':'])
        || molecule.atoms().any(|(_, atom)| {
            atom.isotope.is_some()
                || atom.stereo != Stereo::None
                || !matches!(atom.element.atomic_number(), 1 | 6 | 7 | 8)
        })
        || molecule.bonds().any(|(_, bond)| {
            bond.stereo != Stereo::None || matches!(bond.order, BondOrder::Other(_))
        })
    {
        return rejected("UNSUPPORTED");
    }

    let atoms: Vec<_> = molecule
        .atoms()
        .map(|(id, atom)| {
            (
                atom.element.atomic_number(),
                atom.formal_charge,
                atom.aromatic,
                molecule.hydrogen_count(id),
            )
        })
        .collect();
    let mut bonds: Vec<_> = molecule
        .bonds()
        .map(|(_, bond)| {
            let a = bond.source.0;
            let b = bond.target.0;
            let order = match bond.order {
                BondOrder::Single => 1,
                BondOrder::Double => 2,
                BondOrder::Triple => 3,
                BondOrder::Aromatic => 4,
                BondOrder::Other(number) => number,
            };
            (a.min(b), a.max(b), order)
        })
        .collect();
    bonds.sort_unstable();
    json!({
        "schema": SCHEMA,
        "status": "OK",
        "identity": {"atoms": atoms, "bonds": bonds},
        "values": {
            "MW": MolWt.compute(&molecule),
            "HBD": count(NumHDonors.compute(&molecule)),
            "HBA": count(NumHAcceptors.compute(&molecule))
        },
        "units": {"MW": "Da", "HBD": "count", "HBA": "count"}
    })
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let reply = match args.as_slice() {
        [flag] if flag == "--identity" => json!({
            "id": "comp-chem",
            "commit": REVISION,
            "adapter_version": env!("CARGO_PKG_VERSION"),
            "rustc": env!("PROBE_RUSTC"),
            "target": env!("PROBE_TARGET")
        }),
        [flag, smiles] if flag == "--smiles" => descriptors(smiles),
        _ => {
            eprintln!("Usage: moleculelab-descriptor-probe --identity | --smiles SMILES");
            return ExitCode::FAILURE;
        }
    };
    println!("{reply}");
    ExitCode::SUCCESS
}
