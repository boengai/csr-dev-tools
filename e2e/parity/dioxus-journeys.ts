import type { ToolRegistryKey } from '../../scripts/dioxus/tool-types'
import { JOURNEYS } from './dioxus-filter.ts'

/**
 * What the Dioxus run takes from the spec filter (dioxus-filter.ts): the ported
 * Tools, and their lines, with the app's own journeys, as the one `testMatch` and
 * `grep` that `defineParityConfig` takes. A gate file, since it decides what CI runs.
 */

/** One Tool's journeys: its spec files, as paths from `e2e/`, and the pattern that picks its tests in them. */
export type ToolJourneys = { grep: RegExp; testMatch: Array<string> }

const literal = (text: string): string => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

/** A spec file as the title spells it: with `\` for `/` on Windows. */
const titled = (file: string): string => literal(file).replaceAll('/', '[/\\\\]')

/**
 * The tests one line picks. Playwright matches `grep` against the project, the
 * spec file's path from `testDir` and the test's titles, joined by spaces. So
 * the path holds the line's pattern to the line's own files. It is read where it
 * stands, straight after the project, whose name has no space: a title may name
 * a file too. `combineJourneys` anchors this to the start. The pattern is looked for
 * through the whole text, with `[^]` where `.` would stop at a line break: a title may
 * hold one, and the line's pattern may match only after it.
 */
const ownTests = ({ grep, testMatch }: ToolJourneys): string =>
  `(?=[^ ]+ (?:${testMatch.map(titled).join('|')}) )(?=[^]*?(?:${grep.source}))`

/**
 * Two unions would not do: a project has one `testMatch` and one `grep`, so a
 * Tool's pattern would also pick other Tools' tests from the files they share.
 */
export const combineJourneys = (lines: Array<ToolJourneys>): ToolJourneys => ({
  grep: new RegExp(`^(?:${lines.map(ownTests).join('|')})`),
  testMatch: [...new Set(lines.flatMap((line) => line.testMatch))],
})

export const PORTED = Object.keys(JOURNEYS) as Array<ToolRegistryKey>

/**
 * The journeys no port adds: the home page, navigation, the command palette, the
 * Settings switch, the dialog and toast journeys that open a dialog from the
 * dashboard, and a Tool's module failing to download (the app's failure screen;
 * the URL Parser is its subject).
 */
const APP_JOURNEYS: ToolJourneys = {
  grep: /Home Page|Navigation|Command palette|Dialog keyboard and focus|Switch keyboard and focus|Toast keyboard and focus journey|Toast over an open dialog|module fails to download/,
  testMatch: [
    'command-palette-focus.spec.ts',
    'dialog-focus.spec.ts',
    'platform/home.spec.ts',
    'platform/navigation.spec.ts',
    'switch-focus.spec.ts',
    'toast-focus.spec.ts',
    'tool-module-failure.spec.ts',
  ],
}

export const DIOXUS_JOURNEYS = combineJourneys([...Object.values(JOURNEYS), APP_JOURNEYS])
