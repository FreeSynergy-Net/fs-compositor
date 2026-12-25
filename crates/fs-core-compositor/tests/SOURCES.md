# Sources of the fixtures

Each file in `fixtures/` is a byte-for-byte COPY of a real description (copied 2026-12-25 from the commit named for each). A copy is never edited here; when the owner fixes the file, the copy is replaced.

1. `fixtures/workbench-captures.toml`: repository `fs-capture`, file `forms/captures.toml` at commit `64e8f605af8c375c78333aba12263b904116daa9` (the workbench frame, a menu trigger with confirm, a `[sample]` section).
2. `fixtures/actions-drawing.toml`: repository `fs-draw`, file `forms/D1-drawing.toml` at commit `94af2dd4844c4e4169555d54e6e17cf549859572` (the triggers activate, move, resize, create; list-detail navigation; message rows).
3. `fixtures/sample-gallery.toml`: repository `fs-paint`, file `forms/P1-gallery.toml` at commit `4e36b522ca868c8cb8ff8369b7478cc8183c7d75` (a `[sample]` section with a seed and an anchor).
4. `fixtures/refused-save-document.toml`: repository `fs-writers`, file `forms/D-F2-document.toml` at commit `edd78600e1400fc15fba96db5c2d1b2c2314bf9c` (uses the undefined trigger word `save`; the inventory lists it as a data fix in its owner's description; the reader refuses it with `trigger-unknown`).

Written with AI help (Claude Sonnet 5.5).

Derived (not a byte copy): `fixtures/derived-capture-no-exec.toml` is `workbench-captures.toml` with its `exec = ...` line removed (schema 4 has no runner key, decided 2026-12-26). The tests `fixture_without_exec` do the same removal in memory for the other schema 4 copies; the byte copies themselves still carry `exec` and are refused with `exec-not-in-schema-4` (a data fix in each owner's description: all 55 schema 4 files).
