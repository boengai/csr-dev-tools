# The stored-value contract

What the site may store in `localStorage`, and what each stored value reads back as, so a returning visitor keeps what the previous release saved. It was decided in [How do saved inputs survive cutover?](https://github.com/boengai/csr-dev-tools/issues/23) ([ADR-0032](../../docs/adr/0032-saved-inputs-are-read-where-they-are.md), Decision 8) and built in [Capture the stored-value contract from React](https://github.com/boengai/csr-dev-tools/issues/38). `golden.json` is frozen data, recorded from the previous release (the retired React app, ADR-0041): a new or changed entry is written by hand.

| File | What it is |
|------|------------|
| [`keys.json`](keys.json) | **The key list.** Every key the site may write. Committed data. |
| [`golden.json`](golden.json) | **The golden values.** Frozen data; a new or changed entry is written by hand. |
| [`samples.ts`](samples.ts) | Valid input for each Tool that saves nothing, for its never-saved journey. |
| [`drivers.ts`](drivers.ts) | How to read and edit each saving Tool through the DOM contract. |
| [`contract.ts`](contract.ts) | Types and shared helpers. |
| [`../persistence.spec.ts`](../persistence.spec.ts) | The persistence journeys. |
| [`../../scripts/dioxus/stored-values.spec.ts`](../../scripts/dioxus/stored-values.spec.ts) | Checks the golden values against the key list. |

## The key list

`keys.json` has 75 keys: issue 15's 74 ([Inventory every persisted storage key](https://github.com/boengai/csr-dev-tools/issues/15)) and `csr-dev-tools-jsonpath-evaluator`, which is migrated since #30 and can be written back. Codec keys are listed one by one, and each one also names the pattern it comes from (`patterns`). The eight keys that shipped once and that nothing reads are left out.

Each key has:

- `owner`: the Tool key, or `dashboard` and `settings` for the two app-wide stores.
- `reader`: how it is read back. One of:
  - `fields`, `input`, `value`, `codec-source`, `markdown-table`: `readJsonStorage`, which lays the value over its default (`restoreJson`).
  - `codec-mode`: the mode must be one of the Tool's modes, or the first opens.
  - `zustand`: an envelope `{state, version}`, at `envelopeVersion` (the dashboard and settings stores).
  - `diagram`: DB Diagram's store, restored item by item.
  - `handoff`: raw text, read once and deleted.
  - `migration-source`: an older key that a migration reads.
  - `none`: written, never read (DB Diagram's corrupt backup).
- `format`: `json`, or `text` for the two raw-text keys.

`neverSaved` lists the Tools that save no input. They have no key, apart from AES's mode key, which that entry names.

`crates/registry` tests its key table against this list, in both directions.

## The golden values

`golden.json` has `defaults`, the value each key restores to when nothing is stored, and `entries`. Each entry is one stored state and the value it restores to:

- `stored`: the raw stored text, by key, before the Tool opens.
- `shape`: `current` (what the previous release wrote), `older` (a shape a migration reads), `damaged`, `dioxus` (a value only today's build writes, seeded by hand), or `handoff` (the Mermaid handoff, written from DB Diagram's export; seeded by hand).
- `provenance`:
  - `written-by-react`: the previous release wrote `stored`, and it was recorded. Every `current` entry is one.
  - `seeded`: `stored` was written by hand, as older shapes and damage are.
- `expected`: what the app restores. Except for a deliberate difference, it was recorded, never typed.
- `deliberate` and `react`: where the app differs from the recorded value on purpose (ADR-0032 Decision 4: strict by type, and U+FFFD for a lone surrogate). `deliberate` says why, `expected` is written by hand, and `react` keeps what the previous release restored, as JSON text. `react` is text because that release kept a lone surrogate, which no strict JSON reader accepts.
- `storageAfterOpen`: every key after the Tool opened, present only when opening it wrote something: a migration, the handoff, or the layout store writing version 2 back.
- `storageAfterWrite` (DB Diagram only): every key after each listed diagram is saved as the app loads it, then the index. It shows what a save leaves (a relationship whose table is gone is dropped) and when the corrupt backup is written.

What `expected` is, by reader:

| Reader | `expected` |
|--------|------------|
| `fields`, `input`, `value`, `codec-source`, `markdown-table` | The value the Tool holds, laid over the default. With `open`, the Tool opens (so its migration runs), and then writes back what it holds, unchanged. |
| `codec-mode` | The mode, as a string: the pressed mode button once the Tool opens. |
| `zustand` | The envelope `{state: {value}, version}`, as the store writes it. |
| `diagram` | `{index, diagrams}`: the restored index, and each listed diagram as it loads. |

Markdown Table checks its grid as one value, but not when it reads it, so `expected` records the bag as restored. A grid that does not match `rows` and `cols` then shows "The saved table is damaged" in the status slot, and the first edit starts from a fresh grid (`markdown-table-generator/grid-mismatch`).

A default is what a Tool writes back, unchanged, when it opens on empty storage. For the Zustand stores and DB Diagram it is what the app reads from empty storage.

Values are compared as JSON values, not as text, so key order and spacing do not matter.

## The persistence journeys

`e2e/persistence.spec.ts` has one journey per saving Tool or store. Each journey:

1. seeds the golden `current` values of every key the Tool writes, with `addInitScript`, once per test;
2. opens the Tool, checks the saved input shows, and checks opening wrote nothing, not even the same value back (ADR-0032 Decision 4);
3. edits it, and checks each key then holds the restored value plus the edit, in the same shape;
4. checks that every key in storage is on the key list.

Further journeys check the Mermaid handoff, DB Diagram's corrupt backup, the JSONPath put-back, and that each `neverSaved` Tool writes nothing. A never-saved Tool is given valid input from [`samples.ts`](samples.ts), so a write made only once the input is processed is caught too.

They run in the Playwright run's own `persistence` project (`pnpm test:e2e`, no retries). That project does not use `journeys.grep`, because the other specs name Tools their own way. Instead each journey skips unless every Tool it opens is in `PARITY_TOOLS`, the build's ported Tools (`e2e/parity/config.ts`). The dashboard layout and settings journeys always run, since every build has them. Titles start with the Tool's registry name.

The key-list check allows a key only in a normal visit. A legacy key the site only reads (`written: false`) never counts as written. Neither does a key whose `written` is a note naming one case: JSONPath's legacy key, which only its rollback journey writes.

The journeys follow the rules of `docs/ux/parity.md`. They read the page only through roles, accessible names, labels, `data-slot` values and test ids, and use no library or class selector. So they do not depend on how the page is built.

## When to change it

- **A change that adds or renames a key** updates `keys.json`, `crates/registry/src/storage.rs` and `golden.json` in the same pull request.
- **A new shape or a damaged value** is a `golden.json` entry written by hand, with `provenance: seeded`.
- **A deliberate difference** from what an entry restores today says why in `deliberate`.
- **The Rust restore path** (`crates/persist/tests/golden_values/`) runs every golden entry, natively.

`sessionStorage` and Cache Storage (the background-removal model) are not part of the contract (ADR-0032 Decision 10).
