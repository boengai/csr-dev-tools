import type { Page } from '@playwright/test'
import { expect, test } from '@playwright/test'

import { copyButton, toast } from './helpers/selectors'

// Helper to set Monaco editor content via its global API. The build sets
// `window.monaco` itself (`MonacoEnvironment.globalAPI`), so a missing global is
// a failure to see, not a reason to do nothing: a blocked script (a CSP, say)
// would otherwise leave every test below waiting on text that never comes.
async function setTsEditorContent(page: Page, code: string) {
  await page.evaluate((content) => {
    const m = (window as unknown as Record<string, unknown>).monaco as
      | { editor: { getModels: () => Array<{ setValue: (v: string) => void }> } }
      | undefined
    if (!m) throw new Error('window.monaco is not set: Monaco did not expose its global API')
    // First model is the TypeScript editor (created first)
    const model = m.editor.getModels()[0]
    if (!model) throw new Error('Monaco has no model: the TypeScript editor was not made')
    model.setValue(content)
  }, code)
}

// The status region that lists the diagnostics (not Monaco's own role="alert" elements)
const errorListSelector = '[role="status"][aria-live="polite"]'

test.describe('TypeScript Playground', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/typescript-playground')
    await expect(page.locator('.monaco-editor').first()).toBeVisible({ timeout: 15000 })
    // Wait for Monaco to fully initialize including TypeScript worker
    await page.waitForTimeout(2000)
  })

  test('renders tool with title and description', async ({ page }) => {
    await expect(page.getByRole('heading', { name: 'TypeScript Playground' })).toBeVisible()
    await expect(page.getByText('Write TypeScript with real-time type checking', { exact: false })).toBeVisible()
  })

  test('Monaco Editor loads with loading skeleton disappearing (AC #1)', async ({ page }) => {
    const editors = page.locator('.monaco-editor')
    await expect(editors.first()).toBeVisible()
    await expect(editors.nth(1)).toBeVisible()
  })

  test('default sample code is present on load with JS output generated (AC #2, #3)', async ({ page }) => {
    // The JS output editor should have transpiled content. Use a web-first
    // assertion that polls for the transpiled text instead of a fixed sleep —
    // Monaco's transpilation timing varies with worker startup load.
    const jsViewLines = page.locator('[aria-label="JavaScript output (read-only)"] .view-lines')
    await expect(jsViewLines).toBeVisible({ timeout: 10000 })
    await expect(jsViewLines).toContainText('greet', { timeout: 10000 })
  })

  test('type valid TypeScript → JS output shows transpiled JavaScript (AC #3)', async ({ page }) => {
    // Set TS editor content via Monaco API
    await setTsEditorContent(page, 'const x: number = 42')

    // Wait for debounced transpilation
    await page.waitForTimeout(2000)

    // Check the JS output contains the transpiled code (type annotation stripped)
    const jsViewLines = page.locator('[aria-label="JavaScript output (read-only)"] .view-lines')
    await expect(jsViewLines).toContainText('x = 42', { timeout: 10000 })
  })

  test('transpiled JS keeps modern syntax instead of downleveling to ES5', async ({ page }) => {
    await setTsEditorContent(page, 'const y = (a: number) => a * 2')

    const jsViewLines = page.locator('[aria-label="JavaScript output (read-only)"] .view-lines')
    await expect(jsViewLines).toContainText('const y = (a) => a * 2', { timeout: 10000 })
    await expect(jsViewLines).not.toContainText('var y')
    await expect(jsViewLines).not.toContainText('function')
  })

  test('TypeScript with type error → error list shows error with line number (AC #4)', async ({ page }) => {
    // Set code with type error
    await setTsEditorContent(page, 'const x: number = "hello"')

    // Wait for validation to fire
    const errorList = page.locator(errorListSelector)
    await expect(errorList).toContainText('Line', { timeout: 15000 })
  })

  test('click CopyButton → transpiled JS is copied to clipboard (AC #5)', async ({ page }) => {
    // Wait for initial transpilation
    await page.waitForTimeout(2000)

    await copyButton.byLabel(page, 'JS').click()
    await expect(toast.copied(page)).toBeVisible({ timeout: 5000 })
  })

  test('type valid code after error code → error list clears (AC #4)', async ({ page }) => {
    // Set code with error
    await setTsEditorContent(page, 'const x: number = "hello"')

    const errorList = page.locator(errorListSelector)
    await expect(errorList).toContainText('Line', { timeout: 15000 })

    // Fix the error
    await setTsEditorContent(page, 'const x: number = 42')

    await expect(errorList).toContainText('No errors', { timeout: 15000 })
  })

  test('mobile viewport (375px) responsiveness — editors stack vertically', async ({ page }) => {
    await page.setViewportSize({ height: 812, width: 375 })

    const tsEditor = page.locator('[aria-label="TypeScript code editor"]')
    const jsEditor = page.locator('[aria-label="JavaScript output (read-only)"]')

    await expect(tsEditor).toBeVisible()
    await expect(jsEditor).toBeVisible()

    const tsBounds = await tsEditor.boundingBox()
    const jsBounds = await jsEditor.boundingBox()

    expect(tsBounds).toBeTruthy()
    expect(jsBounds).toBeTruthy()

    if (tsBounds && jsBounds) {
      expect(jsBounds.y).toBeGreaterThan(tsBounds.y)
    }
  })
})

test.describe('TypeScript Playground: Monaco cannot load', () => {
  test('says so in one alert instead of loading for ever (#863)', async ({ page }) => {
    const pageErrors: Array<string> = []
    page.on('pageerror', (err) => pageErrors.push(err.message))
    // React loads Monaco from the CDN; the Dioxus build self-hosts it as a
    // bridge-monaco-<hash>.js file. Block both, so one journey holds for each.
    await page.route('https://cdn.jsdelivr.net/**', (route) => route.abort())
    await page.route(/bridge-monaco[^/]*\.js/, (route) => route.abort())

    await page.goto('/tools/typescript-playground')

    const alert = page.getByRole('alert').filter({ hasText: 'could not be loaded' })
    await expect(alert).toBeVisible({ timeout: 15000 })
    await expect(page.getByText('Loading editor...')).toHaveCount(0)
    await expect(page.getByText('No errors')).toHaveCount(0)
    // @monaco-editor/loader leaves one unhandled rejection of the failed load
    // (the script's error Event, not an Error) per `loader.init()` call: the
    // two editors make theirs whatever this page does. Anything else is ours.
    expect(pageErrors.filter((message) => message !== 'Event')).toEqual([])
  })
})
