# Atto XO · Marketing site

The public-facing Atto XO marketing website, now built with **Astro** instead of Jekyll, Hugo, or a hand-maintained root `index.html`.

**Brand:** atto x💙 — the royal-blue heart stands in for the “o” in XO.

**Product:** Atto XO is an early-stage, Rust-first trading research and decision-support platform for **human traders**. The intended research pipeline uses **nonlinear regression models** to investigate intraday signals and **MIP/MILP optimization** to evaluate feasible trade selections, sizing, and hard risk constraints. Paper recommendations come first; real-money brokerage execution is not enabled or advertised by this site.

## Local development

Requires Node.js 22.12+ (CI uses Node 24).

```bash
npm install
npm run dev
npm run build
npm test
```

Astro emits static pages to `dist/`. No server-side runtime or secrets are required. `npm test` expects `npm run build` first.

### Pages deployment

The GitHub Actions workflow in `.github/workflows/site.yml` verifies the website on pull requests and deploys `dist/` after a successful build on `main`.

1. In repository **Settings → Pages**, choose **GitHub Actions** as the build/deployment source.
2. Confirm this private repository's plan and Pages settings support the intended **public** site. A private repository does not automatically mean a private published website.
3. Merge the marketing site PR after the build and content checks pass.
4. Confirm that `https://atto-xo.github.io/` resolves and review the live mobile/desktop page.

Because the repository name is `atto-xo.github.io`, Astro's `site` is `https://atto-xo.github.io` and no repository subpath (`base`) is needed. The build is intentionally **not** a Jekyll/Hugo pipeline.

The initial migration uses `npm install` because an npm-generated lockfile cannot be produced without registry access in the authoring environment. Generate and commit `package-lock.json` from a trusted dependency resolution, switch CI to `npm ci`, and preserve exact dependency evidence before a release freeze.

## Copy standards and design principles

- Never advertise measured returns, outperforming benchmarks, guaranteed profitability, or live model signals without independently reviewed evidence.
- Label illustrative dashboard curves and candidate cards as simulated/conceptual.
- Treat the proposed **10-minute** cycle, **8-minute** publishing window, and cap of **five** ranked candidates as **design targets**, not validated operating service levels.
- Distinguish what a nonlinear model estimates from what a MIP/MILP optimizer allows under budget and risk constraints.
- Human traders retain decision authority; execution would require its own authorization, security review, and product gating.
- Never bundle API keys, private research data, client positions, credentials, or financial records into public static assets.

## Structure

```text
src/pages/index.astro       Main marketing experience
src/pages/404.astro         Custom not-found page
src/styles/global.css       Responsive, accessible dark/royal-blue design
public/favicon.svg          X-heart brand icon
public/og-preview.svg       Social sharing graphic
tests/site.test.mjs         Built-page, navigation, and claims tests
.github/workflows/site.yml  Static verification and GitHub Pages deployment
tools/rust-bootstrap/       Preserved repository validation helper
```

## Related repositories

- [Atto XO organization](https://github.com/atto-xo)
- [Developer documentation](https://github.com/atto-xo/atto-xo-docs) (may require access)
- [Architecture RFCs](https://github.com/atto-xo/atto-xo-rfcs) (may require access)
- [Contracts and interfaces](https://github.com/atto-xo/atto-xo-interfaces) (may require access)
- [Conformance tests](https://github.com/atto-xo/atto-xo-conformance-tests) (may require access)

**Financial risk disclosure:** This is an in-development research product, not investment advice or an offer of live brokerage execution. Trading can result in loss of capital.

## Cross-organization finance collaboration

- **Design peer:** [atto-holdings.github.io](https://github.com/atto-holdings/atto-holdings.github.io). Compare public descriptions, research-versus-regulated-service boundaries and transparent readiness statements.
- **Local integration:** Use the related repositories and ownership boundaries above as planned contracts, not as proof of existing imports.
- **[Questor Ledger](https://github.com/questor-ledger):** candidate for a design comparison; inventory and interfaces remain unverified.
- **Evidence:** Exchange reviewed synthetic fixtures and versioned contracts only, with source revisions, negative cases and executed results. Do not exchange customer records, secrets, licensed feeds or balance access. Collaboration is proposed, not implemented or production-qualified.
