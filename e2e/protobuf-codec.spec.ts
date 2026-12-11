import { readFile } from 'node:fs/promises'

import { expect, test } from '@playwright/test'

import { codeInput, toolSurface } from './helpers/selectors'

const SAMPLE_PROTO = `syntax = "proto3";

message Person {
  string name = 1;
  int32 age = 2;
  bool active = 3;
}`

test.describe('Protobuf Codec', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/protobuf-codec')
  })

  test('action selection opens encode dialog', async ({ page }) => {
    await page.getByRole('button', { name: /^Encode$/ }).click()
    await expect(toolSurface(page)).toBeVisible()
    await expect(page.getByRole('heading', { name: 'Protobuf Encode' })).toBeVisible()
  })

  test('action selection opens decode dialog', async ({ page }) => {
    await page.getByRole('button', { name: /^Decode$/ }).click()
    await expect(toolSurface(page)).toBeVisible()
    await expect(page.getByRole('heading', { name: 'Protobuf Decode' })).toBeVisible()
  })

  test('schema parsing populates message type dropdown', async ({ page }) => {
    await page.getByRole('button', { name: /^Encode$/ }).click()

    await codeInput.fill(page, 'proto-schema', SAMPLE_PROTO)

    const dropdown = toolSurface(page).locator('[role="combobox"]')
    await expect(dropdown).toBeVisible({ timeout: 5000 })
    await expect(dropdown).toContainText('Person')
  })

  test('encode happy path produces output', async ({ page }) => {
    await page.getByRole('button', { name: /^Encode$/ }).click()

    await codeInput.fill(page, 'proto-schema', SAMPLE_PROTO)

    await expect(toolSurface(page).locator('[role="combobox"]')).toContainText('Person', { timeout: 5000 })

    await codeInput.fill(page, 'dialog-source', '{"name": "Alice", "age": 30, "active": true}')

    const output = toolSurface(page).locator('pre[data-has-value]').first()
    await expect(output).toBeVisible({ timeout: 5000 })
  })

  test('decode happy path produces output', async ({ page }) => {
    // First encode to get valid data
    await page.getByRole('button', { name: /^Encode$/ }).click()

    await codeInput.fill(page, 'proto-schema', SAMPLE_PROTO)

    await expect(toolSurface(page).locator('[role="combobox"]')).toContainText('Person', { timeout: 5000 })

    await codeInput.fill(page, 'dialog-source', '{"name": "Alice", "age": 30, "active": true}')

    const output = toolSurface(page).locator('pre[data-has-value]').first()
    await expect(output).toBeVisible({ timeout: 5000 })
    const encodedValue = await output.textContent()

    // Close dialog and open decode
    await page.keyboard.press('Escape')
    await expect(toolSurface(page)).not.toBeVisible()

    await page.getByRole('button', { name: /^Decode$/ }).click()

    // Schema is shared state — already populated from encode step
    await expect(toolSurface(page).locator('[role="combobox"]')).toContainText('Person', { timeout: 5000 })

    // DecodeContent uses textarea for source input
    const decodeSourceInput = toolSurface(page).locator('textarea[name="dialog-source"]')
    await decodeSourceInput.fill(encodedValue ?? '')

    const decodeOutput = toolSurface(page).locator('pre[data-has-value]').first()
    await expect(decodeOutput).toBeVisible({ timeout: 5000 })
    await expect(decodeOutput).toContainText('Alice')
  })

  test('shows bad input in the status slot and clears the result', async ({ page }) => {
    await page.getByRole('button', { name: /^Decode$/ }).click()

    await codeInput.fill(page, 'proto-schema', SAMPLE_PROTO)

    await expect(toolSurface(page).locator('[role="combobox"]')).toContainText('Person', { timeout: 5000 })

    // DecodeContent uses textarea for source input
    const sourceInput = toolSurface(page).locator('textarea[name="dialog-source"]')
    await sourceInput.fill('!!!invalid-base64!!!')

    // Input errors render in the dialog's status slot, never as a toast
    const dialog = toolSurface(page)
    await expect(dialog.locator('[data-slot="tool-status"]').getByRole('alert')).toBeVisible({ timeout: 5000 })
    await expect(toolSurface(page).locator('pre[data-has-value]')).toHaveCount(0)
  })

  test('existing protobuf-to-json tool remains accessible', async ({ page }) => {
    await page.goto('/tools/protobuf-to-json')
    await expect(page.locator('text=Paste your .proto definition here')).toBeVisible({ timeout: 5000 })
  })

  test('encode dialog shows upload JSON button', async ({ page }) => {
    await page.getByRole('button', { name: /^Encode$/ }).click()
    await expect(page.getByRole('button', { name: /Upload JSON/ })).toBeVisible()
  })

  test('decode dialog shows upload .pb button', async ({ page }) => {
    await page.getByRole('button', { name: /^Decode$/ }).click()
    await expect(page.getByRole('button', { name: /Upload \.pb/ })).toBeVisible()
  })

  test('encode result shows download button when output exists', async ({ page }) => {
    await page.getByRole('button', { name: /^Encode$/ }).click()

    await codeInput.fill(page, 'proto-schema', SAMPLE_PROTO)

    await expect(toolSurface(page).locator('[role="combobox"]')).toContainText('Person', { timeout: 5000 })

    await codeInput.fill(page, 'dialog-source', '{"name": "Alice", "age": 30, "active": true}')

    const output = toolSurface(page).locator('pre[data-has-value]').first()
    await expect(output).toBeVisible({ timeout: 5000 })

    const downloadBtn = page.getByRole('button', { name: /Download encoded result/ })
    await expect(downloadBtn).toBeEnabled()
  })

  test('decode result shows download button when output exists', async ({ page }) => {
    // First encode
    await page.getByRole('button', { name: /^Encode$/ }).click()

    await codeInput.fill(page, 'proto-schema', SAMPLE_PROTO)
    await expect(toolSurface(page).locator('[role="combobox"]')).toContainText('Person', { timeout: 5000 })

    await codeInput.fill(page, 'dialog-source', '{"name": "Alice", "age": 30, "active": true}')

    const output = toolSurface(page).locator('pre[data-has-value]').first()
    await expect(output).toBeVisible({ timeout: 5000 })
    const encodedValue = await output.textContent()

    // Switch to decode
    await page.keyboard.press('Escape')
    await expect(toolSurface(page)).not.toBeVisible()
    await page.getByRole('button', { name: /^Decode$/ }).click()

    await expect(toolSurface(page).locator('[role="combobox"]')).toContainText('Person', { timeout: 5000 })

    // DecodeContent uses textarea for source input
    const decodeSourceInput = toolSurface(page).locator('textarea[name="dialog-source"]')
    await decodeSourceInput.fill(encodedValue ?? '')

    const decodeOutput = toolSurface(page).locator('pre[data-has-value]').first()
    await expect(decodeOutput).toBeVisible({ timeout: 5000 })

    const downloadBtn = page.getByRole('button', { name: /Download decoded JSON/ })
    await expect(downloadBtn).toBeEnabled()
  })

  // #821: the tool downloads Binary as `.pb`, and `{"b":[56,49]}` encodes to the
  // bytes 30 38 30 31 — all of them hex digits. Uploading that file must give the
  // bytes back, not the hex string "0801".
  test('a binary .pb downloaded from Encode decodes back to the same value', async ({ page }, testInfo) => {
    const schema = 'syntax = "proto3";\nmessage M { repeated int32 b = 6; }'
    const dialog = toolSurface(page)

    await page.getByRole('button', { name: /^Encode$/ }).click()
    await codeInput.fill(page, 'proto-schema', schema)
    await expect(dialog.locator('[role="combobox"]')).toContainText('M', { timeout: 5000 })
    await codeInput.fill(page, 'dialog-source', '{"b":[56,49]}')
    await dialog.getByRole('radio', { name: 'Binary' }).click()
    await expect(dialog.locator('pre[data-has-value]')).toBeVisible({ timeout: 5000 })

    const downloadButton = page.getByRole('button', { name: 'Download encoded result' })
    await expect(downloadButton).toBeEnabled({ timeout: 5000 })
    const downloading = page.waitForEvent('download')
    await downloadButton.click()
    const download = await downloading
    expect(download.suggestedFilename()).toMatch(/^encoded_M_\d+\.pb$/)
    const file = testInfo.outputPath(download.suggestedFilename())
    await download.saveAs(file)
    expect([...(await readFile(file))]).toEqual([0x30, 0x38, 0x30, 0x31])

    // the download toast holds the Escape key, so close with the dialog's own button
    await dialog.getByRole('button', { name: 'Close dialog' }).click()
    await expect(dialog).not.toBeVisible()
    await page.getByRole('button', { name: /^Decode$/ }).click()
    await expect(dialog.locator('[role="combobox"]')).toContainText('M', { timeout: 5000 })

    await dialog.locator('input[name="upload-pb"]').setInputFiles(file)

    // read as Binary, not guessed as the hex text "0801"
    await expect(dialog.getByRole('radio', { name: 'Binary' })).toBeChecked()
    const output = dialog.locator('pre[data-has-value]').first()
    await expect(output).toBeVisible({ timeout: 5000 })
    expect(JSON.parse((await output.textContent()) ?? '')).toEqual({ b: [56, 49] })
  })
})
