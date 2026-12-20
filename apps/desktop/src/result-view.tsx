import type { DescriptorPlan, DescriptorRun, ExportReceipt } from "./contracts";

const descriptorNames: Record<string, string> = {
  Formula: "Molecular formula",
  MW: "Average molecular mass",
  HBD: "Hydrogen-bond donors",
  HBA: "Hydrogen-bond acceptors",
  TPSA: "Topological polar surface area",
  CrippenLogP: "Crippen logP",
  FormalCharge: "Formal charge",
  HeavyAtoms: "Heavy atoms",
  CycleRank: "Cycle rank",
};

function unitName(unit: string): string {
  return unit === "angstrom^2" ? "Å²" : unit || "—";
}

export function PlanDetails({ plan }: { plan: DescriptorPlan }) {
  return <dl className="metadata stacked">
    <div><dt>Template</dt><dd><code>{plan.template}</code></dd></div>
    <div><dt>Method</dt><dd><code>{plan.method}</code></dd></div>
    <div><dt>Provider</dt><dd>{plan.provider}</dd></div>
    <div><dt>Provider revision</dt><dd><code>{plan.provider_revision}</code></dd></div>
    <div><dt>Provider build</dt><dd><code>{plan.provider_build}</code></dd></div>
    <div><dt>Исходная ревизия</dt><dd><code>{plan.revision_id}</code></dd></div>
    <div><dt>Input content SHA-256</dt><dd><code>{plan.content_sha256}</code></dd></div>
    <div><dt>Plan SHA-256</dt><dd><code>{plan.plan_hash}</code></dd></div>
  </dl>;
}

export function PlanReview({ plan, smiles }: { plan: DescriptorPlan; smiles: string }) {
  return <>
    <div className="input-summary"><code>{smiles}</code><span>{plan.atom_count} graph {plan.atom_count === 1 ? "atom" : "atoms"}</span></div>
    <p className="review-note">Runs locally on {plan.cpu_threads} CPU {plan.cpu_threads === 1 ? "thread" : "threads"}. No external data transfer.</p>
    <div className="review-section"><h3>Qualification and limitations</h3><p>{plan.limitations}</p></div>
    <div className="table-scroll review-table"><table aria-label="Descriptor availability">
      <thead><tr><th scope="col">Descriptor</th><th scope="col">Unit</th><th scope="col">Availability</th></tr></thead>
      <tbody>{plan.offers.map(offer => <tr key={offer.id}>
        <th scope="row">{descriptorNames[offer.id] ?? offer.id}</th>
        <td>{unitName(offer.unit)}</td><td>{offer.available ? "Available" : offer.reason ?? "Unavailable"}</td>
      </tr>)}</tbody>
    </table></div>
    <details className="review-plan" open>
      <summary>Method and approval details</summary>
      <PlanDetails plan={plan} />
    </details>
  </>;
}

export function ResultView({ run, origin, historical, exported }: {
  run: DescriptorRun;
  origin: "executed" | "loaded" | "reproduced";
  historical: boolean;
  exported: ExportReceipt | null;
}) {
  const { plan, values } = run.result;
  return <>
    <header className="document-heading">
      <div><div className="document-label">Calculation result</div><h1>Молекулярные свойства</h1></div>
      {historical && <span className="status-chip historical">Historical result</span>}
    </header>
    <div className="result-banner" role="status">
      <span className="signal" aria-hidden="true" />
      <strong>{origin === "loaded" ? "Opened saved result" : origin === "reproduced" ? "Reproduced with a fresh run" : run.cache_hit ? "Reused cached result" : "Computed locally"}</strong>
      <span className="divider-dot" aria-hidden="true">·</span><code>{plan.template}</code>
    </div>
    <section className="table-card descriptor-table" aria-label="Molecular property values">
      <div className="table-scroll"><table>
        <thead><tr><th scope="col">Descriptor</th><th scope="col">Value</th><th scope="col">Unit</th><th scope="col">Diagnostic</th></tr></thead>
        <tbody>{values.map(descriptor => <tr key={descriptor.id}>
          <th scope="row">{descriptorNames[descriptor.id] ?? descriptor.id}</th>
          <td className="numeric result-value">{descriptor.value ?? <span className="quiet">Unavailable</span>}</td>
          <td>{unitName(descriptor.unit)}</td><td className="quiet">{descriptor.reason ?? "—"}</td>
        </tr>)}</tbody>
      </table></div>
    </section>
    <section className="result-limits"><h2>Qualification and limitations</h2><p>{plan.limitations}</p></section>
    {exported && <section className="export-note" role="status">
      <h2>Export saved</h2>
      <dl className="metadata stacked"><div><dt>Local file</dt><dd><code>{exported.path}</code></dd></div>
        <div><dt>Export SHA-256</dt><dd><code>{exported.sha256}</code></dd></div></dl>
    </section>}
  </>;
}

export function ResultInspector({ run }: { run: DescriptorRun }) {
  return <section className="inspector-block"><h3>Result provenance</h3>
    <dl className="metadata stacked"><div><dt>Result SHA-256</dt><dd><code>{run.result_id}</code></dd></div></dl>
    <PlanDetails plan={run.result.plan} />
    <dl className="metadata stacked"><div><dt>Cache key</dt><dd><code>{run.result.plan.cache_key}</code></dd></div></dl>
  </section>;
}
