"""Extended, explicitly scoped RDKit reference for the Phase II molecules."""

import reference

SCHEMA = "moleculelab.descriptors.v2"
UNITS = reference.UNITS | {
    "FormalCharge": "e", "HeavyAtoms": "count", "TPSA": "angstrom^2",
    "CrippenLogP": "dimensionless", "CycleRank": "count",
}


def calculate(smiles):
    from rdkit import Chem, rdBase
    from rdkit.Chem import Crippen, Descriptors, rdMolDescriptors as rd

    options = Chem.SmilesParserParams()
    options.removeHs = options.parseName = options.allowCXSMILES = False
    options.sanitize = True
    with rdBase.BlockLogs():
        molecule = Chem.MolFromSmiles(smiles, options)
    if molecule is None or not molecule.GetNumAtoms():
        return {"schema": SCHEMA, "status": "INVALID_INPUT"}

    atoms = list(molecule.GetAtoms())
    bonds = list(molecule.GetBonds())
    orders = {kind: index for index, kind in enumerate(
        [Chem.BondType.SINGLE, Chem.BondType.DOUBLE, Chem.BondType.TRIPLE, Chem.BondType.AROMATIC], 1
    )}
    parity = {Chem.ChiralType.CHI_TETRAHEDRAL_CCW: -1, Chem.ChiralType.CHI_TETRAHEDRAL_CW: 1}
    unspecified = Chem.ChiralType.CHI_UNSPECIFIED
    if ("." in smiles or ":" in smiles
            or any(a.GetIsotope() or a.GetNumRadicalElectrons() or a.GetAtomicNum() not in (1, 6, 7, 8)
                   or a.GetChiralTag() not in (*parity, unspecified) for a in atoms)
            or any(b.GetStereo() != Chem.BondStereo.STEREONONE or b.GetBondType() not in orders for b in bonds)):
        return {"schema": SCHEMA, "status": "UNSUPPORTED"}

    stereo = []
    for atom in atoms:
        tag = atom.GetChiralTag()
        if tag in parity:
            neighbors = [near.GetIdx() for near in atom.GetNeighbors()]
            inversions = sum(left > right for i, left in enumerate(neighbors) for right in neighbors[i + 1:])
            stereo.append([atom.GetIdx(), (-1 if inversions % 2 else 1) * parity[tag]])

    return {
        "schema": SCHEMA,
        "status": "OK",
        "identity": {
            "atoms": [[a.GetAtomicNum(), a.GetFormalCharge(), a.GetIsAromatic(), a.GetTotalNumHs()] for a in atoms],
            "bonds": sorted([min(b.GetBeginAtomIdx(), b.GetEndAtomIdx()),
                             max(b.GetBeginAtomIdx(), b.GetEndAtomIdx()), orders[b.GetBondType()]] for b in bonds),
            "tetrahedral": stereo,
        },
        "values": {
            "MW": Descriptors.MolWt(molecule),
            "HBD": rd.CalcNumLipinskiHBD(molecule),
            "HBA": rd.CalcNumLipinskiHBA(molecule),
            "FormalCharge": Chem.GetFormalCharge(molecule),
            "HeavyAtoms": molecule.GetNumHeavyAtoms(),
            "TPSA": rd.CalcTPSA(molecule, includeSandP=False),
            "CrippenLogP": Crippen.MolLogP(molecule),
            "CycleRank": len(bonds) - len(atoms) + 1,
        },
        "units": UNITS,
    }
