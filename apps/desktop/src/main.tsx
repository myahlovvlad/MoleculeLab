import { StrictMode, useEffect, useRef, useState, type FormEvent, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import type { DescriptorPlan, DescriptorRun, ExportFormat, ExportReceipt, MoleculeRevision, ProjectSummary, ProjectView } from "./contracts";
import { MoleculeInspector, MoleculeView, type Selection } from "./molecule-view";
import { MolecularEditor } from "./components/MolecularEditor";
import { PlanReview, ResultInspector, ResultView } from "./result-view";
import { errorMessage, requiresReopen, workspace } from "./transport";
import "./styles.css";

type Document = "structure" | "properties" | "input" | "editor";
type Dialog = { kind: "project" } | { kind: "import" } | {
  kind: "plan"; plan: DescriptorPlan; smiles: string; reproduceId?: string;
};
type Problem = { message: string; reopen: boolean };
type RunOrigin = "executed" | "loaded" | "reproduced";

function readPreference(key: string, fallback: string): string {
  try { return localStorage.getItem(`moleculelab.${key}`) ?? fallback; }
  catch { return fallback; }
}

function savePreference(key: string, value: string) {
  try { localStorage.setItem(`moleculelab.${key}`, value); }
  catch { /* Preferences remain available in memory. */ }
}

function Modal({ title, children, close, busy, action }: {
  title: string;
  children: ReactNode;
  close: () => void;
  busy: boolean;
  action: (event: FormEvent<HTMLFormElement>) => void;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => { ref.current?.showModal(); }, []);
  return <dialog ref={ref} aria-labelledby="modal-title" onCancel={event => { event.preventDefault(); if (!busy) close(); }}>
    <form className="modal-form" onSubmit={action}>
      <header className="modal-heading"><h2 id="modal-title">{title}</h2></header>
      {children}
    </form>
  </dialog>;
}

function App() {
  const [projects, setProjects] = useState<ProjectSummary[] | null>(null);
  const [project, setProject] = useState<ProjectView | null>(null);
  const [documentView, setDocumentView] = useState<Document>("structure");
  const [inputRevision, setInputRevision] = useState<MoleculeRevision | null>(null);
  const [selection, setSelection] = useState<Selection>(null);
  const [run, setRun] = useState<DescriptorRun | null>(null);
  const [runOrigin, setRunOrigin] = useState<RunOrigin>("loaded");
  const [exported, setExported] = useState<ExportReceipt | null>(null);
  const [dialog, setDialog] = useState<Dialog | null>(null);
  const [title, setTitle] = useState("");
  const [smiles, setSmiles] = useState("");
  const [importPreview, setImportPreview] = useState<MoleculeRevision | null>(null);
  const [problem, setProblem] = useState<Problem | null>(null);
  const [pending, setPending] = useState("");
  const [historyOpen, setHistoryOpen] = useState(false);
  const [explorer, setExplorer] = useState(() => readPreference("explorer", window.innerWidth < 940 ? "closed" : "open") === "open");
  const [inspector, setInspector] = useState(() => readPreference("inspector", window.innerWidth < 1080 ? "closed" : "open") === "open");
  const [theme, setTheme] = useState(() => readPreference("theme", matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"));
  const requestInFlight = useRef(false);
  const main = useRef<HTMLElement>(null);

  const busy = pending !== "";
  const activeRevision = project?.revision ?? null;
  const molecule = documentView === "input" ? inputRevision : activeRevision;
  const visibleRun = documentView === "properties" ? run : null;
  const historicRun = Boolean(visibleRun && visibleRun.result.plan.revision_id !== activeRevision?.revision_id);
  const historicRevision = Boolean(molecule && molecule.revision_id !== activeRevision?.revision_id);
  const showInspector = inspector && Boolean(visibleRun || molecule);

  function focusDocument() {
    requestAnimationFrame(() => {
      main.current?.scrollTo({ top: 0 });
      main.current?.focus();
    });
  }

  async function perform(label: string, task: () => Promise<void>) {
    if (requestInFlight.current) return;
    requestInFlight.current = true;
    setPending(label);
    setProblem(null);
    try { await task(); }
    catch (error) { setProblem({ message: errorMessage(error), reopen: requiresReopen(error) }); }
    finally { requestInFlight.current = false; setPending(""); }
  }

  function listProjects() {
    return perform("Opening local workspaceвЂ¦", async () => setProjects(await workspace({ action: "list_projects" }, "projects")));
  }

  useEffect(() => { void listProjects(); }, []);
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    savePreference("theme", theme);
  }, [theme]);
  useEffect(() => savePreference("explorer", explorer ? "open" : "closed"), [explorer]);
  useEffect(() => savePreference("inspector", inspector ? "open" : "closed"), [inspector]);

  function newProject() {
    setTitle("");
    setProblem(null);
    setDialog({ kind: "project" });
  }

  useEffect(() => {
    function keyboard(event: KeyboardEvent) {
      if (!(event.ctrlKey || event.metaKey) || event.shiftKey || event.altKey || dialog || busy) return;
      if (event.key.toLowerCase() === "n" && projects !== null) {
        event.preventDefault();
        newProject();
      }
      if (event.key.toLowerCase() === "o") {
        event.preventDefault();
        setExplorer(true);
        requestAnimationFrame(() => document.querySelector<HTMLButtonElement>(".project-list button:not(:disabled), .new-project:not(:disabled)")?.focus());
      }
    }
    window.addEventListener("keydown", keyboard);
    return () => window.removeEventListener("keydown", keyboard);
  }, [dialog, busy, projects]);

  function showProject(view: ProjectView) {
    setProject(view);
    setDocumentView("structure");
    setInputRevision(null);
    setSelection(null);
    setRun(null);
    setExported(null);
    setHistoryOpen(false);
    focusDocument();
  }

  function openProject(id: number) {
    void perform("Opening projectвЂ¦", async () => showProject(await workspace({ action: "open_project", project_id: id }, "project")));
  }

  function createProject(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void perform("Creating projectвЂ¦", async () => {
      const view = await workspace({ action: "create_project", title }, "project");
      setProjects(previous => [view.project, ...(previous ?? [])]);
      setDialog(null);
      showProject(view);
    });
  }

  function startImport() {
    setSmiles(activeRevision?.source_smiles ?? "");
    setImportPreview(null);
    setProblem(null);
    setDialog({ kind: "import" });
  }

  function importSmiles(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!project) return;
    const request = { project_id: project.project.id, expected_revision: activeRevision?.revision_id ?? null, smiles };
    if (!importPreview) {
      void perform("Validating SMILESвЂ¦", async () => setImportPreview(await workspace({ action: "preview_import", ...request }, "molecule")));
      return;
    }
    void perform("Saving molecule revisionвЂ¦", async () => {
      const view = await workspace({ action: "import_smiles", ...request }, "project");
      showProject(view);
      setDialog(null);
      setImportPreview(null);
    });
  }

  function reloadCurrentProject() {
    if (!project) return;
    void perform("Reloading projectвЂ¦", async () => {
      showProject(await workspace({ action: "open_project", project_id: project.project.id }, "project"));
      setImportPreview(null);
      if (dialog?.kind !== "import") setDialog(null);
    });
  }

  function previewCalculation() {
    if (!project || !activeRevision) return;
    void perform("Preparing calculation planвЂ¦", async () => {
      const plan = await workspace({ action: "preview", project_id: project.project.id, revision_id: activeRevision.revision_id }, "plan");
      setDialog({ kind: "plan", plan, smiles: activeRevision.source_smiles });
    });
  }

  function reviewReproduction() {
    if (!project || !run) return;
    void perform("Opening the exact input revisionвЂ¦", async () => {
      const plan = run.result.plan;
      const input = await workspace({ action: "read_revision", project_id: project.project.id, revision_id: plan.revision_id }, "molecule");
      setDialog({ kind: "plan", plan, smiles: input.source_smiles, reproduceId: run.result_id });
    });
  }

  function showResult(receipt: DescriptorRun, origin: RunOrigin) {
    setRun(receipt);
    setRunOrigin(origin);
    setDocumentView("properties");
    setExported(null);
    setHistoryOpen(false);
    focusDocument();
  }

  function execute(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (dialog?.kind !== "plan" || !dialog.plan.offers.some(offer => offer.available)) return;
    const { plan, reproduceId } = dialog;
    void perform(reproduceId ? "Reproducing result locallyвЂ¦" : "Running molecular propertiesвЂ¦", async () => {
      const receipt = reproduceId
        ? await workspace({ action: "reproduce", project_id: plan.project_id, result_id: reproduceId }, "run")
        : await workspace({ action: "execute", project_id: plan.project_id, revision_id: plan.revision_id, plan_hash: plan.plan_hash }, "run");
      setProject(view => {
        if (!view || view.results.some(result => result.id === receipt.result_id)) return view;
        return { ...view, results: [{ id: receipt.result_id, revision_id: plan.revision_id }, ...view.results] };
      });
      setDialog(null);
      showResult(receipt, reproduceId ? "reproduced" : "executed");
    });
  }

  function openResult(id: string) {
    if (!project) return;
    void perform("Reading saved resultвЂ¦", async () => showResult(await workspace({ action: "read_result", project_id: project.project.id, result_id: id }, "run"), "loaded"));
  }

  function inspectInput() {
    if (!project || !run) return;
    void perform("Reading saved input revisionвЂ¦", async () => {
      const revision = await workspace({ action: "read_revision", project_id: project.project.id, revision_id: run.result.plan.revision_id }, "molecule");
      setInputRevision(revision);
      setDocumentView("input");
      setSelection(null);
      focusDocument();
    });
  }

  function exportResult(format: ExportFormat) {
    if (!project || !run) return;
    setExported(null);
    void perform(`Exporting ${format.toUpperCase()}вЂ¦`, async () => {
      setExported(await workspace({ action: "export", project_id: project.project.id, result_id: run.result_id, format }, "export"));
    });
  }

  function closeDialog() {
    setDialog(null);
    setProblem(null);
  }

  function changeDocument(next: Document) {
    if (documentView !== next) setSelection(null);
    setDocumentView(next);
    focusDocument();
  }

  function select(value: Selection) {
    setSelection(value);
    setInspector(true);
  }

  const alert = problem && <div className="alert" role="alert">
    <p>{problem.message}</p>
    {problem.reopen && <button type="button" className="button small" onClick={reloadCurrentProject} disabled={busy}>Reload project</button>}
  </div>;

  return <div className="app-shell">
    <header className="app-bar">
      <div className="wordmark"><span className="molecule-mark" aria-hidden="true" /><span>MoleculeLab</span></div>
      <button className="button utility" aria-controls="project-explorer" aria-expanded={explorer} onClick={() => setExplorer(!explorer)}><span className="panel-icon" aria-hidden="true" /> Projects</button>
      <div className="app-bar-end">
        {projects !== null && <span className="local-mode"><span className="signal" aria-hidden="true" /> Local workspace</span>}
        <button className="button utility theme-button" onClick={() => setTheme(theme === "dark" ? "light" : "dark")} aria-label={theme === "dark" ? "Switch to light appearance" : "Switch to dark appearance"}>{theme === "dark" ? "Light" : "Dark"}</button>
      </div>
    </header>

    <div className={`workspace-grid${explorer ? " with-explorer" : ""}${showInspector ? " with-inspector" : ""}`}>
      {explorer && <aside id="project-explorer" className="explorer" aria-label="Project explorer">
        <div className="sidebar-heading"><h2>Проекты</h2></div>
        <button className="button new-project" onClick={newProject} disabled={busy || projects === null} aria-keyshortcuts="Control+N Meta+N"><span aria-hidden="true">+</span> New project</button>
        {projects && projects.length > 0 ? <nav className="project-list" aria-label="Local projects">
          {projects.map(item => <button key={item.id} className="project-link" aria-current={project?.project.id === item.id ? "page" : undefined}
            onClick={() => openProject(item.id)} disabled={busy}><span className="folder-icon" aria-hidden="true" /><span>{item.title}</span></button>)}
        </nav> : <p className="sidebar-empty">{projects ? "No projects yet" : "Local project library"}</p>}
      </aside>}

      <div className="document-pane">
        {project && <>
          <div className="document-toolbar">
            <div className="project-title" title={project.project.title}><span className="folder-icon" aria-hidden="true" /><span>{project.project.title}</span></div>
            <div className="command-group">
              {documentView === "structure" && activeRevision && <>
                <button className="button" onClick={startImport} disabled={busy}>Заменить SMILES</button>
                <button className="button primary" onClick={previewCalculation} disabled={busy}>Рассчитать</button>
              </>}
              {visibleRun && <details className="export-menu">
                <summary className="button">Экспорт</summary>
                <div className="export-options" aria-label="Export formats">
                  {(["csv", "json", "html"] as const).map(format => <button key={format} className="button utility" onClick={event => {
                    event.currentTarget.closest("details")?.removeAttribute("open");
                    exportResult(format);
                  }} disabled={busy}>Export {format.toUpperCase()}</button>)}
                </div>
              </details>}
              {(visibleRun || molecule) && <button className="button utility inspector-toggle" aria-controls="workspace-inspector" aria-expanded={showInspector} onClick={() => setInspector(!inspector)}><span className="panel-icon right" aria-hidden="true" /> Inspector</button>}
            </div>
          </div>
          <nav className="document-tabs" aria-label="Документы проекта">
            <button aria-current={documentView === "structure" ? "page" : undefined} onClick={() => changeDocument("structure")} disabled={busy}>Структура</button>
            {run && <button aria-current={documentView === "properties" ? "page" : undefined} onClick={() => changeDocument("properties")} disabled={busy}>Молекулярные свойства</button>}
            {inputRevision && <button aria-current={documentView === "input" ? "page" : undefined} onClick={() => changeDocument("input")} disabled={busy}>Исходные данные</button>}<button aria-current={documentView === "editor" ? "page" : undefined} onClick={() => changeDocument("editor")} disabled={busy}>{"\u041a\u043e\u043d\u0441\u0442\u0440\u0443\u043a\u0442\u043e\u0440"}</button>
          </nav>
        </>}

        <main ref={main} tabIndex={-1} aria-label="Активный документ" className={(!project || (!molecule && !visibleRun)) ? "document-content welcome-content" : "document-content"}>
          {!dialog && alert}
          {documentView === "editor" && <MolecularEditor />}
          {!project && <div className="welcome">
            <span className="welcome-symbol" aria-hidden="true"><span className="molecule-mark" /></span>
            <h1>Ваше молекулярное рабочее пространство</h1>
            <p>{projects?.length ? "Откройте проект, чтобы изучить молекулу и результаты." : "Создайте проект, чтобы импортировать молекулу и рассчитать свойства."}</p>
            {projects === null && problem
              ? <button className="button primary" onClick={listProjects} disabled={busy}>Повторить загрузку</button>
              : <button className="button primary" onClick={newProject} disabled={busy || projects === null}>Новый проект</button>}
            {projects && projects.length > 0 && !explorer && <button className="button" onClick={() => setExplorer(true)}>Показать проекты</button>}
          </div>}
          {project && !molecule && !visibleRun && <div className="welcome">
            <span className="welcome-symbol" aria-hidden="true"><span className="molecule-mark" /></span>
            <h1>Импорт молекулы</h1>
            <p>Вставьте SMILES, чтобы увидеть связи и сохранить ревизию.</p>
            <button className="button primary" onClick={startImport} disabled={busy}>Импорт SMILES</button>
          </div>}
          {visibleRun && <>
            <ResultView run={visibleRun} origin={runOrigin} historical={historicRun} exported={exported} />
            <div className="result-actions">
              <button className="button" disabled={busy} onClick={inspectInput}>Исходная ревизия</button>
              <button className="button" disabled={busy} onClick={reviewReproduction}>Просмотр воспроизведения</button>
              {!historicRun && <button className="button" disabled={busy} onClick={previewCalculation}>Просмотр расчёта</button>}
            </div>
          </>}
          {molecule && !visibleRun && documentView !== "editor" && <MoleculeView key={molecule.revision_id} molecule={molecule} selected={selection} onSelect={select} historical={historicRevision} />}
        </main>

        {historyOpen && project && <section className="history-drawer" id="result-history" aria-labelledby="history-title">
          <div className="sidebar-heading"><h2 id="history-title">Result history</h2><button className="button utility small" onClick={() => setHistoryOpen(false)}>Close</button></div>
          {project.results.map(result => <button key={result.id} className="history-entry" onClick={() => openResult(result.id)} disabled={busy}>
            <span>Молекулярные свойства</span><code>{result.id.slice(0, 12)}</code><span className="status-chip">{result.revision_id === activeRevision?.revision_id ? "Current input" : "Historical"}</span>
          </button>)}
        </section>}
      </div>

      {showInspector && <aside id="workspace-inspector" className="inspector" aria-label="Inspector">
        <div className="sidebar-heading"><h2>{visibleRun ? "Provenance" : "Inspector"}</h2><button className="button utility small" onClick={() => setInspector(false)}>Скрыть</button></div>
        {visibleRun ? <ResultInspector run={visibleRun} /> : molecule && <MoleculeInspector molecule={molecule} selected={selection} />}
      </aside>}
    </div>

    <footer className="status-bar">
      <span role="status">{pending || (project ? (activeRevision ? "Сохранено локально" : "Project saved") : projects ? "Ready" : "Local workspace")}</span>
      {project && project.results.length > 0 && <button className="button utility small" aria-controls="result-history" aria-expanded={historyOpen} onClick={() => setHistoryOpen(!historyOpen)} disabled={busy}>Result history</button>}
    </footer>

    {dialog?.kind === "project" && <Modal title="New project" close={closeDialog} action={createProject} busy={busy}>
      <div className="modal-body">
        <label htmlFor="project-title">Название проекта</label>
        <input id="project-title" autoFocus autoComplete="off" required maxLength={120} value={title} disabled={busy} onChange={event => { setTitle(event.target.value); setProblem(null); }} />
        <p className="field-hint">Проекты хранятся в локальном хранилище MoleculeLab.</p>{alert}
      </div>
      <div className="modal-footer"><button type="button" className="button" onClick={closeDialog} disabled={busy}>Отмена</button><button className="button primary" type="submit" disabled={busy || !title.trim()}>Создать проект</button></div>
    </Modal>}

    {dialog?.kind === "import" && <Modal title={activeRevision ? "Replace SMILES" : "Import SMILES"} close={closeDialog} action={importSmiles} busy={busy}>
      <div className="modal-body">
        <label htmlFor="smiles">SMILES</label>
        <textarea id="smiles" autoFocus autoComplete="off" spellCheck={false} placeholder="e.g. CCO" required rows={3} disabled={busy} value={smiles}
          onChange={event => { setSmiles(event.target.value); setImportPreview(null); setProblem(null); }} />
        {importPreview && <div className="import-review" aria-live="polite">
          <h3>Разобранный ввод</h3><div className="input-summary"><code>{importPreview.source_smiles}</code></div>
          <p>{importPreview.atoms.length} graph {importPreview.atoms.length === 1 ? "atom" : "atoms"} and {importPreview.bonds.length} {importPreview.bonds.length === 1 ? "bond" : "bonds"}.</p>
          {!importPreview.geometry && <p>SMILES import stores connectivity without spatial coordinates.</p>}
          {activeRevision && activeRevision.revision_id !== importPreview.revision_id && <p>Saving this input makes results for the previous revision historical.</p>}
        </div>}
        {alert}
      </div>
      <div className="modal-footer"><button type="button" className="button" onClick={closeDialog} disabled={busy}>Отмена</button><button className="button primary" type="submit" disabled={busy || !smiles.trim()}>{importPreview ? "Confirm import" : "Preview import"}</button></div>
    </Modal>}

    {dialog?.kind === "plan" && <Modal title={dialog.reproduceId ? "Review reproduction" : "Review molecular properties"} close={closeDialog} action={execute} busy={busy}>
      <div className="modal-body">
        <PlanReview plan={dialog.plan} smiles={dialog.smiles} />
        {dialog.reproduceId && <p className="review-note">Runs the saved plan again with its exact input and provider. MoleculeLab compares the new output with the stored result.</p>}
        {!dialog.plan.offers.some(offer => offer.available) && <div className="alert" role="alert"><p>Calculation blocked. No descriptor applies to this SMILES under the installed method. Import a qualified input to continue.</p></div>}
        {pending && <p role="status" className="review-note">{pending}</p>}
        {alert}
      </div>
      <div className="modal-footer"><button type="button" className="button" onClick={closeDialog} disabled={busy}>Отмена</button><button className="button primary" type="submit" disabled={busy || !dialog.plan.offers.some(offer => offer.available)}>{dialog.reproduceId ? "Approve and reproduce" : "Approve and run"}</button></div>
    </Modal>}
  </div>;
}

const root = document.getElementById("root");
if (!root) throw new Error("Missing application root");
createRoot(root).render(<StrictMode><App /></StrictMode>);
