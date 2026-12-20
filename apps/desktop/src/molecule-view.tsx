import { useMemo, useState } from "react";
import type { Atom, Bond, MoleculeRevision } from "./contracts";

export type Selection = { type: "atom" | "bond"; id: string } | null;
type Point = { x: number; y: number };

const maxDiagramAtoms = 32;
const elementNames: Record<string, string> = { H: "hydrogen", C: "carbon", N: "nitrogen", O: "oxygen", F: "fluorine", Cl: "chlorine", Br: "bromine", S: "sulfur", P: "phosphorus" };

// These are screen positions for a connectivity diagram. They never enter the scientific revision.
function arrangeGraph(molecule: MoleculeRevision) {
  const neighbors = new Map(molecule.atoms.map(atom => [atom.id, [] as string[]]));
  for (const bond of molecule.bonds) {
    neighbors.get(bond.a)?.push(bond.b);
    neighbors.get(bond.b)?.push(bond.a);
  }
  const visited = new Set<string>();
  const points = new Map<string, Point>();
  let top = 0;
  let width = 0;
  for (const atom of molecule.atoms) {
    if (visited.has(atom.id)) continue;
    const queue = [atom.id];
    const layers = new Map([[atom.id, 0]]);
    const columns: string[][] = [];
    visited.add(atom.id);
    for (const id of queue) {
      const depth = layers.get(id)!;
      (columns[depth] ??= []).push(id);
      for (const neighbor of neighbors.get(id) ?? []) {
        if (visited.has(neighbor)) continue;
        visited.add(neighbor);
        queue.push(neighbor);
        layers.set(neighbor, depth + 1);
      }
    }
    if (queue.length > 2 && queue.every(id => neighbors.get(id)?.length === 2)) {
      const radius = Math.max(55, queue.length * 12);
      const middle = radius + 46;
      let previous = "";
      let current = atom.id;
      for (let index = 0; index < queue.length; index++) {
        const theta = Math.PI * (2 * index / queue.length - 0.5);
        points.set(current, { x: middle + radius * Math.cos(theta), y: top + middle + radius * Math.sin(theta) });
        const next = neighbors.get(current)?.find(id => id !== previous)!;
        previous = current;
        current = next;
      }
      width = Math.max(width, middle * 2);
      top += middle * 2;
      continue;
    }
    const height = Math.max(...columns.map(column => column.length)) * 74 + 20;
    columns.forEach((column, depth) => column.forEach((id, row) => {
      points.set(id, { x: 50 + depth * 105, y: top + height / 2 + 74 * (row - (column.length - 1) / 2) });
    }));
    width = Math.max(width, 100 + (columns.length - 1) * 105);
    top += height;
  }
  return { points, width, height: top };
}

function choose(selected: Selection, type: "atom" | "bond", id: string): boolean {
  return selected?.type === type && selected.id === id;
}

function MolecularGraph({ molecule, selected, onSelect }: {
  molecule: MoleculeRevision;
  selected: Selection;
  onSelect: (selected: Selection) => void;
}) {
  const layout = useMemo(() => molecule.atoms.length <= maxDiagramAtoms ? arrangeGraph(molecule) : null, [molecule]);
  if (!layout) return <p className="diagram-limit">Use the atom and bond tables for structures with more than {maxDiagramAtoms} атомов.</p>;
  return (
    <div className="graph-scroll" tabIndex={0} aria-label="Scrollable connectivity diagram">
      <div className="graph" style={{ width: layout.width, height: layout.height }}>
        {molecule.bonds.map(bond => {
          const from = layout.points.get(bond.a)!;
          const to = layout.points.get(bond.b)!;
          const dx = to.x - from.x;
          const dy = to.y - from.y;
          return <button key={bond.id} type="button" className={`graph-bond ${bond.order}`}
            style={{ left: from.x, top: from.y, width: Math.hypot(dx, dy), transform: `translateY(-50%) rotate(${Math.atan2(dy, dx)}rad)` }}
            aria-label={`Bond ${bond.id}, ${bond.a} to ${bond.b}, ${bond.order}`}
            aria-pressed={choose(selected, "bond", bond.id)} onClick={() => onSelect({ type: "bond", id: bond.id })} />;
        })}
        {molecule.atoms.map(atom => {
          const point = layout.points.get(atom.id)!;
          const charge = atom.formal_charge ? `${atom.formal_charge > 0 ? "+" : ""}${atom.formal_charge}` : null;
          return <button key={atom.id} type="button" className="graph-atom" data-element={atom.symbol}
            style={{ left: point.x, top: point.y }} aria-label={`Atom ${atom.id}, ${elementNames[atom.symbol] ?? atom.symbol}`}
            aria-pressed={choose(selected, "atom", atom.id)} onClick={() => onSelect({ type: "atom", id: atom.id })}>
            <span>{atom.symbol}</span>{charge && <sup>{charge}</sup>}<small>{atom.id}</small>
          </button>;
        })}
      </div>
    </div>
  );
}

const pageSize = 12;

export function MoleculeView({ molecule, selected, onSelect, historical }: {
  molecule: MoleculeRevision;
  selected: Selection;
  onSelect: (selected: Selection) => void;
  historical: boolean;
}) {
  const [table, setTable] = useState<"atom" | "bond">("atom");
  const [page, setPage] = useState(0);
  const atomTable = table === "atom";
  const count = atomTable ? molecule.atoms.length : molecule.bonds.length;
  const offset = page * pageSize;
  return (
    <>
      <header className="document-heading">
        <div>
          <div className="document-label">Молекула</div>
          <h1 className="source-title"><code>{molecule.source_smiles}</code></h1>
        </div>
        {historical && <span className="status-chip historical">Historical revision</span>}
      </header>
      <section className="molecule-canvas" aria-labelledby="connectivity-title">
        <header className="canvas-heading">
          <h2 id="connectivity-title">Связность</h2>
          {molecule.geometry ? <span className="quiet">Topology diagram</span> : <span className="status-chip">Нет 3D-координат</span>}
        </header>
        <MolecularGraph molecule={molecule} selected={selected} onSelect={onSelect} />
        <footer className="canvas-footer">
          <span>{molecule.atoms.length} graph {molecule.atoms.length === 1 ? "atom" : "atoms"} <span className="divider-dot">·</span> {molecule.bonds.length} {molecule.bonds.length === 1 ? "bond" : "bonds"}</span>
          <span>Схематическая топология</span>
        </footer>
      </section>
      <section className="table-card" aria-label="Molecular graph tables">
        <div className="table-heading">
          <div className="segmented" aria-label="Connectivity table">
            <button type="button" aria-pressed={atomTable} onClick={() => { setTable("atom"); setPage(0); }}>Atoms <span>{molecule.atoms.length}</span></button>
            <button type="button" aria-pressed={!atomTable} onClick={() => { setTable("bond"); setPage(0); }}>Bonds <span>{molecule.bonds.length}</span></button>
          </div>
        </div>
        {atomTable ? (
          <div className="table-scroll"><table aria-label="Atoms"><thead><tr><th scope="col">ID</th><th scope="col">Элемент</th><th scope="col">Заряд</th><th scope="col">Присоединённые H</th><th scope="col">Ароматичность</th></tr></thead>
            <tbody>{molecule.atoms.slice(offset, offset + pageSize).map(atom => (
              <tr key={atom.id} className={choose(selected, "atom", atom.id) ? "selected-row" : undefined}>
                <td><button className="text-button mono" aria-pressed={choose(selected, "atom", atom.id)} onClick={() => onSelect({ type: "atom", id: atom.id })}>{atom.id}</button></td>
                <td>{atom.symbol}</td><td className="numeric">{atom.formal_charge}</td><td className="numeric">{atom.attached_hydrogens}</td><td>{atom.aromatic ? "Да" : "No"}</td>
              </tr>
            ))}</tbody>
          </table></div>
        ) : count > 0 ? (
          <div className="table-scroll"><table aria-label="Bonds"><thead><tr><th scope="col">ID</th><th scope="col">Атомы</th><th scope="col">Кратность</th><th scope="col">Double-bond stereo</th></tr></thead>
            <tbody>{molecule.bonds.slice(offset, offset + pageSize).map(bond => (
              <tr key={bond.id} className={choose(selected, "bond", bond.id) ? "selected-row" : undefined}>
                <td><button className="text-button mono" aria-pressed={choose(selected, "bond", bond.id)} onClick={() => onSelect({ type: "bond", id: bond.id })}>{bond.id}</button></td>
                <td className="mono">{bond.a} – {bond.b}</td><td className="capitalize">{bond.order}</td><td>{bond.double_bond ? (bond.double_bond.opposite ? "Opposite" : "Same side") : "Не указано"}</td>
              </tr>
            ))}</tbody>
          </table></div>
        ) : <p className="table-empty">This revision has no graph bonds.</p>}
        {count > pageSize && <div className="pagination">
          <span>{offset + 1}–{Math.min(offset + pageSize, count)} of {count}</span>
          <button className="button small" disabled={page === 0} onClick={() => setPage(page - 1)}>Previous</button>
          <button className="button small" disabled={offset + pageSize >= count} onClick={() => setPage(page + 1)}>Next</button>
        </div>}
      </section>
    </>
  );
}

function AtomDetails({ atom }: { atom: Atom }) {
  return <dl className="metadata">
    <div><dt>Элемент</dt><dd>{atom.symbol}</dd></div>
    <div><dt>Atomic number</dt><dd>{atom.atomic_number}</dd></div>
    <div><dt>Isotope</dt><dd>{atom.isotope ?? "Не указано"}</dd></div>
    <div><dt>Formal charge</dt><dd>{atom.formal_charge} e</dd></div>
    <div><dt>Присоединённые H</dt><dd>{atom.attached_hydrogens}</dd></div>
    <div><dt>Bracket H</dt><dd>{atom.bracket_hydrogens ?? "Не указано"}</dd></div>
    <div><dt>Ароматичность</dt><dd>{atom.aromatic ? "Да" : "No"}</dd></div>
    <div><dt>Tetrahedral stereo</dt><dd>{atom.tetrahedral
      ? `${atom.tetrahedral.parity === 1 ? "Clockwise" : "Anticlockwise"} (${atom.tetrahedral.ligands.map(id => id ?? "attached H").join(", ")})`
      : "Не указано"}</dd></div>
  </dl>;
}

function BondDetails({ bond }: { bond: Bond }) {
  return <dl className="metadata">
    <div><dt>Atom IDs</dt><dd className="mono">{bond.a} – {bond.b}</dd></div>
    <div><dt>Кратность</dt><dd className="capitalize">{bond.order}</dd></div>
    <div><dt>Double-bond stereo</dt><dd>{bond.double_bond
      ? `${bond.double_bond.opposite ? "Opposite" : "Same side"} (${bond.double_bond.left}, ${bond.double_bond.right})`
      : "Не указано"}</dd></div>
  </dl>;
}

export function MoleculeInspector({ molecule, selected }: { molecule: MoleculeRevision; selected: Selection }) {
  const atom = selected?.type === "atom" ? molecule.atoms.find(atom => atom.id === selected.id) : undefined;
  const bond = selected?.type === "bond" ? molecule.bonds.find(bond => bond.id === selected.id) : undefined;
  return (
    <>
      {atom && <section className="inspector-block"><h3>Atom <code>{atom.id}</code></h3><AtomDetails atom={atom} /></section>}
      {bond && <section className="inspector-block"><h3>Bond <code>{bond.id}</code></h3><BondDetails bond={bond} /></section>}
      {!atom && !bond && <p className="inspector-prompt">Select an atom or bond to inspect its properties.</p>}
      <section className="inspector-block"><h3>Исходная ревизия</h3>
        <dl className="metadata stacked">
          <div><dt>ID ревизии</dt><dd><code>{molecule.revision_id}</code></dd></div>
          <div><dt>SHA-256 содержимого</dt><dd><code>{molecule.content_sha256}</code></dd></div>
          <div><dt>SHA-256 источника</dt><dd><code>{molecule.source_sha256}</code></dd></div>
          <div><dt>Версия парсера</dt><dd><code>{molecule.parser_revision}</code></dd></div>
          <div><dt>Координаты</dt><dd>{molecule.geometry ? `${molecule.geometry.origin.replace("_", " ")} · ${molecule.geometry.units}` : "Не сохранены"}</dd></div>
        </dl>
      </section>
    </>
  );
}
