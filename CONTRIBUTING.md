# Contributing to MyTerm

Thanks for your interest! MyTerm is a release candidate (v0.1.0-rc.5): it is developed on macOS, and its Windows and Linux packages are built and checked in CI. The most useful
contributions right now are bug reports, workflow descriptions from real infrastructure work, testing on Windows and
Linux, and reviews of the design documents in `docs/`.

## Ground rules
- **Free forever.** Contributions must not add paid features, license checks, mandatory accounts, ads or telemetry.
- **Security and speed first.** Read [docs/ENGINEERING_RULES.md](docs/ENGINEERING_RULES.md), [docs/performance/PERFORMANCE_BUDGET.md](docs/performance/PERFORMANCE_BUDGET.md) and [docs/design/UI_SPEC.md](docs/design/UI_SPEC.md).
- **No real data.** Never include real hostnames, IP addresses, credentials, keys or customer output in issues, tests, fixtures or screenshots. Use synthetic data.
- **Honesty.** Don't claim a platform, test or benchmark result you didn't actually run.

## Developer Certificate of Origin (DCO)
We use the [DCO](https://developercertificate.org/) instead of a CLA. Sign off every commit:
```
git commit -s -m "feat(ssh): host-key store [SSH-004]"
```
This adds `Signed-off-by: Your Name <you@example.com>`, certifying you have the right to submit the work under the Apache-2.0 license.

## Workflow
1. Open or pick an issue; for larger changes, discuss the design first.
2. Branch from `main`: `feature/…`, `fix/…`, `perf/…`, `security/…`, `docs/…`.
3. Conventional commits with an ID where one exists: `fix(terminal): prevent resize race [REG-005]`.
4. Open a pull request using the template. UI changes need before/after screenshots (dark, light, small screen) with synthetic data.
5. CI must pass on macOS, Windows and Linux, including performance and visual-regression gates once they exist. Tests are never disabled to get green CI.

## Building
See [docs/BUILD_GUIDE.md](docs/BUILD_GUIDE.md). In short: Rust 1.100, then `cargo run -p MyTerm-desktop`; run
`./scripts/gate.sh` before every commit.

## Translating and reviewing the website
The website (MyTerm.org) has translated pages under `/<lang>/`; the app itself and the issue tracker are in English
(issues are also accepted in Russian). Translations are reviewed like code.

- **Where:** one catalog per language, `website/i18n/<lang>.toml`, with that language's glossary
  (`website/i18n/glossary.<lang>.md`) and keyword brief (`website/i18n/<lang>-keywords.md`). The pages in
  `website/<lang>/` are generated: never edit them by hand.
- **What is translated:** every page of the site, in every language it is published in: the pages, the docs, the
  news page and every news post (posts are Markdown drafts in `scripts/website/news/<lang>/`, one per English draft,
  published on the same day). **Not translated:** `llms.txt`/`llms-full.txt`, the commit lists of the development
  log, the app UI and screenshots (alt text and captions are translated). Product, protocol and app UI names stay in English; the
  glossary lists them.
- **How:** change only `tgt`. A translation may use only the tags of `src`, copied exactly (same `href`, `class`,
  `datetime`), each once; `<code>` text stays as it is. Anything else is shown as escaped text and fails the check.
  Then run `python3 scripts/website/i18n.py check` and `python3 scripts/website/news.py build`, and commit the
  catalog together with the regenerated pages.
- **Stale checks:** when the English changes, `python3 scripts/website/i18n.py extract` gives the new text an entry
  with `stale_since` (and the previous translation with `old_src` as a starting point). Until you update `tgt` and
  delete those two lines, that text appears in English. A page with more than 15 % of its words in English shows a
  note; more than 40 % and the page is taken out (its URL redirects to English). Entries marked `fact = true`
  (release and platform status, security, privacy, prices, comparisons) must never be stale: the build fails. CI fails
  when anything has been stale for more than 14 days. `python3 scripts/website/i18n.py status --stale` lists what to do.
- **Comparison pages:** every claim matches the English page, with the same sources and dates; the trademark
  disclaimer is translated in full. Never call MyTerm a free/new/other version or a clone of a product it is compared
  with; the phrases to avoid are in the glossary and in the catalog's `banned` list.
- **Reviewing:** a native speaker reads the catalog (or the preview of the generated pages) and comments on the pull
  request, or sends a pull request against the catalog. Reviewers are credited by name or handle, as they choose, on
  that language's pages (`reviewers` in the catalog) and in the changelog. A language is indexed by search engines
  (`indexable = true`) only after at least one native reviewer has approved its catalog, or after the site owner has
  approved publishing it (`approved_by` in the catalog). Until a native reviewer is listed, that language's pages say
  so and ask for help instead of claiming a review.
- Translations are contributions like any other: sign off every commit (DCO, `git commit -s`).

## Licensing of contributions
By contributing, you agree that your contributions are licensed under the [Apache License 2.0](LICENSE).
New dependencies must have licenses compatible with Apache-2.0 (checked by `cargo-deny`); copyleft components only as separate external programs.
