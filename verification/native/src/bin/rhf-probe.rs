use core_chem::Vec3;
use quantum_chem::integrals::{electron_repulsion, kinetic, nuclear_attraction, overlap};
use quantum_chem::{rhf, sto3g, QmAtom};
use serde_json::{json, Value};
use std::process::ExitCode;

const SCHEMA: &str = "moleculelab.rhf.result.v1";
const ENERGY_TOLERANCE: f64 = 1e-10;
const MAX_CYCLES: u64 = 100;
const MAX_COORDINATE_BOHR: f64 = 1e6;
// Separate the centers enough to keep the two-function overlap matrix well conditioned.
const MIN_SEPARATION_BOHR: f64 = 1e-3;

fn geometry(value: &Value) -> Option<Vec<(i64, Vec3)>> {
    let rows = value.as_array()?;
    if !(1..=2).contains(&rows.len()) {
        return None;
    }
    let atoms: Vec<_> = rows
        .iter()
        .map(|row| {
            let [element, position] = row.as_array()?.as_slice() else {
                return None;
            };
            let atomic_number = element.as_i64()?;
            if !matches!(atomic_number, 1 | 2) {
                return None;
            }
            let [x, y, z] = position.as_array()?.as_slice() else {
                return None;
            };
            let (x, y, z) = (x.as_f64()?, y.as_f64()?, z.as_f64()?);
            [x, y, z]
                .into_iter()
                .all(|coordinate| coordinate.abs() <= MAX_COORDINATE_BOHR)
                .then_some((atomic_number, Vec3::new(x, y, z)))
        })
        .collect::<Option<_>>()?;
    if let [(_, a), (_, b)] = atoms.as_slice() {
        if a.distance(*b) < MIN_SEPARATION_BOHR {
            return None;
        }
    }
    Some(atoms)
}

fn matrix(size: usize, entry: impl Fn(usize, usize) -> f64) -> Vec<Vec<f64>> {
    (0..size)
        .map(|i| (0..size).map(|j| entry(i, j)).collect())
        .collect()
}

fn compute(input: &Value) -> Result<Value, &'static str> {
    let (Some(method), Some(basis_name)) = (input["method"].as_str(), input["basis"].as_str())
    else {
        return Err("INVALID_INPUT");
    };
    if method != "RHF" || basis_name != "STO-3G" {
        return Err("UNSUPPORTED_METHOD");
    }
    if input["multiplicity"].as_u64() != Some(1)
        || input["electronic_state"] != "closed_shell_ground"
    {
        return Err("UNSUPPORTED_METHOD");
    }
    if input["coordinates_unit"] != "bohr"
        || input["basis_convention"] != "spherical"
        || input["basis_revision"] != "sto-3g-h-he-1s.v1"
        || input["integral_convention"] != "chemist_ijkl"
        || input["precision"] != "float64"
        || input["scf"]["energy_tol_Eh"].as_f64() != Some(ENERGY_TOLERANCE)
    {
        return Err("CONTRACT_INCOMPATIBILITY");
    }
    let max_cycles = input["scf"]["max_cycles"]
        .as_u64()
        .filter(|cycles| (1..=MAX_CYCLES).contains(cycles))
        .ok_or("INVALID_INPUT")?;
    let rows = input["geometry"].as_array().ok_or("INVALID_INPUT")?;
    if !(1..=2).contains(&rows.len())
        || rows
            .iter()
            .any(|row| row[0].as_i64().is_some_and(|z| !matches!(z, 1 | 2)))
    {
        return Err("UNSUPPORTED_STRUCTURE");
    }
    let geometry = geometry(&input["geometry"]).ok_or("INVALID_INPUT")?;
    let charge = input["charge"].as_i64().ok_or("INVALID_INPUT")?;
    let electrons = input["electron_count"].as_i64().ok_or("INVALID_INPUT")?;
    let nuclear_charge: i64 = geometry.iter().map(|(z, _)| z).sum();
    let size = geometry.len();
    if nuclear_charge.checked_sub(charge) != Some(electrons)
        || !(2..=(2 * size as i64)).contains(&electrons)
        || electrons % 2 != 0
    {
        return Err("INVALID_INPUT");
    }

    let (atoms, basis): (Vec<_>, Vec<_>) = geometry
        .into_iter()
        .map(|(z, position)| {
            let atom = QmAtom {
                charge: z as f64,
                position,
            };
            let function = if z == 1 {
                sto3g::hydrogen_1s(position)
            } else {
                sto3g::helium_1s(position)
            };
            (atom, function)
        })
        .unzip();
    let result = rhf(
        &atoms,
        &basis,
        electrons as usize,
        max_cycles as usize,
        ENERGY_TOLERANCE,
    );
    let ao_labels: Vec<_> = (0..size).map(|index| (index, "1s")).collect();
    let status = if result.converged {
        "OK"
    } else {
        "NON_CONVERGENCE"
    };
    let mut reply = json!({
        "schema": SCHEMA,
        "status": status,
        "input": input,
        "ao_labels": ao_labels,
        "units": {"energy": "Eh", "distance": "bohr"},
        "iterations": result.iterations
    });
    if !result.converged {
        return Ok(reply);
    }

    let s = matrix(size, |i, j| overlap(&basis[i], &basis[j]));
    let t = matrix(size, |i, j| kinetic(&basis[i], &basis[j]));
    let v = matrix(size, |i, j| {
        atoms
            .iter()
            .map(|atom| nuclear_attraction(&basis[i], &basis[j], atom.position, atom.charge))
            .sum()
    });
    let h_core = matrix(size, |i, j| t[i][j] + v[i][j]);
    let mut eri = Vec::with_capacity(size.pow(4));
    for i in &basis {
        for j in &basis {
            for k in &basis {
                for l in &basis {
                    eri.push(electron_repulsion(i, j, k, l));
                }
            }
        }
    }
    let eri_index = |i, j, k, l| ((i * size + j) * size + k) * size + l;
    let p = matrix(size, |i, j| result.density_matrix[(i, j)]);
    let f = matrix(size, |i, j| {
        let mut interaction = 0.0;
        for (k, row) in p.iter().enumerate() {
            for (l, density) in row.iter().enumerate() {
                interaction +=
                    density * (eri[eri_index(i, j, k, l)] - 0.5 * eri[eri_index(i, k, j, l)]);
            }
        }
        h_core[i][j] + interaction
    });
    let c = matrix(size, |i, j| result.orbital_coefficients[(i, j)]);
    reply["values"] = json!({
        "nuclear": result.nuclear_repulsion,
        "electronic": result.electronic_energy,
        "total": result.total_energy,
        "S": s,
        "T": t,
        "V": v,
        "H_core": h_core,
        "ERI": eri,
        "P": p,
        "F": f,
        "C": c,
        "orbital_energies": result.orbital_energies,
        "occupations": result.occupations
    });
    Ok(reply)
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let reply = match args.as_slice() {
        [flag] if flag == "--identity" => json!({
            "id": "comp-chem",
            "commit": "a3ce63b49751cb7c2d599dd9ff6f6370b83c1029",
            "adapter_version": env!("CARGO_PKG_VERSION"),
            "rustc": env!("PROBE_RUSTC"),
            "target": env!("PROBE_TARGET")
        }),
        [flag, payload] if flag == "--run" => {
            let input = serde_json::from_str(payload).unwrap_or(Value::Null);
            compute(&input).unwrap_or_else(
                |status| json!({"schema": SCHEMA, "status": status, "input": input}),
            )
        }
        _ => {
            eprintln!("Usage: rhf-probe --identity | --run JSON");
            return ExitCode::FAILURE;
        }
    };
    println!("{reply}");
    ExitCode::SUCCESS
}
