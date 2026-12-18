import { expect, type Locator, type Page, test } from '@playwright/test'

import { DIOXUS_ONLY } from './parity/tags'
import { NO_HOME_REASON, parityHasHome } from './parity/tools'

/**
 * The toast primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §4), with toasts raised by a real Copy. It reads only
 * the DOM contract and checks only what any build of the toast owes. These
 * differ between builds on purpose (ADR-0034 §4 and §9), so it does not assert
 * them:
 * - with a dialog open, whether F8 reaches the toasts, and whether Escape closes
 *   the toast or the dialog first;
 * - whether Escape pressed elsewhere on the page dismisses the newest toast;
 * - hover pause: on the page the list takes no pointer, so neither build pauses
 *   on hover, while React's toasts over a modal do. The checks that wait for a
 *   toast to expire park the mouse away from it first.
 * - swipe: only a toast over a modal takes a pointer, so only there can one be
 *   dragged. A drag to the right dismisses it (Radix's swipe: more than 50 px,
 *   after 2 px for a mouse or 10 px for a finger); a shorter drag, or one to the
 *   left, leaves it. The pointer comes to rest over the list, which holds the
 *   toast's timer, so a toast that is still there well past its lifetime was not
 *   swiped, and one that is gone soon after the drag was (#394).
 *
 * Window blur and focus are dispatched from a script: headless Chromium never
 * moves window focus, so `document.hasFocus()` stays true even with another
 * page in front, and no real blur or focus event fires.
 *
 * On the page the Tool is Chmod Calculator: its Copy needs no input, and a
 * permission checkbox changes what it copies. Over a modal it is UUID
 * Generator, on the default dashboard, whose Copy also needs no input.
 */

const TOAST_TEXT = 'Copied to clipboard'

/** How long a check waits for a toast that is meant to expire, well past any build's lifetime. */
const EXPIRY_TIMEOUT = 10_000

const DIALOG = '[role="dialog"]'

// `includeHidden`: a toast is there, or removed, by its presence in the DOM, not by the accessible tree, which leaves out
// a toast under `aria-hidden` while it is still on the page (React hides the page outside a modal that way).
const region = (page: Page): Locator =>
  page.getByRole('region', { exact: true, includeHidden: true, name: 'Notifications (F8)' })
const list = (page: Page): Locator => region(page).getByRole('list', { includeHidden: true })
const toasts = (page: Page): Locator => list(page).getByRole('listitem', { includeHidden: true })

const pageCopy = (page: Page): Locator =>
  page.getByRole('button', { exact: true, name: 'Copy chmod command to clipboard' })

/** Somewhere the pointer rests on neither a toast nor a control. */
const parkMouse = (page: Page): Promise<void> => page.mouse.move(4, (page.viewportSize()?.height ?? 720) - 4)

/** Fires the window event a visitor fires by switching to another window and back (see the header). */
const fireWindowEvent = (page: Page, type: 'blur' | 'focus'): Promise<void> =>
  page.evaluate((eventType) => {
    window.dispatchEvent(new Event(eventType))
  }, type)

// Every duration below is read from `performance.now()`, which only moves forward: `Date.now()` steps back when the
// machine's clock is corrected (seen on a WSL2 host), and a toast's lifetime then comes out negative.

/** Polls often enough to time a toast's exit to a few tens of milliseconds; the default backoff waits up to a second. */
const FINE_POLL = { intervals: [25] }

/** Waits, polling finely, until no toast is left. */
const expectNoToasts = (page: Page, message: string): Promise<void> =>
  expect.poll(() => toasts(page).count(), { ...FINE_POLL, message, timeout: EXPIRY_TIMEOUT }).toBe(0)

/** Any node a screen reader may announce changes in; `recordAnnouncements` drops those `aria-live="off"` mutes. */
const LIVE_REGION = '[role="status"], [role="alert"], [role="log"], [aria-live="polite"], [aria-live="assertive"]'

/** The attribute on <html> that holds how many times the toast text has arrived in a live region so far. */
const ANNOUNCEMENTS = 'data-toast-announcements'

/**
 * Starts counting the times the toast text arrives in a live region a screen reader can reach: each time a copy of
 * the text appears in a live region node that did not hold it at the last look, so a node that clears and repeats
 * the text counts twice. A node that is `aria-hidden` or `hidden` (itself or an ancestor), or not rendered
 * (`display: none`, `visibility: hidden`), holds nothing; so does one that is not live, because the nearest
 * `aria-live` on it or an ancestor is `off`, which overrides the live behaviour its role implies. Inside a live
 * region node, text under an `aria-hidden` or `hidden` descendant, or one that is not rendered, is not read out
 * either, so it is not counted. React announces through a node it adds outside the notifications region and removes
 * a second later, so the count is kept by an observer rather than read once.
 */
const recordAnnouncements = (page: Page): Promise<void> =>
  page.evaluate(
    ({ attribute, selector, text }) => {
      const exposed = (node: Element): boolean =>
        node.closest('[aria-hidden="true"], [hidden]') === null && node.checkVisibility({ visibilityProperty: true })
      const live = (node: Element): boolean =>
        node.closest('[aria-live]')?.getAttribute('aria-live')?.trim().toLowerCase() !== 'off'
      // The text a screen reader can reach under a node: its text nodes, leaving out any hidden subtree. `display: none`
      // drops the whole subtree, but `visibility: hidden` only the text it holds, since a child can show itself again,
      // and `display: contents` has no box, which `checkVisibility()` takes for hidden.
      const exposedText = (node: Node): string => {
        if (node instanceof Text)
          return node.parentElement && getComputedStyle(node.parentElement).visibility === 'visible' ? node.data : ''
        if (!(node instanceof Element)) return ''
        const style = getComputedStyle(node)
        // `content-visibility: hidden` skips the contents of the element: no box, and nothing in the accessibility tree.
        if (node.matches('[aria-hidden="true"], [hidden]') || style.display === 'none') return ''
        if (style.contentVisibility === 'hidden') return ''
        return Array.from(node.childNodes, exposedText).join('')
      }
      // How many copies of the text each live region node held at the last look; a node gone or hidden holds none.
      let held = new Map<Element, number>()
      let arrivals = 0
      const scan = (): void => {
        const now = new Map<Element, number>()
        for (const node of document.querySelectorAll(selector)) {
          const times = exposed(node) && live(node) ? exposedText(node).split(text).length - 1 : 0
          arrivals += Math.max(0, times - (held.get(node) ?? 0))
          now.set(node, times)
        }
        held = now
        document.documentElement.setAttribute(attribute, String(arrivals))
      }
      // Attributes too, so hiding, showing, muting or unmuting a live region is looked at when it happens.
      new MutationObserver(scan).observe(document.body, {
        attributes: true,
        characterData: true,
        childList: true,
        subtree: true,
      })
      scan()
    },
    { attribute: ANNOUNCEMENTS, selector: LIVE_REGION, text: TOAST_TEXT },
  )

/** Copies once and waits for one more toast. */
const raiseToast = async (page: Page, copy: Locator): Promise<Locator> => {
  const before = await toasts(page).count()
  await copy.click()
  await expect(toasts(page)).toHaveCount(before + 1)
  return toasts(page).filter({ hasText: TOAST_TEXT }).last()
}

/**
 * Waits, polling finely, until `count` toasts are in the DOM, and returns the time it was seen. A toast is timed from
 * here, not from the click that raised it: the click returns before the clipboard write, and the toast is pushed
 * after that, so time from the click would count the wait for the write as part of the toast's life.
 */
const toastAppears = async (page: Page, count = 1): Promise<number> => {
  await expect.poll(() => toasts(page).count(), { ...FINE_POLL, message: 'the toast appears' }).toBe(count)
  return performance.now()
}

type Box = { height: number; width: number; x: number; y: number }

/** One look at a toast: how opaque it is painted, and where its top edge is. */
type Frame = { opacity: number; y: number }

/** Frames in a row an element must stay in one place, with nothing animating on it, to count as at rest. */
const REST_FRAMES = 5

/** The longest an element may take to come to rest before the check gives up. */
const REST_TIMEOUT = 10_000

/**
 * Waits for an element to come to rest, and returns its box. A toast slides in from 20 px above its place, fading in:
 * `toBeVisible` and a trial click return while it is still on its way, and its box is then somewhere between the
 * place it starts from and the place it rests (which is how a click aimed at "just beside" it can land above the
 * page). Playwright's own wait for a stable box, and a look a few milliseconds after another, can take two frames
 * that are late alike for rest, since a slide that has not begun yet looks the same in each. So the wait is inside
 * the page, frame by frame: the element's box must stay the same for `REST_FRAMES` frames in a row, and no animation
 * or transition of its own may be running or waiting to start.
 */
const atRest = (target: Locator): Promise<Box> =>
  target.evaluate(
    (element, { frames, timeout }) =>
      new Promise<Box>((resolve, reject) => {
        const started = performance.now()
        let previous = ''
        let still = 0
        const look = (): void => {
          if (!element.isConnected) return reject(new Error('the element left the page before it came to rest'))
          // The box is read first: it brings the style up to date, which starts a transition that is due, and
          // `getAnimations()` then lists it.
          const { height, width, x, y } = element.getBoundingClientRect()
          const key = [height, width, x, y].join()
          const animating = element.getAnimations().some((a) => a.pending || a.playState === 'running')
          still = key === previous && !animating ? still + 1 : 0
          previous = key
          if (still >= frames) return resolve({ height, width, x, y })
          if (performance.now() - started > timeout) return reject(new Error('the element did not come to rest'))
          requestAnimationFrame(look)
        }
        requestAnimationFrame(look)
      }),
    { frames: REST_FRAMES, timeout: REST_TIMEOUT },
  )

/**
 * Holds a toast's timer with a window blur, waits for it to come to rest, and returns its box. The toast lives 1.5 s,
 * and on a runner starved of CPU the frames `atRest` waits for can take that long: held, it cannot expire while it is
 * measured. The blur is fired twice, as a second one does nothing in either build. The first goes out as soon as the
 * toast is in the DOM, but React hears a window blur only once a toast is mounted and its effects have run, and being
 * in the DOM does not show that; the second goes out once the toast has come to rest, which is long after, and holds it
 * if the first was missed. Window focus lets it go.
 */
const holdAtRest = async (page: Page, toast: Locator): Promise<Box> => {
  await expect(toast).toBeVisible()
  await fireWindowEvent(page, 'blur')
  const box = await atRest(toast)
  await fireWindowEvent(page, 'blur')
  return box
}

/** Raises one toast with the pointer parked, and returns how long it stayed in the DOM, from when it appeared. */
const measureLifetime = async (page: Page): Promise<number> => {
  await pageCopy(page).click()
  await parkMouse(page)
  const appeared = await toastAppears(page)
  await expectNoToasts(page, 'an untouched toast leaves on its own')
  return performance.now() - appeared
}

test.describe('Toast keyboard and focus journey (on the page: Chmod Calculator)', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/chmod-calculator')
    await expect(pageCopy(page)).toBeVisible({ timeout: 15_000 })
    await expect(toasts(page)).toHaveCount(0)
  })

  test('a toast is announced once: its text sits in exactly one node, and in one live region once', async ({
    page,
  }) => {
    await recordAnnouncements(page)
    await raiseToast(page, pageCopy(page))
    await expect(page.getByText(TOAST_TEXT, { exact: true })).toHaveCount(1)
    await expect(region(page)).toBeAttached()
    await expect(page.locator('html'), 'the text reaches a live region').not.toHaveAttribute(ANNOUNCEMENTS, '0')

    await parkMouse(page)
    await expectNoToasts(page, 'the toast leaves on its own')
    await expect(page.locator('html'), 'the text reached a live region exactly once').toHaveAttribute(
      ANNOUNCEMENTS,
      '1',
    )
  })

  test('a toast leaves the page on its own after its lifetime', async ({ page }) => {
    await measureLifetime(page)
    await expect(page.getByText(TOAST_TEXT, { exact: true }), 'no copy of the text is left behind').toHaveCount(0)
  })

  test('F8 moves focus to the list in the notifications region', async ({ page }) => {
    await raiseToast(page, pageCopy(page))
    await expect(pageCopy(page), 'focus starts on the Copy button').toBeFocused()
    await page.keyboard.press('F8')
    await expect(list(page)).toBeFocused()
  })

  test('F8 with nothing focused moves focus to the list in the notifications region', async ({ page }) => {
    await raiseToast(page, pageCopy(page))
    // A click on a spot with no control in it leaves focus on <body>.
    await page.mouse.click(4, (page.viewportSize()?.height ?? 720) - 4)
    await expect(page.locator('body'), 'nothing is focused').toBeFocused()
    await page.keyboard.press('F8')
    await expect(list(page)).toBeFocused()
  })

  test('Tab from the list moves to the newest toast, then to the older one', async ({ page }) => {
    const older = await (await raiseToast(page, pageCopy(page))).elementHandle()
    // A different permission set makes the second Copy a second toast, whatever a build does with repeats.
    await page.getByRole('checkbox', { exact: true, name: 'owner write permission' }).click()
    await raiseToast(page, pageCopy(page))
    expect(older, 'the older toast is still in the DOM').not.toBeNull()

    await page.keyboard.press('F8')
    await expect(list(page)).toBeFocused()

    await page.keyboard.press('Tab')
    await expect(page.locator(':focus'), 'Tab lands on a toast').toHaveRole('listitem')
    expect(
      await older!.evaluate((el) => el === document.activeElement),
      'the first Tab lands on the newest toast',
    ).toBe(false)

    await page.keyboard.press('Tab')
    expect(
      await older!.evaluate((el) => el === document.activeElement),
      'the second Tab lands on the older toast',
    ).toBe(true)
  })

  test('a focused toast does not expire, and does once focus leaves it', async ({ page }) => {
    const lifetime = await measureLifetime(page)

    const toast = await raiseToast(page, pageCopy(page))
    await page.keyboard.press('F8')
    await page.keyboard.press('Tab')
    await expect(toast).toBeFocused()

    // Proving a toast stays needs time to pass: twice the lifetime just measured, so it holds for any build's timer.
    await page.waitForTimeout(2 * lifetime)
    await expect(toast, 'the focused toast is still there after twice its lifetime').toBeVisible()

    await pageCopy(page).focus()
    const left = performance.now()
    await expect(toast, 'focus has left the toast').not.toBeFocused()
    // A dismissed toast stays in the DOM while it animates out, so only the lower bound below tells a resumed timer
    // from a dismissal.
    await expect(toasts(page), 'the toast is still there right after focus leaves it').toHaveCount(1)
    await expectNoToasts(page, 'the toast expires once focus has left it')
    expect(
      performance.now() - left,
      'focus leaving resumed the timer rather than dismissing the toast',
    ).toBeGreaterThan(lifetime / 4)
  })

  test('window blur pauses a toast, and window focus resumes it with the time it had left', async ({ page }) => {
    const lifetime = await measureLifetime(page)

    await pageCopy(page).click()
    await parkMouse(page)
    const raised = await toastAppears(page)
    // Blur about halfway through the toast's life, so what is left is clearly shorter than a whole lifetime.
    await page.waitForTimeout(Math.max(0, lifetime / 2 - (performance.now() - raised)))
    await fireWindowEvent(page, 'blur')

    // Proving a toast stays needs time to pass, as above.
    await page.waitForTimeout(2 * lifetime)
    await expect(toasts(page), 'the toast is still there while the window is blurred').toHaveCount(1)

    await fireWindowEvent(page, 'focus')
    const resumed = performance.now()
    // A dismissed toast stays in the DOM while it animates out, so only the lower bound below tells a resumed timer
    // from a dismissal.
    await expect(toasts(page), 'the toast is still there right after window focus').toHaveCount(1)
    await expectNoToasts(page, 'the toast expires once the window has focus again')
    const left = performance.now() - resumed
    expect(left, 'window focus resumed the timer rather than dismissing the toast').toBeGreaterThan(lifetime / 4)
    expect(left, 'the timer resumed with the time it had left, not a whole new lifetime').toBeLessThan(0.8 * lifetime)
  })

  // What `main` does today: window focus restarts every timer, even one whose toast still has focus. A build that
  // keeps a focused toast paused here differs from React, and must change this check through docs/ux/parity.md.
  test('window focus resumes the timers even while a toast has focus', async ({ page }) => {
    const lifetime = await measureLifetime(page)

    const toast = await raiseToast(page, pageCopy(page))
    await parkMouse(page)
    await page.keyboard.press('F8')
    await page.keyboard.press('Tab')
    await expect(toast).toBeFocused()

    await fireWindowEvent(page, 'blur')
    await expect(toast, 'the toast keeps focus through window blur').toBeFocused()
    await fireWindowEvent(page, 'focus')
    const resumed = performance.now()
    await expect(toast, 'the toast keeps focus through window focus').toBeFocused()
    await expect(toasts(page), 'the toast is still there right after window focus').toHaveCount(1)
    await expectNoToasts(page, 'the focused toast expires after a window blur and focus')
    expect(
      performance.now() - resumed,
      'window focus resumed the timer rather than dismissing the toast',
    ).toBeGreaterThan(lifetime / 4)
  })

  test('Escape on a focused toast removes it, and focus moves to the list', async ({ page }) => {
    const toast = await raiseToast(page, pageCopy(page))
    await page.keyboard.press('F8')
    await page.keyboard.press('Tab')
    await expect(toast).toBeFocused()

    await page.keyboard.press('Escape')
    await expect(toasts(page)).toHaveCount(0)
    await expect(list(page)).toBeFocused()
  })
})

test.describe('Toast over an open dialog (UUID Generator)', () => {
  // The dialog opens from the UUID Generator tile on the dashboard.
  test.skip(!parityHasHome(), NO_HOME_REASON)

  const dialogCopy = (dialog: Locator): Locator =>
    dialog.getByRole('button', { exact: true, name: 'Copy all UUIDs to clipboard' })

  const openDialog = async (page: Page): Promise<Locator> => {
    await page.goto('/')
    const trigger = page.getByRole('button', { exact: true, name: 'Generate' })
    await expect(trigger).toBeVisible({ timeout: 15_000 })
    await trigger.click()
    const dialog = page.locator(DIALOG)
    await expect(dialog).toBeVisible()
    await expect(dialogCopy(dialog)).toBeEnabled()
    return dialog
  }

  // React marks the page outside a modal `aria-hidden`, so the role queries there must include hidden nodes.
  const dialogToast = (page: Page): Locator =>
    page
      .getByRole('region', { exact: true, includeHidden: true, name: 'Notifications (F8)' })
      .getByRole('listitem', { includeHidden: true })
      .filter({ hasText: TOAST_TEXT })

  /**
   * Starts looking at the toast on every frame, wherever the list draws it. A frame is its opacity as it is painted:
   * the product of its own and its ancestors', up to the element in the top layer if it has one, since the top layer
   * is drawn as a child of the root and what is above it does not reach it. And its top edge. `stop` ends the look and
   * returns the frames.
   */
  const watchToast = (page: Page): Promise<void> =>
    page.evaluate((text) => {
      const frames: Array<Frame> = []
      let watching = true
      const painted = (element: Element): number => {
        let opacity = 1
        for (let node: Element | null = element; node !== null; node = node.parentElement) {
          opacity *= Number(getComputedStyle(node).opacity)
          if (node.matches(':popover-open')) break
        }
        return opacity
      }
      const look = (): void => {
        const toast = Array.from(document.querySelectorAll('[role="region"] li')).find((li) =>
          li.textContent?.includes(text),
        )
        if (toast) frames.push({ opacity: painted(toast), y: toast.getBoundingClientRect().y })
        if (watching) requestAnimationFrame(look)
      }
      requestAnimationFrame(look)
      Object.assign(window, {
        stopWatchingToast: (): Array<Frame> => {
          watching = false
          return frames
        },
      })
    }, TOAST_TEXT)

  const stopWatching = (page: Page): Promise<Array<Frame>> =>
    page.evaluate(() => (window as unknown as { stopWatchingToast: () => Array<Frame> }).stopWatchingToast())

  // #348: a dialog fades, scales and shifts as it leaves, and a toast inside it went with it for those 200 ms.
  test('a toast stays solid and still while the dialog around it closes', { tag: DIOXUS_ONLY }, async ({ page }) => {
    const dialog = await openDialog(page)
    await dialogCopy(dialog).click()
    // Held, so it cannot expire while the dialog goes.
    const rest = await holdAtRest(page, dialogToast(page))
    await watchToast(page)
    await page.keyboard.press('Escape')
    await expect(page.locator(DIALOG), 'the dialog closes').toHaveCount(0)
    // The toast is on the page now, and has had time to show anything it was going to.
    await expect(toasts(page), 'the toast is still showing on the page').toHaveCount(1)
    await page.waitForTimeout(300)
    const frames = await stopWatching(page)

    expect(frames.length, 'the toast was looked at through the exit').toBeGreaterThan(10)
    expect(
      frames.filter((frame) => frame.opacity !== 1),
      'the toast is solid in every frame',
    ).toEqual([])
    expect(
      frames.filter((frame) => frame.y !== rest.y),
      `the toast stays ${rest.y} px from the top in every frame`,
    ).toEqual([])
  })

  /** Where the toast rests with no cutout (`flush`) and with a top cutout of 59 px (`top`), in each layout. */
  const LAYOUTS = [
    { flush: 8, top: 59 + 8 },
    { flush: 48 + 8, top: 59 + 48 + 8 },
  ]

  // A ux-improvement (#354): React reads no inset. The override is Chromium's (CDP).
  test(
    'the list keeps clear of a display cutout, and does not move without one',
    { tag: DIOXUS_ONLY },
    async ({ browserName, page }) => {
      test.skip(browserName !== 'chromium', 'Emulation.setSafeAreaInsetsOverride is Chromium only')
      const cdp = await page.context().newCDPSession(page)
      const insets = async (top: number, left: number, right: number): Promise<void> => {
        await cdp.send('Emulation.setSafeAreaInsetsOverride', { insets: { bottom: 0, left, right, top } })
      }
      // Where the toast comes to rest. Its entry slides it in from 20 px above its place (`starting:-translate-y-5`),
      // so two equal reads a little apart prove nothing: both can fall before the slide has begun, on a starved
      // runner, and then both hold the start (8 - 20 = -12). `holdAtRest` waits for the frames, and for no animation
      // or transition left on the toast, and holds its timer so it cannot expire while it is measured.
      const toast = async (): Promise<Box> => {
        const dialog = await openDialog(page)
        await dialogCopy(dialog).click()
        return holdAtRest(page, dialogToast(page))
      }

      await insets(0, 0, 0)
      const flush = await toast()
      // Two layouts, for the move of the list below the header (`--header-height`, 48 px with no
      // cutout): the list at the top of the screen, and the list below the header. Each is exact, and all three reads
      // below must be in the one the first read was in. The step that lands the header margin narrows this to the
      // second.
      const layout = LAYOUTS.find((candidate) => candidate.flush === flush.y)
      expect(
        layout,
        `with no cutout the toast sits 8 px from the top, or 8 px below the 48 px header (it sits ${flush.y} px)`,
      ).toBeDefined()

      await insets(59, 0, 0)
      await page.reload()
      const top = await toast()
      expect(top.y, 'a top cutout of 59 px moves it below the cutout, and the header with it').toBe(layout?.top)
      expect(top.x, 'and does not move it sideways').toBe(flush.x)

      await insets(0, 59, 0)
      await page.reload()
      const left = await toast()
      expect(left.x + left.width / 2, 'a left cutout centres it in the safe area').toBeCloseTo(
        (59 + (page.viewportSize()?.width ?? 0)) / 2,
        0,
      )
    },
  )

  test('a toast leaves on its own after its lifetime, and the dialog stays open', async ({ page }) => {
    const dialog = await openDialog(page)
    await recordAnnouncements(page)
    await dialogCopy(dialog).click()
    await parkMouse(page)
    await expect(page.getByText(TOAST_TEXT, { exact: true }), 'the toast text sits in exactly one node').toHaveCount(1)
    await expect(dialogToast(page), 'the toast is in the notifications region').toHaveCount(1)
    await expect(dialogToast(page), 'the toast leaves on its own').toHaveCount(0, { timeout: EXPIRY_TIMEOUT })
    await expect(dialog).toBeVisible()
    await expect(page.locator('html'), 'the text reached a live region exactly once').toHaveAttribute(
      ANNOUNCEMENTS,
      '1',
    )
  })

  test('clicking the toast keeps the dialog open and focus put; a click just beside it reaches the backdrop', async ({
    page,
  }) => {
    const dialog = await openDialog(page)
    const copy = dialogCopy(dialog)
    await recordAnnouncements(page)
    await copy.click()
    const toast = dialogToast(page)
    await expect(toast).toBeVisible()
    const focusedBefore = await page.evaluateHandle(() => document.activeElement)

    // The click is aimed at where the toast rests, not at where it is while it slides in. It fails if anything else
    // would take the click.
    await holdAtRest(page, toast)
    await toast.click()
    await fireWindowEvent(page, 'focus')
    // A closing dialog stays in the DOM while it animates out: wait for the toast to leave, which takes longer,
    // before checking that the dialog is still there.
    await parkMouse(page)
    await expect(toast).toHaveCount(0, { timeout: EXPIRY_TIMEOUT })
    await expect(dialog, 'the dialog stays open').toBeVisible()
    expect(
      await focusedBefore.evaluate((el) => el === document.activeElement),
      'focus has not moved since the toast was clicked',
    ).toBe(true)
    await expect(page.locator('html'), 'the first toast reached a live region exactly once').toHaveAttribute(
      ANNOUNCEMENTS,
      '1',
    )

    await copy.click()
    // Held, so it cannot expire before the click beside it, however late the checks run, and read where it rests: it
    // slides in, and the dialog it sits in may still be settling.
    const toastBox = await holdAtRest(page, toast)
    const dialogBox = await atRest(dialog)
    await toast.click({ trial: true })
    await expect(page.locator('html'), 'the second toast reached a live region exactly once').toHaveAttribute(
      ANNOUNCEMENTS,
      '2',
    )
    // Level with the toast, in the strip of backdrop to the left of the dialog: the list reaches across the whole
    // width, so it is under the toast's row, and only the backdrop is there. (Below the header the toast is inside the
    // dialog's height, so a point beside it and above the dialog does not exist; this one is there in both layouts.)
    const beside = { x: dialogBox.x / 2, y: toastBox.y + 4 }
    expect(beside.x, 'the point is left of the dialog').toBeLessThan(dialogBox.x)
    expect(beside.x, 'the point is on the page').toBeGreaterThan(0)
    expect(beside.y, 'the point is level with the toast').toBeGreaterThanOrEqual(toastBox.y)
    expect(beside.y, 'the point is level with the toast').toBeLessThanOrEqual(toastBox.y + toastBox.height)

    await expect(toast, 'the toast is still there when the click beside it lands').toHaveCount(1)
    await page.mouse.click(beside.x, beside.y)
    await expect(page.locator(DIALOG), 'the backdrop took the click and closed the dialog').toHaveCount(0)
    // A late copy of the text, after the toast has gone, would be a third announcement: count again once it has left.
    await fireWindowEvent(page, 'focus')
    await parkMouse(page)
    await expect(toast, 'the second toast leaves').toHaveCount(0, { timeout: EXPIRY_TIMEOUT })
    await expect(
      page.locator('html'),
      'the second toast reached a live region exactly once, and nothing after it',
    ).toHaveAttribute(ANNOUNCEMENTS, '2')
  })

  /** A toast's lifetime is 1.5 s: after this, a toast nothing is holding is gone. */
  const WELL_PAST_LIFETIME = 2_500

  /** Raises a toast over the open dialog and returns it with its box and the middle of it, once it has come to rest. */
  const raise = async (page: Page, dialog: Locator): Promise<{ box: Box; toast: Locator; x: number; y: number }> => {
    await dialogCopy(dialog).click()
    const toast = dialogToast(page)
    const box = await atRest(toast)
    return { box, toast, x: box.x + box.width / 2, y: box.y + box.height / 2 }
  }

  /** Presses on the toast's middle, moves `dx` px to the right (left if negative) in five steps, and lets go. */
  const dragWithMouse = async (page: Page, from: { x: number; y: number }, dx: number): Promise<void> => {
    await page.mouse.move(from.x, from.y)
    await page.mouse.down()
    await page.mouse.move(from.x + dx, from.y, { steps: 5 })
    await page.mouse.up()
  }

  test('a drag of 80 px to the right on the toast dismisses it, and the dialog stays open', async ({ page }) => {
    const dialog = await openDialog(page)
    const { toast, x, y } = await raise(page, dialog)

    await dragWithMouse(page, { x, y }, 80)
    // The pointer rests over the list, which holds the timer: only a swipe takes the toast away now.
    await expect(toast, 'the swipe dismissed the toast').toHaveCount(0, { timeout: 1_500 })
    await expect(dialog, 'the dialog stays open').toBeVisible()
  })

  test('a drag that ends well outside the toast dismisses it all the same, since the toast holds the pointer', async ({
    page,
  }) => {
    const dialog = await openDialog(page)
    const { box, toast, x, y } = await raise(page, dialog)
    // Holds the toast's timer from here, and the pointer leaving the list resumes it with its whole time left: a toast
    // that is gone within 700 ms of the release was swiped, however late the drag started.
    await fireWindowEvent(page, 'blur')

    // Ends over the backdrop, past the toast's edge: only a toast that holds the pointer hears it go up there.
    await dragWithMouse(page, { x, y }, box.width / 2 + 150)
    await expect(toast, 'the swipe dismissed the toast').toHaveCount(0, { timeout: 700 })
    await expect(dialog, 'the release did not reach the backdrop').toBeVisible()
  })

  test('a drag of 30 px to the right, or 80 px to the left, leaves the toast', async ({ page }) => {
    const dialog = await openDialog(page)
    const { toast, x, y } = await raise(page, dialog)

    await dragWithMouse(page, { x, y }, 30)
    await dragWithMouse(page, { x, y }, -80)
    // Past its lifetime: still there, since the pointer over the list holds it, and neither drag took it away.
    await page.waitForTimeout(WELL_PAST_LIFETIME)
    await expect(toast, 'neither drag dismissed the toast').toHaveCount(1)
    await expect(dialog).toBeVisible()
    await parkMouse(page)
    await expect(toast, 'the toast goes on its own once the pointer leaves').toHaveCount(0, {
      timeout: EXPIRY_TIMEOUT,
    })
  })

  test('a finger dragged 80 px to the right on the toast dismisses it, and nothing scrolls', async ({ page }) => {
    const dialog = await openDialog(page)
    const { toast, x, y } = await raise(page, dialog)
    // Every scroll position on the page, across and down: the window's, and the dashboard's and the dialog's, which
    // scroll inside it.
    const scrolled = (): Promise<number> =>
      page.evaluate(
        () =>
          window.scrollX +
          window.scrollY +
          [...document.querySelectorAll('*')].reduce((sum, node) => sum + node.scrollLeft + node.scrollTop, 0),
      )
    const scrollBefore = await scrolled()
    // Holds the toast's timer from here whatever the gesture does, however late it starts: the finger lifting
    // resumes it with its whole time left, so a toast that is gone within 700 ms of that was swiped.
    await fireWindowEvent(page, 'blur')

    const touch = await page.context().newCDPSession(page)
    await touch.send('Input.dispatchTouchEvent', { touchPoints: [{ x, y }], type: 'touchStart' })
    for (let step = 1; step <= 5; step++) {
      // Down as well as to the right, which a pan would scroll: the toast takes no gesture from the browser.
      await touch.send('Input.dispatchTouchEvent', {
        touchPoints: [{ x: x + 16 * step, y: y + 6 * step }],
        type: 'touchMove',
      })
    }
    await touch.send('Input.dispatchTouchEvent', { touchPoints: [], type: 'touchEnd' })

    await expect(toast, 'the swipe dismissed the toast').toHaveCount(0, { timeout: 700 })
    await expect(dialog, 'the dialog stays open').toBeVisible()
    expect(await scrolled(), 'nothing scrolled').toBe(scrollBefore)
  })
})
