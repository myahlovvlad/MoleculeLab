use crate::chem_bridge::{build_from_smiles, smiles_from_graph, Atom3D, BondInfo, MolBuildResult};

#[tauri::command]
pub fn parse_editor_molecule(smiles: String, add_3d: bool) -> MolBuildResult {
    build_from_smiles(&smiles, add_3d)
}

#[tauri::command]
pub fn graph_to_smiles(atoms: Vec<Atom3D>, bonds: Vec<BondInfo>) -> MolBuildResult {
    smiles_from_graph(atoms, bonds)
}
