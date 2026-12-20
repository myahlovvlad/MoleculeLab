# MoleculeLab Desktop 0.1 input inventory

Snapshot checked against `3582c3c58790c5ec9241950f092efccd9ee8a4ce` and the supplied working-tree inputs on 2026-12-20. Paths are repository-relative. SHA-256 values cover raw local bytes. Paths containing `!` identify members hashed from uncompressed ZIP bytes. Gate IDs reference the acceptance matrix. A gate link is narrower than full acceptance of the parent requirement.

The trace and acceptance hashes identify their supplied baseline before implementation evidence was added.

## Subsequent inputs

- The owner supplied `docs/MoleculeLab_CASE-001.zip` (local input, SHA-256 `c1f28516de7465b84d2662a93b8dc17e9afdfe5ce2f7162ef5c871937508f059`). The proposed v1.0 package contains both 20-row datasets, the screening policy, rubric, RDKit 2025.09.4 references, and the independent-transfer answer key. The ten manifest hashes and both reference classifications were verified against the supplied files and policy. D07 and EDU-01 still require method-matched production qualification and product evidence. The archive remains local so it can be supplied separately from the learner data.
- The owner confirmed that comp-chem belongs to them. The pinned workspace's `MIT OR Apache-2.0` declaration remains on record. The installer needs distribution notices for the actual dependency set and packaged acceptance.

## Product, requirements and release inputs

| Actual path | Version and recorded status | Applicable requirements and release | SHA-256 |
|---|---|---|---|
| `docs/product/Product_Vision_v2.md` | v2, proposed for approval | UX-01–03, TPL-01, EDU-01, Desktop 0.1 and later product scope | `900f69d679733acd228b8c99b9bc3c382115ea3a204df3bb11bbd39013841934` |
| `docs/ux/UX_Interaction_Specification.md` | 2026-12-20, no explicit version, proposed | D06 and UX-01, UX-02/03 later, Desktop 0.1 and later | `5ce0e8953290d4ba7062599aeef8fb953cf951344a64968eb51bac62f8df5d19` |
| `docs/architecture/Scientific_Document_Model.md` | 2026-12-20, no explicit version, proposed logical contract | ARC-02/03, DAT-01–04, WF-01/07, D01/D02/D05/D08, Desktop 0.1 and later | `09430d082ecd965d2e40b241b09e361ceb1c8b98b538684c8ce2ffb99cecd25c` |
| `docs/Scientific_Template_Registry.md` | v1.0, proposed scope | TPL-01, T01–T03 required and T04/T05 conditional in proposed Desktop 0.1, later templates deferred | `5a41bfebfdd6585f07e87623197413c14c5baf35f24ac33818fbe2c709a7c24d` |
| `docs/User_Journey_Specification.md` | v1.0, proposed journeys | D02–D09, EDU-01, J01–J04 required and J05/J06 conditional in proposed Desktop 0.1 | `1467e75fada1697d51e5f571f3dd43decb771778bad1c8cf776f62dfb76bf520` |
| `docs/srd/MoleculeLab_Master_SRD_v1.2.md` | v1.2, proposed baseline, UX-D01–D06 approved | D01–D09, C01/C02 and historical SRD IDs, Desktop 0.1 and later | `99cb6f0a5fe0e71aa5c71c3a757c4577fffd62ee1b2ffea3771f660e5c8e0ceb` |
| `docs/MoleculeLab_requirements_trace_v1.2.csv` | v1.2, proposed consolidation | 164 requirement IDs, Desktop 0.1 slice links and indicative later targets | `597a29cba16bc7bb23ac85c508e0a94eb271d7506651e1a0d17c143cc3f7aaac` |
| `docs/Desktop_0.1_Release_Acceptance_Matrix.csv` | Desktop 0.1, authoritative checklist subject to approved scope, all source rows `NOT_ASSESSED` | D01–D09 required and C01/C02 conditional per checklist | `1e7c128eb9bf71c3f34d96ecc9e38d3d11c8fecf9e8b8b8d2e4f7823ec12af3b` |
| `docs/MoleculeLab_MVP_Implementation_Specification.md` | v1.0, proposed | D01–D09, C01/C02 conditional, Desktop 0.1 | `403c54f372490981dd535d81d14d6f8b69a2e4eb90002d4a57f7108d23ee0710` |
| `docs/mermaid-diagram.png` | Unversioned companion image, approval unrecorded | Standalone reference, requirement and release assignment unrecorded | `e9e1b142171604e46e167fe57abce4c6459f7e0702aad732950333337e39bb37` |

## Technical specifications

| Actual path | Version and recorded status | Applicable requirements and release | SHA-256 |
|---|---|---|---|
| `docs/MoleculeLab_Canonical_Molecular_Data_Model.md` | v1.0, proposed | ARC-02/03, D01 with D02–D05/D08/C01/C02 interfaces, Desktop 0.1 and proposed C03 | `0e63bae0768b7ab22f28b141d2571c302531f5f21b7dd1c91774026ad7c32c84` |
| `docs/MoleculeLab_High_Performance_Molecular_Renderer_Specification.md` | v1.0, proposed | D03, EDT-02/03, VIZ-01, Desktop 0.1 | `5470d1fec4e57689f59ad74c51e92c668ae1fac7b1ef7ec265cd8c49b4e38500` |
| `docs/MoleculeLab_Scientific_Compute_Runtime_Specification.md` | v1.0, proposed | D05, WF-01/02/04/07, CPU-01, NFR-02/03, API-01, Desktop 0.1 | `1e190f7f653384e27ad6d00ed04f91126c2a55cfe106f7e9ba7f00663fe60bca` |
| `docs/MoleculeLab_Reference_Harness_Numerical_Verification_Specification.md` | v1.0, proposed | D04, DES-01, NFR-01/05, cross-gate evidence for Desktop 0.1 and conditional C01/C02 | `5764217650e80b331033835e73334d18f8ccce6eb2d065e83aad22c33af9a30b` |
| `docs/MoleculeLab_Technical_Specifications.zip` | Unversioned archive, four proposed v1.0 members | Combined requirements of the four members below | `cea17aa86c2f9e6d3890cea0bc47846bff05e59b3f8cf1eddc255ce5835b52a5` |
| `docs/MoleculeLab_Technical_Specifications.zip!MoleculeLab_Force_Field_Geometry_Optimization_Specification.md` | v1.0, proposed | EDT-05/10, VIZ-01, CPU-01, NFR-01, separate C03 change request outside the current checklist | `7b027e16f9b8e287d4f9f63228e826b5e95f16f4df0848d76a9f108a6e18a509` |
| `docs/MoleculeLab_Technical_Specifications.zip!MoleculeLab_Conformer_Generation_Specification.md` | v1.0, proposed | EDT-04/03, VIZ-01, CPU-01, Desktop 0.1 C01 conditional | `b4e324ee53698db5fb1cfaaee15abe8036107105928d5a978172f2dace5f6547` |
| `docs/MoleculeLab_Technical_Specifications.zip!MoleculeLab_Molecular_Editor_Drawing_Mechanics_Specification.md` | v1.0, proposed | EDT-01/02/03/06/07/09/10, UX-01, RXN-01, D03 import/inspection in Desktop 0.1, full drawing planned for 0.2 | `beef72c61f0f160ca178feb9f4a3f891015b67f64f2231f070312ef032430018` |
| `docs/MoleculeLab_Technical_Specifications.zip!MoleculeLab_Rust_TypeScript_Integration_Specification.md` | v1.0, proposed | D01–D09, API-01, ARC-03, GUI-01–06, XPL-01, Desktop 0.1 | `a4b84fe132dd1157d28a032e8ef9380962d2cc3fa8b1920426a8c9ee0c0422a5` |

## Prior decisions and evidence inputs

| Actual path | Version and recorded status | Applicable requirements and release | SHA-256 |
|---|---|---|---|
| `docs/DECISION_REGISTER.md` | 2026-11-19, ML-001–016 and ML-018–022 accepted, ML-017 hypothesis | Educational vertical slice ML-021, local-first ML-009/011/018, independent verification ML-015/016 and pinned reuse ML-020, Alpha 0.1 | `c84f94b1f5cfb5dc7083ea130fbc83782400ba394f52a27a16224ed9d7e884d3` |
| `docs/srd/MoleculeLab_Master_SRD_v1.0.md` | v1.0-draft, historical read-only audit | 128 original IDs across S0–S4 | `4cd1022e29db989b9249dbf3527d41cce7b096c81662605f2bdf03a67e4bc5db` |
| `docs/srd/MoleculeLab_requirements_trace.csv` | v1.0 companion, historical audit | 128 original IDs across S0–S4 | `bd50a397d34811ffb0c429cb822fd1f3d5c37f685f293c5b947042ac71f07f32` |
| `docs/srd/MoleculeLab_SRD_v1.1_addendum.md` | v1.1, foundation baseline | Existing 128 IDs and added IDE foundation scope, including XPL/GUI/RUN requirements | `123e21f48c3a93347b5994e665f5b348fd6d519130331e01ed25a54df730f01c` |
| `docs/srd/MoleculeLab_requirements_trace_v1.1.csv` | v1.1, foundation baseline | 153 historical and foundation IDs | `80fe33523e025f28dbc4dcd94895430ae5da1a8459bcff656bfd0da3b5ba5533` |
| `docs/ALPHA_01_RELEASE_PLAN.md` | Alpha 0.1 plan, gate definitions | G0–G5, original educational release scope | `9a8746f6d6a6df2184c9eff00abf280f410c39d90557e149d485ad28f529b466` |
| `docs/E2E_USER_SCENARIOS.md` | Unversioned scenarios, specified | CASE-001-A/B contracts, D07, EDU-01 and F8/G3 | `af7e7da5e517006b693db765dfe4c9012de3b3e00045a88ce94fc777e3087714` |
| `docs/REUSE_AND_LICENSE_AUDIT.md` | Unversioned, preliminary | ARC-05, ML-020, G0, D01/D09 | `1a66ff553b4fc06990b5f392aecc861d9cc229d701a478f948790f9248b6de07` |
| `docs/architecture/VERIFICATION_PLAN.md` | 2026-12-20, F0–F8 proposed, H1–H3 historical receipts | DES-01, NFR-01/05, EDT-03/04, QM-01, foundation and Desktop 0.1 candidate evidence | `6c411f25b40ad9396233dd21f89450f3d2c383dc6a6faab71d8be9fd783e2fb9` |
| `docs/audit/MoleculeLab_evidence_ledger.csv` | Historical SRD evidence register | Evidence IDs cited by the historical traces, S0–S4 | `ea22d34c2d61313c0a5f3391c31c55e74671b6b1a4e72bb3ed5e1c4e56b4e0fe` |
| `docs/audit/MoleculeLab_historical_hash_check.csv` | Historical comparison receipt | Frozen upstream evidence applicability, S0–S4 | `1394fba7be78eecf6b00df838e5671e81036a3186864a7b5395ad834592c8969` |
| `verification/README.md` | Unversioned, historical harness scope and replay instructions | H1–H3, D04 and conditional C01/C02 candidate evidence | `700fd35beac6bb1a218c295b5283179c3681f1a80b77c17b0729dcd3eccac924` |
| `verification/native/Cargo.toml` | Pinned verification adapter, build input | ARC-04/05, D01/D04/D09, H1–H3 and conditional C01/C02 | `ed70ba97b563d0167197e06f887ac5c4dc596904ccd1f07b4f769f8e19c15c47` |
| `verification/native/Cargo.lock` | Exact verification dependency resolution | ARC-04/05, D01/D04/D09, H1–H3 and conditional C01/C02 | `02debf8ee65fc67278ff2d9789f844eee58127191da23ed90d45c46785005e69` |

## Missing inputs and scope conflicts

| Required source with no local path | Cited version and status | Applicability | Expected SHA-256 from SRD v1.2 §2 |
|---|---|---|---|
| `Information_Architecture.md` | v1.1 cited by the registry, source unavailable | D06, UX-01/02 | `69179a41eb5a3a750b236c33f2e3072ce009fe9313ed5ba72dd0dae07c6caf63` |
| `Interaction_Reference_Matrix.md` | v1.1 cited by the registry, source unavailable | D06, UX-01/02 | `dd470974170cb8c720019713747ac077ab9eb2763de6a3f88fbc86d4a59e45ed` |
| `Desktop_Design_System.md` | v1.1 cited by the registry and journey spec, source unavailable, exact visual tokens proposed | D06/D09, GUI-01/06, UX-01 | `5c98e3f5643e6c4f230136be39c1361a181dd921d7bc255c9e0c170899867ce6` |

- **UX and release authority.** SRD v1.2 records approval for document-centric interaction, collapsible panels, minimalist scientific editing, shared template → wizard → graph identity, optional contextual Copilot and balanced density (UX-D01–D06). Editable graph and Copilot arrive later. Exact visual tokens and CR-01–07 remain proposed in the source snapshot. The three unavailable companions limit exact UX verification. Retain historical dependency edges and F0–F8/G0–G5 gates. The four ZIP specs leave C03 as a separate proposal. C01/C02 remain conditional on domain evidence. The renderer and MVP both propose performance targets that require measurements before acceptance.
- **Trace and checklist.** v1.2 preserves all 153 v1.1 rows and their original cell values and adds 11 IDs. All matrix parents have reverse trace links. The trace additionally links UX-02 and TPL-01 to D05/D06, UX-01 to D06 and EDU-01 to D07. These are supplemental trace anchors. The source matrix defines the gate parent sets. Its supplied status, `NOT_ASSESSED`, records no release qualification. All six locally available sources with expected hashes in SRD v1.2 §2 matched.
- **Case001, D07/T02/J03/EDU-01.** The repository includes the scenario contracts and candidate descriptor fixtures in `verification/cases-chemistry.json`. The approved original CASE-001-A dataset and release manifest for 12–20 molecules, exact screening criteria and expected membership, and CASE-001-B transfer asset, expected outcomes and rubric were unavailable in the repository, task attachment and ZIP. Formal D07 and EDU-01 acceptance depends on those assets. D08 and D09 follow D07 for release acceptance. Historical candidate fixtures remain applicable only within their documented qualification.
- **comp-chem, ARC-05 and D01/D04/D09.** `verification/native` pins `a3ce63b49751cb7c2d599dd9ff6f6370b83c1029`. The workspace production manifests have no direct comp-chem dependency at this baseline. The local Git cache contains the pinned tree. Its workspace manifest declares `MIT OR Apache-2.0`, the relevant crates inherit it, and the tree contains notices for third-party 3Dmol and RDKit. No first-party license text is present in that tree. Production provider integration and applicable redistribution rights require separate evidence. D09 distribution remains gated by the package dependency, license and SBOM review.
- **Historical scientific evidence.** H1/H2 cover recorded descriptor domains and limited conformer/format semantics. H3 covers the stated RHF fixtures and leaves H₂O open. Use matching inputs, methods, provider revisions, environment and comparators before reusing receipts. A historical receipt by itself cannot close production-path or packaged gates.
