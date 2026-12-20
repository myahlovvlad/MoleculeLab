import { useEffect, useMemo, useRef, useState } from "react";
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
