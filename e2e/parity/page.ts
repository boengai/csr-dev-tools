import { devices, expect, type Page } from '@playwright/test'

/** How long a Tool may take to appear once its page loads. */
export const TOOL_TIMEOUT = 15_000

// The loading indicators are Noto emoji images (`NotoEmoji`, crates/ui/src/components/noto_emoji.rs), with the
// emoji's name as the `alt`. Since #1204 they are files of the site; a build from before it loads Google's. Both are
// accepted until the first is the only one the base branch has.
/**
 * Where the Noto emoji come from: a hashed `asset!()` of the site, `/assets/<name>-dxh<hash>.WEBP`, or (before #1204)
 * `https://fonts.gstatic.com/s/e/notoemoji/latest/<code point>/512.webp` or `.gif`.
 */
export const NOTO_EMOJI_FILES =
  /(?:\/assets\/(?:flying-saucer|robot|thinking-face)-dxh[0-9a-f]+\.WEBP|^https:\/\/fonts\.gstatic\.com\/s\/e\/notoemoji\/latest\/(?:1f6f8|1f916|1f914)\/512\.(?:webp|gif))$/
/** The flying saucer: shows until the page, or the Tool on its route, is ready. */
export const TOOL_LOADING_EMOJI = 'flying-saucer'
/** The robot: shows in a dashboard widget until its Tool fills it. */
export const WIDGET_LOADING_EMOJI = 'robot'
export const TOOL_LOADING = `img[alt="${TOOL_LOADING_EMOJI}"]`
export const WIDGET_LOADING = `img[alt="${WIDGET_LOADING_EMOJI}"]`

/** A device's options for `test.use` or `browser.newContext`, which take no browser type. */
export const deviceOptions = (name: string) => {
  const { defaultBrowserType: _browser, ...options } = devices[name]!
  return options
}

/**
 * Waits until the page has stopped arriving: the flying-saucer loading
 * indicator is gone, nothing is still fading or sliding in (cards and the
 * dialog animate opacity and scale on mount), and no loading skeleton or
 * spinner is still pulsing. axe reads colours through opacity, and a
 * screenshot taken mid-fade is not evidence of anything.
 */
export const settle = async (page: Page): Promise<void> => {
  await expect(page.locator(TOOL_LOADING), 'the loading indicator is gone').toHaveCount(0, { timeout: TOOL_TIMEOUT })
  // Two frames, so an animation that starts on mount exists before it is sampled.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))))
  // No animation still running, endless ones included: an endless one is a loading skeleton or
  // spinner (an editor still loading), not the settled page. A focused field's blinking caret, a
  // few pixels wide, is the one endless animation a settled page keeps.
  await page.waitForFunction(
    () =>
      document.getAnimations().every((a) => {
        if (a.playState !== 'running') return true
        const target = (a.effect as KeyframeEffect | null)?.target
        return target instanceof Element && target.getBoundingClientRect().width <= 4
      }),
    undefined,
    { timeout: TOOL_TIMEOUT },
  )
  await expect
    .poll(() =>
      page
        .locator('article, [role="dialog"]')
        .evaluateAll((surfaces) => surfaces.every((s) => getComputedStyle(s).opacity === '1')),
    )
    .toBe(true)
}
