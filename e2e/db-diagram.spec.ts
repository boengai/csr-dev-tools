import { expect, test } from '@playwright/test'

import {
  canvasOf,
  DIAGRAM_STORAGE_KEY,
  type FixtureDiagram,
  fixtureTable,
  openDiagram,
  storedDiagram,
  tableNode,
} from './helpers/diagram'

/**
 * Helper: fill a CodeMirror editor identified by its wrapper data-testid.
 * Clicks the contenteditable `.cm-content` area and uses keyboard.insertText
 * to inject text (CodeMirror does not respond to normal .fill()).
 */
async function fillCodeInput(page: import('@playwright/test').Page, testId: string, text: string) {
  const cmEditor = page.getByTestId(testId).locator('.cm-content')
  await cmEditor.click()
  await page.keyboard.insertText(text)
}

/**
 * Helper: select a value in a Radix Select (combobox) that lives inside
 * the element identified by `parentTestId`.
 */
async function selectRadixOption(page: import('@playwright/test').Page, parentTestId: string, optionText: string) {
  const trigger = page.getByTestId(parentTestId).locator('[role="combobox"]')
  await trigger.click()
  await page.locator('[role="option"]').filter({ hasText: optionText }).click()
}

/**
 * Helper: clear the canvas by creating a new diagram via the diagram-list panel.
 * (The old `clear-all-btn` no longer exists.)
 */
async function createNewDiagram(page: import('@playwright/test').Page) {
  await page.getByTestId('diagrams-btn').click()
  await expect(page.getByTestId('diagram-list-panel')).toBeVisible()
  await page.getByTestId('new-diagram-btn').click()
}

test.describe('DB Diagram', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/db-diagram')
    // Dialog auto-opens via autoOpen prop on tool page
    await expect(canvasOf(page)).toBeVisible({ timeout: 15000 })
  })

  test('canvas renders with toolbar controls and minimap (AC #1)', async ({ page }) => {
    await expect(page.getByTestId('add-table-btn')).toBeVisible()
    await expect(page.getByTestId('fit-view-btn')).toBeVisible()
    await expect(page.getByTestId('diagrams-btn')).toBeVisible()
  })

  test('can add a table and see it on canvas (AC #2)', async ({ page }) => {
    await page.getByTestId('add-table-btn').click()

    const tableNode = page.locator('[data-testid^="table-node-"]').first()
    await expect(tableNode).toBeVisible({ timeout: 5000 })
    await expect(tableNode.getByText('new_table')).toBeVisible()
  })

  test('can edit table name (AC #3)', async ({ page }) => {
    await page.getByTestId('add-table-btn').click()
    const tableNode = page.locator('[data-testid^="table-node-"]').first()
    await expect(tableNode).toBeVisible({ timeout: 5000 })

    // Click table name button to enter editing mode
    await tableNode.getByText('new_table').click()
    const nameInput = tableNode.locator('input[name="table-name"]')
    await expect(nameInput).toBeVisible({ timeout: 2000 })
    await nameInput.fill('users')
    // Blur the input to commit the name by clicking an innocuous toolbar button
    await page.getByTestId('fit-view-btn').click({ force: true })

    await expect(tableNode.getByText('users')).toBeVisible()
  })

  test('can add columns to a table (AC #4)', async ({ page }) => {
    await page.getByTestId('add-table-btn').click()
    const tableNode = page.locator('[data-testid^="table-node-"]').first()
    await expect(tableNode).toBeVisible({ timeout: 5000 })

    // Click Add Column button inside the node
    await tableNode.getByText('+ Add Column').click()

    // Should now have id column + new column = verify second column name input exists
    const columnInputs = tableNode.locator('input[name^="column-name-"]')
    const count = await columnInputs.count()
    expect(count).toBeGreaterThanOrEqual(2)
  })

  test('can delete a table (AC #8)', async ({ page }) => {
    await page.getByTestId('add-table-btn').click()
    const tableNode = page.locator('[data-testid^="table-node-"]').first()
    await expect(tableNode).toBeVisible({ timeout: 5000 })

    // Click delete button on table header
    await tableNode.locator('button[title="Delete table"]').click()
    await expect(page.locator('[data-testid^="table-node-"]')).toHaveCount(0, { timeout: 5000 })
  })

  test('responsive: shows larger-screen notice at 375px viewport', async ({ page }) => {
    await page.setViewportSize({ height: 812, width: 375 })
    await expect(page.getByText('DB Diagram needs a larger screen.')).toBeVisible()
    await expect(canvasOf(page)).toHaveCount(0)
  })

  // Story 27.2 E2E Tests

  test('can export SQL and see SQL output (AC #1)', async ({ page }) => {
    // Add a table first
    await page.getByTestId('add-table-btn').click()
    await expect(page.locator('[data-testid^="table-node-"]').first()).toBeVisible({ timeout: 5000 })

    // Open SQL panel via Export dropdown
    await page.getByTestId('export-dropdown-btn').click()
    await page.getByTestId('export-sql-btn').click()
    await expect(page.getByTestId('sql-panel')).toBeVisible()
    await expect(page.getByTestId('sql-panel-output')).toBeVisible()

    // Should contain CREATE TABLE
    const sqlText = await page.getByTestId('sql-panel-output').textContent()
    expect(sqlText).toContain('CREATE TABLE')
  })

  test('can switch dialect and see SQL change (AC #2)', async ({ page }) => {
    // Add a table with SERIAL PK
    await page.getByTestId('add-table-btn').click()
    await expect(page.locator('[data-testid^="table-node-"]').first()).toBeVisible({ timeout: 5000 })

    // Open SQL panel via Export dropdown
    await page.getByTestId('export-dropdown-btn').click()
    await page.getByTestId('export-sql-btn').click()
    await expect(page.getByTestId('sql-panel')).toBeVisible()

    // Default is PostgreSQL -- check for CREATE TABLE
    const pgSql = await page.getByTestId('sql-panel-output').textContent()
    expect(pgSql).toContain('CREATE TABLE')

    // Switch to MySQL via Radix Select
    await selectRadixOption(page, 'sql-panel', 'MySQL')
    const mysqlSql = await page.getByTestId('sql-panel-output').textContent()
    expect(mysqlSql).toContain('ENGINE=InnoDB')

    // Switch to SQLite via Radix Select
    await selectRadixOption(page, 'sql-panel', 'SQLite')
    const sqliteSql = await page.getByTestId('sql-panel-output').textContent()
    expect(sqliteSql).not.toContain('ENGINE=InnoDB')
  })

  test('diagram persists after page reload (AC #5, #7)', async ({ page }) => {
    // Add a table and wait for autosave
    await page.getByTestId('add-table-btn').click()
    const tableNode = page.locator('[data-testid^="table-node-"]').first()
    await expect(tableNode).toBeVisible({ timeout: 5000 })

    // Edit table name
    await tableNode.getByText('new_table').click()
    const nameInput = tableNode.locator('input[name="table-name"]')
    await expect(nameInput).toBeVisible({ timeout: 2000 })
    await nameInput.fill('persisted_table')
    // Blur the input to commit the name by clicking an innocuous toolbar button
    await page.getByTestId('fit-view-btn').click({ force: true })
    await expect(tableNode.getByText('persisted_table')).toBeVisible({ timeout: 3000 })

    // Wait for autosave to complete (editor debounces 3s before writing to localStorage)
    await expect
      .poll(
        () =>
          page.evaluate(() => localStorage.getItem('csr-dev-tools-db-diagrams')?.includes('persisted_table') ?? false),
        { timeout: 8000 },
      )
      .toBe(true)

    // Reload page
    await page.reload()
    await expect(canvasOf(page)).toBeVisible({ timeout: 15000 })

    // Verify the table with the persisted name is restored on the canvas
    const restoredNode = page.locator('[data-testid^="table-node-"]').first()
    await expect(restoredNode).toBeVisible({ timeout: 5000 })
    await expect(restoredNode.getByText('persisted_table')).toBeVisible({ timeout: 5000 })
  })

  test('can create and switch between multiple diagrams (AC #6, #9)', async ({ page }) => {
    // Add table to first diagram
    await page.getByTestId('add-table-btn').click()
    await expect(page.locator('[data-testid^="table-node-"]').first()).toBeVisible({ timeout: 5000 })

    // Wait for autosave
    await page.waitForTimeout(1500)

    // Open diagrams panel and create new diagram
    await page.getByTestId('diagrams-btn').click()
    await expect(page.getByTestId('diagram-list-panel')).toBeVisible()
    await page.getByTestId('new-diagram-btn').click()

    // Canvas should be empty
    await expect(page.locator('[data-testid^="table-node-"]')).toHaveCount(0)
  })

  test('can rename a diagram (AC #10)', async ({ page }) => {
    // Add table to trigger autosave
    await page.getByTestId('add-table-btn').click()
    await expect(page.locator('[data-testid^="table-node-"]').first()).toBeVisible({ timeout: 5000 })
    await page.waitForTimeout(1500)

    // Click diagram name to rename
    await page.getByTestId('diagram-name').click()
    const diagramNameInput = page.locator('input[name="diagram-name"]')
    await expect(diagramNameInput).toBeVisible({ timeout: 2000 })
    await diagramNameInput.fill('My Custom Name')
    // Blur the input to commit the name by clicking an innocuous toolbar button
    await page.getByTestId('fit-view-btn').click({ force: true })

    await expect(page.getByTestId('diagram-name')).toHaveText('My Custom Name')
  })

  // Story 27.3 E2E Tests

  test('can import SQL and see tables appear on canvas (AC #1, #2)', async ({ page }) => {
    await page.getByTestId('import-dropdown-btn').click()
    await page.getByTestId('import-sql-btn').click()
    await expect(page.getByTestId('import-sql-panel')).toBeVisible()

    await fillCodeInput(
      page,
      'code-input-import-sql-panel-input',
      'CREATE TABLE users (id INT PRIMARY KEY, name VARCHAR(255));\nCREATE TABLE posts (id INT PRIMARY KEY, user_id INT, FOREIGN KEY (user_id) REFERENCES users(id));',
    )
    await page.getByTestId('import-sql-panel-submit').click()

    // Two table nodes should appear
    await expect(page.locator('[data-testid^="table-node-"]')).toHaveCount(2, { timeout: 5000 })
  })

  test('import SQL with errors shows partial results + error message (AC #4)', async ({ page }) => {
    await page.getByTestId('import-dropdown-btn').click()
    await page.getByTestId('import-sql-btn').click()
    await expect(page.getByTestId('import-sql-panel')).toBeVisible()

    await fillCodeInput(
      page,
      'code-input-import-sql-panel-input',
      'CREATE TABLE valid_table (id INT PRIMARY KEY);\nTHIS IS INVALID SQL;',
    )
    await page.getByTestId('import-sql-panel-submit').click()

    // Should import the valid table
    await expect(page.locator('[data-testid^="table-node-"]')).toHaveCount(1, { timeout: 5000 })

    // Should show errors
    await expect(page.getByTestId('import-sql-panel-errors')).toBeVisible()
  })

  test('can export Mermaid and see valid output (AC #6)', async ({ page }) => {
    // Add a table first
    await page.getByTestId('add-table-btn').click()
    await expect(page.locator('[data-testid^="table-node-"]').first()).toBeVisible({ timeout: 5000 })

    // Open Mermaid panel via Export dropdown
    await page.getByTestId('export-dropdown-btn').click()
    await page.getByTestId('export-mermaid-btn').click()
    await expect(page.getByTestId('mermaid-panel')).toBeVisible()
    await expect(page.getByTestId('mermaid-panel-output')).toBeVisible()

    const mermaidText = await page.getByTestId('mermaid-panel-output').textContent()
    expect(mermaidText).toContain('erDiagram')
  })

  test('can export TypeScript and see valid output (AC #8)', async ({ page }) => {
    // Add a table first
    await page.getByTestId('add-table-btn').click()
    await expect(page.locator('[data-testid^="table-node-"]').first()).toBeVisible({ timeout: 5000 })

    // Open TypeScript panel via Export dropdown
    await page.getByTestId('export-dropdown-btn').click()
    await page.getByTestId('export-typescript-btn').click()
    await expect(page.getByTestId('typescript-panel')).toBeVisible()
    await expect(page.getByTestId('typescript-panel-output')).toBeVisible()

    const tsText = await page.getByTestId('typescript-panel-output').textContent()
    expect(tsText).toContain('export type')
  })

  test('can import JSON Schema and see tables appear on canvas (AC #10)', async ({ page }) => {
    await page.getByTestId('import-dropdown-btn').click()
    await page.getByTestId('import-json-schema-btn').click()
    await expect(page.getByTestId('import-json-schema-panel')).toBeVisible()

    await fillCodeInput(
      page,
      'code-input-import-json-schema-panel-input',
      JSON.stringify({
        definitions: {
          User: {
            properties: { email: { type: 'string' }, id: { type: 'integer' }, name: { type: 'string' } },
            required: ['id', 'email'],
            type: 'object',
          },
        },
      }),
    )
    await page.getByTestId('import-json-schema-panel-submit').click()

    await expect(page.locator('[data-testid^="table-node-"]')).toHaveCount(1, { timeout: 5000 })
  })

  test('import SQL with merge adds tables alongside existing (AC #5)', async ({ page }) => {
    // Add a table manually first
    await page.getByTestId('add-table-btn').click()
    await expect(page.locator('[data-testid^="table-node-"]')).toHaveCount(1, { timeout: 5000 })

    // Open import SQL panel via Import dropdown and enable merge
    await page.getByTestId('import-dropdown-btn').click()
    await page.getByTestId('import-sql-btn').click()
    await expect(page.getByTestId('import-sql-panel')).toBeVisible()
    await page.locator('#import-sql-panel-merge').check()

    await fillCodeInput(page, 'code-input-import-sql-panel-input', 'CREATE TABLE imported_table (id INT PRIMARY KEY);')
    await page.getByTestId('import-sql-panel-submit').click()

    // Should now have 2 tables (1 existing + 1 imported)
    await expect(page.locator('[data-testid^="table-node-"]')).toHaveCount(2, { timeout: 5000 })
  })

  test('can export and import JSON (AC #12, #13)', async ({ page }) => {
    // Add a table
    await page.getByTestId('add-table-btn').click()
    const tableNode = page.locator('[data-testid^="table-node-"]').first()
    await expect(tableNode).toBeVisible({ timeout: 5000 })

    // Rename the table for identification
    await tableNode.getByText('new_table').click()
    const nameInput = tableNode.locator('input[name="table-name"]')
    await expect(nameInput).toBeVisible({ timeout: 2000 })
    await nameInput.fill('export_test')
    // Blur the input to commit the name by clicking an innocuous toolbar button
    await page.getByTestId('fit-view-btn').click({ force: true })
    await expect(tableNode.getByText('export_test')).toBeVisible({ timeout: 3000 })

    // Export JSON via Export dropdown -- capture download
    await page.getByTestId('export-dropdown-btn').click()
    const [download] = await Promise.all([page.waitForEvent('download'), page.getByTestId('export-json-btn').click()])
    const path = await download.path()
    expect(path).toBeTruthy()

    // Clear canvas by creating a new diagram
    await createNewDiagram(page)
    await expect(page.locator('[data-testid^="table-node-"]')).toHaveCount(0)

    // Import the downloaded JSON via Import dropdown
    await page.getByTestId('import-dropdown-btn').click()
    const fileChooserPromise = page.waitForEvent('filechooser')
    await page.getByTestId('import-json-btn').click()
    const fileChooser = await fileChooserPromise
    await fileChooser.setFiles(path!)

    // Verify table is restored
    await expect(page.locator('[data-testid^="table-node-"]').first()).toBeVisible({ timeout: 5000 })
    await expect(page.locator('[data-testid^="table-node-"]').first().getByText('export_test')).toBeVisible()
  })

  // An edit made less than the 3 s autosave delay before leaving the diagram is saved by the leaving.
  test('an edit made just before switching diagrams is there when switching back', async ({ page }) => {
    const nodes = page.locator('[data-testid^="table-node-"]')
    const renameFirstTable = async (name: string) => {
      const node = nodes.first()
      await node.getByText('new_table').click()
      await node.locator('input[name="table-name"]').fill(name)
      await page.getByTestId('fit-view-btn').click({ force: true })
      await expect(node.getByText(name)).toBeVisible()
    }
    // The whole name: the list is sorted by last save, and one name starts with the other.
    const listed = (name: string) =>
      page
        .locator('[data-testid^="diagram-item-"]')
        .filter({ has: page.getByText(name, { exact: true }) })
        .getByText(name, { exact: true })
    const errors: Array<string> = []
    page.on('pageerror', (error) => errors.push(error.message))

    await page.getByTestId('add-table-btn').click()
    await renameFirstTable('first_diagram')
    // Straight to a new diagram, no wait for the autosave.
    await createNewDiagram(page)
    await expect(nodes).toHaveCount(0)

    await page.getByTestId('add-table-btn').click()
    await renameFirstTable('second_diagram')
    // Straight to the first diagram: the second one must not lose its edit.
    await listed('Untitled Diagram').click()
    await expect(nodes.first().getByText('first_diagram')).toBeVisible()

    await listed('Untitled Diagram 2').click()
    await expect(nodes.first().getByText('second_diagram')).toBeVisible()
    await expect(page.getByTestId('diagram-storage-status')).toHaveCount(0)
    expect(errors).toEqual([])
  })

  for (const eventName of ['pagehide', 'visibilitychange'] as const) {
    test(`an edit made just before ${eventName} is saved`, async ({ page }) => {
      // One synchronous script, so the autosave timer cannot run between the edit and the event.
      const tables = await page.evaluate((name) => {
        const savedTables = () => {
          const store = localStorage.getItem('csr-dev-tools-db-diagrams')
          if (store === null) return 0
          const { index } = JSON.parse(store) as { index: Array<{ tableCount: number }> }
          return index.reduce((sum, entry) => sum + entry.tableCount, 0)
        }
        document.querySelector<HTMLButtonElement>('[data-testid="add-table-btn"]')?.click()
        const afterEdit = savedTables()
        if (name === 'pagehide') {
          window.dispatchEvent(new Event(name))
        } else {
          Object.defineProperty(document, 'visibilityState', { configurable: true, value: 'hidden' })
          document.dispatchEvent(new Event(name))
        }
        return { afterEdit, afterEvent: savedTables() }
      }, eventName)
      expect(tables).toEqual({ afterEdit: 0, afterEvent: 1 })
    })
  }
})

test.describe('DB Diagram stored data', () => {
  test('opens the newest diagram that loads when the newest entry has no diagram', async ({ page }) => {
    const errors: Array<string> = []
    page.on('pageerror', (error) => errors.push(error.message))
    const old: FixtureDiagram = { relationships: [], tables: [fixtureTable('older_table', ['id'], 200, 200)] }
    const entry = (id: string, name: string, updatedAt: string) => ({
      createdAt: '2026-01-01T00:00:00.000Z',
      id,
      name,
      tableCount: 1,
      updatedAt,
    })
    const store = JSON.stringify({
      diagrams: { old },
      index: [
        entry('old', 'Older diagram', '2026-05-01T00:00:00.000Z'),
        entry('gone', 'Lost diagram', '2026-05-10T00:00:00.000Z'),
      ],
    })
    // Before the first load only, so a reload shows what the Tool itself stored.
    await page.addInitScript(
      ({ key, value }) => {
        if (localStorage.getItem(key) === null) localStorage.setItem(key, value)
      },
      { key: DIAGRAM_STORAGE_KEY, value: store },
    )
    await page.goto('/tools/db-diagram')
    await expect(canvasOf(page)).toBeVisible({ timeout: 15000 })

    await expect(tableNode(page, 'older_table')).toBeVisible()
    await page.getByTestId('diagrams-btn').click()
    await expect(page.getByTestId('diagram-item-old')).toBeVisible()
    await expect(page.getByTestId('diagram-item-gone')).toBeVisible()
    // Opening it was not an edit: the store is as it was seeded.
    expect(await page.evaluate((key) => localStorage.getItem(key), DIAGRAM_STORAGE_KEY)).toBe(store)
    expect(errors).toEqual([])
  })

  test('keeps fields the types do not name on a table and a relationship through an edit and a reload', async ({
    page,
  }) => {
    const errors: Array<string> = []
    page.on('pageerror', (error) => errors.push(error.message))
    const users = fixtureTable('users', ['id'], 200, 200)
    const posts = fixtureTable('posts', ['user_id'], 600, 200)
    const diagram = {
      relationships: [
        {
          id: 'owns',
          label: 'author',
          note: { pinned: true },
          relationType: '1:N',
          sourceColumnId: 'users_id',
          sourceTableId: 'users',
          targetColumnId: 'posts_user_id',
          targetTableId: 'posts',
        },
      ],
      tables: [{ ...users, color: 'red', meta: { tags: ['a'] } }, posts],
    } as unknown as FixtureDiagram
    await openDiagram(page, diagram)

    const rename = async (from: string, to: string) => {
      const node = tableNode(page, 'users')
      await node.getByText(from).click()
      await node.locator('input[name="table-name"]').fill(to)
      // Blur the input to commit the name by clicking an innocuous toolbar button
      await page.getByTestId('fit-view-btn').click({ force: true })
      await expect(node.getByText(to)).toBeVisible()
    }
    const expectStored = async (name: string) => {
      await expect.poll(async () => (await storedDiagram(page)).tables[0]?.name, { timeout: 8000 }).toBe(name)
      const stored = await storedDiagram(page)
      expect(stored.tables[0]).toMatchObject({ color: 'red', meta: { tags: ['a'] }, name })
      expect(stored.relationships[0]).toMatchObject({ label: 'author', note: { pinned: true }, relationType: '1:N' })
    }

    await rename('users', 'people')
    await expectStored('people')

    await page.reload()
    await expect(canvasOf(page)).toBeVisible({ timeout: 15000 })
    await rename('people', 'members')
    await expectStored('members')
    expect(errors).toEqual([])
  })

  test('"Sync from Diagram" clears the errors of the draft, also when it is pressed right after typing', async ({
    page,
  }) => {
    const errors: Array<string> = []
    page.on('pageerror', (error) => errors.push(error.message))
    await openDiagram(page, { relationships: [], tables: [fixtureTable('users', ['id'], 200, 200)] })
    await page.getByTestId('dbml-btn').click()
    await expect(page.getByTestId('dbml-panel')).toBeVisible()
    const dbmlErrors = page.getByTestId('dbml-errors')

    // A draft that fails to parse shows its errors once the 500 ms debounce has run.
    await fillCodeInput(page, 'dbml-panel', 'not dbml')
    await expect(dbmlErrors).toBeVisible()
    await page.getByTestId('dbml-sync-btn').click()
    await expect(dbmlErrors).toHaveCount(0)
    await expect(page.getByTestId('dbml-panel').locator('.cm-content')).toContainText('Table users')

    // Typing, then Sync before the debounce has fired: the parse of that draft is still pending.
    await fillCodeInput(page, 'dbml-panel', '// a note')
    // dispatchEvent, not click(): click() waits for actionability, which can take longer than the 500 ms debounce.
    await page.getByTestId('dbml-sync-btn').dispatchEvent('click')
    // Let the debounce run out: it must neither bring errors back nor rebuild the tables.
    await page.waitForTimeout(900)
    await expect(dbmlErrors).toHaveCount(0)
    await expect(tableNode(page, 'users')).toBeVisible()

    // An edit after Sync is a new draft: it reaches the diagram.
    await page.getByTestId('dbml-panel').locator('.cm-content').click()
    await page.keyboard.press('ControlOrMeta+A')
    await page.keyboard.insertText('Table orders {\n  id integer [pk]\n}')
    await expect(canvasOf(page).getByText('orders')).toBeVisible()
    await expect(tableNode(page, 'users')).toHaveCount(0)
    expect(errors).toEqual([])
  })
})
