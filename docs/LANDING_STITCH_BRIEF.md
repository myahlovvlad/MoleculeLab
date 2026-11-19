# Stitch → MoleculeLab landing brief (RU-first)

**Goal:** convert relevant visitors into **one of two distinct actions**: (1) teacher requests a classroom pilot, or (2) independent learner signs up for beta / downloads a verified build. A third optional signal is **AI Pro 499 RUB interest** with truthful "not yet available" status.

## Positioning

Product headline: **MoleculeLab — от молекулы к обоснованному научному выводу**.

Subhead: «Учитесь ставить гипотезы, рассчитывать свойства молекул, проверять ограничения методов и защищать результаты — в едином исследовательском маршруте».

Avoid: "find a cure", "validated medical AI", "any chemistry on one click", "guaranteed learning", "GPT included without restrictions", "open beta available now" before release.

## Stitch design brief

Desktop-first responsive 1440/1024/390 widths; scientific, calm, premium but not futuristic AI-neon. Clear Russian typographic hierarchy, high contrast and keyboard accessibility. Good dark/light baseline. Feature useful scientific graphic: molecule cards → parameter sliders → explainable candidate shortlist; scientific limitations visible. Avoid fake institutional logos, invented testimonials, fabricated metrics, screenshots from nonexistent builds.

### Page sections

1. Hero: one scientific problem, one sentence of value; CTA A «Попробовать beta» (when build exists; otherwise «Записаться в beta»), CTA B «Провести пилот с группой».
2. Three-step workflow: formulate hypothesis → calculate/filter → explain result.
3. Interactive illustration / truthful video or captured prototype: do not simulate results without DEMO label.
4. Why different: scientific provenance, Socratic mentor, reproducibility, local-first, accessible without cloud AI.
5. For students: first case and learning outcomes.
6. For teachers: 10–20 student cohort; privacy and assessment; request pilot.
7. Scientific limitations and product maturity: Alpha / what is implemented / not a therapeutic efficacy predictor.
8. Future plans: DeepSeek + BYO AI + optional AI Pro 499 RUB/month **concept**, no deceptive pricing/checkout.
9. FAQ: offline use, platforms, need for programming, data collection, cost, scope of AI.
10. CTA/lead form and footer with privacy, contact, repository/release link.

### Forms

Teacher: professional email, institution (optional), approximate class size, preferred pilot timeframe, consent.
Independent: email (or optional anonymous release download), experience band, consent.
AI Pro interest: selected price, feature sought, optional email and explicit "interested, not purchasing".

Separate source tags: `teacher_landing`, `open_beta_landing`, `ai_pro_interest`. Never auto-enroll a user in newsletters without consent.

### Design implementation handoff

Ask Stitch to export code/assets and `DESIGN.md` or explicit design tokens, plus mobile layouts. Engineer transfers visual system into an isolated static landing app; do not paste unreviewed AI-generated runtime dependencies or remote scripts into privileged Tauri backend.

Suggested structure `apps/landing/` using Vite + static output `dist/`. Build in GitHub Actions. Hosting candidate: GitHub Pages for static marketing/educational pages **subject to current GitHub Pages terms, plan eligibility and repository visibility**. GitHub Pages does NOT run Rust API or cloud compute. If paid SaaS becomes core, choose an eligible commercial web host.

### SEO / distribution

Title and meta description in Russian, Open Graph, honest product screenshots, robots, sitemap, query parameters for channel attribution, privacy and feedback pages, clear language switch only once translations are real.

### Minimal acceptance for landing

Accessible on phone and desktop; clear distinct CTAs, functional privacy-respecting lead collection via an explicitly selected endpoint (no hardcoded secret), no fake testimonials, no launch claims without binaries, tracked campaign UTM/source labels with consent, source-of-truth links to repository and release artifacts.

## Ready-to-use Stitch prompt

Design a Russian-first, accessible, responsive scientific EdTech landing page for MoleculeLab, a local-first computational chemistry learning platform for beginning university students. Main claim: "От молекулы к обоснованному научному выводу." Show a coherent educational workflow (hypothesis → molecule descriptors → transparent filtering and scientific verification → reproducible report) using attractive but scientifically honest molecular graphics. Two primary CTAs: "Пилот для преподавателя" and "Записаться в beta". A secondary experimental CTA: "Узнать об AI Pro" with explicit NOT-YET-AVAILABLE status and potential price 499 RUB/month. Avoid false user testimonials, invented performance metrics, potency/clinical promises, fake screenshots, and implying live cloud AI by default. Use restrained professional typography, high contrast, dark/light responsiveness and an explicit scientific limitations section. Export page layouts, HTML/CSS or React frontend, and design tokens (DESIGN.md if available). Do not implement backend or fabricate form submissions.
