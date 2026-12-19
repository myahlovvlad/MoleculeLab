import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { backend, errorMessage } from "./transport";
import { example, type Capability, type ExecutionPlan, type RunResult, type Operation, type TaskSpec } from "./contracts";
import "./styles.css";

const planned = ["Molecular Editor", "Quantum Studio", "Dynamics Studio", "Spectroscopy Studio", "Workflow Studio", "Visualization Studio", "Animation Studio", "Research Studio", "Scientific Data Hub", "Scientific AI Engine"];

function App() {
  const [atoms, setAtoms] = useState("O H H");
  const [operation, setOperation] = useState<Operation>("atom_formula");
  const [memory, setMemory] = useState("64");
  const [timeout, setTimeoutValue] = useState("1000");
  const [capabilities, setCapabilities] = useState<Capability[]>([]);
  const [plan, setPlan] = useState<ExecutionPlan | null>(null);
  const [plannedSpec, setPlannedSpec] = useState<TaskSpec | null>(null);
  const [result, setResult] = useState<RunResult | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [connected, setConnected] = useState(false);
  const reset = () => { setPlan(null); setPlannedSpec(null); setResult(null); setError(""); };
  useEffect(() => {
    let active = true;
    backend.capabilities().then(data => { if (active) { setCapabilities(data); setConnected(true); } })
      .catch(e => { if (active) setError(errorMessage(e)); });
    return () => { active = false; };
  }, []);
  async function review() {
    reset(); setBusy(true);
    const spec: TaskSpec = { ...example, operation, inventory: { elements: atoms.trim().split(/\s+/).filter(Boolean) },
      budget: { cpu_threads: 1, memory_mib: Number(memory), timeout_ms: Number(timeout) } };
    try {
      const p = await backend.plan(spec);
      setPlan(p); setPlannedSpec(spec);
    } catch (e) { setError(errorMessage(e)); } finally { setBusy(false); }
  }
  async function execute() {
    if (!plan || !plannedSpec) return;
    setBusy(true); setError(""); setResult(null);
    try { setResult(await backend.run(plannedSpec, plan.plan_hash)); } catch (e) { setError(errorMessage(e)); }
    finally { setBusy(false); }
  }
  return (
    <div className="shell">
      <aside><h1>MoleculeLab</h1><p className="tag">Scientific IDE / foundation</p>
        <div className="activeNav">Compute Workbench</div>
        <h2>Planned studios</h2><ul>{planned.map(name => <li key={name}>{name}</li>)}</ul>
      </aside>
      <main>
        <header><div><h2>Compute Workbench</h2><p>Preview a bounded local task before execution.</p></div><span className={connected ? "status live" : "status"}>{connected ? "Rust core connected" : "Desktop runtime unavailable"}</span></header>
        <div className="panels">
          <section><h3>Atom inventory</h3><p>Enter element symbols separated by spaces. This is not a structure editor.</p>
            <label>Elements<input disabled={busy} value={atoms} onChange={e => { setAtoms(e.target.value); reset(); }} /></label>
            <label>Requested operation<select disabled={busy} value={operation} onChange={e => { setOperation(e.target.value as Operation); reset(); }}>
              <option value="atom_formula">Hill formula (native)</option>
              <option value="descriptors">Descriptors (not connected)</option>
              <option value="quantum_single_point">Quantum single point (not connected)</option>
              <option value="molecular_dynamics">Molecular dynamics (not connected)</option>
              <option value="docking">Docking (not connected)</option>
            </select></label>
            <div className="fields">
              <label>Memory budget (MiB)<input type="number" min="1" step="1" disabled={busy} value={memory} onChange={e => { setMemory(e.target.value); reset(); }} /></label>
              <label>Time budget (ms)<input type="number" min="1" step="1" disabled={busy} value={timeout} onChange={e => { setTimeoutValue(e.target.value); reset(); }} /></label>
            </div>
            <button disabled={busy || !connected} onClick={review}>Validate & preview plan</button>
          </section>
          <section><h3>Execution plan</h3>
            {plan ? <><dl><dt>Provider</dt><dd>{plan.provider} · {plan.provider_version}</dd><dt>Estimated resources</dt><dd>{plan.estimate.cpu_threads} thread · {plan.estimate.memory_mib} MiB · {plan.estimate.time_ms} ms</dd><dt>Plan SHA-256</dt><dd className="hash">{plan.plan_hash}</dd></dl><p>{plan.estimate.basis}</p><button onClick={execute} disabled={busy}>Confirm and execute locally</button></> : <p>No validated plan.</p>}
            {result && <div className="result" role="status"><h3>{result.formula}</h3><p>{result.atom_count} atoms · {result.elapsed_micros} μs (in-process operation)</p><p>{result.scientific_scope}</p><p className="hash">Result SHA-256: {result.result_sha256}</p></div>}
          </section>
        </div>
        {error && <p role="alert" className="error">{error}</p>}
        <section className="capabilities"><h3>Engine registry</h3><p>Only the formula operation is implemented; listed external providers are candidates, not installed engines.</p>
          <table><thead><tr><th>Provider</th><th>Status</th><th>Scope / reason</th></tr></thead><tbody>
            {capabilities.map(c => <tr key={c.provider}><td>{c.provider}</td><td>{c.available ? "Available" : "Not connected"}</td><td>{c.reason}</td></tr>)}
          </tbody></table>
        </section>
      </main>
    </div>
  );
}

const root = document.getElementById("root");
if (!root) throw new Error("Missing application root");
createRoot(root).render(<React.StrictMode><App /></React.StrictMode>);
