//! What `main`'s `EnvFileConverter.tsx` and the codec shell's narration do with
//! the source. `main` has no component spec for this Tool: its journey is in
//! `e2e/env-file-converter.spec.ts`, its `.env` code is `src/utils/env.spec.ts`
//! (which `logic-env` holds the cases of), and the conversions are compared with
//! this Tool's, case by case, in `javascript.rs`.

use super::*;

mod differences;
mod javascript;
mod modes;
