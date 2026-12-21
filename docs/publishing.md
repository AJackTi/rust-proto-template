# Publishing this template

A checklist for turning this repository into a public template that people can find,
trust and use. The code is already CI-ready; the steps below are the repository settings
and launch actions that popular Rust templates do.

## 1. Create the public repository

- Push `main` (the initial commit is already in place).
- On GitHub: **Settings → General → Template repository** ✅ (enables "Use this template").
- Add a short Description and the Topics below (GitHub search ranks by topics):
  `rust`, `rust-template`, `protobuf`, `protobuf-template`, `grpc`, `grpc-template`,
  `tonic`, `prost`, `protox`, `buf`, `codegen`, `template-repository`.
- Enable **Issues**, **Discussions** (for Q&A) and **Sponsorship** (optional).
- Add a social preview image: upload `assets/banner.svg` (or a PNG export of it).

## 2. Finish the README

- The live CI badge is already wired to `AJackTi/rust-proto-template`; if the repository
  is forked or renamed, update the badge URL and the discussions link in
  `.github/ISSUE_TEMPLATE/config.yml`.
- Add a `docs.rs` badge once published to crates.io.
- Once Pages is live, link the rustdoc site from the README (`https://<owner>.github.io/<repo>/`).

## 3. Verify CI and Pages

- Confirm every job in **Actions → CI** is green: quality (fmt, clippy, test, docs,
  package, smoke), MSRV 1.85, cross-platform (macOS, Windows), buf lint, cargo-deny,
  spellcheck.
- **Settings → Pages → Build and deployment → GitHub Actions** so `docs.yml` can publish
  the rustdoc site on every push to `main`.
- Make `main` a protected branch: require the CI jobs and one review before merging.

## 4. Tag the first release

```bash
git tag -a v0.1.0 -m "v0.1.0"
git push origin v0.1.0
```

Pushing a `v*` tag triggers `.github/workflows/release.yml`: it runs tests, builds the
`cargo package` tarball and creates a GitHub Release with generated notes and the `.crate`
asset attached.

## 5. Optional: publish the crate to crates.io

The package name `example-proto` is intentionally generic; rename the crate first with
`./scripts/fill-template.sh <your>-proto`, then:

```bash
cargo login
cargo publish --dry-run
cargo publish
```

Add a publish step to `.github/workflows/release.yml` using a `CARGO_REGISTRY_TOKEN`
secret when you are ready to automate it.

## 6. Share it (what actually gets templates stars)

- Note that `cargo generate --git <repo> --name my-proto --allow-commands` works out of the
  box (the rename hook is covered by CI).
- Post a short "why" write-up (problem: proto templates on GitHub top out at a handful of
  stars and none verify generated bindings; this template adds versioned packages, buf
  lint, exhaustive conformance, health/reflection examples and proto3 JSON).
- Submit a PR to curated lists: `awesome-rust`, `awesome-rust-templates`,
  `awesome-grpc`, `awesome-protobuf`, `awesome-tonic`-style lists if present.
- Cross-post to r/rust, r/grpc, Hacker News (Show HN), dev.to / Medium, and Rust
  Discord/forum showcase channels.
- Keep the template fresh: Dependabot PRs, a changelog entry per release, and respond to
  issues quickly — maintained templates get recommended in comments and lists.

## 7. Optional quality extras

- **cargo-generate**: already supported — `cargo generate --git <repo> --name my-proto
  --allow-commands` runs the post hook in `cargo-generate.toml` and renames the project.
- **Benchmarks**: `benches/roundtrip.rs` (criterion) is included; run `make bench` and
  quote your machine's numbers in the README if useful.
- **Code coverage**: `cargo llvm-cov` reports 0 % for this repo by default because all
  executable code lives in generated `OUT_DIR` files and integration tests, which coverage
  tools filter out. Add coverage in the consuming service workspace (real application
  logic) rather than in this proto crate; then add a Codecov/Coveralls badge.
