use chem_conformers::{generate_ensemble, GenerationConfig};
use core_chem::{parse_smiles, BondOrder, MolGraph};
use serde_json::{json, Value};
use std::process::ExitCode;

fn sample(molecule: MolGraph) -> Result<Value, String> {
    let atoms: Vec<_> = molecule
        .atoms()
        .map(|(_, atom)| {
            (
                atom.element.atomic_number(),
                atom.formal_charge,
                atom.isotope.unwrap_or(0),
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
                BondOrder::Other(order) => order,
            };
            (a.min(b), a.max(b), order)
        })
        .collect();
    bonds.sort_unstable();
    let conformer = molecule
        .conformer(0)
        .ok_or("Missing generated coordinates")?;
    let coordinates: Vec<_> = conformer
        .coords
        .iter()
        .map(|point| [point.x, point.y, point.z])
        .collect();
    Ok(json!({"atoms": atoms, "bonds": bonds, "coordinates": coordinates}))
}

fn run() -> Result<Value, String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--identity" => Ok(json!({
            "id": "comp-chem",
            "commit": "a3ce63b49751cb7c2d599dd9ff6f6370b83c1029",
            "method": "native classical distance geometry",
            "adapter_version": env!("CARGO_PKG_VERSION"),
            "rustc": env!("PROBE_RUSTC"),
            "target": env!("PROBE_TARGET")
        })),
        [smiles, seed, count] => {
            let config = GenerationConfig {
                seed: seed.parse().map_err(|_| "Invalid seed")?,
                ..GenerationConfig::default()
            };
            let count = count.parse().map_err(|_| "Invalid conformer count")?;
            let molecule = parse_smiles(smiles).map_err(|error| error.to_string())?;
            let samples = generate_ensemble(&molecule, count, &config)
                .map_err(|error| error.to_string())?
                .into_iter()
                .map(sample)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(json!({
                "settings": {
                    "seed": config.seed,
                    "attempts": config.attempts,
                    "max_iterations": config.max_iterations,
                    "max_bound_violation_A": config.max_bound_violation
                },
                "samples": samples
            }))
        }
        _ => Err("Usage: conformer-probe --identity | SMILES SEED COUNT".into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(reply) => {
            println!("{reply}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
