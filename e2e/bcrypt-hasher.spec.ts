import { expect, test } from '@playwright/test'

import { card, codeInput, copyButton, toast } from './helpers/selectors'

test.describe('Bcrypt Hasher', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/bcrypt-hasher')
    await expect(page.getByRole('tab', { name: 'hash' })).toBeVisible({ timeout: 5000 })
  })

  test('renders tool with title and description', async ({ page }) => {
    await expect(card.title(page, 'Bcrypt Hasher')).toBeVisible()
    await expect(
      page.getByText(
        'Hash passwords with bcrypt and verify plaintext against bcrypt hashes. Adjust cost factor, view hash breakdown, and track elapsed time.',
      ),
    ).toBeVisible()
  })

  test('enter password, click Hash → bcrypt hash displayed ($2b$ prefix, 60 chars)', async ({ page }) => {
    await page.getByPlaceholder('Enter password to hash...').fill('testpassword')
    await page.getByRole('button', { name: 'Hash Password' }).click()

    const hashOutput = page.locator('[aria-live="polite"]').first().locator('.font-mono').first()
    await expect(hashOutput).toBeVisible({ timeout: 15000 })
    const hashText = await hashOutput.textContent()
    expect(hashText).toMatch(/^\$2b\$10\$.{53}$/)
    expect(hashText).toHaveLength(60)
  })

  test('hash with different cost factor (4) → hash generated with correct rounds', async ({ page }) => {
    await page.getByPlaceholder('Enter password to hash...').fill('testpassword')

    // Change cost factor to 4
    await page.getByRole('combobox').click()
    await page.getByRole('option', { name: '4 (fast)' }).click()

    await page.getByRole('button', { name: 'Hash Password' }).click()

    const hashOutput = page.locator('[aria-live="polite"]').first().locator('.font-mono').first()
    await expect(hashOutput).toBeVisible({ timeout: 15000 })
    const hashText = await hashOutput.textContent()
    expect(hashText).toMatch(/^\$2b\$04\$/)
    expect(hashText).toHaveLength(60)
  })

  test('enter password + valid hash → "Match" result shown', async ({ page }) => {
    // First generate a hash
    await page.getByPlaceholder('Enter password to hash...').fill('matchtest')
    await page.getByRole('combobox').click()
    await page.getByRole('option', { name: '4 (fast)' }).click()
    await page.getByRole('button', { name: 'Hash Password' }).click()

    const hashOutput = page.locator('[aria-live="polite"]').first().locator('.font-mono').first()
    await expect(hashOutput).toBeVisible({ timeout: 15000 })
    const generatedHash = await hashOutput.textContent()

    // Switch to Verify tab
    await page.getByRole('tab', { name: 'verify' }).click()
    await page.getByPlaceholder('Enter password...').fill('matchtest')
    await codeInput.fill(page, 'verify-hash', generatedHash!)
    await page.getByRole('button', { name: 'Verify Password' }).click()

    await expect(page.getByText('Password matches hash')).toBeVisible({ timeout: 15000 })
  })

  test('enter wrong password + hash → "No Match" result shown', async ({ page }) => {
    // First generate a hash
    await page.getByPlaceholder('Enter password to hash...').fill('correctpassword')
    await page.getByRole('combobox').click()
    await page.getByRole('option', { name: '4 (fast)' }).click()
    await page.getByRole('button', { name: 'Hash Password' }).click()

    const hashOutput = page.locator('[aria-live="polite"]').first().locator('.font-mono').first()
    await expect(hashOutput).toBeVisible({ timeout: 15000 })
    const generatedHash = await hashOutput.textContent()

    // Switch to Verify tab with wrong password
    await page.getByRole('tab', { name: 'verify' }).click()
    await page.getByPlaceholder('Enter password...').fill('wrongpassword')
    await codeInput.fill(page, 'verify-hash', generatedHash!)
    await page.getByRole('button', { name: 'Verify Password' }).click()

    await expect(page.getByText('Password does not match')).toBeVisible({ timeout: 15000 })
  })

  test('enter invalid hash format → error shown in the status slot', async ({ page }) => {
    await page.getByRole('tab', { name: 'verify' }).click()
    await page.getByPlaceholder('Enter password...').fill('test')
    await codeInput.fill(page, 'verify-hash', 'not-a-valid-hash')
    await page.getByRole('button', { name: 'Verify Password' }).click()

    await expect(page.locator('[data-slot="tool-status"]').getByRole('alert')).toHaveText(
      'Invalid bcrypt hash. Expected format: $2a$/$2b$/$2y$ followed by cost and 53 characters (e.g., $2b$10$...)',
      { timeout: 3000 },
    )
  })

  test('a junk hash at cost 16 is refused at once with the invalid-hash message, before any hashing', async ({
    page,
  }) => {
    await page.getByRole('tab', { name: 'verify' }).click()
    await page.getByPlaceholder('Enter password...').fill('test')
    // 53 "a" is inside bcrypt's alphabet, but no encoder writes it: the last salt character has spare bits set.
    await codeInput.fill(page, 'verify-hash', `$2b$16$${'a'.repeat(53)}`)
    await page.getByRole('button', { name: 'Verify Password' }).click()

    await expect(page.locator('[data-slot="tool-status"]').getByRole('alert')).toHaveText(
      'Invalid bcrypt hash. Expected format: $2a$/$2b$/$2y$ followed by cost and 53 characters (e.g., $2b$10$...)',
      { timeout: 1000 },
    )
    await expect(page.getByRole('button', { name: 'Verify Password' })).toBeEnabled()
    await expect(page.getByRole('button', { name: 'Cancel' })).toHaveCount(0)
  })

  test('changing the cost clears the shown hash; choosing the same cost keeps it', async ({ page }) => {
    await page.getByPlaceholder('Enter password to hash...').fill('costchange')
    await page.getByRole('combobox').click()
    await page.getByRole('option', { name: '4 (fast)' }).click()
    await page.getByRole('button', { name: 'Hash Password' }).click()

    const hashOutput = page.locator('[aria-live="polite"]').first().locator('.font-mono').first()
    await expect(hashOutput).toBeVisible({ timeout: 15000 })
    await expect(page.getByText(/Generated in/)).toBeVisible()

    // Same cost again (keyboard: the checked option ignores the pointer): nothing is cleared.
    await page.getByRole('combobox').press('ArrowDown')
    await page.getByRole('option', { name: '4 (fast)' }).press('Enter')
    await expect(page.getByRole('combobox')).toHaveText('4 (fast)')
    await expect(hashOutput).toBeVisible()

    await page.getByRole('combobox').click()
    await page.getByRole('option', { name: '5', exact: true }).click()
    await expect(page.getByRole('combobox')).toHaveText('5')
    await expect(hashOutput).toHaveCount(0)
    await expect(page.getByText(/Generated in/)).toHaveCount(0)
    await expect(page.getByText('Version:')).toHaveCount(0)
  })

  test('click CopyButton for hash → clipboard contains hash value', async ({ page, context }) => {
    await context.grantPermissions(['clipboard-read', 'clipboard-write'])
    await page.getByPlaceholder('Enter password to hash...').fill('copytest')
    await page.getByRole('combobox').click()
    await page.getByRole('option', { name: '4 (fast)' }).click()
    await page.getByRole('button', { name: 'Hash Password' }).click()

    const hashOutput = page.locator('[aria-live="polite"]').first().locator('.font-mono').first()
    await expect(hashOutput).toBeVisible({ timeout: 15000 })

    await copyButton.byLabel(page, 'hash').click()
    await expect(toast.copied(page)).toBeVisible({ timeout: 3000 })
  })

  test('mobile viewport (375px) responsiveness', async ({ page }) => {
    await page.setViewportSize({ height: 812, width: 375 })

    await expect(page.getByRole('tab', { name: 'hash' })).toBeVisible()
    await expect(page.getByPlaceholder('Enter password to hash...')).toBeVisible()

    await page.getByPlaceholder('Enter password to hash...').fill('mobiletest')
    await page.getByRole('button', { name: 'Hash Password' }).click()

    const hashOutput = page.locator('[aria-live="polite"]').first().locator('.font-mono').first()
    await expect(hashOutput).toBeVisible({ timeout: 15000 })
  })

  test('elapsed time appears after hashing', async ({ page }) => {
    await page.getByPlaceholder('Enter password to hash...').fill('timertest')
    await page.getByRole('combobox').click()
    await page.getByRole('option', { name: '4 (fast)' }).click()
    await page.getByRole('button', { name: 'Hash Password' }).click()

    await expect(page.getByText(/Generated in \d+\.\d+s/)).toBeVisible({ timeout: 15000 })
  })

  test('the elapsed time leaves out a slow wasm load, on the first call and after Cancel', async ({ page }) => {
    let loads = 0
    // The built site puts a hash in the name: bcrypt_bg-XXXX.wasm.
    await page.route(/bcrypt_bg[^/]*\.wasm/, async (route) => {
      loads += 1
      await new Promise((resolve) => setTimeout(resolve, 2500))
      await route.continue()
    })
    const pickCost = async (name: string) => {
      await page.getByRole('combobox').click()
      await page.getByRole('option', { name }).click()
    }
    const generatedIn = page.getByText(/Generated in \d+\.\d+s/)
    const hashAtCost4 = async () => {
      await page.getByRole('button', { name: 'Hash Password' }).click()
      await expect(generatedIn).toBeVisible({ timeout: 15000 })
      return Number((await generatedIn.textContent())?.match(/\d+\.\d+/)?.[0])
    }

    await page.getByPlaceholder('Enter password to hash...').fill('slowload')
    await pickCost('4 (fast)')
    expect(await hashAtCost4()).toBeLessThan(1.5)
    expect(loads).toBe(1)

    // Cancel ends the worker, so the next call loads the module again.
    await pickCost('16 (~4s)')
    await page.getByRole('button', { name: 'Hash Password' }).click()
    await page.getByRole('button', { name: 'Cancel' }).click()
    await expect(page.getByRole('button', { name: 'Hash Password' })).toBeEnabled()
    await pickCost('4 (fast)')
    expect(await hashAtCost4()).toBeLessThan(1.5)
    expect(loads).toBe(2)
  })

  test('Cancel while the wasm module still loads ends the call with no hash and no error', async ({ page }) => {
    let loads = 0
    let release = () => {}
    const held = new Promise<void>((resolve) => {
      release = resolve
    })
    await page.route(/bcrypt_bg[^/]*\.wasm/, async (route) => {
      loads += 1
      if (loads === 1) await held
      // The worker that asked may be gone by now.
      await route.continue().catch(() => {})
    })
    const hashButton = page.getByRole('button', { name: 'Hash Password' })
    const generatedIn = page.getByText(/Generated in \d+\.\d+s/)

    await page.getByPlaceholder('Enter password to hash...').fill('coldcancel')
    await page.getByRole('combobox').click()
    await page.getByRole('option', { name: '4 (fast)' }).click()
    await hashButton.click()
    await expect.poll(() => loads).toBe(1)
    await page.getByRole('button', { name: 'Cancel' }).click()

    await expect(hashButton).toBeEnabled()
    release()
    await expect(page.getByText('Hashing failed')).toHaveCount(0)
    await expect(generatedIn).toHaveCount(0)

    await hashButton.click()
    await expect(generatedIn).toBeVisible({ timeout: 15000 })
    expect(loads).toBe(2)
  })
})
