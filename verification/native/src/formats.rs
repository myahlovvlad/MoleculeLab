use chem_io::{read_mol2_string, read_pdb_string, read_sdf_string, read_xyz_string};
use core_chem::{parse_smiles, to_canonical_smiles, BondOrder, MolGraph, Stereo};
use serde_json::{json, Map, Value};

const SCHEMA: &str = "moleculelab.formats.v1";

fn graph(molecule: &MolGraph) -> Value {
    let atoms: Vec<_> = molecule
        .atoms()
        .map(|(index, atom)| {
            json!({
                "element": atom.element.atomic_number(),
                "formal_charge": atom.formal_charge,
                "isotope": atom.isotope.unwrap_or(0),
                "hydrogens": molecule.hydrogen_count(index)
            })
        })
        .collect();
    let tetrahedral: Map<_, _> = molecule
        .atoms()
        .filter_map(|(index, atom)| {
            let parity = match atom.stereo {
                Stereo::TetrahedralClockwise => "CW",
                Stereo::TetrahedralAnticlockwise => "CCW",
                _ => return None,
            };
            Some((index.0.to_string(), json!(parity)))
        })
        .collect();
    let mut bonds: Vec<_> = molecule
        .bonds()
        .map(|(_, bond)| {
            let (a, b) = (bond.source.0, bond.target.0);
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
    let coordinates = molecule.conformer(0).map(|conformer| {
        conformer
            .coords
            .iter()
            .map(|point| [point.x, point.y, point.z])
            .collect::<Vec<_>>()
    });
    let coordinate_unit = coordinates.as_ref().map(|_| "angstrom");
    json!({
        "atoms": atoms,
        "bonds": bonds,
        "tetrahedral": tetrahedral,
        "atom_maps": null,
        "coordinates": coordinates,
        "coordinate_unit": coordinate_unit
    })
}

pub fn roundtrip(format: &str, path: &str) -> Value {
    let failure =
        |status, detail: String| json!({"schema": SCHEMA, "status": status, "diagnostic": detail});
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) => return failure("FIXTURE_IO_ERROR", error.to_string()),
    };
    if format == "smiles" {
        let molecule = match parse_smiles(&content) {
            Ok(molecule) => molecule,
            Err(error) => return failure("PARSE_ERROR", error.to_string()),
        };
        let serialized = to_canonical_smiles(&molecule);
        let reparsed = match parse_smiles(&serialized) {
            Ok(reparsed) => reparsed,
            Err(error) => return failure("ROUNDTRIP_PARSE_ERROR", error.to_string()),
        };
        return json!({
            "schema": SCHEMA, "status": "OK", "graph": graph(&molecule),
            "serialized": serialized, "roundtrip": graph(&reparsed)
        });
    }

    let parsed = match format {
        "mol" | "sdf" => read_sdf_string(&content),
        "xyz" => read_xyz_string(&content),
        "mol2" => read_mol2_string(&content),
        "pdb" => read_pdb_string(&content),
        _ => return failure("UNSUPPORTED_FORMAT", format.to_string()),
    };
    match parsed {
        Ok(records) if records.len() == 1 => {
            json!({"schema": SCHEMA, "status": "OK", "graph": graph(&records[0])})
        }
        Ok(records) => failure(
            "UNSUPPORTED_RECORD_COUNT",
            format!("expected one record, read {}", records.len()),
        ),
        Err(error) => failure("PARSE_ERROR", error.to_string()),
    }
}
