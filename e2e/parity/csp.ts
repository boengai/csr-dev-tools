// The CSP fixture (docs/quality/gates.md → "CSP"), for the Dioxus project only.
// playwright.dioxus.config.ts maps `@playwright/test` here (e2e/tsconfig.dioxus.json),
// so every spec it runs, the unchanged React journeys included, gets this `test`.
// It imports the real module by path: the alias would send `@playwright/test` back here.
// That path has no declarations of its own, so its types are taken from `@playwright/test`,
// which is only a type import here and so is never resolved at run time.
// @ts-expect-error TS7016: typed through the cast below.
import * as playwright from '../../node_modules/@playwright/test/index.mjs'

// @ts-expect-error TS7016: the specs' types come from `@playwright/test` itself.
export * from '../../node_modules/@playwright/test/index.mjs'

const { expect, test: base } = playwright as typeof import('@playwright/test')

/** Each violation a page reported: its directive and what it blocked. */
type Violations = Array<string>

type BrowserContext = import('@playwright/test').BrowserContext

/**
 * Waits for the reports each open page has already sent: one round trip per page, which
 * the protocol delivers after the binding calls the page made before it. A closed page
 * has nothing left to send.
 */
const flush = (contexts: Array<BrowserContext>): Promise<unknown> =>
  Promise.all(
    contexts.flatMap((context) => context.pages()).map((page) => page.evaluate(() => undefined).catch(() => undefined)),
  )

/**
 * Reports every `securitypolicyviolation` on the context's pages into `seen`, and every one
 * a worker of those pages raises. A worker's fires on the worker, not the page, so the
 * page cannot listen for it: crates/gates/scripts/serve-dioxus.mjs puts a listener in front
 * of each script a worker asks for, which tells the pages over this channel. It is the same
 * browser context, so a worker's violations reach its own test's pages and no other test's.
 */
const watch = async (context: BrowserContext, seen: Violations): Promise<void> => {
  await context.exposeBinding('__reportCspViolation', (_source, violation: string) => {
    seen.push(violation)
  })
  await context.addInitScript(() => {
    const report = (violation: string) =>
      (window as unknown as { __reportCspViolation: (v: string) => void }).__reportCspViolation(violation)
    document.addEventListener('securitypolicyviolation', (event) => {
      report(`${event.effectiveDirective} blocked ${event.blockedURI || 'inline'} on ${event.documentURI}`)
    })
    new BroadcastChannel('__cspViolation').addEventListener('message', (event) => report(String(event.data)))
  })
}

export const test = base.extend<{ cspViolations: Violations }>({
  // Auto: it runs for every test, on every page of the test's own context and of any
  // context the test opens itself (`browser.newContext`, `browser.newPage`), as the
  // screenshot tests do. A worker's violations are reported by the server's listener.
  cspViolations: [
    async ({ browser, context }, use) => {
      const seen: Violations = []
      const watched = [context]
      await watch(context, seen)
      const { newContext, newPage } = browser
      browser.newContext = async (options) => {
        const opened = await newContext.call(browser, options)
        watched.push(opened)
        await watch(opened, seen)
        return opened
      }
      browser.newPage = async (options) => {
        const opened = await newContext.call(browser, options)
        watched.push(opened)
        await watch(opened, seen)
        // As with Playwright's own `newPage`, closing the page closes its context.
        const page = await opened.newPage()
        page.once('close', () => void opened.close())
        return page
      }
      // `use` resolves once the test ends, passed or failed.
      await use(seen)
      Object.assign(browser, { newContext, newPage })
      await flush(watched)
      expect(seen, 'securitypolicyviolation events under the post-migration CSP').toEqual([])
    },
    { auto: true },
  ],
})
