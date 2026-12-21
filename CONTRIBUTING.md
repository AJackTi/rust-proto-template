# Contributing

Thanks for taking the time to improve this template! Contributions of all sizes are
welcome — bug reports, documentation fixes, new conformance checks and CI improvements.

## Development setup

Requirements: Rust 1.85+ (`rustup` is the easiest way to get it). Optional tools used by
the audit targets: [`buf`](https://buf.build/docs/installation) and
[`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny). `python3` and `bash` are
needed for `make smoke`.

```bash
cargo test --workspace --all-features   # codegen + conformance + proto3 JSON tests
make check                              # fmt, clippy, test, doc, smoke
make audit                              # cargo deny check + buf lint
```

Run `make check` before opening a pull request; CI runs the same commands.

## Changing the template

- Proto changes: edit files under `proto/<pkg>/v<N>/`, run `buf lint` and `cargo test`.
  The conformance suite discovers new messages, services and RPCs automatically.
- Codegen or test-fixture changes: update `build.rs` and keep the generated-code lint
  exceptions scoped to generated modules only.
- Documentation: keep `README.md`, `docs/proto-standard.md`, `proto/README.md` and the
  counts in `CHANGELOG.md` in sync with the example schema.
- Never commit generated code or build output (`target/` is ignored).

## Pull requests

1. Fork the repository and create a topic branch from `main`.
2. Keep changes focused; one concern per pull request.
3. Use [Conventional Commits](https://www.conventionalcommits.org/) for commit messages
   (`feat:`, `fix:`, `docs:`, `ci:`, `refactor:`, `test:`, `chore:`).
4. Ensure `make check`, `make audit` and `scripts/smoke-test.sh` pass.
5. Fill in the pull request template, including the verification commands you ran.

## Reporting bugs and requesting features

Use the GitHub issue templates. For security vulnerabilities, follow
[SECURITY.md](SECURITY.md) instead of opening a public issue.

## Code of conduct

Participation in this project is governed by the
[Code of Conduct](CODE_OF_CONDUCT.md).
