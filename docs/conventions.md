# Development conventions

Rules for code, configs and documentation. These are project conventions and
apply to everyone working on the repository.

## Files and responsibilities

- One responsibility per file. Split a file when responsibilities mix.
- Split by responsibility, not by line count.
- If splitting is genuinely worse, keep the file together and add a two-line
  comment at the top explaining why. In Rust use a module-level `//!` comment.

## Contract layout

- Domain modules live directly under `shared/contract/src/`.
- A domain with one schema file stays a file. Split it into a folder when it has
  multiple files or responsibilities.
- Folders are domains or concrete responsibilities. Do not create generic
  `data/`, `traits/`, `misc/` or `common/` buckets.
- Name files after their responsibility in snake_case. A file may contain a small
  family of closely related DTOs; it must not mix unrelated domains.
- `mod.rs` only declares modules and re-exports; it does not define types.

## Configs

- Each config lives with its owning system:
  - world, rules and bodies in `server/core/configs/`;
  - maps, scenarios, ranges, characters and demos in `content/`;
  - provider-private files in
    `server/animation-providers/<provider>/content/<id>/`;
  - synthetic-agent profiles in `server/agents/configs/`.
- Required gameplay and content fields have no silent defaults; a missing
  required field is a load error.
- Optional fields are explicit: `Option` or a documented default. User-facing
  viewer settings may default.
- A new config field must be validated on load.

## Verification

- Run `tools/verify.sh` before reporting a change as done.
- Full bot runs and training use the rebuilt release CLI via
  `tools/sim-cli-release.sh`; debug binaries are for development and tests.
- Viewer runtime changes also need `tools/viewer-smoke.sh`; it runs headless.

## Documentation

- Keep `docs/roadmap.md` current: In progress and Planned, no Done history.
- Contract signatures are generated into `docs/architecture/contracts/` by
  `tools/contract_docs.py`; run `--write` after changing a contract.
- The viewer is GUI-first: keep `tools/viewer-launcher.sh` and
  `shooter-viewer.desktop` working. Replay generation goes through `sim-cli demo`
  or `sim-cli bots`.

## Language and generated files

- Documentation and code comments are in English.
- Do not commit build output, caches or generated HTML. Generated contract
  signatures in `docs/architecture/contracts/` are an intentional exception:
  `tools/contract_docs.py` writes them and `tools/verify.sh` checks freshness.
