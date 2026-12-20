use chem_descriptors::{
    try_calc_logp, Descriptor, HeavyAtomCount, MolWt, NumHAcceptors, NumHDonors, NumRings, Tpsa,
};
use core_chem::{parse_smiles, BondOrder, Stereo};
use serde_json::{json, Value};
use std::process::ExitCode;

mod formats;

const SCHEMA: &str = "moleculelab.descriptors.v1";
const EXTENDED_SCHEMA: &str = "moleculelab.descriptors.v2";
const REVISION: &str = "a3ce63b49751cb7c2d599dd9ff6f6370b83c1029";

fn count(value: f64) -> Option<u64> {
    (value >= 0.0 && value <= f64::from(u32::MAX) && value.fract() == 0.0).then(|| value as u64)
}

fn descriptors(smiles: &str, extended: bool) -> Value {
    let schema = if extended { EXTENDED_SCHEMA } else { SCHEMA };
    let rejected = |status| json!({"schema": schema, "status": status});
    let Ok(molecule) = parse_smiles(smiles) else {
        return rejected("INVALID_INPUT");
    };
    if molecule.n_atoms() == 0 || molecule.validate().is_err() {
        return rejected("INVALID_INPUT");
    }
    if smiles.contains(['.', ':'])
        || molecule.atoms().any(|(_, atom)| {
            atom.isotope.is_some()
                || match atom.stereo {
                    Stereo::None => false,
                    Stereo::TetrahedralAnticlockwise | Stereo::TetrahedralClockwise => !extended,
                    _ => true,
                }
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
    let mut result = json!({
        "schema": schema,
        "status": "OK",
        "identity": {"atoms": atoms, "bonds": bonds},
        "values": {
            "MW": MolWt.compute(&molecule),
            "HBD": count(NumHDonors.compute(&molecule)),
            "HBA": count(NumHAcceptors.compute(&molecule))
        },
        "units": {"MW": "Da", "HBD": "count", "HBA": "count"}
    });
    if extended {
        let tetrahedral: Vec<_> = molecule
            .atoms()
            .filter_map(|(id, atom)| match atom.stereo {
                Stereo::TetrahedralAnticlockwise => Some((id.0, -1)),
                Stereo::TetrahedralClockwise => Some((id.0, 1)),
                _ => None,
            })
            .collect();
        result["identity"]["tetrahedral"] = json!(tetrahedral);
        result["values"]["FormalCharge"] = json!(molecule
            .atoms()
            .map(|(_, atom)| i32::from(atom.formal_charge))
            .sum::<i32>());
        result["values"]["HeavyAtoms"] = json!(count(HeavyAtomCount.compute(&molecule)));
        result["values"]["CycleRank"] = json!(count(NumRings.compute(&molecule)));
        result["values"]["TPSA"] = json!(Tpsa.try_compute(&molecule).ok());
        result["values"]["CrippenLogP"] = json!(try_calc_logp(&molecule).ok());
        result["units"] = json!({
            "MW": "Da", "HBD": "count", "HBA": "count", "FormalCharge": "e", "HeavyAtoms": "count",
            "TPSA": "angstrom^2", "CrippenLogP": "dimensionless", "CycleRank": "count"
        });
    }
    result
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
        [flag, smiles] if flag == "--smiles" => descriptors(smiles, false),
        [flag, smiles] if flag == "--chemistry" => descriptors(smiles, true),
        [flag, format, path] if flag == "--format" => formats::roundtrip(format, path),
        _ => {
            eprintln!("Usage: moleculelab-descriptor-probe --identity | --smiles SMILES | --chemistry SMILES | --format FORMAT PATH");
            return ExitCode::FAILURE;
        }
    };
    println!("{reply}");
    ExitCode::SUCCESS
}
