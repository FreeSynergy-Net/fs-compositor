# fs-core-compositor

The FreeSynergy compositor: the one place that owns windows, input, pixels and the trusted surfaces of the display.

State of this tree (version 0.1.0): the entry contract exists (the draw contract lives in the repo fs-core-engine), and the compositor crate has its first part.

0. `fs-core-compositor`: the compositor itself; first part: the module `description` (typed model and the one reader of a frontend description, read only); second part: the modules `windows` and `compose` (the window table, the real `Engine` for all subjects of the person session, and the pure function from a page to a scene).

1. `fs-core-compositor-contract`: the trait `Engine` (six words and polled events), its data types, the refusal codes and the isolation rules.
2. `fs-core-compositor-sources`: the port between window feeds and the module connection (port only).
3. `fs-core-compositor-kit`: fakes of the contracts for tests (dev-dependency only).
4. `fs-core-compositor-module-link`: the adapter that implements the sources port on the module host (admitted modules, a read connection bound to its window, idle drop); no other crate of this tree depends on it.

Nothing here is published yet (`publish = false`). Licensed under MIT OR Apache-2.0. Written with AI help (Claude Sonnet 5.5).
