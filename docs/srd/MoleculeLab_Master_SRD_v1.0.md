# MoleculeLab Scientific IDE
## Master System Requirements Document (SRD) · v1.0-draft
**Дата аудита:** 19 декабря 2026 г. (Europe/Moscow)  
**Владелец продукта:** Влад Мяхлов  
**Режим:** статический read-only аудит; предложение на утверждение, не утверждённая спецификация и не релиз.  
**Источники:** четыре GitHub-репозитория, замороженные SHA, сохранённые артефакты и метаданные Actions.

### Комплект документов

- `MoleculeLab_requirements_trace.csv` — нормативный реестр из **128 требований**, их приоритетов, этапов, зависимостей, целевых движков, статуса существующего кода, критериев приёмки и ограничений. Машиночитаемый UTF-8 BOM CSV. Каждая строка имеет устойчивый ID.
- `MoleculeLab_evidence_ledger.csv` — 92 записи: 86 прочитанных файлов, 4 инвентаризации дерева, 2 записи CI. Для файлов приведены полный SHA коммита, Git blob SHA, SHA-256 содержимого и ссылка на замороженную версию.
- `MoleculeLab_historical_hash_check.csv` — 31 сопоставление известных исторических SHA-256 с кодом HEAD. Это не повторный запуск научных тестов.

CSV — не список готовых функций: это технический backlog с traceability. Данный документ определяет продуктовую, архитектурную и научную интерпретацию реестра. Если формулировки расходятся, уточнить SRD и строку реестра в одном изменении до реализации.

---

## 1. Решение по объединению

**Не сливать четыре Git-истории и четыре прикладные архитектуры.** Сделать MoleculeLab основным самостоятельным продуктом. Использовать comp-chem как переиспользуемую Rust-библиотеку и источник контрактов; извлечь адаптеры PySCF и удачные визуальные компоненты из q2sc; EnzymeKinetics подключать как исследовательское расширение через стабильный Python-адаптер.

Это соответствует уже принятым ML-018–ML-021 в [M03](https://github.com/myahlovvlad/MoleculeLab/blob/393e2aa4475ab04ac303d6ea112b9102a9da2e66/docs/DECISION_REGISTER.md): локальность, доверенные вычислительные узлы, отдельный monorepo, образовательный вертикальный Alpha slice. Не переоткрывать эти решения без основания.

### Миссия

MoleculeLab — локальная научная IDE для **построения → проверки → расчёта → анализа → визуализации → воспроизводимого отчёта** о молекулярных системах. Она предоставляет:
1. Редактор молекул и структур; библиотеку проектов и данных.
2. Унифицированный запуск валидированных расчётных движков с прозрачными моделями и ограничениями.
3. Workflow Studio: конструктор воспроизводимого исследования с типизированными узлами.
4. Visualization Studio: научные представления молекул, полей, траекторий, спектров, результатов.
5. Animation Studio: анимации реальных данных и отдельно маркированные концептуальные иллюстрации.
6. REST API, CLI и стандартный MCP для исследовательской автоматизации и AI-агентов.
7. Два режима работы на одном ядре — обучение и исследование.

**Не цель:** писать полный аналог Gaussian, ORCA, GROMACS, RDKit, Blender и лабораторной LIMS своими силами. Расширяемость через движки не равна научной готовности метода.

### Пользователи и задачи

| Персона | Основная работа | Требование к продукту |
|---|---|---|
| Студент | Исследование свойств молекул; освоение физхимии/QM | Понятные параметры, объяснимые ограничения, реальные данные, сценарии переноса |
| Преподаватель | Практикумы, проверяемые задания, анимация | Воспроизводимые шаблоны, отчёты, демонстрационные режимы |
| Химик / фармацевтический исследователь | Конформеры, дескрипторы, QM, спектры, сравнение соединений | Стабильные уровни теории и provenance |
| Хемоинформатик | Batch, screening, QSAR/ADMET, datasets | API, CLI, OOD, валидированная статистика |
| Биофизик / биотехнолог | Белки, docking, MD, электростатика и ферменты | Контролируемые модели, replicas, экспериментальные ограничения |
| Разработчик | Интеграция собственного узла и агента | Документированный контракт, capability discovery, bounded security |

Первичная аудитория и порядок приоритетов — предложение, а не измеренный спрос. Учитывая существующий курс по вычислительной химии и ноутбук с 8 ГБ RAM, первый полезный продукт — образовательный и small-molecule исследовательский контур, без требования мощной GPU.

---

## 2. Методология и границы аудита

### 2.1 Зафиксированные версии

| Репозиторий | Ветка | SHA (полный) | Commit UTC | Blob-файлы | Прочитано |
|---|---|---|---|---:|---:|
| [MoleculeLab](https://github.com/myahlovvlad/MoleculeLab/tree/393e2aa4475ab04ac303d6ea112b9102a9da2e66) | main | `393e2aa4475ab04ac303d6ea112b9102a9da2e66` | 2026-11-19 10:07:03 | 15 | 8 |
| [comp-chem](https://github.com/myahlovvlad/comp-chem/tree/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029) | main | `a3ce63b49751cb7c2d599dd9ff6f6370b83c1029` | 2026-11-09 13:46:32 | 578 | 33 |
| [EnzymeKinetics-Prediction](https://github.com/myahlovvlad/EnzymeKinetics-Prediction/tree/181c45ec0682adcdcd7b50da745267337cf1784a) | main | `181c45ec0682adcdcd7b50da745267337cf1784a` | 2026-11-04 07:56:49 | 309 | 23 |
| [q2sc-platform](https://github.com/myahlovvlad/q2sc-platform/tree/58199406fdc554ccbcb372d457cf833706843b94) | master | `58199406fdc554ccbcb372d457cf833706843b94` | 2026-07-13 13:10:47 | 118 | 22 |

Метод: получить ветки и HEAD, рекурсивные деревья без truncation, целевые исходники и тесты, CI/release metadata, исторические receipts. Всего 1 020 blob-файлов в инвентаризациях и 86 прочитанных UTF-8 файлов с проверенным Git blob SHA (86/86). Сопоставление 31 SHA-256 из трёх отчетов; остальные файлы этих отчётов не перепроверялись. Аудит default branches, не всех коммитов и не всех незамёрженных веток. Дополнительные ветки EnzymeKinetics включают benchmark/h1, fix/ci-baseline, refactor/physics-canonicalization; недоступные или исторические рабочие копии не включены. Не сделано clone/build/pytest/cargo test/новых benchmarkов, не создавались ветки/PR/issues/коммиты. Не исследованы приватные рабочие станции и невключенные в Git модельные веса/датасеты. Отсутствие компонента обозначает, что в проверенном дереве/источниках он не обнаружен, а не доказательство невозможности его существования где-либо.

### 2.2 Классификация

**Статусы требований:**
- **I** — существенная реализация требуемой операции есть в исходниках в определённом домене; интеграция и приемка нового IDE всё равно нужны.
- **P** — частичная, ограниченная, прототипная реализация или переиспользуемый компонент; недостающие части указаны.
- **D** — только документация/дизайн.
- **N** — реализация в проверенном срезе не установлена; потребуется разработка или внешний provider.

**Доказательность:** дерево/документация < исходный код < определения тестов < исторический результат с параметрами < результат с полной привязкой к текущему срезу и окружению < независимый научный benchmark на заранее установленном протоколе. Успех CI подтверждает шаги конкретного запуска, не универсальную химическую достоверность. Для текущего IDE ни одно требование не объявляется ACCEPTED до прохождения собственного интеграционного gate.

**Приоритет:** P0 — обязательный фундамент/Alpha; P1 — основной research scope; P2 — специализированные возможности после подтверждения спроса. S0–S4 — зависимостные этапы, не обещание календарных сроков. Все критерии в CSV предложены для согласования; численные tolerances применяются лишь к явно определённому fixture и уровню теории.

### 2.3 CI, releases, provenance

- GitHub Actions list: MoleculeLab и comp-chem — 0 видимых runs, no release. Это нельзя трактовать как отсутствие локальной проверки. q2sc — 1 видимый запуск dependency graph update ([QR](https://github.com/myahlovvlad/q2sc-platform/actions/runs/27245034630)), другой SHA; научную приемку не подтверждает.
- EnzymeKinetics — 9 видимых runs. [ER](https://github.com/myahlovvlad/EnzymeKinetics-Prediction/actions/runs/41795963880) на точном HEAD `181c45ec…`: core и physics успешны, отдельно подтверждены шаги locked sync, Ruff, pytest, build. Количество реально прошедших тестов из этих CI jobs не выводилось; 46 — из отдельного исторического отчёта E04, не из CI.
- Для всех четырёх API releases возвратил пустой список. Это не исключает теги и локальные бинарники.
- C24: 18 заявленных SHA-256 реализации descriptor receipt; из 3 прочитанных совпали C07 typed.rs и C16 compute.py, отличается C17 providers.py; 15 не сопоставлены. C25: 97 native source hashes; из 14 сопоставленных 13 совпали, C04 types.rs отличается; 83 не сопоставлены. E04: 51 source hash; 14 прочитанных совпали, 37 не проверены. В совокупности 29 матчей и 2 несовпадения из 31, без права считать всю реализацию подтвержденной.
- run_v4 manifest явно содержит `git_dirty: true`, исторический commit `c4314486...`, binary SHA-256 `209823a9...` и source archive hash. Нельзя автоматически атрибутировать результаты чистому нынешнему HEAD.

---

## 3. Репозиторный аудит и стратегия извлечения

### 3.1 MoleculeLab — система требований, не исполняемое приложение

[README M01](https://github.com/myahlovvlad/MoleculeLab/blob/393e2aa4475ab04ac303d6ea112b9102a9da2e66/README.md), [архитектура M02](https://github.com/myahlovvlad/MoleculeLab/blob/393e2aa4475ab04ac303d6ea112b9102a9da2e66/docs/ARCHITECTURE_BASELINE.md#L5-L45), [release plan M05](https://github.com/myahlovvlad/MoleculeLab/blob/393e2aa4475ab04ac303d6ea112b9102a9da2e66/docs/ALPHA_01_RELEASE_PLAN.md).

В дереве 15 файлов — README и документация; нет Cargo workspace, Tauri shell, реальной базы, computation runner или MCP сервера. Зато существующий baseline уже определяет Tauri 2/React TS, RWIR, immutable artifacts, authorization, local-first, независимую проверку scientific claims, будущий trusted compute. M05 предусматривает реальный образовательный эксперимент на 12–20 молекулах, независимую верификацию, демонстрацию переноса решения и installer. Предложенный ранее 48-часовой бюджет условен; не распространять его на весь SRD.

**Решение:** сохранить спецификации и решения, сделать первую реализацию в этом репозитории только после согласования. Не переписывать проектную документацию с нуля; расширить/связать с Master SRD.

### 3.2 comp-chem — основной источник нативной вычислительной функции

[Cargo workspace C01](https://github.com/myahlovvlad/comp-chem/blob/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029/Cargo.toml), [MolGraph C03](https://github.com/myahlovvlad/comp-chem/blob/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029/crates/core-chem/src/mol.rs), [контракты C14](https://github.com/myahlovvlad/comp-chem/blob/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029/crates/chem-workflow/src/contracts.rs).

| Crate / компонент | Что найдено | Действие |
|---|---|---|
| core-chem | Граф, атомы/связи, координаты, SMILES и стереохимические тесты | Переиспользовать как chemistry engine; поверх — стабильные AtomId, revisions и editor ops |
| chem-io | SDF conversion, модули PDB/PDBQT/CUBE | Переиспользовать после format-specific round-trip; RDKit для дополнительных форматов |
| chem-descriptors | Типизированный реестр 44 native entries; RDKit расширение через Python | Первая вертикаль; отдельно проверить HBD/HBA через RDKit (не входят в эти 44); значения с методами |
| chem-conformers / force-field | Distance geometry, стереохимия, UFF ограниченной области | Пригодно для быстрых задач; benchmark и RDKit ETKDG/MMFF как явные альтернативы |
| chem-scoring / docking | Поиск, оценка, benchmark | Native experimental; не позиционировать как production docking |
| quantum-chem | Ограниченные RHF, optional Hartree UHF/PBE/CPCM, электронные поля, CIS | Сохранить учебные/контролируемые задачи; для широты — PySCF/xTB |
| chem-viz | Scene, FieldLayer, FieldVector, HTML output | Основа SceneSpec, 3D presentation отдельно |
| chem-workflow | TaskSpec/result contracts, CLI | Перенести типы/адаптеры, не дублировать управляющий сервис |
| comp_chem/ | Optional providers, local batch queue, visualization, QSAR/ADMET, photophysics | API-адаптеры. Нативный перенос только после профилирования и эквивалентности |

**Научные границы:** [C11](https://github.com/myahlovvlad/comp-chem/blob/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029/crates/quantum-chem/src/single_point.rs#L93-L210) native RHF vacuum; optional Hartree RHF/UHF/closed-shell RKS PBE, ограниченный до 64 AO и набор basis sto-3g, 6-31g*, def2-svp; CPCM начальный adapter до 8 атомов с cavity radii H–Ar. [C12](https://github.com/myahlovvlad/comp-chem/blob/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029/crates/quantum-chem/src/electronic.rs#L248-L302) CIS/TDA-HF только closed-shell RHF, без solvent response, лимит 24 AO и 256 singles; DFT orbital gaps не optical excitation. [C07](https://github.com/myahlovvlad/comp-chem/blob/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029/crates/chem-descriptors/src/typed.rs#L347-L415) и [C17](https://github.com/myahlovvlad/comp-chem/blob/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029/comp_chem/providers.py#L15-L67) разделяют native и runtime каталог RDKit. Количество provider entries не означает количество независимо валидированных методов; 3D вычисления требуют настоящих поданных координат.

**Docking — не продуктовая готовность:** два исторических run_v4 summary [C26](https://github.com/myahlovvlad/comp-chem/blob/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029/benchmarks/results/run_v4/posebusters/summary.json), [C27](https://github.com/myahlovvlad/comp-chem/blob/a3ce63b49751cb7c2d599dd9ff6f6370b83c1029/benchmarks/results/run_v4/casf2016/summary.json) включают все попытки, в т.ч. skip/failed/timeouts.

| Benchmark | Всего | OK | Skip | Fail | Timeout | RMSD≤2Å top1 (published threshold) | Valid top1 ≤2Å |
|---|---:|---:|---:|---:|---:|---:|---:|
| PoseBusters | 308 | 232 | 34 | 39 | 3 | 14.61% | 13.96% |
| CASF2016 | 285 | 214 | 16 | 54 | 1 | 20.70% | 20.35% |

Requested threshold 2.5 Å даёт более высокие значения; нельзя их сопоставлять напрямую с published 2 Å. PoseBusters top1 pass all 64.29%, among completed 85.34%; CASF 66.32% и 88.32%. Эти разные знаменатели необходимо сохранять. Сначала внешний Vina, затем оценить native docking на зафиксированном общем наборе и baseline. Captured dirty manifest и расхождение исходника не позволяют назвать текущий HEAD научно подтвержденным по run_v4.

**QSAR:** C20/C21/C22 — scaffold splits, baseline, confidence/calibration, исторические исследования Caco2, AqSolDB, LogD, hERG. Реализации извлечь, но не выдавать pooled результаты за применимость ко всем химическим областям.

### 3.3 q2sc-platform — источник GUI и PySCF, не целевая платформа

[Q02](https://github.com/myahlovvlad/q2sc-platform/blob/58199406fdc554ccbcb372d457cf833706843b94/frontend/package.json) React/Electron + 3Dmol, [Q03](https://github.com/myahlovvlad/q2sc-platform/blob/58199406fdc554ccbcb372d457cf833706843b94/frontend/src/App.tsx) интерфейс, Q04 molecule viewer, Q05 Jablonski, Q06 ScientificSpectrumPlot, Q07 API client. FastAPI Q08/Q09, Celery/worker-dft Q17, Q15 reports. Существуют Q12/Q13 signal preprocessing и PLS/diagnostics; Q14 demo data. Не считать учебную synthetic matrix валидированным предсказателем.

**Можно извлечь:**
- Viewer, спектральный рендерер, Jablonski и результаты расчётов в Tauri frontend (после проверки licensing и отделения state/API).
- Python function adapter HF/DFT (PySCF), geomeTRIC, harmonic vibration, TDDFT/TDHF, cubes, конфигурация вычислительных потоков, обработка спектров. Не переносить весь сервер, Redis/Celery и Electron в Alpha.
- Тестовые fixtures отдельно от демонстрационных и mock tests.

**Блокирующие дефекты/ограничения перед переиспользованием:**
1. [Q08 L141–145](https://github.com/myahlovvlad/q2sc-platform/blob/58199406fdc554ccbcb372d457cf833706843b94/backend/app/main.py#L141-L145) upload лишь возвращает bytes/placeholder. Реальный JCAMP-DX/CSV parser необходим.
2. [Q08 L286–322](https://github.com/myahlovvlad/q2sc-platform/blob/58199406fdc554ccbcb372d457cf833706843b94/backend/app/main.py#L286-L322) две custom HTTP routes, три инструмента. Не доказана стандартная MCP transport/lifecycle/JSON-RPC совместимость. Сохранить semantics как источник требований, новый стандартный server adapter.
3. [Q17 L644–667](https://github.com/myahlovvlad/q2sc-platform/blob/58199406fdc554ccbcb372d457cf833706843b94/worker_dft/tasks_dft.py#L644-L667) embedding применяется до SCF, после geometry optimization создаётся новый mean_field без видимого повторного embedding. Это **кандидат дефекта**, требующий focused regression с известными charges, а не подтвержденный результат запуска.
4. [Q17 L670–678, 705–707](https://github.com/myahlovvlad/q2sc-platform/blob/58199406fdc554ccbcb372d457cf833706843b94/worker_dft/tasks_dft.py#L670-L707) в массиве нескольких spin channels выбирается первая; часть MO outputs не полная для unrestricted. Исправить представление alpha/beta до заявлений о full open shell.
5. [Q17 L318–345](https://github.com/myahlovvlad/q2sc-platform/blob/58199406fdc554ccbcb372d457cf833706843b94/worker_dft/tasks_dft.py#L318-L345) periodic geometry supercell preview — не периодическая электронная структура/энергии/bands.
6. `qcxms` profile — RDKit fragmentation screen, не реальный QCxMS. `qmmm` point-charge embedding — не валидация комплексного QM/MM метода.
7. Q18/Q19 тестовые определения, включая mocks. Виден только dependency graph CI run, не химический regression evidence текущего SHA.

**Решение:** заморозить q2sc как исходный R&D продукт; выделить независимые функции adapter, не поддерживать параллельную продуктовую frontend/API после успешной интеграции. Ничего не архивировать/удалять без утверждения.

### 3.4 EnzymeKinetics-Prediction — специализированное R&D расширение

[E02 Python distribution](https://github.com/myahlovvlad/EnzymeKinetics-Prediction/blob/181c45ec0682adcdcd7b50da745267337cf1784a/pyproject.toml), E09 physics pipeline, E10 reaction, E11 OpenMM dynamics, E12 electrostatics, E13 xTB, E14 sites, E15 trajectory, E16–E18 ensembles/journal/statistics, E19 learning. Не переписывать ML, xTB, OpenMM или APBS на Rust.

[E04](https://github.com/myahlovvlad/EnzymeKinetics-Prediction/blob/181c45ec0682adcdcd7b50da745267337cf1784a/docs/VALIDATION.json): исторический отчёт v0.3.0, 46 pytest passed, 27+27 APBS conditions и локальные grid checks, 3 apo траектории по 46 690 атомов, 10 ps burn-in + 10 ps production каждую, приблизительно 4.7–6.7 effective RMSD samples. Недостаточно для заявления о production convergence. OpenCL не нашёл совместимую платформу; GPU не доказана. E11 native OpenMM uses LangevinMiddleIntegrator, а не готовый общий каталог NVE/NVT/NPT.

[E07](https://github.com/myahlovvlad/EnzymeKinetics-Prediction/blob/181c45ec0682adcdcd7b50da745267337cf1784a/docs/experiments/active-site-v3/H5-mechanism-status.json) — pose rejected, `computed_full_TS: false`, `full_TS_validated: false`, `barrier_or_kcat_inferred: false`. E04: 78-атомная capped cluster модель и projected 2D saddle, full gradient 5.13 eV/Å. Это reconnaissance, не full TS, не доказательство барьера/каталитической скорости. E20 анимация концептуальных стадий — иллюстрация механизма, не воспроизведение MD/IRC.

[E05](https://github.com/myahlovvlad/EnzymeKinetics-Prediction/blob/181c45ec0682adcdcd7b50da745267337cf1784a/docs/benchmarks/v2/README.md#L3-L22):
- kcat MLP test MAE (log scale в benchmark): 0.9609→0.9883, ухудшение; v2 R² 0.3481.
- Km MLP MAE 0.6853→0.6797, небольшое улучшение; v2 R² 0.5119.
- EC OOD kcat R² 0.0731; group overlap и saved test previously consulted ограничивают выводы. Один seed и малое покрытие физических features. Модели/полные первичные данные не подтверждены как присутствующие в Git.
- Для IDE вывод: показывать статус модели, training data version, OOD warning; подключение research plugin с честными errors. Не выводить general enzymatic activity из одного docking score/DFT barrier.

---

## 4. Матрица покрытия (статическая, не % готовности)

| Домен | Всего | I | P | D | N | Главный донор | Целевой компонент |
|---|---:|---:|---:|---:|---:|---:|---|---|
| Архитектура ARC | 6 | 0 | 3 | 3 | 0 | MoleculeLab, comp-chem | Rust service, contracts |
| Данные DAT | 8 | 0 | 5 | 1 | 2 | MoleculeLab, Enzyme | SQLite/artifacts |
| Editor EDT | 12 | 1 | 9 | 0 | 2 | comp-chem, q2sc | Native graph + RDKit |
| Cheminformatics DES | 9 | 1 | 7 | 0 | 1 | comp-chem | Native + Python providers |
| Quantum QM | 15 | 0 | 12 | 0 | 3 | comp-chem, q2sc | PySCF/xTB first |
| Thermochemistry THM | 6 | 0 | 4 | 0 | 2 | comp-chem, Enzyme | validated thermochemistry / ODE |
| Spectroscopy SPC | 9 | 1 | 7 | 0 | 1 | q2sc, comp-chem | PySCF, signal tools |
| Structural bio BIO | 4 | 0 | 4 | 0 | 0 | Enzyme, comp-chem | Vina, PROPKA, APBS |
| MD | 6 | 1 | 3 | 0 | 2 | Enzyme | OpenMM |
| Enzyme ENZ | 3 | 0 | 3 | 0 | 0 | Enzyme | Research plugin |
| Visualization VIZ | 9 | 0 | 8 | 0 | 1 | q2sc, comp-chem | SceneSpec + WebGL |
| Animation ANI | 7 | 0 | 5 | 0 | 2 | Enzyme conceptual, q2sc | Timeline + renderer |
| Workflow WF | 10 | 0 | 6 | 3 | 1 | MoleculeLab, comp-chem | RWIR + scheduler |
| GUI | 6 | 0 | 3 | 1 | 2 | q2sc, MoleculeLab | Tauri + React |
| API | 4 | 0 | 4 | 0 | 0 | q2sc, comp-chem | Same Rust service |
| MCP | 5 | 0 | 2 | 1 | 2 | q2sc partial, design | standard SDK adapter |
| Quality/NFR | 9 | 0 | 4 | 3 | 2 | all | gates/CI |
| **Всего** | **128** | **4** | **89** | **12** | **23** |  |  |

I+P = 93/128 требований с некоторой релевантной реализацией (консервативная статическая маркировка). **Это 72.66% потенциально переиспользуемых требований, а не 72.66% работоспособности и тем более не scientific coverage.** Статусы различаются по сложности и степени готовности: P может быть всего лишь low-level функция.

Основные зоны отсутствия: реальный desktop IDE, общий устойчивый editor model, backend application service, versioned typed workflow execution, полный standard MCP, Timeline/renderer, release pipeline, научная сертификация движков, provenance across all providers.

---

## 5. Целевая архитектура (C4-представления)

### 5.1 Контекст

```mermaid
flowchart LR
  U[Химик / студент / преподаватель] --> IDE[MoleculeLab Desktop]
  AI[AI client / MCP host] --> MCP[MCP adapter]
  SC[Scripts / tools] --> API[CLI / REST adapter]
  MCP --> IDECORE[Common Rust application service]
  API --> IDECORE
  IDE --> IDECORE
  IDECORE --> LOCAL[Local scientific engines]
  IDECORE --> STORE[Local project and artifact store]
  IDECORE -. optional explicit authorization .-> REM[Trusted remote compute]
```

IDE не AI-центричный: запрос пользователя, вычисления и сохранённые доказательства работают offline без LLM. AI может предложить workflow, не выполнять произвольный shell. Никакая отправка молекул/белков внешнему AI по умолчанию.

### 5.2 Containers / компоненты

```mermaid
flowchart TB
  GUI[Tauri 2 desktop / React TypeScript] --> CMD[Tauri typed commands]
  CLI[CLI] --> APP
  HTTP[Optional localhost REST / axum] --> APP
  MCP[Optional local MCP server] --> APP
  CMD --> APP[Rust application: policy + use cases]
  APP --> DOM[Domain: graph, units, IDs, revisions]
  APP --> WF[RWIR validation and scheduler]
  WF --> ST[SQLite metadata + immutable artifact bytes]
  WF --> AD[Provider registry / adapters]
  AD --> N[Native comp-chem crates]
  AD --> P[Python workers RDKit / PySCF / OpenMM / Enzyme]
  AD --> B[Allowlisted executable xTB / Vina / APBS]
  ST --> VS[SceneSpec / Timeline / result tables]
  VS --> GUI
```

Однопользовательский процесс desktop с Rust core; worker subprocess для тяжёлых и Python computations. CLI может использовать ту же библиотеку в другом процессе с lock на проект; local REST и MCP включаются по запросу. Не внедрять Kafka, Redis, Kubernetes, собственный distributed scheduler, multi-tenant SaaS, signed plugin marketplace, microservices, отдельную базу для каждого модуля. SQLite достаточно на первом этапе; content-addressed immutable bytes вне DB для больших grids/trajectories.

### 5.3 Минимальная структура исходников

```text
MoleculeLab/
  Cargo.toml
  apps/desktop/                 # Tauri and React; src-tauri thin commands
  crates/
    ml-core/                    # initial domain + app + project/policy
    ml-workflow/                # typed plans, scheduler, artifacts interfaces
    ml-adapters/                # native comp-chem, Python/CLI bridges
  workers/
    chemistry/                  # pinned PySCF/RDKit worker, minimal JSON protocol
    enzyme/                     # only in S3
  fixtures/                     # curated immutable known-answer + negative datasets
  protocols/                    # versioned templates, case-001
  docs/                         # SRD, ADR, evidence/release gates
```

Не создавать пустые crates. Исходный M02 разделяет ml-domain, ml-chem, ml-verification, ml-storage, ml-providers. Предложение: сохранить эти логические границы, но сначала реализовать как внутренние модули, вынести crates при реальной потребности. Приоритет — сквозной работающий slice, не структура ради структуры.

### 5.4 Каноническая предметная модель

| Тип | Обязательные данные | Инварианты |
|---|---|---|
| MoleculeRevision | uuid, parent, atoms (stable ids, isotope, element, charge), bonds/order/stereo, source | История неизменна; индекс массива не публичный ID |
| Conformer | atom mapping, positions, unit, energy optional, method | Координаты конечны; у энергии явный метод и unit; геометрия не равна графу |
| MolecularSystem | molecule/assembly mapping, net charge, spin multiplicity, environment, cell/PBC optional | Электронная чётность, поддержанный spin; system может быть не одной молекулой |
| Quantity | value, unit, dimension, uncertainty optional | Никаких silent unit conversion; NaN/Inf invalid |
| TaskSpec | schema version, operation, input ArtifactRef, parameters, pinned provider, budget, seed, policy | Декларативен; не shell string; provider capability соответствует задаче |
| ResearchPlan/RWIR | question, hypothesis, typed DAG, datasets, objectives and constraints | Исследовательский план не permission |
| ExecutionPlan | resolved provider/version, compute key, authorization, resources | Approval привязан к hash неизменного плана |
| TaskResult | state, scientific_validity, quantities, diagnostics, artifact refs, provenance | Process success не равно scientific acceptance |
| Artifact | hash, media type, schema, unit, path relative, parent refs, producer | immutable content-addressed; verify before reuse |
| SceneSpec | structures/results references, selection, representations, camera, color scales | Не дублировать молекулу/field в визуальном формате как источник истины |
| Timeline | scene refs, event/keyframe tracks, time mapping, FPS, data/conceptual flag | Animation не изменяет scientific artifacts |

Единицы на границах: canonical geometry Å для editor, engines могут использовать bohr/nm с явным преобразованием; энергии Eh/ kJ mol⁻¹ / eV, температура K, давление Pa или осознанная стандартная единица, времена fs/ps/s; спектр может быть nm, cm⁻¹, eV. Frequency wavenumber не angular frequency. Внутри численных алгоритмов сохранять физически удобные native units, conversion tested. Форматы: сохранить raw import без изменения и отдельный normalized representation.

### 5.5 Ограниченный provider protocol

Минимум:
```rust
// Architectural pseudocode; not compiled source.
trait ScientificProvider {
    fn capabilities(&self) -> CapabilityManifest;
    fn probe(&self) -> ProviderHealth;
    fn validate(&self, req: &TaskSpec) -> ValidationReport;
    fn estimate(&self, req: &TaskSpec) -> ResourceEstimate;
    fn execute(&self, req: &TaskSpec, ctx: &RunContext) -> TaskResult;
    fn cancel(&self, id: RunId) -> CancelResult;
}
```

В реальной реализации долгий execute выполняется worker с cancellation token и event stream/polling, не блокирует GUI. JSON protocol stdin/stdout или request/result files, больших data — artifact refs. Stdout JSON, stderr logs. Workdir dedicated, argv array, no shell. Timeout/child process group, resource constraints, no unspecified network. Engine catalog version, binaries hash, OS/architecture, feature availability, tests; unavailable возвращает reason и не подменяет метод.

**Ключ вычисления:** hash canonical task + input hashes + provider/version + relevant runtime settings/seeds + schema. Job ID отдельный для каждого разрешенного запуска. Кеш только с эквивалентными inputs и совместимой scientific evidence; недетерминированный run не выдавать за идентичный без основания. Fresh approval на использование данных и scope независимо от cache hit.

---

## 6. Внешние вычислительные движки и build/buy decisions

Провайдеры выбираются **по операции**, не по количеству функций в документации. Движок считается поддержанным только после adapter probe, scientific reference test и лицензирования нужной версии/дистрибуции. Versions определить на S0, не автоматически latest.

| Приоритет / стадия | Движок | Операции | Интеграция | Не обещать |
|---|---|---|---|---|
| P0 S1 | comp-chem native | graph, validation, descriptor registry, UFF, bounded RHF, scene | Cargo pinned rev; thin normalization | Полная химия всех элементов |
| P0 S1 | RDKit | SMILES/SDF, HBD/HBA, descriptors, ETKDG, stereo, later SMARTS/fingerprints | Python sidecar; existing C17 | pKa/PK or reactions beyond supported definitions |
| P1 S2 | PySCF + geomeTRIC | molecular HF/DFT, optimization, gradients/hessian, TDHF/TDDFT | Extract Q17, regression fixes; optional native Hartree | Exact spectra/energies; all spin/solvent states |
| P1 S2 | xTB (optional CREST) | fast GFN calculations, geometry, PES/conformer search; spin-aware scope | CLI adapter with pinned versions | Universal precision or thermochemical quality |
| P1 S3 | OpenMM | FF-based MD, minimization, ensemble | Existing E11 into validated adapter | Convergence from short pilot |
| P1 S3 | PDBFixer / structure libraries | Repair, topology, assembly handling | Python | Correct protonation/biological assembly by default |
| P1 S3 | AutoDock Vina | Docking/poses/screening | CLI/Python optional, calibrated | Binding free energy or biological effect |
| P1 S3 | PROPKA/APBS | empirical pKa; continuum electrostatic grids | E12, CLI adapters | Exact site protonation or full physical environment |
| P1 S3 | scikit-learn, SciPy, numpy | QSAR/QSPR, ML metrics, ODE, spectral analysis, uncertainty | Existing Python implementations | Validity outside external holdout |
| P1 S3 | MDTraj/MDAnalysis | Optional general trajectory formats/observables | Python after adapter gate | All topology and PBC cases |
| P2 S4 | CP2K **or** Quantum ESPRESSO | periodic DFT / selected real QM/MM via chosen engine | user-installed, no automatic bundling; choose per demand | periodic preview equivalence |
| P2 S4 | PySCF post-HF or Psi4 | MP2/CCSD(T), optional specialized methods | one provider per operation | guaranteed active-space choice |
| P2 S4 | ASE / PLUMED / GROMACS | constrained paths, enhanced sampling, FEP/PMF | selected adapters only; avoid overlapping stack until demand | FEP validated without convergence |
| P2 S4 | specialized optional engines | EPR/NMR/Raman/QCxMS; custom needs | capability-specific licensed import/adapter | blanket support from profile name |
| P1 S3 | FFmpeg optional | MP4/WebM exports from scene frames | local subprocess; codec/license check | scientific simulation from visuals |

Обоснование кандидатов (официальная документация; не свидетельство интеграции): [Tauri 2](https://v2.tauri.app/start/), [RDKit](https://rdkit.org/docs/GettingStartedInPython.html), [PySCF SCF](https://pyscf.org/user/scf.html), [PySCF TD](https://pyscf.org/user/tddft.html), [PySCF periodic SCF](https://pyscf.org/user/pbc/scf.html), [xTB](https://xtb-docs.readthedocs.io/en/latest/), [Vina](https://autodock-vina.readthedocs.io/en/stable/), [MCP specification](https://modelcontextprotocol.io/specification/2026-07-28/basic). Другие кандидаты требуют отдельной проверки официальной документации, версии, лицензии и метода при реализации. ORCA/Gaussian и иные externally installed commercial/academic tools — по запросу и лицензии, без bundling по умолчанию. Не путать external engine доступность с доступной в IDE научной capability.

---

## 7. UX и рабочие студии

### 7.1 Общая GUI

Предлагаемый layout (не копия конкретного proprietary интерфейса):
- слева дерево проекта: Molecules, Structures, Workflows, Runs, Data, Scenes, Animations;
- центр — tabbed workspace (editor, workflow, plot, scene, timeline); 2D и 3D linked selections;
- справа inspector с quantities, method, constraints, provider health, scientific warning;
- снизу optional run monitor, logs; глобальный поиск/команды и быстрый export.
- Переход между Education и Research не создаёт отдельный проект/ядро. Учебный режим использует preset и объясняет uncertainty; Research раскрывает параметры и ограничения.

Tauri 2 + React TS — предпосылка M02, не чистый Rust frontend. Вся научная модель, orchestration и storage — Rust. WebGL 3Dmol — первый reuse route; только при измеренном ограничении перейти на иной renderer (wgpu/egui), не писать собственный renderer сейчас. Если обязательна GUI целиком Rust, это открытое продуктовое решение (ADR-02); стоимость переноса Q2SC UI существенно выше. Целевой первый clean Windows installer, позднее Linux/macOS. На 8GB системе — cpu-small fixtures и lazy/streamed large data.

### 7.2 Molecular Editor

2D и 3D синхронизированы через stable AtomId. Операции добавления, удаления и модификации атомов/связей — транзакции (command/revision), undo/redo. На уровне проверки — формальная валентность и explicit unknown states; допустимые radicals/metals/coordination расширять через capability, не выдумывать bonds из XYZ без пометки. Политики stereochemistry, aromaticity, hydrogens, tautomers, isotopes, fragments, charge/multiplicity. Measure distance, angle, dihedral; conformer enumeration, align/rotate, edit constraints, edit geometry creates new Conformer. PDB chain/residue/ligand mapping и позднее crystal periodic editor. Сохранение raw и normalized data, round-trip и loss report.

### 7.3 Workflow Studio — главный продуктовый дифференциатор

Не визуальный фронтенд для запуска произвольного Python, а научно контролируемый DAG.

**Node manifest:** stable ID/version, input/output port schemas, units, required capabilities, parameter bounds/defaults, estimated resource usage, validation rules, documentation/reference, sample fixture. Пара способностей `quantum.single_point` + `provider.pyscf` определяется ExecutionPlan, а не hidden fallback.

Палитра узлов:
- ingestion/import / standardize / validate / conformer / optimize;
- descriptors / batch / filter / Pareto / similarity / QSAR;
- quantum / frequency / excitation / charge / cube / solvent;
- protein prep / pocket / docking / MD / trajectory analysis / kinetics;
- stats / plot / scene / animation / report / export.

Типы портов: MoleculeSet, MoleculeRevision, System, ConformerSet, ScalarQuantity, PropertyTable, Spectrum, Trajectory, GridField, ReactionPath, ModelArtifact, Scene, Report. Проверка совместимости типов не заменяет scientific preconditions: charged/spin state, geometry presence, method availability, units, model domain.

Execution lifecycle в M02: DRAFT → VALIDATED → AUTHORIZED → QUEUED → RUNNING → COMPLETED / FAILED / CANCELLED. COMPLETED — process finished. Scientific review отдельным полем: UNASSESSED, VALID_FOR_DECLARED_SCOPE, WARNING, INVALID, UNSUPPORTED, ILLUSTRATIVE. Не объявлять результат valid автоматически по exit code 0. Продолжать только узлы, чьи предшественники удовлетворяют required validity. Retry bounded and explicit; resume не повторяет unchanged dependencies; cancellation sets partial artifacts incomplete. Batch map/sweep с bounded finite expansion; не добавлять loops и scripting engine до реальной необходимости.

**Пример Case 001:** import 12–20 curated compounds → validate → MW/HBD/HBA и допустимые verified descriptors → filter по явным constraints → compare/Pareto только при конкурирующих целях → review (не медицинская эффективность) → отчёт, export bundle → независимое transfer task. Это сохраняет ранее принятый Alpha scope.

### 7.4 Visualization Studio — данные, а не декоративная 3D сцена

| Тип | Источник | Проверка |
|---|---|---|
| Ball-stick, CPK, cartoon | MoleculeRevision/assembly | Связь selection ↔ atom/residue; геометрия и масштабы |
| Density, MO ± phase, ESP, vectors | GridField/CUBE | Affine origin/axis, grid units, spin; phase sign global arbitrary; единая цветовая шкала |
| Conformer comparison | ConformerSet | Общий atom map, RMSD/symmetry policy |
| IR/UV–Vis/Raman/NMR | Spectrum | units, axis transform, intensity definition, original stick and processed trace |
| Energy, residual, SCF/geometry curves | Run artifacts | convergence threshold and failed points |
| Trajectory and metrics | Trajectory + per-frame table | frame/time synchronization, PBC policy |
| PES, reaction path | Grid/scans/validated path | masked nonconvergent points, explicit interpolation, computed vs proposed path |
| ML/chemical space | dataset, trained model, metrics | split/provenance/OOD, embedding not metric |
| Publication export | SceneSpec, scale/legend/source | recreate figure from saved scene; raster vs vector distinction |

В MVP renderer 3Dmol и charts; SceneSpec не зависит от 3Dmol. Field data/trajectory хранить как artifacts и загружать chunks; не сериализовать гигабайтный trajectory в frontend JSON. Где требуется 3D scalar-field integration, проверять grid extent/resolution и сохранять tolerance; не скрывать ошибки smoothing. Экспериментальные спектры — raw artifact + производные преобразования; overlay допускается при compatible units and normalization. Dual plot для wavelength/energy учитывает Jacobian, если интенсивность представляет spectral density.

### 7.5 Animation Studio

**Два принципиально разных режима:**
- **Data-driven:** MD trajectory, mode eigenvector displacement, IRC/path, conformer series, PES parameter scan; кадры происходят из численных артефактов.
- **Conceptual/educational:** гипотетический механизм, Jablonski transition, объяснение потенциала, постановка задачи; explicit ILLUSTRATIVE. Не выдавать интерполяцию координат, «искры» E20 или cartoon transitions за физическое моделирование.

Timeline JSON: SceneRef, camera track, data frame clock, annotation/caption track, style, keyframes, interpolation metadata, illustration flag. Для MD time mapping frame timestamp → display time; для normal modes амплитуда и скорость отображения регулируются, частота из расчёта не изменяется. Для path/IRC ось reaction coordinate не реальное время. Render to PNG sequence, позже FFmpeg MP4/WebM/GIF с codec licensing review. Export includes manifest source run, sequence, fps, render settings, conceptual/real flag.

Не создавать видеоредактор уровня Blender/Premiere. Для образовательного контента — короткие reproducible templates, annotations, caption, optional voiceover. Remotion optional на позднем этапе (пользователь использует его в образовательном контенте); не обязательная зависимость computation core.

---

## 8. REST, CLI, MCP: один application service

### 8.1 Proposed REST v1

| Метод + endpoint | Семантика |
|---|---|
| GET /v1/capabilities | registry, versions, unavailable reasons, scientific scope |
| GET/POST /v1/projects | local project metadata/create |
| POST /v1/molecules/import | parse and create revision, return loss/diagnostics |
| GET /v1/molecules/{id}/revisions/{rev} | immutable revision |
| POST /v1/molecules/{id}/edits | validated edit with expected parent revision |
| POST /v1/workflows/validate | typed RWIR, reports only |
| POST /v1/plans | resolve providers and costs; no execution |
| POST /v1/runs | requires plan hash and scoped authorization; returns accepted run ID |
| GET /v1/runs/{id} | state, warnings, scientific validity, evidence |
| POST /v1/runs/{id}/cancel | cooperative cancellation |
| GET /v1/runs/{id}/events | polling first; SSE optional |
| GET /v1/artifacts/{sha256}/metadata | size, schema, units, producer, restrictions |
| GET /v1/artifacts/{sha256}/content | permission checked bounded retrieval |

OpenAPI + schema-based tests and error envelope (NOT_FOUND, INVALID_INPUT, UNSUPPORTED, NONCONVERGED, BUDGET, CANCELLED, FORBIDDEN, CONFLICT, PROVIDER_ERROR; HTTP mappings). Idempotency keys for run creation; optimistic concurrency for edits; credentials excluded from manifest/logs. Local service disabled by default; explicit loopback + scoped token when enabled. No arbitrary file path API.

CLI `moleculelab capabilities`, `validate plan.json`, `run --approved-plan <id>`, `status <id>`, `export <id>`; JSON stdout, diagnostics stderr, stable exit codes. These are planned contracts; no executable in audited MoleculeLab.

### 8.2 MCP

Do not copy Q2SC's /mcp/tools/list and /mcp/tools/call custom endpoints as MCP protocol. Implement standard JSON-RPC tool invocation using maintained Rust MCP SDK (candidate selection at S0/S2, pin exact version), local stdio first if supported by target client/protocol, HTTP only after security and interoperability gates. MCP version matters: older protocol versions used initialize/initialized handshake, newer [2026-07-28 overview](https://modelcontextprotocol.io/specification/2026-07-28/basic) and official [release explanation](https://blog.modelcontextprotocol.io/posts/2026-07-28/) use a different discovery/lifecycle model, including server/discover. Choose tested revision(s) and client matrix, do not hard-code obsolete assumptions. JSON-RPC, schemas and transport conformance separate from application permissions.

| Tool | Effect | Permission |
|---|---|---|
| capabilities.list | view installed/probed capabilities | read |
| molecule.get / molecule.describe | scope-safe structure/details | read |
| workflow.validate | validate candidate plan | read/proposal |
| workflow.propose | create draft plan, return diff and costs | scoped draft write |
| run.submit | execution of immutable already-authorized plan | explicit scope/approval |
| run.get / run.list | check local computation state | read |
| run.cancel | cancellation of user's job | scoped mutation |
| artifact.describe / artifact.read | metadata / bounded data | project read |
| molecule.apply_edit | validated new revision | explicit scope/approval |

AI-generated plan never grants authority; user confirmation enforced by Rust policy service shared with GUI and API. Human can reject or revise proposal; change invalidates authorization. No tool for arbitrary Python/shell, raw network, credentials, filesystem traversal. No scientific claim from untrusted annotations, paper prompt-injection or model output. Logs caller, tool name/args hash, permitted scope, authorization decision, run link. External access, remote compute, data egress explicit opt-in. Agent proposes interpretation referencing source artifact; output marked interpretation, not numerical result.

---

## 9. Scientific acceptance rules (cross-cutting)

### 9.1 Gate sequence

G0 — source/license/data permission + locked snapshot.  
G1 — unit/schema/quantity validation, unsupported cases.  
G2 — reference fixture at same method, basis, settings and version; exact where meaningful, per-property tolerance.  
G3 — integration of adapter/engine with raw artifacts and validation statuses; scientific and failure path.  
G4 — E2E GUI/CLI/API/MCP as relevant; same canonical request, trace and artifact.  
G5 — independent benchmark and applicability domain for predictive claims; publish denominator, failures, test population, seed, uncertainty.  
G6 — packaged clean-environment installation, resource budget, recovery and documentation, release manifest.

No aim to run all tests for every change: calculate impacted dependency closure, affected fixture and engine/revision environment hashes. Reuse previous receipts only when conditions unchanged and cryptographically attributable. Always rerun newly affected tests and minimum release smoke. “Unchanged source” insufficient if compiler/provider/settings/reference changed. Separate mock-only CI from actual provider jobs. Do not delete previous failing receipts.

### 9.2 Proposed numerical known-answer gates

| Method / fixture | Proposed acceptance | Scientific caution |
|---|---|---|
| Formula and graph | Exact atom accounting, isotope and charge, chirality/symmetry cases | Different aromaticity convention may differ; compare normalized intended graph |
| Bond/angle measure | Synthetic analytical error ≤1e-6 Å/deg | Undefined degenerate angles flagged |
| Descriptors | exact counts, defined tolerance e.g. MW ≤0.01 Da at same isotope/weight convention; each property explicitly specified | LogP definitions/models differ; no universal agreement with experimental value |
| SCF | same-method, same basis/grid/geometry small fixture total E within 1e-6 Eh of pinned reference | numerical equivalence is not chemical accuracy; no comparison across different levels |
| Gradients | small fixture analytic vs finite diff error ≤1e-4 Eh/bohr | step-size/convergence controlled |
| Geometry | declared gradient threshold e.g. 3e-4 Eh/bohr, accepted convergence, structural checks | minimum also Hessian when claimed; not global minimum |
| Frequency / TS | mode count 3N−6 (linear 3N−5), mode classification, full TS converged with one relevant imaginary mode and endpoint connectivity | projected Hessian insufficient; soft modes/rotations treated carefully |
| Electron density | grid-converged electron integral within 1% fixture; correct units, spin and phase conventions | extent/truncation affects integral |
| UV–Vis | matching transition state/character and ΔE≤1e-3 eV for same-engine setup reference; oscillator strength definition | experimental error model-specific; vertical excitation ≠ exact absorption maximum |
| Thermo | exact model formulas, synthetic RRHO ≤0.1 kJ/mol, T/p/standard state explicit | low-frequency/solution corrections, ensemble bias |
| ODE | elemental/mass conservation relative ≤1e-6 for synthetic closed system, positivity within solver tol | network identifiability; open systems require flux accounting |
| Docking | symmetry-aware RMSD top1/top5, ≤2Å published threshold where protocol states; PoseBusters valid all attempts; predeclared comparator & confidence | docking score not experimental ΔG |
| MD | short stable fixture drift proposed ≤0.1% over predeclared NVE protocol; selected ensemble/repeats temperature/density/CI, effective N | physical drift metric protocol dependent; use suitable normalized definition, not total energy near zero |
| QSAR/enzymatic | leakage-safe independent groups, endpoint/unit fixed, baseline, CI, OOD, coverage | significance and improvement not assumed; missing coverage and negative results retained |
| Scientific animation | every data frame mapped to data artifact index and time; caption/scale consistent | interpolated frame labelled, conceptual not measured |
| Reproducible run | input and result hash, full provenance; deterministic runs same result or declared tolerance, stochastic ensemble criterion | GPU floating point differences; bitwise cross-platform not universal |

Tolerance baselines are **proposed fixtures**, not already measured performance or regulatory criteria. Update with exact reference method, input files, dependent versions and acceptance preregistration before testing. Never silently broaden tolerance after observing failure.

### 9.3 Acceptance evidence receipt (proposed schema)

```json
{
  "requirement_id": "QM-01",
  "test_id": "qm.h2o.rhf.reference",
  "source_commit": "<exact git SHA>",
  "dependency_lock_sha256": "<hash>",
  "engine": {"name": "provider", "version": "<pin>", "binary_sha256": "<hash if applicable>"},
  "fixture_artifacts": ["<sha256>"],
  "reference": {"method": "RHF", "basis": "<pin>", "source": "<reference URL/artifact>"},
  "config": {"units": "angstrom", "charge": 0, "multiplicity": 1},
  "expected": {"quantity": "total_energy", "unit": "Eh", "atol": 0.000001},
  "observed_artifacts": ["<sha256>"],
  "status": "NOT_RUN",
  "limitations": ["small closed-shell fixture only"]
}
```
Required status actual vs planned. This sample is not a scientific result. No key called validated without trace to test result.

---

## 10. Что означает задача «95%»

95% of all computational chemistry is undefined and cannot honestly be promised: methods, inputs, cost, accuracy, specialized fields differ. Define **weighted task coverage for declared personas**:
`C = sum(weight_i * accepted_i) / sum(weight_i)`, where accepted_i=1 only if the whole user task passes functional + scientific + provenance + failure path gates on advertised input/hardware and engine profile. If any mandatory capability unavailable, case=0. Partial coverage can be separately reported but not inflate primary metric. Count all considered tasks incl unsupported/failed; avoid selection bias.

Proposed initial task catalogue (weights below intentionally provisional, total 100; validate against interviews/work logs/pilot and freeze before measuring):

| ID | Scenario family | Illustrative weight | Typical mandatory requirements |
|---|---|---:|---|
| SC01 | Draw/edit/validate/import/export molecules & structure | 13 | EDT-01..07, DAT-01 |
| SC02 | Conformers and forcefield optimization | 10 | EDT-04/05, EDT-10, VIZ-01 |
| SC03 | Properties and batch cheminformatics | 12 | DES-01/02/04, WF-05 |
| SC04 | Electronic structure and geometry | 12 | QM-01..07, G1–G5 gates |
| SC05 | Spectra prediction + experiment comparison | 9 | SPC-01..03/06/07, VIZ-03 |
| SC06 | Thermochemistry and reactions | 8 | THM-01..05, QM-10/11 depending task |
| SC07 | Bio preparation/docking/screening | 8 | BIO-01..04 |
| SC08 | MD and analysis | 8 | MD-01..04 |
| SC09 | QSAR/ADMET/research statistics | 6 | DAT-07, DES-05..07 |
| SC10 | Workflow, replay and API/MCP | 6 | WF-01..09, API/MCP relevant |
| SC11 | Publication/educational visual and animation | 6 | VIZ/ANI core, DAT-04 |
| SC12 | Specialized enzyme prediction | 2 | ENZ-01/02 |
| **Total** |  | **100** |  |

Real measurement should break each family into 3–8 representative cases with input sizes/methods/failure cases. Add P2 specialty scenarios for user groups that routinely perform them; don't exclude difficult workflows just to raise score. Use separate per-segment coverage and free-form unmet tasks. Report 95% only if weighted coverage ≥0.95 on independently selected portfolio and all P0 safety/scientific validity gates pass, with denominator published. No measured coverage now. 95% of workflow orchestration may be realistic earlier than 95% supported scientific problems. P0 case 001 is a product validation milestone, not proof of 95%.

---

## 11. Integration roadmap and release gates

32 P0, 77 P1, 19 P2; S0=6, S1=26, S2=46, S3=31, S4=19. Dependencies form acyclic graph (syntactic checks performed), stages do not precede prerequisite stage. Timeboxes below are **illustrative part-time engineering estimates** for one developer with AI assistance, after inspecting environment and licensing; some milestones can be parallelized after prerequisites, not commitments. Existing code stays read-only until approval.

| Stage | Focus | Result / exit gate | Excluded |
|---|---|---|---|
| S0 (1–2 weeks indicative) | freeze sources, licenses and lock manifests; canonical domain contracts; first native/Python adapter spike | signed-off ADRs; one pinned comp-chem call and one provider probe using known fixture; schema tests and evidence receipt | no repo merging, no universal plugin system |
| S1 Alpha (3–6 weeks indicative) | Case001 through import/validate/descriptors, simple editor/viewport, RWIR linear+typed DAG, local runner, provenance/replay, Windows-first GUI | 12–20 real molecules, C24-dependent checks for changed files, HBD/HBA explicit RDKit; known-answer acceptance, invalid scientific input; local export and clean-environment archive/installer smoke test; teacher pilot | no real remote service, no MD, no full animation, no full DFT GUI |
| S2 Alpha+/Research beta (5–10 weeks indicative) | proper editor constraints, QM worker PySCF/xTB, spectra/CUBE, Workflow Studio, REST/MCP, scene timeline, data management | embedding/spin focused regressions; small molecule HF/DFT reference fixtures, UV/IR validation; headless/GUI/MCP e2e; verified local release | no wide periodic/post-HF promise; no cloud platform |
| S3 Advanced research (8–16+ weeks indicative) | MD, docking, APBS, active sites, QSAR/ADMET, kinetics, validated thermochemistry, data-driven animations | independent benchmarks; predeclared MD/docking/QSAR gates; Enzyme research plugin; honest failure coverage; study/pilot actual tasks | no universal full TS claim, no FEP unless separately validated |
| S4 Demand-driven extensions (indeterminate) | only measured unmet P2 cases: periodic, post-HF, QM/MM, enhanced sampling, specialized spectra, HPC, fully featured educational rendering | per-capability LOE and demand, each external engine reference, licensing and resource validation | no completion date until scope frozen |

The original conditional M05 48h plan may remain a **narrow CLI/GUI demonstrator budget** if adapters already work and fixtures are ready. It is not the timeframe for S1 26 requirements or the entire IDE.

### Migration sequence (concrete)

1. Owner approval of S0 ADRs and exact intended license distribution. Create branch in MoleculeLab only after approval. Freeze four SHA and artifacts; never squash other histories.
2. Add integration manifest, minimal Cargo workspace and pinned comp-chem deps (git rev or vendor with source attribution after license audit). Avoid vendoring whole comp-chem or copying benchmark datasets blindly.
3. Implement canonical IDs, TaskSpec, failure/validity and quantity schema, conversion adapters. One known-answer descriptor path first (MW + separate HBD/HBA provider). A CLI execute creates raw outputs and receipt; no GUI until core path credible.
4. Reuse Q2SC 3Dmol viewer isolated from its Electron shell; Tauri commands call Rust; project save, simple 2D edit, render same result. Integrate minimal Workflow Studio typed graph and report; do not ship editor capabilities not passing fixtures.
5. Package clean Windows environment; record exact executable/dependency hashes, reference fixture, setup and failure path. Invite controlled teacher cohort and gather real task list. If incomplete, label PRE-ALPHA, not Alpha.
6. Introduce single PySCF worker: remove API/Celery coupling, use normalized requests/results. Targeted checks for missing embedding after optimization, spin orbitals, status, actual spectra import. Reuse plotting components and Cube/SceneSpec.
7. Implement API/MCP through same service; no algorithm forks. Select exact spec/tool SDK and test target real host. Authorization workflow and path/budget boundaries before exposing mutation.
8. When local workflow and data model stable, add Enzyme adapter, OpenMM/PROPKA/APBS, Vina, benchmark datasets, QSAR. Archive or keep originals as research/upstream only after feature parity and evidence; no deletion now.
9. Apply change-impact verification after every extraction (golden fixtures, receipt), preserve old evidence and report regressions. Profile only relevant real workload before rewriting Python algorithms into Rust.
10. After real portfolio measurement prioritize missing P1/P2. For GPU/HPC first implement capability probe/worker test, not scheduler farm. For post-HF/periodic, one requested provider, one validated reference, no duplicate stack.

### Work breakdown / first pull requests (proposed)

- PR-01: S0 contracts, evidence manifest, license checklist, known-answer fixtures only.
- PR-02: minimal native descriptor and RDKit subprocess; conversion/units and error handling, differential gates.
- PR-03: project storage + content hash + CLI workflow + result manifest.
- PR-04: Tauri GUI core and reusable viewport; import/edit/descriptor case.
- PR-05: typed workflow GUI, report and offline bundle + verification receipt; candidate installer.
- PR-06+: Q2SC PySCF adapter scoped to SCF; optimization/fields/excited states separately. Again only affected tests.
- PR-07+: standard MCP and REST; scientific tasks same as GUI pipeline.
- PR-08+: bio/MD and Enzyme optional modules, animation, scientific benchmark. Split further as needed; no implementation orders fixed without approval.

---

## 12. ADRs requiring owner decision

| ADR | Proposed decision | Alternatives / tradeoff | Status |
|---|---|---|---|
| ADR-01 | Existing MoleculeLab monorepo product, pinned upstream reuse | Merge repos = duplicated servers, lockfiles, ownership confusion | Consistent with ML-020; proposed execution |
| ADR-02 | Tauri 2 + React TS/3Dmol, Rust scientific backend | egui/Iced/wgpu all-Rust GUI reduces JS but rewrites viewer/editor; choose if Rust-only GUI is hard requirement | Owner confirm |
| ADR-03 | Process-separated Python/CLI engines with JSON | PyO3 in-process lower overhead but ABI/crash/packaging risk; rewrite unnecessary | Proposed |
| ADR-04 | SQLite/CAS paths; no network by default | Postgres/object storage/cloud adds ops, defer | Consistent with M02 |
| ADR-05 | One RWIR and app service; use queues/jobs for heavy tasks | Existing multiple servers maintained separately = divergence | Proposed |
| ADR-06 | Vina mainstream docking, native experimental comparison | Native-only lower dependencies but historical quality insufficient | Proposed |
| ADR-07 | PySCF primary molecular QM; native limited RHF/CIS retained | Build DFT/post-HF from scratch unrealistic; external tools licensed selectively | Proposed |
| ADR-08 | Standard MCP pinned protocol and compatible hosts, default read-only | Custom REST-like routes not conformant; remote unauthorized risk | Owner choose clients |
| ADR-09 | Scientific and illustrative animation separated | Single unlabeled timeline risks misleading interpretation | Proposed |
| ADR-10 | Distribution rights, OS order, package profiles | Windows first based on user context; full cross-platform not initially demonstrated | Owner confirm |
| ADR-11 | 95% scoped weighted use cases, not count of algorithms | Scope inflation and false claims otherwise | Owner confirm persona weights |
| ADR-12 | Independent research plugin for Enzyme (Python) | Porting physics/ML costs and numerical risk; plugin retains limitations | Proposed |

**Open decisions:** distribution license / commercial vs educational model; exact target OS/hardware and offline engine installation policy; required MCP host(s) and protocol versions; initial user segments; compute engine user-installed vs bundled; proof corpus and references; approved dataset/model licenses; whether Enzyme is core UI or optional research extension. None of these should block writing the first contract fixtures except licensing/pinning before code transfer; do not build additional subsystems while these decisions unresolved.

## 13. Acceptance of this audit itself

- All 128 rows have priority, stage, dependencies, current code status, evidence IDs, proposed engine/component, requirement, proposed acceptance, current limits.
- All IDs unique; all dependency/evidence IDs exist; acyclic dependency graph, no stage inversions. All source SHA links originate from GitHub read-only retrieval of pinned versions.
- Numerical file provenance 86/86 Git blob hash matched. Historical hash check limited to inspected files, 31 comparisons, explicit mismatches. No new builds or test runs; only inspection of definitions and recorded evidence.
- No repository has been modified. This SRD is an auditable design proposal, not an assertion of 95% coverage, product readiness, valid regulatory software or scientific approval.
- Next decision: approve S0/S1 narrow scope and ADR-02/08/10/11 before any repository changes.
