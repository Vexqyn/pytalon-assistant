# Pytalon — GitHub Workflows

This folder holds every automated check that runs on GitHub for Pytalon.
There is nothing to "install" in the usual sense: as soon as these files are on
the default branch, GitHub starts running them on its own. You only need to flip
a couple of one-time settings once (see [One-time setup](#one-time-setup-install)).

> Only `.yml` / `.yaml` files in this folder are read by GitHub Actions, so this
> guide is just documentation and is ignored by the runner.

---

## The workflows at a glance

| Workflow | File | Runs when | What it checks |
| --- | --- | --- | --- |
| **Lint** | `lint.yml` | every push & pull request | formatting, clippy lints, syntax / compile errors |
| **Code Quality** | `code-quality.yml` | every push & pull request | the crate builds, the tests pass, dependencies have no known advisories |
| **CodeQL** | `codeql.yml` | push, pull request, weekly | Rust security analysis (code scanning) |
| **Security Scanning** | `security-scan.yml` | push, pull request, weekly | Trivy, Semgrep, workflow linting, OSV dependency scan |
| **Dependency Review** | `dependency-review.yml` | pull requests into `main` / `develop` | newly added or changed dependencies (vulnerabilities + licences) |
| **Scorecard** | `scorecard.yml` | weekly, and on push to `main` | OpenSSF supply-chain health score |

All of them also appear in the **Actions** tab, where you can watch a run live.

---

## One-time setup (install)

Do these once in **Settings → …** of the repository:

1. **Actions must be enabled** — *Settings → Actions → General → Actions
   permissions* → allow actions to run.
2. **Workflow permissions can stay read-only** — set *Workflow permissions* to
   **Read repository contents**. Every workflow declares the extra permissions it
   needs by itself, so nothing more is required here.
3. **Turn OFF CodeQL "default setup"** — *Settings → Code security → Code
   scanning → CodeQL → Advanced setup →* disable the default setup.
   GitHub only allows **one** CodeQL configuration at a time. The default setup
   was configured for "Python, YAML" and failed with *"No Python code found"*;
   `codeql.yml` replaces it and scans **Rust**. This step is required, otherwise
   the Rust scan will never run.
4. **No secrets or tokens are needed** — every workflow uses the built-in
   `GITHUB_TOKEN`.
5. **Public vs private repository**
   - *CodeQL* and *Dependency Review* are free on **public** repositories. On
     **private** ones they need GitHub Advanced Security (GHAS).
   - *Scorecard* is only allowed to **publish** results (`publish_results: true`)
     from a **public** repository.

Once those are set, simply push to `main` / `develop` or open a pull request and
the checks will run.

---

## Branch protection setup (fixes Code-Review & Branch-Protection alerts)

OpenSSF Scorecard flags two High-severity alerts when the `main` branch is
unprotected and no pull request reviews are required. Both are fixed together
in the same settings page.

### Steps — GitHub UI

1. Go to **Settings → Branches** in the repository.
2. Under *Branch protection rules*, click **Add branch protection rule**.
3. In *Branch name pattern*, type `main`.
4. Turn on the following options:

   | Setting | Why it matters |
   | --- | --- |
   | **Require a pull request before merging** | Stops direct pushes to `main`. Every change goes through a PR. |
   | → **Required approvals: 1** | At least one person must review and approve the PR before it can merge. |
   | → **Require review from Code Owners** | The `CODEOWNERS` file decides who reviews what. |
   | **Require status checks to pass before merging** | CI must pass before the PR can merge. |
   | → **Require branches to be up to date** | The PR is tested against the latest `main`, not a stale copy. |
   | → Select these required checks: **Lint**, **Build & test**, **CodeQL** | These are the names used by the workflows above. |
   | **Do not allow bypassing the above settings** | Admins follow the same rules as everyone else. |
   | **Restrict who can force push** → **Nobody** | History cannot be overwritten. |
   | **Restrict who can delete this branch** → **Nobody** | The branch cannot be deleted. |

5. Click **Create** (or **Save changes**).

### What this fixes

- **Code-Review #56** — every changeset now requires at least one approval on a
  pull request before it lands on `main`.
- **Branch-Protection #27** — `main` is now protected against force pushes,
  deletion, and direct pushes. Status checks must pass before a merge.

> If you ever need to merge urgently and are the only contributor, you can
> still open a PR and self-approve it. The protection rule ensures the workflow
> is followed, even if the reviewer is the same person.

---

## What each workflow does

### Lint — `lint.yml`

The fastest gate, and the one that runs on every commit that reaches GitHub
(every `push`) and on every pull request. Three checks, in order:

1. `cargo fmt --all -- --check` — fails if the code is not exactly what
   `cargo fmt` would produce.
2. `cargo clippy --all-targets --locked -- -D warnings` — runs clippy and turns
   **every warning into an error**.
3. `cargo check --all-targets --locked` — proves the whole crate (and its tests)
   compiles, catching syntax and type errors.

If you want a pull request to be blocked until this passes, make the **Lint**
check a required status check in *Settings → Branches → Branch protection rules*.

### Code Quality — `code-quality.yml`

Two independent jobs:

- **Build & test** — `cargo build --locked` then `cargo test --locked`.
- **Dependency audit** — installs `cargo-audit` and runs `cargo audit`, which
  checks `Cargo.lock` against the RustSec advisory database (`RUSTSEC-*`).

### CodeQL — `codeql.yml`

Runs GitHub's CodeQL security engine against the **Rust** sources. Because Rust
is a compiled language, the job builds the crate first so CodeQL can observe it.
Findings show up under *Security → Code scanning*.

### Security Scanning — `security-scan.yml`

Four scanners running in parallel:

- **Trivy** (`aquasecurity/trivy-action`, pinned) — filesystem scan for
  vulnerabilities, secrets and misconfigurations.
- **Semgrep** (official `semgrep/semgrep` container, pinned) — static analysis.
  The old `semgrep/semgrep-action@v1` wrapper is deprecated and is no longer used.
- **Actionlint** — lints the workflow files in this folder themselves.
- **OSV-Scanner** — Google's official reusable workflow for dependency
  vulnerabilities. Accepted advisories are listed with a reason and an expiry
  date in [`osv-scanner.toml`](../../osv-scanner.toml) at the repository root.

All SARIF output is uploaded to *Security → Code scanning*.

### Dependency Review — `dependency-review.yml`

Runs only on pull requests. It compares the dependencies before and after the
change and fails if a **moderate** (or worse) vulnerability is introduced, or if
a dependency uses a denied licence (GPL / LGPL).

### Scorecard — `scorecard.yml`

Runs the OpenSSF Scorecard against the default branch and uploads the results to
*Security → Code scanning* and as a downloadable artifact. The action is pinned
to a full commit SHA on purpose.

---

## Running a workflow by hand

Useful for re-running a scheduled or weekly check on demand:

- **From the website** — *Actions* tab → pick a workflow on the left → **Run
  workflow** button.
- **From the command line** (GitHub CLI):

  ```bash
  gh workflow run lint.yml
  gh workflow run "Security Scanning"
  ```

  Then watch it with `gh run watch`.

---

## Running the same checks on your machine

You do not have to wait for CI — run the same commands locally:

```bash
cargo fmt --all -- --check                                  # formatting
cargo clippy --all-targets --locked -- -D warnings          # lints
cargo check --all-targets --locked                          # syntax / compile
cargo build --locked                                        # build
cargo test --locked                                         # tests
```

For the dependency audit (one-time install of the tool):

```bash
cargo install cargo-audit
cargo audit
```

If `cargo fmt --all -- --check` fails, just run `cargo fmt --all` to fix it.

---

## Where to see the results

- **Actions tab** — every run, with full logs. Green tick = passed.
- **Security → Code scanning** — CodeQL, Trivy, Semgrep, OSV and Scorecard
  findings, all in one place.
- **Pull request → Checks** — the same results, inline on the pull request.

---

## Keeping action versions up to date

Actions are pinned to fixed versions on purpose (for example `trivy-action@v0.36.0`)
so a surprise release cannot break the build. `.github/dependabot.yml` opens a
weekly pull request to bump them, so you get the updates without chasing them.

If you add a new workflow, prefer a **fixed version** over a floating ref like
`@master` or `@main`.

---

## Troubleshooting

| Symptom | Likely cause / fix |
| --- | --- |
| CodeQL fails with *"No Python code found"* | CodeQL **default setup** is still enabled. Turn it off (see setup step 3). |
| CodeQL fails with *"analyses from advanced configurations cannot be processed when the default setup is enabled"* | Same cause: **default setup** is on. Turn it off (see setup step 3) so `codeql.yml` is the only configuration. |
| Actionlint reports *"runtime node20 is deprecated"* | An action still runs on Node 20. Bump it to its Node 24 version (e.g. `actions/checkout@v6`, `actions/dependency-review-action@v5`). |
| OSV-Scanner fails on a crate with no available fix | If it is an accepted, non-exploitable advisory, add it to `osv-scanner.toml` with a `reason` and `ignoreUntil`. |
| A workflow never runs at all | Actions are disabled for the repository, or the branch is not `main` / `develop`. |
| *Dependency Review* says it is unsupported | It needs GHAS on private repositories; it is free on public ones. |
| Scorecard fails to *publish* results | `publish_results: true` only works for public repositories. |
| Lint fails on formatting | Run `cargo fmt --all` locally and push again. |
| Lint fails on clippy | Fix the reported warning — warnings are treated as errors here. |
