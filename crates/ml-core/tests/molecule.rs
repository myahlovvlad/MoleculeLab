use ml_core::molecule::{
    descriptor_offers, descriptors, import_smiles, BondKind, MoleculeRevision,
};
use ml_core::provenance::{bytes_sha256, typed_sha256};
use ml_core::ErrorCode;
use serde_json::{json, Value};
use std::{fs, path::Path};

#[test]
fn admission_limits_and_aromatic_graph_checks_are_enforced() {
    assert_eq!(
        import_smiles(&"C".repeat(257)).unwrap_err().code,
        ErrorCode::BudgetExceeded
    );
    assert_eq!(
        import_smiles("c").unwrap_err().code,
        ErrorCode::InvalidInput
    );
    assert_eq!(
        import_smiles("[f]").unwrap_err().code,
        ErrorCode::InvalidInput
    );
    assert_eq!(
        import_smiles("C(1)CC1").unwrap_err().code,
        ErrorCode::InvalidInput
    );
    assert!(import_smiles("c1ccccc1").is_ok());
}

#[test]
fn historical_snapshot_can_be_inspected_without_its_parser() {
    let mut molecule = import_smiles("CCO").unwrap();
    molecule.parser_revision = "historical-parser".into();
    molecule.revision_id = typed_sha256(&(
        "moleculelab.molecule-revision",
        molecule.schema_version,
        &molecule.parser_revision,
        &molecule.source_sha256,
        &molecule.content_sha256,
        Option::<&str>::None,
    ))
    .unwrap();
    assert!(molecule.validate_snapshot().is_ok());
    assert_eq!(
        descriptors(&molecule).unwrap_err().code,
        ErrorCode::Unsupported
    );
}

#[test]
fn import_roundtrip_preserves_source_graph_and_absent_geometry() {
    let source = "  CCO[H]\n";
    let molecule = import_smiles(source).unwrap();
    assert_eq!(molecule.source_smiles, source);
    assert_eq!(molecule.source_sha256, bytes_sha256(source.as_bytes()));
    assert!(molecule.geometry.is_none());
    assert_eq!(molecule.atoms[2].attached_hydrogens, 0);
    assert_eq!(molecule.atoms[3].atomic_number, 1);
    assert_eq!(molecule.bonds[2].a, molecule.atoms[2].id);
    assert_eq!(molecule.bonds[2].b, molecule.atoms[3].id);

    let bytes = serde_json::to_vec(&molecule).unwrap();
    let mut restored: MoleculeRevision = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(molecule, restored);
    assert_eq!(
        restored.revision_id,
        import_smiles(source).unwrap().revision_id
    );
    let trimmed = import_smiles("CCO[H]").unwrap();
    assert_eq!(restored.content_sha256, trimmed.content_sha256);
    assert_ne!(restored.revision_id, trimmed.revision_id);
    restored.atoms.reverse();
    restored.bonds.reverse();
    restored.validate().unwrap();
    assert_eq!(
        descriptors(&restored).unwrap(),
        descriptors(&molecule).unwrap()
    );
}

#[test]
fn source_and_topology_integrity_are_checked_on_reopen() {
    let molecule = import_smiles("CCO").unwrap();
    let mut changed = molecule.clone();
    changed.source_smiles = "OCC".into();
    assert_eq!(
        changed.validate().unwrap_err().code,
        ErrorCode::InvalidInput
    );

    changed = molecule.clone();
    changed.atoms[2].id = changed.atoms[1].id.clone();
    assert_eq!(
        changed.validate().unwrap_err().code,
        ErrorCode::InvalidInput
    );
    assert_eq!(
        descriptors(&changed).unwrap_err().code,
        ErrorCode::InvalidInput
    );

    changed = molecule.clone();
    changed.bonds[0].b = "99".into();
    assert_eq!(
        changed.validate().unwrap_err().code,
        ErrorCode::InvalidInput
    );

    let mut value = serde_json::to_value(molecule).unwrap();
    value["geometry"] = json!({
        "topology_sha256": value["content_sha256"],
        "units": "bohr",
        "origin": "imported",
        "atom_order": ["1", "2", "3"],
        "xyz_angstrom": [[0.0,0.0,0.0],[1.0,0.0,0.0],[2.0,0.0,0.0]]
    });
    let mut wrong_units: MoleculeRevision = serde_json::from_value(value).unwrap();
    assert!(wrong_units
        .validate()
        .unwrap_err()
        .message
        .contains("angstrom"));

    let geometry = wrong_units.geometry.as_mut().unwrap();
    geometry.units = "angstrom".into();
    geometry.atom_order[2] = "2".into();
    assert!(wrong_units
        .validate()
        .unwrap_err()
        .message
        .contains("unique atom IDs"));

    let geometry = wrong_units.geometry.as_mut().unwrap();
    geometry.atom_order[2] = "3".into();
    geometry.xyz_angstrom[0][0] = f64::INFINITY;
    assert!(wrong_units
        .validate()
        .unwrap_err()
        .message
        .contains("finite positions"));
}

#[test]
fn preserves_ionic_isotopic_and_stereo_information() {
    let isotope = import_smiles("[13CH4]").unwrap();
    let carbon = &isotope.atoms[0];
    assert_eq!(carbon.isotope, Some(13));
    assert_eq!(carbon.attached_hydrogens, 4);
    assert_eq!(carbon.bracket_hydrogens, Some(4));
    assert!(descriptors(&isotope)
        .unwrap()
        .iter()
        .all(|entry| { entry.value.is_none() && entry.reason.is_some() }));

    let salt = import_smiles("[NH4+].[Cl-]").unwrap();
    assert_eq!(salt.atoms[0].formal_charge, 1);
    assert_eq!(salt.atoms[1].formal_charge, -1);
    assert!(salt.bonds.is_empty());

    let first = import_smiles("C[C@H](O)C(=O)O").unwrap();
    let second = import_smiles("C[C@@H](O)C(=O)O").unwrap();
    let first_center = first.atoms[1].tetrahedral.as_ref().unwrap();
    let second_center = second.atoms[1].tetrahedral.as_ref().unwrap();
    assert_eq!(
        first_center.ligands,
        [Some("1".into()), Some("3".into()), Some("4".into()), None]
    );
    assert_eq!(first_center.ligands, second_center.ligands);
    assert_eq!(first_center.parity, -second_center.parity);
    assert_ne!(first.content_sha256, second.content_sha256);

    let alkene = import_smiles(r"F/C=C\F").unwrap();
    let stereo = alkene.bonds[1].double_bond.as_ref().unwrap();
    assert_eq!(
        (&*stereo.left, &*stereo.right, stereo.opposite),
        ("1", "4", false)
    );
    assert!(import_smiles("FC=CF").unwrap().bonds[1]
        .double_bond
        .is_none());
}

#[test]
fn refuses_invalid_or_lossy_input() {
    for smiles in [
        "", "C(", "[CH5]", "C=O)N", "C11", "C()", "C==C", "C..O", ".C", "(C)",
    ] {
        assert_eq!(
            import_smiles(smiles).unwrap_err().code,
            ErrorCode::InvalidInput,
            "{smiles}"
        );
    }
    for smiles in ["[CH4:1]", "*", "[C@TH1](F)(Cl)(Br)I", "CCO |$a;b;c$|"] {
        assert_eq!(
            import_smiles(smiles).unwrap_err().code,
            ErrorCode::Unsupported,
            "{smiles}"
        );
    }
    assert_eq!(
        import_smiles(&format!("[N{}]", "+".repeat(128)))
            .unwrap_err()
            .code,
        ErrorCode::InvalidInput
    );
}

#[test]
fn rejects_non_ascii_smiles_without_panicking() {
    assert_eq!(
        import_smiles("[é]").unwrap_err().code,
        ErrorCode::InvalidInput
    );
}

#[test]
fn applicability_is_per_method_and_unavailable_is_not_zero() {
    let available = descriptors(&import_smiles("CCO").unwrap()).unwrap();
    assert_eq!(
        available.iter().find(|v| v.id == "Formula").unwrap().value,
        Some(json!("C2H6O"))
    );
    let tpsa = available.iter().find(|v| v.id == "TPSA").unwrap();
    assert_eq!(tpsa.value, None);
    assert!(tpsa.reason.as_ref().unwrap().contains("Phase II"));

    for smiles in ["CO", "OCC", "C1=CC=CC=C1"] {
        assert!(
            descriptors(&import_smiles(smiles).unwrap())
                .unwrap()
                .iter()
                .all(|entry| { entry.value.is_none() && entry.reason.is_some() }),
            "{smiles}"
        );
    }
    let butane = descriptors(&import_smiles("CCCC").unwrap()).unwrap();
    assert_eq!(
        butane
            .iter()
            .find(|v| v.id == "TPSA")
            .unwrap()
            .value
            .as_ref()
            .unwrap()
            .as_f64(),
        Some(0.0)
    );
}

#[test]
fn planned_availability_matches_qualified_descriptor_output() {
    for smiles in ["CCO", "CCCC", "[13CH4]"] {
        let molecule = import_smiles(smiles).unwrap();
        let offers = descriptor_offers(&molecule);
        let output = descriptors(&molecule).unwrap();
        assert_eq!(offers.len(), output.len());
        for (offer, value) in offers.iter().zip(&output) {
            assert_eq!(offer.id, value.id);
            assert_eq!(offer.unit, value.unit);
            assert_eq!(offer.available, value.value.is_some());
            assert_eq!(offer.reason, value.reason);
        }
    }
}

#[test]
fn production_descriptors_match_the_checked_in_reference() {
    let verification = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification");
    let read_json =
        |path: &Path| -> Value { serde_json::from_slice(&fs::read(path).unwrap()).unwrap() };

    for manifest in ["cases.json", "cases-chemistry.json"] {
        let suite = read_json(&verification.join(manifest));
        for case in suite["cases"].as_array().unwrap() {
            let id = case["id"].as_str().unwrap();
            let pointer = read_json(&verification.join(format!("golden/{id}.json")));
            let digest = pointer["sha256"].as_str().unwrap();
            let bytes =
                fs::read(verification.join(format!("golden/objects/{digest}.json"))).unwrap();
            let canonical = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
            assert_eq!(bytes_sha256(canonical), digest, "{id} reference object");
            let golden: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(golden["reference"]["id"], "rdkit", "{id} reference engine");
            assert_eq!(
                golden["reference"]["version"], "2026.9.1",
                "{id} reference version"
            );
            let applicability = &golden["applicability"];
            assert_eq!(
                applicability["input_sha256"], case["input_sha256"],
                "{id} input"
            );
            assert_eq!(
                applicability["input_sha256"],
                bytes_sha256(&serde_json::to_vec(&case["input"]).unwrap()),
                "{id} input digest"
            );
            assert_eq!(
                applicability["parameters_sha256"],
                bytes_sha256(&serde_json::to_vec(&suite["parameters"]).unwrap()),
                "{id} parameter digest"
            );
            for (field, path) in [
                ("reference_adapter_sha256", "reference.py"),
                ("reference_lock_sha256", "requirements-reference.txt"),
                ("extended_reference_adapter_sha256", "chemistry.py"),
            ] {
                if let Some(expected) = applicability.get(field) {
                    let actual = bytes_sha256(&fs::read(verification.join(path)).unwrap());
                    assert_eq!(expected.as_str().unwrap(), actual, "{id} {path} digest");
                }
            }
            let expected = &golden["expected"];
            assert_eq!(expected["status"], case["outcome"], "{id} outcome");
            let imported = import_smiles(case["input"]["smiles"].as_str().unwrap());
            if expected["status"] == "INVALID_INPUT" {
                assert_eq!(imported.unwrap_err().code, ErrorCode::InvalidInput, "{id}");
                continue;
            }
            let molecule = imported.unwrap();
            let actual = descriptors(&molecule).unwrap();
            if expected["status"] == "UNSUPPORTED" {
                assert!(
                    actual
                        .iter()
                        .all(|v| v.value.is_none() && v.reason.is_some()),
                    "{id}"
                );
                continue;
            }

            let mut formula = String::new();
            for (element, symbol) in [("6", "C"), ("1", "H"), ("7", "N"), ("8", "O")] {
                if let Some(count) = case["composition"][element].as_u64() {
                    formula.push_str(symbol);
                    if count != 1 {
                        formula.push_str(&count.to_string());
                    }
                }
            }
            match case["charge"].as_i64().unwrap() {
                0 => {}
                1 => formula.push('+'),
                -1 => formula.push('-'),
                _ => panic!("{id} requires a new formula charge fixture"),
            }
            let observed_formula = actual.iter().find(|value| value.id == "Formula").unwrap();
            assert_eq!(
                observed_formula.value,
                Some(json!(formula)),
                "{id} Hill formula"
            );

            let mut composition = std::collections::BTreeMap::<String, u32>::new();
            let mut atoms = Vec::new();
            let mut tetrahedral = Vec::new();
            for (index, atom) in molecule.atoms.iter().enumerate() {
                *composition
                    .entry(atom.atomic_number.to_string())
                    .or_default() += 1;
                if atom.attached_hydrogens > 0 {
                    *composition.entry("1".into()).or_default() +=
                        u32::from(atom.attached_hydrogens);
                }
                atoms.push(json!([
                    atom.atomic_number,
                    atom.formal_charge,
                    atom.aromatic,
                    atom.attached_hydrogens
                ]));
                if let Some(center) = &atom.tetrahedral {
                    tetrahedral.push(json!([index, center.parity]));
                }
            }
            assert_eq!(json!(composition), case["composition"], "{id} composition");
            assert_eq!(json!(atoms), expected["identity"]["atoms"], "{id} atoms");
            if let Some(reference) = expected["identity"].get("tetrahedral") {
                assert_eq!(&json!(tetrahedral), reference, "{id} tetrahedral");
            }

            let mut bonds: Vec<_> = molecule
                .bonds
                .iter()
                .map(|bond| {
                    let a = molecule
                        .atoms
                        .iter()
                        .position(|atom| atom.id == bond.a)
                        .unwrap();
                    let b = molecule
                        .atoms
                        .iter()
                        .position(|atom| atom.id == bond.b)
                        .unwrap();
                    let order = match bond.order {
                        BondKind::Single => 1,
                        BondKind::Double => 2,
                        BondKind::Triple => 3,
                        BondKind::Aromatic => 4,
                    };
                    (a.min(b), a.max(b), order)
                })
                .collect();
            bonds.sort_unstable();
            assert_eq!(json!(bonds), expected["identity"]["bonds"], "{id} bonds");

            for (name, reference) in expected["values"].as_object().unwrap() {
                let observed = actual.iter().find(|v| v.id == *name).unwrap();
                assert_eq!(
                    observed.unit,
                    expected["units"][name].as_str().unwrap(),
                    "{id} {name} unit"
                );
                let value = observed.value.as_ref().unwrap();
                let tolerance = &suite["tolerances"][name];
                if tolerance["exact"] == true {
                    assert_eq!(value, reference, "{id} {name}");
                } else {
                    let delta = (value.as_f64().unwrap() - reference.as_f64().unwrap()).abs();
                    assert!(
                        delta <= tolerance["absolute"].as_f64().unwrap(),
                        "{id} {name}: {delta}"
                    );
                }
            }
        }
    }
}
