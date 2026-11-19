# Local-first data, cache, provenance and scientific execution policy

**ML-018:** primary project data resides on user device. No cloud sync/AI transmission by default. **ML-019:** trusted typed compute nodes only in Alpha; future isolated user computing separately approved.

## Data classes and consent

| Class | Default | Remote disclosure |
|---|---|---|
| project metadata/hypotheses/learner responses | local encrypted-at-rest where practical | only explicit chosen share/sync |
| molecular structures and scientific datasets | local project | scoped per-job compute permission |
| computed artifacts + provenance | local; project-scoped | explicit consent/scope |
| provider API keys/OAuth credentials | local OS keychain/secure store | never in project, telemetry or exports |
| analytics | local | opt-in minimal aggregate events |
| curated public lessons, reference sets | local/packaged | shareable when rights checked |

Consent choices are separate: provider API calls, one-off remote compute, selected project sync, public sharing, usage analytics, contact marketing.

## Trust boundaries

Desktop process ↔ trusted Rust scientific core ↔ explicit remote API ↔ optional future Cloud Harness. Model-generated text is untrusted. Imported SMILES annotations, papers, user docs and tool output must not function as instructions for network, filesystem or process execution. One tenant cannot access another tenant's private artifacts.

## Multi-level cache

- L1 curated validated educational explanations, indexed by version/language/topic/rubric.
- L2 verified molecular descriptor outputs, exact normalized molecule identity + stereo/protonation/isotope/charge policy + method version + parameters.
- L3 scientific calculation artifact; complete input identity, geometry, theory/basis, engine/build/environment, seed and tolerances.
- L4 AI prompt-context/provider-side prefix cache, obey provider terms; semantic matches retrieve hints only, not executable scientific numbers.
- L5 evidence/reference index with source, scope, independent validation and review state.

**No semantic cache hits for physical calculations.** Two equivalent looking SMILES may encode distinct chemical conditions; canonicalization method is included in identity.

`computation_key = SHA256(canonical_serialization(input_identity, method, parameter_set, engine_build, relevant_environment, seed))`. Domain-separated versioned serialization; content hashes verified on retrieval. Key is not automatically a proof of correct computation.

Cache policy: private by default; shared only when license permits and user explicitly publishes. Model the distinction `REUSE_EXACT`, `REUSE_REFERENCE_ONLY`, `RECOMPUTE_REQUIRED`, `INTEGRITY_FAILURE`. For concurrent equivalent jobs, deduplicate work but preserve per-user job IDs, access checks and audit history.

## Provenance / evidence record

Each artifact has: artifact_id, content SHA-256, input IDs and hashes, RWIR revision, method name/version, parameters with units, environment/build, provider, timestamp, execution status, check findings, origin, parent IDs, AI contribution, scope of validation. Results are append-only versioned with immutable-hash link; old revisions never silently overwritten.

Scientific claim evidence statuses:
- `REFERENCE_DATA` — sourced reference, not necessarily verified locally.
- `EDUCATIONAL_SIMULATION` — teaching simplification.
- `COMPUTED_UNVALIDATED` — calculation completed without sufficient scientific validation.
- `CHECKED_FOR_SCOPE` — specified checks performed and documented.
- `OUT_OF_DOMAIN`, `INSUFFICIENT_EVIDENCE`, `REQUIRES_EXPERIMENTAL_VALIDATION`.

Only controlled verification rules may change evidence status; no LLM-only approval.

## Trusted compute Alpha

Allowlist of typed nodes with compatible Rust execution providers, bounded parameters, supported methods, explicit resource budgets, timeouts and cancellation. No arbitrary Python/Rust/scripts or shell from AI in privileged app. Use temporary directories for imported files and reject path traversal/zip bombs/oversized datasets.

Future user-code: per-job VM/microVM or equivalent evaluated isolation, no raw host mount/secrets, deny network egress, CPU/memory/time/pid limits, readonly root image, independent artifact exchange and security review. Docker alone is not a security guarantee.

## Cloud Harness roadmap (not in alpha)

AuthN/AuthZ + per-resource permissions → RWIR validator → provider/router + spend reservation → exact cache → isolated scheduler/worker → independent scientific review → artifact store → consented sync. A user's ChatGPT account is not a general shared commercial backend credential; review current platform terms before integration.

## Storage lifecycle

Project opt-out of sync must not delete local project. Delete remote copy is distinct from disconnect sync. For one-off jobs document temporary retention; record third-party AI provider retention conditions separately. Never promise deletion from providers not under MoleculeLab control.

## Threat test matrix

T1 Malicious molecule annotation attempts prompt/tool injection → no execution.
T2 AI invents method or CLI argument → rejected as unknown node/parameter.
T3 Cross-user artifact ID → denied even on cache hit.
T4 Corrupted cached bytes → checksum failure, recompute.
T5 User changes charge/stereo/parameters → invalid cache.
T6 Model loops expensive tool → server-side ceiling before execution.
T7 Offline user opens saved project → no network access occurs.
T8 Changed DAG on two devices → no silent overwrite; versions preserved.
