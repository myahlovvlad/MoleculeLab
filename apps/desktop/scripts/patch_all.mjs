import fs from "node:fs";
import path from "node:path";

const root = "D:/Vlad Myahlov/Molecule-lab/apps/desktop";
const tauriDir = path.join(root, "src-tauri");
const srcDir = path.join(root, "src");
const compDir = path.join(srcDir, "components");

fs.mkdirSync(compDir, { recursive: true });

// 1. Cargo.toml: add chematic-perception
const cargoPath = path.join(tauriDir, "Cargo.toml");
let cargo = fs.readFileSync(cargoPath, "utf8");
if (!cargo.includes("chematic-perception")) {
  cargo = cargo.replace(
    'chematic-3d = "0.1.94"',
    'chematic-3d = "0.1.94"\nchematic-perception = "0.1.94"'
  );
  fs.writeFileSync(cargoPath, cargo, "utf8");
}

// 2. chem_bridge.rs: explicit H, formula, MMFF94 3D, force-field 2D
const rust = `use serde::{Deserialize, Serialize};
use chematic::core::{Atom, AtomIdx, BondOrder, Element, MoleculeBuilder};
use chematic::smiles::{parse, canonical_smiles};
use chematic::chem::{molecular_weight, tpsa, logp_crippen};
use chematic_perception::add_hydrogens;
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
`;
fs.writeFileSync(path.join(tauriDir, "src", "chem_bridge.rs"), rust, "utf8");

// 3. contracts.ts: add x2d/y2d
const contractsPath = path.join(srcDir, "contracts.ts");
let contracts = fs.readFileSync(contractsPath, "utf8");
if (!contracts.includes("x2d?")) {
  contracts = contracts.replace(
    "export interface Atom3D {\n  index: number;\n  symbol: string;\n  x: number;\n  y: number;\n  z: number;\n  formal_charge: number;\n}",
    "export interface Atom3D {\n  index: number;\n  symbol: string;\n  x: number;\n  y: number;\n  z: number;\n  formal_charge: number;\n  x2d?: number;\n  y2d?: number;\n}"
  );
  fs.writeFileSync(contractsPath, contracts, "utf8");
}

// 4. MoleculeViewer3D.tsx
const viewer = `import { useEffect, useMemo, useRef, useState } from "react";
import type { Atom3D, BondInfo } from "../contracts";

const COLORS: Record<string, string> = {
  H: "#e2e8f0", C: "#64748b", N: "#3b82f6", O: "#ef4444",
  S: "#eab308", P: "#f97316", F: "#22c55e", Cl: "#16a34a",
  Br: "#b45309", I: "#7c3aed"
};
const RADII: Record<string, number> = {
  H: 0.32, C: 0.68, N: 0.66, O: 0.64, S: 0.84, P: 0.82,
  F: 0.56, Cl: 0.74, Br: 0.82, I: 0.92
};

function colorOf(s: string) { return COLORS[s] ?? "#94a3b8"; }
function radiusOf(s: string) { return RADII[s] ?? 0.7; }

export function MoleculeViewer3D({ atoms, bonds }: { atoms: Atom3D[]; bonds: BondInfo[] }) {
  const [mode, setMode] = useState<"3d" | "2d">("3d");
  const [showH, setShowH] = useState(true);
  const [autoRotate, setAutoRotate] = useState(false);
  const [rx, setRx] = useState(-0.35);
  const [ry, setRy] = useState(0.6);
  const [zoom, setZoom] = useState(1);
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const dragRef = useRef({ active: false, x: 0, y: 0 });

  const visibleAtoms = useMemo(
    () => atoms.filter(a => showH || a.symbol !== "H"),
    [atoms, showH]
  );
  const visibleIdx = useMemo(() => new Set(visibleAtoms.map(a => a.index)), [visibleAtoms]);
  const visibleBonds = useMemo(
    () => bonds.filter(b => visibleIdx.has(b.begin) && visibleIdx.has(b.end)),
    [bonds, visibleIdx]
  );

  useEffect(() => {
    if (!autoRotate) return;
    let raf = 0;
    let last = performance.now();
    const tick = (now: number) => {
      const dt = (now - last) / 1000;
      last = now;
      setRy(v => v + dt * 0.6);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [autoRotate]);

  useEffect(() => {
    if (mode !== "3d") return;
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const w = canvas.width, h = canvas.height;
    ctx.clearRect(0, 0, w, h);
    if (visibleAtoms.length === 0) return;

    let cx = 0, cy = 0, cz = 0;
    for (const a of visibleAtoms) { cx += a.x; cy += a.y; cz += a.z; }
    cx /= visibleAtoms.length; cy /= visibleAtoms.length; cz /= visibleAtoms.length;

    let maxR = 0.5;
    for (const a of visibleAtoms) {
      const d = Math.hypot(a.x - cx, a.y - cy, a.z - cz) + radiusOf(a.symbol);
      if (d > maxR) maxR = d;
    }
    const scale = (Math.min(w, h) * 0.42 * zoom) / maxR;
    const cosY = Math.cos(ry), sinY = Math.sin(ry);
    const cosX = Math.cos(rx), sinX = Math.sin(rx);
    const project = (a: Atom3D) => {
      let x = a.x - cx, y = a.y - cy, z = a.z - cz;
      const x1 = x * cosY + z * sinY;
      const z1 = -x * sinY + z * cosY;
      const y2 = y * cosX - z1 * sinX;
      const z2 = y * sinX + z1 * cosX;
      return { sx: w / 2 + x1 * scale, sy: h / 2 + y2 * scale, z: z2 };
    };

    const atomMap = new Map<number, Atom3D>();
    for (const a of visibleAtoms) atomMap.set(a.index, a);

    type Draw = { z: number; draw: () => void };
    const draws: Draw[] = [];

    for (const b of visibleBonds) {
      const a1 = atomMap.get(b.begin);
      const a2 = atomMap.get(b.end);
      if (!a1 || !a2) continue;
      const p1 = project(a1), p2 = project(a2);
      const mx = (p1.sx + p2.sx) / 2, my = (p1.sy + p2.sy) / 2;
      const z = (p1.z + p2.z) / 2;
      const c1 = colorOf(a1.symbol), c2 = colorOf(a2.symbol);
      const lw = Math.max(2, 6 * ((p1.z + p2.z + maxR * 2) / (maxR * 4)));
      draws.push({
        z,
        draw: () => {
          ctx.lineCap = "round";
          ctx.lineWidth = lw;
          ctx.strokeStyle = c1;
          ctx.beginPath(); ctx.moveTo(p1.sx, p1.sy); ctx.lineTo(mx, my); ctx.stroke();
          ctx.strokeStyle = c2;
          ctx.beginPath(); ctx.moveTo(mx, my); ctx.lineTo(p2.sx, p2.sy); ctx.stroke();
          if (b.order === 2) {
            ctx.lineWidth = Math.max(1, lw * 0.45);
            ctx.strokeStyle = "#cbd5e1";
            ctx.beginPath(); ctx.moveTo(p1.sx + 3, p1.sy + 3); ctx.lineTo(p2.sx + 3, p2.sy + 3); ctx.stroke();
          }
        }
      });
    }

    for (const a of visibleAtoms) {
      const p = project(a);
      const r = Math.max(6, radiusOf(a.symbol) * scale * 0.55);
      const col = colorOf(a.symbol);
      draws.push({
        z: p.z,
        draw: () => {
          const grad = ctx.createRadialGradient(p.sx - r * 0.3, p.sy - r * 0.3, r * 0.1, p.sx, p.sy, r);
          grad.addColorStop(0, "#ffffff");
          grad.addColorStop(0.25, col);
          grad.addColorStop(1, "#0f172a");
          ctx.beginPath();
          ctx.arc(p.sx, p.sy, r, 0, Math.PI * 2);
          ctx.fillStyle = grad;
          ctx.fill();
          ctx.lineWidth = 1;
          ctx.strokeStyle = "rgba(255,255,255,0.25)";
          ctx.stroke();
          if (a.symbol !== "H") {
            ctx.fillStyle = "#f8fafc";
            ctx.font = "bold " + Math.max(10, Math.round(r * 0.85)) + "px sans-serif";
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            ctx.fillText(a.symbol, p.sx, p.sy);
          }
        }
      });
    }
    draws.sort((a, b) => a.z - b.z);
    for (const d of draws) d.draw();
  }, [mode, visibleAtoms, visibleBonds, rx, ry, zoom]);

  const svg2d = useMemo(() => {
    if (visibleAtoms.length === 0) return null;
    let pts = visibleAtoms.map(a => ({
      a,
      x: a.x2d ?? a.x,
      y: a.y2d ?? a.y
    }));
    const allZero = pts.every(p => Math.abs(p.x) < 1e-6 && Math.abs(p.y) < 1e-6);
    if (allZero) {
      pts = visibleAtoms.map((a, i) => ({
        a,
        x: Math.cos((i / visibleAtoms.length) * Math.PI * 2) * 2,
        y: Math.sin((i / visibleAtoms.length) * Math.PI * 2) * 2
      }));
    }
    let minX = Infinity, maxX = -Infinity, minY = Infinity, maxY = -Infinity;
    for (const p of pts) {
      minX = Math.min(minX, p.x); maxX = Math.max(maxX, p.x);
      minY = Math.min(minY, p.y); maxY = Math.max(maxY, p.y);
    }
    const pad = 55;
    const W = 620, Hh = 380;
    const spanX = Math.max(1e-3, maxX - minX), spanY = Math.max(1e-3, maxY - minY);
    const sc = Math.min((W - 2 * pad) / spanX, (Hh - 2 * pad) / spanY);
    const ox = (W - spanX * sc) / 2 - minX * sc;
    const oy = (Hh - spanY * sc) / 2 + maxY * sc;
    const pos = new Map<number, { x: number; y: number }>();
    for (const p of pts) pos.set(p.a.index, { x: ox + p.x * sc, y: oy - p.y * sc });

    return (
      <svg viewBox={"0 0 " + W + " " + Hh} className="molecule-svg" style={{ width: "100%", height: "auto", maxHeight: "420px", background: "#0f172a", borderRadius: "12px" }}>
        {visibleBonds.map((b, i) => {
          const p1 = pos.get(b.begin), p2 = pos.get(b.end);
          if (!p1 || !p2) return null;
          return <line key={i} x1={p1.x} y1={p1.y} x2={p2.x} y2={p2.y} stroke="#94a3b8" strokeWidth={b.order === 2 ? 3 : 2} strokeDasharray={b.order === 1.5 ? "6 4" : undefined} />;
        })}
        {pts.map(({ a }) => {
          const p = pos.get(a.index)!;
          const r = a.symbol === "H" ? 12 : 18;
          return (
            <g key={a.index}>
              <circle cx={p.x} cy={p.y} r={r} fill={colorOf(a.symbol)} stroke="#e2e8f0" strokeWidth={1.5} />
              <text x={p.x} y={p.y + 4} textAnchor="middle" fill="#f8fafc" fontSize={a.symbol === "H" ? 10 : 13} fontWeight={700}>{a.symbol}</text>
            </g>
          );
        })}
      </svg>
    );
  }, [visibleAtoms, visibleBonds]);

  return (
    <div className="viewer-card" style={{ marginTop: "16px" }}>
      <div className="viewer-toolbar" style={{ display: "flex", gap: "8px", marginBottom: "8px", alignItems: "center", flexWrap: "wrap" }}>
        <button className="button utility" onClick={() => setMode("3d")} disabled={mode === "3d"}>3D</button>
        <button className="button utility" onClick={() => setMode("2d")} disabled={mode === "2d"}>2D</button>
        <label className="viewer-check"><input type="checkbox" checked={showH} onChange={e => setShowH(e.target.checked)} /> H</label>
        <label className="viewer-check"><input type="checkbox" checked={autoRotate} onChange={e => setAutoRotate(e.target.checked)} /> Автоповорот</label>
        <button className="button utility" onClick={() => { setRx(-0.35); setRy(0.6); setZoom(1); }}>Сброс</button>
      </div>
      {mode === "3d" ? (
        <canvas
          ref={canvasRef}
          width={620}
          height={380}
          style={{ width: "100%", height: "auto", background: "#0f172a", borderRadius: "12px", cursor: "grab", touchAction: "none" }}
          onPointerDown={e => { dragRef.current = { active: true, x: e.clientX, y: e.clientY }; e.currentTarget.setPointerCapture(e.pointerId); }}
          onPointerMove={e => {
            if (!dragRef.current.active) return;
            const dx = e.clientX - dragRef.current.x;
            const dy = e.clientY - dragRef.current.y;
            dragRef.current.x = e.clientX; dragRef.current.y = e.clientY;
            setRy(v => v + dx * 0.01);
            setRx(v => Math.max(-Math.PI / 2, Math.min(Math.PI / 2, v + dy * 0.01)));
          }}
          onPointerUp={e => { dragRef.current.active = false; e.currentTarget.releasePointerCapture(e.pointerId); }}
          onWheel={e => { e.preventDefault(); setZoom(z => Math.max(0.3, Math.min(4, z * (e.deltaY > 0 ? 0.9 : 1.1)))); }}
        />
      ) : svg2d}
    </div>
  );
}
`;
fs.writeFileSync(path.join(compDir, "MoleculeViewer3D.tsx"), viewer, "utf8");

// 5. MolecularEditor.tsx
const editor = `import { useState } from "react";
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
                ).join("\\n")}
              </pre>
            </details>
          )}
        </div>
      )}
      {result && !result.ok && <p style={{ color: "red" }}>{result.error}</p>}
    </div>
  );
}
`;
fs.writeFileSync(path.join(compDir, "MolecularEditor.tsx"), editor, "utf8");

// 6. Russification
const dict = [
  [">Projects<", ">Проекты<"],
  [">New project<", ">Новый проект<"],
  [">Local workspace<", ">Локальное хранилище<"],
  [">Light<", ">Светлая<"],
  [">Dark<", ">Тёмная<"],
  [">Structure<", ">Структура<"],
  [">Molecular properties<", ">Молекулярные свойства<"],
  [">Result input<", ">Исходные данные<"],
  [">Replace SMILES<", ">Заменить SMILES<"],
  [">Calculate<", ">Рассчитать<"],
  [">Hide<", ">Скрыть<"],
  [">Export<", ">Экспорт<"],
  [">Cancel<", ">Отмена<"],
  [">Create project<", ">Создать проект<"],
  [">Import SMILES<", ">Импорт SMILES<"],
  [">Preview import<", ">Предпросмотр<"],
  [">Confirm import<", ">Подтвердить импорт<"],
  [">Approve and run<", ">Подтвердить и запустить<"],
  [">Approve and reproduce<", ">Подтвердить и воспроизвести<"],
  [">Retry workspace<", ">Повторить загрузку<"],
  [">Show projects<", ">Показать проекты<"],
  [">Inspect input revision<", ">Исходная ревизия<"],
  [">Review calculation<", ">Просмотр расчёта<"],
  [">Review reproduction<", ">Просмотр воспроизведения<"],
  ["Your molecular workspace", "Ваше молекулярное рабочее пространство"],
  ["Import a molecule", "Импорт молекулы"],
  ["Paste a SMILES string to preview its connectivity and save an input revision.", "Вставьте SMILES, чтобы увидеть связи и сохранить ревизию."],
  ["Open a local project to inspect its molecule and saved results.", "Откройте проект, чтобы изучить молекулу и результаты."],
  ["Create a project to import a molecule and calculate its properties.", "Создайте проект, чтобы импортировать молекулу и рассчитать свойства."],
  [">Molecule<", ">Молекула<"],
  [">Connectivity<", ">Связность<"],
  [">No spatial coordinates<", ">Нет 3D-координат<"],
  [">Schematic topology<", ">Схематическая топология<"],
  ["graph atoms", "атомов"],
  ["graph atom", "атом"],
  ["3 bonds", "3 связи"],
  ["bonds", "связей"],
  ["bond", "связь"],
  [">Atoms<", ">Атомы<"],
  [">Bonds<", ">Связи<"],
  [">Element<", ">Элемент<"],
  [">Charge<", ">Заряд<"],
  [">Attached H<", ">Присоединённые H<"],
  [">Aromatic<", ">Ароматичность<"],
  [">Order<", ">Кратность<"],
  [">Double-bond stereo<", ">Стереохимия двойной связи<"],
  ["Unspecified", "Не указано"],
  [">Single<", ">Одинарная<"],
  [">Double<", ">Двойная<"],
  [">Triple<", ">Тройная<"],
  ["? \"Yes\"", "? \"Да\""],
  ["? \"No\"", "? \"Нет\""],
  ["\"Yes\" : \"No\"", "\"Да\" : \"Нет\""],
  ["Select an atom or bond to inspect its properties.", "Выберите атом или связь для просмотра свойств."],
  ["Input revision", "Исходная ревизия"],
  ["Revision ID", "ID ревизии"],
  ["Content SHA-256", "SHA-256 содержимого"],
  ["Source SHA-256", "SHA-256 источника"],
  ["Parser revision", "Версия парсера"],
  ["Coordinates", "Координаты"],
  ["None stored", "Не сохранены"],
  ["Saved locally", "Сохранено локально"],
  ["Active document", "Активный документ"],
  ["Project documents", "Документы проекта"],
  ["Project title", "Название проекта"],
  ["Projects are stored in the local MoleculeLab workspace.", "Проекты хранятся в локальном хранилище MoleculeLab."],
  ["Parsed input", "Разобранный ввод"]
];

for (const rel of ["src/main.tsx", "src/molecule-view.tsx", "src/result-view.tsx", "src/transport.ts", "index.html"]) {
  const fp = path.join(root, rel);
  if (!fs.existsSync(fp)) continue;
  let txt = fs.readFileSync(fp, "utf8");
  for (const [a, b] of dict) txt = txt.split(a).join(b);
  if (rel === "index.html") txt = txt.replace('<html lang="en">', '<html lang="ru">');
  fs.writeFileSync(fp, txt, "utf8");
}
console.log("patch_all applied");
