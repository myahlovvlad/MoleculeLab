# Reuse and license audit — initial evidence

**Status:** preliminary. Not a legal clearance or scientific verification. Do NOT integrate dependency/source until its exact license and provenance are examined.

## Candidate source projects

| Repo | Proposed use | Verified fact / unresolved |
|---|---|---|
| [comp-chem](https://github.com/myahlovvlad/comp-chem) | Core chemistry structures, IO, descriptors | Root Cargo.toml previously inspected: workspace includes core-chem, chem-io, chem-descriptors, chem-scoring, docking, quantum-chem, force-field, chem-conformers, chem-viz, chem-workflow; workspace.package license field `MIT OR Apache-2.0`; no root LICENSE was found in that check |
| [q2sc-platform](https://github.com/myahlovvlad/q2sc-platform) | Concepts / workflows / scientific data | Root LICENSE not found in preliminary check; actual dependencies and ownership unverified |
| [Computational-chemistry_course](https://github.com/myahlovvlad/Computational-chemistry_course) | Learning content, assignments, rubrics | Root LICENSE not found in preliminary check; text/images and imported content rights unverified |

## Mandatory implementation checks

1. Pin exact source commit SHAs; review current tree and per-crate Cargo.toml licenses.
2. Inspect license files **inside** modules and third-party library metadata; root manifest claim alone is insufficient for project-wide rights.
3. Review original authorship and permissions (particularly university/institutional/commercial materials). Never assume every item in a personal repo is free of restrictions.
4. Validate API surface and cross-OS build success.
5. Verify numerical methods with independent reference fixtures and document supported domain.
6. Prefer Cargo Git dependency pinned `rev` or published crate. Avoid forking/pasting code solely for speed; if unavoidable retain attribution and source SHA.
7. Generate dependency bill of materials, license report and vulnerability audit for release.
8. Draft appropriate MoleculeLab LICENSE only after confirming owner intent; repo is currently private; do not implicitly declare existing code open source.

## Hold points

No unverified commercial redistribution of RDKit assets, benchmark datasets, article figures, named institutional logos or third-party research libraries. No deceptive benchmark or production readiness claims.

## Codex output required

`docs/REUSE_AUDIT_RESULT.md` per module with repository, pinned commit, module path, license, API used, build/test logs, quantitative scientific benchmark, risk and adopt/reject decision.
