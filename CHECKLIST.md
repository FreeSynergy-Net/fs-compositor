# Checklist

- [x] 26.12. The crate `fs-core-component`: block names, the catalog of the six first-light blocks read from `contract/blocks.toml`, the values of `empty-state`.
- [x] 26.12. The blocks of the cases: `board`, `board-card`, `text` (engine-free values); no block for the window frame (trusted layer of the compositor).
- [ ] 26.12. The values of `form-field`, `select`, `table`, `detail-page` and `grid` (moved from the old components with thought, engine-free only).
- [ ] 26.12. The theme contract (std only) moves in; input: the local head `fs-components-theme-contract` of the old components repository.
- [ ] 26.12. The graph block (model) and the `fs:` link chip (model) move in; inputs: the local heads `c14/graph-draw-r4` and `c14/link-chip`.
- [ ] 26.12. Card: the words of a block (summary and the like) in another language are text objects with translations, not fields of the contract file (A1 row 9286, M2).
- [ ] 26.12. Card: the moved blocks leave the contract of the old `fs-kernel-components` in its next head (one home).
- [ ] 26.12. Card: `BlockName` of this crate refuses the `trusted-` prefix, so the catalog fails early (A4 row 9287, K1).
- [ ] 26.12. Card: one `BlockName` type, defined once, when this crate and `fs-core-engine-contract` meet (A4 row 9287, K2).
