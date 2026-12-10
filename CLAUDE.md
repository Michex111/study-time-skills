# Study Time skills: notes for Claude

- Edit skills only in `src/` (skills, shared files, router, plugin metadata), then run `python scripts/build_plugins.py`. `plugins/` is generated; CI fails if it is out of date.
- Keep the skills' style: plain short sentences, flowchart node IDs, fixed STOP messages, no em dashes. Every skill must keep working with no tools connected.
- The memory format is handled only in Rust (`core/src/memory/`). Python never parses or writes memory text; it calls `study_time._core`.
- Never write history into a memory file. Write memory files only through `memory::organise`, `memory::update` or the indexer (they back up first).
- Fixture courses are made up (`core/tests/fixtures/`). Never commit real course materials.
- Checks: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p study-time-core`, `maturin develop && pytest`, `ruff check python tests scripts`, `python scripts/build_plugins.py --check`, `python scripts/check_flowcharts.py`.
- Analytics take an explicit clock (`now`) and time-zone offset; tests fix both.
- Windows is the owner's main platform: test paths with spaces.
