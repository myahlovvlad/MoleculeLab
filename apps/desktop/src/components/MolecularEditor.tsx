import { useState } from "react";
import { parseEditorMolecule, type MolBuildResult } from "../contracts";
import { MoleculeViewer3D } from "./MoleculeViewer3D";

export function MolecularEditor() {
  const [smiles, setSmiles] = useState("CCO");
  const [result, setResult] = useState<MolBuildResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [optimizing, setOptimizing] = useState(false);

  async function build(add3d: boolean) {
    if (add3d) setOptimizing(true); else setLoading(true);
    try {
      const res = await parseEditorMolecule(smiles, add3d);
      setResult(res);
    } finally {
      setLoading(false);
      setOptimizing(false);
    }
  }

  const hasAtoms = !!result?.atoms && result.atoms.length > 0;

  return (
    <div className="editor-panel">
      <h2>Конструктор молекул</h2>
      <div className="editor-controls" style={{ display: "flex", gap: "8px", marginBottom: "12px", flexWrap: "wrap" }}>
        <input value={smiles} onChange={(e) => setSmiles(e.target.value)} placeholder="SMILES, например CCO" />
        <button className="button primary" onClick={() => build(true)} disabled={loading || optimizing}>
          {optimizing ? "Оптимизация 3D..." : "Построить и оптимизировать 3D"}
        </button>
        <button className="button" onClick={() => build(false)} disabled={loading || optimizing}>
          Только 2D
        </button>
      </div>

      {result?.ok && (
        <div className="editor-result">
          <div className="descriptor-row" style={{ display: "flex", gap: "16px", flexWrap: "wrap", marginBottom: "8px" }}>
            <span><b>SMILES:</b> {result.smiles}</span>
            <span><b>Формула:</b> {result.formula}</span>
            <span><b>Атомов:</b> {result.num_atoms}</span>
            <span><b>Связей:</b> {result.num_bonds}</span>
          </div>
          <div className="descriptor-row" style={{ display: "flex", gap: "16px", flexWrap: "wrap", marginBottom: "8px" }}>
            <span><b>MW:</b> {result.molecular_weight?.toFixed(2)}</span>
            <span><b>TPSA:</b> {result.tpsa?.toFixed(2)}</span>
            <span><b>logP:</b> {result.logp?.toFixed(2)}</span>
          </div>
          {hasAtoms && result.atoms && result.bonds && (
            <MoleculeViewer3D atoms={result.atoms} bonds={result.bonds} />
          )}
          {result.atoms && result.atoms.length > 0 && (
            <details style={{ marginTop: "12px" }}>
              <summary>Координаты атомов ({result.atoms.length})</summary>
              <pre style={{ maxHeight: "200px", overflow: "auto" }}>
                {result.atoms.map((a) =>
                  a.symbol + " #" + a.index + ": (" + a.x.toFixed(3) + ", " + a.y.toFixed(3) + ", " + a.z.toFixed(3) + ") 2D(" + (a.x2d ?? 0).toFixed(2) + ", " + (a.y2d ?? 0).toFixed(2) + ")"
                ).join("\n")}
              </pre>
            </details>
          )}
        </div>
      )}
      {result && !result.ok && <p style={{ color: "red" }}>{result.error}</p>}
    </div>
  );
}
