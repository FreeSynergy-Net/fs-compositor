# Checklist

- [x] 26.12. The crate `fs-core-component`: block names, the catalog of the six first-light blocks read from `contract/blocks.toml`, the values of `empty-state`.
- [x] 26.12. The blocks of the cases: `board`, `board-card`, `text` (engine-free values); no block for the window frame (trusted layer of the compositor).
- [ ] 26.12. The values of `form-field`, `select`, `table`, `detail-page` and `grid` (moved from the old components with thought, engine-free only).
- [ ] 26.12. The theme contract (std only) moves in; it comes from the old components repository.
- [ ] 26.12. The graph block (model) and the `fs:` link chip (model) move in from the old components repository.
- [ ] 26.12. Card: the words of a block (summary and the like) in another language are text objects with translations, not fields of the contract file.
- [ ] 26.12. Card: the moved blocks leave the contract of the old `fs-kernel-components` in its next head (one home).
- [ ] 26.12. Card: `BlockName` of this crate refuses the `trusted-` prefix, so the catalog fails early.
- [ ] 26.12. Card: one `BlockName` type, defined once, when this crate and `fs-core-engine-contract` meet.
- [ ] 26.12. Card: `Slot.kind` becomes a closed enum (`records`, `value`, `command`, ...) instead of text.
- [ ] 26.12. Card: the `toml` dependency moves from 0.8 to 1.
